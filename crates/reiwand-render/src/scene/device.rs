use crate::Renderer;

impl Renderer {
    pub fn software(&self) -> bool {
        self.kind == wgpu::DeviceType::Cpu
    }

    pub fn discrete(&self) -> bool {
        self.kind == wgpu::DeviceType::DiscreteGpu
    }

    pub fn compute(&self) -> bool {
        super::swarm::compute(self)
    }

    pub(crate) fn gpu_class(&self) -> reiwand_scene::Gpu<'_> {
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let total = meminfo
            .lines()
            .find_map(|l| l.strip_prefix("MemTotal:")?.trim().strip_suffix(" kB")?.parse().ok());
        reiwand_scene::Gpu {
            name: &self.name,
            software: self.software(),
            discrete: self.discrete(),
            compute: self.compute(),
            max_texture: self.device.limits().max_texture_dimension_2d,
            memory_mib: total.map_or(0, |kib: u64| kib / 1024),
        }
    }
}
