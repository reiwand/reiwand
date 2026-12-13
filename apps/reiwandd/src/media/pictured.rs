use super::covers::{MAX_ADDRESS, MAX_FILE, MAX_SIDE, decode, fetch, read_local, reduced, unreadable};
use super::pictures::Pictures;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use reqwest::Url;
use std::io::Cursor;
use std::time::Duration;

fn png(w: u32, h: u32, color: [u8; 4]) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbaImage::from_pixel(w, h, Rgba(color)).write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn covers_shrink_to_1024_pixels_and_keep_their_shape() {
    assert_eq!(reduced(DynamicImage::new_rgba8(2048, 1024)).dimensions(), (1024, 512));
    assert_eq!(reduced(DynamicImage::new_rgb8(90, 4000)).dimensions(), (23, 1024));
    assert_eq!(
        reduced(DynamicImage::new_rgba8(1000, 1000)).dimensions(),
        (1000, 1000),
        "never enlarged nor reduced"
    );
    assert_eq!(reduced(DynamicImage::new_rgba8(1024, 600)).dimensions(), (1024, 600));
    assert_eq!(reduced(DynamicImage::new_rgba8(64, 64)).dimensions(), (64, 64));
    let cover = decode(&png(2048, 2048, [200, 10, 10, 255])).unwrap();
    assert_eq!(cover.pixels.size(), (1024, 1024));
    assert_eq!(decode(&png(1000, 1000, [200, 10, 10, 255])).unwrap().pixels.size(), (1000, 1000));
    assert!(decode(b"not a picture").is_none());
    assert!(decode(&png(MAX_SIDE, 2, [9, 9, 9, 255])).is_some());
    assert!(
        decode(&png(MAX_SIDE + 1, 2, [9, 9, 9, 255])).is_none(),
        "a cover wider than 4096 pixels is refused"
    );
    assert!(decode(&png(4, 4, [0; 4])).unwrap().serial < decode(&png(4, 4, [0; 4])).unwrap().serial);
}

#[test]
fn only_local_files_of_at_most_16_mib_are_read_as_covers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cover art.png");
    std::fs::write(&path, png(8, 8, [1, 2, 3, 255])).unwrap();
    let url = Url::from_file_path(&path).unwrap();
    assert!(url.as_str().contains("cover%20art.png"));
    assert!(read_local(&url).is_ok_and(|b| b.len() < 1024));
    assert!(read_local(&Url::from_file_path(dir.path()).unwrap()).is_err(), "a folder is no cover");
    let big = dir.path().join("big.png");
    std::fs::File::create(&big).unwrap().set_len(MAX_FILE + 1).unwrap();
    assert!(read_local(&Url::from_file_path(&big).unwrap()).is_err());
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        assert!(fetch(url.as_str(), false).await.is_some());
        let refused = tokio::time::timeout(Duration::from_secs(1), fetch("https://example.org/a.png", false));
        assert!(refused.await.unwrap().is_none(), "covers from the internet need media.remote_covers");
        assert!(fetch("ftp://example.org/a.png", true).await.is_none());
        assert!(fetch("data:image/png;base64,AAAA", true).await.is_none());
    });
}

#[test]
fn a_cover_given_as_a_data_address_is_read_by_its_bytes_without_the_network() {
    use base64::Engine;
    let jpeg = {
        let mut out = Cursor::new(Vec::new());
        let image =
            image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(6, 6, image::Rgb([9, 90, 200])));
        image.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    };
    let encoded = base64::engine::general_purpose::STANDARD.encode(&jpeg);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let liar = format!("data:image/png;base64,{encoded}");
        assert!(fetch(&liar, false).await.is_some(), "the bytes say JPEG, whatever the type says");
        let wrapped = format!("DATA:;base64,{}\n{}", &encoded[..8], &encoded[8..]);
        assert!(fetch(&wrapped, false).await.is_some(), "no type, a line break and no padding");
        let plain = png(4, 4, [5, 6, 7, 255]);
        let escaped: String = plain.iter().map(|b| format!("%{b:02X}")).collect();
        assert!(fetch(&format!("data:image/png,{escaped}"), false).await.is_some(), "without base64");
        assert!(fetch("data:image/png;base64,!!!!", false).await.is_none(), "malformed");
        assert!(fetch("data:image/png;base64", false).await.is_none(), "no comma");
        assert!(fetch("data:,%zz", false).await.is_none(), "bad escape");
        let big = format!("data:image/png;base64,{}", "A".repeat(MAX_ADDRESS));
        assert!(fetch(&big, false).await.is_none(), "text too long");
        let heavy = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(vec![0u8; MAX_FILE as usize + 1])
        );
        assert!(heavy.len() <= MAX_ADDRESS && fetch(&heavy, false).await.is_none(), "bytes too many");
    });
}

#[test]
fn a_new_cover_pushes_the_last_one_to_previous() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str, c: [u8; 4]| {
            let path = dir.path().join(name);
            std::fs::write(&path, png(8, 8, c)).unwrap();
            Url::from_file_path(path).unwrap().to_string()
        };
        let (red, blue) = (file("red.png", [255, 0, 0, 255]), file("blue.png", [0, 0, 255, 255]));
        let (sender, mut arrivals) = tokio::sync::mpsc::unbounded_channel();
        let mut p = Pictures::new(sender);
        p.ask(1, &red, false);
        p.arrived(arrivals.recv().await.unwrap());
        let first = p.serial();
        assert!(first != 0 && p.previous.is_none());
        p.ask(1, &red, false);
        assert!(arrivals.try_recv().is_err(), "the same track is not read again");
        p.ask(2, &red, false);
        p.arrived(arrivals.recv().await.unwrap());
        assert_eq!((p.serial(), p.previous.is_none()), (first, true), "an unchanged file keeps its cover");
        std::fs::write(Url::parse(&red).unwrap().to_file_path().unwrap(), png(8, 8, [0, 255, 0, 255]))
            .unwrap();
        p.ask(3, &red, false);
        p.arrived(arrivals.recv().await.unwrap());
        let rewritten = p.serial();
        assert!(rewritten != first, "a file rewritten for a new track is read again");
        assert_eq!(p.previous.as_ref().map(|c| c.serial), Some(first));
        p.ask(4, &blue, false);
        p.arrived(arrivals.recv().await.unwrap());
        assert_eq!(p.previous.as_ref().map(|c| c.serial), Some(rewritten));
        p.ask(5, "", false);
        assert_eq!((p.serial(), p.previous.is_some()), (0, true));
        p.ask(6, "https://example.org/cover.png", false);
        assert_eq!(p.serial(), 0, "a cover from the internet stays out while the switch is off");
    });
}

#[test]
fn a_cover_file_that_cannot_be_read_is_told_with_its_path_and_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".var/app/tv.example.Player/data/Thumbnails/a/b.jpg");
    let url = Url::from_file_path(&path).unwrap();
    let why = read_local(&url).unwrap_err();
    let said = unreadable(&url, &why);
    assert_eq!(said, format!("cannot read the cover file {}: {why}", path.display()));
    assert!(said.contains("No such file or directory"), "{said}");
    let folder = Url::from_file_path(dir.path()).unwrap();
    assert!(unreadable(&folder, &read_local(&folder).unwrap_err()).ends_with("not a file"));
}
