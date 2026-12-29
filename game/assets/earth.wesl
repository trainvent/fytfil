import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> regions: array<vec4<f32>, 10>;

@group(constants::MATERIAL_BIND_GROUP) @binding(3) var habitat: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var habitat_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<uniform> climate: vec4<f32>;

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

fn landscape(uv: vec2<f32>, terrain: vec3<f32>) -> vec3<f32> {
    // Undo sRGB sampling for the three map data channels.
    let data = pow(textureSampleLevel(habitat, habitat_sampler, uv, 0.0).rgb, vec3<f32>(1.0 / 2.2));
    let land = smoothstep(0.18, 0.82, data.r);
    let grain = data.g;
    let latitude = abs(uv.y - 0.5) * 180.0;
    let local = movement(uv);
    let balance = climate.x + 0.9 * local * (1.0 - abs(climate.x));
    let moisture = max(0.0, balance);
    let heat = max(0.0, -balance);
    let polar = smoothstep(56.0, 76.0, latitude);
    let relief = dot(terrain, vec3<f32>(0.25, 0.6, 0.15));
    let peaks = smoothstep(0.63, 0.95, relief);
    let fertile = land * (1.0 - polar) * (1.0 - peaks);
    let variation = grain * 0.5 + 0.5 * relief;
    let meadow = mix(vec3<f32>(0.011,0.12,0.044),vec3<f32>(0.32,0.78,0.105),smoothstep(0.08,0.83,variation));
    let leaves = smoothstep(0.0, 0.5, moisture - 0.56 * (1.0 - grain));
    var color = mix(terrain, meadow, leaves * fertile * 0.94);
    let dry = smoothstep(0.0, 0.45, heat - 0.53 * grain);
    let dunes = mix(vec3<f32>(0.18,0.055,0.016),vec3<f32>(0.99,0.6,0.2),variation);
    color = mix(color, dunes, dry * fertile);
    let scorch = smoothstep(0.44, 1.05, heat + 0.62 * (0.53 - grain));
    let ash = vec3<f32>(0.16,0.046,0.026) * (0.3 + variation);
    color = mix(color, ash, scorch * fertile);
    let embers = 0.72 + 0.28 * sin(climate.y * 3.0 + grain * 40.0 + latitude);
    let fronts = 1.0 - smoothstep(0.005,0.061,abs(grain - (heat * 0.56 - 0.24)));
    let fire = smoothstep(0.48,0.9,heat) * fronts * fertile * embers;
    color += vec3<f32>(1.25,0.135,0.005) * fire + vec3<f32>(0.6,0.42,0.04) * pow(fire,4.0);
    let ice = vec3<f32>(0.42,0.70,0.91) + 0.46 * grain;
    let remaining = smoothstep(0.0,0.1,data.b - 0.2 - 0.82 * heat + 0.15 * moisture);
    let rocky = mix(vec3<f32>(0.025,0.05,0.066),vec3<f32>(0.31,0.22,0.14),grain);
    color = mix(color, rocky, land * polar * smoothstep(0.0,0.65,heat) * (1.0 - remaining));
    color = mix(color, ice, remaining * (1.0 - land) * smoothstep(56.0,74.0,latitude));
    return color;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    if (mesh.world_position.z < -1.5) {
        let d = max(length(mesh.world_position.xy)-1.0,0.0);
        let star = stars(mesh.position.xy / 39.0);
        let space = vec3<f32>(0.0016,0.004,0.012) + vec3<f32>(0.35,0.6,0.8)*star;
        let blue = vec3<f32>(0.04,0.43,0.9);
        let green = vec3<f32>(0.08,0.9,0.55);
        let amber = vec3<f32>(0.96,0.15,0.025);
        let glow = mix(mix(blue,green,max(climate.x,0.0)),amber,max(-climate.x,0.0));
        let aura = glow * (0.12 * exp(-4.5*d) + exp(-65.0*d));
        return vec4<f32>(space+aura, 1.0);
    }
    let n = normalize(mesh.world_normal);
    let sun = normalize(vec3<f32>(-0.45,0.62,0.85));
    let light = 0.52 + 0.52 * max(dot(n, sun), 0.0);
    let terrain = textureSampleLevel(atlas, atlas_sampler, mesh.uv, 0.0).rgb;
    let rim = pow(1.0-clamp(n.z,0.0,1.0), 3.8);
    let air = mix(vec3<f32>(0.1,0.56,1.0),vec3<f32>(1.0,0.18,0.02),max(-climate.x,0.0)) * rim;
    return vec4<f32>(light * landscape(mesh.uv,terrain) + air,1.0);
}
