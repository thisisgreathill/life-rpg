use life_engine::physics::*;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-8,
        "{actual} != {expected}"
    );
}

fn open(_: f64, _: f64, _: f64) -> bool {
    true
}

#[test]
fn fixed_clock_and_jump_match_legacy() {
    let mut clock = FixedClock::default();
    let mut ticks = 0;
    for _ in 0..60 {
        clock.advance(1.0 / 60.0, |_| ticks += 1);
    }
    assert_eq!(ticks, 120);
    assert_eq!(clock.advance(3.0, |_| {}), 12);
    clock.reset();
    assert_eq!(clock.advance(0.0, |_| {}), 0);
    let mut v = Vertical::default();
    let mut peak: f64 = 0.0;
    for i in 0..240 {
        vertical_step(&mut v, DT, i == 0, 0.0);
        peak = peak.max(v.y);
    }
    near(peak, 0.5923312500000001);
    assert_eq!((v.y, v.vy), (0.0, 0.0));
}

#[test]
fn acceleration_and_braking_match_legacy() {
    let mut v = Car::default();
    for _ in 0..600 {
        car_step(
            &mut v,
            Input {
                throttle: 1.0,
                ..Input::default()
            },
            DT,
            open,
        );
    }
    near(v.z, 28.270663760991457);
    near(v.speed, 8.859949258524821);
    for _ in 0..300 {
        car_step(
            &mut v,
            Input {
                brake: true,
                ..Input::default()
            },
            DT,
            open,
        );
    }
    near(v.z, 31.744038173833886);
    assert_eq!(v.speed, 0.0);
}

#[test]
fn turn_and_reverse_match_legacy() {
    let mut v = Car::default();
    for i in 0..720 {
        let input = Input {
            throttle: if i < 480 { 1.0 } else { -1.0 },
            steer: if i < 240 {
                0.0
            } else if i < 480 {
                0.5
            } else {
                -0.75
            },
            brake: false,
        };
        car_step(&mut v, input, DT, open);
    }
    near(v.x, 9.74847120529061);
    near(v.z, 18.26358208978185);
    near(v.speed, -1.6193402899814948);
    near(v.steer, -0.3984638169221191);
    near(v.heading, 0.9047495874310643);
}

#[test]
fn wall_collision_matches_legacy() {
    let wall = [Rect {
        x: 0.0,
        z: 9.0,
        w: 8.0,
        d: 1.0,
    }];
    let free = |x, z, r| free_circle(x, z, r, &wall, &[], [-100.0, 100.0, -100.0, 100.0]);
    let mut v = Car::default();
    let mut impacts = 0;
    for _ in 0..1200 {
        let result = car_step(
            &mut v,
            Input {
                throttle: 1.0,
                ..Input::default()
            },
            DT,
            free,
        );
        if result.impact > 0.0 {
            impacts += 1;
        }
    }
    near(v.z, 6.3799355928141);
    assert_eq!(v.speed, 0.0);
    assert_eq!(impacts, 927);
}

#[test]
fn prop_impulse_matches_legacy() {
    let mut b = Prop {
        position: Point::default(),
        vx: 0.0,
        vz: 0.0,
        mass: 8.0,
    };
    impulse(&mut b, 1.0, 0.0, 30.0);
    for _ in 0..240 {
        prop_step(&mut b, DT, |_, _| true);
    }
    near(b.position.x, 0.9960267830438694);
    assert_eq!((b.vx, b.vz), (0.0, 0.0));
}

#[test]
fn collision_and_sliding_contract() {
    let wall = Rect {
        x: 0.0,
        z: 0.0,
        w: 2.0,
        d: 2.0,
    };
    assert!(circle_rect(1.1, 0.0, 0.2, &wall));
    assert!(!circle_rect(2.0, 0.0, 0.2, &wall));
    let bounds = [-5.0, 5.0, -5.0, 5.0];
    let circles = [Circle {
        x: 3.0,
        z: 3.0,
        r: 0.5,
    }];
    assert!(!free_circle(3.0, 3.0, 0.32, &[], &circles, bounds));
    assert!(!free_circle(4.9, 0.0, 0.32, &[], &[], bounds));
    let mut p = Point { x: 1.5, z: 0.0 };
    let hit = slide(&mut p, -0.4, 0.5, |x, z| {
        free_circle(x, z, 0.32, &[wall], &[], bounds)
    });
    assert_eq!(hit, Hit { x: true, z: false });
    near(p.x, 1.5);
    near(p.z, 0.5);
}
