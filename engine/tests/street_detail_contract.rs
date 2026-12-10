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

#[test]
fn cafes_have_valid_curved_geometry_and_clear_world_boundary() {
    let scene = life_engine::street_detail::cafe_terraces();
    assert!(scene.indices.len() > 3000);
    assert_eq!(scene.indices.len() % 3, 0);
    assert!(scene
        .indices
        .iter()
        .all(|i| (*i as usize) < scene.vertices.len()));
    assert!(scene.vertices.iter().any(|v| v.position[1] > 2.4));
    for v in &scene.vertices {
        assert!(v.position.iter().all(|n| n.is_finite()));
        assert!(v.position[2] < -32.0 && v.position[2] > -38.0);
        assert!((6.9..=13.91).contains(&v.position[0].abs()));
        let length = v.normal.iter().map(|n| n * n).sum::<f32>();
        assert!((length - 1.0).abs() < 0.0001);
    }
}
