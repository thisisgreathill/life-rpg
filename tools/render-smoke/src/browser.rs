use crate::{gpu, scene};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, Response};

fn error(message: &str) -> JsValue {
    JsValue::from_str(message)
}

#[wasm_bindgen(start)]
pub fn start() {
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(status) = document.get_element_by_id("status") else {
            return;
        };
        let result = run().await;
        match result {
            Ok(()) => {
                status.set_text_content(Some("Rust WebGPU frame rendered"));
                let _ = status.set_attribute("data-state", "ready");
            }
            Err(err) => {
                status.set_text_content(Some(&format!("Rust WebGPU unavailable: {err:?}")));
                let _ = status.set_attribute("data-state", "error");
            }
        }
    });
}

async fn run() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| error("window unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| error("document unavailable"))?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("city")
        .ok_or_else(|| error("canvas unavailable"))?
        .dyn_into()?;
    let response: Response =
        JsFuture::from(window.fetch_with_str("/static/city/assets/urban-facade-c005a75d1636.glb"))
            .await?
            .dyn_into()?;
    if !response.ok() {
        return Err(error("GLB fetch failed"));
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
    if bytes.len() != 6_317_872 {
        return Err(error("invalid curated GLB size"));
    }
    let (scene, materials) = scene::load_city(&bytes);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::BROWSER_WEBGPU,
        ..Default::default()
    });
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|e| error(&e.to_string()))?;
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .ok_or_else(|| error("WebGPU adapter unavailable"))?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default(), None)
        .await
        .map_err(|e| error(&e.to_string()))?;
    let config = surface
        .get_default_config(&adapter, canvas.width(), canvas.height())
        .ok_or_else(|| error("surface configuration unavailable"))?;
    surface.configure(&device, &config);
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("browser depth"),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let frame = surface
        .get_current_texture()
        .map_err(|e| error(&e.to_string()))?;
    let view = frame.texture.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu::encode(
        gpu::Frame {
            device: &device,
            queue: &queue,
            color_view: &view,
            depth_view: &depth_view,
            format: config.format,
        },
        &scene,
        &materials,
        [34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0],
        &mut encoder,
    );
    queue.submit([encoder.finish()]);
    frame.present();
    Ok(())
}
