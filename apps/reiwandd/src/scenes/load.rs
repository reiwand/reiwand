use super::{DECODED, FONTS, IMAGES, ScenePack, VIDEOS, bank, kind, listens};
use crate::compositor::Reel;
use crate::daemon::Daemon;
use crate::sceneprops::Props;
use crate::store::private_dir;
use reiwand_render::SceneAssets;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

impl Daemon {
    pub fn scene_pack(&self, wpak: &Path) -> anyhow::Result<Arc<ScenePack>> {
        self.scene_pack_while(wpak, &|| true)
    }

    pub fn scene_pack_while(
        &self,
        wpak: &Path,
        wanted: &(dyn Fn() -> bool + Sync),
    ) -> anyhow::Result<Arc<ScenePack>> {
        let meta = std::fs::metadata(wpak)?;
        let stamp = (meta.mtime(), meta.len());
        let cached =
            self.state().scenes.get(wpak).filter(|(s, _)| *s == stamp).and_then(|(_, weak)| weak.upgrade());
        if let Some(pack) = cached {
            return Ok(pack);
        }
        let (start, mut drawn) = (Instant::now(), Duration::ZERO);
        let mut package = crate::decode::open(wpak)?;
        anyhow::ensure!(
            package.manifest.kind == reiwand_format::Kind::Scene,
            "{} is not a scene package",
            wpak.display()
        );
        let mut scene = package.scene()?;
        package.manifest.pace(&mut scene);
        let (mut assets, mut videos, mut sounds) = (SceneAssets::default(), Vec::new(), Vec::new());
        let mut decoded = reiwand_render::Pictures::new(DECODED, reiwand_render::picture_limits());
        let kept = (&self.store.pictures, self.state().config.library.picture_cache_mb);
        let warming = Instant::now();
        let warmed = super::warm::Warmed::of(kept, &scene, wanted, |file| package.read_file(file))?;
        drawn += warming.elapsed();
        let passed = || anyhow::anyhow!("{} is no longer the wallpaper to show", wpak.display());
        let mut warmed = warmed.ok_or_else(passed)?;
        let still = warmed.still();
        for (id, asset) in &scene.assets {
            anyhow::ensure!(wanted(), passed());
            let ext = kind(&asset.path);
            if IMAGES.contains(&ext.as_str()) {
                let read = |file: &str| warmed.file(file).map_or_else(|| Ok(package.read_file(file)?), Ok);
                let adding = Instant::now();
                decoded.add::<anyhow::Error>((&mut assets, id, asset), read, still.clone())?;
                drawn += adding.elapsed();
            } else if FONTS.contains(&ext.as_str()) {
                assets.fonts.insert(id.clone(), Arc::new(package.read_asset(&asset.path)?));
            } else if VIDEOS.contains(&ext.as_str()) || scene.sounds().any(|s| s.clips().any(|c| c == id)) {
                let blob = self.blob(wpak, stamp.0, stamp.1).with_extension(format!("{id}.{ext}"));
                if !blob.is_file() {
                    let dir = blob.parent().unwrap_or(Path::new("."));
                    private_dir(dir)?;
                    let mut file = tempfile::Builder::new().prefix(".tmp-").tempfile_in(dir)?;
                    package.copy_file(&asset.path, &mut file)?;
                    file.flush()?;
                    file.persist(&blob)?;
                }
                match VIDEOS.contains(&ext.as_str()) {
                    true => videos.push((id.clone(), Reel::plain(blob))),
                    false => sounds.push((id.clone(), blob)),
                }
            }
        }
        let [kept, fresh] = warmed.settle();
        anyhow::ensure!(
            !assets.overfull(&scene),
            "the images of {} are too large once decoded",
            wpak.display()
        );
        assets.luts.extend(package.luts(&scene)?);
        let file = wpak.to_owned();
        assets.ink_scene(&scene);
        assets.reloadable(&scene, move || {
            std::fs::metadata(&file).ok().filter(|m| (m.mtime(), m.len()) == stamp)?;
            let mut package = crate::decode::open(&file).ok()?;
            Some(move |path: &str| package.read_file(path).map_err(|e| e.to_string()))
        });
        let mut scripts = Vec::new();
        for script in &scene.scripts {
            let source = String::from_utf8(package.read_file(&script.path)?)
                .map_err(|_| anyhow::anyhow!("{} is not UTF-8 text", script.path))?;
            scripts.push((script.path.clone(), source));
        }
        let total: usize = scripts.iter().map(|(_, s)| s.len()).sum();
        anyhow::ensure!(
            total <= reiwand_scene::MAX_SCRIPT_BYTES,
            "the scripts of {} take more than 1 MiB",
            wpak.display()
        );
        let m = package.manifest.localized();
        let locale = m.scene_locale_in(&scene, &reiwand_core::locale::languages());
        let languages = m.languages(&reiwand_core::locale::languages());
        let authored = crate::sceneprops::Authored::of(&m);
        let loudness = authored.playback.loudness();
        let properties = scene.properties(&m.properties, &crate::words::volume(), loudness);
        let labels = reiwand_scene::labels(&properties, &languages);
        let (clips, mut lengths) = bank(&scene, &sounds);
        crate::scenes::lanes(&scene, &properties, &mut videos);
        crate::scenes::filmed(&mut lengths, &videos);
        let (id, version, title, presets) =
            (m.id.clone(), m.version.clone(), m.title.pick(&languages), m.presets);
        let (path, inputs) = (wpak.to_owned(), package.manifest.declared());
        let lit = listens(&scene, &scripts) || reiwand_render::lit(&scene);
        let key = if lit { self.package_key(wpak, &meta)? } else { String::new() };
        let props = Props {
            path: path.clone(),
            id,
            version,
            title,
            kind: "scene",
            languages,
            properties,
            presets,
            authored,
        };
        let (scene, props) = (Arc::new(scene), Arc::new(props));
        let pack = Arc::new(ScenePack {
            path,
            props,
            locale,
            scene,
            assets,
            videos,
            sounds,
            clips,
            lengths,
            scripts,
            labels,
            inputs,
            key,
            cap: None,
            battery: false,
            calm: false,
            probe: None,
            shift: false,
            wall_shift: None,
        });
        let mut st = self.state();
        st.scenes.retain(|_, (_, weak)| weak.strong_count() > 0);
        st.scenes.insert(wpak.to_owned(), (stamp, Arc::downgrade(&pack)));
        drop(st);
        crate::timed::scene(start.elapsed().saturating_sub(drawn), drawn, [kept, fresh]);
        Ok(pack)
    }
}
