use super::super::pipes::{Pipes, STRIDE};
use super::Pool;
use wgpu::BindGroup;

impl Pool {
    pub(crate) fn push<T: bytemuck::Pod>(&mut self, value: &T) -> u32 {
        let offset = self.data.len();
        self.data.extend_from_slice(bytemuck::bytes_of(value));
        let room = std::mem::size_of::<T>().div_ceil(STRIDE as usize) * STRIDE as usize;
        self.data.resize(offset + room.max(STRIDE as usize), 0);
        offset as u32
    }

    pub(crate) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipes: &Pipes,
        frame: &wgpu::Buffer,
    ) {
        let needed = (self.data.len() as u64).max(STRIDE) + STRIDE;
        if self.buffer.as_ref().is_none_or(|b| b.size() < needed) {
            let size = needed.next_power_of_two().max(64 * STRIDE);
            let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("reiwand-scene uniforms"),
                size,
                usage,
                mapped_at_creation: false,
            });
            let group = |layout, items| frame_group(device, (layout, items), (&buffer, frame), pipes, 0);
            self.frame_group = Some((group(&pipes.frame, true), group(&pipes.fx_frame, false)));
            self.buffer = Some(buffer);
            self.groups.clear();
            self.sharp_groups.clear();
            self.created += 3;
        }
        if let Some(buffer) = &self.buffer {
            for &(_, n) in &self.sharp {
                let made = || frame_group(device, (&pipes.frame, true), (buffer, frame), pipes, n);
                self.sharp_groups.entry(n).or_insert_with(made);
            }
            queue.write_buffer(buffer, 0, &self.data);
        }
    }

    pub(crate) fn frame_for(&self, slot: u32) -> Option<&BindGroup> {
        let at = self.sharp.binary_search_by_key(&slot, |(s, _)| *s).ok()?;
        self.sharp_groups.get(&self.sharp[at].1)
    }

    pub(crate) fn frame_groups(&self) -> &(BindGroup, BindGroup) {
        self.frame_group.as_ref().expect("uploaded before encoding")
    }
}

fn frame_group(
    device: &wgpu::Device,
    (layout, items): (&wgpu::BindGroupLayout, bool),
    (buffer, frame): (&wgpu::Buffer, &wgpu::Buffer),
    pipes: &Pipes,
    sharp: u8,
) -> BindGroup {
    let sampler = |s| wgpu::BindingResource::Sampler(s);
    let first = usize::from(sharp).checked_sub(2).map_or(&pipes.sampler, |k| &pipes.sharp[k]);
    let item = wgpu::BufferBinding { buffer, offset: 0, size: wgpu::BufferSize::new(STRIDE) };
    let mut list = vec![
        wgpu::BindGroupEntry { binding: 0, resource: frame.as_entire_binding() },
        wgpu::BindGroupEntry { binding: 1, resource: sampler(first) },
    ];
    let second = if items { wgpu::BindingResource::Buffer(item) } else { sampler(&pipes.wrap) };
    list.push(wgpu::BindGroupEntry { binding: 2, resource: second });
    if items {
        list.push(wgpu::BindGroupEntry { binding: 3, resource: sampler(&pipes.near) });
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &list })
}
