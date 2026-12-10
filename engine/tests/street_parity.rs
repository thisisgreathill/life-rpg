use life_engine::physics::Rect;
use life_engine::street::*;

#[test]
fn geometry_matches_frozen_street_counts() {
    let parts = street_plan();
    assert_eq!(parts.len(), 292);
    let asphalt: Vec<_> = parts.iter().filter(|p| p.kind == Kind::Asphalt).collect();
    let sidewalks: Vec<_> = parts.iter().filter(|p| p.kind == Kind::Sidewalk).collect();
    assert_eq!(asphalt.len(), 8);
    assert_eq!(sidewalks.len(), 40);
    for (i, a) in asphalt.iter().enumerate() {
        for b in &asphalt[i + 1..] {
            assert!(!overlaps(&a.rect, &b.rect));
        }
    }
    for p in sidewalks {
        assert!(p.rect.w.min(p.rect.d) >= SIDEWALK - 1e-8);
        for a in &asphalt {
            assert!(!overlaps(&p.rect, &a.rect));
        }
    }
    for p in parts.iter().filter(|p| p.kind == Kind::Crosswalk) {
        assert!(asphalt.iter().any(|a| {
            (a.rect.x - p.rect.x).abs() + p.rect.w / 2.0 <= a.rect.w / 2.0 + 1e-8
                && (a.rect.z - p.rect.z).abs() + p.rect.d / 2.0 <= a.rect.d / 2.0 + 1e-8
        }));
    }
}

#[test]
fn rejects_road_obstruction_and_invalid_dimensions() {
    let mut b = Rect {
        x: -19.5,
        z: 19.5,
        w: 10.0,
        d: 10.0,
    };
    assert!(building_clear(&b));
    assert!(entry_on_sidewalk(-19.5, 13.7));
    assert!(!entry_on_sidewalk(-19.5, 19.5));
    b.x = -9.75;
    assert!(!building_clear(&b));
    b.w = f64::NAN;
    assert!(!building_clear(&b));
}
