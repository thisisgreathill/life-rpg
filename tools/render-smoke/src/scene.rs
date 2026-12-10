use crate::import;
use life_engine::architecture::Family;
use life_engine::render::{Building, Scene};

pub(crate) fn load_city(bytes: &[u8]) -> (Scene, import::Materials) {
    let layout: serde_json::Value =
        serde_json::from_str(include_str!("../../../internal/web/city/hero-block.json"))
            .expect("layout JSON");
    let buildings: Vec<_> = layout["placements"]
        .as_array()
        .expect("placements")
        .iter()
        .map(|b| Building {
            family: match b["family"].as_str().expect("family") {
                "coastal" => Family::Coastal,
                "modern" => Family::Modern,
                "deco" => Family::Deco,
                _ => panic!("invalid family"),
            },
            height: b["h"].as_f64().expect("height"),
            floors: b["floors"].as_u64().expect("floors") as u32,
            x: b["x"].as_f64().expect("x") as f32,
            z: b["z"].as_f64().expect("z") as f32,
            quarter_turns: match b["facing"].as_str().unwrap_or("north") {
                "north" => 0,
                "west" => 1,
                "south" => 2,
                "east" => 3,
                _ => panic!("invalid facing"),
            },
        })
        .collect();
    assert_eq!(buildings.len(), 8);
    let imported = layout["placements"]
        .as_array()
        .expect("placements")
        .iter()
        .position(|p| p["id"].as_str() == Some("properties"))
        .expect("Casa Marina");
    let mut scene = Scene::city_with_import(&buildings, Some(imported)).expect("city geometry");
    let dressing = life_engine::dressing::ocean_drive();
    let base = scene.vertices.len() as u32;
    scene.vertices.extend(dressing.vertices);
    scene
        .indices
        .extend(dressing.indices.into_iter().map(|i| base + i));
    let materials = import::append_bytes(&mut scene, &buildings[imported], bytes);
    (scene, materials)
}
