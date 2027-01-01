use super::binds::layouts;
use super::kit::kit;
use super::{B, Herd, SIM, Stamp, Swarms, buffer, compute, mode, module};
use crate::Renderer;
use crate::scene::pipes::Mode;
use crate::scene::{Image, SceneAssets};
use reiwand_scene::{
    Bake, Blend, EmitShape, Kind, Placement, Quality, Render, Scene, Surface, System, Values, flocks,
};
use std::collections::HashMap;

pub(super) const PIXEL: &str = "fn pixel(p: Pixel) -> vec4<f32> {\n    let c = p.sample * p.color;\n    return vec4<f32>(c.rgb, c.a);\n}\n";
const PLAIN: &str = "const PIXELED: bool = false;\nfn particle(p: Sprite) -> Sprite {\n    return p;\n}\n";

pub(crate) fn renders(scene: &Scene) -> Vec<(usize, Option<String>, &Render)> {
    let own = scene.layers().filter_map(|l| match &l.kind {
        Kind::Particles { system, render: Some(r), .. } => {
            Some((scene.particles.keys().position(|k| k == system)?, Some(l.id.clone()), &**r))
        }
        _ => None,
    });
    scene.particles.values().enumerate().map(|(i, s)| (i, None, &s.render)).chain(own).collect()
}

pub(crate) fn sprites(scene: &Scene, props: &Values) -> Vec<Option<String>> {
    renders(scene)
        .into_iter()
        .map(|(_, _, r)| r.texture.as_ref().and_then(|t| t.settled(Some(props))))
        .collect()
}

fn masks(s: &System) -> impl Iterator<Item = &str> {
    let shapes = s.emitters.iter().filter_map(|e| match &e.shape {
        EmitShape::Mask { texture, .. } => Some(texture.as_str()),
        _ => None,
    });
    let walls = s.collide.iter().filter_map(|c| match &c.bounds {
        Surface::Mask { texture, .. } => Some(texture.as_str()),
        _ => None,
    });
    shapes.chain(walls)
}

impl Swarms {
    pub(crate) fn uses(&self, scene: &Scene, id: &str) -> bool {
        self.sprites.iter().flatten().any(|s| s == id)
            || scene.particles.values().flat_map(masks).any(|m| m == id)
    }

    pub(crate) fn new(
        r: &Renderer,
        (scene, props): (&Scene, &Values),
        assets: &SceneAssets,
        images: &HashMap<String, Image>,
        (white, _): (&wgpu::TextureView, &wgpu::Buffer),
        (format, srgb): (wgpu::TextureFormat, bool),
    ) -> Option<Swarms> {
        let drawn: Vec<&Blend> = scene
            .layers()
            .filter_map(|l| matches!(l.kind, Kind::Particles { .. }).then_some(&l.blend))
            .collect();
        if drawn.is_empty() || scene.particles.is_empty() {
            return None;
        }
        let (tier, gpu) = (r.tier(), compute(r) && !r.software());
        let layouts = layouts(&r.device);
        debug_assert!(size_of::<reiwand_scene::Sim>() as u64 <= SIM);
        let masks = scene.particles.values().flat_map(masks);
        let masks = masks.filter_map(|t| Some((t, assets.images.get(t)?.image()?)));
        let masks: HashMap<&str, std::sync::Arc<image::RgbaImage>> = masks.collect();
        let cells = crate::scene::sampling::samplings(scene, assets);
        let pixels = |id: &str| masks.get(id).map(|i| (i.width(), i.height(), i.as_raw().as_slice()));
        let sprites = sprites(scene, props);
        let minified: HashMap<String, Image> = sprites
            .iter()
            .flatten()
            .filter(|id| !cells.get(id.as_str()).is_some_and(|s| s.mipmaps.is_some()))
            .filter_map(|id| Some((id.clone(), images.get(id)?)))
            .map(|(id, image)| (id.clone(), r.mipped(image, assets.images.get(&id))))
            .collect();
        let layers = scene.layers().any(|l| l.lighting.is_some() && matches!(l.kind, Kind::Particles { .. }));
        let lamp = super::Lamp { images, white, layers };
        let kits = renders(scene).into_iter().zip(&sprites).map(|((system, layer, render), sprite)| {
            let frames = sprite.as_ref().and_then(|t| cells.get(t)).map_or(&[][..], |c| &c.cells[..]);
            let grid = |t: &str| scene.assets.get(t).and_then(|a| a.atlas).map_or([1, 1], |[a, b]| [b, a]);
            let pixels = sprite.as_deref().and_then(|t| Some((assets.images.get(t)?.image()?, grid(t))));
            let hull = pixels.and_then(|(image, grid)| super::hull::hull(&image, grid));
            let sprite = sprite.as_deref().map(|t| (t, minified.get(t).or_else(|| images.get(t))));
            let crop = sprite.and_then(|s| s.1).map_or([1.0; 2], |i| i.0.crop);
            let frames = cropped(frames, crop);
            let parts = (sprite, &frames[..], hull);
            let mut kit = kit(r, &layouts[2], (system, layer), render, scene, parts, white, srgb);
            super::lamp::light(r, &mut kit, (render, crop), &lamp);
            kit
        });
        let systems: Vec<_> = scene.particles.values().collect();
        let herds = flocks(scene).into_iter().enumerate().filter_map(|(i, f)| {
            let world = systems[f.system].space == Placement::World;
            let bake = Bake::new(scene, i, tier, !gpu, pixels)?;
            let name = |s: &usize| scene.particles.keys().nth(*s).cloned();
            let names = bake.systems.iter().filter_map(name).collect();
            Some(Herd { bake, world, names })
        });
        let filter = wgpu::FilterMode::Linear;
        let sampler = wgpu::SamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        };
        let none = buffer(r, 16, B::STORAGE);
        let mut swarms = Swarms {
            canvas: scene.canvas.size.map(|v| v as f32),
            steps: 0,
            micros: 0,
            created: 0,
            serial: super::lamp::serial(),
            shown: false,
            gpu,
            births: Default::default(),
            profile: false,
            kits: kits.collect(),
            herds: herds.collect(),
            sprites,
            flights: Vec::new(),
            marks: Vec::new(),
            stamp: Stamp::default(),
            module: module(
                r,
                &[
                    reiwand_scene::STAGES_WGSL,
                    PLAIN,
                    PIXEL,
                    include_str!("sprite.wgsl"),
                    include_str!("reach.wgsl"),
                    include_str!("tilt.wgsl"),
                    include_str!("ribbon.wgsl"),
                    include_str!("cord.wgsl"),
                    include_str!("../lamps.wgsl"),
                    include_str!("lit.wgsl"),
                    include_str!("sheen.wgsl"),
                ]
                .join("\n"),
            ),
            layouts,
            compute: None,
            flocking: None,
            twining: None,
            pipelines: HashMap::new(),
            lits: HashMap::new(),
            seen: Vec::new(),
            peeks: Vec::new(),
            blank: super::seen::blank(r),
            bends: Default::default(),
            ribbons: HashMap::new(),
            cords: HashMap::new(),
            sorts: None,
            format,
            sampler: r.device.create_sampler(&sampler),
            looks: Vec::new(),
            lamps: Vec::new(),
            kitted: Vec::new(),
            looked: None,
            bytes: Vec::new(),
            quality: Quality::Q3,
            none,
            maps: Vec::new(),
            stages: HashMap::new(),
            framing: super::stage::framing(&r.device),
            framed: None,
        };
        swarms.maps = Swarms::charts(r, scene, &swarms.herds);
        swarms.prepare(r, gpu);
        drawn.into_iter().chain([&Blend::Normal]).for_each(|b| swarms.pipeline(r, mode(*b, false)));
        let own: Vec<Mode> = swarms.kits.iter().filter_map(|k| k.blend).collect();
        own.into_iter().for_each(|m| swarms.pipeline(r, m));
        Some(swarms)
    }
}

fn cropped(frames: &[[f32; 4]], crop: [f32; 2]) -> Vec<[f32; 4]> {
    match (crop == [1.0; 2], frames) {
        (true, _) => frames.to_vec(),
        (false, []) => vec![[0.0, 0.0, crop[0], crop[1]]],
        (false, _) => frames.iter().map(|f| crate::texture::within(*f, crop)).collect(),
    }
}
