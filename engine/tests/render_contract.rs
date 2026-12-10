use life_engine::architecture::Family;
use life_engine::render::{Building, Scene};

#[test]
fn city_geometry_has_valid_triangles_and_normals() {
    let scene = Scene::city(&[Building {
        family: Family::Coastal,
        height: 9.0,
        floors: 3,
        x: -19.5,
        z: 19.5,
        quarter_turns: 0,
    }])
    .unwrap();
    let boxes = 1 + 292 + 185;
    assert_eq!(scene.vertices.len(), boxes * 24);
    assert_eq!(scene.indices.len(), boxes * 36);
    for triangle in scene.indices.chunks_exact(3) {
        let a = scene.vertices[triangle[0] as usize];
        let b = scene.vertices[triangle[1] as usize];
        let c = scene.vertices[triangle[2] as usize];
        let u = std::array::from_fn::<_, 3, _>(|i| b.position[i] - a.position[i]);
        let v = std::array::from_fn::<_, 3, _>(|i| c.position[i] - a.position[i]);
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let dot: f32 = (0..3).map(|i| cross[i] * a.normal[i]).sum();
        assert!(dot > 0.0);
        assert!(a.color.iter().all(|v| (0.0..=1.0).contains(v)));
    }
}
