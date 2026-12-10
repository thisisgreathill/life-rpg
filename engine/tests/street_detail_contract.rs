use life_engine::street_detail::{surfaces, waterfront};

#[test]
fn surface_geometry_is_flat_and_deterministic() {
    let a = surfaces();
    let b = surfaces();
    assert!(a.indices.len() > 1000);
    assert_eq!(a.indices, b.indices);
    assert_eq!(a.vertices.len(), b.vertices.len());
    for (v, w) in a.vertices.iter().zip(&b.vertices) {
        assert_eq!(v.position, w.position);
        assert_eq!(v.color, w.color);
        assert_eq!(v.normal, [0.0, 1.0, 0.0]);
        assert!((0.040..=0.142).contains(&v.position[1]));
        assert!(v.position[0].abs() <= 39.0 && v.position[2].abs() <= 36.0);
    }
    assert!(a.indices.iter().all(|i| (*i as usize) < a.vertices.len()));
}

#[test]
fn solid_waterfront_props_stay_outside_playable_bounds() {
    let scene = waterfront();
    assert!(!scene.vertices.is_empty());
    for v in &scene.vertices {
        assert!(v.position[2] < -32.0 && v.position[2] > -38.0);
        assert!(v.position[0].abs() < 34.0);
    }
}
