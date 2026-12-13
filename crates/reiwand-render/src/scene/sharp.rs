use super::paint::Painter;
use reiwand_scene::Content;

pub(crate) fn samplers(device: &wgpu::Device) -> Vec<wgpu::Sampler> {
    let linear = wgpu::FilterMode::Linear;
    let one = |n: u16| {
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("reiwand-scene sharp sampler"),
            mag_filter: linear,
            min_filter: linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: n,
            ..Default::default()
        })
    };
    (2..=u16::from(reiwand_scene::MAX_ANISOTROPY)).map(one).collect()
}

impl Painter<'_, '_, '_> {
    pub(crate) fn sharpness(&self, i: usize) -> Option<u8> {
        let Content::Image { asset, .. } = &self.frame.draws[i].content else { return None };
        self.moving(asset).map_or_else(|| self.cell(i).1.and_then(|s| s.sharp), |_| None)
    }
}
