use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

pub const VIRTUAL_W: f32 = 1280.0;
pub const VIRTUAL_H: f32 = 720.0;
pub const DAY_DURATION_SECS: f32 = 120.0; // 2:00 exact from screenshots
pub const TOTAL_UPGRADE_SLOTS: u32 = 36;  // 0/36 exact from interior board screenshot
pub const SAVE_PATH: &str = "shawarma_save.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Exterior,
    InteriorMenu,
    Playing,
    Shop,
    DayEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ingredient {
    Shawarma,
    Pickles,
    Garlic,
    Fries,
    Debs,
}

impl Ingredient {
    pub fn short_label(self) -> &'static str {
        match self {
            Ingredient::Shawarma => "MEAT",
            Ingredient::Pickles => "PICK",
            Ingredient::Garlic => "GARL",
            Ingredient::Fries => "FRY",
            Ingredient::Debs => "DEBS",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Ingredient::Shawarma => Color::from_rgba(168, 74, 32, 255),
            Ingredient::Pickles => Color::from_rgba(88, 168, 62, 255),
            Ingredient::Garlic => Color::from_rgba(248, 245, 232, 255),
            Ingredient::Fries => Color::from_rgba(245, 198, 56, 255),
            Ingredient::Debs => Color::from_rgba(128, 18, 36, 255),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SideItem {
    Cola,
    Juice,
    Kibbeh,
    FriesBag,
}

impl SideItem {
    pub fn short_label(self) -> &'static str {
        match self {
            SideItem::Cola => "COLA",
            SideItem::Juice => "JUICE",
            SideItem::Kibbeh => "KIBBEH",
            SideItem::FriesBag => "F-BOX",
        }
    }

    pub fn price(self) -> i32 {
        match self {
            SideItem::Cola => 4,
            SideItem::Juice => 4,
            SideItem::Kibbeh => 6,
            SideItem::FriesBag => 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub day: u32,
    pub money: i32,
    pub sound_vol: f32,
    pub music_vol: f32,
    pub vibrate: bool,
    pub no_ads: bool,
    pub upgrades: HashMap<String, u32>,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            day: 1,
            money: 0,
            sound_vol: 0.9,
            music_vol: 0.25,
            vibrate: true,
            no_ads: false,
            upgrades: HashMap::new(),
        }
    }
}

impl SaveData {
    pub fn load() -> Self {
        if let Ok(raw) = fs::read_to_string(SAVE_PATH) {
            if let Ok(parsed) = serde_json::from_str::<SaveData>(&raw) {
                return parsed;
            }
        }
        Self::default()
    }

    pub fn persist(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(SAVE_PATH, json);
        }
    }

    pub fn level(&self, id: &str) -> u32 {
        *self.upgrades.get(id).unwrap_or(&0)
    }

    pub fn total_upgrade_levels(&self) -> u32 {
        self.upgrades.values().sum::<u32>().min(TOTAL_UPGRADE_SLOTS)
    }

    pub fn progress_pct(&self) -> u32 {
        ((self.total_upgrade_levels() as f32 / TOTAL_UPGRADE_SLOTS as f32) * 100.0).round() as u32
    }

    pub fn sandwich_price(&self) -> i32 {
        7 + (self.level("decor") as i32 * 2)
            + (self.level("expand") as i32 * 2)
            + if self.level("debs") > 0 { 2 } else { 0 }
            + if self.level("grill") > 0 { 2 } else { 0 }
    }

    pub fn max_customers(&self) -> usize {
        (3 + self.level("expand") as usize).min(5)
    }
}

#[derive(Debug, Clone)]
pub struct Customer {
    pub id: u32,
    pub slot: usize,
    pub is_beggar: bool,
    pub waiting_pay: bool,
    pub skin: Color,
    pub shirt: Color,
    pub excluded: Vec<Ingredient>,
    pub wanted_sides: Vec<SideItem>,
    pub sandwich_done: bool,
    pub sides_done: Vec<SideItem>,
    pub toasted_bonus: bool,
    pub patience: f32,
    pub max_patience: f32,
    pub basbousa_used: bool,
    pub pending_price: i32,
}

#[derive(Debug, Clone)]
pub struct CoinDrop {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub amount: i32,
}

#[derive(Debug, Clone)]
pub struct BoardState {
    pub has_bread: bool,
    pub ingredients: Vec<Ingredient>,
    pub wrapped: bool,
    pub toasted: bool,
    pub burnt: bool,
}

impl Default for BoardState {
    fn default() -> Self {
        Self {
            has_bread: false,
            ingredients: Vec::new(),
            wrapped: false,
            toasted: false,
            burnt: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub r: f32,
    pub color: Color,
    pub life: f32,
}

#[derive(Debug, Clone)]
pub struct FloatText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: Color,
    pub life: f32,
}

pub struct GameApp {
    pub screen: Screen,
    pub save: SaveData,
    pub paused: bool,
    pub settings_open: bool,

    // Active day state
    pub time_left: f32,
    pub earned_today: i32,
    pub served_today: u32,
    pub stock: HashMap<Ingredient, f32>,
    pub board: BoardState,
    pub holding_side: Option<SideItem>,
    pub side_ready: HashMap<SideItem, bool>,

    pub fryer_cooking: bool,
    pub fryer_progress: f32,
    pub fryer_ready: bool,
    pub fryer_batches: u32,

    pub grill_active: bool,
    pub grill_progress: f32,
    pub grill_ready: bool,
    pub grill_burnt: bool,

    pub worker_busy: bool,
    pub worker_progress: f32,

    pub customers: Vec<Option<Customer>>,
    pub coins: Vec<CoinDrop>,
    pub spawn_timer: f32,

    pub thief_active: bool,
    pub thief_timer: f32,
    pub thief_cooldown: f32,
    pub auto_slice_timer: f32,

    pub next_id: u32,
    pub toast_msg: String,
    pub toast_timer: f32,
    pub particles: Vec<Particle>,
    pub floats: Vec<FloatText>,
}

impl GameApp {
    pub fn new() -> Self {
        let save = SaveData::load();
        let max_c = save.max_customers();
        let mut stock = HashMap::new();
        for ing in [
            Ingredient::Shawarma,
            Ingredient::Pickles,
            Ingredient::Garlic,
            Ingredient::Fries,
            Ingredient::Debs,
        ] {
            stock.insert(ing, 100.0);
        }
        Self {
            screen: Screen::Exterior,
            save,
            paused: false,
            settings_open: false,
            time_left: DAY_DURATION_SECS,
            earned_today: 0,
            served_today: 0,
            stock,
            board: BoardState::default(),
            holding_side: None,
            side_ready: HashMap::new(),
            fryer_cooking: false,
            fryer_progress: 0.0,
            fryer_ready: false,
            fryer_batches: 0,
            grill_active: false,
            grill_progress: 0.0,
            grill_ready: false,
            grill_burnt: false,
            worker_busy: false,
            worker_progress: 0.0,
            customers: vec![None; max_c],
            coins: Vec::new(),
            spawn_timer: 1.0,
            thief_active: false,
            thief_timer: 0.0,
            thief_cooldown: 20.0,
            auto_slice_timer: 0.0,
            next_id: 1,
            toast_msg: String::new(),
            toast_timer: 0.0,
            particles: Vec::new(),
            floats: Vec::new(),
        }
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast_msg = msg.into();
        self.toast_timer = 2.0;
    }

    pub fn spawn_burst(&mut self, x: f32, y: f32, color: Color, count: usize) {
        for i in 0..count {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU + rand::gen_range(-0.3, 0.3);
            let speed = rand::gen_range(80.0, 220.0);
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 60.0,
                r: rand::gen_range(3.0, 7.0),
                color,
                life: 0.65,
            });
        }
    }

    pub fn spawn_float(&mut self, x: f32, y: f32, text: impl Into<String>, color: Color) {
        self.floats.push(FloatText {
            x,
            y,
            text: text.into(),
            color,
            life: 1.0,
        });
    }
}
