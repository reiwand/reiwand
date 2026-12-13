use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits, RgbaImage};
use reiwand_render::Pixels;
use reiwand_scene::{COVER_SIDE, FALLBACK, PALETTE_SIDE, palette};
use reqwest::Url;
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub(crate) const MAX_FILE: u64 = 16 << 20;
pub(crate) const MAX_REMOTE: usize = 4 << 20;
pub(crate) const MAX_ADDRESS: usize = (MAX_FILE as usize).div_ceil(3) * 4 + 256;
pub(crate) const PATIENCE: Duration = Duration::from_secs(5);
pub(crate) const MAX_SIDE: u32 = 4096;
const MAX_ALLOC: u64 = 96 << 20;
const AGENT: &str = concat!("reiwand/", env!("CARGO_PKG_VERSION"), " (+https://github.com/reiwand/reiwand)");

static SERIAL: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Cover {
    pub(crate) serial: u64,
    pub(crate) pixels: Arc<Pixels>,
    pub(crate) colors: [[f32; 4]; 5],
    pub(crate) digest: u64,
}

impl std::fmt::Debug for Cover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cover({})", self.serial)
    }
}

pub(crate) fn colors(image: &RgbaImage) -> Option<[[f32; 4]; 5]> {
    let small = image::imageops::resize(image, PALETTE_SIDE, PALETTE_SIDE, FilterType::Triangle);
    palette(small.as_raw())
}

pub(crate) fn reduced(image: DynamicImage) -> RgbaImage {
    let (w, h) = (image.width(), image.height());
    if w <= COVER_SIDE && h <= COVER_SIDE {
        return image.into_rgba8();
    }
    let scale = f64::from(COVER_SIDE) / f64::from(w.max(h));
    let size = |v: u32| ((f64::from(v) * scale).round() as u32).clamp(1, COVER_SIDE);
    image.resize_exact(size(w), size(h), FilterType::Triangle).into_rgba8()
}

pub(crate) fn decode(bytes: &[u8]) -> Option<Arc<Cover>> {
    let digest = std::hash::BuildHasher::hash_one(
        &std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(),
        bytes,
    );
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(MAX_SIDE), Some(MAX_SIDE));
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let image = match super::scaled::jpeg(bytes, MAX_SIDE, MAX_ALLOC) {
        Some(small) => reduced(small),
        None => reduced(reader.decode().ok()?),
    };
    let colors = colors(&image).unwrap_or(FALLBACK);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    Some(Arc::new(Cover { serial, pixels: Pixels::new(image), colors, digest }))
}

pub(crate) fn read_local(url: &Url) -> std::io::Result<Vec<u8>> {
    let path = url
        .to_file_path()
        .map_err(|()| std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a path of this computer"))?;
    let size = std::fs::metadata(&path)?;
    if !size.is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a file"));
    }
    if size.len() > MAX_FILE {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "larger than 16 MiB"));
    }
    std::fs::read(&path)
}

pub(crate) fn unreadable(url: &Url, why: &std::io::Error) -> String {
    let path = url.to_file_path().map_or_else(|()| url.path().to_owned(), |p| p.display().to_string());
    format!("cannot read the cover file {path}: {why}")
}

async fn remote(url: Url) -> Option<Vec<u8>> {
    let client =
        reiwand_core::net::client().user_agent(AGENT).referer(false).timeout(PATIENCE).build().ok()?;
    let mut response = client.get(url).send().await.ok()?.error_for_status().ok()?;
    if response.content_length().is_some_and(|n| n > MAX_REMOTE as u64) {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_REMOTE {
            return None;
        }
    }
    Some(bytes)
}

fn unpadded() -> GeneralPurpose {
    let config = GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
    GeneralPurpose::new(&STANDARD, config)
}

fn unescaped(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'%' => {
                let pair = text.get(at + 1..at + 3)?;
                out.push(u8::from_str_radix(pair, 16).ok()?);
                at += 3;
            }
            byte => {
                out.push(byte);
                at += 1;
            }
        }
    }
    Some(out)
}

pub(crate) fn embedded(address: &str) -> Option<Vec<u8>> {
    if address.len() > MAX_ADDRESS {
        return None;
    }
    let (head, body) = address.get(5..)?.split_once(',')?;
    let bytes = match head.rsplit(';').next().is_some_and(|last| last.eq_ignore_ascii_case("base64")) {
        true => {
            let clean: Vec<u8> = body.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
            unpadded().decode(clean).ok()?
        }
        false => unescaped(body)?,
    };
    (bytes.len() as u64 <= MAX_FILE).then_some(bytes)
}

pub(crate) fn is_embedded(address: &str) -> bool {
    address.get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
}

pub(crate) fn scheme_of(address: &str) -> &str {
    match address.split_once(':') {
        Some((scheme, _))
            if scheme.len() <= 16
                && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)) =>
        {
            scheme
        }
        _ => "",
    }
}

fn refused(address: &str, why: &str) {
    tracing::debug!(scheme = scheme_of(address), "cover not read: {why}");
}

pub(crate) async fn fetch(address: &str, remote_on: bool) -> Option<Arc<Cover>> {
    let bytes = if is_embedded(address) {
        let text = address.to_owned();
        tokio::task::spawn_blocking(move || embedded(&text)).await.ok()?
    } else {
        let url = Url::parse(address).ok()?;
        match url.scheme() {
            "file" => {
                let read =
                    tokio::task::spawn_blocking(move || read_local(&url).map_err(|e| (url, e))).await.ok()?;
                read.inspect_err(|(url, why)| tracing::warn!("{}", unreadable(url, why))).ok()
            }
            "http" | "https" if remote_on => tokio::time::timeout(PATIENCE, remote(url)).await.ok()?,
            _ => None,
        }
    };
    let Some(bytes) = bytes else {
        refused(address, "unreadable, too big or not allowed");
        return None;
    };
    let cover = tokio::task::spawn_blocking(move || decode(&bytes)).await.ok()?;
    if cover.is_none() {
        refused(address, "not an image");
    }
    cover
}
