use life_engine::camera::OrbitCamera;

#[test]
fn default_camera_matches_verified_render() {
    let actual = OrbitCamera::default().uniform();
    for (a, b) in actual
        .into_iter()
        .zip([34.0, 26.0, -48.0, 2.0, 0.0, 2.0, 0.0, 0.0])
    {
        assert!((a - b).abs() < 1e-4);
    }
}

#[test]
fn input_changes_view_without_invalid_camera_state() {
    let mut camera = OrbitCamera::default();
    let initial = camera.uniform();
    camera.orbit(0.5, 0.2);
    assert_ne!(camera.uniform(), initial);
    camera.zoom(0.5);
    camera.pan(1.0, 2.0);
    let moved = camera.uniform();
    assert_ne!(moved, initial);
    camera.orbit(f32::NAN, 0.1);
    camera.zoom(f32::INFINITY);
    camera.pan(1.0, f32::NAN);
    assert_eq!(camera.uniform(), moved);
    for _ in 0..100 {
        camera.orbit(1e30, -1e30);
        camera.pan(1e30, -1e30);
        camera.zoom(0.001);
    }
    let u = camera.uniform();
    assert!(u.iter().all(|v| v.is_finite()));
    assert!(u[4].abs() <= 30.0 && u[6].abs() <= 28.0);
    let distance =
        ((u[0] - u[4]).powi(2) + (u[1] - u[5]).powi(2) + (u[2] - u[6]).powi(2)).sqrt();
    assert!((distance - 8.0).abs() < 1e-4);
}
