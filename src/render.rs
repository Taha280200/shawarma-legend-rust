use crate::shop::SHOP_ITEMS;
use crate::state::*;
use macroquad::prelude::*;

pub fn hit(mx: f32, my: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    mx >= x && mx <= x + w && my >= y && my <= y + h
}

fn draw_rounded_box(x: f32, y: f32, w: f32, h: f32, fill: Color, border: Color, bw: f32) {
    draw_rectangle(x, y, w, h, border);
    draw_rectangle(x + bw, y + bw, w - bw * 2.0, h - bw * 2.0, fill);
}

fn draw_centered_text(text: &str, cx: f32, cy: f32, size: f32, color: Color) {
    let dim = measure_text(text, None, size as u16, 1.0);
    draw_text(text, cx - dim.width * 0.5, cy + dim.height * 0.32, size, color);
}

fn draw_worker(x: f32, y: f32, scale: f32, busy: bool) {
    let r = 44.0 * scale;
    // Vest body
    draw_circle(x, y + 66.0 * scale, 48.0 * scale, Color::from_rgba(168, 34, 28, 255));
    draw_circle(x, y + 66.0 * scale, 30.0 * scale, Color::from_rgba(244, 240, 230, 255));
    // Head
    draw_circle(x, y, r, Color::from_rgba(222, 178, 146, 255));
    draw_circle_lines(x, y, r, 3.0, Color::from_rgba(70, 38, 20, 255));
    // Fez hat
    draw_rectangle(x - 28.0 * scale, y - 62.0 * scale, 56.0 * scale, 30.0 * scale, Color::from_rgba(182, 26, 22, 255));
    draw_line(x + 22.0 * scale, y - 55.0 * scale, x + 36.0 * scale, y - 34.0 * scale, 3.5, GOLD);
    // Eyes
    draw_circle(x - 14.0 * scale, y - 6.0 * scale, 9.0 * scale, WHITE);
    draw_circle(x + 12.0 * scale, y - 6.0 * scale, 9.0 * scale, WHITE);
    draw_circle(x - 14.0 * scale, y - 6.0 * scale, 4.0 * scale, BLACK);
    draw_circle(x + 12.0 * scale, y - 6.0 * scale, 4.0 * scale, BLACK);
    // Big nose & mustache
    draw_circle(x + 24.0 * scale, y + 10.0 * scale, 18.0 * scale, Color::from_rgba(208, 128, 118, 255));
    draw_ellipse(x - 4.0 * scale, y + 22.0 * scale, 28.0 * scale, 8.0 * scale, 0.0, Color::from_rgba(128, 124, 120, 255));
    if busy {
        draw_circle_lines(x, y + 10.0 * scale, 58.0 * scale, 4.0, GREEN);
    }
}

fn draw_blue_tile_wall() {
    draw_rectangle(0.0, 0.0, VIRTUAL_W, 420.0, Color::from_rgba(44, 102, 146, 255));
    let tile = 56.0;
    let mut y = 0.0;
    while y < 420.0 {
        let mut x = 150.0;
        while x < VIRTUAL_W - 150.0 {
            draw_rectangle_lines(x, y, tile, tile, 2.0, Color::from_rgba(28, 66, 98, 255));
            x += tile;
        }
        y += tile;
    }
    // Cracked missing tiles (matches screenshot 1000032596.jpg)
    draw_rectangle(262.0, 112.0, 56.0, 56.0, Color::from_rgba(58, 42, 28, 255));
    draw_rectangle(374.0, 336.0, 56.0, 56.0, Color::from_rgba(58, 42, 28, 255));
    draw_rectangle(822.0, 336.0, 56.0, 56.0, Color::from_rgba(58, 42, 28, 255));
    draw_rectangle(1046.0, 280.0, 56.0, 56.0, Color::from_rgba(58, 42, 28, 255));

    // Left & right stone archway walls
    for side in 0..2 {
        let base_x = if side == 0 { 0.0 } else { VIRTUAL_W - 175.0 };
        draw_rectangle(base_x, 0.0, 175.0, 620.0, Color::from_rgba(148, 152, 156, 255));
        let mut sy = 0.0;
        while sy < 620.0 {
            draw_rectangle_lines(base_x + 4.0, sy, 166.0, 48.0, 3.0, Color::from_rgba(92, 96, 102, 255));
            sy += 48.0;
        }
    }
}

fn draw_wooden_floor_and_counter() {
    // Counter wooden ledge below window
    draw_rectangle(160.0, 392.0, VIRTUAL_W - 320.0, 24.0, Color::from_rgba(196, 156, 112, 255));
    draw_rectangle_lines(160.0, 392.0, VIRTUAL_W - 320.0, 24.0, 3.0, Color::from_rgba(112, 74, 38, 255));

    // Wide grey brushed metal counter (exact match to screenshot)
    draw_rectangle(60.0, 416.0, VIRTUAL_W - 60.0, 200.0, Color::from_rgba(192, 194, 196, 255));
    draw_rectangle(60.0, 608.0, VIRTUAL_W - 60.0, 14.0, Color::from_rgba(130, 134, 138, 255));
    draw_rectangle_lines(60.0, 416.0, VIRTUAL_W - 60.0, 206.0, 4.0, Color::from_rgba(88, 90, 94, 255));

    // Wood floor planks at bottom
    draw_rectangle(0.0, 622.0, VIRTUAL_W, 98.0, Color::from_rgba(138, 86, 46, 255));
    let mut fx = 0.0;
    while fx < VIRTUAL_W {
        draw_line(fx, 622.0, fx - 24.0, 720.0, 3.0, Color::from_rgba(78, 44, 20, 255));
        fx += 68.0;
    }
}

fn draw_shawarma_spit(x: f32, y: f32, glow_green: bool) {
    if glow_green {
        draw_ellipse(x, y, 96.0, 145.0, 0.0, Color::from_rgba(48, 235, 72, 110));
    }
    // Heater backing plate
    draw_rectangle(x + 28.0, y - 125.0, 56.0, 245.0, Color::from_rgba(182, 188, 194, 255));
    draw_rectangle(x + 36.0, y - 92.0, 36.0, 78.0, Color::from_rgba(248, 128, 36, 255));
    draw_rectangle(x + 36.0, y + 6.0, 36.0, 78.0, Color::from_rgba(248, 128, 36, 255));
    // Vertical rod
    draw_rectangle(x - 6.0, y - 155.0, 12.0, 310.0, Color::from_rgba(195, 200, 206, 255));
    // Stacked meat cone
    for i in 0..10 {
        let t = i as f32 / 9.0;
        let ly = y - 102.0 + t * 195.0;
        let rw = 68.0 - (t * 28.0);
        let shade = if i % 2 == 0 {
            Color::from_rgba(176, 86, 36, 255)
        } else {
            Color::from_rgba(146, 62, 24, 255)
        };
        draw_ellipse(x, ly, rw, 22.0, 0.0, shade);
    }
}

pub fn render_exterior(app: &GameApp) {
    // Sunny sky & buildings (matches screenshot 1000032594.jpg)
    draw_rectangle(0.0, 0.0, VIRTUAL_W, 560.0, Color::from_rgba(128, 192, 248, 255));
    draw_rectangle(0.0, 540.0, VIRTUAL_W, 180.0, Color::from_rgba(204, 178, 148, 255));

    // Left background building
    draw_rectangle(160.0, 130.0, 220.0, 440.0, Color::from_rgba(240, 224, 196, 255));
    draw_rectangle_lines(160.0, 130.0, 220.0, 440.0, 4.0, Color::from_rgba(112, 76, 52, 255));

    // Main shop building
    draw_rectangle(380.0, 20.0, 520.0, 560.0, Color::from_rgba(246, 222, 184, 255));
    draw_rectangle_lines(380.0, 20.0, 520.0, 560.0, 5.0, Color::from_rgba(102, 58, 34, 255));

    // Red shop sign
    draw_rounded_box(420.0, 190.0, 380.0, 96.0, Color::from_rgba(182, 34, 54, 255), Color::from_rgba(88, 16, 26, 255), 5.0);
    draw_centered_text("SHAWARMA LEGEND", 610.0, 238.0, 34.0, WHITE);

    // Red & white striped awning
    for i in 0..10 {
        let c = if i % 2 == 0 { Color::from_rgba(198, 48, 62, 255) } else { Color::from_rgba(255, 246, 230, 255) };
        draw_rectangle(395.0 + i as f32 * 44.0, 286.0, 44.0, 44.0, c);
    }

    // Glass doorway (ENTER button)
    draw_rounded_box(530.0, 346.0, 155.0, 220.0, Color::from_rgba(78, 128, 126, 255), Color::from_rgba(38, 68, 66, 255), 5.0);
    draw_rounded_box(548.0, 415.0, 119.0, 62.0, Color::from_rgba(198, 52, 42, 255), WHITE, 4.0);
    draw_centered_text("ENTER", 607.0, 446.0, 30.0, WHITE);

    // Right window with worker peeking
    draw_rounded_box(702.0, 346.0, 116.0, 220.0, Color::from_rgba(232, 206, 170, 255), Color::from_rgba(44, 78, 76, 255), 5.0);
    draw_worker(762.0, 452.0, 0.72, false);

    // Top icons: Settings gear (left) & Cart (right)
    draw_rounded_box(22.0, 20.0, 56.0, 56.0, Color::from_rgba(110, 116, 122, 255), BLACK, 3.0);
    draw_centered_text("SET", 50.0, 48.0, 18.0, WHITE);

    draw_rounded_box(VIRTUAL_W - 86.0, 20.0, 62.0, 56.0, Color::from_rgba(225, 228, 232, 255), BLACK, 3.0);
    draw_centered_text("SHOP", VIRTUAL_W - 55.0, 48.0, 16.0, Color::from_rgba(182, 34, 34, 255));

    if app.settings_open {
        draw_settings_sidebar(app);
    }
}

pub fn render_interior_menu(app: &GameApp) {
    // Teal kitchen wall (matches screenshot 1000032595.jpg)
    draw_rectangle(0.0, 0.0, VIRTUAL_W, 500.0, Color::from_rgba(248, 240, 220, 255));
    draw_rectangle(0.0, 0.0, VIRTUAL_W, 110.0, Color::from_rgba(46, 152, 168, 255));
    draw_rectangle(0.0, 495.0, VIRTUAL_W, 225.0, Color::from_rgba(240, 204, 150, 255));
    draw_rectangle(0.0, 480.0, VIRTUAL_W, 24.0, Color::from_rgba(218, 138, 72, 255));

    // Glowing green shawarma spit on left = START DAY
    draw_shawarma_spit(295.0, 325.0, true);
    draw_rounded_box(205.0, 285.0, 180.0, 62.0, Color::from_rgba(176, 78, 34, 230), GREEN, 4.0);
    draw_centered_text("START DAY", 295.0, 316.0, 26.0, WHITE);

    // Center stats board
    draw_rounded_box(408.0, 150.0, 480.0, 260.0, Color::from_rgba(232, 240, 244, 255), Color::from_rgba(26, 132, 156, 255), 8.0);
    let tx = 445.0;
    let col = Color::from_rgba(16, 86, 52, 255);
    draw_text(&format!("Day: {}   |   Money: ${}", app.save.day, app.save.money), tx, 208.0, 30.0, col);
    draw_text(&format!("Progress: {}%", app.save.progress_pct()), tx, 256.0, 28.0, col);
    draw_text(&format!("Upgrades: {}/{}", app.save.total_upgrade_levels(), TOTAL_UPGRADE_SLOTS), tx, 300.0, 28.0, col);
    draw_text("Work time today: 2:00", tx, 344.0, 28.0, col);
    draw_text(&format!("Sandwich price: ${}", app.save.sandwich_price()), tx, 386.0, 28.0, col);

    // Glowing green microwave/oven center = SHOP
    draw_rectangle(490.0, 412.0, 212.0, 128.0, Color::from_rgba(48, 235, 72, 95));
    draw_rounded_box(504.0, 424.0, 184.0, 102.0, Color::from_rgba(225, 232, 238, 255), GREEN, 4.0);
    draw_rounded_box(518.0, 444.0, 124.0, 62.0, Color::from_rgba(74, 156, 186, 255), Color::from_rgba(40, 80, 96, 255), 3.0);
    draw_centered_text("SHOP", 580.0, 475.0, 30.0, WHITE);

    // Top controls
    draw_rounded_box(22.0, 20.0, 52.0, 52.0, Color::from_rgba(110, 116, 122, 255), BLACK, 3.0);
    draw_centered_text("SET", 48.0, 46.0, 16.0, WHITE);
    draw_rounded_box(VIRTUAL_W - 154.0, 20.0, 58.0, 52.0, Color::from_rgba(224, 72, 48, 255), BLACK, 3.0);
    draw_centered_text("HOME", VIRTUAL_W - 125.0, 46.0, 14.0, WHITE);
    draw_rounded_box(VIRTUAL_W - 86.0, 20.0, 62.0, 52.0, Color::from_rgba(225, 228, 232, 255), BLACK, 3.0);
    draw_centered_text("SHOP", VIRTUAL_W - 55.0, 46.0, 15.0, Color::from_rgba(182, 34, 34, 255));

    if app.settings_open {
        draw_settings_sidebar(app);
    }
}

pub fn render_gameplay(app: &GameApp, is_shop: bool) {
    draw_blue_tile_wall();

    // Customers inside window behind counter ledge
    if !is_shop {
        draw_customers(app);
    }

    draw_wooden_floor_and_counter();

    // Worker inside left archway
    draw_worker(84.0, 355.0, 0.92, app.worker_busy);
    if app.worker_busy {
        draw_rectangle(36.0, 432.0, 96.0, 12.0, BLACK);
        draw_rectangle(38.0, 434.0, 92.0 * app.worker_progress.clamp(0.0, 1.0), 8.0, GREEN);
    }

    // Calendar & Digital Clock top-left (matches screenshot 1000032596.jpg)
    draw_rounded_box(16.0, 54.0, 62.0, 68.0, WHITE, Color::from_rgba(70, 38, 20, 255), 3.0);
    draw_rectangle(19.0, 57.0, 56.0, 20.0, Color::from_rgba(196, 48, 42, 255));
    draw_centered_text("DAY", 47.0, 67.0, 14.0, WHITE);
    draw_centered_text(&format!("{}", app.save.day), 47.0, 100.0, 26.0, BLACK);

    let mins = (app.time_left.ceil() as i32) / 60;
    let secs = (app.time_left.ceil() as i32) % 60;
    draw_rounded_box(92.0, 58.0, 108.0, 56.0, Color::from_rgba(44, 48, 52, 255), Color::from_rgba(148, 108, 62, 255), 4.0);
    draw_centered_text(&format!("{}:{:02}", mins, secs), 146.0, 86.0, 28.0, if app.time_left <= 15.0 { RED } else { Color::from_rgba(182, 245, 202, 255) });

    // Top-right coin counter & pause button
    draw_rounded_box(VIRTUAL_W - 186.0, 18.0, 114.0, 44.0, Color::from_rgba(32, 26, 20, 220), GOLD, 3.0);
    draw_centered_text(&format!("${}", app.save.money), VIRTUAL_W - 129.0, 40.0, 24.0, GOLD);
    draw_rounded_box(VIRTUAL_W - 64.0, 16.0, 48.0, 48.0, Color::from_rgba(198, 202, 206, 255), Color::from_rgba(68, 72, 76, 255), 3.0);
    draw_centered_text(if is_shop { ">" } else { "||" }, VIRTUAL_W - 40.0, 40.0, 24.0, BLACK);

    // Shawarma spit & knife on counter
    draw_shawarma_spit(238.0, 290.0, false);
    draw_line(138.0, 525.0, 212.0, 434.0, 8.0, Color::from_rgba(218, 224, 230, 255));
    draw_line(120.0, 548.0, 142.0, 520.0, 12.0, Color::from_rgba(112, 62, 28, 255));

    // 4 Stainless steel ingredient trays (Meat, Pickles, Garlic, Fries)
    let tray_defs = [
        (Ingredient::Shawarma, 198.0),
        (Ingredient::Pickles,  326.0),
        (Ingredient::Garlic,   454.0),
        (Ingredient::Fries,    582.0),
    ];
    for (ing, tx) in tray_defs {
        let stock = *app.stock.get(&ing).unwrap_or(&0.0);
        draw_rounded_box(tx, 434.0, 114.0, 86.0, Color::from_rgba(156, 160, 164, 255), Color::from_rgba(92, 96, 100, 255), 4.0);
        let fill_h = (stock / 100.0) * 56.0;
        draw_rectangle(tx + 10.0, 508.0 - fill_h, 94.0, fill_h, ing.color());
        draw_centered_text(ing.short_label(), tx + 57.0, 448.0, 16.0, BLACK);
    }

    // Debs bottle (left of trays if unlocked)
    if app.save.level("debs") > 0 {
        draw_rounded_box(76.0, 508.0, 44.0, 82.0, Color::from_rgba(128, 22, 42, 255), BLACK, 3.0);
        draw_centered_text("DEBS", 98.0, 549.0, 13.0, WHITE);
    }

    // Stack of pita bread + wrapping paper box (front-left)
    draw_ellipse(348.0, 566.0, 48.0, 32.0, 0.0, Color::from_rgba(232, 192, 126, 255));
    draw_ellipse(348.0, 558.0, 46.0, 30.0, 0.0, Color::from_rgba(246, 212, 148, 255));
    draw_centered_text("BREAD", 348.0, 562.0, 15.0, Color::from_rgba(96, 52, 20, 255));

    draw_rounded_box(420.0, 536.0, 96.0, 62.0, Color::from_rgba(176, 128, 72, 255), Color::from_rgba(92, 58, 28, 255), 3.0);
    draw_centered_text("WRAP", 468.0, 567.0, 17.0, WHITE);

    // Center active board / sandwich
    draw_rounded_box(536.0, 528.0, 214.0, 74.0, Color::from_rgba(218, 172, 108, 255), Color::from_rgba(112, 68, 28, 255), 4.0);
    if app.board.has_bread {
        if app.board.wrapped {
            let wc = if app.board.burnt {
                Color::from_rgba(44, 38, 36, 255)
            } else if app.board.toasted {
                Color::from_rgba(212, 146, 56, 255)
            } else {
                Color::from_rgba(250, 240, 218, 255)
            };
            draw_rounded_box(560.0, 542.0, 166.0, 46.0, wc, Color::from_rgba(102, 66, 28, 255), 3.0);
            draw_centered_text(if app.board.burnt { "BURNT" } else { "READY!" }, 643.0, 565.0, 22.0, BLACK);
        } else {
            draw_ellipse(643.0, 565.0, 86.0, 28.0, 0.0, Color::from_rgba(248, 218, 160, 255));
            for (idx, ing) in app.board.ingredients.iter().enumerate() {
                draw_circle(592.0 + idx as f32 * 24.0, 565.0, 10.0, ing.color());
            }
        }
    } else {
        draw_centered_text("BOARD", 643.0, 565.0, 20.0, Color::from_rgba(92, 54, 22, 200));
    }

    // Trash button
    draw_rounded_box(764.0, 536.0, 74.0, 56.0, Color::from_rgba(168, 42, 34, 255), BLACK, 3.0);
    draw_centered_text("TRASH", 801.0, 564.0, 15.0, WHITE);

    // Grill button (if unlocked)
    if app.save.level("grill") > 0 {
        let gc = if app.grill_ready { GREEN } else if app.grill_active { ORANGE } else { Color::from_rgba(88, 92, 96, 255) };
        draw_rounded_box(850.0, 536.0, 96.0, 56.0, gc, BLACK, 3.0);
        draw_centered_text(if app.grill_ready { "TAKE" } else { "GRILL" }, 898.0, 564.0, 16.0, WHITE);
    }

    // Fryer + raw potatoes on far right (matches screenshot 1000032596.jpg)
    draw_rounded_box(1056.0, 396.0, 134.0, 98.0, Color::from_rgba(44, 128, 132, 255), BLACK, 4.0);
    draw_rectangle(1068.0, 374.0, 110.0, 44.0, if app.fryer_ready { GOLD } else { Color::from_rgba(168, 132, 54, 255) });
    draw_centered_text(&format!("{}", app.fryer_batches), 1123.0, 466.0, 22.0, Color::from_rgba(255, 82, 62, 255));
    // Raw potatoes
    draw_ellipse(1224.0, 456.0, 32.0, 22.0, 0.3, Color::from_rgba(196, 158, 96, 255));
    draw_ellipse(1214.0, 478.0, 26.0, 18.0, -0.2, Color::from_rgba(186, 146, 86, 255));

    // Coins on counter ledge
    for cn in &app.coins {
        draw_circle(cn.x, cn.y, 18.0, GOLD);
        draw_circle_lines(cn.x, cn.y, 18.0, 3.0, Color::from_rgba(128, 78, 0, 255));
        draw_centered_text(&format!("{}", cn.amount), cn.x, cn.y, 15.0, BLACK);
    }

    // Thief popping up
    if app.thief_active {
        draw_rounded_box(930.0, 260.0, 108.0, 110.0, Color::from_rgba(28, 24, 34, 255), RED, 4.0);
        draw_centered_text("THIEF!", 984.0, 315.0, 22.0, RED);
    }

    // Shop overlay arrows & price tags (matches screenshot 1000032599.jpg)
    if is_shop {
        draw_rectangle(0.0, 0.0, VIRTUAL_W, VIRTUAL_H, Color::from_rgba(255, 255, 255, 45));
        for item in SHOP_ITEMS {
            let cur = app.save.level(item.id);
            let maxed = cur >= item.max_level;
            // Curved red arrow line
            draw_line(item.tag_x, item.tag_y, item.arrow_x, item.arrow_y, 5.0, RED);
            draw_circle(item.arrow_x, item.arrow_y, 7.0, RED);
            let bg = if maxed {
                Color::from_rgba(44, 156, 78, 245)
            } else if app.save.money >= item.price {
                Color::from_rgba(32, 92, 118, 245)
            } else {
                Color::from_rgba(62, 68, 74, 235)
            };
            draw_rounded_box(item.tag_x - 42.0, item.tag_y - 18.0, 84.0, 36.0, bg, WHITE, 3.0);
            let txt = if maxed { "MAX".to_string() } else { format!("${}", item.price) };
            draw_centered_text(&txt, item.tag_x, item.tag_y, 19.0, GOLD);
        }
        // Locked event tags from screenshot
        draw_text("Beggar: 10d", 205.0, 290.0, 22.0, WHITE);
        draw_text("Thief: 20d", 205.0, 200.0, 22.0, WHITE);
    }

    // Pause overlay (matches screenshot 1000032597.jpg)
    if app.paused && !is_shop {
        draw_rectangle(0.0, 0.0, VIRTUAL_W, VIRTUAL_H, Color::from_rgba(0, 0, 0, 125));
        // Home button
        draw_rounded_box(325.0, 300.0, 130.0, 120.0, Color::from_rgba(228, 76, 46, 255), WHITE, 5.0);
        draw_centered_text("HOME", 390.0, 360.0, 28.0, WHITE);
        // Restart button
        draw_circle(640.0, 360.0, 66.0, GOLD);
        draw_circle_lines(640.0, 360.0, 66.0, 5.0, WHITE);
        draw_centered_text("RESTART", 640.0, 360.0, 21.0, BLACK);
        // Play / Resume button
        draw_circle(890.0, 360.0, 66.0, Color::from_rgba(122, 204, 48, 255));
        draw_circle_lines(890.0, 360.0, 66.0, 5.0, WHITE);
        draw_centered_text("PLAY", 890.0, 360.0, 26.0, WHITE);

        if app.settings_open {
            draw_settings_sidebar(app);
        }
    }
}

fn draw_customers(app: &GameApp) {
    let n = app.customers.len();
    let area_x = 240.0;
    let area_w = 780.0;
    let step = area_w / n as f32;
    for (i, slot) in app.customers.iter().enumerate() {
        let Some(c) = slot else { continue };
        let cx = area_x + step * (i as f32 + 0.5);
        let cy = 315.0;
        // Body & Head
        draw_circle(cx, cy + 58.0, 44.0, c.shirt);
        draw_circle(cx, cy, 38.0, c.skin);
        draw_circle_lines(cx, cy, 38.0, 3.0, BLACK);
        draw_circle(cx - 12.0, cy - 6.0, 5.0, BLACK);
        draw_circle(cx + 12.0, cy - 6.0, 5.0, BLACK);

        // Speech bubble
        draw_rounded_box(cx - 64.0, cy - 118.0, 128.0, 68.0, WHITE, BLACK, 3.0);
        if c.waiting_pay {
            draw_centered_text("PAY $!", cx, cy - 84.0, 20.0, RED);
        } else {
            let mut label = if c.sandwich_done { "OK".to_string() } else { "WRAP".to_string() };
            if !c.excluded.is_empty() {
                label = format!("NO {}", c.excluded[0].short_label());
            }
            draw_centered_text(&label, cx, cy - 84.0, 18.0, BLACK);
        }

        // Patience bar
        let pct = (c.patience / c.max_patience).clamp(0.0, 1.0);
        let pcol = if pct > 0.5 { GREEN } else if pct > 0.25 { ORANGE } else { RED };
        draw_rectangle(cx + 46.0, cy - 30.0, 12.0, 68.0, BLACK);
        let fh = 64.0 * pct;
        draw_rectangle(cx + 48.0, cy + 36.0 - fh, 8.0, fh, pcol);
    }
}

fn draw_settings_sidebar(app: &GameApp) {
    draw_rounded_box(20.0, 88.0, 260.0, 240.0, Color::from_rgba(32, 22, 16, 235), GOLD, 3.0);
    draw_text("SOUND", 36.0, 128.0, 20.0, WHITE);
    draw_rectangle(110.0, 114.0, 150.0, 16.0, DARKGRAY);
    draw_rectangle(110.0, 114.0, 150.0 * app.save.sound_vol, 16.0, GREEN);

    draw_text("MUSIC", 36.0, 184.0, 20.0, WHITE);
    draw_rectangle(110.0, 170.0, 150.0, 16.0, Color::from_rgba(24, 58, 92, 255));
    draw_rectangle(110.0, 170.0, 150.0 * app.save.music_vol, 16.0, RED);

    draw_text("VIBR", 36.0, 240.0, 20.0, WHITE);
    draw_rectangle(110.0, 226.0, 150.0, 16.0, if app.save.vibrate { GREEN } else { DARKGRAY });

    draw_text("ADS", 36.0, 294.0, 20.0, WHITE);
    draw_centered_text(if app.save.no_ads { "OFF" } else { "ON" }, 185.0, 286.0, 20.0, GOLD);
}

pub fn render_day_end(app: &GameApp) {
    draw_rectangle(0.0, 0.0, VIRTUAL_W, VIRTUAL_H, Color::from_rgba(36, 18, 10, 245));
    draw_rounded_box(360.0, 150.0, 560.0, 420.0, Color::from_rgba(248, 234, 202, 255), GOLD, 6.0);
    draw_centered_text("DAY COMPLETE!", 640.0, 215.0, 42.0, Color::from_rgba(148, 32, 24, 255));
    draw_centered_text(&format!("Day: {}", app.save.day - 1), 640.0, 282.0, 30.0, BLACK);
    draw_centered_text(&format!("Served: {}", app.served_today), 640.0, 324.0, 30.0, BLACK);
    draw_centered_text(&format!("Earned Today: ${}", app.earned_today), 640.0, 366.0, 30.0, Color::from_rgba(28, 128, 56, 255));
    draw_centered_text(&format!("Total Money: ${}", app.save.money), 640.0, 408.0, 30.0, Color::from_rgba(168, 104, 0, 255));

    draw_rounded_box(400.0, 458.0, 210.0, 72.0, GOLD, BLACK, 4.0);
    draw_centered_text("SHOP", 505.0, 494.0, 28.0, BLACK);
    draw_rounded_box(670.0, 458.0, 210.0, 72.0, GREEN, BLACK, 4.0);
    draw_centered_text("NEXT DAY", 775.0, 494.0, 26.0, WHITE);
}

pub fn render_fx(app: &GameApp) {
    for p in &app.particles {
        let mut c = p.color;
        c.a = p.life.clamp(0.0, 1.0);
        draw_circle(p.x, p.y, p.r, c);
    }
    for f in &app.floats {
        let mut c = f.color;
        c.a = f.life.clamp(0.0, 1.0);
        draw_centered_text(&f.text, f.x, f.y, 26.0, c);
    }
    if app.toast_timer > 0.0 {
        draw_rounded_box(420.0, 16.0, 440.0, 42.0, Color::from_rgba(24, 14, 8, 230), GOLD, 3.0);
        draw_centered_text(&app.toast_msg, 640.0, 37.0, 22.0, GOLD);
    }
}
