//! Offline semantic validation for the curated self-contained GLB asset.
use gltf::{buffer, image, mesh, Gltf};
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct Report {
    pub nodes: usize,
    pub meshes: usize,
    pub triangles: usize,
    pub vertices: usize,
    pub images: usize,
    pub materials: usize,
    pub textured_materials: usize,
    pub names: BTreeSet<String>,
}

pub fn inspect(bytes: &[u8]) -> Result<Report, String> {
    let gltf = Gltf::from_slice(bytes).map_err(|e| e.to_string())?;
    let blob = gltf.blob.as_deref().ok_or("missing embedded buffer")?;
    for b in gltf.buffers() {
        if !matches!(b.source(), buffer::Source::Bin) || b.length() > blob.len() {
            return Err("unsupported external or truncated buffer".into());
        }
    }
    for view in gltf.views() {
        if view
            .offset()
            .checked_add(view.length())
            .ok_or("view overflow")?
            > blob.len()
        {
            return Err("buffer view outside BIN".into());
        }
    }
    let mut report = Report {
        nodes: gltf.nodes().count(),
        meshes: gltf.meshes().count(),
        triangles: 0,
        vertices: 0,
        images: 0,
        materials: gltf.materials().count(),
        textured_materials: 0,
        names: BTreeSet::new(),
    };
    for node in gltf.nodes() {
        if let Some(name) = node.name() {
            report.names.insert(name.to_owned());
        }
        if node
            .transform()
            .matrix()
            .iter()
            .flatten()
            .any(|v| !v.is_finite())
        {
            return Err("invalid node transform".into());
        }
    }
    for mesh in gltf.meshes() {
        for primitive in mesh.primitives() {
            if primitive.mode() != mesh::Mode::Triangles {
                return Err("non-triangle primitive".into());
            }
            let reader = primitive.reader(|b| {
                if matches!(b.source(), buffer::Source::Bin) {
                    Some(blob)
                } else {
                    None
                }
            });
            let positions = reader.read_positions().ok_or("missing positions")?;
            let count = positions.len();
            if count == 0 || positions.flatten().any(|v| !v.is_finite()) {
                return Err("invalid vertex positions".into());
            }
            report.vertices += count;
            let indices = if let Some(iter) = reader.read_indices() {
                let mut n = 0;
                for index in iter.into_u32() {
                    if index as usize >= count {
                        return Err("index outside vertex buffer".into());
                    }
                    n += 1;
                }
                n
            } else {
                count
            };
            if indices % 3 != 0 {
                return Err("incomplete triangle".into());
            }
            report.triangles += indices / 3;
            if let Some(normals) = reader.read_normals() {
                if normals.len() != count || normals.flatten().any(|v| !v.is_finite()) {
                    return Err("invalid normal buffer".into());
                }
            }
            if let Some(uv) = reader.read_tex_coords(0) {
                let uv = uv.into_f32();
                if uv.len() != count || uv.flatten().any(|v| !v.is_finite()) {
                    return Err("invalid UV buffer".into());
                }
            }
        }
    }
    for img in gltf.images() {
        match img.source() {
            image::Source::View { view, mime_type } => {
                let data = &blob[view.offset()..view.offset() + view.length()];
                let valid = match mime_type {
                    "image/png" => data.starts_with(b"\x89PNG\r\n\x1a\n"),
                    "image/jpeg" => data.starts_with(&[0xff, 0xd8, 0xff]),
                    _ => false,
                };
                if !valid {
                    return Err(format!("invalid embedded image {mime_type}"));
                }
            }
            image::Source::Uri { .. } => return Err("external image URI".into()),
        }
        report.images += 1;
    }
    for mat in gltf.materials() {
        let pbr = mat.pbr_metallic_roughness();
        if pbr.base_color_texture().is_some()
            || pbr.metallic_roughness_texture().is_some()
            || mat.normal_texture().is_some()
            || mat.occlusion_texture().is_some()
        {
            report.textured_materials += 1;
        }
    }
    Ok(report)
}
