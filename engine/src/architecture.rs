//! Authored facade geometry in metres. Local front faces negative Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Coastal,
    Modern,
    Deco,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub tag: &'static str,
    pub material: &'static str,
    // x, bottom y, z, width, height, depth
    pub geometry: [f64; 6],
}

#[rustfmt::skip]
pub fn plan(family: Family, h: f64, floors: u32) -> Option<Vec<Part>> {
    if !h.is_finite() || !(6.0..=12.0).contains(&h) || !(2..=3).contains(&floors) {
        return None;
    }
    let mut parts = Vec::new();
    let f = -5.0;
    let l = 3.1;
    let u = (h - l) / f64::from(floors - 1);
    let mut add = |tag: &'static str, material: &'static str, geometry: [f64; 6]| {
        parts.push(Part { tag, material, geometry });
    };
    add("foundation", "base", [0.0, 0.0, 0.0, 10.0, 0.17, 10.0]);
    add("rear", "wall", [0.0, 0.17, 4.84, 10.0, h - 0.17, 0.32]);
    for k in [-1.0, 1.0] {
        add("side", "wall", [k * 4.84, 0.17, 0.0, 0.32, h - 0.17, 9.36]);
    }
    add("slab", "trim", [0.0, l - 0.14, 0.0, 10.0, 0.14, 10.0]);
    add("roof", "trim", [0.0, h - 0.14, 0.0, 10.0, 0.14, 10.0]);
    for x in [-4.68_f64, -2.0, 2.0, 4.68] {
        let width = if x.abs() > 4.0 { 0.48 } else { 0.34 };
        add("pier", "wall", [x, 0.17, f + 0.2, width, l - 0.17, 0.4]);
    }
    add("lintel", "trim", [0.0, 2.66, f + 0.18, 10.0, 0.44, 0.45]);
    for x in [-3.33, 3.33] {
        add("plinth", "base", [x, 0.17, f + 0.2, 2.15, 0.22, 0.32]);
        add("shop-glass", "glass", [x, 0.39, f + 0.13, 2.15, 2.18, 0.035]);
        for k in [-1.0, 0.0, 1.0] {
            add("mullion", "metal", [x + k * 1.075, 0.36, f + 0.09, 0.055, 2.25, 0.075]);
        }
        add("sill", "trim", [x, 0.35, f + 0.08, 2.15, 0.065, 0.15]);
        add("display-deck", "wood", [x, 0.18, f + 1.1, 2.15, 0.35, 1.35]);
        add("display-backdrop", "wall", [x, 0.17, f + 2.2, 2.2, 2.5, 0.12]);
        if family == Family::Modern {
            for k in [-1.0, 1.0] {
                add("display-stand", "trim", [x + k * 0.65, 0.53, f + 1.25, 0.4, 0.72, 0.45]);
                add("display-item", "accent", [x + k * 0.65, 1.25, f + 1.25, 0.22, 0.29, 0.19]);
            }
        } else {
            add("display-seat", "accent", [x, 0.52, f + 1.15, 1.55, 0.52, 0.65]);
            add("seat-back", "wood", [x, 1.04, f + 1.44, 1.55, 0.46, 0.12]);
        }
        add("display-light", "emissive", [x, 2.53, f + 1.1, 1.4, 0.035, 0.26]);
    }
    add("lobby-floor", "trim", [0.0, 0.17, f + 1.3, 3.6, 0.08, 2.6]);
    add("lobby-backdrop", "wall", [0.0, 0.25, f + 2.45, 3.6, 2.32, 0.12]);
    for k in [-1.0, 1.0] {
        add("lobby-wall", "wall", [k * 1.78, 0.25, f + 1.3, 0.12, 2.32, 2.4]);
        add("entry-post", "metal", [k * 0.82, 0.25, f + 0.72, 0.075, 2.3, 0.13]);
        add("door-glass", "glass", [k * 0.394, 0.25, f + 0.76, 0.79, 2.27, 0.04]);
        add("handle", "metal", [k * 0.08, 1.13, f + 0.69, 0.045, 0.32, 0.055]);
    }
    add("entry-header", "metal", [0.0, 2.53, f + 0.72, 1.73, 0.08, 0.12]);
    add("lobby-light", "emissive", [0.0, 2.55, f + 1.4, 1.3, 0.05, 0.2]);
    for floor in 0..floors - 1 {
        let y = l + f64::from(floor) * u;
        add("spandrel", "wall", [0.0, y, f + 0.16, 10.0, 0.62, 0.32]);
        add("header", "wall", [0.0, y + u - 0.52, f + 0.16, 10.0, 0.52, 0.32]);
        let (xs, w): (&[f64], f64) = if family == Family::Modern {
            (&[-3.65, -1.25, 1.25, 3.65], 2.16)
        } else {
            (&[-3.35, 0.0, 3.35], 2.0)
        };
        let mut edge = -5.0;
        for &x in xs {
            let a = x - w / 2.0;
            let b = x + w / 2.0;
            if a > edge {
                add("upper-pier", "wall", [(edge + a) / 2.0, y + 0.62, f + 0.16, a - edge, u - 1.14, 0.32]);
            }
            edge = b;
            add("recess", "base", [x, y + 0.62, f + 0.67, w, u - 1.14, 0.11]);
            add("upper-glass", "glass", [x, y + 0.64, f + 0.30, w - 0.12, u - 1.18, 0.035]);
            for k in [-1.0, 0.0, 1.0] {
                add("window-frame", "metal", [x + k * w / 2.0, y + 0.58, f + 0.07, 0.06, u - 1.05, 0.12]);
            }
            add("sill", "trim", [x, y + 0.58, f + 0.055, w + 0.18, 0.08, 0.14]);
            if family == Family::Coastal {
                add("balcony", "trim", [x, y + 0.19, f - 0.36, w + 0.46, 0.12, 0.68]);
                add("rail", "metal", [x, y + 0.99, f - 0.69, w + 0.4, 0.045, 0.045]);
                for j in 0..6 {
                    add("baluster", "metal", [x - w / 2.0 + f64::from(j) * w / 5.0, y + 0.31, f - 0.69, 0.033, 0.68, 0.033]);
                }
            }
            if family == Family::Deco {
                add("fin", "trim", [x - w / 2.0 - 0.12, y, f + 0.02, 0.11, u, 0.27]);
            }
        }
        if edge < 5.0 {
            add("upper-pier", "wall", [(edge + 5.0) / 2.0, y + 0.62, f + 0.16, 5.0 - edge, u - 1.14, 0.32]);
        }
        add("course", "trim", [0.0, y - 0.06, f + 0.06, 10.04, 0.12, 0.25]);
    }
    for k in [-1.0, 1.0] {
        for floor in 0..floors - 1 {
            for z in [-2.8, 0.0, 2.8] {
                let y = l + f64::from(floor) * u + 0.85;
                add("side-window", "base", [k * 5.02, y, z, 0.045, 1.35, 1.45]);
                add("side-sill", "trim", [k * 5.08, y - 0.08, z, 0.16, 0.08, 1.62]);
            }
        }
    }
    if family == Family::Deco {
        for x in [-4.73, 4.73] {
            add("pilaster", "accent", [x, 0.17, f + 0.02, 0.48, h - 0.17, 0.45]);
        }
        add("crown", "accent", [0.0, h, f + 0.6, 6.4, 0.38, 1.0]);
        add("crown", "trim", [0.0, h + 0.38, f + 0.75, 4.1, 0.22, 0.72]);
        add("canopy", "accent", [0.0, 2.55, f - 0.25, 4.2, 0.11, 0.49]);
    }
    if family == Family::Modern {
        add("roof-screen", "metal", [0.0, h, 0.0, 6.0, 0.68, 5.0]);
        add("canopy", "metal", [0.0, 2.58, f - 0.3, 4.3, 0.12, 0.6]);
    }
    if family == Family::Coastal {
        for k in [-1.0, 1.0] {
            add("parapet", "trim", [0.0, h, k * 4.88, 10.0, 0.28, 0.23]);
            add("parapet", "trim", [k * 4.88, h, 0.0, 0.23, 0.28, 10.0]);
        }
        for x in [-3.9, 3.9] {
            add("ac", "base", [x, h + 0.02, 1.0, 1.1, 0.52, 0.67]);
            for j in 0..6 {
                add("vent", "metal", [x - 0.4 + f64::from(j) * 0.16, h + 0.12, 1.35, 0.025, 0.3, 0.025]);
            }
        }
    }
    if parts.iter().any(|p| {
        p.geometry.iter().any(|v| !v.is_finite()) || p.geometry[3..].iter().any(|v| *v <= 0.0)
    }) {
        return None;
    }
    Some(parts)
}

pub fn palette(family: Family, material: &str) -> Option<u32> {
    let colors = match family {
        Family::Coastal => [
            0xc6b4a0, 0xe1d6c3, 0x8b8475, 0x4e5552, 0x9cbdc7, 0x9c7060, 0x866a55,
        ],
        Family::Modern => [
            0xb7b6ab, 0xd3d3cc, 0x666d70, 0x333d42, 0x90b5c4, 0x52676d, 0x7f6b58,
        ],
        Family::Deco => [
            0xd2c3aa, 0xece1ce, 0x958577, 0x5c655d, 0x9db8bf, 0x668c86, 0x966b4e,
        ],
    };
    let index = match material {
        "wall" => 0,
        "trim" => 1,
        "base" => 2,
        "metal" => 3,
        "glass" => 4,
        "accent" => 5,
        "wood" => 6,
        "emissive" => return Some(0xffe4b6),
        _ => return None,
    };
    Some(colors[index])
}

pub fn family_from_id(id: u32) -> Option<Family> {
    match id {
        0 => Some(Family::Coastal),
        1 => Some(Family::Modern),
        2 => Some(Family::Deco),
        _ => None,
    }
}
