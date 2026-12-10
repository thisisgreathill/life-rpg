//! Renderer-independent orbit camera for the city preview.
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub struct OrbitCamera {
    focus: [f32; 3],
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        let delta = [34.0_f32, 24.0, -48.0];
        let distance = delta.iter().map(|v| v * v).sum::<f32>().sqrt();
        Self {
            focus: [0.0, 2.0, 0.0],
            yaw: delta[0].atan2(delta[2]),
            pitch: (delta[1] / distance).asin(),
            distance,
        }
    }
}

impl OrbitCamera {
    pub fn orbit(&mut self, yaw: f32, pitch: f32) {
        if yaw.is_finite() && pitch.is_finite() {
            self.yaw = (self.yaw + yaw.rem_euclid(TAU)).rem_euclid(TAU);
            self.pitch = (self.pitch + pitch).clamp(0.12, 1.40);
        }
    }

    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.distance = (self.distance * factor).clamp(8.0, 110.0);
        }
    }

    pub fn pan(&mut self, right: f32, forward: f32) {
        if right.is_finite() && forward.is_finite() {
            let (sin, cos) = self.yaw.sin_cos();
            let right = right.clamp(-20.0, 20.0);
            let forward = forward.clamp(-20.0, 20.0);
            self.focus[0] = (self.focus[0] + right * cos - forward * sin).clamp(-30.0, 30.0);
            self.focus[2] = (self.focus[2] - right * sin - forward * cos).clamp(-28.0, 28.0);
        }
    }

    pub fn uniform(&self) -> [f32; 8] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        [
            self.focus[0] + self.distance * cp * sy,
            self.focus[1] + self.distance * sp,
            self.focus[2] + self.distance * cp * cy,
            2.0,
            self.focus[0],
            self.focus[1],
            self.focus[2],
            0.0,
        ]
    }
}
