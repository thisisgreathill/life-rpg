//! Original low-poly botanical geometry. Replaces the ten legacy palm models
//! at their existing anchors, without changing the playable collision layout.
use crate::render::{color, Scene, Vertex};
use std::f32::consts::TAU;

type Vec3 = [f32; 3];

fn triangle(scene: &mut Scene, a: Vec3, b: Vec3, c: Vec3, rgb: u32, two_sided: bool) {
    let u = std::array::from_fn::<_, 3, _>(|i| b[i] - a[i]);
    let v = std::array::from_fn::<_, 3, _>(|i| c[i] - a[i]);
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
    if length < 1e-7 {
        return;
    }
    let normal = n.map(|v| v / length);
    let color = color(rgb);
    let base = scene.vertices.len() as u32;
    for position in [a, b, c] {
        scene.vertices.push(Vertex {
            position,
            normal,
            color,
        });
    }
    scene.indices.extend([base, base + 1, base + 2]);
    if two_sided {
        let base = scene.vertices.len() as u32;
        for position in [a, c, b] {
            scene.vertices.push(Vertex {
                position,
                normal: normal.map(|v| -v),
                color,
            });
        }
        scene.indices.extend([base, base + 1, base + 2]);
    }
}

#[rustfmt::skip]
fn palm(scene: &mut Scene, x: f32, z: f32, h: f32, phase: f32) {
    let bend = [phase.cos()*0.35, phase.sin()*0.35];
    let ring = |j: u32, i: u32| {
        let t = j as f32/24.0;
        let a = i as f32*TAU/12.0;
        let radius = 0.23-0.105*t + if j%3==0 {0.015} else {0.0};
        [x+bend[0]*t*t+radius*a.cos(),h*t,z+bend[1]*t*t+radius*a.sin()]
    };
    for j in 0..24 {
        for i in 0..12 {
            let a=ring(j,i); let b=ring(j,i+1); let c=ring(j+1,i); let d=ring(j+1,i+1);
            let bark = [0x927659,0xa38a6e,0x79634e,0xb2997e][((j+i/4)%4) as usize];
            triangle(scene,a,c,b,bark,false);
            triangle(scene,b,c,d,bark,false);
        }
    }
    let crown = [x+bend[0],h,z+bend[1]];
    for j in 0..11 {
        let a = phase + j as f32*2.399_963;
        let (sin,cos)=a.sin_cos();
        let len = 2.05+0.45*((j%4) as f32/3.0);
        let rise = 0.7+0.24*(j%3) as f32;
        let arc = |t: f32| [crown[0]+cos*len*t,crown[1]+rise*(std::f32::consts::PI*t).sin()-0.72*t*t,crown[2]+sin*len*t];
        for k in 0..11 {
            let t = (k as f32+0.55)/12.0;
            let p=arc(t);
            let q=arc((t+0.09).min(1.0));
            let span=0.42*(std::f32::consts::PI*t).sin()+0.025;
            // Each pinnate leaflet has a center ridge and tapered tip.
            for side in [-1.0,1.0] {
                let tip=[p[0]+cos*0.24-sin*side*span,p[1]-0.17*span,p[2]+sin*0.24+cos*side*span];
                let ridge=[(p[0]+tip[0])*0.5,(p[1]+tip[1])*0.5+0.025,(p[2]+tip[2])*0.5];
                let leaf=[0x476e39,0x648646,0x75944b,0x3f6235][((j+k)%4) as usize];
                triangle(scene,p,ridge,tip,leaf,true);
                triangle(scene,ridge,q,tip,leaf,true);
            }
            let a=arc(k as f32/11.0);
            let b=arc((k+1) as f32/11.0);
            let c=[a[0]-sin*0.022,a[1],a[2]+cos*0.022];
            let d=[b[0]-sin*0.014,b[1],b[2]+cos*0.014];
            triangle(scene,a,b,c,0x829255,true);
            triangle(scene,c,b,d,0x829255,true);
        }
    }
}

pub fn palms() -> Scene {
    let mut scene = Scene::default();
    let mut index = 0;
    for x in [-16.8, 16.8] {
        for z in [-31.0, -28.0, 28.0, 31.0] {
            palm(
                &mut scene,
                x,
                z,
                5.7 + (index % 5) as f32 * 0.31,
                index as f32 * 1.7,
            );
            index += 1;
        }
    }
    for x in [-4.2, 4.2] {
        palm(&mut scene, x, -4.2, 5.1, index as f32 * 1.7);
        index += 1;
    }
    scene
}
