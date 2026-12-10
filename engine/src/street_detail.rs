//! Metric street surface details and non-traversable waterfront furniture.
use crate::render::{color, Scene, Vertex};
use crate::street::{street_plan, Kind};
use std::f32::consts::TAU;

fn rect(scene: &mut Scene, bounds: [f32; 4], y: f32, rgb: u32) {
    let [x, z, w, d] = bounds;
    let color = color(rgb);
    let base = scene.vertices.len() as u32;
    for position in [
        [x - w / 2.0, y, z + d / 2.0],
        [x + w / 2.0, y, z + d / 2.0],
        [x + w / 2.0, y, z - d / 2.0],
        [x - w / 2.0, y, z - d / 2.0],
    ] {
        scene.vertices.push(Vertex {
            position,
            normal: [0.0, 1.0, 0.0],
            color,
        });
    }
    scene
        .indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn disc(scene: &mut Scene, center: [f32; 3], radius: f32, rgb: u32) {
    let base = scene.vertices.len() as u32;
    let color = color(rgb);
    scene.vertices.push(Vertex {
        position: center,
        normal: [0.0, 1.0, 0.0],
        color,
    });
    for i in 0..24 {
        let a = i as f32 * TAU / 24.0;
        scene.vertices.push(Vertex {
            position: [
                center[0] + radius * a.cos(),
                center[1],
                center[2] + radius * a.sin(),
            ],
            normal: [0.0, 1.0, 0.0],
            color,
        });
    }
    for i in 0..24 {
        scene
            .indices
            .extend([base, base + 1 + (i + 1) % 24, base + 1 + i]);
    }
}

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 16_777_216.0
}

/// Surface overlays are millimetres above the existing road/paving, not obstacles.
#[rustfmt::skip]
pub fn surfaces() -> Scene {
    let mut scene = Scene::default();
    let mut seed = 0x19a0_2026;
    for p in street_plan() {
        let [x,z,w,d] = [p.rect.x,p.rect.z,p.rect.w,p.rect.d].map(|v| v as f32);
        match p.kind {
            Kind::Sidewalk => {
                let vertical = d > w;
                let length = if vertical {d} else {w};
                let width = if vertical {w} else {d};
                let count = (length/0.62).floor() as u32;
                for i in 1..count {
                    let t = -length/2.0+i as f32*length/count as f32;
                    let b = if vertical {[x,z+t,width-0.035,0.014]} else {[x+t,z,0.014,width-0.035]};
                    rect(&mut scene,b,0.1415,0x8e8981);
                }
                if length > 2.0 {
                    let b=if vertical {[x,z,0.014,length-0.04]} else {[x,z,length-0.04,0.014]};
                    rect(&mut scene,b,0.142,0x938d84);
                }
            }
            Kind::Asphalt => {
                let vertical = d>w;
                let length = if vertical {d} else {w};
                // Sparse tar repairs at the lane shoulders; never cover center lines.
                for i in 0..(length/1.7) as u32 {
                    let t = -length/2.0+0.45+random(&mut seed)*(length-0.9);
                    let side=if i%2==0 {-1.0} else {1.0};
                    let s=side*(1.35+random(&mut seed)*0.75);
                    let a=0.12+random(&mut seed)*0.22;
                    let b=0.35+random(&mut seed)*0.48;
                    let bounds=if vertical {[x+s,z+t,a,b]} else {[x+t,z+s,b,a]};
                    rect(&mut scene,bounds,0.0405,[0x484a49,0x60615e,0x4e5050][i as usize%3]);
                }
                // Flush maintenance covers away from crossings.
                for t in [-0.32,0.27] {
                    let c=if vertical {[x+1.1,0.041,z+t*length]} else {[x+t*length,0.041,z+1.1]};
                    disc(&mut scene,c,0.31,0x5c5c57);
                    disc(&mut scene,[c[0],0.042,c[2]],0.268,0x353b3b);
                    for i in -3..=3 {
                        let dz=i as f32*0.066;
                        let width=2.0*(0.24_f32.powi(2)-dz.powi(2)).sqrt();
                        rect(&mut scene,[c[0],c[2]+dz,width,0.012],0.043,0x696b65);
                    }
                }
            }
            Kind::Dash | Kind::Crosswalk => {
                // Small chips on top of existing painted road markings.
                let long_z=d>w;
                let length=if long_z {d} else {w};
                let width=if long_z {w} else {d};
                for i in 0..3 {
                    let t=(random(&mut seed)-0.5)*(length*0.77);
                    let s=(random(&mut seed)-0.5)*width*0.6;
                    let b=if long_z {[x+s,z+t,width*0.24,length*0.04]} else {[x+t,z+s,length*0.04,width*0.24]};
                    rect(&mut scene,b,0.052,if i==0 {0x85847d} else {0x6a6c68});
                }
            }
            _ => {}
        }
    }
    scene
}

/// Decorative seating on the waterfront behind the current world boundary.
/// No solid object is added to a traversable path until collision migration.
#[rustfmt::skip]
pub fn waterfront() -> Scene {
    let mut scene=Scene::default();
    for x in [-24.0_f64,-18.0,-3.0,3.0,18.0,24.0] {
        let z=-35.4;
        let wood=0x927253;
        let iron=0x3d4646;
        // Slatted bench on a low paved platform.
        scene.cuboid([x,-0.019,z,3.1,0.10,1.65],0xb0a99a,[0.0;2],0);
        for dx in [-0.9,0.9] {
            scene.cuboid([x+dx,0.08,z,0.12,0.42,0.44],iron,[0.0;2],0);
            scene.cuboid([x+dx,0.45,z-0.24,0.08,0.55,0.08],iron,[0.0;2],0);
        }
        for i in 0..4 {
            scene.cuboid([x,0.49,z-0.19+i as f64*0.12,2.1,0.055,0.105],wood,[0.0;2],0);
        }
        for i in 0..3 {
            scene.cuboid([x,0.66+i as f64*0.13,z-0.29,2.1,0.095,0.055],wood,[0.0;2],0);
        }
        // Low terracotta planter beside each bench, with varied foliage.
        let px=x+1.45;
        scene.cuboid([px,0.08,z,0.55,0.48,0.55],0xa27658,[0.0;2],0);
        for i in 0..5 {
            let dx=(i as f64-2.0)*0.09;
            scene.cuboid([px+dx,0.55,z,0.15,0.25+(i%3) as f64*0.11,0.32],if i%2==0 {0x567149} else {0x768e59},[0.0;2],0);
        }
    }
    scene.append(cafe_terraces());
    scene
}

/// Round furniture and fabric umbrella profiles with continuous surface normals.
#[rustfmt::skip]
fn tapered(scene: &mut Scene, center: [f32;3], profile: [f32;3], rgb: [u32; 2]) {
    let [x,y,z]=center;
    let [h,r0,r1]=profile;
    let slope = (r0-r1)/h;
    let inv = (1.0+slope*slope).sqrt().recip();
    for i in 0..24 {
        let base = scene.vertices.len() as u32;
        let col = color(rgb[(i/3)%2]);
        for (j,r,dy) in [(i,r0,0.0),(i,r1,h),(i+1,r1,h),(i+1,r0,0.0)] {
            let a = j as f32*TAU/24.0;
            let (s,c) = a.sin_cos();
            scene.vertices.push(Vertex {
                position: [x+r*c,y+dy,z+r*s],
                normal: [c*inv,slope*inv,s*inv],
                color: col,
            });
        }
        scene.indices.extend([base,base+1,base+2,base,base+2,base+3]);
    }
    disc(scene,[x,y+h,z],r1,rgb[0]);
}

/// Two small terrace groups, four tables total, behind the existing world boundary.
/// Decorative only: access and collision activation belong to a future migration.
#[rustfmt::skip]
pub fn cafe_terraces() -> Scene {
    let mut scene=Scene::default();
    let metal=0x3e4545;
    let timber=0x9a7958;
    let canvas=[0xc5b89c,0x6e817b];
    for x in [-12.4_f32,-8.5,8.5,12.4] {
        let z=-35.5_f32;
        let (xx,zz)=(x as f64,z as f64);
        // Paved pad, round table, central weighted foot and umbrella pole.
        scene.cuboid([xx,-0.019,zz,3.0,0.10,3.0],0xb4a798,[0.0;2],0);
        tapered(&mut scene,[x,0.081,z],[0.08,0.34,0.28],[metal;2]);
        tapered(&mut scene,[x,0.161,z],[0.58,0.052,0.043],[metal;2]);
        tapered(&mut scene,[x,0.741,z],[0.055,0.55,0.55],[timber;2]);
        tapered(&mut scene,[x,0.796,z],[1.62,0.025,0.025],[metal;2]);
        tapered(&mut scene,[x,2.16,z],[0.30,1.17,0.045],canvas);
        tapered(&mut scene,[x,2.46,z],[0.05,0.045,0.023],[metal;2]);
        // Two chairs face the table. Their rear rails and slats are actual geometry.
        for side in [-1.0_f64,1.0] {
            let cz=zz+side*0.91;
            for dx in [-0.21,0.21] {
                for dz in [-0.20,0.20] {
                    scene.cuboid([xx+dx,0.081,cz+dz,0.035,0.41,0.035],metal,[0.0;2],0);
                }
                scene.cuboid([xx+dx,0.49,cz+side*0.22,0.035,0.43,0.035],metal,[0.0;2],0);
            }
            for i in 0..5 {
                let dz=-0.20+i as f64*0.10;
                scene.cuboid([xx,0.49,cz+dz,0.48,0.045,0.092],timber,[0.0;2],0);
            }
            for y in [0.65,0.79,0.89] {
                scene.cuboid([xx,y,cz+side*0.22,0.48,0.07,0.036],timber,[0.0;2],0);
            }
        }
    }
    scene
}
