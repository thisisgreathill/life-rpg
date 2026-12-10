//! Diagnose GPU draw output independently of browser canvas compositing.
use crate::gpu::Prepared;
use std::collections::BTreeSet;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

pub async fn sample(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    prepared: &Prepared,
    depth_view: &wgpu::TextureView,
    config: &wgpu::SurfaceConfiguration,
) -> Result<usize, JsValue> {
    let size = wgpu::Extent3d {
        width: config.width,
        height: config.height,
        depth_or_array_layers: 1,
    };
    let stride = (size.width * 4).div_ceil(256) * 256;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("browser diagnostic color"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("browser diagnostic readback"),
        size: u64::from(stride) * u64::from(size.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut encoder = device.create_command_encoder(&Default::default());
    prepared.draw(
        queue,
        &view,
        depth_view,
        [34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0],
        &mut encoder,
    );
    encoder.copy_texture_to_buffer(
        wgpu::ImageCopyTexture {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::ImageCopyBuffer {
            buffer: &readback,
            layout: wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: Some(size.height),
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    if let Some(err) = device.pop_error_scope().await {
        return Err(JsValue::from_str(&format!("GPU readback draw: {err}")));
    }
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window unavailable"))?;
    for _ in 0..180 {
        match rx.try_recv() {
            Ok(result) => {
                result.map_err(|e| JsValue::from_str(&e.to_string()))?;
                let bytes = slice.get_mapped_range();
                let mut colors = BTreeSet::new();
                for row in bytes.chunks_exact(stride as usize).step_by(2) {
                    for pixel in row[..(size.width * 4) as usize].chunks_exact(4).step_by(2) {
                        colors.insert([pixel[0], pixel[1], pixel[2]]);
                    }
                }
                drop(bytes);
                readback.unmap();
                return Ok(colors.len());
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                return Err(JsValue::from_str("GPU readback callback dropped"));
            }
        }
        let next = js_sys::Promise::new(&mut |resolve, reject| {
            if let Err(err) = window.request_animation_frame(&resolve) {
                let _ = reject.call1(&JsValue::UNDEFINED, &err);
            }
        });
        JsFuture::from(next).await?;
    }
    Err(JsValue::from_str("GPU readback did not complete"))
}
