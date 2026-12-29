//! Procedural high-detail PBR surface textures for GeoNexus 2026 3D assets
//! (modern armored tank camo, 5th-gen stealth fighter tactical livery, naval
//! steel plating, carrier asphalt runway deck, corrugated cargo containers,
//! illuminated architectural skyscraper glass, monocrystalline solar arrays,
//! weathered cast concrete, and feathered sea-foam wake / contrail puffs).
//!
//! Synthesized once at Startup into `Assets<Image>` — zero external files,
//! zero Cargo dependencies, crisp 256×256 tactile detail at diorama close-up.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

fn hash2(x: u32, y: u32, seed: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n ^= n >> 13;
    n = n.wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) as f32) / 4_294_967_295.0
}

fn value_noise(x: f32, y: f32, period: u32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let p = period.max(1) as i32;
    let ix0 = x0.rem_euclid(p) as u32;
    let iy0 = y0.rem_euclid(p) as u32;
    let ix1 = (ix0 + 1) % period.max(1);
    let iy1 = (iy0 + 1) % period.max(1);
    let v00 = hash2(ix0, iy0, seed);
    let v10 = hash2(ix1, iy0, seed);
    let v01 = hash2(ix0, iy1, seed);
    let v11 = hash2(ix1, iy1, seed);
    let top = v00 + (v10 - v00) * sx;
    let bot = v01 + (v11 - v01) * sx;
    top + (bot - top) * sy
}

fn fbm(u: f32, v: f32, freq: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.55;
    let mut norm = 0.0;
    let mut f = freq;
    for oct in 0..3 {
        sum += value_noise(u * f as f32, v * f as f32, f, seed + oct * 31) * amp;
        norm += amp;
        amp *= 0.5;
        f *= 2;
    }
    sum / norm.max(1e-4)
}

fn build_rgba_image(size: u32, data: Vec<u8>, repeat: bool) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    img
}

fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Realistic military armored tank splinter/digital camouflage with welded
/// steel panel seams, rivets, and battle weathering (`256×256`).
pub(crate) fn tank_camo_image(friendly: bool) -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let u = x as f32 / S as f32;
            let v = y as f32 / S as f32;
            // Digital/splinter military camouflage patches
            let n1 = fbm(u, v, 5, if friendly { 11 } else { 73 });
            let n2 = fbm(u + 0.37, v + 0.19, 8, if friendly { 29 } else { 91 });
            let grain = (hash2(x, y, 101) - 0.5) * 14.0;
            let (mut r, mut g, mut b) = if friendly {
                // NATO modern olive-drab / slate-tan / charcoal splinter
                if n1 > 0.62 {
                    (92.0, 104.0, 82.0)
                } else if n2 > 0.56 {
                    (66.0, 74.0, 62.0)
                } else {
                    (112.0, 106.0, 86.0)
                }
            } else {
                // Eastern tundra dark-olive / charcoal / weathered steel camo
                if n1 > 0.60 {
                    (74.0, 82.0, 68.0)
                } else if n2 > 0.55 {
                    (52.0, 56.0, 50.0)
                } else {
                    (96.0, 92.0, 76.0)
                }
            };
            // Armor plate weld seams & dark bolts every 64px
            let seam = (x % 64 == 0) || (y % 64 == 0);
            let highlight = (x % 64 == 1) || (y % 64 == 1);
            if seam {
                r *= 0.62;
                g *= 0.62;
                b *= 0.62;
            } else if highlight {
                r += 14.0;
                g += 14.0;
                b += 14.0;
            }
            // Subtle rivet dots near panel corners
            let lx = x % 64;
            let ly = y % 64;
            if ((lx == 5 || lx == 59) && (ly == 5 || ly == 59))
                || ((lx == 32) && (ly == 5 || ly == 59))
            {
                r *= 0.55;
                g *= 0.55;
                b *= 0.55;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + grain);
            data[idx + 1] = clamp_u8(g + grain);
            data[idx + 2] = clamp_u8(b + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic 5th-generation stealth fighter tactical low-vis air-superiority
/// livery (`256×256`): composite radar-absorbent panels, sawtooth seams,
/// leading-edge titanium strips, and subtle wing tactical chevrons.
pub(crate) fn fighter_livery_image(friendly: bool) -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let u = x as f32 / S as f32;
            let v = y as f32 / S as f32;
            let n = fbm(u, v, 6, if friendly { 211 } else { 317 });
            let grain = (hash2(x, y, 223) - 0.5) * 9.0;
            // Air-superiority low-visibility slate-gray (NATO blue-gray vs dark stealth charcoal)
            let (mut r, mut g, mut b) = if friendly {
                if n > 0.54 {
                    (118.0, 128.0, 140.0)
                } else {
                    (88.0, 98.0, 112.0)
                }
            } else if n > 0.54 {
                (92.0, 98.0, 102.0)
            } else {
                (64.0, 70.0, 76.0)
            };
            // Radar-absorbent composite panel seams
            if x % 48 == 0 || y % 48 == 0 {
                r *= 0.72;
                g *= 0.72;
                b *= 0.72;
            }
            // Subtle pale titanium sawtooth access panel edges
            if x % 48 == 1 || y % 48 == 1 {
                r += 16.0;
                g += 17.0;
                b += 19.0;
            }
            // Subtle low-vis wing tactical stripe near center U
            if (u - 0.5).abs() > 0.24 && (u - 0.5).abs() < 0.28 && v > 0.35 && v < 0.65 {
                if friendly {
                    r = 70.0;
                    g = 122.0;
                    b = 158.0;
                } else {
                    r = 148.0;
                    g = 62.0;
                    b = 58.0;
                }
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + grain);
            data[idx + 1] = clamp_u8(g + grain);
            data[idx + 2] = clamp_u8(b + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic modern warship haze-gray steel hull plating with vertical welded
/// frames, subtle salt weathering, and deep red anti-fouling lower waterline.
pub(crate) fn naval_hull_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let u = x as f32 / S as f32;
            let v = y as f32 / S as f32;
            let weather = fbm(u, v, 8, 409) * 18.0 - 9.0;
            let grain = (hash2(x, y, 419) - 0.5) * 8.0;
            let (mut r, mut g, mut b) = if v > 0.80 {
                // Anti-fouling rust-red lower hull waterline
                (118.0, 44.0, 38.0)
            } else if v > 0.76 {
                // Black boot-topping waterline stripe
                (34.0, 38.0, 42.0)
            } else {
                // Haze-gray stealth warship steel
                (106.0, 118.0, 128.0)
            };
            if x % 32 == 0 || y % 64 == 0 {
                r *= 0.78;
                g *= 0.78;
                b *= 0.78;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + weather + grain);
            data[idx + 1] = clamp_u8(g + weather + grain);
            data[idx + 2] = clamp_u8(b + weather + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic Nimitz-class aircraft carrier dark asphalt flight deck with
/// crisp catapult lines, angled runway centerline, arrestor cables, and tire
/// skid weathering (`256×256`).
pub(crate) fn carrier_deck_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let u = x as f32 / S as f32;
            let v = y as f32 / S as f32;
            let grit = (hash2(x, y, 503) - 0.5) * 14.0;
            let wear = fbm(u, v, 10, 509) * 18.0 - 9.0;
            let (mut r, mut g, mut b) = (56.0, 62.0, 69.0);
            // Darkened jet-blast & tire touchdown corridor
            if (u - 0.44).abs() < 0.16 && v > 0.25 && v < 0.85 {
                r -= 10.0;
                g -= 10.0;
                b -= 10.0;
            }
            // Crisp white foul lines along deck edges
            if (u - 0.12).abs() < 0.018 || (u - 0.86).abs() < 0.018 {
                r = 216.0;
                g = 218.0;
                b = 212.0;
            }
            // Dashed amber-white angled runway centerline
            let center_u = 0.46 + (v - 0.5) * 0.12;
            if (u - center_u).abs() < 0.014 && (y % 22) < 12 {
                r = 228.0;
                g = 186.0;
                b = 92.0;
            }
            // Arresting wire cables aft
            if (y == 175 || y == 190 || y == 205) && u > 0.18 && u < 0.78 {
                r = 148.0;
                g = 152.0;
                b = 158.0;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + wear + grit);
            data[idx + 1] = clamp_u8(g + wear + grit);
            data[idx + 2] = clamp_u8(b + wear + grit);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, false)
}

/// Realistic corrugated maritime shipping container bays (deep navy, weathered
/// rust-oxide, dark freight green, industrial slate — never cartoon pastels).
pub(crate) fn cargo_container_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    const PALETTE: [(f32, f32, f32); 5] = [
        (42.0, 68.0, 96.0),   // Maersk/maritime navy
        (132.0, 56.0, 44.0),  // oxidized freight rust
        (46.0, 82.0, 64.0),   // evergreen freight dark green
        (78.0, 86.0, 96.0),   // steel container gray
        (146.0, 108.0, 56.0), // weathered ochre container
    ];
    for y in 0..S {
        for x in 0..S {
            let cx = x / 32;
            let cy = y / 32;
            let h = (hash2(cx, cy, 607) * PALETTE.len() as f32) as usize % PALETTE.len();
            let (mut r, mut g, mut b) = PALETTE[h];
            // Vertical corrugated container ribbing
            let rib = if (x % 4) < 2 { 10.0 } else { -10.0 };
            let seam = (x % 32 == 0) || (y % 32 == 0);
            if seam {
                r *= 0.45;
                g *= 0.45;
                b *= 0.45;
            }
            let grain = (hash2(x, y, 613) - 0.5) * 8.0;
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + rib + grain);
            data[idx + 1] = clamp_u8(g + rib + grain);
            data[idx + 2] = clamp_u8(b + rib + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic modern architectural glass skyscraper curtain wall with warm
/// illuminated office windows (or darkened emergency blackout facade).
pub(crate) fn skyscraper_facade_image(blackout: bool) -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let gx = x % 16;
            let gy = y % 16;
            let cell_x = x / 16;
            let cell_y = y / 16;
            let mullion = gx < 2 || gy < 3;
            let lit_roll = hash2(cell_x, cell_y, 709);
            let (r, g, b) = if mullion {
                // Dark anodized steel structural frame
                (28.0, 34.0, 42.0)
            } else if blackout {
                if lit_roll > 0.88 {
                    (118.0, 42.0, 36.0)
                } else {
                    (32.0, 38.0, 48.0)
                }
            } else if lit_roll > 0.54 {
                // Warm golden lit office floor
                (218.0, 186.0, 124.0)
            } else if lit_roll > 0.34 {
                // Cool daylight/blue steel glass reflection
                (82.0, 110.0, 134.0)
            } else {
                (44.0, 56.0, 72.0)
            };
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r);
            data[idx + 1] = clamp_u8(g);
            data[idx + 2] = clamp_u8(b);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic monocrystalline sapphire-blue solar photovoltaic cell array with
/// silver busbar grid (`128×128`).
pub(crate) fn solar_cells_image() -> Image {
    const S: u32 = 128;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let border = x < 3 || y < 3 || x >= S - 3 || y >= S - 3;
            let bus = (x % 16 == 0) || (y % 16 == 0);
            let micro = x % 4 == 0;
            let (r, g, b) = if border {
                (172.0, 182.0, 192.0)
            } else if bus {
                (156.0, 174.0, 196.0)
            } else if micro {
                (30.0, 62.0, 112.0)
            } else {
                (18.0, 44.0, 92.0)
            };
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r);
            data[idx + 1] = clamp_u8(g);
            data[idx + 2] = clamp_u8(b);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic weathered cast-concrete texture for nuclear cooling towers and
/// arch dams (`128×128`).
pub(crate) fn concrete_panel_image() -> Image {
    const S: u32 = 128;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        for x in 0..S {
            let u = x as f32 / S as f32;
            let v = y as f32 / S as f32;
            let n = fbm(u, v, 8, 811) * 26.0 - 13.0;
            let grain = (hash2(x, y, 821) - 0.5) * 12.0;
            let mut base = 186.0 + n + grain;
            if y % 16 == 0 {
                base -= 16.0;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(base);
            data[idx + 1] = clamp_u8(base + 2.0);
            data[idx + 2] = clamp_u8(base + 4.0);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Feathered radial soft white sea-foam / jet contrail puff texture (`64×64`).
pub(crate) fn wake_puff_image() -> Image {
    const S: u32 = 64;
    let mut data = vec![0u8; (S * S * 4) as usize];
    let half = (S as f32 - 1.0) * 0.5;
    for y in 0..S {
        for x in 0..S {
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
            let alpha = ((1.0 - r).powf(2.0) * 0.78 * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = 228;
            data[idx + 1] = 240;
            data[idx + 2] = 250;
            data[idx + 3] = alpha;
        }
    }
    build_rgba_image(S, data, false)
}

/// Realistic tactical air-to-ground / cruise missile livery (`256×256` sRGB):
/// matte dark radar seeker nose cone, pearl-white / brushed-titanium body,
/// live-warhead crimson & gold international warning bands, and panel seams.
pub(crate) fn missile_livery_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        let v = y as f32 / S as f32;
        for x in 0..S {
            let grain = (hash2(x, y, 907) - 0.5) * 8.0;
            let (mut r, mut g, mut b) = if v < 0.13 {
                // Dark dielectric infrared/radar seeker radome nose
                (38.0, 42.0, 48.0)
            } else if (0.24..=0.30).contains(&v) {
                // Live HE warhead yellow-gold tactical band
                (224.0, 174.0, 42.0)
            } else if (0.33..=0.39).contains(&v) {
                // Armed ordnance crimson stripe
                (198.0, 44.0, 38.0)
            } else if v > 0.88 {
                // Heat-stained gunmetal exhaust shroud
                (76.0, 80.0, 86.0)
            } else {
                // Tactical satin white-aluminum aerospace fuselage
                (224.0, 228.0, 232.0)
            };
            if y % 32 == 0 || x % 64 == 0 {
                r *= 0.78;
                g *= 0.78;
                b *= 0.78;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + grain);
            data[idx + 1] = clamp_u8(g + grain);
            data[idx + 2] = clamp_u8(b + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic modern luxury ocean cruise liner hull & tiered illuminated glass
/// balcony cabin decks (`256×256` sRGB): navy hull waterline, crisp gleaming
/// white decks, warm lit stateroom balconies, and dark tinted glass lounges.
pub(crate) fn cruise_ship_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        let v = y as f32 / S as f32;
        for x in 0..S {
            let grain = (hash2(x, y, 941) - 0.5) * 6.0;
            let (mut r, mut g, mut b) = if v > 0.84 {
                // Deep cruise-line navy waterline hull
                (26.0, 52.0, 92.0)
            } else if v > 0.78 {
                // Signature golden-teal hull accent stripe
                (198.0, 162.0, 74.0)
            } else if v > 0.64 {
                // Gleaming white lower passenger hull with porthole row
                if (y % 18) < 5 && (x % 12) < 6 {
                    (46.0, 68.0, 94.0)
                } else {
                    (238.0, 241.0, 244.0)
                }
            } else {
                // Multi-tier panoramic glass balcony stateroom decks
                let deck_row = y % 20;
                let cabin_col = x % 14;
                if deck_row < 6 {
                    // Crisp white balcony deck railing
                    (242.0, 244.0, 247.0)
                } else if cabin_col < 2 {
                    // Balcony privacy divider
                    (214.0, 218.0, 224.0)
                } else if hash2(x / 14, y / 20, 953) > 0.45 {
                    // Warm golden illuminated cruise stateroom
                    (234.0, 206.0, 146.0)
                } else {
                    // Tinted azure ocean-reflecting glass
                    (66.0, 96.0, 126.0)
                }
            };
            let idx = ((y * S + x) * 4) as usize;
            r += grain;
            g += grain;
            b += grain;
            data[idx] = clamp_u8(r);
            data[idx + 1] = clamp_u8(g);
            data[idx + 2] = clamp_u8(b);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}

/// Realistic VLCC oil / LNG super-tanker hull & industrial red pipeline deck
/// (`256×256` sRGB): crimson anti-fouling lower hull, charcoal steel freeboard,
/// and terracotta-red main deck with steel walkway piping.
pub(crate) fn tanker_deck_image() -> Image {
    const S: u32 = 256;
    let mut data = vec![0u8; (S * S * 4) as usize];
    for y in 0..S {
        let v = y as f32 / S as f32;
        for x in 0..S {
            let grain = (hash2(x, y, 977) - 0.5) * 9.0;
            let (mut r, mut g, mut b) = if v > 0.78 {
                // Deep oxide-red lower hull waterline
                (142.0, 38.0, 34.0)
            } else if v > 0.52 {
                // Charcoal black-slate heavy tanker hull side
                (38.0, 44.0, 52.0)
            } else if (x % 32) < 4 {
                // Silver-grey steel pipeline manifold / walkway catwalk
                (156.0, 162.0, 168.0)
            } else {
                // Classic maritime oxide-red tanker weather deck
                (146.0, 56.0, 42.0)
            };
            if y % 32 == 0 {
                r *= 0.78;
                g *= 0.78;
                b *= 0.78;
            }
            let idx = ((y * S + x) * 4) as usize;
            data[idx] = clamp_u8(r + grain);
            data[idx + 1] = clamp_u8(g + grain);
            data[idx + 2] = clamp_u8(b + grain);
            data[idx + 3] = 255;
        }
    }
    build_rgba_image(S, data, true)
}
