use crate::told::{fill, told};
use anyhow::{Context, Result};
use reiwand_render::LayerStage;
use std::fmt::Write;
use std::path::{Path, PathBuf};

pub(crate) const STAGES: &str = "Also write the pictures of this layer at each stage of one frame, in a folder named after --out with -stages: the stored picture as loaded, the layer drawn in its box, the output of each effect pass, the sheet a posed mesh samples and the target after the layer is composited; each file name and the index stages.tsv say whether its colour is straight or premultiplied";
pub(crate) const FRAME: &str = "Frame of the clip whose stages --stages writes, counted from 1";

pub(crate) fn folder(out: &Path) -> PathBuf {
    let stem = out.file_stem().map_or_else(|| "render".into(), |s| s.to_string_lossy().into_owned());
    out.with_file_name(format!("{stem}-stages"))
}

pub(crate) fn file(n: usize, stage: &LayerStage) -> String {
    let mut slug = String::new();
    for c in stage.name.chars().map(|c| c.to_ascii_lowercase()) {
        match c {
            'a'..='z' | '0'..='9' | '_' => slug.push(c),
            _ if !slug.ends_with('-') => slug.push('-'),
            _ => {}
        }
    }
    let colour = if stage.straight { "straight" } else { "premultiplied" };
    format!("{:02}-{}.{colour}.png", n + 1, slug.trim_matches('-'))
}

pub(crate) fn write(out: &Path, layer: &str, stages: &[LayerStage]) -> Result<Vec<PathBuf>> {
    anyhow::ensure!(!stages.is_empty(), fill(told("the layer %1 drew nothing at that frame"), &[&layer]));
    let dir = folder(out);
    std::fs::create_dir_all(&dir).with_context(|| fill(told("cannot write %1"), &[&dir.display()]))?;
    let mut index = String::from("file\tstage\tcolour\tformat\twidth\theight\n");
    let mut written = Vec::new();
    for (n, stage) in stages.iter().enumerate() {
        let colour = if stage.straight { "straight" } else { "premultiplied" };
        let Some(picture) = &stage.picture else {
            eprintln!(
                "{}",
                fill(
                    told("the stage %1 is stored as %2 and cannot be read back"),
                    &[&stage.name, &stage.format]
                )
            );
            let _ = writeln!(index, "\t{}\t{colour}\t{}\t\t", stage.name, stage.format);
            continue;
        };
        let name = file(n, stage);
        let path = dir.join(&name);
        picture.save(&path).with_context(|| fill(told("cannot write %1"), &[&path.display()]))?;
        let (w, h) = (picture.width(), picture.height());
        let _ = writeln!(index, "{name}\t{}\t{colour}\t{}\t{w}\t{h}", stage.name, stage.format);
        written.push(path);
    }
    let path = dir.join("stages.tsv");
    std::fs::write(&path, index).with_context(|| fill(told("cannot write %1"), &[&path.display()]))?;
    written.push(path);
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(name: &str, straight: bool, picture: bool) -> LayerStage {
        let image = image::DynamicImage::ImageRgba8(image::RgbaImage::new(3, 2));
        LayerStage {
            name: name.into(),
            straight,
            format: "Rgba8Unorm".into(),
            picture: picture.then_some(image),
        }
    }

    #[test]
    fn each_stage_is_a_numbered_picture_named_by_its_colour_and_listed_in_the_index() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("shot.png");
        let stages = [
            stage("loaded", true, true),
            stage("effect blur.v2 pass 1", false, true),
            stage("sheet", true, false),
        ];
        let written = write(&out, "photo", &stages).unwrap();
        let names: Vec<_> =
            written.iter().map(|p| p.file_name().unwrap().to_str().unwrap().to_owned()).collect();
        assert_eq!(
            names,
            ["01-loaded.straight.png", "02-effect-blur-v2-pass-1.premultiplied.png", "stages.tsv"]
        );
        assert_eq!(written[0].parent().unwrap(), dir.path().join("shot-stages"));
        let index = std::fs::read_to_string(&written[2]).unwrap();
        let rows: Vec<_> = index.lines().collect();
        assert_eq!(rows[1], "01-loaded.straight.png\tloaded\tstraight\tRgba8Unorm\t3\t2");
        assert_eq!(rows[3], "\tsheet\tstraight\tRgba8Unorm\t\t");
        assert!(write(&out, "photo", &[]).is_err());
    }
}
