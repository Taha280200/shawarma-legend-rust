use crate::state::GameApp;

#[derive(Debug, Clone, Copy)]
pub struct ShopItem {
    pub id: &'static str,
    pub label: &'static str,
    pub price: i32,
    pub max_level: u32,
    /// Tag position in virtual 1280x720 space (matches screenshot 1000032599.jpg)
    pub tag_x: f32,
    pub tag_y: f32,
    /// Target point where the red arrow points
    pub arrow_x: f32,
    pub arrow_y: f32,
}

/// Exact upgrade layout and prices taken directly from the uploaded shop screenshot.
pub const SHOP_ITEMS: &[ShopItem] = &[
    ShopItem { id: "worker",    label: "Worker",       price: 2100, max_level: 3, tag_x: 155.0,  tag_y: 380.0, arrow_x: 78.0,   arrow_y: 365.0 },
    ShopItem { id: "debs",      label: "Debs",         price: 975,  max_level: 2, tag_x: 68.0,   tag_y: 472.0, arrow_x: 92.0,   arrow_y: 552.0 },
    ShopItem { id: "knife",     label: "Knife",        price: 525,  max_level: 3, tag_x: 295.0,  tag_y: 432.0, arrow_x: 205.0,  arrow_y: 468.0 },
    ShopItem { id: "juice",     label: "Orange Juice", price: 200,  max_level: 2, tag_x: 288.0,  tag_y: 500.0, arrow_x: 222.0,  arrow_y: 575.0 },
    ShopItem { id: "bread",     label: "Bread",        price: 975,  max_level: 2, tag_x: 392.0,  tag_y: 505.0, arrow_x: 348.0,  arrow_y: 562.0 },
    ShopItem { id: "basbousa",  label: "Basbousa",     price: 750,  max_level: 2, tag_x: 422.0,  tag_y: 440.0, arrow_x: 390.0,  arrow_y: 398.0 },
    ShopItem { id: "wrapper",   label: "Wrapper",      price: 1200, max_level: 2, tag_x: 482.0,  tag_y: 492.0, arrow_x: 485.0,  arrow_y: 568.0 },
    ShopItem { id: "fill_spd",  label: "Auto Fill",    price: 350,  max_level: 2, tag_x: 568.0,  tag_y: 492.0, arrow_x: 620.0,  arrow_y: 565.0 },
    ShopItem { id: "kibbeh",    label: "Kibbeh",       price: 750,  max_level: 2, tag_x: 645.0,  tag_y: 412.0, arrow_x: 780.0,  arrow_y: 448.0 },
    ShopItem { id: "grill",     label: "Grill",        price: 4650, max_level: 2, tag_x: 695.0,  tag_y: 485.0, arrow_x: 760.0,  arrow_y: 565.0 },
    ShopItem { id: "cola",      label: "Cola",         price: 525,  max_level: 2, tag_x: 925.0,  tag_y: 500.0, arrow_x: 965.0,  arrow_y: 448.0 },
    ShopItem { id: "cups",      label: "Cups",         price: 350,  max_level: 2, tag_x: 970.0,  tag_y: 590.0, arrow_x: 1035.0, arrow_y: 565.0 },
    ShopItem { id: "fries_box", label: "Fries Box",    price: 1800, max_level: 2, tag_x: 1025.0, tag_y: 490.0, arrow_x: 1125.0, arrow_y: 530.0 },
    ShopItem { id: "fryer",     label: "Fryer",        price: 1500, max_level: 3, tag_x: 1082.0, tag_y: 392.0, arrow_x: 1098.0, arrow_y: 442.0 },
    ShopItem { id: "potato",    label: "Auto Cutter",  price: 200,  max_level: 2, tag_x: 1185.0, tag_y: 390.0, arrow_x: 1218.0, arrow_y: 468.0 },
    ShopItem { id: "expand",    label: "Expand",       price: 2775, max_level: 2, tag_x: 1072.0, tag_y: 300.0, arrow_x: 1190.0, arrow_y: 280.0 },
    ShopItem { id: "decor",     label: "Decor",        price: 1800, max_level: 2, tag_x: 1068.0, tag_y: 162.0, arrow_x: 1195.0, arrow_y: 155.0 },
];

pub fn try_buy_item(app: &mut GameApp, item: &ShopItem) {
    let cur = app.save.level(item.id);
    if cur >= item.max_level {
        app.notify(format!("{} MAXED!", item.label));
        return;
    }
    let cost = item.price;
    if app.save.money < cost {
        app.notify(format!("Need ${} for {}", cost, item.label));
        return;
    }
    app.save.money -= cost;
    app.save.upgrades.insert(item.id.to_string(), cur + 1);
    app.save.persist();
    app.spawn_burst(item.tag_x, item.tag_y, macroquad::prelude::GOLD, 16);
    app.spawn_float(item.tag_x, item.tag_y - 20.0, format!("BOUGHT {}", item.label), macroquad::prelude::GOLD);
}
