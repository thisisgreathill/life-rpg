use life_engine::glb::{coastal_facade, parse, Error, FACADE_NODES};

fn fixture() -> Vec<u8> {
    let mut data = b"glTF".to_vec();
    data.extend(2_u32.to_le_bytes());
    data.extend(24_u32.to_le_bytes());
    data.extend(4_u32.to_le_bytes());
    data.extend(0x4e4f534a_u32.to_le_bytes());
    data.extend(b"{}  ");
    data
}

#[test]
fn rejects_invalid_container_boundaries() {
    let data = fixture();
    assert_eq!(parse(&data).unwrap().json, "{}");
    for len in 0..data.len() {
        assert!(parse(&data[..len]).is_err());
    }
    let mut broken = data.clone();
    broken[4] = 1;
    assert_eq!(parse(&broken).unwrap_err(), Error::Header);
    broken = data.clone();
    broken[12] = 3;
    assert_eq!(parse(&broken).unwrap_err(), Error::Chunk);
    broken = data;
    broken[20] = 0xff;
    assert_eq!(parse(&broken).unwrap_err(), Error::Json);
}

#[test]
fn reads_real_embedded_poly_haven_asset() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../internal/web/city/assets/urban-facade-c005a75d1636");
    let mut bytes = Vec::new();
    for i in 0..8 {
        bytes.extend(std::fs::read(dir.join(format!("{i:03}.part"))).unwrap());
    }
    assert_eq!(bytes.len(), 6_317_872);
    let glb = parse(&bytes).unwrap();
    assert!(glb.bin.is_some_and(|b| !b.is_empty()));
    for name in FACADE_NODES {
        assert!(glb.json.contains(name), "missing expected name {name}");
    }
    println!(
        "GLB bytes={}, JSON bytes={}, BIN bytes={}",
        bytes.len(),
        glb.json.len(),
        glb.bin.unwrap().len()
    );
}

#[test]
fn imported_facade_instances_match_legacy_layout() {
    let instances = coastal_facade(9.0, 3).unwrap();
    assert_eq!(instances.len(), 27);
    for (node, count) in [8, 8, 1, 1, 9].into_iter().enumerate() {
        assert_eq!(
            instances.iter().filter(|p| p.node == node as u32).count(),
            count
        );
    }
    assert_eq!(instances[0].position, [-5.0, 0.001, -5.0]);
    assert_eq!(instances[2].node, 2);
    assert!((instances[2].position[0] + 5.0 / 3.0).abs() < 1e-10);
    assert_eq!(instances[26].position[1], 9.0);
    assert!(coastal_facade(6.5, 2).is_none());
}
