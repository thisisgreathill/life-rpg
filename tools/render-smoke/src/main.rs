mod import;

use life_engine::architecture::Family;
use life_engine::render::{Building, Scene};
use wgpu::util::DeviceExt;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 384;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

fn load_city() -> (Scene, import::Materials) {
    let layout: serde_json::Value =
        serde_json::from_str(include_str!("../../../internal/web/city/hero-block.json"))
            .expect("layout JSON");
    let buildings: Vec<_> = layout["placements"]
        .as_array()
        .expect("placements")
        .iter()
        .map(|b| Building {
            family: match b["family"].as_str().expect("family") {
                "coastal" => Family::Coastal,
                "modern" => Family::Modern,
                "deco" => Family::Deco,
                _ => panic!("invalid family"),
            },
            height: b["h"].as_f64().expect("height"),
            floors: b["floors"].as_u64().expect("floors") as u32,
            x: b["x"].as_f64().expect("x") as f32,
            z: b["z"].as_f64().expect("z") as f32,
            quarter_turns: match b["facing"].as_str().unwrap_or("north") {
                "north" => 0,
                "west" => 1,
                "south" => 2,
                "east" => 3,
                _ => panic!("invalid facing"),
            },
        })
        .collect();
    assert_eq!(buildings.len(), 8);
    let imported = layout["placements"]
        .as_array()
        .expect("placements")
        .iter()
        .position(|p| p["id"].as_str() == Some("properties"))
        .expect("Casa Marina");
    let mut scene = Scene::city_with_import(&buildings, Some(imported)).expect("city geometry");
    let materials = import::append(&mut scene, &buildings[imported]);
    (scene, materials)
}

async fn draw(scene: &Scene, materials: &import::Materials, camera: [f32; 8]) -> Vec<u8> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter: true,
            ..Default::default()
        })
        .await
        .expect("software Vulkan adapter");
    println!("adapter: {:?}", adapter.get_info());
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default(), None)
        .await
        .expect("device");
    let vertex_bytes: Vec<u8> = scene
        .vertices
        .iter()
        .zip(&materials.attributes)
        .flat_map(|(v, m)| {
            v.position
                .into_iter()
                .chain(v.normal)
                .chain(v.color)
                .chain(*m)
        })
        .flat_map(f32::to_le_bytes)
        .collect();
    let index_bytes: Vec<u8> = scene.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
    let vertex = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("city vertices"),
        contents: &vertex_bytes,
        usage: wgpu::BufferUsages::VERTEX,
    });
    let index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("city indices"),
        contents: &index_bytes,
        usage: wgpu::BufferUsages::INDEX,
    });
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("base color array"),
        size: wgpu::Extent3d {
            width: import::SIZE,
            height: import::SIZE,
            depth_or_array_layers: materials.layers.len() as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (i, layer) in materials.layers.iter().enumerate() {
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &atlas,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: i as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            layer,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(import::SIZE * 4),
                rows_per_image: Some(import::SIZE),
            },
            wgpu::Extent3d {
                width: import::SIZE,
                height: import::SIZE,
                depth_or_array_layers: 1,
            },
        );
    }
    let atlas_view = atlas.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("city shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("city.wgsl").into()),
    });
    let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x2, 4 => Float32x3];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("city pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: 56,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &attributes,
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(FORMAT.into())],
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview: None,
    });
    let camera_bytes: Vec<u8> = camera.into_iter().flat_map(f32::to_le_bytes).collect();
    let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("camera"),
        contents: &camera_bytes,
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let material_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("base color resources"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&atlas_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: camera_buffer.as_entire_binding(),
            },
        ],
    });
    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let texture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let color = texture(
        FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let depth = texture(
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let color_view = color.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(WIDTH * HEIGHT * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("city"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.2,
                        g: 0.35,
                        b: 0.5,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &material_group, &[]);
        pass.set_vertex_buffer(0, vertex.slice(..));
        pass.set_index_buffer(index.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..scene.indices.len() as u32, 0, 0..1);
    }
    encoder.copy_texture_to_buffer(
        wgpu::ImageCopyTexture {
            texture: &color,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::ImageCopyBuffer {
            buffer: &readback,
            layout: wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(WIDTH * 4),
                rows_per_image: Some(HEIGHT),
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        tx.send(result).expect("readback receiver");
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("readback channel").expect("readback map");
    let data = slice.get_mapped_range().to_vec();
    readback.unmap();
    data
}

fn main() {
    let (scene, mut materials) = load_city();
    let start = std::time::Instant::now();
    let pixels = pollster::block_on(draw(
        &scene,
        &materials,
        [34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0],
    ));
    let elapsed = start.elapsed();
    let mut colors = std::collections::BTreeSet::new();
    for px in pixels.chunks_exact(4) {
        colors.insert([px[0], px[1], px[2]]);
    }
    assert!(colors.len() > 12, "blank or trivial render");
    let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
    for px in pixels.chunks_exact(4) {
        ppm.extend_from_slice(&px[..3]);
    }
    std::fs::write("city-preview.ppm", ppm).expect("write preview");
    image::save_buffer(
        "city-preview.png",
        &pixels,
        WIDTH,
        HEIGHT,
        image::ColorType::Rgba8,
    )
    .expect("write PNG preview");
    let closeup = pollster::block_on(draw(
        &scene,
        &materials,
        [-19.5, 4.4, 5.8, 1.55, -19.5, 4.4, 14.5, 0.0],
    ));
    assert_ne!(pixels, closeup, "camera views must differ");
    let closeup_colors: std::collections::BTreeSet<_> = closeup
        .chunks_exact(4)
        .map(|px| [px[0], px[1], px[2]])
        .collect();
    assert!(closeup_colors.len() > 12, "blank facade preview");
    image::save_buffer(
        "facade-preview.png",
        &closeup,
        WIDTH,
        HEIGHT,
        image::ColorType::Rgba8,
    )
    .expect("write facade preview");
    println!("facade view: {} distinct RGB colors", closeup_colors.len());
    // Compare the same camera with white textures. A color-count check alone
    // could pass even if the real facade is occluded or its UVs are broken.
    for layer in &mut materials.layers {
        layer.fill(255);
    }
    let untextured = pollster::block_on(draw(
        &scene,
        &materials,
        [-19.5, 4.4, 5.8, 1.55, -19.5, 4.4, 14.5, 0.0],
    ));
    let changed = closeup
        .chunks_exact(4)
        .zip(untextured.chunks_exact(4))
        .filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 3))
        .count();
    println!("texture contribution: {changed} pixels changed");
    assert!(changed > 100, "real base-color texture not visible");
    println!(
        "rendered {} triangles, {} vertices, {} colors, {:?} including setup/readback",
        scene.indices.len() / 3,
        scene.vertices.len(),
        colors.len(),
        elapsed
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn city_shader_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(include_str!("city.wgsl")).expect("valid WGSL");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("valid shader module");
    }
}
