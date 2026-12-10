//! Metric street geometry, ported from the frozen V0.16 preview.
use crate::physics::Rect;
use std::sync::OnceLock;

pub const ROADS: [f64; 2] = [-9.75, 9.75];
pub const HALF_LANEWAY: f64 = 2.75;
pub const CURB: f64 = 0.15;
pub const SIDEWALK: f64 = 1.8;
const OUTER: f64 = HALF_LANEWAY + CURB + SIDEWALK;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    Asphalt = 0,
    Sidewalk = 1,
    Curb = 2,
    Edge = 3,
    Dash = 4,
    Crosswalk = 5,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: Kind,
    pub rect: Rect,
}

pub fn street_plan() -> &'static [Part] {
    static PLAN: OnceLock<Vec<Part>> = OnceLock::new();
    PLAN.get_or_init(build_street_plan)
}

fn build_street_plan() -> Vec<Part> {
    let mut parts = Vec::new();
    let mut put = |kind, x, z, w, d| {
        parts.push(Part {
            kind,
            rect: Rect { x, z, w, d },
        });
    };
    for vertical in [true, false] {
        let limit = if vertical { 36.0 } else { 39.0 };
        let mut add = |kind, c, t, w, d| {
            if vertical {
                put(kind, c, t, w, d);
            } else {
                put(kind, t, c, d, w);
            }
        };
        let spans = [
            (-limit, ROADS[0] - OUTER),
            (ROADS[0] + OUTER, ROADS[1] - OUTER),
            (ROADS[1] + OUTER, limit),
        ];
        for c in ROADS {
            if vertical {
                add(Kind::Asphalt, c, 0.0, HALF_LANEWAY * 2.0, limit * 2.0);
            } else {
                for (lo, hi) in [
                    (-limit, ROADS[0] - HALF_LANEWAY),
                    (ROADS[0] + HALF_LANEWAY, ROADS[1] - HALF_LANEWAY),
                    (ROADS[1] + HALF_LANEWAY, limit),
                ] {
                    add(
                        Kind::Asphalt,
                        c,
                        (lo + hi) / 2.0,
                        HALF_LANEWAY * 2.0,
                        hi - lo,
                    );
                }
            }
            for (lo, hi) in spans {
                for side in [-1.0, 1.0] {
                    let mid = (lo + hi) / 2.0;
                    let length = hi - lo;
                    add(
                        Kind::Sidewalk,
                        c + side * (HALF_LANEWAY + CURB + SIDEWALK / 2.0),
                        mid,
                        SIDEWALK,
                        length,
                    );
                    add(
                        Kind::Curb,
                        c + side * (HALF_LANEWAY + CURB / 2.0),
                        mid,
                        CURB,
                        length,
                    );
                    add(
                        Kind::Edge,
                        c + side * (HALF_LANEWAY - 0.16),
                        mid,
                        0.07,
                        length,
                    );
                }
                let mut t = lo + 2.0;
                while t + 1.0 <= hi - 1.0 {
                    add(Kind::Dash, c, t, 0.09, 1.7);
                    t += 4.0;
                }
            }
            for cross in ROADS {
                for side in [-1.0, 1.0] {
                    for i in -4..=4 {
                        add(
                            Kind::Crosswalk,
                            c + f64::from(i) * 0.55,
                            cross + side * (HALF_LANEWAY + 0.6),
                            0.30,
                            0.95,
                        );
                    }
                }
            }
        }
    }
    for x in ROADS {
        for z in ROADS {
            for sx in [-1.0, 1.0] {
                for sz in [-1.0, 1.0] {
                    let offset = HALF_LANEWAY + CURB + SIDEWALK / 2.0;
                    put(
                        Kind::Sidewalk,
                        x + sx * offset,
                        z + sz * offset,
                        SIDEWALK,
                        SIDEWALK,
                    );
                }
            }
        }
    }
    parts
}

pub fn overlaps(a: &Rect, b: &Rect) -> bool {
    (a.x - b.x).abs() < (a.w + b.w) / 2.0 - 1e-8 && (a.z - b.z).abs() < (a.d + b.d) / 2.0 - 1e-8
}

pub fn contains_point(rect: &Rect, x: f64, z: f64) -> bool {
    (x - rect.x).abs() <= rect.w / 2.0 + 1e-8 && (z - rect.z).abs() <= rect.d / 2.0 + 1e-8
}

pub fn building_clear(rect: &Rect) -> bool {
    rect.w > 0.0
        && rect.d > 0.0
        && [rect.x, rect.z, rect.w, rect.d]
            .iter()
            .all(|v| v.is_finite())
        && !street_plan().iter().any(|p| {
            matches!(p.kind, Kind::Asphalt | Kind::Sidewalk | Kind::Curb) && overlaps(rect, &p.rect)
        })
}

pub fn entry_on_sidewalk(x: f64, z: f64) -> bool {
    street_plan()
        .iter()
        .any(|p| p.kind == Kind::Sidewalk && contains_point(&p.rect, x, z))
}
