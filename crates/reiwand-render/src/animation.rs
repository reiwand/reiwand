use crate::SceneAssets;
use image::{ImageError, RgbaImage};
use reiwand_scene::Asset;
use std::collections::HashMap;
use std::sync::Arc;

pub use reiwand_ktx2::moving::MAX_ANIMATION;

pub fn animation(bytes: &[u8]) -> Result<(RgbaImage, Vec<f32>), ImageError> {
    let list = reiwand_ktx2::moving::frames(bytes, crate::picture_limits())?;
    let (w, h) = list.first().map_or((1, 1), |(i, _)| i.dimensions());
    let (rows, columns) = crate::scene::layout(list.len());
    let mut atlas = RgbaImage::new(w * columns, h * rows);
    for (i, (image, _)) in list.iter().enumerate() {
        let (x, y) = ((i as u32 % columns) * w, (i as u32 / columns) * h);
        image::imageops::replace(&mut atlas, image, i64::from(x), i64::from(y));
    }
    Ok((atlas, list.into_iter().map(|(_, d)| d).collect()))
}

type Made = (Arc<crate::Pixels>, Option<Vec<f32>>, Asset);

pub struct Pictures {
    made: HashMap<String, Made>,
    room: u64,
    carried: u64,
    limits: image::Limits,
}

fn bytes((w, h): (u32, u32)) -> u64 {
    u64::from(w).saturating_mul(u64::from(h)).saturating_mul(4)
}

fn large() -> ImageError {
    ImageError::Limits(image::error::LimitError::from_kind(image::error::LimitErrorKind::DimensionError))
}

impl Pictures {
    pub fn new(room: u64, limits: image::Limits) -> Pictures {
        Pictures { made: HashMap::new(), room, carried: 0, limits }
    }

    fn allowed(&self, size: (u32, u32), raw: u64) -> bool {
        crate::decode::within(size, &self.limits) && self.limits.max_alloc.is_none_or(|most| raw <= most)
    }

    fn fits(&self, size: (u32, u32)) -> bool {
        self.carried.saturating_add(bytes(size)) <= self.room
    }

    fn one<E: From<ImageError>>(
        &self,
        asset: &Asset,
        bytes: Vec<u8>,
        still: impl Fn(Vec<u8>, bool) -> Result<RgbaImage, E> + Clone + Send + Sync + 'static,
    ) -> Result<(Arc<crate::Pixels>, Option<Vec<f32>>), E> {
        let linear = asset.linear;
        Ok(match (asset.animated, reiwand_ktx2::is_ktx2(&bytes)) {
            (true, true) => {
                let durations = reiwand_ktx2::durations(&bytes).map_err(crate::packed::failure)?;
                (crate::Pixels::ktx2(bytes).map_err(crate::packed::failure)?, Some(durations))
            }
            (true, false) => {
                let (atlas, durations) = animation(&bytes)?;
                let size = atlas.dimensions();
                let again = move || animation(&bytes).ok().map(|(atlas, _)| atlas);
                let fits = self.fits(size);
                (
                    if fits { crate::Pixels::new(atlas) } else { crate::Pixels::deferred(size, again) },
                    Some(durations),
                )
            }
            (false, true) => (crate::Pixels::ktx2(bytes).map_err(crate::packed::failure)?, None),
            (false, false) => {
                let known = crate::decode::measured(&bytes);
                if known.is_some_and(|(size, raw)| !self.allowed(size, raw)) {
                    return Err(large().into());
                }
                let again = bytes.clone();
                let decode = still.clone();
                let later = move || decode(again.clone(), linear).ok();
                match known {
                    Some((size, _)) if !self.fits(size) => (crate::Pixels::deferred(size, later), None),
                    _ => {
                        let image = still(bytes, linear)?;
                        let size = image.dimensions();
                        if !self.allowed(size, 0) {
                            return Err(large().into());
                        }
                        let fits = self.fits(size);
                        (
                            if fits {
                                crate::Pixels::new(image)
                            } else {
                                crate::Pixels::deferred(size, later)
                            },
                            None,
                        )
                    }
                }
            }
        })
    }

    fn free<E: std::fmt::Display>(
        &mut self,
        assets: &mut SceneAssets,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, E>,
        still: impl Fn(Vec<u8>, bool) -> Result<RgbaImage, E> + Clone + Send + Sync + 'static,
    ) -> Result<(), E> {
        for (pixels, _, asset) in self.made.values_mut().filter(|made| made.0.stays()) {
            let (bytes, moving, linear, still) =
                (read(&asset.path)?, asset.animated, asset.linear, still.clone());
            let reload = move || match moving {
                true => animation(&bytes).ok().map(|(atlas, _)| atlas),
                false => still(bytes.clone(), linear).ok(),
            };
            let files = asset.levels.own().iter().map(|file| read(file)).collect::<Result<Vec<_>, E>>()?;
            let fresh = match pixels.own() {
                0 => pixels.reread(reload),
                _ => pixels.releveled(reload, crate::scene::held_levels(asset.clone(), pixels.size(), files)),
            };
            let same = assets.images.values_mut().filter(|held| Arc::ptr_eq(held, pixels));
            same.for_each(|held| *held = fresh.clone());
            *pixels = fresh;
        }
        Ok(())
    }

    pub fn add<E: From<ImageError> + std::fmt::Display>(
        &mut self,
        (assets, id, asset): (&mut SceneAssets, &str, &Asset),
        mut read: impl FnMut(&str) -> Result<Vec<u8>, E>,
        still: impl Fn(Vec<u8>, bool) -> Result<RgbaImage, E> + Clone + Send + Sync + 'static,
    ) -> Result<u64, E> {
        let key = format!("{}#{}#{}", asset.path, asset.animated, asset.levels.own().join("#"));
        let (image, sheet, _) = match self.made.get(&key) {
            Some(found) => found.clone(),
            None => {
                let (base, sheet) = self.one(asset, read(&asset.path)?, still.clone())?;
                let level = |file: &str| read(file).map_err(|e| e.to_string());
                let failed = |e: String| E::from(ImageError::IoError(std::io::Error::other(e)));
                let whole = crate::own_levels(asset, base, level).map_err(failed)?;
                self.carried = self.carried.saturating_add(whole.bytes());
                self.made.entry(key).or_insert((whole, sheet, asset.clone())).clone()
            }
        };
        if let Some(durations) = sheet {
            assets.sheets.insert(id.to_owned(), durations);
        }
        assets.images.insert(id.to_owned(), image);
        assets.room = (self.carried > self.room).then_some(self.room);
        if assets.room.is_some() {
            self.free(assets, read, still)?;
        }
        Ok(self.carried)
    }
}

impl SceneAssets {
    pub fn overfull(&self, scene: &reiwand_scene::Scene) -> bool {
        let Some(room) = self.room else { return false };
        let uses = scene.picture_uses(|id| self.images.contains_key(id));
        let mut seen = std::collections::HashSet::new();
        let always = self.images.iter().filter(|(id, p)| uses.always.contains(*id) || p.stays());
        always
            .filter(|(_, p)| seen.insert(Arc::as_ptr(p)))
            .map(|(_, p)| p.bytes())
            .fold(0, u64::saturating_add)
            > room
    }
}
