// Physically Based Real-Time Ocean Water Shader (Bevy 0.20.1, raw WGSL).
//
// Applies real-time PBR ocean optics inspired by Cycles/Blender look-dev:
// - sRGB albedo bathymetry blended with Non-Color (linear) coastal depth mask
// - Seamless 512x512 OpenGL normal map (`nor_gl`) sampled across 3 rotated
//   drifting octaves (swell, cross-swell, fine wind ripples) for zero tiling
// - Macro wind-patch roughness modulation (glassy calm lanes vs wind chop)
// - Beer-Lambert volumetric shallow-to-deep water absorption
// - Schlick Fresnel + Clearcoat atmospheric sky reflection
// - Dual-lobe GGX sun specular + sparkling clearcoat wave glints (HDR bloom)
// - Zoom-adaptive LOD (zero Moire aliasing globally, crisp surf zoomed in)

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

struct OceanWaterUniform {
    // x = elapsed time (s), y = is_globe (0/1), z = is_satellite (0/1), w = detail_lod (0..1)
    time_mode: vec4<f32>,
    // xyz = normalized sun direction in world space, w = sun intensity
    sun_dir: vec4<f32>,
    // linear RGB deep ocean tint, w = wave normal strength
    deep_color: vec4<f32>,
    // linear RGB shallow coastal shelf tint, w = foam strength
    shallow_color: vec4<f32>,
    // linear RGB atmospheric reflection colors (horizon & zenith)
    sky_horizon: vec4<f32>,
    sky_zenith: vec4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(3) @binding(0) var<uniform> params: OceanWaterUniform;
@group(3) @binding(1) var base_tex: texture_2d<f32>;
@group(3) @binding(2) var base_sampler: sampler;
@group(3) @binding(3) var coast_tex: texture_2d<f32>;
@group(3) @binding(4) var coast_sampler: sampler;
@group(3) @binding(5) var wave_norm_tex: texture_2d<f32>;
@group(3) @binding(6) var wave_norm_sampler: sampler;

fn rot2(p: vec2<f32>, c: f32, s: f32) -> vec2<f32> {
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}

// Decode OpenGL tangent-space normal map (`nor_gl`, Non-Color linear 0..1 -> -1..1).
fn sample_wave_xy(uv: vec2<f32>) -> vec2<f32> {
    let n = textureSample(wave_norm_tex, wave_norm_sampler, uv).xyz * 2.0 - vec3<f32>(1.0);
    return n.xy;
}

// 4-octave anti-repetition wave normal slope (macro swell + cross-swell + wind chop + fine ripples).
fn ocean_wave_slope(coord: vec2<f32>, t: f32, fine_weight: f32) -> vec3<f32> {
    // Layer 1: Primary ocean swell drifting SE
    let uv1 = coord * 0.22 + vec2<f32>(t * 0.015, -t * 0.011);
    let s1 = sample_wave_xy(uv1);

    // Layer 2: Cross-swell rotated ~38 deg drifting NE (eliminates visible grid tiling)
    let r2 = rot2(coord, 0.7880, 0.6157);
    let uv2 = r2 * 0.52 + vec2<f32>(-t * 0.024, t * 0.019);
    let s2 = sample_wave_xy(uv2);

    // Layer 3: Mid-scale wind chop rotated ~-26 deg
    let r3 = rot2(coord, 0.8988, -0.4384);
    let uv3 = r3 * 1.35 + vec2<f32>(t * 0.036, t * 0.028);
    let s3 = sample_wave_xy(uv3);

    // Layer 4: Razor-sharp capillary surface ripples rotated ~62 deg (close-zoom diorama detail!)
    let r4 = rot2(coord, 0.4695, 0.8829);
    let uv4 = r4 * 3.10 + vec2<f32>(-t * 0.048, -t * 0.034);
    let s4 = sample_wave_xy(uv4);

    // Slow macro wind-patch mask (anti-repetition tone & roughness variation across oceans)
    let wind_patch = 0.5 + 0.5 * sin(coord.x * 0.14 + sin(coord.y * 0.12 + t * 0.05) * 1.6)
        * cos(coord.y * 0.10 - coord.x * 0.06);

    let slope = s1 * 0.46 + s2 * 0.36 + s3 * (0.34 * (0.25 + 0.75 * fine_weight))
        + s4 * (0.28 * fine_weight * fine_weight);
    return vec3<f32>(slope.x, slope.y, wind_patch);
}

// GGX microfacet specular distribution (isotropic, physically normalized).
fn d_ggx(ndoth: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = (ndoth * ndoth) * (a2 - 1.0) + 1.0;
    return a2 / (3.14159265 * denom * denom + 1e-5);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time_mode.x;
    let is_globe = params.time_mode.y > 0.5;
    let is_satellite = params.time_mode.z > 0.5;

    let base_sample = textureSample(base_tex, base_sampler, in.uv);
    let coast_sample = textureSample(coast_tex, coast_sampler, in.uv);

    let ocean_mask = coast_sample.r;
    let shallow = coast_sample.g;
    let open_sea = coast_sample.b;

    // On Satellite landmasses (dry continents), preserve pure NASA Blue Marble crispness.
    if is_satellite && ocean_mask < 0.06 {
        return vec4<f32>(base_sample.rgb, 1.0);
    }

    // Orthonormal surface tangent frame (T, B, N) + zoom-adaptive LOD & view vector V.
    var geom_n: vec3<f32>;
    var tangent: vec3<f32>;
    var bitangent: vec3<f32>;
    var v_dir: vec3<f32>;
    var wave_xy: vec2<f32>;
    var wind_patch: f32;
    var detail_lod: f32;

    if is_globe {
        geom_n = normalize(in.world_normal);
        let ref_up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(geom_n.y) > 0.96);
        tangent = normalize(cross(ref_up, geom_n));
        bitangent = normalize(cross(geom_n, tangent));
        v_dir = normalize(view.world_position - in.world_position.xyz);

        let cam_dist = length(view.world_position - in.world_position.xyz);
        detail_lod = clamp((5.4 - cam_dist) / 3.4, 0.12, 1.0);

        // Seamless triplanar wave sampling on sphere -> zero antimeridian seam, zero pole pinch!
        let p = in.world_position.xyz * 8.5;
        let w_raw = pow(abs(geom_n), vec3<f32>(4.0));
        let w = w_raw / (w_raw.x + w_raw.y + w_raw.z + 1e-5);
        let wx = ocean_wave_slope(p.yz, t, detail_lod);
        let wy = ocean_wave_slope(p.xz, t, detail_lod);
        let wz = ocean_wave_slope(p.xy, t, detail_lod);
        let blended = wx * w.x + wy * w.y + wz * w.z;
        wave_xy = blended.xy;
        wind_patch = blended.z;
    } else {
        geom_n = vec3<f32>(0.0, 0.0, 1.0);
        tangent = vec3<f32>(1.0, 0.0, 0.0);
        bitangent = vec3<f32>(0.0, 1.0, 0.0);

        // True orthographic view direction (+ subtle perspective feel at close diorama tilt)
        let ortho_v = normalize(view.world_from_view[2].xyz);
        let persp_v = normalize(view.world_position - in.world_position.xyz);
        // Hardware screen-space derivative gives exact zoom scale per pixel (zero Moire!)
        let deg_per_px = length(dpdx(in.world_position.xy)) + length(dpdy(in.world_position.xy));
        detail_lod = clamp(1.0 - (deg_per_px - 0.018) / 0.18, 0.12, 1.0);
        v_dir = normalize(mix(ortho_v, persp_v, 0.12 * detail_lod));

        let slope_data = ocean_wave_slope(in.world_position.xy * 1.15, t, detail_lod);
        wave_xy = slope_data.xy;
        wind_patch = slope_data.z;
    }

    // Perturb surface normal smoothly; calmer near sheltered coasts, richer in open water.
    let wave_amp = params.deep_color.w * mix(0.55, 1.0, open_sea) * mix(0.42, 1.0, detail_lod);
    let n = normalize(geom_n + (tangent * wave_xy.x + bitangent * wave_xy.y) * wave_amp);

    // 1. Volumetric depth water color (Beer-Lambert absorption from shallow shelf to deep abyss)
    let deep_rgb = mix(base_sample.rgb, params.deep_color.rgb, select(0.62, 0.20, is_satellite));
    // Subtle macro ocean current / wind tone variation (anti-repetition)
    let macro_var = 0.90 + wind_patch * 0.20;
    let shallow_tint = mix(
        deep_rgb,
        params.shallow_color.rgb,
        pow(shallow, 1.65) * select(0.76, 0.34, is_satellite),
    );
    var water_body = shallow_tint * macro_var;

    // Subtle subsurface scattering glow when sunlight catches thin wave crests near shelves
    let l_dir = normalize(params.sun_dir.xyz);
    let ndotl = saturate(dot(n, l_dir));
    let crest_height = saturate(length(wave_xy) * 1.25);
    let sss = pow(saturate(dot(v_dir, -l_dir) * 0.5 + 0.5), 2.2) * (0.25 + 0.75 * shallow) * crest_height;
    water_body += vec3<f32>(0.016, 0.115, 0.145) * sss * (0.35 + 0.65 * detail_lod);

    // Crisp wave-facet directional contrast so individual swells & troughs read clearly!
    let diffuse_light = 0.52 + 0.62 * ndotl;
    var color = water_body * diffuse_light;

    // 2. Clearcoat / Schlick Fresnel sky dome reflection (F0 = 0.022 for ocean water)
    // Kept deep & rich (never milky!) so liquid reflections enhance dark maritime blue.
    let ndotv = saturate(dot(n, v_dir));
    let fresnel = 0.022 + 0.978 * pow(1.0 - ndotv, 4.8);
    let r_dir = reflect(-v_dir, n);
    let sky_t = saturate(dot(r_dir, geom_n) * 0.85 + 0.15);
    let sky_refl = mix(params.sky_horizon.rgb, params.sky_zenith.rgb, pow(sky_t, 0.75));
    let refl_strength = clamp(fresnel * 0.68 * (0.85 + 0.25 * (1.0 - wind_patch)), 0.04, 0.44);
    color = mix(color, sky_refl, refl_strength);

    // 3. Dual-lobe GGX specular + Clearcoat sunlit wave glints (crisp broken sparkles!)
    let h_dir = normalize(l_dir + v_dir);
    let ndoth = saturate(dot(n, h_dir));
    let sun_tint = vec3<f32>(1.0, 0.94, 0.82) * params.sun_dir.w;

    // Broad rolling-swell glossy sheen (varies across wind patches; soft on globe, crisp on map)
    let broad_rough = mix(0.16, 0.30, wind_patch);
    let broad_weight = select(0.068, 0.032, is_globe);
    let spec_broad = d_ggx(ndoth, broad_rough) * broad_weight * ndotl;

    // Sharp Clearcoat water micro-glints dancing on individual wave facets
    let glint_rough = mix(0.038, 0.072, wind_patch);
    let glint_weight = select(0.032, 0.022, is_globe);
    let spec_glint = d_ggx(ndoth, glint_rough) * glint_weight * ndotl * (0.35 + 0.65 * detail_lod);

    color += sun_tint * (spec_broad + spec_glint) * (0.40 + 0.60 * fresnel);

    // 4. Crisp organic shoreline surf ripples (tight to the coast, modulated by waves — never foggy!)
    let surf_band = smoothstep(0.82, 0.99, shallow);
    let foam_breakup = smoothstep(-0.15, 0.65, wave_xy.x * 1.4 - wave_xy.y * 1.2 + wind_patch * 0.45);
    let surf_wave = sin(shallow * 38.0 - t * 2.2 + wave_xy.x * 5.5 + wave_xy.y * 3.5);
    let surf_crest = smoothstep(0.45, 0.95, surf_wave) * surf_band * (0.45 + 0.55 * foam_breakup);
    let shore_edge = smoothstep(0.93, 0.998, shallow) * (0.32 + 0.30 * foam_breakup);
    let foam_amount = clamp((surf_crest * 0.34 + shore_edge * 0.36) * params.shallow_color.w * (0.20 + 0.80 * detail_lod), 0.0, 0.42);

    // Delicate deep-sea whitecap flecks only on sharpest crests when zoomed in
    let whitecap = smoothstep(0.66, 0.94, crest_height * (0.65 + 0.35 * wind_patch)) * open_sea * detail_lod * 0.14;
    let foam_color = vec3<f32>(0.78, 0.89, 0.95) * (0.72 + 0.28 * ndotl);
    color = mix(color, foam_color, clamp(foam_amount + whitecap, 0.0, 0.48));

    // Smooth coastal transition on Satellite mode so shorelines blend seamlessly into continents
    if is_satellite {
        let blend = smoothstep(0.06, 0.28, ocean_mask);
        color = mix(base_sample.rgb, color, blend);
    }

    return vec4<f32>(color, 1.0);
}
