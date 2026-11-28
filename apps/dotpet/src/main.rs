//! DOTPET v2.0 — Flagship CMF / Nothing OLED Virtual Pet (Tamagotchi) for CMF Watch Pro 2.
//! Features 3 high-detail selectable pets (DOT-CAT, GLYPH-BOT, AXO-GLYPH), full-bleed Nothing OS
//! UI with custom dot-matrix Cyrillic/Latin typography, honest anti-abuse feeding & BITS economy,
//! real-time RTC aging, 2 polished mini-games (DOT CATCH + GLYPH RUSH), NAND persistence & widget.
#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod art;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod font;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod pet;
#[cfg_attr(not(any(target_os = "none", wp2_sim)), allow(dead_code))]
mod view;

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::pet::{
        FoodKind, GameKind, HapticCue, Lang, PetApp, SAVE_LEN, Screen, decode_save, encode_save,
        time_to_epoch_min,
    };
    use crate::view::{
        BTN_FEED, BTN_FOOD_BERRY, BTN_FOOD_KIBBLE, BTN_FOOD_ROLL, BTN_GAME_CATCH, BTN_GAME_RUSH,
        BTN_MENU_BACK, BTN_PLAY, BTN_RES_AGAIN, BTN_RES_HOME, BTN_SEL_LANG, BTN_SEL_NEXT,
        BTN_SEL_OK, BTN_SEL_PREV, BTN_SLEEP, BTN_STATS_BACK, BTN_STATS_LANG, BTN_STATS_SWITCH,
        BTN_TOP_HUD, PET_STAGE_HIT, ViewState, hit_rect, render, tap_to_rush_segment,
    };
    use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN, WIDGET};
    use cmf_wp2_ui::haptic::{Motor, Pattern, TICK};
    use core::ptr::addr_of_mut;

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(WIDGET);

    const FRAME_MS: u32 = 40; // Smooth 25 FPS animations

    // Signature CMF haptic vocabulary (all safely under 2s)
    const H_DENY: Pattern = Pattern::new(&[(520, 26), (0, 38), (420, 26), (0, 0)]);
    const H_PURR: Pattern = Pattern::new(&[(240, 22), (0, 34), (280, 26), (0, 34), (220, 18), (0, 0)]);
    const H_MUNCH: Pattern = Pattern::new(&[(380, 20), (0, 52), (420, 20), (0, 52), (460, 26), (0, 0)]);
    const H_SLEEP: Pattern = Pattern::new(&[(220, 35), (0, 0)]);
    const H_CATCH: Pattern = Pattern::new(&[(380, 14), (0, 0)]);
    const H_STAR: Pattern = Pattern::new(&[(480, 18), (0, 26), (640, 24), (0, 0)]);
    const H_HIT: Pattern = Pattern::new(&[(860, 52), (0, 0)]);
    const H_WIN: Pattern = Pattern::new(&[(420, 20), (0, 34), (560, 24), (0, 34), (760, 38), (0, 0)]);
    const H_LVLUP: Pattern =
        Pattern::new(&[(480, 22), (0, 30), (640, 26), (0, 30), (880, 48), (0, 0)]);

    // Keep all big structs off the 8 KiB watch stack!
    static mut APP: PetApp = PetApp::new_const();
    static mut VIEW: ViewState = ViewState::new();

    fn play_cue(motor: &mut Motor, cue: HapticCue) {
        match cue {
            HapticCue::None => {}
            HapticCue::Tick => motor.play(TICK),
            HapticCue::Deny => motor.play(H_DENY),
            HapticCue::Purr => motor.play(H_PURR),
            HapticCue::Munch => motor.play(H_MUNCH),
            HapticCue::Sleep => motor.play(H_SLEEP),
            HapticCue::LevelUp => motor.play(H_LVLUP),
            HapticCue::Catch => motor.play(H_CATCH),
            HapticCue::StarCatch => motor.play(H_STAR),
            HapticCue::Hit => motor.play(H_HIT),
            HapticCue::Win => motor.play(H_WIN),
        }
    }

    fn flush_save(api: &Api, app: &mut PetApp) {
        if app.save_dirty && app.save.initialized {
            if let Some(t) = api.time() {
                let m = time_to_epoch_min(t);
                if m > 0 {
                    app.save.last_epoch_min = m;
                }
            }
            let _ = api.save(&encode_save(&app.save));
            app.save_dirty = false;
        }
        if app.widget_dirty {
            update_widget(api, app);
            app.widget_dirty = false;
        }
    }

    fn update_widget(api: &Api, app: &PetApp) {
        let ru = app.save.lang == Lang::Ru;
        if !app.save.initialized {
            let _ = api.widget("DOTPET", if ru { "Выбери питомца" } else { "Pick your pet" });
            return;
        }
        let mut buf = [0u8; 44];
        let mut len = 0usize;
        let push = |dst: &mut [u8; 44], l: &mut usize, s: &str| {
            let b = s.as_bytes();
            let n = b.len().min(dst.len().saturating_sub(*l));
            dst[*l..*l + n].copy_from_slice(&b[..n]);
            *l += n;
        };
        let push_u = |dst: &mut [u8; 44], l: &mut usize, mut v: u32| {
            let mut tmp = [0u8; 8];
            let mut i = 0;
            if v == 0 {
                tmp[0] = b'0';
                i = 1;
            } else {
                while v > 0 && i < tmp.len() {
                    tmp[i] = b'0' + (v % 10) as u8;
                    v /= 10;
                    i += 1;
                }
            }
            while i > 0 && *l < dst.len() {
                i -= 1;
                dst[*l] = tmp[i];
                *l += 1;
            }
        };

        push(&mut buf, &mut len, app.save.kind.name());
        push(&mut buf, &mut len, " LV.");
        push_u(&mut buf, &mut len, app.save.level as u32);
        push(&mut buf, &mut len, "\n");
        if app.save.sleeping {
            push(&mut buf, &mut len, if ru { "Спит Эн:" } else { "Sleep En:" });
            push_u(&mut buf, &mut len, app.save.energy_pct() as u32);
            push(&mut buf, &mut len, "%");
        } else {
            push(&mut buf, &mut len, if ru { "Сыт:" } else { "Fd:" });
            push_u(&mut buf, &mut len, app.save.hunger_pct() as u32);
            push(&mut buf, &mut len, if ru { " Нст:" } else { " Md:" });
            push_u(&mut buf, &mut len, app.save.mood_pct() as u32);
        }
        if let Ok(val) = core::str::from_utf8(&buf[..len]) {
            let _ = api.widget("DOTPET", val);
        }
    }

    fn seed(api: &Api) -> u32 {
        let t = api
            .time()
            .map_or(0, |t| (t.minute as u32 * 60 + t.second as u32) * 1000 + t.millis as u32);
        api.now().wrapping_mul(2_654_435_761) ^ t ^ 0xD079_E702
    }

    fn wait_while_paused(api: &Api) -> bool {
        loop {
            match api.event(u32::MAX).map(|e| e.kind) {
                Some(RESUME) => return true,
                Some(BUTTON) => return false,
                _ => {}
            }
        }
    }

    fn handle_tap(api: &Api, app: &mut PetApp, x: i32, y: i32) -> HapticCue {
        let now_min = api.time().map_or(0, time_to_epoch_min);
        match app.screen {
            Screen::Select => {
                if hit_rect(BTN_SEL_PREV, x, y) {
                    app.browse_kind = app.browse_kind.prev();
                    HapticCue::Tick
                } else if hit_rect(BTN_SEL_NEXT, x, y) {
                    app.browse_kind = app.browse_kind.next();
                    HapticCue::Tick
                } else if hit_rect(BTN_SEL_LANG, x, y) {
                    app.toggle_lang()
                } else if hit_rect(BTN_SEL_OK, x, y) || hit_rect(PET_STAGE_HIT, x, y) {
                    app.select_pet(app.browse_kind, now_min)
                } else {
                    HapticCue::None
                }
            }
            Screen::Home => {
                if hit_rect(BTN_FEED, x, y) {
                    app.screen = Screen::FeedMenu;
                    HapticCue::Tick
                } else if hit_rect(BTN_PLAY, x, y) {
                    app.screen = Screen::GameMenu;
                    HapticCue::Tick
                } else if hit_rect(BTN_SLEEP, x, y) {
                    app.toggle_sleep()
                } else if hit_rect(BTN_TOP_HUD, x, y) {
                    app.screen = Screen::Stats;
                    HapticCue::Tick
                } else if hit_rect(PET_STAGE_HIT, x, y) {
                    app.pet_touch(x, y)
                } else {
                    HapticCue::None
                }
            }
            Screen::FeedMenu => {
                if hit_rect(BTN_FOOD_KIBBLE, x, y) {
                    app.feed_item(FoodKind::Kibble)
                } else if hit_rect(BTN_FOOD_BERRY, x, y) {
                    app.feed_item(FoodKind::Berry)
                } else if hit_rect(BTN_FOOD_ROLL, x, y) {
                    app.feed_item(FoodKind::Roll)
                } else if hit_rect(BTN_MENU_BACK, x, y) {
                    app.screen = Screen::Home;
                    HapticCue::Tick
                } else {
                    HapticCue::None
                }
            }
            Screen::GameMenu => {
                if hit_rect(BTN_GAME_CATCH, x, y) {
                    app.start_catch()
                } else if hit_rect(BTN_GAME_RUSH, x, y) {
                    app.start_rush()
                } else if hit_rect(BTN_MENU_BACK, x, y) {
                    app.screen = Screen::Home;
                    HapticCue::Tick
                } else {
                    HapticCue::None
                }
            }
            Screen::Stats => {
                if hit_rect(BTN_STATS_SWITCH, x, y) {
                    app.browse_kind = app.save.kind;
                    app.screen = Screen::Select;
                    HapticCue::Tick
                } else if hit_rect(BTN_STATS_LANG, x, y) {
                    app.toggle_lang()
                } else if hit_rect(BTN_STATS_BACK, x, y) {
                    app.screen = Screen::Home;
                    HapticCue::Tick
                } else {
                    HapticCue::None
                }
            }
            Screen::DotCatch => {
                app.catch.target_x = x.clamp(112, 354) as i16;
                HapticCue::None
            }
            Screen::GlyphRush => {
                if let Some(seg) = tap_to_rush_segment(x, y) {
                    app.rush_tap_segment(seg)
                } else {
                    HapticCue::None
                }
            }
            Screen::GameResult => {
                if hit_rect(BTN_RES_AGAIN, x, y) {
                    match app.result.kind {
                        GameKind::DotCatch => app.start_catch(),
                        GameKind::GlyphRush => app.start_rush(),
                    }
                } else if hit_rect(BTN_RES_HOME, x, y) {
                    app.screen = Screen::Home;
                    HapticCue::Tick
                } else {
                    HapticCue::None
                }
            }
        }
    }

    fn main(api: &'static Api) -> i32 {
        let mut screen = api;
        let mut motor = Motor::new(api);

        let mut blob = [0u8; SAVE_LEN];
        let n = api.load(&mut blob);
        let loaded = if n as usize >= 32 { decode_save(&blob[..n as usize]) } else { None };
        let t = api.time();
        let now_min = t.map_or(0, time_to_epoch_min);
        let hour = t.map_or(12, |tm| tm.hour);
        let charging = api.battery().map_or(false, |b| b.charging);

        let app: &mut PetApp = unsafe { &mut *addr_of_mut!(APP) };
        let view: &mut ViewState = unsafe { &mut *addr_of_mut!(VIEW) };
        app.init(seed(api), loaded, now_min, hour, charging);

        api.own_back(!matches!(app.screen, Screen::Home | Screen::Select));
        view.invalidate();
        render(&mut screen, app, view);
        api.show();
        flush_save(api, app);

        let mut next = api.now().wrapping_add(FRAME_MS);
        let mut crown_lock_until: u32 = 0;

        loop {
            motor.update();
            let now = api.now();
            let animated = matches!(
                app.screen,
                Screen::Home | Screen::Select | Screen::FeedMenu | Screen::DotCatch | Screen::GlyphRush
            );
            let left = if !animated {
                u32::MAX
            } else {
                (next.wrapping_sub(now) as i32).max(0) as u32
            };
            let wait = motor.wait().map_or(left, |m| m.min(left));

            let mut crown_acc: i32 = 0;
            let mut tap: Option<(i32, i32)> = None;
            let mut resumed = false;
            let mut need_draw = false;

            if let Some(first) = api.event(wait) {
                let mut ev = Some(first);
                while let Some(e) = ev {
                    match e.kind {
                        BUTTON => {
                            if matches!(app.screen, Screen::Home | Screen::Select) {
                                motor.off();
                                flush_save(api, app);
                                api.keep_screen_on(false);
                                return 0;
                            }
                            app.screen = Screen::Home;
                            api.own_back(false);
                            api.keep_screen_on(false);
                            motor.play(TICK);
                            view.invalidate();
                            need_draw = true;
                        }
                        PAUSE => {
                            motor.off();
                            flush_save(api, app);
                            api.keep_screen_on(false);
                            if !wait_while_paused(api) {
                                return 0;
                            }
                            resumed = true;
                            crown_acc = 0;
                            tap = None;
                            break;
                        }
                        CROWN => {
                            crown_acc += e.delta as i32;
                        }
                        TOUCH_DOWN => {
                            tap = Some((e.x as i32, e.y as i32));
                        }
                        _ => {}
                    }
                    ev = api.event(0);
                }
            }

            if resumed {
                if let Some(tm) = api.time() {
                    let m = time_to_epoch_min(tm);
                    app.now_epoch_min = m;
                    app.is_night = tm.hour >= 23 || tm.hour < 7;
                    app.apply_offline_elapsed(m);
                }
                app.charging = api.battery().map_or(false, |b| b.charging);
                view.invalidate();
                render(&mut screen, app, view);
                api.show();
                next = api.now().wrapping_add(FRAME_MS);
                continue;
            }

            let prev_screen = app.screen;
            let now_ev = api.now();

            // Directional, debounced crown handling so fast spinning NEVER flickers or bounces screens!
            if crown_acc != 0 {
                let unlocked = (now_ev.wrapping_sub(crown_lock_until) as i32) >= 0;
                match app.screen {
                    Screen::Select => {
                        if unlocked {
                            app.browse_kind = if crown_acc > 0 {
                                app.browse_kind.next()
                            } else {
                                app.browse_kind.prev()
                            };
                            crown_lock_until = now_ev.wrapping_add(200);
                            motor.play(TICK);
                            need_draw = true;
                        }
                    }
                    Screen::Home => {
                        // Scroll down -> open Stats (scrolling up stays cleanly on Home!)
                        if crown_acc > 0 && unlocked {
                            app.screen = Screen::Stats;
                            crown_lock_until = now_ev.wrapping_add(280);
                            motor.play(TICK);
                            need_draw = true;
                        }
                    }
                    Screen::Stats | Screen::FeedMenu | Screen::GameMenu => {
                        // Scroll up -> return to Home (continuing to scroll down stays cleanly here!)
                        if crown_acc < 0 && unlocked {
                            app.screen = Screen::Home;
                            crown_lock_until = now_ev.wrapping_add(280);
                            motor.play(TICK);
                            need_draw = true;
                        }
                    }
                    Screen::DotCatch => {
                        // Instant smooth crown steering in DOT CATCH (drawn on next 25 FPS frame)
                        app.catch.target_x =
                            (app.catch.target_x as i32 + crown_acc * 28).clamp(112, 354) as i16;
                    }
                    Screen::GlyphRush | Screen::GameResult => {}
                }
            }

            if let Some((tx, ty)) = tap {
                let cue = handle_tap(api, app, tx, ty);
                play_cue(&mut motor, cue);
                need_draw = true;
            }

            let now2 = api.now();
            if animated && (now2.wrapping_sub(next) as i32) >= 0 {
                let cue = app.step();
                play_cue(&mut motor, cue);
                if app.screen == Screen::FeedMenu && app.free_feed_cd > 0 && app.free_feed_cd % 25 == 0 {
                    view.invalidate();
                    need_draw = true;
                } else if app.screen != Screen::FeedMenu {
                    need_draw = true;
                }
                next = now2.wrapping_add(FRAME_MS);
            }

            if app.screen != prev_screen {
                api.own_back(!matches!(app.screen, Screen::Home | Screen::Select));
                api.keep_screen_on(matches!(app.screen, Screen::DotCatch | Screen::GlyphRush));
                flush_save(api, app);
                need_draw = true;
                next = api.now().wrapping_add(FRAME_MS);
            }

            if need_draw {
                render(&mut screen, app, view);
                api.show();
            }

            if app.save_dirty && app.tick % 25 == 0 {
                flush_save(api, app);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pet::*;
    use crate::view::*;
    use cmf_wp2_app::Time;
    use cmf_wp2_ui::{Count, Fb, SIZE};
    use std::fs;

    #[test]
    fn structs_fit_comfortably_in_ram() {
        let app_sz = core::mem::size_of::<PetApp>();
        let view_sz = core::mem::size_of::<ViewState>();
        println!("PetApp = {app_sz} B, ViewState = {view_sz} B");
        assert!(app_sz < 4096);
        assert!(view_sz < 1024);
    }

    #[test]
    fn save_v2_roundtrip_and_checksum() {
        let mut s = SaveData::new_fresh(PetKind::AxoGlyph, 3_000_000);
        s.lang = Lang::Ru;
        s.hunger = 640;
        s.mood = 920;
        s.energy = 410;
        s.sleeping = true;
        s.level = 7;
        s.xp = 123;
        s.bits = 245;
        s.best_catch = 450;
        s.best_rush = 380;
        s.total_pets = 88;
        s.birth_epoch_min = 2_990_000;

        let raw = encode_save(&s);
        assert_eq!(decode_save(&raw), Some(s));

        let mut bad = raw;
        bad[10] ^= 0x04;
        assert_eq!(decode_save(&bad), None);
    }

    #[test]
    fn anti_abuse_feeding_and_petting() {
        let mut app = PetApp::new_const();
        app.init(42, Some(SaveData::new_fresh(PetKind::DotCat, 1000)), 1000, 14, false);
        app.save.hunger = 950;
        let xp_before = app.save.xp;

        // Full stomach -> MUST refuse and give 0 XP!
        let cue = app.feed_item(FoodKind::Kibble);
        assert_eq!(cue, HapticCue::Deny);
        assert_eq!(app.save.xp, xp_before);
        assert_eq!(app.emotion(), Emotion::Refuse);

        // Hungry -> free kibble succeeds once, then cooldown blocks instant spam!
        app.save.hunger = 500;
        let cue2 = app.feed_item(FoodKind::Kibble);
        assert_eq!(cue2, HapticCue::Munch);
        assert!(app.save.hunger >= 740);
        assert!(app.save.xp > xp_before);
        assert!(app.free_feed_cd > 0);

        let xp_mid = app.save.xp;
        let cue3 = app.feed_item(FoodKind::Kibble);
        assert_eq!(cue3, HapticCue::Deny);
        assert_eq!(app.save.xp, xp_mid);

        // Petting XP charges cap at 3 (no infinite XP spam!)
        for _ in 0..6 {
            app.pet_cd_ticks = 0;
            app.pet_touch(233, 220);
        }
        assert_eq!(app.pet_xp_charges, 0);
        let xp_after_3 = app.save.xp;
        app.pet_cd_ticks = 0;
        app.pet_touch(233, 220);
        assert_eq!(app.save.xp, xp_after_3);
    }

    #[test]
    fn offline_rtc_decay_and_sleep() {
        let t0 = Time { year: 2026, month: 11, day: 29, hour: 10, minute: 0, ..Time::default() };
        let t1 = Time { year: 2026, month: 11, day: 29, hour: 15, minute: 0, ..Time::default() };
        let m0 = time_to_epoch_min(t0);
        let m1 = time_to_epoch_min(t1);
        assert_eq!(m1 - m0, 300);

        let mut app = PetApp::new_const();
        app.init(42, Some(SaveData::new_fresh(PetKind::DotCat, m0)), m1, 15, false);
        assert!(app.save.hunger < 600);

        app.toggle_sleep();
        app.apply_offline_elapsed(m1 + 120);
        assert_eq!(app.save.energy, 1000);
        assert!(!app.save.sleeping);
    }

    #[test]
    fn both_minigames_scoring_and_bits_rewards() {
        let mut app = PetApp::new_const();
        app.init(99, Some(SaveData::new_fresh(PetKind::GlyphBot, 1000)), 1000, 14, false);
        let bits0 = app.save.bits;

        // 1. DOT CATCH
        app.start_catch();
        app.catch.drops[0] = FallingDrop { kind: DropKind::Star, x: 233, y: 300, vy: 5 };
        let cue = app.step();
        assert_eq!(cue, HapticCue::StarCatch);
        assert!(app.catch.score >= 25);
        app.catch.ticks_left = 1;
        let end = app.step();
        assert!(matches!(end, HapticCue::Win | HapticCue::LevelUp));
        assert_eq!(app.screen, Screen::GameResult);
        assert!(app.save.bits > bits0);

        // 2. GLYPH RUSH
        let bits1 = app.save.bits;
        app.start_rush();
        let active = app.rush.active_seg;
        let hit = app.rush_tap_segment(active);
        assert_eq!(hit, HapticCue::Catch);
        assert!(app.rush.score > 0);
        app.rush.ticks_left = 1;
        let _ = app.step();
        assert_eq!(app.screen, Screen::GameResult);
        assert!(app.save.bits > bits1);
    }

    fn save_ppm(path: &str, px: &[u16]) {
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut out = Vec::with_capacity(32 + px.len() * 3);
        out.extend_from_slice(format!("P6\n{} {}\n255\n", SIZE, SIZE).as_bytes());
        for &c in px {
            let r = (((c >> 11) & 0x1F) * 255 / 31) as u8;
            let g = (((c >> 5) & 0x3F) * 255 / 63) as u8;
            let b = ((c & 0x1F) * 255 / 31) as u8;
            out.push(r);
            out.push(g);
            out.push(b);
        }
        fs::write(path, out).expect("write ppm");
    }

    #[test]
    fn render_v2_all_screens_and_zero_trail_check() {
        let mut buf = vec![0u16; (SIZE * SIZE) as usize];
        let mut app = PetApp::new_const();
        let mut v = ViewState::new();

        // 1. DOT-CAT Home (LV.3)
        app.init(7, Some(SaveData::new_fresh(PetKind::DotCat, 1000)), 1000, 14, false);
        app.save.level = 3;
        app.save.xp = 95;
        app.save.hunger = 840;
        app.save.mood = 880;
        app.happy_ticks = 20;
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_cat.ppm", &buf);

        // Steady-state Home rect budget
        let mut cnt = Count::default();
        app.tick = 10;
        render(&mut cnt, &app, &mut v);
        println!("Home idle frame rects (DOT-CAT HD) = {}", cnt.rects);
        assert!(cnt.rects < 900, "Too many rects per idle frame: {}", cnt.rects);

        // 2. GLYPH-BOT Home (LV.5)
        app.save.kind = PetKind::GlyphBot;
        app.save.level = 5;
        app.happy_ticks = 0;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_bot.ppm", &buf);

        // 3. AXO-GLYPH Home (LV.8)
        app.save.kind = PetKind::AxoGlyph;
        app.save.level = 8;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_axo.ppm", &buf);

        // 4. DOT CATCH with AXO-GLYPH moving across screen for 12 frames -> verify ZERO trails!
        app.save.kind = PetKind::AxoGlyph;
        app.start_catch();
        app.catch.score = 180;
        app.catch.combo = 5;
        app.catch.drops[0] = FallingDrop { kind: DropKind::Orb, x: 168, y: 150, vy: 5 };
        app.catch.drops[1] = FallingDrop { kind: DropKind::Star, x: 292, y: 205, vy: 6 };
        app.catch.drops[2] = FallingDrop { kind: DropKind::Glitch, x: 224, y: 128, vy: 5 };
        v.invalidate();
        for step_i in 0..12 {
            app.catch.player_x = 130 + step_i * 18;
            app.tick += 1;
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_catch.ppm", &buf);

        // Assert NO leftover non-black pixels on the left side of arena where Axolotl started!
        let mut leftover = 0usize;
        for y in 270..366 {
            for x in 80..220 {
                if buf[y * SIZE as usize + x] != 0 {
                    leftover += 1;
                }
            }
        }
        assert_eq!(leftover, 0, "Found {leftover} leftover trail pixels in DOT CATCH!");

        // 5. GLYPH RUSH
        app.save.kind = PetKind::GlyphBot;
        app.start_rush();
        app.rush.active_seg = 1; // Right arc glowing CMF Orange!
        app.rush.score = 240;
        app.rush.combo = 6;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_rush.ppm", &buf);

        // 6. FEED MENU
        app.screen = Screen::FeedMenu;
        app.save.bits = 65;
        app.save.hunger = 580;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_feed.ppm", &buf);

        // 7. GAME MENU
        app.screen = Screen::GameMenu;
        app.save.best_catch = 320;
        app.save.best_rush = 290;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_games.ppm", &buf);

        // 8. STATS (EN) & Select (EN/RU pill)
        app.screen = Screen::Stats;
        app.save.lang = Lang::En;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_stats_en.ppm", &buf);

        app.save.lang = Lang::Ru;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_stats_ru.ppm", &buf);

        app.screen = Screen::Select;
        app.browse_kind = PetKind::DotCat;
        app.save.lang = Lang::En;
        v.invalidate();
        {
            let mut fb = Fb::new(&mut buf);
            render(&mut fb, &app, &mut v);
        }
        save_ppm("target/v2_select.ppm", &buf);
    }
}
