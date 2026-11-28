//! Core Tamagotchi v2.0 simulation:
//! - Anti-abuse honest feeding & petting mechanics (full stomach check + cooldowns + BITS economy)
//! - 3 food items (Free Kibble, Energy Berry, CMF Roll) bought with BITS earned from mini-games
//! - Real-time RTC aging & offline decay/sleep recovery
//! - 2 polished mini-games: DOT CATCH (combo + 0 artifacts) & GLYPH RUSH (Nothing Glyph rhythm!)
//! - Atomic 40-byte checksummed NAND persistence (`DP02` with seamless migration from `DP01`)

use cmf_wp2_app::Time;

pub const NUM_PETS: usize = 3;
pub const SAVE_MAGIC_V1: [u8; 4] = *b"DP01";
pub const SAVE_MAGIC_V2: [u8; 4] = *b"DP02";
pub const SAVE_LEN: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    En = 0,
    Ru = 1,
}

impl Lang {
    pub const fn from_u8(v: u8) -> Self {
        if v == 1 { Lang::Ru } else { Lang::En }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::En,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PetKind {
    DotCat = 0,
    GlyphBot = 1,
    AxoGlyph = 2,
}

impl PetKind {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => PetKind::DotCat,
            1 => PetKind::GlyphBot,
            _ => PetKind::AxoGlyph,
        }
    }

    pub const fn next(self) -> Self {
        Self::from_u8((self as u8 + 1) % NUM_PETS as u8)
    }

    pub const fn prev(self) -> Self {
        Self::from_u8((self as u8 + NUM_PETS as u8 - 1) % NUM_PETS as u8)
    }

    pub const fn name(self) -> &'static str {
        match self {
            PetKind::DotCat => "DOT-CAT",
            PetKind::GlyphBot => "GLYPH-BOT",
            PetKind::AxoGlyph => "AXO-GLYPH",
        }
    }

    pub const fn subtitle(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (PetKind::DotCat, Lang::En) => "LED KITTY",
            (PetKind::GlyphBot, Lang::En) => "MINI-BOT",
            (PetKind::AxoGlyph, Lang::En) => "DOT AXOLOTL",
            (PetKind::DotCat, Lang::Ru) => "LED КОТИК",
            (PetKind::GlyphBot, Lang::Ru) => "МИНИ-РОБОТ",
            (PetKind::AxoGlyph, Lang::Ru) => "АКСОЛОТЛЬ",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoodKind {
    Kibble, // Free basic meal (25s cooldown, +24% hunger)
    Berry,  // 15 BITS (+22% hunger, +24% energy, +8% mood)
    Roll,   // 30 BITS (+45% hunger, +20% mood, +10% energy)
}

impl FoodKind {
    pub const fn cost(self) -> u16 {
        match self {
            FoodKind::Kibble => 0,
            FoodKind::Berry => 15,
            FoodKind::Roll => 30,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameKind {
    DotCatch,
    GlyphRush,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Select,
    Home,
    FeedMenu,
    GameMenu,
    Stats,
    DotCatch,
    GlyphRush,
    GameResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emotion {
    Normal,
    Happy,
    Eating,
    Refuse,
    Sleeping,
    Hungry,
    Tired,
    Sad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HapticCue {
    None,
    Tick,
    Deny,
    Purr,
    Munch,
    Sleep,
    LevelUp,
    Catch,
    StarCatch,
    Hit,
    Win,
}

/// Persistent pet profile saved atomically in watch NAND (40 bytes with checksum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveData {
    pub initialized: bool,
    pub kind: PetKind,
    pub lang: Lang,
    /// Stats stored in 0..=1000 (tenths of a percent) for smooth real-time decay without floats.
    pub hunger: u16,
    pub mood: u16,
    pub energy: u16,
    pub sleeping: bool,
    pub level: u16,
    pub xp: u16,
    pub bits: u16,
    pub best_catch: u16,
    pub best_rush: u16,
    pub total_pets: u16,
    pub last_epoch_min: u32,
    pub birth_epoch_min: u32,
}

impl SaveData {
    pub const fn new_fresh(kind: PetKind, now_min: u32) -> Self {
        Self {
            initialized: true,
            kind,
            lang: Lang::En,
            hunger: 760,
            mood: 820,
            energy: 880,
            sleeping: false,
            level: 1,
            xp: 0,
            bits: 20, // Welcome starter BITS
            best_catch: 0,
            best_rush: 0,
            total_pets: 0,
            last_epoch_min: now_min,
            birth_epoch_min: now_min,
        }
    }

    pub const fn uninitialized() -> Self {
        Self {
            initialized: false,
            kind: PetKind::DotCat,
            lang: Lang::En,
            hunger: 760,
            mood: 820,
            energy: 880,
            sleeping: false,
            level: 1,
            xp: 0,
            bits: 20,
            best_catch: 0,
            best_rush: 0,
            total_pets: 0,
            last_epoch_min: 0,
            birth_epoch_min: 0,
        }
    }

    #[inline]
    pub const fn hunger_pct(&self) -> u8 {
        (self.hunger / 10) as u8
    }

    #[inline]
    pub const fn mood_pct(&self) -> u8 {
        (self.mood / 10) as u8
    }

    #[inline]
    pub const fn energy_pct(&self) -> u8 {
        (self.energy / 10) as u8
    }

    #[inline]
    pub const fn xp_needed(&self) -> u16 {
        100 + (self.level.saturating_sub(1)).saturating_mul(45)
    }

    /// Returns 0..=7 lit dots for the top Nothing LED progress bar.
    pub fn xp_dots(&self) -> u8 {
        let need = self.xp_needed().max(1) as u32;
        (((self.xp as u32) * 7 + need / 2) / need).min(7) as u8
    }

    /// Evolution stage: 0 (LV 1-2), 1 (LV 3-4), 2 (LV 5-7), 3 (LV 8+).
    pub const fn evo_tier(&self) -> u8 {
        if self.level >= 8 {
            3
        } else if self.level >= 5 {
            2
        } else if self.level >= 3 {
            1
        } else {
            0
        }
    }

    pub fn age_hours(&self, now_min: u32) -> u32 {
        if now_min > self.birth_epoch_min && self.birth_epoch_min > 0 {
            (now_min - self.birth_epoch_min) / 60
        } else {
            0
        }
    }
}

pub fn encode_save(s: &SaveData) -> [u8; SAVE_LEN] {
    let mut b = [0u8; SAVE_LEN];
    b[0..4].copy_from_slice(&SAVE_MAGIC_V2);
    b[4] = if s.initialized { 1 } else { 0 };
    b[5] = s.kind as u8;
    b[6] = if s.sleeping { 1 } else { 0 };
    b[7] = s.lang as u8;
    b[8..10].copy_from_slice(&s.hunger.to_le_bytes());
    b[10..12].copy_from_slice(&s.mood.to_le_bytes());
    b[12..14].copy_from_slice(&s.energy.to_le_bytes());
    b[14..16].copy_from_slice(&s.level.to_le_bytes());
    b[16..18].copy_from_slice(&s.xp.to_le_bytes());
    b[18..20].copy_from_slice(&s.best_catch.to_le_bytes());
    b[20..22].copy_from_slice(&s.total_pets.to_le_bytes());
    b[22..26].copy_from_slice(&s.last_epoch_min.to_le_bytes());
    b[26..30].copy_from_slice(&s.birth_epoch_min.to_le_bytes());
    b[30..32].copy_from_slice(&s.bits.to_le_bytes());
    b[32..34].copy_from_slice(&s.best_rush.to_le_bytes());
    let (sum, xor) = checksum(&b[..38]);
    b[38] = sum;
    b[39] = xor;
    b
}

pub fn decode_save(buf: &[u8]) -> Option<SaveData> {
    if buf.len() >= SAVE_LEN && buf[0..4] == SAVE_MAGIC_V2 {
        let (sum, xor) = checksum(&buf[..38]);
        if buf[38] != sum || buf[39] != xor {
            return None;
        }
        let u16_at = |i: usize| u16::from_le_bytes([buf[i], buf[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        return Some(SaveData {
            initialized: buf[4] != 0,
            kind: PetKind::from_u8(buf[5]),
            lang: Lang::from_u8(buf[7]),
            sleeping: buf[6] != 0,
            hunger: u16_at(8).min(1000),
            mood: u16_at(10).min(1000),
            energy: u16_at(12).min(1000),
            level: u16_at(14).clamp(1, 99),
            xp: u16_at(16).min(5000),
            best_catch: u16_at(18),
            total_pets: u16_at(20),
            last_epoch_min: u32_at(22),
            birth_epoch_min: u32_at(26),
            bits: u16_at(30).min(9999),
            best_rush: u16_at(32),
        });
    }
    // Seamless migration from v1 (`DP01`, 32 bytes)
    if buf.len() >= 32 && buf[0..4] == SAVE_MAGIC_V1 {
        let (sum, xor) = checksum(&buf[..30]);
        if buf[30] != sum || buf[31] != xor {
            return None;
        }
        let u16_at = |i: usize| u16::from_le_bytes([buf[i], buf[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        return Some(SaveData {
            initialized: buf[4] != 0,
            kind: PetKind::from_u8(buf[5]),
            lang: Lang::En,
            sleeping: buf[6] != 0,
            hunger: u16_at(8).min(1000),
            mood: u16_at(10).min(1000),
            energy: u16_at(12).min(1000),
            level: u16_at(14).clamp(1, 99),
            xp: u16_at(16).min(5000),
            best_catch: u16_at(18),
            total_pets: u16_at(20),
            last_epoch_min: u32_at(22),
            birth_epoch_min: u32_at(26),
            bits: 30,
            best_rush: 0,
        });
    }
    None
}

fn checksum(data: &[u8]) -> (u8, u8) {
    let mut sum = 0x5Au8;
    let mut xor = 0xA5u8;
    for &byte in data {
        sum = sum.wrapping_add(byte);
        xor ^= byte.rotate_left(1);
    }
    (sum, xor)
}

pub fn time_to_epoch_min(t: Time) -> u32 {
    if t.year < 2020 || t.month == 0 || t.month > 12 || t.day == 0 || t.day > 31 {
        return 0;
    }
    let y = t.year as u32;
    let m = t.month as u32;
    let d = t.day as u32;
    let years = y - 2020;
    let leaps = (years + 3) / 4;
    let mut days = years * 365 + leaps;
    const MDAYS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for i in 0..(m - 1) as usize {
        days += MDAYS[i];
    }
    if m > 2 && (y % 4 == 0) {
        days += 1;
    }
    days += d - 1;
    days * 1440 + (t.hour as u32) * 60 + (t.minute as u32)
}

// ============================================================================
// Floating Particles on Pet Home Stage
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxKind {
    None,
    Heart,
    Zzz,
    Snack,
    Spark,
    Bolt,
}

#[derive(Clone, Copy, Debug)]
pub struct FxParticle {
    pub kind: FxKind,
    pub x: i16,
    pub y: i16,
    pub vx: i8,
    pub vy: i8,
    pub life: u8,
}

impl FxParticle {
    pub const fn empty() -> Self {
        Self { kind: FxKind::None, x: 0, y: 0, vx: 0, vy: 0, life: 0 }
    }
}

pub const MAX_FX: usize = 10;

// ============================================================================
// Mini-Game 1: DOT CATCH (30s arcade with combos, 0 trail artifacts!)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropKind {
    None,
    Orb,    // White LED orb (+10 * mult)
    Star,   // CMF Orange star (+25 * mult)
    Glitch, // Blinking red cube (-1 life, resets combo)
}

#[derive(Clone, Copy, Debug)]
pub struct FallingDrop {
    pub kind: DropKind,
    pub x: i16,
    pub y: i16,
    pub vy: i16,
}

impl FallingDrop {
    pub const fn empty() -> Self {
        Self { kind: DropKind::None, x: 0, y: 0, vy: 0 }
    }
}

pub const MAX_DROPS: usize = 7;
pub const CATCH_DURATION_TICKS: u16 = 30 * 25;

pub struct CatchGame {
    pub player_x: i16,
    pub target_x: i16,
    pub score: u16,
    pub combo: u8,
    pub lives: u8,
    pub ticks_left: u16,
    pub spawn_cd: u8,
    pub hit_flash: u8,
    pub catch_flash: u8,
    pub drops: [FallingDrop; MAX_DROPS],
}

impl CatchGame {
    pub const fn new() -> Self {
        Self {
            player_x: 233,
            target_x: 233,
            score: 0,
            combo: 0,
            lives: 3,
            ticks_left: CATCH_DURATION_TICKS,
            spawn_cd: 12,
            hit_flash: 0,
            catch_flash: 0,
            drops: [FallingDrop::empty(); MAX_DROPS],
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    pub const fn mult(&self) -> u16 {
        if self.combo >= 9 {
            4
        } else if self.combo >= 5 {
            3
        } else if self.combo >= 2 {
            2
        } else {
            1
        }
    }
}

// ============================================================================
// Mini-Game 2: GLYPH RUSH (Nothing Glyph 4-sector reaction rhythm game!)
// ============================================================================

pub const RUSH_DURATION_TICKS: u16 = 30 * 25;

pub struct RushGame {
    /// Active sector to tap: 0 = Top, 1 = Right, 2 = Bottom, 3 = Left.
    pub active_seg: u8,
    pub seg_timer: u16,
    pub seg_max: u16,
    pub score: u16,
    pub combo: u8,
    pub lives: u8,
    pub ticks_left: u16,
    pub ok_flash_seg: u8,
    pub ok_flash: u8,
    pub err_flash_seg: u8,
    pub err_flash: u8,
}

impl RushGame {
    pub const fn new() -> Self {
        Self {
            active_seg: 0,
            seg_timer: 42,
            seg_max: 42,
            score: 0,
            combo: 0,
            lives: 3,
            ticks_left: RUSH_DURATION_TICKS,
            ok_flash_seg: 0,
            ok_flash: 0,
            err_flash_seg: 0,
            err_flash: 0,
        }
    }

    pub fn reset(&mut self, first_seg: u8) {
        *self = Self::new();
        self.active_seg = first_seg & 3;
    }

    #[inline]
    pub const fn mult(&self) -> u16 {
        if self.combo >= 12 {
            4
        } else if self.combo >= 6 {
            3
        } else if self.combo >= 3 {
            2
        } else {
            1
        }
    }
}

// ============================================================================
// Shared Game Result Summary
// ============================================================================

pub struct GameResult {
    pub kind: GameKind,
    pub score: u16,
    pub mood_gain: u8,
    pub xp_gain: u16,
    pub bits_gain: u16,
    pub new_record: bool,
}

impl GameResult {
    pub const fn empty() -> Self {
        Self {
            kind: GameKind::DotCatch,
            score: 0,
            mood_gain: 0,
            xp_gain: 0,
            bits_gain: 0,
            new_record: false,
        }
    }
}

// ============================================================================
// Main Pet App Engine
// ============================================================================

pub struct PetApp {
    pub screen: Screen,
    pub save: SaveData,
    pub browse_kind: PetKind,
    pub save_dirty: bool,
    pub widget_dirty: bool,
    pub tick: u32,
    pub rng: u32,
    /// Temporary action animations (in 25 FPS ticks).
    pub eat_ticks: u8,
    pub happy_ticks: u8,
    pub refuse_ticks: u8,
    pub levelup_ticks: u8,
    /// Anti-abuse cooldowns!
    pub free_feed_cd: u16, // 25s = 625 ticks between free kibble
    pub pet_cd_ticks: u8,
    pub pet_xp_charges: u8, // Max 3 XP petting charges; refills over time / play
    pub pet_recharge_acc: u16,
    /// Eye gaze offset (-1, 0, +1) when user taps the screen!
    pub gaze_dx: i8,
    pub gaze_dy: i8,
    pub gaze_ticks: u8,
    pub live_sleep_acc: u16,
    pub live_awake_acc: u16,
    pub charging: bool,
    pub is_night: bool,
    pub now_epoch_min: u32,
    pub fx: [FxParticle; MAX_FX],
    pub catch: CatchGame,
    pub rush: RushGame,
    pub result: GameResult,
    pub toast_ticks: u8,
    /// 0=none, 1=ВКУСНО!, 2=Я СЫТ!, 3=МАЛО BITS, 4=ПОДОЖДИ, 5=ЛЮБОВЬ, 6=СОН, 7=УРОВЕНЬ!, 8=УСТАЛ
    pub toast_kind: u8,
}

impl PetApp {
    pub const fn new_const() -> Self {
        Self {
            screen: Screen::Select,
            save: SaveData::uninitialized(),
            browse_kind: PetKind::DotCat,
            save_dirty: false,
            widget_dirty: true,
            tick: 0,
            rng: 0x1357_9BDF,
            eat_ticks: 0,
            happy_ticks: 0,
            refuse_ticks: 0,
            levelup_ticks: 0,
            free_feed_cd: 0,
            pet_cd_ticks: 0,
            pet_xp_charges: 3,
            pet_recharge_acc: 0,
            gaze_dx: 0,
            gaze_dy: 0,
            gaze_ticks: 0,
            live_sleep_acc: 0,
            live_awake_acc: 0,
            charging: false,
            is_night: false,
            now_epoch_min: 0,
            fx: [FxParticle::empty(); MAX_FX],
            catch: CatchGame::new(),
            rush: RushGame::new(),
            result: GameResult::empty(),
            toast_ticks: 0,
            toast_kind: 0,
        }
    }

    pub fn init(&mut self, seed: u32, loaded: Option<SaveData>, now_min: u32, hour: u8, charging: bool) {
        self.rng = if seed == 0 { 0xCAFE_BABE } else { seed };
        self.now_epoch_min = now_min;
        self.is_night = hour >= 23 || hour < 7;
        self.charging = charging;
        self.tick = 0;
        self.fx = [FxParticle::empty(); MAX_FX];

        if let Some(s) = loaded {
            if s.initialized {
                self.save = s;
                self.browse_kind = s.kind;
                self.screen = Screen::Home;
                self.apply_offline_elapsed(now_min);
                self.widget_dirty = true;
                return;
            }
        }
        self.save = SaveData::uninitialized();
        self.browse_kind = PetKind::DotCat;
        self.screen = Screen::Select;
    }

    #[inline]
    pub fn next_rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    pub fn apply_offline_elapsed(&mut self, now_min: u32) {
        if !self.save.initialized || now_min == 0 || self.save.last_epoch_min == 0 {
            if now_min > 0 {
                self.save.last_epoch_min = now_min;
                if self.save.birth_epoch_min == 0 {
                    self.save.birth_epoch_min = now_min;
                }
            }
            return;
        }
        if now_min <= self.save.last_epoch_min {
            return;
        }
        let dt = (now_min - self.save.last_epoch_min).min(72 * 60);
        if dt == 0 {
            return;
        }
        if self.save.sleeping {
            let e_gain = (dt * 250 / 60).min(1000) as u16;
            let h_loss = (dt * 14 / 60).min(1000) as u16;
            self.save.energy = (self.save.energy + e_gain).min(1000);
            self.save.hunger = self.save.hunger.saturating_sub(h_loss).max(80);
            if self.save.energy >= 990 {
                self.save.energy = 1000;
                self.save.sleeping = false;
            }
        } else {
            let h_loss = (dt * 45 / 60).min(1000) as u16;
            let m_loss = (dt * 32 / 60).min(1000) as u16;
            let e_loss = (dt * 30 / 60).min(1000) as u16;
            self.save.hunger = self.save.hunger.saturating_sub(h_loss).max(40);
            self.save.mood = self.save.mood.saturating_sub(m_loss).max(40);
            self.save.energy = self.save.energy.saturating_sub(e_loss).max(40);
        }
        if dt >= 3 {
            self.pet_xp_charges = 3;
            self.free_feed_cd = 0;
        }
        self.save.last_epoch_min = now_min;
        self.save_dirty = true;
        self.widget_dirty = true;
    }

    pub fn emotion(&self) -> Emotion {
        if self.save.sleeping {
            return Emotion::Sleeping;
        }
        if self.refuse_ticks > 0 {
            return Emotion::Refuse;
        }
        if self.eat_ticks > 0 {
            return Emotion::Eating;
        }
        if self.happy_ticks > 0 || self.levelup_ticks > 0 {
            return Emotion::Happy;
        }
        if self.save.hunger < 280 {
            return Emotion::Hungry;
        }
        if self.save.energy < 240 {
            return Emotion::Tired;
        }
        if self.save.mood < 280 {
            return Emotion::Sad;
        }
        if self.save.mood >= 820 && self.save.hunger >= 550 {
            return Emotion::Happy;
        }
        Emotion::Normal
    }

    pub fn select_pet(&mut self, kind: PetKind, now_min: u32) -> HapticCue {
        let chosen_lang = self.save.lang;
        if self.save.initialized {
            self.save.kind = kind;
            self.save.last_epoch_min = now_min;
        } else {
            self.save = SaveData::new_fresh(kind, now_min);
            self.save.lang = chosen_lang;
        }
        self.browse_kind = kind;
        self.screen = Screen::Home;
        self.happy_ticks = 35;
        self.spawn_burst(FxKind::Spark, 233, 210, 4);
        self.save_dirty = true;
        self.widget_dirty = true;
        HapticCue::Purr
    }

    pub fn toggle_lang(&mut self) -> HapticCue {
        self.save.lang = self.save.lang.toggle();
        self.save_dirty = true;
        self.widget_dirty = true;
        HapticCue::Tick
    }

    /// Honest anti-abuse feeding! Returns to Home on feed or refusal.
    pub fn feed_item(&mut self, item: FoodKind) -> HapticCue {
        // 1. Refuse if already full (>= 92% hunger)! Prevents XP spam!
        if self.save.hunger >= 920 {
            self.screen = Screen::Home;
            self.refuse_ticks = 30;
            self.set_toast(2, 42); // Я СЫТ!
            return HapticCue::Deny;
        }

        // 2. Check free kibble cooldown or BITS cost
        let cost = item.cost();
        if item == FoodKind::Kibble && self.free_feed_cd > 0 {
            self.set_toast(4, 35); // ПОДОЖДИ
            return HapticCue::Deny;
        }
        if cost > 0 && self.save.bits < cost {
            self.set_toast(3, 35); // МАЛО BITS
            return HapticCue::Deny;
        }

        if self.save.sleeping {
            self.save.sleeping = false;
        }
        self.save.bits = self.save.bits.saturating_sub(cost);

        let before_h = self.save.hunger;
        let (h_add, m_add, e_add, base_xp) = match item {
            FoodKind::Kibble => {
                self.free_feed_cd = 25 * 25; // 25s cooldown on free kibble
                (240u16, 40u16, 0u16, 12u16)
            }
            FoodKind::Berry => (220, 80, 240, 16),
            FoodKind::Roll => (450, 200, 100, 26),
        };

        self.save.hunger = (self.save.hunger + h_add).min(1000);
        self.save.mood = (self.save.mood + m_add).min(1000);
        self.save.energy = (self.save.energy + e_add).min(1000);

        // Scale XP strictly by ACTUAL hunger restored (so topping off 88% -> 100% only gives tiny XP!)
        let actual_restored = self.save.hunger.saturating_sub(before_h) as u32;
        let xp = ((base_xp as u32 * actual_restored) / (h_add as u32).max(1)).max(2) as u16;
        let lvl = self.add_xp(xp);

        self.screen = Screen::Home;
        self.eat_ticks = 34;
        self.set_toast(if lvl { 7 } else { 1 }, 42);
        self.spawn_burst(FxKind::Snack, 233, 224, 3);
        if self.save.kind == PetKind::GlyphBot {
            self.spawn_burst(FxKind::Bolt, 233, 164, 2);
        }
        self.save_dirty = true;
        self.widget_dirty = true;
        if lvl { HapticCue::LevelUp } else { HapticCue::Munch }
    }

    pub fn toggle_sleep(&mut self) -> HapticCue {
        self.save.sleeping = !self.save.sleeping;
        self.eat_ticks = 0;
        self.refuse_ticks = 0;
        self.set_toast(6, 36);
        if self.save.sleeping {
            self.spawn_particle(FxKind::Zzz, 290, 165, 1, -2, 32);
        } else {
            self.happy_ticks = 22;
        }
        self.save_dirty = true;
        self.widget_dirty = true;
        HapticCue::Sleep
    }

    /// Direct touch on the pet stage -> eyes track tap + purr! XP limited by charges (no spam!).
    pub fn pet_touch(&mut self, x: i32, y: i32) -> HapticCue {
        // Eye gaze tracking toward touch!
        self.gaze_dx = if x < 195 { -1 } else if x > 271 { 1 } else { 0 };
        self.gaze_dy = if y < 190 { -1 } else if y > 255 { 1 } else { 0 };
        self.gaze_ticks = 35;

        if self.save.sleeping {
            self.spawn_particle(FxKind::Zzz, x.clamp(140, 326) as i16, y.clamp(120, 290) as i16, 1, -2, 28);
            return HapticCue::Sleep;
        }
        if self.pet_cd_ticks > 0 {
            return HapticCue::None;
        }
        self.pet_cd_ticks = 16;
        self.happy_ticks = 32;
        self.save.total_pets = self.save.total_pets.saturating_add(1);

        let mut lvl = false;
        if self.pet_xp_charges > 0 {
            self.pet_xp_charges -= 1;
            self.save.mood = (self.save.mood + 55).min(1000);
            lvl = self.add_xp(6);
            self.set_toast(if lvl { 7 } else { 5 }, 36);
            self.save_dirty = true;
            self.widget_dirty = true;
        } else {
            // Still purrs and shows hearts joyfully, just no infinite XP farm!
            self.save.mood = (self.save.mood + 10).min(1000);
        }

        let fx_kind = match self.save.kind {
            PetKind::DotCat => FxKind::Heart,
            PetKind::GlyphBot => FxKind::Bolt,
            PetKind::AxoGlyph => FxKind::Spark,
        };
        self.spawn_burst(fx_kind, x.clamp(150, 316), y.clamp(140, 270), 3);
        if lvl { HapticCue::LevelUp } else { HapticCue::Purr }
    }

    pub fn start_catch(&mut self) -> HapticCue {
        if self.save.energy < 100 {
            self.screen = Screen::Home;
            self.refuse_ticks = 28;
            self.set_toast(8, 40); // УСТАЛ
            return HapticCue::Deny;
        }
        self.save.sleeping = false;
        self.catch.reset();
        self.screen = Screen::DotCatch;
        HapticCue::Tick
    }

    pub fn start_rush(&mut self) -> HapticCue {
        if self.save.energy < 100 {
            self.screen = Screen::Home;
            self.refuse_ticks = 28;
            self.set_toast(8, 40);
            return HapticCue::Deny;
        }
        self.save.sleeping = false;
        let first = (self.next_rand() & 3) as u8;
        self.rush.reset(first);
        self.screen = Screen::GlyphRush;
        HapticCue::Tick
    }

    pub fn add_xp(&mut self, amount: u16) -> bool {
        if self.save.level >= 99 {
            return false;
        }
        self.save.xp = self.save.xp.saturating_add(amount);
        let mut leveled = false;
        while self.save.level < 99 {
            let need = self.save.xp_needed();
            if self.save.xp >= need {
                self.save.xp -= need;
                self.save.level += 1;
                leveled = true;
            } else {
                break;
            }
        }
        if leveled {
            self.levelup_ticks = 55;
            self.spawn_burst(FxKind::Spark, 233, 185, 6);
        }
        leveled
    }

    fn set_toast(&mut self, kind: u8, ticks: u8) {
        self.toast_kind = kind;
        self.toast_ticks = ticks;
    }

    pub fn spawn_particle(&mut self, kind: FxKind, x: i16, y: i16, vx: i8, vy: i8, life: u8) {
        for p in &mut self.fx {
            if p.kind == FxKind::None {
                *p = FxParticle { kind, x, y, vx, vy, life };
                return;
            }
        }
    }

    pub fn spawn_burst(&mut self, kind: FxKind, cx: i32, cy: i32, count: usize) {
        for i in 0..count {
            let r = self.next_rand();
            let ox = ((r & 31) as i32) - 16;
            let oy = (((r >> 5) & 15) as i32) - 8;
            let vx = (i as i8 - (count as i8 / 2)).clamp(-2, 2);
            let vy = -2 - ((r >> 9) & 1) as i8;
            self.spawn_particle(kind, (cx + ox) as i16, (cy + oy) as i16, vx, vy, 24 + ((r >> 11) & 7) as u8);
        }
    }

    /// Advance one 25 FPS tick.
    pub fn step(&mut self) -> HapticCue {
        self.tick = self.tick.wrapping_add(1);
        if self.eat_ticks > 0 { self.eat_ticks -= 1; }
        if self.happy_ticks > 0 { self.happy_ticks -= 1; }
        if self.refuse_ticks > 0 { self.refuse_ticks -= 1; }
        if self.levelup_ticks > 0 { self.levelup_ticks -= 1; }
        if self.pet_cd_ticks > 0 { self.pet_cd_ticks -= 1; }
        if self.free_feed_cd > 0 { self.free_feed_cd -= 1; }
        if self.toast_ticks > 0 { self.toast_ticks -= 1; }
        if self.gaze_ticks > 0 {
            self.gaze_ticks -= 1;
            if self.gaze_ticks == 0 {
                self.gaze_dx = 0;
                self.gaze_dy = 0;
            }
        }

        // Slowly recharge pet XP charges (1 charge per 45s active)
        if self.pet_xp_charges < 3 {
            self.pet_recharge_acc += 1;
            if self.pet_recharge_acc >= 45 * 25 {
                self.pet_recharge_acc = 0;
                self.pet_xp_charges += 1;
            }
        }

        // Update floating FX particles
        for p in &mut self.fx {
            if p.kind != FxKind::None {
                p.x = p.x.saturating_add(p.vx as i16);
                p.y = p.y.saturating_add(p.vy as i16);
                if p.life <= 1 {
                    p.kind = FxKind::None;
                } else {
                    p.life -= 1;
                }
            }
        }

        // Live sleep / awake ticks on Home
        if self.screen == Screen::Home && self.save.initialized {
            if self.save.sleeping {
                if self.tick % 44 == 0 {
                    self.spawn_particle(FxKind::Zzz, 294, 152, 1, -1, 34);
                }
                self.live_sleep_acc += 1;
                let rate = if self.charging { 35 } else { 60 };
                if self.live_sleep_acc >= rate {
                    self.live_sleep_acc = 0;
                    if self.save.energy < 1000 {
                        self.save.energy = (self.save.energy + 10).min(1000);
                        self.save_dirty = true;
                        self.widget_dirty = true;
                    } else {
                        self.save.sleeping = false;
                        self.happy_ticks = 30;
                        self.save_dirty = true;
                        self.widget_dirty = true;
                    }
                }
            } else {
                self.live_awake_acc += 1;
                if self.live_awake_acc >= 375 {
                    self.live_awake_acc = 0;
                    self.save.hunger = self.save.hunger.saturating_sub(2).max(40);
                    self.save.mood = self.save.mood.saturating_sub(1).max(40);
                    self.save.energy = self.save.energy.saturating_sub(1).max(40);
                    self.save_dirty = true;
                }
            }
        }

        match self.screen {
            Screen::DotCatch => self.step_catch(),
            Screen::GlyphRush => self.step_rush(),
            _ => HapticCue::None,
        }
    }

    fn step_catch(&mut self) -> HapticCue {
        if self.catch.hit_flash > 0 { self.catch.hit_flash -= 1; }
        if self.catch.catch_flash > 0 { self.catch.catch_flash -= 1; }

        // Smooth responsive glide toward target_x
        let diff = self.catch.target_x - self.catch.player_x;
        let step_x = diff.clamp(-24, 24);
        self.catch.player_x = (self.catch.player_x + step_x).clamp(112, 354);

        // Spawn drops with escalating pace
        if self.catch.spawn_cd > 0 {
            self.catch.spawn_cd -= 1;
        } else {
            let r = self.next_rand();
            for d in &mut self.catch.drops {
                if d.kind == DropKind::None {
                    let roll = r % 100;
                    let kind = if roll < 52 {
                        DropKind::Orb
                    } else if roll < 76 {
                        DropKind::Star
                    } else {
                        DropKind::Glitch
                    };
                    let x = 104 + ((r >> 8) % 258) as i16;
                    let pace = ((CATCH_DURATION_TICKS - self.catch.ticks_left) / 180) as i16;
                    let vy = (5 + ((r >> 16) % 3) as i16 + pace).min(11);
                    *d = FallingDrop { kind, x, y: 94, vy };
                    break;
                }
            }
            let min_cd = if self.catch.ticks_left < 250 { 10 } else { 14 };
            self.catch.spawn_cd = min_cd + ((r >> 20) % 6) as u8;
        }

        let mut cue = HapticCue::None;
        let px = self.catch.player_x;

        for i in 0..MAX_DROPS {
            let d = &mut self.catch.drops[i];
            if d.kind == DropKind::None {
                continue;
            }
            d.y += d.vy;
            if d.y >= 274 && d.y <= 346 && (d.x - px).abs() <= 44 {
                let kind = d.kind;
                d.kind = DropKind::None;
                match kind {
                    DropKind::Orb => {
                        self.catch.combo = self.catch.combo.saturating_add(1);
                        let pts = 10 * self.catch.mult();
                        self.catch.score = self.catch.score.saturating_add(pts);
                        self.catch.catch_flash = 8;
                        cue = HapticCue::Catch;
                    }
                    DropKind::Star => {
                        self.catch.combo = self.catch.combo.saturating_add(1);
                        let pts = 25 * self.catch.mult();
                        self.catch.score = self.catch.score.saturating_add(pts);
                        self.catch.catch_flash = 12;
                        cue = HapticCue::StarCatch;
                    }
                    DropKind::Glitch => {
                        self.catch.combo = 0;
                        self.catch.lives = self.catch.lives.saturating_sub(1);
                        self.catch.hit_flash = 14;
                        cue = HapticCue::Hit;
                    }
                    DropKind::None => {}
                }
            } else if d.y > 362 {
                let missed_good = matches!(d.kind, DropKind::Orb | DropKind::Star);
                d.kind = DropKind::None;
                if missed_good {
                    self.catch.combo = 0;
                }
            }
        }

        if self.catch.ticks_left > 0 {
            self.catch.ticks_left -= 1;
        }
        if self.catch.lives == 0 || self.catch.ticks_left == 0 {
            return self.finish_game(GameKind::DotCatch, self.catch.score);
        }
        cue
    }

    pub fn rush_tap_segment(&mut self, seg: u8) -> HapticCue {
        if seg == self.rush.active_seg {
            self.rush.combo = self.rush.combo.saturating_add(1);
            let speed_bonus = ((self.rush.seg_timer * 10) / self.rush.seg_max.max(1)) as u16;
            let pts = (12 + speed_bonus) * self.rush.mult();
            self.rush.score = self.rush.score.saturating_add(pts);
            self.rush.ok_flash_seg = seg;
            self.rush.ok_flash = 8;

            // Pick a DIFFERENT next segment so every tap feels snappy!
            let mut next = (self.next_rand() & 3) as u8;
            if next == seg {
                next = (next + 1 + ((self.next_rand() >> 4) % 3) as u8) & 3;
            }
            self.rush.active_seg = next;
            let new_max = (44u16).saturating_sub((self.rush.combo as u16) * 2).max(16);
            self.rush.seg_max = new_max;
            self.rush.seg_timer = new_max;
            if self.rush.combo % 5 == 0 {
                HapticCue::StarCatch
            } else {
                HapticCue::Catch
            }
        } else {
            self.rush.combo = 0;
            self.rush.lives = self.rush.lives.saturating_sub(1);
            self.rush.err_flash_seg = seg;
            self.rush.err_flash = 12;
            if self.rush.lives == 0 {
                return self.finish_game(GameKind::GlyphRush, self.rush.score);
            }
            HapticCue::Hit
        }
    }

    fn step_rush(&mut self) -> HapticCue {
        if self.rush.ok_flash > 0 { self.rush.ok_flash -= 1; }
        if self.rush.err_flash > 0 { self.rush.err_flash -= 1; }

        let mut cue = HapticCue::None;
        if self.rush.seg_timer > 1 {
            self.rush.seg_timer -= 1;
        } else {
            // Missed timeout!
            self.rush.combo = 0;
            self.rush.lives = self.rush.lives.saturating_sub(1);
            self.rush.err_flash_seg = self.rush.active_seg;
            self.rush.err_flash = 12;
            let next = (self.rush.active_seg + 1 + (self.next_rand() % 3) as u8) & 3;
            self.rush.active_seg = next;
            self.rush.seg_max = 40;
            self.rush.seg_timer = 40;
            cue = HapticCue::Hit;
        }

        if self.rush.ticks_left > 0 {
            self.rush.ticks_left -= 1;
        }
        if self.rush.lives == 0 || self.rush.ticks_left == 0 {
            return self.finish_game(GameKind::GlyphRush, self.rush.score);
        }
        cue
    }

    fn finish_game(&mut self, kind: GameKind, score: u16) -> HapticCue {
        let mood_gain = ((score / 10) as u8).clamp(8, 36);
        let xp_gain = (score / 6).clamp(10, 90);
        let bits_gain = (score / 12).clamp(5, 60);

        self.save.mood = (self.save.mood + mood_gain as u16 * 10).min(1000);
        self.save.energy = self.save.energy.saturating_sub(90).max(40);
        self.save.hunger = self.save.hunger.saturating_sub(45).max(40);
        self.save.bits = (self.save.bits + bits_gain).min(9999);
        self.pet_xp_charges = 3; // Playing refreshes petting XP charges!

        let best = match kind {
            GameKind::DotCatch => &mut self.save.best_catch,
            GameKind::GlyphRush => &mut self.save.best_rush,
        };
        let new_record = score > *best;
        if new_record {
            *best = score;
        }

        let lvl = self.add_xp(xp_gain);
        self.result = GameResult { kind, score, mood_gain, xp_gain, bits_gain, new_record };
        self.screen = Screen::GameResult;
        self.save_dirty = true;
        self.widget_dirty = true;
        if lvl { HapticCue::LevelUp } else { HapticCue::Win }
    }
}
