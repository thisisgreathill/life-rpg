@group(0) @binding(0) var albedo: texture_2d_array<f32>;
@group(0) @binding(1) var albedo_sampler: sampler;
struct Camera {
    eye: vec4<f32>,
    look_at: vec4<f32>,
}
@group(0) @binding(2) var<uniform> camera: Camera;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) material: vec3<f32>,
    @location(4) world: vec3<f32>,
}

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) material: vec3<f32>,
) -> VertexOut {
    let forward = normalize(camera.look_at.xyz - camera.eye.xyz);
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let delta = position - camera.eye.xyz;
    let z = dot(delta, forward);
    let near = 0.1;
    let far = 200.0;
    var out: VertexOut;
    out.clip = vec4<f32>(dot(delta, right) * camera.eye.w * 0.6, dot(delta, up) * camera.eye.w,
        z * far / (far - near) - far * near / (far - near), z);
    out.normal = normal;
    out.color = color;
    out.uv = uv;
    out.material = material;
    out.world = position;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let base = in.color * textureSample(albedo, albedo_sampler, in.uv, i32(in.material.x)).rgb;
    let roughness = clamp(in.material.y, 0.08, 1.0);
    let metal = clamp(in.material.z, 0.0, 1.0);
    let n = normalize(in.normal);
    let l = normalize(vec3<f32>(-0.5, 0.8, -0.4));
    let v = normalize(camera.eye.xyz - in.world);
    let h = normalize(l + v);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, v), 0.001);
    let nh = max(dot(n, h), 0.0);
    let vh = max(dot(v, h), 0.0);
    let a2 = roughness * roughness * roughness * roughness;
    let d = a2 / max(3.14159265 * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0), 0.0001);
    let k = pow(roughness + 1.0, 2.0) / 8.0;
    let g = (nl / max(nl * (1.0 - k) + k, 0.001)) *
            (nv / max(nv * (1.0 - k) + k, 0.001));
    let f0 = mix(vec3<f32>(0.04), base, metal);
    let fresnel = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - vh, 5.0);
    let specular = d * g * fresnel / max(4.0 * nl * nv, 0.001);
    let diffuse = (vec3<f32>(1.0) - fresnel) * (1.0 - metal) * base / 3.14159265;
    let lit = base * 0.32 + (diffuse + specular) * nl * 2.2;
    return vec4<f32>(lit, 1.0);
}
