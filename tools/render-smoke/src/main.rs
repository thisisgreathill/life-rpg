mod gpu;
mod import;
mod scene;

use life_engine::render::Scene;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 384;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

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
    gpu::encode(
        gpu::Frame {
            device: &device,
            queue: &queue,
            color_view: &color_view,
            depth_view: &depth_view,
            format: FORMAT,
        },
        scene,
        materials,
        camera,
        &mut encoder,
    );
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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../internal/web/city/assets/urban-facade-c005a75d1636");
    let mut bytes = Vec::new();
    for i in 0..8 {
        bytes.extend(std::fs::read(dir.join(format!("{i:03}.part"))).expect("asset chunk"));
    }
    let (scene, mut materials) = scene::load_city(&bytes);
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
