use life_asset_inspect::inspect;

#[test]
fn curated_facade_decodes_real_geometry_and_embedded_images() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../internal/web/city/assets/urban-facade-c005a75d1636");
    let mut bytes = Vec::new();
    for i in 0..8 {
        bytes.extend(std::fs::read(dir.join(format!("{i:03}.part"))).unwrap());
    }
    let report = inspect(&bytes).unwrap();
    assert_eq!(report.triangles, 8337);
    assert_eq!(report.images, 9);
    assert!(report.vertices > 0);
    assert!(report.textured_materials > 0);
    for name in [
        "wall_window_centered_large_01",
        "window_centered_large_01",
        "wall_door_centered_large_01",
        "door_centered_large_01",
        "cornice_standard_standard_01",
    ] {
        assert!(report.names.contains(name), "missing node {name}");
    }
    println!("{report:?}");
}

#[test]
fn rejects_invalid_file() {
    assert!(inspect(b"not a model").is_err());
}
