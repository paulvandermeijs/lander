// Lunar soil: adds small craters, clods and grain to the standard material.
// The mesh only carries shapes down to half a metre, everything smaller is
// computed here as a gradient that tilts the normal.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Regolith {
    // Direction towards the sun in xyz, strength of the relief in w.
    sun: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> regolith: Regolith;

fn hash2(cell: vec2<f32>) -> vec2<f32> {
    var q = vec2<u32>(vec2<i32>(cell));
    q = q * vec2<u32>(1597334677u, 3812015801u);
    let n = (q.x ^ q.y) * 1597334677u;
    let m = (n ^ (n >> 15u)) * 2246822519u;
    let k = (m ^ (m >> 13u)) * 3266489917u;
    return vec2<f32>(f32(n >> 8u), f32(k >> 8u)) / 16777216.0;
}

// Value noise with its gradient: x is the value, yz the derivative.
fn noised(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = p - i;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let a = hash2(i).x;
    let b = hash2(i + vec2(1.0, 0.0)).x;
    let c = hash2(i + vec2(0.0, 1.0)).x;
    let d = hash2(i + vec2(1.0, 1.0)).x;
    let k1 = b - a;
    let k2 = c - a;
    let k4 = a - b - c + d;
    return vec3<f32>(
        a + k1 * u.x + k2 * u.y + k4 * u.x * u.y,
        du * (vec2(k1, k2) + k4 * u.yx),
    );
}

// Largest distance in cells at which a crater still shows.
const REACH = 0.73;

// Gradient of small craters, one per cell at most. Without weight
// there is nothing to compute.
fn craters(p: vec2<f32>, cell: f32, depth: f32, density: f32, weight: f32) -> vec2<f32> {
    if weight <= 0.0 {
        return vec2<f32>(0.0);
    }
    let q = p / cell;
    let home = floor(q);
    let inside = q - home;
    var gradient = vec2<f32>(0.0);
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            // Craters reach less than 0.73 cells far, so most neighbours are out
            // of reach whatever is in them.
            let step = vec2<f32>(f32(x), f32(y));
            let gap = max(max(step - inside, inside - step - 1.0), vec2(0.0));
            if dot(gap, gap) > REACH * REACH {
                continue;
            }
            let corner = home + step;
            let kind = hash2(corner - 91.0);
            if kind.x > density {
                continue;
            }
            let place = hash2(corner + 17.0);
            let radius = 0.12 + 0.26 * kind.y * kind.y;
            let offset = q - corner - place;
            let r = length(offset) / radius;
            if r > 1.9 {
                continue;
            }
            let direction = offset / max(length(offset), 1e-4);
            // Slope of a bowl inside the rim and of a fading apron outside.
            let bowl = 2.0 * r * (1.0 - smoothstep(0.75, 1.05, r));
            let apron = -0.75 * smoothstep(0.85, 1.1, r) * (1.0 - smoothstep(1.1, 1.9, r));
            gradient += direction * (bowl + apron) * depth;
        }
    }
    return gradient * weight;
}

// How much of a detail of this size survives at the current distance.
fn visible(size: f32, footprint: f32) -> f32 {
    return 1.0 - smoothstep(0.18, 0.55, footprint / size);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let world = in.world_position.xyz;
    // Shear in some height, so steep faces don't show stretched grain.
    let p = world.xz + world.y * vec2<f32>(0.37, 0.61);
    let footprint = max(length(dpdx(p)), length(dpdy(p)));

    var slope = vec2<f32>(0.0);
    var tone = 0.0;
    var size = 38.0;
    var turn = p;
    for (var octave = 0; octave < 10; octave++) {
        let weight = visible(size, footprint);
        if weight > 0.0 {
            let n = noised(turn / size + f32(octave) * 13.7);
            // Undo the rotation of the coordinates for the derivative.
            let angle = f32(octave) * 0.65;
            let c = cos(angle);
            let s = sin(angle);
            let gradient = vec2<f32>(c * n.y + s * n.z, -s * n.y + c * n.z);
            let strength = select(0.22, 0.13, octave < 3);
            slope += gradient * strength * weight;
            tone += (n.x - 0.5) * weight * 0.2;
        }
        size *= 0.47;
        let next = f32(octave + 1) * 0.65;
        turn = vec2<f32>(cos(next) * p.x - sin(next) * p.y, sin(next) * p.x + cos(next) * p.y);
    }

    slope += craters(p + 71.0, 21.0, 0.3, 0.3, visible(7.0, footprint));
    slope += craters(p - 57.0, 7.5, 0.34, 0.3, visible(2.6, footprint));
    slope += craters(p, 2.6, 0.36, 0.2, visible(0.9, footprint));
    slope += craters(p + 40.0, 0.9, 0.42, 0.28, visible(0.3, footprint));
    slope += craters(p - 23.0, 0.31, 0.45, 0.45, visible(0.1, footprint));

    let relief = regolith.sun.w;
    let up = normalize(in.world_normal);
    let tilt = vec3<f32>(slope.x, 0.0, slope.y) * relief;
    pbr_input.N = normalize(up - (tilt - up * dot(tilt, up)));
    pbr_input.clearcoat_N = pbr_input.N;

    let patches = noised(world.xz / 47.0).x * 0.24 + noised(world.xz / 13.0 + 5.0).x * 0.12;
    let brightness = clamp(0.86 + tone + patches - 0.18, 0.5, 1.35);
    // Soil scatters light back to where it came from, which leaves a glow
    // around the point opposite the sun.
    let opposition = pow(max(dot(pbr_input.V, regolith.sun.xyz), 0.0), 12.0) * 0.45;
    let color = pbr_input.material.base_color.rgb * brightness * (1.0 + opposition);
    pbr_input.material.base_color = vec4<f32>(color, 1.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
