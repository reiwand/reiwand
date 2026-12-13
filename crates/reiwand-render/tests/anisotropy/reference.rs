use super::{BACK, PLACE, SIDE, levels, picture};
use wgpu::TextureFormat::Rgba8UnormSrgb as SRGB;

fn corners() -> [[f32; 2]; 4] {
    let ([sx, sy], degrees) = PLACE;
    let (s, c) = degrees.to_radians().sin_cos();
    let half = SIDE as f32 / 2.0;
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|[u, v]| {
        let (x, y) = ((u - 0.5) * SIDE as f32 * sx, (v - 0.5) * SIDE as f32 * sy);
        let (px, py) = (half + c * x - s * y, half + s * x + c * y);
        [px / half - 1.0, 1.0 - py / half]
    })
}

fn device(name: &str) -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let same = |a: &&wgpu::Adapter| format!("{} ({:?})", a.get_info().name, a.get_info().backend) == name;
    let adapter = adapters.iter().find(same)?;
    if !adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING) {
        eprintln!("skipping: {name} does not filter anisotropically");
        return None;
    }
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn texture(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::Texture {
    let all: Vec<_> = std::iter::once(picture()).chain(levels()).collect();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
        mip_level_count: all.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SRGB,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (k, level) in all.iter().enumerate() {
        let at = wgpu::TexelCopyTextureInfo { mip_level: k as u32, ..texture.as_image_copy() };
        let rows = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4 * level.width()),
            rows_per_image: None,
        };
        let size = wgpu::Extent3d { width: level.width(), height: level.height(), depth_or_array_layers: 1 };
        queue.write_texture(at, level.as_raw(), rows, size);
    }
    texture
}

fn pipeline(device: &wgpu::Device) -> wgpu::RenderPipeline {
    let points: Vec<String> = corners().iter().map(|[x, y]| format!("vec2<f32>({x}, {y})")).collect();
    let source = format!(
        "@group(0) @binding(0) var t: texture_2d<f32>;
        @group(0) @binding(1) var s: sampler;
        struct O {{ @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32> }};
        @vertex fn vs(@builtin(vertex_index) i: u32) -> O {{
            let ps = array<vec2<f32>, 4>({});
            let uv = vec2<f32>(f32(i & 1u), f32(i >> 1u));
            return O(vec4<f32>(ps[i], 0.0, 1.0), uv);
        }}
        @fragment fn fs(o: O) -> @location(0) vec4<f32> {{ return textureSample(t, s, o.uv); }}",
        points.join(", ")
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(SRGB.into())],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

pub fn drawn(name: &str, anisotropy: u16) -> Option<Vec<u8>> {
    let (device, queue) = device(name)?;
    let linear = wgpu::FilterMode::Linear;
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: linear,
        min_filter: linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: anisotropy,
        ..Default::default()
    });
    let (texture, pipeline) = (texture(&device, &queue), pipeline(&device));
    let view = texture.create_view(&Default::default());
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let size = wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 };
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SRGB,
        usage,
        view_formats: &[],
    });
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(SIDE * SIDE * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let back = (f64::from(BACK) / 255.0 + 0.055) / 1.055;
    let back = back.powf(2.4);
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let target = target.create_view(&Default::default());
        let ops = wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color { r: back, g: back, b: back, a: 1.0 }),
            store: wgpu::StoreOp::Store,
        };
        let attachment =
            wgpu::RenderPassColorAttachment { view: &target, depth_slice: None, resolve_target: None, ops };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(attachment)],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..4, 0..1);
    }
    let rows = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * 4), rows_per_image: None };
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &read, layout: rows },
        size,
    );
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).ok()?;
    let data = read.slice(..).get_mapped_range().ok()?;
    Some(data.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect())
}
