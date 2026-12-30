// Fresnel atmosphere shell (Bevy 0.20.1, raw WGSL: no `#import` processing
// for `.wgsl` assets in 0.20, so the view/vertex-output layouts below are
// replicated verbatim from bevy_render `view.wesl` and bevy_pbr
// `render/forward_io.wesl` in the 0.20.1 crate sources).
//
// The shell is rendered with cull Front (only back faces), so the geometric
// `world_normal` points away from the camera on the visible far side.
// Flipping it (`-world_normal`) makes dot(N, V) ~ 1 behind the disc centre
// (occluded by the opaque ocean anyway) and ~ 0 at the shell silhouette, so
// the halo peaks on the planet limb and fades out into space.

struct ColorGrading {
    balance: mat3x3<f32>,
    saturation: vec3<f32>,
    contrast: vec3<f32>,
    gamma: vec3<f32>,
    gain: vec3<f32>,
    lift: vec3<f32>,
    midtone_range: vec2<f32>,
    exposure: f32,
    hue: f32,
    post_saturation: f32,
}

struct View {
    clip_from_world: mat4x4<f32>,
    unjittered_clip_from_world: mat4x4<f32>,
    world_from_clip: mat4x4<f32>,
    world_from_view: mat4x4<f32>,
    view_from_world: mat4x4<f32>,
    clip_from_view: mat4x4<f32>,
    view_from_clip: mat4x4<f32>,
    world_position: vec3<f32>,
    exposure: f32,
    viewport: vec4<f32>,
    main_pass_viewport: vec4<f32>,
    frustum: array<vec4<f32>, 6>,
    lod_view_world_position: vec3<f32>,
    color_grading: ColorGrading,
    mip_bias: f32,
    frame_count: u32,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct AtmosphereUniform {
    color: vec4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
// Group 3 is MATERIAL_BIND_GROUP_INDEX in bevy_pbr 0.20.1 (material.rs).
@group(3) @binding(0) var<uniform> atmosphere: AtmosphereUniform;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(-in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    // Densest at the planet limb, gone at the outer shell: the other way round the
    // halo ends in a hard grey ring. 2.0 is GLOBE_RADIUS, centred on the origin.
    let limb = sqrt(max(1.0 - pow(2.0 / length(in.world_position.xyz), 2.0), 1e-4));
    let rim = pow(saturate(dot(n, v) / limb), 2.6);
    return vec4<f32>(atmosphere.color.rgb, rim * atmosphere.color.a);
}
