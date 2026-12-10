//! Original Ocean Drive-inspired decorative geometry, in world metres.
//! All new geometry is above pedestrian head height or within building footprints.
use crate::render::Scene;

const STUCCO: u32 = 0xf0e6d2;
const BRONZE: u32 = 0x594c3f;
const GREEN: u32 = 0x51714b;
const LEAF: u32 = 0x79995c;

#[derive(Clone, Copy)]
#[rustfmt::skip]
struct Facade {
    x: f32,
    z: f32,
    turn: u32,
    height: f64,
    theme: u32,
}

#[rustfmt::skip]
const BUILDINGS: [Facade; 8] = [
    Facade { x: -19.5, z: 19.5, turn: 0, height: 9.0, theme: 0 },
    Facade { x: 0.0, z: 19.5, turn: 0, height: 6.5, theme: 1 },
    Facade { x: 19.5, z: 19.5, turn: 0, height: 9.5, theme: 2 },
    Facade { x: -19.5, z: -19.5, turn: 2, height: 9.0, theme: 3 },
    Facade { x: 0.0, z: -19.5, turn: 2, height: 11.8, theme: 4 },
    Facade { x: 19.5, z: -19.5, turn: 2, height: 12.0, theme: 5 },
    Facade { x: -19.5, z: 0.0, turn: 3, height: 6.5, theme: 6 },
    Facade { x: 19.5, z: 0.0, turn: 1, height: 11.5, theme: 7 },
];

fn part(scene: &mut Scene, f: Facade, geometry: [f64; 6], rgb: u32) {
    scene.cuboid(geometry, rgb, [f.x, f.z], f.turn);
}

// Corrugated fabric with a sloped profile, not a flat rectangular canopy.
#[rustfmt::skip]
fn awning(scene: &mut Scene, f: Facade, x: f64, width: f64, y: f64, color: u32) {
    let stripes = 12;
    let w = width / f64::from(stripes);
    for i in 0..stripes {
        let rgb = if i % 2 == 0 { color } else { STUCCO };
        for j in 0..8 {
            let t = f64::from(j) / 8.0;
            part(scene, f, [x-width/2.0+(f64::from(i)+0.5)*w, y-0.36*t, -5.06-0.12*f64::from(j), w, 0.055, 0.125], rgb);
        }
        part(scene, f, [x-width/2.0+(f64::from(i)+0.5)*w, y-0.48, -5.96, w, 0.17, 0.07], rgb);
    }
    for side in [-1.0, 1.0] {
        part(scene, f, [x+side*(width/2.0-0.06), y-0.42, -5.45, 0.045, 0.045, 0.9], BRONZE);
    }
}

// Rooftop landscaping; distinct sizes/colors make the skyline less repetitive.
#[rustfmt::skip]
fn planter(scene: &mut Scene, f: Facade, x: f64, z: f64, y: f64) {
    part(scene,f,[x,y,z,1.28,0.36,0.6],0xb98a69);
    part(scene,f,[x,y+0.31,z,1.22,0.08,0.54],0x594c37);
    for i in 0..5 {
        let dx = (f64::from(i)-2.0)*0.21;
        part(scene,f,[x+dx,y+0.37,z,0.25,0.32+0.06*f64::from(i%3),0.36],if i%2==0 {GREEN} else {LEAF});
    }
}

#[rustfmt::skip]
pub fn ocean_drive() -> Scene {
    let mut scene = Scene::default();
    for f in BUILDINGS {
        let h = f.height;
        let accent = [0x376c72,0xbc7553,0x537d78,0xb99655,0x5b7c88,0x566574,0x7b9865,0x937b63][f.theme as usize];
        // Individual storefront shades. Centered door and clear 2.65m headroom preserved.
        for x in [-3.32,3.32] {
            awning(&mut scene,f,x,2.5,3.15,accent);
        }
        // Vary the roof silhouette per building instead of repeating the same cap.
        match f.theme {
            0 | 6 => {
                // Open timber pergola and planted roof terrace.
                for x in [-3.5,3.5] {
                    for z in [-2.8,2.8] {
                        part(&mut scene,f,[x,h+0.28,z,0.15,2.0,0.15],BRONZE);
                    }
                    part(&mut scene,f,[x,h+2.28,0.0,0.18,0.18,5.8],BRONZE);
                }
                for i in -5..=5 {
                    part(&mut scene,f,[0.0,h+2.46,f64::from(i)*0.52,7.15,0.12,0.12],0x94765c);
                }
                for x in [-3.8,0.0,3.8] { planter(&mut scene,f,x,-3.9,h+0.3); }
            }
            1 => {
                // Low terracotta shopping pavilion with recessed rooftop glazing.
                part(&mut scene,f,[0.0,h+0.02,0.0,8.2,0.68,6.4],0xc19277);
                part(&mut scene,f,[0.0,h+0.70,0.0,8.65,0.16,6.8],STUCCO);
                for x in [-3.8,3.8] { planter(&mut scene,f,x,-3.8,h+0.05); }
            }
            2 | 3 | 7 => {
                // Stepped Art Deco crown and vertical fluting in restrained pastel tones.
                let rise = if f.theme==2 {1.35} else {0.75};
                part(&mut scene,f,[0.0,h+0.02,0.2,6.8,rise,3.8],accent);
                part(&mut scene,f,[0.0,h+rise,0.2,5.4,0.23,3.2],STUCCO);
                part(&mut scene,f,[0.0,h+rise+0.23,0.2,3.8,0.55,2.6],accent);
                for i in -4..=4 {
                    part(&mut scene,f,[f64::from(i)*0.36,h+0.15,-1.74,0.10,rise-0.13,0.13],STUCCO);
                }
                for x in [-4.65,4.65] {
                    part(&mut scene,f,[x,3.2,-5.13,0.19,h-3.2,0.12],accent);
                }
            }
            _ => {
                // Modern roof pavilion with dark glazing and horizontal sun louvers.
                part(&mut scene,f,[0.0,h+0.7,0.0,5.4,1.85,3.8],0x405965);
                for i in 0..6 {
                    part(&mut scene,f,[0.0,h+0.8+f64::from(i)*0.29,-1.97,5.58,0.07,0.18],STUCCO);
                }
                part(&mut scene,f,[0.0,h+2.55,0.0,5.9,0.15,4.2],accent);
                for x in [-3.8,3.8] { planter(&mut scene,f,x,-3.9,h+0.02); }
            }
        }
    }
    scene
}
