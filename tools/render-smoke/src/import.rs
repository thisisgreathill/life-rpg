//! Curated GLB facade mesh import. Textures are not sampled yet.
use life_engine::glb::{coastal_facade, FACADE_NODES};
use life_engine::render::{Building, Scene, Vertex};

pub fn append(scene: &mut Scene, building: &Building) {
    assert_eq!(building.quarter_turns, 0, "curated north-facing facade only");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../internal/web/city/assets/urban-facade-c005a75d1636");
    let mut bytes = Vec::new();
    for i in 0..8 {
        bytes.extend(std::fs::read(dir.join(format!("{i:03}.part"))).expect("asset chunk"));
    }
    let asset = gltf::Gltf::from_slice(&bytes).expect("curated GLB");
    let blob = asset.blob.as_deref().expect("embedded buffer");
    let instances = coastal_facade(building.height, building.floors).expect("facade dimensions");
    let start = scene.indices.len();
    for instance in instances {
        let name = FACADE_NODES[instance.node as usize];
        let node = asset
            .nodes()
            .find(|node| node.name() == Some(name))
            .expect("named facade node");
        let mesh = node.mesh().expect("mesh");
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|_| Some(blob));
            let positions = reader.read_positions().expect("positions");
            let normals = reader.read_normals().expect("normals");
            assert_eq!(positions.len(), normals.len());
            let count = positions.len();
            let base = scene.vertices.len() as u32;
            let rgba = primitive
                .material()
                .pbr_metallic_roughness()
                .base_color_factor();
            let color = [rgba[0], rgba[1], rgba[2]];
            // Match legacy clone semantics: the named node's local transform is reset.
            // Apply inverse-transpose scaling to normals, then rotate both by pi.
            for (p, n) in positions.zip(normals) {
                let x = instance.position[0] as f32 - p[0] * instance.scale[0] as f32;
                let y = instance.position[1] as f32 + p[1];
                let z = instance.position[2] as f32 - p[2];
                let nx = -n[0] / instance.scale[0] as f32;
                let ny = n[1];
                let nz = -n[2];
                let length = (nx * nx + ny * ny + nz * nz).sqrt();
                assert!(length > 0.0 && length.is_finite());
                scene.vertices.push(Vertex {
                    position: [building.x + x, y, building.z + z],
                    normal: [nx / length, ny / length, nz / length],
                    color,
                });
            }
            if let Some(indices) = reader.read_indices() {
                for index in indices.into_u32() {
                    assert!((index as usize) < count);
                    scene.indices.push(base + index);
                }
            } else {
                scene.indices.extend(base..base + count as u32);
            }
        }
    }
    let triangles = (scene.indices.len() - start) / 3;
    assert_eq!(triangles, 38_945);
    println!("imported 27 facade instances, {triangles} GLB triangles");
}
