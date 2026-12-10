//! Scalar WASM ABI. No raw pointers, host callbacks or handwritten JS required here.
use crate::physics::{self, Car, Circle, FixedClock, Input, Point, Rect, Vertical};
use std::cell::RefCell;

const MAX_COLLIDERS: usize = 4096;

struct World {
    bounds: [f64; 4],
    rects: Vec<Rect>,
    circles: Vec<Circle>,
    car: Car,
    vertical: Vertical,
    clock: FixedClock,
    impact: f64,
}

impl Default for World {
    fn default() -> Self {
        Self {
            bounds: [-34.0, 34.0, -32.0, 32.0],
            rects: Vec::new(),
            circles: Vec::new(),
            car: Car::default(),
            vertical: Vertical::default(),
            clock: FixedClock::default(),
            impact: 0.0,
        }
    }
}

thread_local! {
    static WORLD: RefCell<World> = RefCell::new(World::default());
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

#[no_mangle]
pub extern "C" fn life_abi_version() -> u32 {
    1
}

#[no_mangle]
pub extern "C" fn life_world_reset(x_min: f64, x_max: f64, z_min: f64, z_max: f64) -> u32 {
    let bounds = [x_min, x_max, z_min, z_max];
    if !finite(&bounds) || x_min >= x_max || z_min >= z_max {
        return 0;
    }
    WORLD.with_borrow_mut(|w| {
        *w = World {
            bounds,
            ..World::default()
        };
    });
    1
}

#[no_mangle]
pub extern "C" fn life_add_rect(x: f64, z: f64, w: f64, d: f64) -> u32 {
    if !finite(&[x, z, w, d]) || w <= 0.0 || d <= 0.0 {
        return 0;
    }
    WORLD.with_borrow_mut(|world| {
        if world.rects.len() >= MAX_COLLIDERS {
            return 0;
        }
        world.rects.push(Rect { x, z, w, d });
        1
    })
}

#[no_mangle]
pub extern "C" fn life_add_circle(x: f64, z: f64, r: f64) -> u32 {
    if !finite(&[x, z, r]) || r <= 0.0 {
        return 0;
    }
    WORLD.with_borrow_mut(|w| {
        if w.circles.len() >= MAX_COLLIDERS {
            return 0;
        }
        w.circles.push(Circle { x, z, r });
        1
    })
}

#[no_mangle]
pub extern "C" fn life_clear_circles() {
    WORLD.with_borrow_mut(|w| w.circles.clear());
}

#[no_mangle]
pub extern "C" fn life_free_circle(x: f64, z: f64, r: f64) -> u32 {
    if !finite(&[x, z, r]) || r <= 0.0 {
        return 0;
    }
    WORLD.with_borrow(|w| {
        u32::from(physics::free_circle(
            x, z, r, &w.rects, &w.circles, w.bounds,
        ))
    })
}

#[no_mangle]
pub extern "C" fn life_car_reset(x: f64, z: f64, heading: f64) -> u32 {
    if !finite(&[x, z, heading]) {
        return 0;
    }
    WORLD.with_borrow_mut(|w| {
        let free = |x, z, r| physics::free_circle(x, z, r, &w.rects, &w.circles, w.bounds);
        if !physics::car_free(x, z, heading, free) {
            return 0;
        }
        w.car = Car {
            x,
            z,
            heading,
            ..Car::default()
        };
        w.clock.reset();
        w.impact = 0.0;
        1
    })
}

#[no_mangle]
pub extern "C" fn life_car_advance(seconds: f64, throttle: f64, steer: f64, brake: u32) -> u32 {
    if !finite(&[seconds, throttle, steer]) || seconds < 0.0 || brake > 1 {
        return 0;
    }
    let input = Input {
        throttle: throttle.clamp(-1.0, 1.0),
        steer: steer.clamp(-1.0, 1.0),
        brake: brake == 1,
    };
    WORLD.with_borrow_mut(|w| {
        let World {
            bounds,
            rects,
            circles,
            car,
            clock,
            impact,
            ..
        } = w;
        *impact = 0.0;
        clock.advance(seconds, |dt| {
            let result = physics::car_step(car, input, dt, |x, z, r| {
                physics::free_circle(x, z, r, rects, circles, *bounds)
            });
            *impact = (*impact).max(result.impact);
        })
    })
}

#[no_mangle]
pub extern "C" fn life_car_state(field: u32) -> f64 {
    WORLD.with_borrow(|w| match field {
        0 => w.car.x,
        1 => w.car.z,
        2 => w.car.speed,
        3 => w.car.steer,
        4 => w.car.heading,
        5 => w.impact,
        _ => f64::NAN,
    })
}

#[no_mangle]
pub extern "C" fn life_vertical_reset(ground: f64) -> u32 {
    if !ground.is_finite() {
        return 0;
    }
    WORLD.with_borrow_mut(|w| w.vertical = Vertical { y: ground, vy: 0.0 });
    1
}

#[no_mangle]
pub extern "C" fn life_vertical_tick(jump: u32, ground: f64) -> u32 {
    if jump > 1 || !ground.is_finite() {
        return 0;
    }
    WORLD.with_borrow_mut(|w| {
        physics::vertical_step(&mut w.vertical, physics::DT, jump == 1, ground);
    });
    1
}

#[no_mangle]
pub extern "C" fn life_vertical_state(field: u32) -> f64 {
    WORLD.with_borrow(|w| match field {
        0 => w.vertical.y,
        1 => w.vertical.vy,
        _ => f64::NAN,
    })
}

#[no_mangle]
pub extern "C" fn life_slide_axis(x: f64, z: f64, dx: f64, dz: f64, r: f64, axis: u32) -> f64 {
    if !finite(&[x, z, dx, dz, r]) || r <= 0.0 || axis > 1 {
        return f64::NAN;
    }
    WORLD.with_borrow(|w| {
        let mut p = Point { x, z };
        physics::slide(&mut p, dx, dz, |x, z| {
            physics::free_circle(x, z, r, &w.rects, &w.circles, w.bounds)
        });
        if axis == 0 {
            p.x
        } else {
            p.z
        }
    })
}

#[no_mangle]
pub extern "C" fn life_street_count() -> u32 {
    crate::street::street_plan().len() as u32
}

#[no_mangle]
pub extern "C" fn life_street_field(index: u32, field: u32) -> f64 {
    let parts = crate::street::street_plan();
    let Some(p) = parts.get(index as usize) else {
        return f64::NAN;
    };
    match field {
        0 => p.kind as u32 as f64,
        1 => p.rect.x,
        2 => p.rect.z,
        3 => p.rect.w,
        4 => p.rect.d,
        _ => f64::NAN,
    }
}

#[no_mangle]
pub extern "C" fn life_building_clear(x: f64, z: f64, w: f64, d: f64) -> u32 {
    u32::from(crate::street::building_clear(&Rect { x, z, w, d }))
}

#[no_mangle]
pub extern "C" fn life_entry_on_sidewalk(x: f64, z: f64) -> u32 {
    u32::from(crate::street::entry_on_sidewalk(x, z))
}

thread_local! {
    static FACADE: RefCell<Vec<crate::architecture::Part>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn life_facade_prepare(family: u32, height: f64, floors: u32) -> u32 {
    let parts = crate::architecture::family_from_id(family)
        .and_then(|family| crate::architecture::plan(family, height, floors));
    FACADE.with_borrow_mut(|cache| {
        *cache = parts.unwrap_or_default();
        cache.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn life_facade_field(index: u32, field: u32) -> f64 {
    FACADE.with_borrow(|parts| {
        parts
            .get(index as usize)
            .and_then(|part| part.geometry.get(field as usize))
            .copied()
            .unwrap_or(f64::NAN)
    })
}

#[no_mangle]
pub extern "C" fn life_facade_color(family: u32, index: u32) -> u32 {
    FACADE.with_borrow(|parts| {
        crate::architecture::family_from_id(family)
            .and_then(|f| {
                parts
                    .get(index as usize)
                    .and_then(|part| crate::architecture::palette(f, part.material))
            })
            .unwrap_or(u32::MAX)
    })
}

#[no_mangle]
pub extern "C" fn life_imported_facade_count(height: f64, floors: u32) -> u32 {
    crate::glb::coastal_facade(height, floors).map_or(0, |parts| parts.len() as u32)
}

#[no_mangle]
pub extern "C" fn life_imported_facade_field(index: u32, field: u32) -> f64 {
    let parts = crate::glb::coastal_facade(9.0, 3).unwrap_or_default();
    let Some(part) = parts.get(index as usize) else {
        return f64::NAN;
    };
    match field {
        0 => f64::from(part.node),
        1..=3 => part.position[(field - 1) as usize],
        4 => part.rotation_y,
        5..=7 => part.scale[(field - 5) as usize],
        _ => f64::NAN,
    }
}
