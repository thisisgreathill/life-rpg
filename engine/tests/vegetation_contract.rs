use life_engine::vegetation::palms;

#[test]
fn palm_mesh_is_finite_and_grounded_at_legacy_anchors() {
    let scene = palms();
    assert!(scene.indices.len() > 20_000);
    let anchors: Vec<_> = [-16.8_f32, 16.8]
        .into_iter()
        .flat_map(|x| [-31.0, -28.0, 28.0, 31.0].map(|z| [x, z]))
        .chain([[-4.2, -4.2], [4.2, -4.2]])
        .collect();
    for v in &scene.vertices {
        let [x, y, z] = v.position;
        assert!(v.position.iter().all(|v| v.is_finite()));
        assert!((0.0..=9.0).contains(&y));
        let length = v.normal.iter().map(|v| v * v).sum::<f32>();
        assert!((length - 1.0).abs() < 0.001);
        if y < 2.0 {
            assert!(anchors
                .iter()
                .any(|a| (x - a[0]).hypot(z - a[1]) < 0.3));
        }
    }
    for a in anchors {
        assert!(scene.vertices.iter().any(|v| {
            v.position[1] == 0.0
                && (v.position[0] - a[0]).hypot(v.position[2] - a[1]) < 0.3
        }));
    }
    assert!(scene
        .indices
        .iter()
        .all(|i| (*i as usize) < scene.vertices.len()));
}
