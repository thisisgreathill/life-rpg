//! Export the original Rust decorative geometry as a self-contained glTF 2.0 binary.
use life_engine::dressing::ocean_drive;
use std::{env, fs};

fn main() {
    let destination = env::args().nth(1).expect("output GLB path");
    let mut scene = ocean_drive();
    scene.append(life_engine::vegetation::palms());
    scene.append(life_engine::street_detail::surfaces());
    scene.append(life_engine::street_detail::waterfront());
    let count = scene.vertices.len();
    let mut bin = Vec::new();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for v in &scene.vertices {
        for i in 0..3 {
            min[i] = min[i].min(v.position[i]);
            max[i] = max[i].max(v.position[i]);
        }
        for value in v.position.into_iter().chain(v.normal).chain(v.color) {
            bin.extend(value.to_le_bytes());
        }
    }
    let vertex_bytes = bin.len();
    for index in &scene.indices {
        bin.extend(index.to_le_bytes());
    }
    let index_bytes = bin.len() - vertex_bytes;
    let size = bin.len();
    let indices = scene.indices.len();
    let mut json = format!(
        r#"{{"asset":{{"version":"2.0","generator":"Life RPG Rust Ocean Drive"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"name":"Ocean Drive details"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"COLOR_0":2}},"indices":3,"material":0}}]}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorFactor":[1,1,1,1],"roughnessFactor":0.8,"metallicFactor":0}}}}],"buffers":[{{"byteLength":{size}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":{vertex_bytes},"byteStride":36,"target":34962}},{{"buffer":0,"byteOffset":{vertex_bytes},"byteLength":{index_bytes},"target":34963}}],"accessors":[{{"bufferView":0,"byteOffset":0,"componentType":5126,"count":{count},"type":"VEC3","min":{min:?},"max":{max:?}}},{{"bufferView":0,"byteOffset":12,"componentType":5126,"count":{count},"type":"VEC3"}},{{"bufferView":0,"byteOffset":24,"componentType":5126,"count":{count},"type":"VEC3"}},{{"bufferView":1,"componentType":5125,"count":{indices},"type":"SCALAR"}}]}}"#
    )
    .into_bytes();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let mut glb = Vec::new();
    glb.extend(b"glTF");
    glb.extend(2_u32.to_le_bytes());
    glb.extend(((28 + json.len() + bin.len()) as u32).to_le_bytes());
    glb.extend((json.len() as u32).to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(json);
    glb.extend((bin.len() as u32).to_le_bytes());
    glb.extend(b"BIN\0");
    glb.extend(bin);
    fs::write(destination, &glb).expect("write generated GLB");
    println!(
        "Ocean Drive: {count} vertices, {} triangles, {} bytes",
        indices / 3,
        glb.len()
    );
}
