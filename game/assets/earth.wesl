import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> regions: array<vec4<f32>, 10>;

fn movement(uv: vec2<f32>) -> f32 {
    let lat = (0.5 - uv.y) * 3.14159265;
    let lon = (uv.x - 0.5) * 6.28318531;
    let point = vec3<f32>(cos(lat)*sin(lon), sin(lat), cos(lat)*cos(lon));
    var strength = 0.0;
    for (var i = 0; i < 10; i++) {
        let region = regions[i];
        let radius = 0.08 + region.w * 0.37;
        let falloff = 1.0 - smoothstep(0.0, radius, distance(point, region.xyz));
        strength = max(strength, falloff * sqrt(region.w));
    }
    return strength;
}

fn stars(uv: vec2<f32>) -> f32 {
    let tile = floor(uv);
    let p = fract(vec3<f32>(tile.xyx) * vec3<f32>(0.1031,0.1030,0.0973));
    let q = p + dot(p, p.yzx + 33.33);
    let seed = fract((q.xx + q.yz) * q.zy);
    let dist = length(fract(uv) - seed);
    return (1.0 - smoothstep(0.0,0.045,dist)) * seed.x * seed.x;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    if (mesh.world_position.z < -1.5) {
        let d = max(length(mesh.world_position.xy)-1.0,0.0);
        let star = stars(mesh.position.xy / 39.0);
        let space = vec3<f32>(0.0016,0.004,0.012) + vec3<f32>(0.35,0.6,0.8)*star;
        let aura = vec3<f32>(0.005,0.044,0.115)*exp(-4.5*d)
            + vec3<f32>(0.04,0.43,0.9)*exp(-65.0*d);
        return vec4<f32>(space+aura, 1.0);
    }
    let n = normalize(mesh.world_normal);
    let sun = normalize(vec3<f32>(-0.45,0.62,0.85));
    let light = 0.52 + 0.52 * max(dot(n, sun), 0.0);
    let terrain = textureSampleLevel(atlas, atlas_sampler, mesh.uv, 0.0).rgb;
    let rim = pow(1.0-clamp(n.z,0.0,1.0), 3.8);
    let air = vec3<f32>(0.1, 0.56, 1.0) * rim;
    let growth = vec3<f32>(0.12, 0.76, 0.01) * movement(mesh.uv);
    return vec4<f32>(light * terrain + air + growth,1.0);
}
