//! Port of the frozen V0.16 physics contract.
pub const DT: f64 = 1.0 / 120.0;

#[derive(Debug, Default)]
pub struct FixedClock {
    accumulator: f64,
}

impl FixedClock {
    pub fn advance(&mut self, seconds: f64, mut step: impl FnMut(f64)) -> u32 {
        self.accumulator += seconds.clamp(0.0, 0.1);
        let mut n = 0;
        while self.accumulator + 1e-10 >= DT && n < 12 {
            step(DT);
            self.accumulator -= DT;
            n += 1;
        }
        n
    }

    pub fn reset(&mut self) {
        self.accumulator = 0.0;
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Point {
    pub x: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub z: f64,
    pub w: f64,
    pub d: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}

pub fn approach(v: f64, target: f64, delta: f64) -> f64 {
    if v < target {
        (v + delta).min(target)
    } else {
        (v - delta).max(target)
    }
}

pub fn circle_rect(x: f64, z: f64, r: f64, b: &Rect) -> bool {
    let dx = x - x.clamp(b.x - b.w / 2.0, b.x + b.w / 2.0);
    let dz = z - z.clamp(b.z - b.d / 2.0, b.z + b.d / 2.0);
    dx * dx + dz * dz < r * r
}

pub fn free_circle(
    x: f64,
    z: f64,
    r: f64,
    rects: &[Rect],
    circles: &[Circle],
    bounds: [f64; 4],
) -> bool {
    if x - r < bounds[0] || x + r > bounds[1] || z - r < bounds[2] || z + r > bounds[3] {
        return false;
    }
    !rects.iter().any(|b| circle_rect(x, z, r, b))
        && !circles.iter().any(|b| (x - b.x).hypot(z - b.z) < r + b.r)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub x: bool,
    pub z: bool,
}

pub fn slide(p: &mut Point, dx: f64, dz: f64, free: impl Fn(f64, f64) -> bool) -> Hit {
    let hit_x = !free(p.x + dx, p.z);
    if !hit_x {
        p.x += dx;
    }
    let hit_z = !free(p.x, p.z + dz);
    if !hit_z {
        p.z += dz;
    }
    Hit { x: hit_x, z: hit_z }
}

pub fn car_free(x: f64, z: f64, heading: f64, free: impl Fn(f64, f64, f64) -> bool) -> bool {
    [-1.2, 0.0, 1.2].iter().all(|offset| {
        free(
            x + heading.sin() * offset,
            z + heading.cos() * offset,
            0.92,
        )
    })
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Car {
    pub x: f64,
    pub z: f64,
    pub speed: f64,
    pub steer: f64,
    pub heading: f64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Input {
    pub throttle: f64,
    pub steer: f64,
    pub brake: bool,
}

#[derive(Debug)]
pub struct CarResult {
    pub impact: f64,
    pub accel: f64,
}

// JS Math.sign(0) is zero; Rust signum(0) is not.
fn sign(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v.signum()
    }
}

pub fn car_step(
    v: &mut Car,
    input: Input,
    dt: f64,
    free: impl Fn(f64, f64, f64) -> bool,
) -> CarResult {
    let prev = v.speed;
    let opposite = input.throttle != 0.0
        && sign(v.speed) != sign(input.throttle)
        && v.speed.abs() > 0.25;
    let acceleration = if opposite {
        -sign(v.speed) * 7.5
    } else if input.throttle > 0.0 {
        3.8 * (1.0 - v.speed.max(0.0) / 25.0)
    } else if input.throttle < 0.0 {
        -2.5 * (1.0 - (-v.speed).max(0.0) / 6.0)
    } else {
        0.0
    };
    let rolling = 0.48 + 0.018 * v.speed * v.speed;
    v.speed += acceleration * dt;
    v.speed = approach(v.speed, 0.0, rolling * dt);
    if input.brake {
        v.speed = approach(v.speed, 0.0, 10.0 * dt);
    }
    if opposite && sign(prev) != sign(v.speed) {
        v.speed = 0.0;
    }
    v.speed = v.speed.clamp(-5.5, 24.0);
    let steer_limit = 0.57 / (1.0 + v.speed.abs() * 0.045);
    v.steer = approach(v.steer, input.steer * steer_limit, dt * 2.8);
    let yaw = v.speed / 2.62 * v.steer.tan() * dt;
    let heading = v.heading + yaw;
    let x = v.x + (v.heading + yaw / 2.0).sin() * v.speed * dt;
    let z = v.z + (v.heading + yaw / 2.0).cos() * v.speed * dt;
    let mut impact = 0.0;
    if car_free(x, z, heading, free) {
        v.x = x;
        v.z = z;
        v.heading = heading;
    } else {
        impact = v.speed.abs();
        v.speed = 0.0;
        v.steer *= 0.65;
    }
    CarResult {
        impact,
        accel: (v.speed - prev) / dt,
    }
}

#[derive(Debug, Default)]
pub struct Vertical {
    pub y: f64,
    pub vy: f64,
}

pub fn vertical_step(v: &mut Vertical, dt: f64, jump: bool, ground: f64) {
    if jump && v.y <= ground + 0.001 && v.vy <= 0.0 {
        v.vy = 3.45;
    }
    v.vy -= 9.81 * dt;
    v.y += v.vy * dt;
    if v.y < ground {
        v.y = ground;
        v.vy = 0.0;
    }
}

#[derive(Debug)]
pub struct Prop {
    pub position: Point,
    pub vx: f64,
    pub vz: f64,
    pub mass: f64,
}

pub fn impulse(body: &mut Prop, dx: f64, dz: f64, strength: f64) {
    let l = dx.hypot(dz);
    if l > 0.001 {
        let s = (strength / body.mass.max(1.0)).min(6.0);
        body.vx += dx / l * s;
        body.vz += dz / l * s;
    }
}

pub fn prop_step(b: &mut Prop, dt: f64, free: impl Fn(f64, f64) -> bool) {
    let hit = slide(&mut b.position, b.vx * dt, b.vz * dt, free);
    if hit.x {
        b.vx *= -0.22;
    }
    if hit.z {
        b.vz *= -0.22;
    }
    let f = (-dt * 3.8).exp();
    b.vx *= f;
    b.vz *= f;
    if b.vx.hypot(b.vz) < 0.025 {
        b.vx = 0.0;
        b.vz = 0.0;
    }
}
