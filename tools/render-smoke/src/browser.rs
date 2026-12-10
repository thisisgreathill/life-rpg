use crate::{gpu, scene};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, Response};

thread_local! {
    static GPU_FAILED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FRAME_LOOP: RefCell<Option<Closure<dyn FnMut()>>> = const { RefCell::new(None) };
}

fn schedule_frame() -> Result<i32, JsValue> {
    FRAME_LOOP.with_borrow(|slot| {
        let callback = slot
            .as_ref()
            .ok_or_else(|| error("frame loop unavailable"))?;
        web_sys::window()
            .ok_or_else(|| error("window unavailable"))?
            .request_animation_frame(callback.as_ref().unchecked_ref())
    })
}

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
        if let Err(err) = run().await {
            status.set_text_content(Some(&format!("Rust WebGPU unavailable: {err:?}")));
            let _ = status.set_attribute("data-state", "error");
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
    device.on_uncaptured_error(Box::new(|err| {
        GPU_FAILED.with(|failed| failed.set(true));
        if let Some(status) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("status"))
        {
            status.set_text_content(Some(&format!("WebGPU validation: {err}")));
            let _ = status.set_attribute("data-state", "error");
        }
    }));
    device.push_error_scope(wgpu::ErrorFilter::Validation);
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
    let prepared = gpu::Prepared::new(&device, &queue, config.format, &scene, &materials);
    let depth_view = depth.create_view(&Default::default());
    if let Some(err) = device.pop_error_scope().await {
        return Err(error(&format!("GPU setup validation: {err}")));
    }
    let status = document
        .get_element_by_id("status")
        .ok_or_else(|| error("status unavailable"))?;
    let colors =
        crate::browser_readback::sample(&device, &queue, &prepared, &depth_view, &config).await?;
    status.set_attribute("data-gpu-colors", &colors.to_string())?;
    if colors < 40 {
        return Err(error(&format!(
            "offscreen GPU output is blank: {colors} colors"
        )));
    }
    // Validate an actual draw submission before reporting ready.
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let first = surface
        .get_current_texture()
        .map_err(|e| error(&e.to_string()))?;
    let view = first.texture.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    prepared.draw(
        &queue,
        &view,
        &depth_view,
        [34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0],
        &mut encoder,
    );
    queue.submit([encoder.finish()]);
    first.present();
    if let Some(err) = device.pop_error_scope().await {
        return Err(error(&format!("GPU draw validation: {err}")));
    }
    let mut frames = 0_u32;
    let callback = Closure::<dyn FnMut()>::new(move || {
        if GPU_FAILED.with(|failed| failed.get()) {
            return;
        }
        // Keep the surface, device and resources alive for the page lifetime.
        let _instance = &instance;
        let _depth = &depth;
        let frame = match surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                surface.configure(&device, &config);
                let _ = schedule_frame();
                return;
            }
            Err(err) => {
                status.set_text_content(Some(&format!("WebGPU frame error: {err}")));
                let _ = status.set_attribute("data-state", "error");
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        prepared.draw(
            &queue,
            &view,
            &depth_view,
            [34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0],
            &mut encoder,
        );
        queue.submit([encoder.finish()]);
        frame.present();
        frames = frames.saturating_add(1);
        if frames == 3 {
            status.set_text_content(Some("Rust WebGPU frame rendered"));
            let _ = status.set_attribute("data-state", "ready");
        }
        let _ = schedule_frame();
    });
    FRAME_LOOP.with_borrow_mut(|slot| *slot = Some(callback));
    schedule_frame()?;
    Ok(())
}
