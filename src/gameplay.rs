use crate::state::*;
use macroquad::prelude::*;

pub fn start_day(app: &mut GameApp) {
    app.screen = Screen::Playing;
    app.paused = false;
    app.settings_open = false;
    app.time_left = DAY_DURATION_SECS;
    app.earned_today = 0;
    app.served_today = 0;
    app.board = BoardState::default();
    app.holding_side = None;
    app.side_ready.clear();
    app.fryer_cooking = false;
    app.fryer_progress = 0.0;
    app.fryer_ready = false;
    app.fryer_batches = 0;
    app.grill_active = false;
    app.grill_progress = 0.0;
    app.grill_ready = false;
    app.grill_burnt = false;
    app.worker_busy = false;
    app.worker_progress = 0.0;
    app.coins.clear();
    app.thief_active = false;
    app.thief_timer = 0.0;
    app.thief_cooldown = 20.0;
    app.auto_slice_timer = 0.0;
    app.spawn_timer = 0.8;

    for ing in [
        Ingredient::Shawarma,
        Ingredient::Pickles,
        Ingredient::Garlic,
        Ingredient::Fries,
        Ingredient::Debs,
    ] {
        app.stock.insert(ing, 100.0);
    }

    let max_c = app.save.max_customers();
    app.customers = vec![None; max_c];
    spawn_customer(app);
}

pub fn update_particles(app: &mut GameApp, dt: f32) {
    if app.toast_timer > 0.0 {
        app.toast_timer = (app.toast_timer - dt).max(0.0);
    }
    for p in app.particles.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.vy += 320.0 * dt;
        p.life -= dt * 1.4;
    }
    app.particles.retain(|p| p.life > 0.0);

    for f in app.floats.iter_mut() {
        f.y -= 55.0 * dt;
        f.life -= dt * 0.9;
    }
    app.floats.retain(|f| f.life > 0.0);
}

pub fn update_gameplay(app: &mut GameApp, dt: f32) {
    if app.screen != Screen::Playing || app.paused {
        return;
    }

    // Shift timer (2:00 down to 0:00)
    app.time_left -= dt;
    if app.time_left <= 0.0 {
        app.time_left = 0.0;
        // Collect leftover coins
        for c in app.coins.drain(..) {
            app.save.money += c.amount;
            app.earned_today += c.amount;
        }
        app.save.day += 1;
        app.save.persist();
        app.screen = Screen::DayEnd;
        return;
    }

    // Auto slicer upgrade
    if app.save.level("knife") >= 2 {
        app.auto_slice_timer += dt;
        if app.auto_slice_timer >= 0.45 {
            app.auto_slice_timer = 0.0;
            let entry = app.stock.entry(Ingredient::Shawarma).or_insert(0.0);
            *entry = (*entry + 8.0).min(100.0);
        }
    }

    // Potato fryer
    if app.fryer_cooking {
        let speed = if app.save.level("fryer") >= 1 { 0.45 } else { 0.22 };
        app.fryer_progress += dt * speed;
        if app.fryer_progress >= 1.0 {
            app.fryer_cooking = false;
            app.fryer_progress = 1.0;
            if app.save.level("fryer") >= 2 {
                app.stock.insert(Ingredient::Fries, 100.0);
                app.fryer_progress = 0.0;
                app.fryer_batches += 1;
            } else {
                app.fryer_ready = true;
            }
        }
    } else if app.save.level("fryer") >= 2 && *app.stock.get(&Ingredient::Fries).unwrap_or(&0.0) < 40.0 {
        app.fryer_cooking = true;
        app.fryer_progress = 0.0;
    }

    // Grill
    if app.grill_active {
        app.grill_progress += dt * 0.34;
        if app.grill_progress >= 1.0 && !app.grill_ready {
            app.grill_ready = true;
        }
        if app.save.level("grill") < 2 && app.grill_progress >= 2.2 && !app.grill_burnt {
            app.grill_burnt = true;
            app.notify("BURNT!");
        }
    }

    // Worker refill
    if !app.worker_busy && app.save.level("worker") >= 2 {
        let low = *app.stock.get(&Ingredient::Pickles).unwrap_or(&100.0) < 25.0
            || *app.stock.get(&Ingredient::Garlic).unwrap_or(&100.0) < 25.0
            || *app.stock.get(&Ingredient::Debs).unwrap_or(&100.0) < 25.0;
        if low {
            app.worker_busy = true;
            app.worker_progress = 0.0;
        }
    }
    if app.worker_busy {
        let spd = if app.save.level("worker") >= 1 { 0.55 } else { 0.30 };
        app.worker_progress += dt * spd;
        if app.worker_progress >= 1.0 {
            app.worker_busy = false;
            app.worker_progress = 0.0;
            app.stock.insert(Ingredient::Pickles, 100.0);
            app.stock.insert(Ingredient::Garlic, 100.0);
            app.stock.insert(Ingredient::Debs, 100.0);
            let s = app.stock.entry(Ingredient::Shawarma).or_insert(0.0);
            *s = (*s + 30.0).min(100.0);
            app.notify("Refilled!");
        }
    }

    // Customer spawning
    app.spawn_timer -= dt;
    if app.spawn_timer <= 0.0 {
        spawn_customer(app);
        app.spawn_timer = (6.2 - app.save.day as f32 * 0.25).max(3.2);
    }

    // Customer patience
    for slot in app.customers.iter_mut() {
        if let Some(c) = slot {
            c.patience -= dt;
            if c.patience <= 0.0 {
                *slot = None;
            }
        }
    }

    // Thief event (unlocks after day 20 or earlier if player has coins on counter)
    let thief_enabled = app.save.day >= 2 && !app.coins.is_empty();
    if thief_enabled && !app.thief_active {
        app.thief_cooldown -= dt;
        if app.thief_cooldown <= 0.0 {
            if app.save.level("worker") >= 3 {
                app.notify("Alarm caught Thief!");
                app.thief_cooldown = 24.0;
            } else {
                app.thief_active = true;
                app.thief_timer = 4.2;
                app.notify("THIEF! Tap him!");
            }
        }
    }
    if app.thief_active {
        app.thief_timer -= dt;
        if app.thief_timer <= 0.0 {
            app.thief_active = false;
            if !app.coins.is_empty() {
                let stolen = app.coins.remove(0);
                app.notify(format!("Thief stole ${}!", stolen.amount));
            }
            app.thief_cooldown = 18.0;
        }
    }
}

pub fn spawn_customer(app: &mut GameApp) {
    let empty_slots: Vec<usize> = app
        .customers
        .iter()
        .enumerate()
        .filter_map(|(i, c)| if c.is_none() { Some(i) } else { None })
        .collect();
    if empty_slots.is_empty() {
        return;
    }
    let slot = empty_slots[rand::gen_range(0, empty_slots.len())];
    let is_beggar = app.save.day >= 10 && rand::gen_range(0.0f32, 1.0) < 0.2;

    let mut excluded = Vec::new();
    if app.save.day >= 2 && !is_beggar && rand::gen_range(0.0f32, 1.0) < 0.45 {
        let mut pool = vec![Ingredient::Pickles, Ingredient::Garlic, Ingredient::Fries];
        if app.save.level("debs") > 0 {
            pool.push(Ingredient::Debs);
        }
        excluded.push(pool[rand::gen_range(0, pool.len())]);
    }

    let mut wanted_sides = Vec::new();
    for (id, side) in [
        ("cola", SideItem::Cola),
        ("juice", SideItem::Juice),
        ("kibbeh", SideItem::Kibbeh),
        ("fries_box", SideItem::FriesBag),
    ] {
        if app.save.level(id) > 0 && rand::gen_range(0.0f32, 1.0) < 0.4 {
            wanted_sides.push(side);
        }
    }

    let skins = [
        Color::from_rgba(235, 195, 160, 255),
        Color::from_rgba(205, 155, 118, 255),
        Color::from_rgba(242, 210, 180, 255),
    ];
    let shirts = [
        Color::from_rgba(62, 128, 196, 255),
        Color::from_rgba(196, 72, 62, 255),
        Color::from_rgba(68, 158, 92, 255),
        Color::from_rgba(148, 86, 178, 255),
    ];
    let max_pat = (38.0 - app.save.day as f32 * 0.6).max(20.0);

    let id = app.next_id;
    app.next_id += 1;
    app.customers[slot] = Some(Customer {
        id,
        slot,
        is_beggar,
        waiting_pay: false,
        skin: skins[rand::gen_range(0, skins.len())],
        shirt: shirts[rand::gen_range(0, shirts.len())],
        excluded,
        wanted_sides,
        sandwich_done: false,
        sides_done: Vec::new(),
        toasted_bonus: false,
        patience: max_pat,
        max_patience: max_pat,
        basbousa_used: false,
        pending_price: 0,
    });
}

pub fn slice_shawarma(app: &mut GameApp, x: f32, y: f32) {
    let gain = if app.save.level("knife") >= 1 { 32.0 } else { 18.0 };
    let e = app.stock.entry(Ingredient::Shawarma).or_insert(0.0);
    *e = (*e + gain).min(100.0);
    app.spawn_burst(x, y, Color::from_rgba(185, 92, 42, 255), 8);
}

pub fn add_ingredient(app: &mut GameApp, ing: Ingredient) {
    if !app.board.has_bread {
        app.notify("Place bread first!");
        return;
    }
    if app.board.wrapped {
        app.notify("Already wrapped!");
        return;
    }
    let st = *app.stock.get(&ing).unwrap_or(&0.0);
    if st <= 0.0 {
        app.notify(format!("{} empty!", ing.short_label()));
        return;
    }
    if !app.board.ingredients.contains(&ing) {
        app.board.ingredients.push(ing);
        let cost = if app.save.level("fill_spd") > 0 { 12.0 } else { 18.0 };
        app.stock.insert(ing, (st - cost).max(0.0));
        if app.save.level("wrapper") > 0
            && app.board.ingredients.contains(&Ingredient::Shawarma)
            && app.board.ingredients.len() >= 3
        {
            app.board.wrapped = true;
        }
    }
}

pub fn wrap_sandwich(app: &mut GameApp) {
    if !app.board.has_bread || app.board.wrapped {
        return;
    }
    if !app.board.ingredients.contains(&Ingredient::Shawarma) {
        app.notify("Add meat first!");
        return;
    }
    app.board.wrapped = true;
    app.spawn_burst(485.0, 560.0, WHITE, 10);
}

pub fn serve_customer(app: &mut GameApp, slot_idx: usize, x: f32, y: f32) {
    if slot_idx >= app.customers.len() {
        return;
    }
    let Some(cust) = app.customers[slot_idx].as_mut() else {
        return;
    };

    // Beggar pay collection
    if cust.waiting_pay {
        let amt = cust.pending_price;
        let id = app.next_id;
        app.next_id += 1;
        app.coins.push(CoinDrop { id, x, y: 392.0, amount: amt });
        app.served_today += 1;
        app.customers[slot_idx] = None;
        app.spawn_float(x, y - 30.0, format!("+${}", amt), GOLD);
        return;
    }

    // Serve side
    if let Some(side) = app.holding_side {
        if cust.wanted_sides.contains(&side) && !cust.sides_done.contains(&side) {
            cust.sides_done.push(side);
            app.holding_side = None;
            app.side_ready.insert(side, false);
            app.spawn_float(x, y - 30.0, format!("+{}", side.short_label()), GREEN);
        } else {
            app.notify("Customer doesn't want that!");
            return;
        }
    } else if app.board.wrapped && !cust.sandwich_done {
        if app.board.burnt {
            app.notify("Burnt! Trash it.");
            return;
        }
        if let Some(bad) = cust
            .excluded
            .iter()
            .copied()
            .find(|e| app.board.ingredients.contains(e))
        {
            cust.patience -= 5.0;
            app.board = BoardState::default();
            app.notify(format!("Rejected! No {}", bad.short_label()));
            return;
        }
        cust.sandwich_done = true;
        cust.toasted_bonus = app.board.toasted;
        app.board = BoardState::default();
        app.spawn_float(x, y - 30.0, "OK!", GREEN);
    } else {
        app.notify("Prepare order first!");
        return;
    }

    // Check if complete
    let all_sides = cust.wanted_sides.iter().all(|s| cust.sides_done.contains(s));
    if cust.sandwich_done && all_sides {
        let mut total = app.save.sandwich_price();
        if cust.toasted_bonus {
            total += 2;
        }
        for s in &cust.wanted_sides {
            total += s.price();
        }
        if cust.is_beggar {
            cust.waiting_pay = true;
            cust.pending_price = total;
            cust.patience = 10.0;
            cust.max_patience = 10.0;
            app.notify("Tap beggar to pay!");
        } else {
            let cid = app.next_id;
            app.next_id += 1;
            app.coins.push(CoinDrop { id: cid, x, y: 392.0, amount: total });
            app.served_today += 1;
            app.customers[slot_idx] = None;
            app.spawn_burst(x, y, GOLD, 12);
            app.spawn_float(x, y - 40.0, format!("+${}", total), GOLD);
        }
    }
}
