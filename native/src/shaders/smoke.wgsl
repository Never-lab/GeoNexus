// Real-Time Volumetric Smoke, Turbulent Fireball, Missile Exhaust & Cold Winter
// Cloud Shader (Bevy 0.20.1, raw WGSL — Cycles Volumetric Scattering adapted for
// 60+ FPS real-time billboards with zero square edges and zero solid spheres).
//
// Features:
// - Seamless 256x256 4-channel FBM + Worley billow + curl-warp texture (Non-Color)
// - Domain-warped animated internal churning (Unreal Niagara / FluidNinja style)
// - Strict circular feathering (`r >= 0.985` discarded) -> ZERO square corners ever
// - Organic wispy threshold erosion over particle age (dissolves into tendrils)
// - Directional sunlight volumetric self-shadowing + Henyey-Greenstein silver rim
// - Physically inspired blackbody temperature ramp for HDR-blooming fireballs

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct VolumetricVfxUniform {
    // x = elapsed time (s), y = normalized age (0..1), z = kind (0=smoke, 1=fire, 2=mist/cloud, 3=steam), w = opacity
    params0: vec4<f32>,
    // xyz = normalized sun direction in world space, w = per-variant seed phase
    params1: vec4<f32>,
    // rgb = linear sunlit scatter color, w = forward-scattering anisotropy rim strength
    tint_lit: vec4<f32>,
    // rgb = linear shadowed underside / ambient color, w = internal curl turbulence speed
    tint_shadow: vec4<f32>,
}

@group(3) @binding(0) var<uniform> vfx: VolumetricVfxUniform;
@group(3) @binding(1) var smoke_tex: texture_2d<f32>;
@group(3) @binding(2) var smoke_sampler: sampler;

fn rot2(p: vec2<f32>, c: f32, s: f32) -> vec2<f32> {
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}

// Explicit mip level 0 avoids WGSL non-uniform control-flow errors with `discard`
// and matches our unmipped 256x256 procedural noise texture.
fn sample_billow(uv: vec2<f32>, t: f32, seed: f32, speed: f32) -> vec2<f32> {
    let flow_t = t * speed;
    let warp_uv = uv * 0.85 + vec2<f32>(seed * 0.31 + flow_t * 0.14, seed * 0.19 - flow_t * 0.22);
    let warp_s = textureSampleLevel(smoke_tex, smoke_sampler, warp_uv, 0.0);
    let warp = (warp_s.ba - vec2<f32>(0.5)) * 0.26;

    // Octave 1: Primary cauliflower billow + wispy FBM
    let uv1 = uv * 1.12 + warp + vec2<f32>(seed * 0.17 + flow_t * 0.08, -flow_t * 0.19);
    let s1 = textureSampleLevel(smoke_tex, smoke_sampler, uv1, 0.0);

    // Octave 2: Rotated ~37 deg finer curling smoke tendrils (breaks any repetition)
    let r_uv = rot2(uv - vec2<f32>(0.5), 0.7986, 0.6018) + vec2<f32>(0.5);
    let uv2 = r_uv * 2.05 - warp * 0.68 + vec2<f32>(-flow_t * 0.15 + seed * 0.43, -flow_t * 0.27);
    let s2 = textureSampleLevel(smoke_tex, smoke_sampler, uv2, 0.0);

    let billow = mix(s1.g, s1.r, 0.40) * 0.66 + mix(s2.r, s2.g, 0.45) * 0.34;
    let wisp = s1.r * 0.55 + s2.r * 0.45;
    return vec2<f32>(billow, wisp);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * 2.0 - vec2<f32>(1.0);
    let r = length(p);
    // Strict circular soft boundary: physically impossible to show square quad borders!
    if r >= 0.985 {
        discard;
    }

    let t = vfx.params0.x;
    let age = clamp(vfx.params0.y, 0.0, 1.0);
    let kind = vfx.params0.z;
    let base_opacity = vfx.params0.w;
    let seed = vfx.params1.w;
    let flow_speed = vfx.tint_shadow.w;

    // Sample domain-warped multi-octave billow density
    let bw = sample_billow(in.uv, t, seed, flow_speed);
    let billow = bw.x;
    let wisp = bw.y;

    // Approximate 2D sunlight offset in billboard space for volumetric self-shadowing
    let sun_2d = normalize(vec2<f32>(vfx.params1.x - 0.25, vfx.params1.y + 0.55));
    let bw_lit = sample_billow(in.uv + sun_2d * 0.088, t, seed, flow_speed);

    // Smooth circular falloff (WGSL smoothstep requires low < high!)
    let inv_r = max(1.0 - r, 0.0);
    let radial = (1.0 - smoothstep(0.14, 0.98, r)) * pow(inv_r, 1.15);

    // --- KIND 1: TURBULENT VOLUMETRIC FIREBALL / EXPLOSION ---
    if kind >= 0.5 && kind < 1.5 {
        let fade_in = smoothstep(0.0, 0.08, age);
        let fade_out = 1.0 - smoothstep(0.55, 1.0, age);
        let shape = radial * (0.48 + 0.95 * billow);
        let erode = mix(0.05, 0.54, smoothstep(0.20, 1.0, age));
        let alpha = smoothstep(erode, erode + 0.34, shape) * fade_in * fade_out * base_opacity;
        if alpha < 0.008 {
            discard;
        }
        // Turbulent blackbody heat field: incandescent white-gold core -> orange flame -> crimson -> soot
        let heat = saturate((1.0 - r * 1.06) * (0.56 + 0.88 * wisp) * (1.0 - age * 0.90));
        let soot = mix(vfx.tint_shadow.rgb, vfx.tint_lit.rgb, 0.35);
        let ember_red = vec3<f32>(2.2, 0.26, 0.04);
        let flame_orange = vec3<f32>(5.6, 1.65, 0.18);
        let core_white = vec3<f32>(8.2, 5.8, 2.3);

        var col = soot;
        col = mix(col, ember_red, smoothstep(0.14, 0.36, heat));
        col = mix(col, flame_orange, smoothstep(0.36, 0.66, heat));
        col = mix(col, core_white, smoothstep(0.66, 0.92, heat));
        return vec4<f32>(col, alpha);
    }

    // --- KIND 2: COLD WINTER MIST / DRIFTING ATMOSPHERIC CLOUDS ---
    if kind >= 1.5 && kind < 2.5 {
        let cloud_radial = (1.0 - smoothstep(0.06, 0.98, r)) * pow(inv_r, 0.92);
        let cloud_field = cloud_radial * mix(wisp, billow, 0.55);
        let alpha = smoothstep(0.14, 0.66, cloud_field) * base_opacity;
        if alpha < 0.006 {
            discard;
        }
        let occ = clamp((bw_lit.x - billow) * 2.1 + 0.45, 0.0, 1.0);
        let trans = exp(-occ * 1.45);
        let silver_rim = pow(max(1.0 - alpha, 0.0), 2.2) * billow * vfx.tint_lit.w;
        let col = mix(vfx.tint_shadow.rgb, vfx.tint_lit.rgb, clamp(trans + silver_rim, 0.0, 1.0));
        return vec4<f32>(col, alpha);
    }

    // --- KIND 0 (BATTLE SMOKE) & KIND 3 (MISSILE EXHAUST / INDUSTRIAL STEAM) ---
    let fade_in = smoothstep(0.0, 0.12, age);
    let fade_out = 1.0 - smoothstep(0.62, 1.0, age);
    let shape = radial * mix(0.45, 1.38, billow);
    // Organic wispy tendril erosion as the smoke ages & dissipates into air
    let erode = mix(0.06, 0.66, smoothstep(0.26, 1.0, age));
    let alpha = smoothstep(erode, erode + 0.34, shape) * fade_in * fade_out * base_opacity;
    if alpha < 0.008 {
        discard;
    }

    // Volumetric Beer-Lambert self-shadowing + top-light gradient across billow
    let slope_occ = max(bw_lit.x - billow, 0.0) * 2.8;
    let height_lit = clamp(0.55 + p.y * 0.42 - p.x * 0.18, 0.0, 1.0);
    let transmittance = exp(-slope_occ * 1.35) * (0.45 + 0.55 * height_lit);
    // Forward-scattering silver lining along thin smoke fringes (Volumetric Scattering §6)
    let rim_scatter = pow(max(1.0 - alpha, 0.0), 1.8) * wisp * vfx.tint_lit.w;
    var col = mix(
        vfx.tint_shadow.rgb,
        vfx.tint_lit.rgb,
        clamp(transmittance + rim_scatter, 0.0, 1.0),
    );

    // Subtle warm firelight under-illumination on freshly spawned battle smoke!
    if kind < 0.5 && age < 0.28 {
        let glow = (1.0 - age / 0.28) * (1.0 - smoothstep(0.0, 0.65, r)) * (0.4 + 0.6 * wisp);
        col += vec3<f32>(1.45, 0.42, 0.07) * glow * 0.52;
    }

    return vec4<f32>(col, alpha);
}
