mod gameplay;
mod render;
mod shop;
mod state;

use gameplay::*;
use macroquad::prelude::*;
use render::*;
use shop::{try_buy_item, SHOP_ITEMS};
use state::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Shawarma Legend (Rust Native)".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        ..Default::default()
    }
}

fn to_virtual(raw_x: f32, raw_y: f32) -> (f32, f32) {
    let sx = screen_width() / VIRTUAL_W;
    let sy = screen_height() / VIRTUAL_H;
    (raw_x / sx, raw_y / sy)
}

fn handle_click(app: &mut GameApp, mx: f32, my: f32) {
    match app.screen {
        Screen::Exterior => {
            if hit(mx, my, 22.0, 20.0, 56.0, 56.0) {
                app.settings_open = !app.settings_open;
                return;
            }
            if app.settings_open && handle_settings_click(app, mx, my) {
                return;
            }
            if hit(mx, my, VIRTUAL_W - 86.0, 20.0, 62.0, 56.0) {
                app.screen = Screen::Shop;
                return;
            }
            if hit(mx, my, 530.0, 346.0, 155.0, 220.0) {
                app.settings_open = false;
                app.screen = Screen::InteriorMenu;
            }
        }
        Screen::InteriorMenu => {
            if hit(mx, my, 22.0, 20.0, 52.0, 52.0) {
                app.settings_open = !app.settings_open;
                return;
            }
            if app.settings_open && handle_settings_click(app, mx, my) {
                return;
            }
            if hit(mx, my, VIRTUAL_W - 154.0, 20.0, 58.0, 52.0) {
                app.screen = Screen::Exterior;
                return;
            }
            if hit(mx, my, VIRTUAL_W - 86.0, 20.0, 62.0, 52.0)
                || hit(mx, my, 504.0, 424.0, 184.0, 102.0)
            {
                app.screen = Screen::Shop;
                return;
            }
            if hit(mx, my, 200.0, 180.0, 190.0, 260.0) {
                start_day(app);
            }
        }
        Screen::Shop => {
            if hit(mx, my, VIRTUAL_W - 64.0, 16.0, 48.0, 48.0) {
                app.screen = Screen::InteriorMenu;
                return;
            }
            for item in SHOP_ITEMS {
                if hit(mx, my, item.tag_x - 42.0, item.tag_y - 18.0, 84.0, 36.0) {
                    try_buy_item(app, item);
                    return;
                }
            }
        }
        Screen::DayEnd => {
            if hit(mx, my, 400.0, 458.0, 210.0, 72.0) {
                app.screen = Screen::Shop;
            } else if hit(mx, my, 670.0, 458.0, 210.0, 72.0) {
                start_day(app);
            }
        }
        Screen::Playing => {
            if app.paused {
                if app.settings_open && handle_settings_click(app, mx, my) {
                    return;
                }
                if hit(mx, my, 325.0, 300.0, 130.0, 120.0) {
                    app.paused = false;
                    app.screen = Screen::InteriorMenu;
                } else if (mx - 640.0).hypot(my - 360.0) <= 66.0 {
                    start_day(app);
                } else if (mx - 890.0).hypot(my - 360.0) <= 66.0 {
                    app.paused = false;
                }
                return;
            }

            // Pause button
            if hit(mx, my, VIRTUAL_W - 64.0, 16.0, 48.0, 48.0) {
                app.paused = true;
                return;
            }

            // Coins on ledge
            if let Some(pos) = app.coins.iter().position(|c| (mx - c.x).hypot(my - c.y) <= 24.0) {
                let cn = app.coins.remove(pos);
                app.save.money += cn.amount;
                app.earned_today += cn.amount;
                app.save.persist();
                app.spawn_burst(cn.x, cn.y, GOLD, 8);
                return;
            }

            // Thief
            if app.thief_active && hit(mx, my, 930.0, 260.0, 108.0, 110.0) {
                app.thief_active = false;
                app.thief_cooldown = 20.0;
                app.spawn_burst(mx, my, RED, 14);
                app.spawn_float(mx, my - 20.0, "BONK!", GOLD);
                return;
            }

            // Worker
            if hit(mx, my, 24.0, 290.0, 120.0, 150.0) {
                if !app.worker_busy {
                    app.worker_busy = true;
                    app.worker_progress = 0.0;
                    app.notify("Worker refilling...");
                }
                return;
            }

            // Spit slicing
            if hit(mx, my, 175.0, 175.0, 130.0, 240.0) {
                slice_shawarma(app, mx, my);
                return;
            }

            // Trays
            let tray_defs = [
                (Ingredient::Shawarma, 198.0),
                (Ingredient::Pickles, 326.0),
                (Ingredient::Garlic, 454.0),
                (Ingredient::Fries, 582.0),
            ];
            for (ing, tx) in tray_defs {
                if hit(mx, my, tx, 434.0, 114.0, 86.0) {
                    add_ingredient(app, ing);
                    return;
                }
            }
            if app.save.level("debs") > 0 && hit(mx, my, 76.0, 508.0, 44.0, 82.0) {
                add_ingredient(app, Ingredient::Debs);
                return;
            }

            // Bread / Wrap / Trash / Grill
            if hit(mx, my, 300.0, 526.0, 96.0, 74.0) {
                if !app.board.wrapped {
                    app.board.has_bread = true;
                }
                return;
            }
            if hit(mx, my, 420.0, 536.0, 96.0, 62.0) {
                wrap_sandwich(app);
                return;
            }
            if hit(mx, my, 764.0, 536.0, 74.0, 56.0) {
                app.board = BoardState::default();
                app.holding_side = None;
                return;
            }
            if app.save.level("grill") > 0 && hit(mx, my, 850.0, 536.0, 96.0, 56.0) {
                if app.grill_active {
                    app.board.has_bread = true;
                    app.board.wrapped = true;
                    app.board.toasted = app.grill_ready && !app.grill_burnt;
                    app.board.burnt = app.grill_burnt;
                    app.grill_active = false;
                    app.grill_progress = 0.0;
                    app.grill_ready = false;
                    app.grill_burnt = false;
                } else if app.board.wrapped && !app.board.toasted && !app.board.burnt {
                    app.grill_active = true;
                    app.grill_progress = 0.0;
                    app.board = BoardState::default();
                }
                return;
            }

            // Fryer
            if hit(mx, my, 1056.0, 374.0, 140.0, 120.0) {
                if app.fryer_ready {
                    app.stock.insert(Ingredient::Fries, 100.0);
                    app.fryer_ready = false;
                    app.fryer_progress = 0.0;
                    app.fryer_batches += 1;
                } else if !app.fryer_cooking {
                    app.fryer_cooking = true;
                    app.fryer_progress = 0.0;
                }
                return;
            }

            // Customers
            let n = app.customers.len();
            let area_x = 240.0;
            let step = 780.0 / n as f32;
            for i in 0..n {
                let cx = area_x + step * (i as f32 + 0.5);
                if hit(mx, my, cx - 64.0, 195.0, 128.0, 190.0) {
                    serve_customer(app, i, cx, 290.0);
                    return;
                }
            }
        }
    }
}

fn handle_settings_click(app: &mut GameApp, mx: f32, my: f32) -> bool {
    if !hit(mx, my, 20.0, 88.0, 260.0, 240.0) {
        return false;
    }
    if hit(mx, my, 110.0, 106.0, 150.0, 32.0) {
        app.save.sound_vol = ((mx - 110.0) / 150.0).clamp(0.0, 1.0);
        app.save.persist();
    } else if hit(mx, my, 110.0, 162.0, 150.0, 32.0) {
        app.save.music_vol = ((mx - 110.0) / 150.0).clamp(0.0, 1.0);
        app.save.persist();
    } else if hit(mx, my, 110.0, 218.0, 150.0, 32.0) {
        app.save.vibrate = !app.save.vibrate;
        app.save.persist();
    } else if hit(mx, my, 110.0, 270.0, 150.0, 32.0) {
        app.save.no_ads = !app.save.no_ads;
        app.save.persist();
    }
    true
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = GameApp::new();

    loop {
        let dt = get_frame_time().min(0.05);

        if is_mouse_button_pressed(MouseButton::Left) {
            let (rx, ry) = mouse_position();
            let (mx, my) = to_virtual(rx, ry);
            handle_click(&mut app, mx, my);
        }

        // Keyboard shortcuts for desktop testing
        if app.screen == Screen::Playing && !app.paused {
            if is_key_pressed(KeyCode::Space) {
                slice_shawarma(&mut app, 238.0, 290.0);
            } else if is_key_pressed(KeyCode::B) && !app.board.wrapped {
                app.board.has_bread = true;
            } else if is_key_pressed(KeyCode::W) {
                wrap_sandwich(&mut app);
            }
        }

        update_gameplay(&mut app, dt);
        update_particles(&mut app, dt);

        // Render scaled to 1280x720 virtual space
        let cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIRTUAL_W, VIRTUAL_H));
        set_camera(&cam);
        clear_background(BLACK);

        match app.screen {
            Screen::Exterior => render_exterior(&app),
            Screen::InteriorMenu => render_interior_menu(&app),
            Screen::Playing => render_gameplay(&app, false),
            Screen::Shop => render_gameplay(&app, true),
            Screen::DayEnd => render_day_end(&app),
        }
        render_fx(&app);

        next_frame().await;
    }
}
