//! Renderer-neutral geometry for the Rust GPU migration.
use crate::architecture::{self, Family};
use crate::street::{self, Kind};

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

#[derive(Debug, Default)]
pub struct Scene {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
pub struct Building {
    pub family: Family,
    pub height: f64,
    pub floors: u32,
    pub x: f32,
    pub z: f32,
    pub quarter_turns: u32,
}

fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn color(rgb: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| srgb_to_linear(((rgb >> shift) & 255) as f32 / 255.0))
}

fn rotate([x, y, z]: [f32; 3], quarter_turns: u32) -> [f32; 3] {
    match quarter_turns % 4 {
        0 => [x, y, z],
        1 => [z, y, -x],
        2 => [-x, y, -z],
        _ => [-z, y, x],
    }
}

impl Scene {
    pub fn append(&mut self, other: Self) {
        let base = self.vertices.len() as u32;
        self.vertices.extend(other.vertices);
        self.indices
            .extend(other.indices.into_iter().map(|i| base + i));
    }

    // Each face has independent vertices for sharp normals; triangles wind outward.
    #[rustfmt::skip]
    pub(crate) fn cuboid(&mut self, geometry: [f64; 6], rgb: u32, offset: [f32; 2], rotation: u32) {
        let [x, y, z, w, h, d] = geometry.map(|v| v as f32);
        let (a, b, c, e, f, g) = (x-w/2.0, x+w/2.0, y, y+h, z-d/2.0, z+d/2.0);
        let faces = [
            ([ 0.0, 0.0,-1.0], [[b,c,f],[a,c,f],[a,e,f],[b,e,f]]),
            ([ 0.0, 0.0, 1.0], [[a,c,g],[b,c,g],[b,e,g],[a,e,g]]),
            ([-1.0, 0.0, 0.0], [[a,c,f],[a,c,g],[a,e,g],[a,e,f]]),
            ([ 1.0, 0.0, 0.0], [[b,c,g],[b,c,f],[b,e,f],[b,e,g]]),
            ([ 0.0, 1.0, 0.0], [[a,e,g],[b,e,g],[b,e,f],[a,e,f]]),
            ([ 0.0,-1.0, 0.0], [[a,c,f],[b,c,f],[b,c,g],[a,c,g]]),
        ];
        let color = color(rgb);
        for (normal, corners) in faces {
            let base = self.vertices.len() as u32;
            let normal = rotate(normal, rotation);
            for p in corners {
                let mut position = rotate(p, rotation);
                position[0] += offset[0];
                position[2] += offset[1];
                self.vertices.push(Vertex { position, normal, color });
            }
            self.indices.extend([base, base+1, base+2, base, base+2, base+3]);
        }
    }

    pub fn city(buildings: &[Building]) -> Option<Self> {
        Self::city_with_import(buildings, None)
    }

    pub fn city_with_import(buildings: &[Building], imported: Option<usize>) -> Option<Self> {
        if buildings.len() > 128 {
            return None;
        }
        let mut scene = Self::default();
        scene.cuboid([0.0, -0.3, 0.0, 82.0, 0.28, 76.0], 0x78917e, [0.0; 2], 0);
        for part in street::street_plan() {
            let (y, height, rgb) = match part.kind {
                Kind::Asphalt => (0.004, 0.035, 0x53565a),
                Kind::Sidewalk => (0.0, 0.14, 0xb6afa0),
                Kind::Curb => (0.0, 0.15, 0xc8c0b3),
                Kind::Edge => (0.043, 0.008, 0xc4c0ad),
                Kind::Dash => (0.043, 0.008, 0xd6d1bd),
                Kind::Crosswalk => (0.043, 0.008, 0xe1dbcb),
            };
            let r = part.rect;
            scene.cuboid([r.x, y, r.z, r.w, height, r.d], rgb, [0.0; 2], 0);
        }
        for (index, b) in buildings.iter().enumerate() {
            if !b.x.is_finite() || !b.z.is_finite() || b.quarter_turns > 3 {
                return None;
            }
            for p in architecture::plan(b.family, b.height, b.floors)? {
                if imported == Some(index)
                    && !matches!(
                        p.tag,
                        "foundation"
                            | "rear"
                            | "side"
                            | "slab"
                            | "roof"
                            | "side-window"
                            | "side-sill"
                            | "parapet"
                            | "ac"
                            | "vent"
                    )
                {
                    continue;
                }
                scene.cuboid(
                    p.geometry,
                    architecture::palette(b.family, p.material)?,
                    [b.x, b.z],
                    b.quarter_turns,
                );
            }
        }
        Some(scene)
    }
}
