struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
}

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
) -> VertexOut {
    let eye = vec3<f32>(34.0, 26.0, -48.0);
    let forward = normalize(vec3<f32>(0.0, 2.0, 0.0) - eye);
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let delta = position - eye;
    let z = dot(delta, forward);
    let near = 0.1;
    let far = 200.0;
    var out: VertexOut;
    out.clip = vec4<f32>(dot(delta, right) * 1.2, dot(delta, up) * 2.0,
        z * far / (far - near) - far * near / (far - near), z);
    out.normal = normal;
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let sun = normalize(vec3<f32>(-0.5, 0.8, -0.4));
    let diffuse = max(dot(normalize(in.normal), sun), 0.0);
    return vec4<f32>(in.color * (0.42 + 0.58 * diffuse), 1.0);
}
