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

// Random numbers for every cell of a grid, see `soil_table.rs`. They repeat
// after TABLE_SIZE cells, which is a power of two.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var heights: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var pits: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var reaches: texture_2d<u32>;
const TABLE_SIZE = 1024;
const PITS_SIZE = 512;

fn entry(cell: vec2<f32>, size: i32) -> vec2<i32> {
    return vec2<i32>(cell) & vec2<i32>(size - 1);
}

// Value noise with its gradient: x is the value, yz the derivative.
fn noised(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = p - i;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    // The heights at the corners of the cell.
    let h = textureLoad(heights, entry(i, TABLE_SIZE), 0);
    let a = h.x;
    let b = h.y;
    let c = h.z;
    let d = h.w;
    let k1 = b - a;
    let k2 = c - a;
    let k4 = a - b - c + d;
    return vec3<f32>(
        a + k1 * u.x + k2 * u.y + k4 * u.x * u.y,
        du * (vec2(k1, k2) + k4 * u.yx),
    );
}

// Crater densities, as columns of `reaches`.
const SPARSE = 0;
const SCATTERED = 1;
const COMMON = 2;
const DENSE = 3;

// Where a spot is among the craters around it.
struct Crossing {
    spot: vec2<f32>,
    // One bit for every neighbour with a crater that reaches this quarter of the
    // cell.
    near: u32,
    gradient: vec2<f32>,
}

// Adds the slope of the next crater that is near. Returns whether more follow.
fn add_crater(crossing: ptr<function, Crossing>) -> bool {
    let near = (*crossing).near;
    if near == 0u {
        return false;
    }
    (*crossing).near = near & (near - 1u);
    // Number of the lowest bit. WebGL 2 has no function for it.
    let index = i32(log2(f32(near ^ (near & (near - 1u)))) + 0.5);
    let corner = floor((*crossing).spot) + vec2<f32>(f32(index % 3 - 1), f32(index / 3 - 1));
    let pit = textureLoad(pits, entry(corner, PITS_SIZE), 0);
    let offset = (*crossing).spot - corner - pit.xy;
    let away = length(offset);
    let r = away / pit.z;
    if r < 1.9 {
        let direction = offset / max(away, 1e-4);
        // Slope of a bowl inside the rim and of a fading apron outside.
        let bowl = 2.0 * r * (1.0 - smoothstep(0.75, 1.05, r));
        let apron = -0.75 * smoothstep(0.85, 1.1, r) * (1.0 - smoothstep(1.1, 1.9, r));
        (*crossing).gradient += direction * (bowl + apron);
    }
    return (*crossing).near != 0u;
}

// Gradient of small craters, one per cell at most. Without weight there is
// nothing to compute.
fn craters(p: vec2<f32>, cell: f32, depth: f32, density: i32, weight: f32) -> vec2<f32> {
    if weight <= 0.0 {
        return vec2<f32>(0.0);
    }
    let q = p / cell;
    let near = textureLoad(reaches, entry(floor(q * 2.0), 2 * PITS_SIZE), 0)[density];
    var crossing = Crossing(q, near, vec2<f32>(0.0));
    // Written out, because a loop is slow on some graphics chips. Five craters
    // hardly ever meet.
    if add_crater(&crossing) {
        if add_crater(&crossing) {
            if add_crater(&crossing) {
                let more = add_crater(&crossing);
            }
        }
    }
    return crossing.gradient * depth * weight;
}

// How much of a detail of this size survives at the current distance.
fn visible(size: f32, footprint: f32) -> f32 {
    return 1.0 - smoothstep(0.18, 0.55, footprint / size);
}

// Turns `v` by the angle of which `by` holds the cosine and the sine.
fn rotated(v: vec2<f32>, by: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(by.x * v.x - by.y * v.y, by.y * v.x + by.x * v.y);
}

// Clods and grain that build up from large to small.
struct Grain {
    slope: vec2<f32>,
    tone: f32,
    // Size and coordinates of the next octave.
    size: f32,
    turn: vec2<f32>,
    heading: vec2<f32>,
    footprint: f32,
}

fn add_octave(grain: ptr<function, Grain>, octave: f32, strength: f32) {
    let weight = visible((*grain).size, (*grain).footprint);
    if weight <= 0.0 {
        return;
    }
    let n = noised((*grain).turn / (*grain).size + octave * 13.7);
    // Undo the rotation of the coordinates for the derivative.
    let heading = (*grain).heading;
    let gradient = vec2<f32>(
        heading.x * n.y + heading.y * n.z,
        -heading.y * n.y + heading.x * n.z,
    );
    (*grain).slope += gradient * strength * weight;
    (*grain).tone += (n.x - 0.5) * weight * 0.2;

    // Every octave is turned by another 0.65 rad, which hides the grid.
    let step = vec2<f32>(0.7960838, 0.6051864);
    (*grain).size *= 0.47;
    (*grain).turn = rotated((*grain).turn, step);
    (*grain).heading = rotated(heading, step);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let world = in.world_position.xyz;
    // Shear in some height, so steep faces don't show stretched grain.
    let p = world.xz + world.y * vec2<f32>(0.37, 0.61);
    let footprint = max(length(dpdx(p)), length(dpdy(p)));

    var grain = Grain(vec2<f32>(0.0), 0.0, 38.0, p, vec2<f32>(1.0, 0.0), footprint);
    // Written out, because a loop is slow on some graphics chips.
    add_octave(&grain, 0.0, 0.13);
    add_octave(&grain, 1.0, 0.13);
    add_octave(&grain, 2.0, 0.13);
    add_octave(&grain, 3.0, 0.22);
    add_octave(&grain, 4.0, 0.22);
    add_octave(&grain, 5.0, 0.22);
    add_octave(&grain, 6.0, 0.22);
    add_octave(&grain, 7.0, 0.22);
    add_octave(&grain, 8.0, 0.22);
    add_octave(&grain, 9.0, 0.22);
    var slope = grain.slope;
    let tone = grain.tone;

    slope += craters(p + 71.0, 21.0, 0.3, COMMON, visible(7.0, footprint));
    slope += craters(p - 57.0, 7.5, 0.34, COMMON, visible(2.6, footprint));
    slope += craters(p, 2.6, 0.36, SPARSE, visible(0.9, footprint));
    slope += craters(p + 40.0, 0.9, 0.42, SCATTERED, visible(0.3, footprint));
    slope += craters(p - 23.0, 0.31, 0.45, DENSE, visible(0.1, footprint));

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
