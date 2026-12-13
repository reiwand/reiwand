use super::{IMAGES, VIDEOS};
use crate::MAX_FRAMES;
use crate::asset::{Filter, Wrapping};
use crate::validate::{Check, Issue};
use crate::value::Value;

impl Check<'_> {
    pub(crate) fn assets(&mut self) {
        for (id, a) in &self.scene.assets {
            let (p, ext) = (format!("/assets/{id}"), a.extension());
            let picture = IMAGES.contains(&ext.as_str());
            self.uses(a.sampled(), "texture_options");
            self.uses(a.collection(), "fonts");
            self.uses(a.moves(), "animated_textures");
            let face = a.face.is_some() && !["ttc", "otc"].contains(&ext.as_str());
            let sheet = a.atlas.is_some() || !a.rects.is_empty() || a.animated;
            let set =
                |fields: [(&'static str, bool); 3]| fields.into_iter().find(|(_, on)| *on).map(|(n, _)| n);
            let sampled = set([
                ("filter", a.filter != Filter::default()),
                ("wrap", a.wrap != Wrapping::default()),
                ("mipmaps", a.mipmaps.is_some()),
            ]);
            let timed = set([
                ("frames", a.frames.is_some()),
                ("fps", a.fps.is_some()),
                ("durations", !a.durations.is_empty()),
            ]);
            let wrong = [
                (sampled.unwrap_or_default(), !picture),
                ("face", face),
                ("animated", a.animated && !["gif", "webp", "ktx2"].contains(&ext.as_str())),
                ("rects", !a.rects.is_empty() && (a.atlas.is_some() || !picture)),
                (timed.unwrap_or_default(), !sheet || !picture),
                ("durations", a.fps.is_some() && !a.durations.is_empty()),
            ];
            let wrong = wrong.into_iter().filter(|(name, _)| !name.is_empty());
            for (name, _) in wrong.filter(|(_, w)| *w) {
                self.issues.push(Issue::Type(format!("{p}/{name}")));
            }
            let own = a.levels.own();
            let flat = |path: &str| {
                crate::asset::LEVELED.iter().any(|e| path.to_ascii_lowercase().ends_with(&format!(".{e}")))
            };
            let leveled = own.is_empty()
                || a.mipmaps == Some(true) && !a.moves() && flat(&a.path) && own.iter().all(|f| flat(f));
            if !leveled || own.len() > crate::asset::MAX_LEVELS {
                self.issues.push(Issue::Type(format!("{p}/levels")));
            }
            own.iter().enumerate().for_each(|(i, f)| self.filled(&format!("{p}/levels/own/{i}"), f));
            let sharp = a.anisotropy > 1;
            let plain = picture && a.filter == Filter::Linear && a.wrap == Wrapping::Clamp && !sheet;
            if sharp && !plain {
                self.issues.push(Issue::Type(format!("{p}/anisotropy")));
            }
            let most = f32::from(crate::asset::MAX_ANISOTROPY);
            self.range(&format!("{p}/anisotropy"), f32::from(a.anisotropy), 1.0, most);
            if a.media.is_some() {
                self.uses(true, "media_info");
                if !picture || a.moves() {
                    self.issues.push(Issue::Type(format!("{p}/media")));
                }
            }
            if !a.shapes.is_empty() {
                self.uses(true, "model_animation");
                if ext != "glb" {
                    self.issues.push(Issue::Type(format!("{p}/shapes")));
                }
                self.count(&format!("{p}/shapes"), a.shapes.len(), crate::MAX_SCULPTS);
            }
            a.face.iter().for_each(|f| self.range(&format!("{p}/face"), *f as f32, 0.0, 255.0));
            self.count(&format!("{p}/rects"), a.rects.len(), MAX_FRAMES as usize);
            for (i, n) in a.atlas.iter().flatten().enumerate() {
                self.range(&format!("{p}/atlas/{i}"), *n as f32, 1.0, MAX_FRAMES as f32);
            }
            for (i, r) in a.rects.iter().enumerate() {
                self.range(&format!("{p}/rects/{i}/2"), r[2] as f32, 1.0, 16_384.0);
                self.range(&format!("{p}/rects/{i}/3"), r[3] as f32, 1.0, 16_384.0);
            }
            let cells = if a.animated { MAX_FRAMES } else { a.cells().min(MAX_FRAMES) };
            a.frames.iter().for_each(|n| self.range(&format!("{p}/frames"), *n as f32, 1.0, cells as f32));
            a.fps.iter().for_each(|f| self.range(&format!("{p}/fps"), *f, 0.1, 120.0));
            if !a.durations.is_empty() {
                let n = a.frames.unwrap_or(cells) as f32;
                self.range(&format!("{p}/durations"), a.durations.len() as f32, n, n);
                for (i, d) in a.durations.iter().enumerate() {
                    self.range(&format!("{p}/durations/{i}"), *d, 0.001, 60.0);
                }
            }
        }
    }

    pub(crate) fn moving(&mut self, named: &Value<String>) {
        let ids: Vec<&String> = match named {
            Value::Fixed(id) => vec![id],
            Value::Bound(b) => b.map.iter().flat_map(|m| m.values()).collect(),
        };
        let assets = ids.into_iter().filter_map(|id| self.scene.assets.get(id));
        let video = assets.into_iter().any(|a| VIDEOS.contains(&a.extension().as_str()));
        self.uses(video, "video_textures");
    }
}
