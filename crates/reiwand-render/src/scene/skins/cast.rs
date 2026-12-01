use super::super::SceneView;
use super::calls::calls;
use super::size::{expanded, extent, margins, sized};
use super::{PIECES, Place, Skin};
use crate::texture::GpuImage;
use crate::{RenderError, Renderer};
use reiwand_scene::{
    Affine, AlphaMix, Content, FilterValues, Frame, Posed, Posing, Relief, Rigged, Runtime, Within, Wrapping,
};

const DEEP: f32 = 1.0 / 131_072.0;

impl Renderer {
    pub(crate) fn skins(
        &self,
        view: &mut SceneView,
        (runtime, frame): (&Runtime, &Frame<'_>),
        videos: &[(&str, &GpuImage)],
        screen: Affine,
    ) -> Result<(), RenderError> {
        let scale = screen.0[0].abs().max(screen.0[3].abs());
        let mut wave = super::wave::Wave::default();
        for d in &frame.draws {
            let Content::Mesh { layer, size, pose, texture, relief, posing, mix, sheet, filter } = &d.content
            else {
                continue;
            };
            let Some(p) = runtime.puppet(layer) else { continue };
            let edge = self.max_edge();
            let atlased = texture.is_none() && (p.rig.pictures.len() > 1 || super::atlas::repeated(&p.rig));
            if view.skins.get(*layer).is_none_or(|s| s.digest != p.rig.digest || s.atlased != atlased) {
                let big = expanded(*size, extent(&p.rig));
                let made = self.fresh_skin(&p.rig, sized(big, scale, frame.quality, edge), atlased)?;
                view.skins.insert(layer.to_string(), made);
            }
            let skin = view.skins.get_mut(*layer).expect("made above");
            let (room, unit) = (margins(*size, skin.extent), *size);
            let place = Place { screen, world: d.world, origin: d.origin, size: unit, room };
            let grid = (*posing == Posing::Pixels).then(|| place.grid(frame.quality, edge)).flatten();
            let big = expanded(*size, skin.extent);
            let size = &big;
            let named = texture.as_deref();
            let video = named.and_then(|t| videos.iter().find(|(n, _)| *n == t)).map(|(_, v)| *v);
            let sized_as = video
                .map(GpuImage::size)
                .or_else(|| named.and_then(|t| view.images.get(t)).map(|i| i.0.size()));
            let pixels = sized_as.or(skin.own.as_ref().map(GpuImage::size)).unwrap_or((1, 1));
            let k = scale * super::size::grown(d.world, *size, scale, pixels);
            let fits = grid.map_or_else(
                || sized(*size, k, frame.quality, edge),
                |g| (g.rect[2] as u32, g.rect[3] as u32),
            );
            if video.is_none() {
                self.mip_skin((&mut view.images, &view.sources, &view.samplings), skin, named, fits);
            }
            let image = named.and_then(|t| view.images.get(t)).filter(|_| video.is_none());
            let wrap = named.and_then(|t| view.samplings.get(t)).map_or(Wrapping::Clamp, |s| s.wrap);
            let wanted = *filter == FilterValues::Stored;
            let stored = grid.is_some() && !atlased && video.is_none() && wrap == Wrapping::Clamp;
            let stored = wanted
                && stored
                && image.is_some_and(|p| p.0.crop == [1.0; 2] && p.0.texture.mip_level_count() == 1);
            let kept = wanted && image.is_some_and(|p| p.0.texture.format().is_srgb()) && !stored;
            let raw = named.and_then(|t| view.sources.get(t)).filter(|_| kept);
            let mipped = image.is_some_and(|i| i.0.texture.mip_level_count() > 1);
            let raw = raw.and_then(|p| self.upload_pixels(p, true, Some(mipped)));
            let found = video.or(raw.as_ref().or(image).map(|i| &i.0)).or(skin.own.as_ref());
            let white = &view.pool.white;
            let picture = found.map_or((white.id, white.view.clone()), |p| (p.id, p.view.clone()));
            let padded = found.filter(|p| p.crop != [1.0; 2]).cloned();
            let looks = u8::from(kept) | u8::from(*mix == AlphaMix::Canvas && view.srgb && !sheet) << 1;
            if (skin.placed, skin.stored, skin.looks) != (grid, stored, looks) {
                (skin.placed, skin.stored, skin.looks, skin.generation) = (grid, stored, looks, u64::MAX);
            }
            if skin.image.size() != fits {
                (skin.image, skin.raw, skin.depth) = self.skin_targets(fits);
                skin.generation = u64::MAX;
            }
            if skin.generation == *pose
                && skin.relief == *relief
                && video.is_none()
                && skin.group.as_ref().is_some_and(|g| g.0 == picture.0)
            {
                continue;
            }
            let asked = frame.effects[d.effects.clone()].iter().any(|e| e.effect.over == Within::Sheet);
            if asked && atlased {
                let why = "the mesh is drawn from several pictures".to_owned();
                view.refused.insert(format!("effects over the sheet of {layer}"), why);
            }
            if asked && !atlased && kept {
                let why = "the result of its sheet effects is smoothed in light".to_owned();
                view.refused.insert(format!("stored values over the sheet of {layer}"), why);
            }
            if asked && !atlased {
                skin.looks = looks & 2;
                (skin.generation, skin.relief, skin.sheeted) = (u64::MAX, *relief, true);
                self.pose_skin(skin, (&p.rig, p.posed()), *size, *relief);
                skin.calls = calls((&p.rig, p.posed()), *relief);
                continue;
            }
            skin.sheeted = false;
            self.bind_skin(skin, (picture.0, &picture.1, padded.as_ref()), wrap);
            (skin.generation, skin.relief) = (*pose, *relief);
            let clips = p.posed().draws.iter().any(|d| d.clip.is_some());
            let plain = relief.is_none()
                && (video.is_none() && padded.is_none() && !clips && wrap == Wrapping::Clamp)
                && grid.is_none()
                && looks == 0;
            if plain && wave.joins(p, *size, fits) {
                wave.add(layer, picture);
                continue;
            }
            if wave.waiting()
                && let Some(done) = self.scoped(|| self.wave(&mut view.skins, &mut wave))?
            {
                view.pool.defer(done);
            }
            if plain {
                wave.start(p, *size, fits);
                wave.add(layer, picture);
                continue;
            }
            let skin = view.skins.get_mut(*layer).expect("made above");
            let done = self.scoped(|| self.paint_skin(skin, (&p.rig, p.posed()), *size, *relief))?;
            view.pool.defer(done);
        }
        if wave.waiting()
            && let Some(done) = self.scoped(|| self.wave(&mut view.skins, &mut wave))?
        {
            view.pool.defer(done);
        }
        view.skins.retain(|k, _| runtime.puppet(k).is_some());
        Ok(())
    }

    pub(super) fn pose_skin(
        &self,
        skin: &mut Skin,
        (rig, posed): (&Rigged, &Posed),
        [w, h]: [f32; 2],
        relief: Option<Relief>,
    ) {
        self.queue.write_buffer(&skin.bones, 0, bytemuck::cast_slice(&posed.palette));
        skin.scratch.clear();
        let ([w, h], [sx, sy]) = skin.placed.map_or(([w, h], [0.0; 2]), |g| (g.cover, g.shift));
        skin.scratch.push([w, h, if relief.is_some() { DEEP } else { 0.0 }, sy]);
        let [x, y, z] = relief.map_or([0.0; 3], |r| r.lift);
        skin.scratch.push([x, y, z, sx]);
        skin.scratch.push([f32::from(u8::from(skin.stored)), f32::from(skin.looks), 0.0, 0.0]);
        for (piece, slots) in rig.pieces.iter().zip(&posed.morphs) {
            skin.scratch.push([piece.base as f32, 0.0, 0.0, 0.0]);
            let pairs = slots.chunks(2).map(|p| [p[0].0 as f32, p[0].1, p[1].0 as f32, p[1].1]);
            skin.scratch.extend(pairs);
            skin.scratch.push(piece.color);
        }
        skin.scratch.truncate(PIECES);
        self.queue.write_buffer(&skin.pieces, 0, bytemuck::cast_slice(&skin.scratch));
    }

    pub(super) fn paint_skin(
        &self,
        skin: &mut Skin,
        (rig, posed): (&Rigged, &Posed),
        size: [f32; 2],
        relief: Option<Relief>,
    ) -> wgpu::CommandBuffer {
        self.pose_skin(skin, (rig, posed), size, relief);
        skin.calls = calls((rig, posed), relief);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if let Some((_, group)) = &skin.group {
            self.skin_pass(&mut encoder, skin, group);
        }
        encoder.finish()
    }
}
