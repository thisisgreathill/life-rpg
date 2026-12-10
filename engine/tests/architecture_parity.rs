use life_engine::architecture::{plan, Family};

fn fingerprint(parts: &[life_engine::architecture::Part]) -> u32 {
    let mut hash = 2166136261_u32;
    for part in parts {
        let values: Vec<_> = part
            .geometry
            .iter()
            .map(|v| ((v * 1e6).round() as i64).to_string())
            .collect();
        let text = format!("{}:{}:{};", part.tag, part.material, values.join(","));
        for byte in text.bytes() {
            hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
        }
    }
    hash
}

#[test]
fn eight_facades_match_legacy_geometry_and_material_slots() {
    let fixtures = [
        (Family::Coastal, 9.0, 3, 185, 1037389464),
        (Family::Modern, 6.5, 2, 95, 3516000096),
        (Family::Deco, 9.5, 3, 130, 2192958391),
        (Family::Deco, 9.0, 3, 130, 3941563548),
        (Family::Modern, 11.8, 3, 139, 1940392864),
        (Family::Modern, 12.0, 3, 139, 1336415972),
        (Family::Coastal, 6.5, 2, 124, 723576373),
        (Family::Deco, 11.5, 3, 130, 2345786422),
    ];
    let mut total = 0;
    for (family, h, floors, count, hash) in fixtures {
        let parts = plan(family, h, floors).unwrap();
        assert_eq!(parts.len(), count);
        assert_eq!(fingerprint(&parts), hash, "{family:?}, {h}, {floors}");
        assert!(parts.iter().any(|p| p.tag == "shop-glass"));
        assert!(parts.iter().any(|p| p.tag == "lobby-backdrop"));
        total += count;
    }
    assert_eq!(total, 1072);
}

#[test]
fn rejects_invalid_building_parameters() {
    assert!(plan(Family::Coastal, f64::NAN, 3).is_none());
    assert!(plan(Family::Modern, 6.0, 0).is_none());
    assert!(plan(Family::Deco, 13.0, 3).is_none());
}
