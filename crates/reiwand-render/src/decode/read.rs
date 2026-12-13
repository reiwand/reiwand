use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbaImage};
use std::io::{BufRead, Seek};

fn decoded<R: BufRead + Seek>(
    reader: ImageReader<R>,
    mut limits: Limits,
) -> image::ImageResult<(DynamicImage, Orientation)> {
    let reader = match crate::packed::picture(reader, &limits)? {
        Ok(image) => return Ok((image, Orientation::NoTransforms)),
        Err(reader) => reader,
    };
    let mut reader = reader.with_guessed_format()?;
    reader.limits(limits.clone());
    let mut decoder = reader.into_decoder()?;
    limits.reserve(decoder.total_bytes())?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    Ok((DynamicImage::from_decoder(decoder)?, orientation))
}

pub fn within((w, h): (u32, u32), limits: &Limits) -> bool {
    let wide = limits.max_image_width.is_some_and(|most| w > most);
    let tall = limits.max_image_height.is_some_and(|most| h > most);
    !wide && !tall && limits.max_alloc.is_none_or(|most| u64::from(w) * u64::from(h) * 4 <= most)
}

pub fn measured(bytes: &[u8]) -> Option<((u32, u32), u64)> {
    let mut reader = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.no_limits();
    let mut decoder = reader.into_decoder().ok()?;
    let ((w, h), raw) = (decoder.dimensions(), decoder.total_bytes());
    let turned = matches!(
        decoder.orientation().ok()?,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    Some((if turned { (h, w) } else { (w, h) }, raw))
}

pub fn decode_unoriented<R: BufRead + Seek>(
    reader: ImageReader<R>,
    limits: Limits,
) -> image::ImageResult<(DynamicImage, Orientation)> {
    let (image, orientation) = decoded(reader, limits)?;
    Ok((reiwand_ktx2::light::shown(image, false), orientation))
}

pub fn decode_limited<R: BufRead + Seek>(
    reader: ImageReader<R>,
    limits: Limits,
) -> image::ImageResult<DynamicImage> {
    let (mut image, orientation) = decode_unoriented(reader, limits)?;
    image.apply_orientation(orientation);
    Ok(image)
}

pub fn decode_asset<R: BufRead + Seek>(
    reader: ImageReader<R>,
    limits: Limits,
    linear: bool,
) -> image::ImageResult<RgbaImage> {
    let (mut image, orientation) = decoded(reader, limits)?;
    image.apply_orientation(orientation);
    Ok(reiwand_ktx2::light::eight(&image, linear))
}
