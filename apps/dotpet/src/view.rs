//! Full-Bleed Nothing OS / CMF Watch Pro 2 OLED Renderer v2.2 (466x466 round AMOLED).
//!
//! - Uses the ENTIRE 466x466 round canvas (outer arcs right at r=216..225 next to the bezel!).
//! - 100% custom Nothing 5x7 dot-matrix & crisp sans typography (`font.rs`), ZERO chunky stock text.
//! - Built-in instant EN / RU localization toggle (Select + Stats) saved in NAND.
//! - Zero-trail full arena clearing in DOT CATCH and crisp 4-arc Nothing Glyph visuals in GLYPH RUSH.

use crate::art::{
    BG_BLACK, CMF_ORANGE, CMF_ORANGE_DK, CMF_ORANGE_HI, CMF_RED, GOLD, ICE_BLUE, LED_DIM, LED_GLOW,
    LED_OFF, LED_SOFT, LED_WHITE, draw_big_heart, draw_fx_particle, draw_icon_feed, draw_icon_play,
    draw_icon_sleep, draw_pet, draw_star_plus, led_dot,
};
use crate::font::{draw_text, draw_text_center, draw_text_right, fmt_lv, fmt_u32};
use crate::pet::{DropKind, Emotion, FoodKind, FxKind, GameKind, Lang, PetApp, PetKind, Screen};
use cmf_wp2_ui::color::{BLACK, Rgb};
use cmf_wp2_ui::draw::{arc, disc, ring, rrect};
use cmf_wp2_ui::{C, SIZE, Surface};

const RGB_ORANGE: Rgb = Rgb(255, 78, 27);
const RGB_ORANGE_DIM: Rgb = Rgb(106, 32, 14);
const RGB_RED: Rgb = Rgb(246, 48, 58);
const RGB_WHITE: Rgb = Rgb(250, 252, 255);
const RGB_ICE: Rgb = Rgb(156, 196, 238);
const RGB_TRACK: Rgb = Rgb(30, 34, 44);
const RGB_RIM: Rgb = Rgb(62, 68, 82);
const RGB_BTN: Rgb = Rgb(24, 27, 34);
const RGB_BTN_HI: Rgb = Rgb(38, 42, 52);
const RGB_CARD: Rgb = Rgb(18, 20, 27);
const RGB_CARD_RIM: Rgb = Rgb(50, 56, 68);

#[inline]
const fn tr<'a>(lang: Lang, en: &'a str, ru: &'a str) -> &'a str {
    match lang {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

// ============================================================================
// Hit Targets (Full-bleed 466x466 round screen!)
// ============================================================================

// Home screen
pub const BTN_TOP_HUD: (i32, i32, i32, i32) = (128, 12, 210, 62);
pub const PET_STAGE_HIT: (i32, i32, i32, i32) = (96, 78, 274, 272);
pub const BTN_FEED: (i32, i32, i32, i32) = (118, 366, 68, 68);
pub const BTN_PLAY: (i32, i32, i32, i32) = (199, 366, 68, 68);
pub const BTN_SLEEP: (i32, i32, i32, i32) = (280, 366, 68, 68);

// Select screen
pub const BTN_SEL_PREV: (i32, i32, i32, i32) = (14, 174, 76, 118);
pub const BTN_SEL_NEXT: (i32, i32, i32, i32) = (376, 174, 76, 118);
pub const BTN_SEL_LANG: (i32, i32, i32, i32) = (176, 336, 114, 30);
pub const BTN_SEL_OK: (i32, i32, i32, i32) = (128, 376, 210, 50);

// Feed Menu screen
pub const BTN_FOOD_KIBBLE: (i32, i32, i32, i32) = (68, 114, 330, 70);
pub const BTN_FOOD_BERRY: (i32, i32, i32, i32) = (68, 196, 330, 70);
pub const BTN_FOOD_ROLL: (i32, i32, i32, i32) = (68, 278, 330, 70);
pub const BTN_MENU_BACK: (i32, i32, i32, i32) = (158, 376, 150, 46);

// Game Menu screen
pub const BTN_GAME_CATCH: (i32, i32, i32, i32) = (64, 126, 338, 102);
pub const BTN_GAME_RUSH: (i32, i32, i32, i32) = (64, 244, 338, 102);

// Stats screen (twin bottom pills: Lang toggle + Back)
pub const BTN_STATS_SWITCH: (i32, i32, i32, i32) = (96, 316, 274, 48);
pub const BTN_STATS_LANG: (i32, i32, i32, i32) = (104, 378, 124, 44);
pub const BTN_STATS_BACK: (i32, i32, i32, i32) = (238, 378, 124, 44);

// Result screen
pub const BTN_RES_AGAIN: (i32, i32, i32, i32) = (108, 320, 250, 48);
pub const BTN_RES_HOME: (i32, i32, i32, i32) = (158, 380, 150, 44);

#[inline]
pub fn hit_rect(r: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
}

/// Determine which Glyph Rush quadrant (0=Top, 1=Right, 2=Bottom, 3=Left) a tap hits.
pub fn tap_to_rush_segment(x: i32, y: i32) -> Option<u8> {
    let dx = x - C;
    let dy = y - C;
    if dx * dx + dy * dy < 30 * 30 {
        return None;
    }
    if dx.abs() > dy.abs() {
        Some(if dx > 0 { 1 } else { 3 })
    } else {
        Some(if dy > 0 { 2 } else { 0 })
    }
}

/// Differential renderer cache (kept in `static mut` on watch!).
pub struct ViewState {
    pub valid: bool,
    pub screen: Screen,
    pub kind: PetKind,
    pub browse_kind: PetKind,
    pub lang: Lang,
    pub hunger_pct: u8,
    pub mood_pct: u8,
    pub energy_pct: u8,
    pub level: u16,
    pub xp_dots: u8,
    pub bits: u16,
    pub sleeping: bool,
    pub charging: bool,
    pub old_score: u16,
    pub old_lives: u8,
    pub old_sec: u8,
    pub old_combo: u8,
    pub old_rush_seg: u8,
    pub old_rush_ok: u8,
    pub old_rush_err: u8,
}

impl ViewState {
    pub const fn new() -> Self {
        Self {
            valid: false,
            screen: Screen::Select,
            kind: PetKind::DotCat,
            browse_kind: PetKind::DotCat,
            lang: Lang::En,
            hunger_pct: 255,
            mood_pct: 255,
            energy_pct: 255,
            level: 0,
            xp_dots: 255,
            bits: u16::MAX,
            sleeping: false,
            charging: false,
            old_score: u16::MAX,
            old_lives: 255,
            old_sec: 255,
            old_combo: 255,
            old_rush_seg: 255,
            old_rush_ok: 255,
            old_rush_err: 255,
        }
    }

    pub fn invalidate(&mut self) {
        self.valid = false;
    }
}

/// Draw a sleek Nothing OS glass card with a crisp 2px rim.
fn draw_card<S: Surface>(s: &mut S, x: i32, y: i32, w: i32, h: i32, r: i32, highlight: bool) {
    let rim = if highlight { RGB_ORANGE } else { RGB_CARD_RIM };
    rrect(s, x, y, w, h, r, rim, BLACK);
    rrect(s, x + 2, y + 2, w - 4, h - 4, (r - 2).max(4), RGB_CARD, rim);
}

pub fn render<S: Surface>(s: &mut S, app: &PetApp, v: &mut ViewState) {
    let screen_changed = !v.valid || v.screen != app.screen || v.lang != app.save.lang;
    if screen_changed {
        s.rect(0, 0, SIZE, SIZE, BG_BLACK);
        v.valid = true;
        v.screen = app.screen;
        v.lang = app.save.lang;
        v.hunger_pct = 255;
        v.mood_pct = 255;
        v.energy_pct = 255;
        v.level = 0;
        v.xp_dots = 255;
        v.bits = u16::MAX;
        v.old_score = u16::MAX;
        v.old_lives = 255;
        v.old_sec = 255;
        v.old_combo = 255;
        v.old_rush_seg = 255;
        v.old_rush_ok = 255;
        v.old_rush_err = 255;
    }

    match app.screen {
        Screen::Select => render_select(s, app, v, screen_changed),
        Screen::Home => render_home(s, app, v, screen_changed),
        Screen::FeedMenu => {
            if screen_changed || v.bits != app.save.bits || v.hunger_pct != app.save.hunger_pct() {
                v.bits = app.save.bits;
                v.hunger_pct = app.save.hunger_pct();
                render_feed_menu(s, app);
            }
        }
        Screen::GameMenu => {
            if screen_changed {
                render_game_menu(s, app);
            }
        }
        Screen::Stats => {
            if screen_changed {
                render_stats(s, app);
            }
        }
        Screen::DotCatch => render_dot_catch(s, app, v, screen_changed),
        Screen::GlyphRush => render_glyph_rush(s, app, v, screen_changed),
        Screen::GameResult => {
            if screen_changed {
                render_game_result(s, app);
            }
        }
    }
}

// ============================================================================
// Screen 1: Full-Bleed Pet Picker (with instant EN / RU pill!)
// ============================================================================

fn render_select<S: Surface>(s: &mut S, app: &PetApp, v: &mut ViewState, full: bool) {
    let lang = app.save.lang;
    let kind_changed = full || v.browse_kind != app.browse_kind;
    if kind_changed {
        v.browse_kind = app.browse_kind;
        s.rect(0, 0, SIZE, SIZE, BG_BLACK);

        ring(s, C, C, 222, 225, RGB_TRACK, BLACK);

        for i in 0..3 {
            let active = i as u8 == app.browse_kind as u8;
            let dx = C + (i as i32 - 1) * 18;
            led_dot(s, dx, 28, if active { 9 } else { 6 }, if active { CMF_ORANGE } else { LED_DIM });
        }

        draw_text_center(s, C, 46, app.browse_kind.name(), 4, 4, LED_WHITE, true);
        draw_text_center(s, C, 80, app.browse_kind.subtitle(lang), 2, 3, LED_SOFT, false);

        disc(s, 48, 226, 24, RGB_BTN, BLACK);
        ring(s, 48, 226, 23, 25, RGB_RIM, BLACK);
        draw_text_center(s, 47, 215, "<", 3, 2, LED_WHITE, false);

        disc(s, 418, 226, 24, RGB_BTN, BLACK);
        ring(s, 418, 226, 23, 25, RGB_RIM, BLACK);
        draw_text_center(s, 419, 215, ">", 3, 2, LED_WHITE, false);

        // Compact EN / RU switcher pill right above SELECT
        draw_card(s, BTN_SEL_LANG.0, BTN_SEL_LANG.1, BTN_SEL_LANG.2, BTN_SEL_LANG.3, 15, false);
        draw_text(s, BTN_SEL_LANG.0 + 18, BTN_SEL_LANG.1 + 8, "EN", 2, 2, if lang == Lang::En { CMF_ORANGE } else { LED_DIM }, false);
        draw_text_center(s, C, BTN_SEL_LANG.1 + 8, "/", 2, 1, LED_DIM, false);
        draw_text_right(s, BTN_SEL_LANG.0 + BTN_SEL_LANG.2 - 18, BTN_SEL_LANG.1 + 8, "RU", 2, 2, if lang == Lang::Ru { CMF_ORANGE } else { LED_DIM }, false);

        // Bottom CMF Orange Select pill
        rrect(s, BTN_SEL_OK.0, BTN_SEL_OK.1, BTN_SEL_OK.2, BTN_SEL_OK.3, 25, RGB_ORANGE, BLACK);
        draw_text_center(s, C, BTN_SEL_OK.1 + 15, tr(lang, "SELECT", "ВЫБРАТЬ"), 3, 3, LED_WHITE, false);
    }

    // Live animated pet preview (fits cleanly above y=334!)
    s.rect(86, 102, 294, 230, BG_BLACK);
    draw_pet(s, app.browse_kind, C, 224, Emotion::Happy, 0, app.tick, 0, 0, false);
}

// ============================================================================
// Screen 2: Full-Bleed Tamagotchi Home
// ============================================================================

fn render_home<S: Surface>(s: &mut S, app: &PetApp, v: &mut ViewState, full: bool) {
    let lang = app.save.lang;
    let hp = app.save.hunger_pct();
    let mp = app.save.mood_pct();
    let ep = app.save.energy_pct();
    let xp_dots = app.save.xp_dots();

    let chrome_dirty = full
        || v.kind != app.save.kind
        || v.hunger_pct != hp
        || v.mood_pct != mp
        || v.energy_pct != ep
        || v.level != app.save.level
        || v.xp_dots != xp_dots
        || v.sleeping != app.save.sleeping
        || v.charging != app.charging;

    if chrome_dirty {
        v.kind = app.save.kind;
        v.hunger_pct = hp;
        v.mood_pct = mp;
        v.energy_pct = ep;
        v.level = app.save.level;
        v.xp_dots = xp_dots;
        v.sleeping = app.save.sleeping;
        v.charging = app.charging;

        // 1. Full-bleed curved outer stat arcs right along the watch bezel
        let h_span = ((hp as u32) * 20_400) / 100;
        let h_col = if hp < 30 { RGB_ORANGE } else { RGB_WHITE };
        arc(s, C, C, 216, 224, 23_400, 20_400, RGB_TRACK, None, BLACK);
        if h_span > 200 {
            arc(s, C, C, 216, 224, 23_400, h_span, h_col, None, BLACK);
        }

        let m_span = ((mp as u32) * 20_400) / 100;
        arc(s, C, C, 216, 224, 54_500, 20_400, RGB_TRACK, None, BLACK);
        if m_span > 200 {
            arc(s, C, C, 216, 224, 54_500, m_span, RGB_ORANGE, None, BLACK);
        }

        let e_span = ((ep as u32) * 18_000) / 100;
        let e_col = if app.save.sleeping || app.charging {
            RGB_ORANGE
        } else if ep < 25 {
            RGB_ORANGE_DIM
        } else {
            RGB_ICE
        };
        arc(s, C, C, 204, 209, 24_600, 18_000, RGB_TRACK, None, BLACK);
        if e_span > 200 {
            arc(s, C, C, 204, 209, 24_600, e_span, e_col, None, BLACK);
        }

        // Micro-labels cleanly tucked inside the lower curves
        draw_text(s, 84, 356, tr(lang, "FOOD", "СЫТ"), 2, 1, LED_GLOW, false);
        draw_text_right(s, 382, 356, tr(lang, "MOOD", "НСТ"), 2, 1, LED_GLOW, false);

        // 2. Top 7-LED XP bar + dot-matrix "LV.X"
        s.rect(144, 14, 178, 56, BG_BLACK);
        for i in 0..7 {
            let dx = C + (i as i32 - 3) * 15;
            let lit = (i as u8) < xp_dots;
            let col = if lit {
                if i == 0 || app.levelup_ticks > 0 { CMF_ORANGE } else { LED_WHITE }
            } else {
                LED_DIM
            };
            led_dot(s, dx, 26, 7, col);
        }
        let mut lv_buf = [0u8; 8];
        let lv_str = fmt_lv(app.save.level, &mut lv_buf);
        let lv_col = if app.levelup_ticks > 0 { CMF_ORANGE } else { LED_WHITE };
        draw_text_center(s, C, 40, lv_str, 3, 4, lv_col, true);

        // 3. Bottom 3 circular glass action buttons
        disc(s, 152, 400, 31, RGB_BTN, BLACK);
        ring(s, 152, 400, 30, 32, if hp < 30 { RGB_ORANGE } else { RGB_RIM }, BLACK);
        draw_icon_feed(s, 152, 400, if hp < 30 { CMF_ORANGE } else { LED_WHITE });

        disc(s, 233, 400, 31, RGB_BTN_HI, BLACK);
        ring(s, 233, 400, 30, 32, if !app.save.sleeping { RGB_ORANGE } else { RGB_RIM }, BLACK);
        draw_icon_play(s, 235, 400, LED_WHITE);

        disc(s, 314, 400, 31, if app.save.sleeping { RGB_BTN_HI } else { RGB_BTN }, BLACK);
        ring(s, 314, 400, 30, 32, if app.save.sleeping { RGB_ORANGE } else { RGB_RIM }, BLACK);
        draw_icon_sleep(s, 314, 400, LED_WHITE, app.save.sleeping);
    }

    // 4. Center animated pet stage
    s.rect(94, 76, 278, 280, BG_BLACK);

    if app.save.sleeping {
        let dim_star = if (app.tick / 12) % 2 == 0 { LED_DIM } else { LED_OFF };
        draw_star_plus(s, 128, 122, 5, dim_star);
        draw_star_plus(s, 338, 134, 6, LED_DIM);
        draw_star_plus(s, 122, 294, 4, LED_DIM);
    }

    let emo = app.emotion();
    draw_pet(
        s,
        app.save.kind,
        C,
        222,
        emo,
        app.save.evo_tier(),
        app.tick,
        app.gaze_dx,
        app.gaze_dy,
        false,
    );

    if app.save.kind == PetKind::DotCat && matches!(emo, Emotion::Happy | Emotion::Normal) && app.save.mood >= 650 {
        let hy = 178 + (((app.tick / 10) % 2) as i32 * 4);
        draw_big_heart(s, 334, hy);
    }

    for p in &app.fx {
        if p.kind != FxKind::None {
            let px = (p.x as i32).clamp(112, 354);
            let py = (p.y as i32).clamp(92, 332);
            draw_fx_particle(s, p.kind, px, py);
        }
    }

    let status_txt = if app.toast_ticks > 0 {
        match app.toast_kind {
            1 => Some((tr(lang, "YUMMY!", "ВКУСНО!"), CMF_ORANGE)),
            2 => Some((tr(lang, "I AM FULL!", "Я УЖЕ СЫТ!"), LED_SOFT)),
            3 => Some((tr(lang, "NEED BITS", "МАЛО BITS"), CMF_RED)),
            4 => Some((tr(lang, "WAIT...", "ПОДОЖДИ..."), LED_SOFT)),
            5 => Some((tr(lang, "+MOOD", "+НАСТРОЙ"), CMF_ORANGE)),
            6 => Some((tr(lang, "SLEEP MODE", "РЕЖИМ СНА"), ICE_BLUE)),
            7 => Some((tr(lang, "LEVEL UP!", "НОВЫЙ УРОВЕНЬ!"), GOLD)),
            8 => Some((tr(lang, "NEED SLEEP!", "НУЖЕН СОН!"), ICE_BLUE)),
            _ => None,
        }
    } else if app.save.sleeping {
        Some((tr(lang, "SLEEPING +EN", "СПИТ +ЭНЕРГИЯ"), LED_GLOW))
    } else if hp < 28 {
        Some((tr(lang, "HUNGRY!", "ХОЧУ ЕСТЬ!"), CMF_ORANGE))
    } else if ep < 24 {
        Some((tr(lang, "SLEEPY...", "ХОЧУ СПАТЬ"), ICE_BLUE))
    } else {
        None
    };

    if let Some((txt, col)) = status_txt {
        draw_text_center(s, C, 336, txt, 2, 2, col, false);
    }
}

// ============================================================================
// Screen 3: Nothing OS Feed Menu
// ============================================================================

fn render_feed_menu<S: Surface>(s: &mut S, app: &PetApp) {
    let lang = app.save.lang;
    s.rect(0, 0, SIZE, SIZE, BG_BLACK);
    ring(s, C, C, 222, 225, RGB_TRACK, BLACK);

    draw_text_center(s, C, 32, tr(lang, "FEED", "ПИТАНИЕ"), 3, 3, LED_WHITE, true);

    let mut b_buf = [0u8; 12];
    let b_str = fmt_u32(app.save.bits as u32, &mut b_buf);
    draw_text(s, 108, 72, "BITS:", 2, 2, LED_SOFT, false);
    draw_text(s, 172, 72, b_str, 2, 2, GOLD, false);

    let mut h_buf = [0u8; 12];
    let h_str = fmt_u32(app.save.hunger_pct() as u32, &mut h_buf);
    draw_text(s, 240, 72, tr(lang, "FOOD:", "СЫТ:"), 2, 2, LED_SOFT, false);
    let val_x = if lang == Lang::En { 306 } else { 294 };
    draw_text(s, val_x, 72, h_str, 2, 2, if app.save.hunger >= 920 { CMF_ORANGE } else { LED_WHITE }, false);
    draw_text(s, val_x + 34, 72, "%", 2, 1, LED_DIM, false);

    let full_stomach = app.save.hunger >= 920;

    // Card 1: Free Kibble
    let cd_s = (app.free_feed_cd + 24) / 25;
    draw_card(s, BTN_FOOD_KIBBLE.0, BTN_FOOD_KIBBLE.1, BTN_FOOD_KIBBLE.2, BTN_FOOD_KIBBLE.3, 18, !full_stomach && cd_s == 0);
    draw_text(s, 88, 128, tr(lang, "KIBBLE", "КОРМ"), 3, 2, if full_stomach || cd_s > 0 { LED_DIM } else { LED_WHITE }, false);
    draw_text(s, 88, 156, tr(lang, "+24 FOOD", "+24 СЫТ"), 2, 2, LED_SOFT, false);
    if full_stomach {
        draw_text_right(s, 378, 140, tr(lang, "FULL", "СЫТ"), 2, 2, CMF_ORANGE, false);
    } else if cd_s > 0 {
        let mut cbuf = [0u8; 12];
        let cs = fmt_u32(cd_s as u32, &mut cbuf);
        draw_text_right(s, 366, 140, cs, 2, 2, LED_SOFT, false);
        draw_text_right(s, 380, 140, tr(lang, "S", "С"), 2, 1, LED_DIM, false);
    } else {
        draw_text_right(s, 378, 140, "FREE", 2, 2, CMF_ORANGE, false);
    }

    // Card 2: Energy Berry (15 BITS)
    let can_berry = !full_stomach && app.save.bits >= FoodKind::Berry.cost();
    draw_card(s, BTN_FOOD_BERRY.0, BTN_FOOD_BERRY.1, BTN_FOOD_BERRY.2, BTN_FOOD_BERRY.3, 18, false);
    draw_text(s, 88, 210, tr(lang, "BERRY", "ЯГОДА"), 3, 2, if can_berry { ICE_BLUE } else { LED_DIM }, false);
    draw_text(s, 88, 238, tr(lang, "+22 FOOD +24 EN", "+22 СЫТ +24 ЭНР"), 2, 1, LED_SOFT, false);
    draw_text_right(s, 378, 222, "15 B", 2, 2, if can_berry { GOLD } else { LED_DIM }, false);

    // Card 3: CMF Roll (30 BITS)
    let can_roll = !full_stomach && app.save.bits >= FoodKind::Roll.cost();
    draw_card(s, BTN_FOOD_ROLL.0, BTN_FOOD_ROLL.1, BTN_FOOD_ROLL.2, BTN_FOOD_ROLL.3, 18, false);
    draw_text(s, 88, 292, tr(lang, "CMF ROLL", "CMF-РОЛЛ"), 3, 2, if can_roll { CMF_ORANGE } else { LED_DIM }, false);
    draw_text(s, 88, 320, tr(lang, "+45 FOOD +20 MD", "+45 СЫТ +20 НСТ"), 2, 1, LED_SOFT, false);
    draw_text_right(s, 378, 304, "30 B", 2, 2, if can_roll { GOLD } else { LED_DIM }, false);

    rrect(s, BTN_MENU_BACK.0, BTN_MENU_BACK.1, BTN_MENU_BACK.2, BTN_MENU_BACK.3, 22, RGB_BTN, BLACK);
    draw_text_center(s, C, BTN_MENU_BACK.1 + 15, tr(lang, "BACK", "НАЗАД"), 2, 3, LED_SOFT, false);
}

// ============================================================================
// Screen 4: Nothing OS Mini-Games Hub
// ============================================================================

fn render_game_menu<S: Surface>(s: &mut S, app: &PetApp) {
    let lang = app.save.lang;
    s.rect(0, 0, SIZE, SIZE, BG_BLACK);
    ring(s, C, C, 222, 225, RGB_TRACK, BLACK);

    draw_text_center(s, C, 36, tr(lang, "GAMES", "ИГРЫ"), 4, 4, LED_WHITE, true);
    draw_text_center(s, C, 78, tr(lang, "EARN BITS AND XP", "ЗАРАБОТАЙ BITS И XP"), 2, 2, LED_SOFT, false);

    // Game 1: DOT CATCH
    draw_card(s, BTN_GAME_CATCH.0, BTN_GAME_CATCH.1, BTN_GAME_CATCH.2, BTN_GAME_CATCH.3, 22, true);
    draw_text(s, 86, 144, "DOT CATCH", 3, 3, CMF_ORANGE, true);
    draw_text(s, 86, 178, tr(lang, "CATCH ORBS + STARS", "ЛОВИ СФЕРЫ И ЗВЕЗДЫ"), 2, 1, LED_SOFT, false);
    let mut b1 = [0u8; 12];
    let s1 = fmt_u32(app.save.best_catch as u32, &mut b1);
    draw_text(s, 86, 200, tr(lang, "BEST:", "РЕКОРД:"), 2, 1, LED_GLOW, false);
    draw_text(s, if lang == Lang::En { 154 } else { 174 }, 200, s1, 2, 2, GOLD, false);
    draw_text_right(s, 382, 166, ">", 3, 2, CMF_ORANGE, false);

    // Game 2: GLYPH RUSH
    draw_card(s, BTN_GAME_RUSH.0, BTN_GAME_RUSH.1, BTN_GAME_RUSH.2, BTN_GAME_RUSH.3, 22, false);
    draw_text(s, 86, 262, "GLYPH RUSH", 3, 3, LED_WHITE, true);
    draw_text(s, 86, 296, tr(lang, "TAP THE GLOWING ARC", "ЖМИ НА ВСПЫШКУ ДУГИ"), 2, 1, LED_SOFT, false);
    let mut b2 = [0u8; 12];
    let s2 = fmt_u32(app.save.best_rush as u32, &mut b2);
    draw_text(s, 86, 318, tr(lang, "BEST:", "РЕКОРД:"), 2, 1, LED_GLOW, false);
    draw_text(s, if lang == Lang::En { 154 } else { 174 }, 318, s2, 2, 2, GOLD, false);
    draw_text_right(s, 382, 284, ">", 3, 2, LED_WHITE, false);

    rrect(s, BTN_MENU_BACK.0, BTN_MENU_BACK.1, BTN_MENU_BACK.2, BTN_MENU_BACK.3, 22, RGB_BTN, BLACK);
    draw_text_center(s, C, BTN_MENU_BACK.1 + 15, tr(lang, "BACK", "НАЗАД"), 2, 3, LED_SOFT, false);
}

// ============================================================================
// Screen 5: Nothing OS Stats, Pet Switcher & EN/RU Language Toggle
// ============================================================================

fn render_stats<S: Surface>(s: &mut S, app: &PetApp) {
    let lang = app.save.lang;
    ring(s, C, C, 222, 225, RGB_TRACK, BLACK);

    draw_text_center(s, C, 32, app.save.kind.name(), 4, 3, CMF_ORANGE, true);

    let mut lv_buf = [0u8; 8];
    let lv_str = fmt_lv(app.save.level, &mut lv_buf);
    draw_text_center(s, C, 68, lv_str, 2, 3, LED_WHITE, false);

    // Sleek Nothing stat card
    draw_card(s, 58, 96, 350, 128, 22, false);
    draw_stat_row(s, 114, tr(lang, "HUNGER", "СЫТОСТЬ"), app.save.hunger_pct(), LED_WHITE);
    draw_stat_row(s, 152, tr(lang, "MOOD", "НАСТРОЙ"), app.save.mood_pct(), CMF_ORANGE);
    draw_stat_row(s, 190, tr(lang, "ENERGY", "ЭНЕРГИЯ"), app.save.energy_pct(), ICE_BLUE);

    // Compact 3-pill summary strip
    draw_card(s, 58, 236, 110, 64, 16, false);
    draw_text_center(s, 113, 248, "BITS", 2, 1, LED_SOFT, false);
    let mut bb = [0u8; 12];
    draw_text_center(s, 113, 270, fmt_u32(app.save.bits as u32, &mut bb), 2, 2, GOLD, false);

    draw_card(s, 178, 236, 110, 64, 16, false);
    draw_text_center(s, 233, 248, "XP", 2, 1, LED_SOFT, false);
    let mut xb = [0u8; 12];
    draw_text_center(s, 233, 270, fmt_u32(app.save.xp as u32, &mut xb), 2, 2, LED_WHITE, false);

    draw_card(s, 298, 236, 110, 64, 16, false);
    draw_text_center(s, 353, 248, tr(lang, "HOURS", "ЧАСЫ"), 2, 1, LED_SOFT, false);
    let mut ab = [0u8; 12];
    draw_text_center(
        s,
        353,
        270,
        fmt_u32(app.save.age_hours(app.now_epoch_min), &mut ab),
        2,
        2,
        ICE_BLUE,
        false,
    );

    // Switch pet pill (CMF Orange)
    rrect(s, BTN_STATS_SWITCH.0, BTN_STATS_SWITCH.1, BTN_STATS_SWITCH.2, BTN_STATS_SWITCH.3, 24, RGB_ORANGE, BLACK);
    draw_text_center(s, C, BTN_STATS_SWITCH.1 + 16, tr(lang, "SWITCH PET", "СМЕНИТЬ ПИТОМЦА"), 2, 2, LED_WHITE, false);

    // Bottom twin pills: Language toggle + Back
    draw_card(s, BTN_STATS_LANG.0, BTN_STATS_LANG.1, BTN_STATS_LANG.2, BTN_STATS_LANG.3, 22, false);
    draw_text_center(
        s,
        BTN_STATS_LANG.0 + BTN_STATS_LANG.2 / 2,
        BTN_STATS_LANG.1 + 14,
        tr(lang, "LANG: EN", "ЯЗЫК: RU"),
        2,
        1,
        CMF_ORANGE,
        false,
    );

    rrect(s, BTN_STATS_BACK.0, BTN_STATS_BACK.1, BTN_STATS_BACK.2, BTN_STATS_BACK.3, 22, RGB_BTN, BLACK);
    draw_text_center(
        s,
        BTN_STATS_BACK.0 + BTN_STATS_BACK.2 / 2,
        BTN_STATS_BACK.1 + 14,
        tr(lang, "BACK", "НАЗАД"),
        2,
        2,
        LED_SOFT,
        false,
    );
}

fn draw_stat_row<S: Surface>(s: &mut S, y: i32, label: &str, pct: u8, col: u16) {
    draw_text(s, 76, y, label, 2, 1, LED_SOFT, false);
    let bx = 176;
    let bw = 166;
    s.rect(bx, y + 3, bw, 8, LED_OFF);
    let fill = ((pct as i32) * bw) / 100;
    if fill > 0 {
        s.rect(bx, y + 3, fill, 8, col);
    }
    let mut nb = [0u8; 12];
    draw_text_right(s, 390, y, fmt_u32(pct as u32, &mut nb), 2, 1, LED_WHITE, false);
}

// ============================================================================
// Screen 6: Mini-Game 1 — DOT CATCH
// ============================================================================

fn render_dot_catch<S: Surface>(s: &mut S, app: &PetApp, v: &mut ViewState, full: bool) {
    let lang = app.save.lang;
    let sec = ((app.catch.ticks_left + 24) / 25) as u8;
    let mult = app.catch.mult() as u8;

    if full {
        ring(s, C, C, 222, 225, RGB_TRACK, BLACK);
        s.rect(86, 376, 294, 2, LED_DIM);
        draw_text_center(s, C, 392, tr(lang, "TAP / CROWN", "ТАП / КОЛЕСО"), 2, 2, LED_DIM, false);
    }

    if full
        || v.old_score != app.catch.score
        || v.old_lives != app.catch.lives
        || v.old_sec != sec
        || v.old_combo != mult
    {
        v.old_score = app.catch.score;
        v.old_lives = app.catch.lives;
        v.old_sec = sec;
        v.old_combo = mult;

        s.rect(108, 22, 250, 56, BG_BLACK);
        for i in 0..3 {
            let c = if i < app.catch.lives { CMF_ORANGE } else { LED_DIM };
            led_dot(s, 132 + i as i32 * 16, 46, 9, c);
        }
        let mut sb = [0u8; 12];
        draw_text_center(s, C, 30, fmt_u32(app.catch.score as u32, &mut sb), 3, 3, LED_WHITE, true);
        if mult >= 2 {
            let mtxt = match mult {
                2 => "X2",
                3 => "X3",
                _ => "X4",
            };
            draw_text_center(s, C, 58, mtxt, 2, 2, CMF_ORANGE, false);
        }
        let mut tb = [0u8; 12];
        draw_text_right(
            s,
            344,
            38,
            fmt_u32(sec as u32, &mut tb),
            2,
            2,
            if sec <= 5 { CMF_ORANGE } else { LED_SOFT },
            false,
        );
    }

    s.rect(52, 82, 362, 292, BG_BLACK);

    for d in &app.catch.drops {
        match d.kind {
            DropKind::None => {}
            DropKind::Orb => {
                led_dot(s, d.x as i32, d.y as i32, 16, LED_WHITE);
                led_dot(s, d.x as i32 - 3, d.y as i32 - 3, 4, LED_SOFT);
            }
            DropKind::Star => {
                draw_star_plus(s, d.x as i32, d.y as i32, 11, CMF_ORANGE);
                led_dot(s, d.x as i32, d.y as i32, 7, CMF_ORANGE_HI);
            }
            DropKind::Glitch => {
                let c = if (app.tick / 3) % 2 == 0 { CMF_RED } else { CMF_ORANGE_DK };
                s.rect(d.x as i32 - 10, d.y as i32 - 10, 20, 20, c);
                s.rect(d.x as i32 - 4, d.y as i32 - 4, 8, 8, BG_BLACK);
            }
        }
    }

    let px = app.catch.player_x as i32;
    let p_emo = if app.catch.hit_flash > 0 {
        Emotion::Sad
    } else if app.catch.catch_flash > 0 {
        Emotion::Happy
    } else {
        Emotion::Normal
    };
    draw_pet(s, app.save.kind, px, 316, p_emo, 0, app.tick, 0, -1, true);

    let bar_col = if app.catch.hit_flash > 0 {
        CMF_RED
    } else if app.catch.catch_flash > 0 || mult >= 2 {
        CMF_ORANGE
    } else {
        LED_DIM
    };
    s.rect(px - 32, 370, 64, 4, bar_col);
}

// ============================================================================
// Screen 7: Mini-Game 2 — GLYPH RUSH
// ============================================================================

fn render_glyph_rush<S: Surface>(s: &mut S, app: &PetApp, v: &mut ViewState, full: bool) {
    let lang = app.save.lang;
    let sec = ((app.rush.ticks_left + 24) / 25) as u8;
    let ok_on = if app.rush.ok_flash > 0 { app.rush.ok_flash_seg + 1 } else { 0 };
    let err_on = if app.rush.err_flash > 0 { app.rush.err_flash_seg + 1 } else { 0 };

    if full
        || v.old_rush_seg != app.rush.active_seg
        || v.old_rush_ok != ok_on
        || v.old_rush_err != err_on
    {
        v.old_rush_seg = app.rush.active_seg;
        v.old_rush_ok = ok_on;
        v.old_rush_err = err_on;

        const SEGS: [(u16, u32); 4] = [
            (42_200, 13_900),
            (58_500, 14_000),
            (9_400, 13_900),
            (25_800, 13_900),
        ];
        for (i, &(start, sweep)) in SEGS.iter().enumerate() {
            let idx = i as u8;
            let col = if err_on == idx + 1 {
                RGB_RED
            } else if ok_on == idx + 1 {
                RGB_WHITE
            } else if app.rush.active_seg == idx {
                RGB_ORANGE
            } else {
                RGB_TRACK
            };
            arc(s, C, C, 200, 222, start, sweep, col, None, BLACK);
        }
    }

    s.rect(116, 110, 234, 246, BG_BLACK);

    for i in 0..3 {
        let c = if i < app.rush.lives { CMF_ORANGE } else { LED_DIM };
        led_dot(s, 152 + i as i32 * 16, 126, 8, c);
    }
    let mut tb = [0u8; 12];
    draw_text_right(
        s,
        322,
        118,
        fmt_u32(sec as u32, &mut tb),
        2,
        2,
        if sec <= 5 { CMF_ORANGE } else { LED_SOFT },
        false,
    );

    let mut sb = [0u8; 12];
    draw_text_center(s, C, 144, fmt_u32(app.rush.score as u32, &mut sb), 3, 3, LED_WHITE, true);

    let (gx, gy) = match app.rush.active_seg {
        0 => (0, -1),
        1 => (1, 0),
        2 => (0, 1),
        _ => (-1, 0),
    };
    let emo = if app.rush.err_flash > 0 {
        Emotion::Sad
    } else if app.rush.ok_flash > 0 {
        Emotion::Happy
    } else {
        Emotion::Normal
    };
    draw_pet(s, app.save.kind, C, 244, emo, 0, app.tick, gx, gy, true);

    let bw = 136;
    let bx = C - bw / 2;
    s.rect(bx, 324, bw, 6, LED_OFF);
    let fill = ((app.rush.seg_timer as i32) * bw) / (app.rush.seg_max.max(1) as i32);
    if fill > 0 {
        s.rect(bx, 324, fill.min(bw), 6, CMF_ORANGE);
    }

    let mult = app.rush.mult();
    if mult >= 2 {
        let mtxt = match mult {
            2 => "COMBO X2",
            3 => "COMBO X3",
            _ => "COMBO X4",
        };
        draw_text_center(s, C, 338, mtxt, 2, 2, GOLD, false);
    } else {
        draw_text_center(s, C, 338, tr(lang, "TAP ARC!", "ЖМИ ДУГУ!"), 2, 2, LED_DIM, false);
    }
}

// ============================================================================
// Screen 8: Nothing OS Result Card
// ============================================================================

fn render_game_result<S: Surface>(s: &mut S, app: &PetApp) {
    let lang = app.save.lang;
    ring(s, C, C, 222, 225, RGB_ORANGE, BLACK);

    let title = if app.result.new_record {
        tr(lang, "NEW RECORD!", "НОВЫЙ РЕКОРД!")
    } else if app.result.kind == GameKind::DotCatch {
        "DOT CATCH"
    } else {
        "GLYPH RUSH"
    };
    draw_text_center(
        s,
        C,
        46,
        title,
        3,
        3,
        if app.result.new_record { GOLD } else { CMF_ORANGE },
        true,
    );

    draw_card(s, 84, 96, 298, 206, 24, false);

    let mut sb = [0u8; 12];
    draw_text_center(s, C, 118, fmt_u32(app.result.score as u32, &mut sb), 5, 5, LED_WHITE, true);
    draw_text_center(s, C, 166, tr(lang, "POINTS", "ОЧКОВ"), 2, 3, LED_DIM, false);

    s.rect(108, 192, 250, 2, LED_OFF);

    let mut b_buf = [0u8; 12];
    draw_text_center(s, 140, 212, "BITS", 2, 1, LED_DIM, false);
    draw_text_center(s, 140, 236, fmt_u32(app.result.bits_gain as u32, &mut b_buf), 3, 2, GOLD, false);

    let mut m_buf = [0u8; 12];
    draw_text_center(s, 233, 212, tr(lang, "MOOD", "НСТ"), 2, 1, LED_DIM, false);
    draw_text_center(s, 233, 236, fmt_u32(app.result.mood_gain as u32, &mut m_buf), 3, 2, CMF_ORANGE, false);

    let mut x_buf = [0u8; 12];
    draw_text_center(s, 326, 212, "XP", 2, 1, LED_DIM, false);
    draw_text_center(s, 326, 236, fmt_u32(app.result.xp_gain as u32, &mut x_buf), 3, 2, ICE_BLUE, false);

    rrect(s, BTN_RES_AGAIN.0, BTN_RES_AGAIN.1, BTN_RES_AGAIN.2, BTN_RES_AGAIN.3, 24, RGB_ORANGE, BLACK);
    draw_text_center(s, C, BTN_RES_AGAIN.1 + 16, tr(lang, "PLAY AGAIN", "ЕЩЕ РАЗ"), 2, 3, LED_WHITE, false);

    rrect(s, BTN_RES_HOME.0, BTN_RES_HOME.1, BTN_RES_HOME.2, BTN_RES_HOME.3, 22, RGB_BTN, BLACK);
    draw_text_center(s, C, BTN_RES_HOME.1 + 14, tr(lang, "HOME", "К ПИТОМЦУ"), 2, 2, LED_SOFT, false);
}
