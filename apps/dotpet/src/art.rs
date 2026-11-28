//! High-Detail CMF / Nothing OLED Sprite Engine v2.0 (466x466 round AMOLED).
//!
//! Faithfully crafts all 3 signature pets at high matrix resolution:
//! 1. DOT-CAT   — 31x26 glowing Nothing LED dot-matrix cat with rich CMF Orange inner ears,
//!                whiskers, 4 paws, wagging curved tail, 9x8 glowing heart & gaze tracking.
//! 2. GLYPH-BOT — 6-layer 3D matte graphite sphere, glossy curved OLED visor with glass sheen,
//!                glowing LED dot eyes, metallic ear-pods, feet & sharp CMF Orange lightning bolt.
//! 3. AXO-GLYPH — 35x27 glowing Nothing LED axolotl with 3 lush fluttering CMF Orange gill fronds
//!                per side, sparkling `+` star eyes, rosy cheeks, curved tail & twinkling stars.

use crate::pet::{Emotion, FxKind, PetKind};
use cmf_wp2_ui::Surface;
use cmf_wp2_ui::color::rgb565;

// Authentic CMF by Nothing / Nothing OS OLED Palette
pub const BG_BLACK: u16 = 0x0000;
pub const LED_WHITE: u16 = rgb565(252, 253, 255);
pub const LED_SOFT: u16 = rgb565(176, 184, 198);
pub const LED_GLOW: u16 = rgb565(82, 90, 106);
pub const LED_DIM: u16 = rgb565(50, 56, 68);
pub const LED_OFF: u16 = rgb565(22, 25, 32);
pub const CMF_ORANGE: u16 = rgb565(255, 78, 27);
pub const CMF_ORANGE_HI: u16 = rgb565(255, 148, 86);
pub const CMF_ORANGE_DK: u16 = rgb565(148, 38, 12);
pub const CMF_RED: u16 = rgb565(246, 48, 58);
pub const GOLD: u16 = rgb565(255, 208, 60);
pub const ICE_BLUE: u16 = rgb565(156, 196, 238);

// 6-step Metallic Graphite Ramp for GLYPH-BOT
const BOT_SHADOW: u16 = rgb565(22, 25, 31);
const BOT_DARK: u16 = rgb565(42, 46, 56);
const BOT_MID: u16 = rgb565(74, 81, 95);
const BOT_LIGHT: u16 = rgb565(116, 126, 142);
const BOT_SHEEN: u16 = rgb565(162, 172, 188);
const BOT_SPEC: u16 = rgb565(204, 212, 224);
const BOT_VISOR_RIM: u16 = rgb565(58, 64, 78);
const BOT_VISOR_BG: u16 = rgb565(8, 10, 14);
const BOT_VISOR_GLASS: u16 = rgb565(34, 40, 52);

/// Draw one crisp circular Nothing LED dot.
#[inline]
pub fn led_dot<S: Surface>(s: &mut S, cx: i32, cy: i32, sz: i32, col: u16) {
    if sz <= 3 {
        s.rect(cx - sz / 2, cy - sz / 2, sz, sz, col);
    } else {
        let half = sz / 2;
        s.rect(cx - half + 1, cy - half, sz - 2, sz, col);
        s.rect(cx - half, cy - half + 1, sz, sz - 2, col);
    }
}

/// Draw a matrix grid where:
/// `#` = bright white LED, `s` = soft white LED, `.` = dim glow dot,
/// `o` = CMF Orange LED, `O` = bright CMF Orange highlight, `d` = dark orange, `g` = gold.
pub fn draw_grid<S: Surface>(
    s: &mut S,
    ox: i32,
    oy: i32,
    rows: &[&[u8]],
    step: i32,
    dot_sz: i32,
) {
    for (ry, row) in rows.iter().enumerate() {
        let py = oy + ry as i32 * step;
        for (rx, &ch) in row.iter().enumerate() {
            let col = match ch {
                b'#' => LED_WHITE,
                b's' => LED_SOFT,
                b'.' => LED_GLOW,
                b'o' => CMF_ORANGE,
                b'O' => CMF_ORANGE_HI,
                b'd' => CMF_ORANGE_DK,
                b'g' => GOLD,
                _ => continue,
            };
            let px = ox + rx as i32 * step;
            led_dot(s, px, py, dot_sz, col);
        }
    }
}

/// Fast horizontal-scanline ellipse helper (smooth 3D shading).
pub fn fill_ellipse<S: Surface>(s: &mut S, cx: i32, cy: i32, rx: i32, ry: i32, col: u16) {
    let rx2 = (rx * rx) as i64;
    let ry2 = (ry * ry) as i64;
    if rx <= 0 || ry <= 0 {
        return;
    }
    for dy in -ry..=ry {
        let num = rx2 * (ry2 - (dy * dy) as i64);
        if num <= 0 {
            continue;
        }
        let dx = cmf_wp2_ui::motion::isqrt((num / ry2) as i32);
        if dx > 0 {
            s.rect(cx - dx, cy + dy, dx * 2, 1, col);
        }
    }
}

/// Fast rounded rectangle helper.
pub fn fill_rrect_fast<S: Surface>(s: &mut S, x: i32, y: i32, w: i32, h: i32, r: i32, col: u16) {
    let r = r.min(w / 2).min(h / 2);
    s.rect(x, y + r, w, h - 2 * r, col);
    for dy in 0..r {
        let d = r - dy;
        let dx = cmf_wp2_ui::motion::isqrt(r * r - d * d);
        let inset = r - dx;
        s.rect(x + inset, y + dy, w - 2 * inset, 1, col);
        s.rect(x + inset, y + h - 1 - dy, w - 2 * inset, 1, col);
    }
}

// ============================================================================
// Pet 1: DOT-CAT (High-Detail 31x26 Nothing LED Matrix!)
// ============================================================================

const CAT_HD: [&[u8]; 26] = [
    b"    ###             ###        ",
    b"   #ooo#           #ooo#       ",
    b"   #oOo#           #oOo#       ",
    b"  #ooOoo#         #ooOoo#      ",
    b"  #ooooo#         #ooooo#      ",
    b"  #oooooo#########oooooo#      ",
    b"  #                     #      ",
    b"  #                     #      ",
    b" ##                     ##     ",
    b"  #                     #      ",
    b"##                       ##    ",
    b"  #                     #      ",
    b" ##                     ##     ",
    b"   #                   #       ",
    b"    ##               ##        ",
    b"      ###         ###          ",
    b"       #           #           ",
    b"       #           #           ",
    b"      #             #          ",
    b"      #             #          ",
    b"      #             #          ",
    b"      #   #  #  #   #          ",
    b"      #   #  #  #   #          ",
    b"      #   #  #  #   #          ",
    b"       #############           ",
    b"                               ",
];

// Lush S-curved tail (relative to col 20, row 14..24)
const CAT_TAIL_HD_0: [&[u8]; 11] = [
    b"     ###  ",
    b"    #   # ",
    b"    #    #",
    b"         #",
    b"        # ",
    b"       #  ",
    b"      #   ",
    b"     #    ",
    b"    #     ",
    b"  ##      ",
    b"##        ",
];
const CAT_TAIL_HD_1: [&[u8]; 11] = [
    b"      ### ",
    b"     #   #",
    b"     #   #",
    b"        # ",
    b"       #  ",
    b"      #   ",
    b"      #   ",
    b"     #    ",
    b"    #     ",
    b"  ##      ",
    b"##        ",
];
const CAT_TAIL_HD_2: [&[u8]; 11] = [
    b"    ###   ",
    b"   #   #  ",
    b"       #  ",
    b"        # ",
    b"        # ",
    b"       #  ",
    b"      #   ",
    b"     #    ",
    b"    #     ",
    b"  ##      ",
    b"##        ",
];

const CROWN_HD: [&[u8]; 4] = [
    b"g   g   g",
    b"go gog og",
    b"oogooogoo",
    b"ggggggggg",
];

pub fn draw_dot_cat<S: Surface>(
    s: &mut S,
    cx: i32,
    cy: i32,
    emotion: Emotion,
    evo: u8,
    tick: u32,
    gaze_dx: i8,
    gaze_dy: i8,
    compact: bool,
) {
    let step = if compact { 4 } else { 6 };
    let dot = if compact { 3 } else { 4 };

    let shake = if emotion == Emotion::Refuse {
        if (tick / 2) % 2 == 0 { -5 } else { 5 }
    } else {
        0
    };
    let bob = if emotion == Emotion::Sleeping {
        ((tick / 16) % 2) as i32 * 2
    } else if emotion == Emotion::Happy || emotion == Emotion::Eating {
        -(((tick / 4) % 2) as i32 * 5)
    } else {
        match (tick / 7) % 4 {
            0 => 0,
            1 => -2,
            2 => -4,
            _ => -1,
        }
    };

    let ox = cx - 13 * step + shake;
    let oy = cy - 12 * step + bob;

    // 1. Main high-detail LED cat silhouette & rich orange ears
    draw_grid(s, ox, oy, &CAT_HD, step, dot);

    // 2. Smooth wagging curved tail
    let tail = if emotion == Emotion::Sleeping {
        &CAT_TAIL_HD_2
    } else {
        match (tick / 6) % 4 {
            0 => &CAT_TAIL_HD_0,
            1 => &CAT_TAIL_HD_1,
            2 => &CAT_TAIL_HD_0,
            _ => &CAT_TAIL_HD_2,
        }
    };
    draw_grid(s, ox + 19 * step, oy + 14 * step, tail, step, dot);

    // 3. Expressive face with gaze tracking! (Head interior cols 5..21, rows 7..13)
    let gx = gaze_dx as i32 * (step / 2);
    let gy = gaze_dy as i32 * (step / 2);
    let blink = emotion == Emotion::Normal && (tick % 68 >= 64);
    let lx = ox + 8 * step + gx;
    let rx = ox + 17 * step + gx;
    let ey = oy + 9 * step + gy;

    if blink || emotion == Emotion::Sleeping {
        for dx in -1..=1 {
            led_dot(s, lx + dx * step, ey + step, dot, LED_SOFT);
            led_dot(s, rx + dx * step, ey + step, dot, LED_SOFT);
        }
    } else {
        match emotion {
            Emotion::Happy => {
                // Iconic smooth 5-dot happy arches `^  ^` (exact reference match!)
                for &(dx, dy) in &[(-2, 1), (-1, 0), (0, 0), (1, 0), (2, 1)] {
                    led_dot(s, lx + dx * step, ey + dy * step, dot, LED_WHITE);
                    led_dot(s, rx + dx * step, ey + dy * step, dot, LED_WHITE);
                }
                // Warm CMF Orange rosy cheeks
                led_dot(s, lx - 2 * step, ey + 3 * step, dot, CMF_ORANGE);
                led_dot(s, rx + 2 * step, ey + 3 * step, dot, CMF_ORANGE);
            }
            Emotion::Eating => {
                // Happy munching `>  <` eyes
                for &(dx, dy) in &[(-1, -1), (0, 0), (1, 1), (0, 0), (-1, 1)] {
                    led_dot(s, lx + dx * step, ey + dy * step, dot, LED_WHITE);
                }
                for &(dx, dy) in &[(1, -1), (0, 0), (-1, 1), (1, 1)] {
                    led_dot(s, rx + dx * step, ey + dy * step, dot, LED_WHITE);
                }
            }
            Emotion::Refuse => {
                // Annoyed/full `X  X`
                for &(dx, dy) in &[(-1, -1), (0, 0), (1, 1), (1, -1), (-1, 1)] {
                    led_dot(s, lx + dx * step, ey + dy * step, dot, CMF_ORANGE);
                    led_dot(s, rx + dx * step, ey + dy * step, dot, CMF_ORANGE);
                }
            }
            Emotion::Hungry => {
                // Big pleading 3x3 shiny eyes
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx.abs() + dy.abs() <= 1 {
                            led_dot(s, lx + dx * step, ey + dy * step, dot, LED_WHITE);
                            led_dot(s, rx + dx * step, ey + dy * step, dot, LED_WHITE);
                        }
                    }
                }
            }
            Emotion::Sad | Emotion::Tired => {
                for &(dx, dy) in &[(-1, 1), (0, 1), (1, 0)] {
                    led_dot(s, lx + dx * step, ey + dy * step, dot, LED_SOFT);
                }
                for &(dx, dy) in &[(-1, 0), (0, 1), (1, 1)] {
                    led_dot(s, rx + dx * step, ey + dy * step, dot, LED_SOFT);
                }
            }
            _ => {
                // Cheerful bright Nothing cat arches (signature calm smile!)
                for &(dx, dy) in &[(-2, 1), (-1, 0), (0, 0), (1, 1)] {
                    led_dot(s, lx + dx * step, ey + dy * step, dot, LED_WHITE);
                }
                for &(dx, dy) in &[(-1, 1), (0, 0), (1, 0), (2, 1)] {
                    led_dot(s, rx + dx * step, ey + dy * step, dot, LED_WHITE);
                }
            }
        }
    }

    // Cat nose & cute `:3` smile
    let mx = ox + 13 * step + gx / 2;
    let my = oy + 12 * step + gy / 2;
    if emotion == Emotion::Eating && (tick / 3) % 2 == 0 {
        led_dot(s, mx, my, dot, CMF_ORANGE);
        led_dot(s, mx - step, my + step, dot, CMF_ORANGE_HI);
        led_dot(s, mx + step, my + step, dot, CMF_ORANGE_HI);
        led_dot(s, mx, my + 2 * step, dot, CMF_ORANGE);
    } else if matches!(emotion, Emotion::Sad | Emotion::Hungry | Emotion::Refuse) {
        led_dot(s, mx, my, dot, LED_SOFT);
        led_dot(s, mx - step, my + step, dot, LED_SOFT);
        led_dot(s, mx + step, my + step, dot, LED_SOFT);
    } else {
        led_dot(s, mx, my, dot, CMF_ORANGE);
        led_dot(s, mx - 2 * step, my + step, dot, LED_WHITE);
        led_dot(s, mx - step, my + step, dot, LED_WHITE);
        led_dot(s, mx + step, my + step, dot, LED_WHITE);
        led_dot(s, mx + 2 * step, my + step, dot, LED_WHITE);
    }

    // Evolution accessories (only on full-size Home stage)
    if !compact {
        if evo >= 1 {
            // LV.3+: Sleek CMF Orange collar + golden bell!
            for dx in 7..=19 {
                let col = if dx == 13 { GOLD } else { CMF_ORANGE };
                led_dot(s, ox + dx * step, oy + 16 * step, dot, col);
            }
            led_dot(s, ox + 13 * step, oy + 17 * step, dot, GOLD);
        }
        if evo >= 3 {
            // LV.8+: Detailed pixel crown neatly floating between ears!
            draw_grid(s, ox + 9 * step, oy - 3 * step, &CROWN_HD, step, dot);
        }
    }
}

// ============================================================================
// Pet 2: GLYPH-BOT (Ultra-Polished 3D Graphite Sphere + Glass Visor + Sharp Bolt)
// ============================================================================

/// Razor-sharp geometric CMF Orange lightning bolt (exact reference silhouette!).
pub fn draw_solid_bolt<S: Surface>(s: &mut S, cx: i32, top_y: i32, h: i32, col: u16, hi: u16) {
    let mid = h * 53 / 100;
    for dy in 0..mid {
        let t = (dy * 100) / mid.max(1);
        let xl = cx + 3 - (t * 16) / 100;
        let xr = cx + 5 + (t * 2) / 100;
        if xr > xl {
            s.rect(xl, top_y + dy, xr - xl, 1, col);
            if xr - xl > 4 {
                s.rect(xl + 1, top_y + dy, 2, 1, hi);
            }
        }
    }
    s.rect(cx - 13, top_y + mid - 2, 26, 4, col);
    let bot_h = (h - mid).max(1);
    for dy in 0..bot_h {
        let t = (dy * 100) / bot_h;
        let xl = cx - 4 - (t * 2) / 100;
        let xr = cx + 13 - (t * 19) / 100;
        if xr > xl {
            s.rect(xl, top_y + mid + dy, xr - xl, 1, col);
        }
    }
}

pub fn draw_glyph_bot<S: Surface>(
    s: &mut S,
    cx: i32,
    cy: i32,
    emotion: Emotion,
    evo: u8,
    tick: u32,
    gaze_dx: i8,
    gaze_dy: i8,
    compact: bool,
) {
    let shake = if emotion == Emotion::Refuse {
        if (tick / 2) % 2 == 0 { -6 } else { 6 }
    } else {
        0
    };
    let bob = if emotion == Emotion::Sleeping {
        ((tick / 14) % 2) as i32 * 2
    } else if emotion == Emotion::Happy || emotion == Emotion::Eating {
        -(((tick / 4) % 2) as i32 * 5)
    } else {
        match (tick / 6) % 4 {
            0 => 0,
            1 => -3,
            2 => -5,
            _ => -1,
        }
    };
    let cx = cx + shake;
    let cy = cy + bob;
    let sc = if compact { 58 } else { 112 }; // 112% bigger full-bleed presence on Home!
    let k = |v: i32| (v * sc) / 100;

    // 1. Sleek chrome antenna + sharp glowing CMF Orange lightning bolt
    s.rect(cx - k(2), cy - k(80), k(4), k(18), BOT_LIGHT);
    s.rect(cx - k(1), cy - k(80), k(2), k(18), BOT_SPEC);
    let bolt_pulse = (tick / 8) % 2 == 0 || emotion == Emotion::Happy;
    let b_col = if bolt_pulse { CMF_ORANGE } else { CMF_ORANGE_HI };
    let b_hi = if bolt_pulse { CMF_ORANGE_HI } else { GOLD };
    draw_solid_bolt(s, cx, cy - k(120), k(42), b_col, b_hi);

    // 2. Two 3D-shaded metallic feet
    fill_rrect_fast(s, cx - k(38), cy + k(54), k(28), k(20), k(10), BOT_DARK);
    fill_rrect_fast(s, cx - k(36), cy + k(54), k(24), k(14), k(7), BOT_MID);
    fill_rrect_fast(s, cx + k(10), cy + k(54), k(28), k(20), k(10), BOT_DARK);
    fill_rrect_fast(s, cx + k(12), cy + k(54), k(24), k(14), k(7), BOT_MID);

    // 3. Side ear-pods (CMF Watch crown silhouette with 3D bevel)
    fill_rrect_fast(s, cx - k(82), cy - k(18), k(16), k(36), k(7), BOT_DARK);
    fill_rrect_fast(s, cx - k(80), cy - k(15), k(12), k(28), k(5), BOT_MID);
    fill_rrect_fast(s, cx + k(66), cy - k(18), k(16), k(36), k(7), BOT_DARK);
    fill_rrect_fast(s, cx + k(68), cy - k(15), k(12), k(28), k(5), BOT_MID);
    if !compact && evo >= 2 {
        s.rect(cx - k(77), cy - k(8), k(4), k(16), CMF_ORANGE);
        s.rect(cx + k(73), cy - k(8), k(4), k(16), CMF_ORANGE);
    }

    // 4. 6-layer 3D shaded matte graphite spherical chassis!
    fill_ellipse(s, cx, cy + k(3), k(71), k(66), BOT_SHADOW);
    fill_ellipse(s, cx, cy, k(70), k(65), BOT_DARK);
    fill_ellipse(s, cx, cy - k(4), k(66), k(58), BOT_MID);
    fill_ellipse(s, cx, cy - k(16), k(56), k(40), BOT_LIGHT);
    fill_ellipse(s, cx, cy - k(34), k(40), k(18), BOT_SHEEN);
    fill_ellipse(s, cx, cy - k(46), k(24), k(7), BOT_SPEC);

    // 5. Recessed glossy curved OLED visor + subtle upper glass reflection!
    fill_rrect_fast(s, cx - k(56), cy - k(34), k(112), k(70), k(30), BOT_VISOR_RIM);
    fill_rrect_fast(s, cx - k(53), cy - k(31), k(106), k(64), k(27), BOT_VISOR_BG);
    // Subtle curved glass highlight along upper visor edge (reference glossy detail!)
    if !compact {
        fill_rrect_fast(s, cx - k(40), cy - k(27), k(80), k(8), k(4), BOT_VISOR_GLASS);
        fill_rrect_fast(s, cx - k(36), cy - k(24), k(72), k(5), k(2), BOT_VISOR_BG);
    }

    // 6. Glowing Nothing LED dot-matrix face inside visor (with gaze tracking!)
    let dstep = if compact { 3 } else { 5 };
    let dsz = if compact { 2 } else { 4 };
    let gx = gaze_dx as i32 * k(5);
    let gy = gaze_dy as i32 * k(4);
    let lex = cx - k(26) + gx;
    let rex = cx + k(26) + gx;
    let ey = cy - k(2) + gy;
    let blink = emotion == Emotion::Normal && (tick % 64 >= 60);

    if blink || emotion == Emotion::Sleeping {
        for dx in -1..=1 {
            led_dot(s, lex + dx * dstep, ey + dstep, dsz, LED_SOFT);
            led_dot(s, rex + dx * dstep, ey + dstep, dsz, LED_SOFT);
        }
    } else {
        match emotion {
            Emotion::Happy => {
                for &(dx, dy) in &[(-1, 1), (0, -1), (1, 1)] {
                    led_dot(s, lex + dx * dstep, ey + dy * dstep, dsz, LED_WHITE);
                    led_dot(s, rex + dx * dstep, ey + dy * dstep, dsz, LED_WHITE);
                }
            }
            Emotion::Eating => {
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx.abs() + dy.abs() <= 1 {
                            led_dot(s, lex + dx * dstep, ey + dy * dstep, dsz, CMF_ORANGE);
                            led_dot(s, rex + dx * dstep, ey + dy * dstep, dsz, CMF_ORANGE);
                        }
                    }
                }
            }
            Emotion::Refuse => {
                for &(dx, dy) in &[(-1, -1), (0, 0), (1, 1), (1, -1), (-1, 1)] {
                    led_dot(s, lex + dx * dstep, ey + dy * dstep, dsz, CMF_ORANGE);
                    led_dot(s, rex + dx * dstep, ey + dy * dstep, dsz, CMF_ORANGE);
                }
            }
            Emotion::Hungry => {
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx.abs() == 1 || dy.abs() == 1 {
                            let c = if (tick / 6) % 2 == 0 { CMF_ORANGE } else { LED_WHITE };
                            led_dot(s, lex + dx * dstep, ey + dy * dstep, dsz, c);
                            led_dot(s, rex + dx * dstep, ey + dy * dstep, dsz, c);
                        }
                    }
                }
            }
            Emotion::Sad | Emotion::Tired => {
                for dx in -1i32..=1 {
                    led_dot(s, lex + dx * dstep, ey + (1 - dx) * (dstep / 2), dsz, LED_SOFT);
                    led_dot(s, rex + dx * dstep, ey + (1 + dx) * (dstep / 2), dsz, LED_SOFT);
                }
            }
            _ => {
                // Iconic glowing bright Nothing LED eyes (larger 4x4 rounded cluster on Home!)
                if !compact {
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let corner = (dx == 0 || dx == 3) && (dy == 0 || dy == 3);
                            let ox_e = (dx - 1) * dstep - dstep / 2;
                            let oy_e = (dy - 1) * dstep - dstep / 2;
                            let col = if corner { LED_GLOW } else { LED_WHITE };
                            led_dot(s, lex + ox_e, ey + oy_e, dsz, col);
                            led_dot(s, rex + ox_e, ey + oy_e, dsz, col);
                        }
                    }
                } else {
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let col = if dx.abs() + dy.abs() <= 1 { LED_WHITE } else { LED_GLOW };
                            led_dot(s, lex + dx * dstep, ey + dy * dstep, dsz, col);
                            led_dot(s, rex + dx * dstep, ey + dy * dstep, dsz, col);
                        }
                    }
                }
            }
        }
    }

    // Cute LED dot smile
    let my = cy + k(16) + gy / 2;
    let mx = cx + gx / 2;
    if matches!(emotion, Emotion::Sad | Emotion::Hungry | Emotion::Refuse) {
        led_dot(s, mx - dstep, my + dstep / 2, dsz, LED_SOFT);
        led_dot(s, mx, my, dsz, LED_SOFT);
        led_dot(s, mx + dstep, my + dstep / 2, dsz, LED_SOFT);
    } else {
        led_dot(s, mx - dstep, my - dstep / 2, dsz, LED_WHITE);
        led_dot(s, mx, my + dstep / 2, dsz, LED_WHITE);
        led_dot(s, mx + dstep, my - dstep / 2, dsz, LED_WHITE);
    }

    // LV.3+ glowing CMF chest status indicator
    if !compact && evo >= 1 {
        led_dot(s, cx, cy + k(48), k(7), if evo >= 3 { GOLD } else { CMF_ORANGE });
    }
}

// ============================================================================
// Pet 3: AXO-GLYPH (High-Detail 35x27 Nothing LED Axolotl + Lush Feathered Gills!)
// ============================================================================

const AXO_HD: [&[u8]; 27] = [
    b"            ###########            ",
    b"          ##           ##          ",
    b"        ##               ##        ",
    b"       #                   #       ",
    b"      #                     #      ",
    b"      #                     #      ",
    b"      #                     #      ",
    b"      #                     #      ",
    b"       #                   #       ",
    b"        ##               ##        ",
    b"          ##           ##          ",
    b"           #           #           ",
    b"         ## #         # ##         ",
    b"        #  #           #  #        ",
    b"           #           #           ",
    b"           #          #            ",
    b"          # #        # #           ",
    b"         #   #        # #          ",
    b"             #        #            ",
    b"              #        #           ",
    b"              #   .    #           ",
    b"               #   .    ##         ",
    b"                #   .     #        ",
    b"                 #    .    #       ",
    b"                  ##      #        ",
    b"                    ######         ",
    b"                                   ",
];

// Lush 3-branch feathered CMF Orange gills (left cols 0..7, right cols 27..34, rows 1..11)
const AXO_GILLS_HD_0: [&[u8]; 11] = [
    b"  do                           od  ",
    b"  oOo                         oOo  ",
    b"   oOo                       oOo   ",
    b"    oo                       oo    ",
    b"doOoo                         oOood",
    b" oOooo                       oooOo ",
    b"   oOo                       oOo   ",
    b"    oo                       oo    ",
    b"  doOo                       oOod  ",
    b"  oOo                         oOo  ",
    b"   d                           d   ",
];

const AXO_GILLS_HD_1: [&[u8]; 11] = [
    b"   do                         od   ",
    b"   oOo                       oOo   ",
    b"    oOo                     oOo    ",
    b"    oo                       oo    ",
    b" doOoo                       oOood ",
    b"  oOooo                     oooOo  ",
    b"   oOo                       oOo   ",
    b"    oo                       oo    ",
    b"   doOo                     oOod   ",
    b"   oOo                       oOo   ",
    b"    d                         d    ",
];

pub fn draw_axo_glyph<S: Surface>(
    s: &mut S,
    cx: i32,
    cy: i32,
    emotion: Emotion,
    evo: u8,
    tick: u32,
    gaze_dx: i8,
    gaze_dy: i8,
    compact: bool,
) {
    let step = if compact { 4 } else { 6 };
    let dot = if compact { 3 } else { 4 };

    let shake = if emotion == Emotion::Refuse {
        if (tick / 2) % 2 == 0 { -5 } else { 5 }
    } else {
        0
    };
    let bob = match (tick / 6) % 6 {
        0 => 0,
        1 => -3,
        2 => -5,
        3 => -3,
        4 => 0,
        _ => 2,
    };

    let ox = cx - 17 * step + shake;
    let oy = cy - 13 * step + bob;

    // 1. High-detail glowing white body + 3 lush feathered CMF Orange gills per side!
    draw_grid(s, ox, oy, &AXO_HD, step, dot);
    let gills = if (tick / 8) % 2 == 0 { &AXO_GILLS_HD_0 } else { &AXO_GILLS_HD_1 };
    draw_grid(s, ox, oy + step, gills, step, dot);

    // 2. Sparkling `+` star eyes & rosy orange cheeks (with gaze tracking!)
    let gx = gaze_dx as i32 * (step / 2);
    let gy = gaze_dy as i32 * (step / 2);
    let lx = ox + 11 * step + gx;
    let rx = ox + 23 * step + gx;
    let ey = oy + 5 * step + gy;
    let blink = emotion == Emotion::Normal && (tick % 66 >= 62);

    if blink || emotion == Emotion::Sleeping {
        for dx in -1..=1 {
            led_dot(s, lx + dx * step, ey, dot, LED_SOFT);
            led_dot(s, rx + dx * step, ey, dot, LED_SOFT);
        }
    } else if emotion == Emotion::Happy {
        for &(dx, dy) in &[(-1, 1), (0, 0), (1, 1)] {
            led_dot(s, lx + dx * step, ey + dy * step, dot, LED_WHITE);
            led_dot(s, rx + dx * step, ey + dy * step, dot, LED_WHITE);
        }
    } else if emotion == Emotion::Refuse {
        for &(dx, dy) in &[(-1, -1), (0, 0), (1, 1), (1, -1), (-1, 1)] {
            led_dot(s, lx + dx * step, ey + dy * step, dot, CMF_ORANGE);
            led_dot(s, rx + dx * step, ey + dy * step, dot, CMF_ORANGE);
        }
    } else if matches!(emotion, Emotion::Sad | Emotion::Tired) {
        led_dot(s, lx, ey, dot, LED_SOFT);
        led_dot(s, rx, ey, dot, LED_SOFT);
    } else {
        // Signature sparkly `+` pixel eyes from reference #3!
        let core = if emotion == Emotion::Hungry { CMF_ORANGE } else { LED_WHITE };
        for &(dx, dy) in &[(0, -1), (0, 1), (-1, 0), (1, 0)] {
            led_dot(s, lx + dx * step, ey + dy * step, dot, LED_SOFT);
            led_dot(s, rx + dx * step, ey + dy * step, dot, LED_SOFT);
        }
        led_dot(s, lx, ey, dot, core);
        led_dot(s, rx, ey, dot, core);
    }

    // Rosy CMF Orange cheeks + adorable axolotl smile
    led_dot(s, lx - 2 * step, ey + 2 * step, dot, CMF_ORANGE);
    led_dot(s, rx + 2 * step, ey + 2 * step, dot, CMF_ORANGE);
    let mx = ox + 17 * step + gx / 2;
    let my = oy + 8 * step + gy / 2;
    let curve = if matches!(emotion, Emotion::Sad | Emotion::Hungry | Emotion::Refuse) {
        -step / 2
    } else {
        step / 2
    };
    led_dot(s, mx - 2 * step, my, dot, LED_WHITE);
    led_dot(s, mx - step, my + curve, dot, LED_WHITE);
    led_dot(s, mx, my + curve, dot, LED_WHITE);
    led_dot(s, mx + step, my + curve, dot, LED_WHITE);
    led_dot(s, mx + 2 * step, my, dot, LED_WHITE);

    // Ambient twinkling stars around AXO-GLYPH (only in full Home view — never leaks in mini-game!)
    if !compact {
        let tw = (tick / 9) % 2 == 0;
        draw_star_plus(s, cx + 62, cy - 84, 7, if tw { CMF_ORANGE } else { CMF_ORANGE_DK });
        draw_star_plus(s, cx - 84, cy + 36, 7, if tw { LED_WHITE } else { LED_DIM });
        led_dot(s, cx - 42, cy - 78, 3, LED_SOFT);
        led_dot(s, cx + 92, cy + 16, 3, LED_SOFT);
        led_dot(s, cx - 58, cy + 68, 4, if tw { CMF_ORANGE_DK } else { CMF_ORANGE });
        if evo >= 1 {
            draw_star_plus(s, cx + 76, cy + 56, 6, if evo >= 3 { GOLD } else { CMF_ORANGE });
        }
        if evo >= 3 {
            draw_grid(s, ox + 13 * step, oy - 4 * step, &CROWN_HD, step, dot);
        }
    }
}

pub fn draw_star_plus<S: Surface>(s: &mut S, cx: i32, cy: i32, arm: i32, col: u16) {
    let a = arm.max(3);
    s.rect(cx - 1, cy - a, 3, a * 2 + 1, col);
    s.rect(cx - a, cy - 1, a * 2 + 1, 3, col);
}

// ============================================================================
// Pet Dispatch + Signature Floating Heart + Action Icons
// ============================================================================

pub fn draw_pet<S: Surface>(
    s: &mut S,
    kind: PetKind,
    cx: i32,
    cy: i32,
    emotion: Emotion,
    evo: u8,
    tick: u32,
    gaze_dx: i8,
    gaze_dy: i8,
    compact: bool,
) {
    match kind {
        PetKind::DotCat => draw_dot_cat(s, cx, cy, emotion, evo, tick, gaze_dx, gaze_dy, compact),
        PetKind::GlyphBot => draw_glyph_bot(s, cx, cy, emotion, evo, tick, gaze_dx, gaze_dy, compact),
        PetKind::AxoGlyph => draw_axo_glyph(s, cx, cy, emotion, evo, tick, gaze_dx, gaze_dy, compact),
    }
}

const HEART_9X8: [&[u8]; 8] = [
    b" oo   oo ",
    b"oOOo oOOo",
    b"oOOOoOOOo",
    b"oOOOOOOOo",
    b" oOOOOOo ",
    b"  oOOOo  ",
    b"   oOo   ",
    b"    o    ",
];

pub fn draw_big_heart<S: Surface>(s: &mut S, cx: i32, cy: i32) {
    draw_grid(s, cx - 16, cy - 14, &HEART_9X8, 4, 3);
}

pub fn draw_fx_particle<S: Surface>(s: &mut S, kind: FxKind, x: i32, y: i32) {
    match kind {
        FxKind::None => {}
        FxKind::Heart => draw_big_heart(s, x, y),
        FxKind::Zzz => {
            s.rect(x - 6, y - 6, 12, 3, LED_SOFT);
            s.rect(x, y - 3, 4, 3, LED_SOFT);
            s.rect(x - 3, y, 4, 3, LED_SOFT);
            s.rect(x - 6, y + 3, 12, 3, LED_SOFT);
        }
        FxKind::Snack => {
            led_dot(s, x, y, 10, CMF_ORANGE);
            led_dot(s, x - 2, y - 2, 4, CMF_ORANGE_HI);
        }
        FxKind::Spark => draw_star_plus(s, x, y, 6, GOLD),
        FxKind::Bolt => draw_solid_bolt(s, x, y - 10, 20, CMF_ORANGE, CMF_ORANGE_HI),
    }
}

/// Crisp geometric icons for the 3 bottom circular action buttons (Feed, Play, Sleep).
pub fn draw_icon_feed<S: Surface>(s: &mut S, cx: i32, cy: i32, col: u16) {
    // Minimalist fork + rounded spoon
    s.rect(cx - 10, cy - 11, 2, 10, col);
    s.rect(cx - 6, cy - 11, 2, 10, col);
    s.rect(cx - 10, cy - 2, 6, 3, col);
    s.rect(cx - 8, cy + 1, 3, 11, col);
    fill_ellipse(s, cx + 7, cy - 6, 4, 6, col);
    s.rect(cx + 5, cy, 3, 12, col);
}

pub fn draw_icon_play<S: Surface>(s: &mut S, cx: i32, cy: i32, col: u16) {
    for i in 0..11 {
        let h = (11 - i) * 2;
        s.rect(cx - 7 + i * 2, cy - h / 2, 2, h, col);
    }
}

pub fn draw_icon_sleep<S: Surface>(s: &mut S, cx: i32, cy: i32, col: u16, active: bool) {
    let c = if active { CMF_ORANGE } else { col };
    let bg = if active { rgb565(38, 42, 52) } else { rgb565(24, 27, 34) };
    fill_ellipse(s, cx - 2, cy + 2, 11, 11, c);
    fill_ellipse(s, cx + 4, cy - 3, 10, 10, bg);
    // Crisp tiny Z
    s.rect(cx + 5, cy - 12, 8, 2, LED_WHITE);
    s.rect(cx + 10, cy - 10, 2, 2, LED_WHITE);
    s.rect(cx + 8, cy - 8, 2, 2, LED_WHITE);
    s.rect(cx + 5, cy - 6, 8, 2, LED_WHITE);
}
