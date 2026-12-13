use crate::Renderer;
use crate::scene::{Image, Pixels};
use image::RgbaImage;
use reiwand_scene::{EffectDraw, Param, ParamKind, Scene, Value};

pub(super) const LISTS: &str = "emitters";
const LIVE: &str = "emitters:live";

type Listed = (String, Vec<[u8; 4]>);

pub(super) fn drawn_key(e: &EffectDraw<'_>, param: &str, kind: ParamKind) -> Option<String> {
    match kind {
        ParamKind::Emitters => {
            let list = e.emitters.iter().find(|(id, _)| *id == param).map_or(&[][..], |(_, l)| l);
            Some(reiwand_scene::emitter_key(list))
        }
        ParamKind::Table => {
            let list = e.tables.iter().find(|(id, _)| *id == param).map_or(&[][..], |(_, l)| l);
            Some(reiwand_scene::table_key(list))
        }
        _ => None,
    }
}

fn picture(texels: &[[u8; 4]]) -> Option<RgbaImage> {
    let raw: Vec<u8> = texels.iter().flatten().copied().collect();
    RgbaImage::from_raw(texels.len() as u32, 1, raw).filter(|_| !texels.is_empty())
}

fn live(frame: &reiwand_scene::Frame<'_>) -> Vec<Listed> {
    let emitters = frame.effects.iter().flat_map(|e| &e.emitters).map(|(_, l)| l).filter(|l| !l.is_empty());
    let emitters = emitters.map(|l| (reiwand_scene::emitter_key(l), reiwand_scene::emitter_texels(l)));
    let tables = frame.effects.iter().flat_map(|e| &e.tables).map(|(_, l)| l).filter(|l| !l.is_empty());
    emitters.chain(tables.map(|l| (reiwand_scene::table_key(l), reiwand_scene::table_texels(l)))).collect()
}

fn fixed(p: &reiwand_scene::ParamDef, value: Option<&Value<Param>>) -> Option<Listed> {
    let held = match value {
        Some(Value::Fixed(v)) => v,
        Some(_) => return None,
        None => &p.prefill,
    };
    match (p.kind, held) {
        (ParamKind::Emitters, Param::Emitters(l)) => {
            Some((reiwand_scene::emitter_key(l), reiwand_scene::emitter_texels(l)))
        }
        (ParamKind::Table, v) => reiwand_scene::table_values(v)
            .map(|l| (reiwand_scene::table_key(&l), reiwand_scene::table_texels(&l))),
        _ => None,
    }
}

impl Renderer {
    pub(crate) fn emitted(&self, view: &mut crate::scene::SceneView, frame: &reiwand_scene::Frame<'_>) {
        let lists = live(frame);
        let paints = &mut view.paints;
        for (key, texels) in &lists {
            if paints.iter().any(|(o, k, _)| o.starts_with(LISTS) && k == key) {
                continue;
            }
            let Some(image) = picture(texels) else { continue };
            let free = |(o, k, i): &&mut (String, String, Image)| {
                o == LIVE && i.0.size() == image.dimensions() && !lists.iter().any(|(w, _)| w == k)
            };
            if let Some(spare) = paints.iter_mut().find(|p| free(p)) {
                self.rewrite(&spare.2.0, &image);
                spare.1.clone_from(key);
                continue;
            }
            let made = self.upload_pixels(&Pixels::new(image), true, Some(false));
            view.pool.created += u32::from(made.is_some());
            paints.extend(made.map(|image| (LIVE.to_owned(), key.clone(), image)));
        }
        paints.retain(|(o, k, _)| o != LIVE || lists.iter().any(|(w, _)| w == k));
    }

    fn rewrite(&self, gpu: &crate::texture::GpuImage, image: &RgbaImage) {
        let (w, h) = image.dimensions();
        let layout =
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) };
        let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        self.queue.write_texture(gpu.texture.as_image_copy(), image.as_raw(), layout, extent);
    }

    pub(super) fn listed(&self, scene: &Scene, out: &mut Vec<(String, String, Image)>) {
        for e in scene.drawable().flat_map(|l| &l.effects) {
            let Some(d) = scene.effect(&e.effect) else { continue };
            for (key, texels) in d.params.iter().filter_map(|p| fixed(p, e.params.get(&p.id))) {
                if out.iter().any(|(o, k, _)| o == LISTS && *k == key) {
                    continue;
                }
                let made =
                    picture(&texels).and_then(|i| self.upload_pixels(&Pixels::new(i), true, Some(false)));
                out.extend(made.map(|image| (LISTS.to_owned(), key, image)));
            }
        }
    }
}
