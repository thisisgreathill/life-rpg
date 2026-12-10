use life_engine::dressing::ocean_drive;

#[test]
fn decoration_is_above_head_height_and_bounded() {
    let scene = ocean_drive();
    assert!(scene.vertices.len() > 10_000);
    assert_eq!(scene.indices.len() % 3, 0);
    for v in &scene.vertices {
        let [x, y, z] = v.position;
        assert!(x.abs() <= 34.0 && z.abs() <= 32.0);
        assert!((2.65..=15.0).contains(&y));
        assert!(v.color.iter().all(|v| (0.0..=1.0).contains(v)));
    }
    for i in scene.indices {
        assert!((i as usize) < scene.vertices.len());
    }
}
