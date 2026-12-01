use super::item::{Item, Rect, ndc};
use super::paint::Painter;
use super::pipes::Mode;
use super::{Op, Src};
use reiwand_scene::{Affine, Content, EffectDensity, EffectOutput, Within};

impl Painter<'_, '_, '_> {
    pub(crate) fn boxed(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        if d.effects.is_empty() {
            return false;
        }
        let sheeted = matches!(&d.content, Content::Mesh { layer, .. } if self.skins.get(*layer).is_some_and(|s| s.sheeted));
        let list = &self.frame.effects[d.effects.clone()];
        !(sheeted && list.iter().all(|e| e.effect.over == Within::Sheet))
    }

    pub(crate) fn sheet(&mut self, i: usize, layer: &str, named: Option<&str>) {
        if self.sheets.iter().any(|(l, _)| l == layer) {
            return;
        }
        let skins = self.skins;
        let Some(skin) = skins.get(layer) else { return };
        let Some(found) = named.and_then(|t| self.picture(t)).or(skin.own.as_ref()) else { return };
        let (tw, th) = found.size();
        let picture = self.frame.draws[i].layer.effect_density == Some(EffectDensity::Picture);
        let q = if picture { self.frame.quality.density() } else { 1.0 };
        let least = if picture { super::paint::FEWEST } else { 1.0 };
        let side = |v: u32, c: f32| (v as f32 * c * q).ceil().max(least) as u32;
        let size = (side(tw, found.crop[0]), side(th, found.crop[1]));
        let Some(input) = self.acquire(size) else { return };
        let picture = self.ext(found);
        let uv = crate::texture::within([0.0, 0.0, 1.0, 1.0], found.crop);
        let given = [picture, Src::White, Src::Clear];
        self.flat_pass(
            input,
            "fs_texture",
            (uv, [0.0, 0.0, 1.0, f32::from(u8::from(self.srgb))], [0.0; 4]),
            given,
        );
        self.tap(i, || "loaded".to_owned(), picture, !named.is_some_and(|t| self.molds.contains_key(t)));
        self.tap(i, || "sheet before effects".to_owned(), input, false);
        let full = Rect { x: 0.0, y: 0.0, w: size.0 as f32, h: size.1 as f32 };
        let outer = std::mem::replace(&mut self.density, q);
        let screen = self.wide.replace(Some(full));
        let out = self.effects_over(i, input, full, Affine::IDENTITY, Within::Sheet);
        self.wide.set(screen);
        self.density = outer;
        let Some(done) = self.borrow(self.size_of(out), wgpu::TextureFormat::Rgba8UnormSrgb) else {
            self.release(out);
            if out != input {
                self.release(input);
            }
            return;
        };
        let done = Src::Pool(done);
        let same = f32::from(u8::from(self.size_of(out) == size));
        let size = [found.crop[0], found.crop[1], same, f32::from(u8::from(self.srgb))];
        let straight = self.frame.draws[i].layer.effect_output == Some(EffectOutput::Straight);
        let shape = [f32::from(u8::from(straight)), 0.0, 0.0, 0.0];
        self.flat_pass(done, "fs_sheet", ([0.0, 0.0, 1.0, 1.0], size, shape), [out, input, picture]);
        self.tap(i, || "sheet".to_owned(), done, true);
        self.release(out);
        if out != input {
            self.release(input);
        }
        self.sheets.push((layer.to_owned(), done));
        self.ops.push(Op::Skin { k: self.sheets.len() as u32 - 1 });
        self.release(done);
    }

    fn flat_pass(
        &mut self,
        target: Src,
        entry: &'static str,
        (uv, size, shape): ([f32; 4], [f32; 4], [f32; 4]),
        from: [Src; 3],
    ) {
        let (w, h) = self.size_of(target);
        let full = Rect { x: 0.0, y: 0.0, w: w as f32, h: h as f32 };
        let mut item =
            Item { quad: [0.0, 0.0, 1.0, 1.0], uv, size, shape, color: [1.0; 4], ..Item::default() };
        (item.m0, item.m1) = ndc(full, full.affine());
        let slot = self.pool.push(&item);
        self.ops.push(Op::Clear(target, [0.0; 4]));
        self.ops.push(Op::Draw { target, entry, mode: Mode::Replace, slot, tex: from });
    }
}
