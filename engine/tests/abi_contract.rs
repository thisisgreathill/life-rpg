use life_engine::abi::*;

#[test]
fn abi_drives_fixed_step_and_collides() {
    assert_eq!(life_abi_version(), 1);
    assert_eq!(life_world_reset(-100.0, 100.0, -100.0, 100.0), 1);
    assert_eq!(life_add_rect(0.0, 9.0, 8.0, 1.0), 1);
    assert_eq!(life_car_reset(0.0, 9.0, 0.0), 0);
    assert_eq!(life_car_reset(0.0, 0.0, 0.0), 1);
    for _ in 0..600 {
        assert_eq!(life_car_advance(1.0 / 60.0, 1.0, 0.0, 0), 2);
    }
    assert!((life_car_state(1) - 6.3799355928141).abs() < 1e-8);
    assert_eq!(life_car_state(2), 0.0);
    assert!(life_car_state(5) > 0.0);
}

#[test]
fn abi_rejects_invalid_inputs_and_handles_dynamic_colliders() {
    assert_eq!(life_world_reset(-5.0, 5.0, -5.0, 5.0), 1);
    assert_eq!(life_world_reset(5.0, -5.0, -5.0, 5.0), 0);
    assert_eq!(life_add_rect(0.0, 0.0, -1.0, 1.0), 0);
    assert_eq!(life_add_circle(f64::NAN, 0.0, 1.0), 0);
    assert_eq!(life_add_circle(0.0, 0.0, 1.0), 1);
    assert_eq!(life_free_circle(0.0, 0.0, 0.32), 0);
    assert_eq!(life_slide_axis(1.5, 0.0, -0.4, 0.5, 0.32, 0), 1.5);
    assert_eq!(life_slide_axis(1.5, 0.0, -0.4, 0.5, 0.32, 1), 0.5);
    life_clear_circles();
    assert_eq!(life_free_circle(0.0, 0.0, 0.32), 1);
    assert_eq!(life_car_advance(f64::NAN, 1.0, 0.0, 0), 0);
    assert!(life_car_state(99).is_nan());
    assert_eq!(life_vertical_reset(0.15), 1);
    let mut peak: f64 = 0.0;
    for i in 0..240 {
        assert_eq!(life_vertical_tick(u32::from(i == 0), 0.15), 1);
        peak = peak.max(life_vertical_state(0));
    }
    assert!((peak - 0.7423312500000001).abs() < 1e-8);
    assert_eq!(life_vertical_state(0), 0.15);
}
