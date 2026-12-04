use std::collections::HashMap;

use shared::{
    physics::{Vec2, MAP_H, MAP_W},
    protocol::{Enemy, Fruit, Player, Shot, State},
    skills::{Branch, SkillId, ADVANCED_WILL},
};
use wasm_bindgen::JsCast;
use web_sys::{
    CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlElement, HtmlImageElement,
};

use crate::{assets::Assets, set_text};

const WORLD_TILE: f64 = 32.0;
const VIEW_W: f64 = 640.0;
const VIEW_H: f64 = 400.0;
const SHOT_DURATION_MS: f64 = 180.0;

#[derive(Clone)]
pub struct ActiveShot {
    pub shot: Shot,
    pub elapsed_ms: f64,
}

pub fn draw_lobby_background(
    ctx: &CanvasRenderingContext2d,
    canvas: &HtmlCanvasElement,
    assets: &Assets,
) {
    let width = canvas.width() as f64;
    let height = canvas.height() as f64;
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
    ctx.set_fill_style_str("#101923");
    ctx.fill_rect(0.0, 0.0, width, height);
    let zoom = (width / VIEW_W).min(height / VIEW_H);
    let visible_w = width / zoom;
    let visible_h = height / zoom;
    let camera_x = (MAP_W as f64 - visible_w).max(0.0) / 2.0;
    let camera_y = (MAP_H as f64 - visible_h).max(0.0) / 2.0;
    let offset_x = ((width - visible_w * zoom) / 2.0) - camera_x * zoom;
    let offset_y = ((height - visible_h * zoom) / 2.0) - camera_y * zoom;
    ctx.set_transform(zoom, 0.0, 0.0, zoom, offset_x, offset_y)
        .ok();
    draw_map(ctx, assets.map(1));
    draw_map_props(ctx, assets, 1);
    draw_scaled(ctx, assets.ship(), 620.0, 440.0, 360.0, 160.0);
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
}

pub fn draw(
    ctx: &CanvasRenderingContext2d,
    canvas: &HtmlCanvasElement,
    state: &State,
    local_id: Option<u32>,
    assets: &Assets,
    previous_players: &HashMap<u32, Vec2>,
    previous_enemies: &HashMap<u32, Vec2>,
    animation_tick: u32,
    active_shots: &[ActiveShot],
) {
    let width = canvas.width() as f64;
    let height = canvas.height() as f64;
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
    ctx.set_fill_style_str("#101923");
    ctx.fill_rect(0.0, 0.0, width, height);

    let zoom = (width / VIEW_W).min(height / VIEW_H);
    let visible_w = width / zoom;
    let visible_h = height / zoom;
    let center = state
        .players
        .iter()
        .find(|player| Some(player.id) == local_id)
        .or_else(|| state.players.first())
        .map(|player| (player.pos.x as f64, player.pos.y as f64))
        .unwrap_or((MAP_W as f64 / 2.0, MAP_H as f64 / 2.0));
    let camera_x = (center.0 - visible_w / 2.0).clamp(0.0, (MAP_W as f64 - visible_w).max(0.0));
    let camera_y = (center.1 - visible_h / 2.0).clamp(0.0, (MAP_H as f64 - visible_h).max(0.0));
    let offset_x = ((width - visible_w * zoom) / 2.0) - camera_x * zoom;
    let offset_y = ((height - visible_h * zoom) / 2.0) - camera_y * zoom;
    ctx.set_transform(zoom, 0.0, 0.0, zoom, offset_x, offset_y)
        .ok();

    let tileset = assets.map(state.stage);
    draw_map(ctx, tileset);
    draw_map_props(ctx, assets, state.stage);

    // The ship is a fixed stage prop in the protocol's chest area.
    draw_scaled(ctx, assets.ship(), 620.0, 440.0, 360.0, 160.0);
    for chest in &state.chests {
        draw_scaled(
            ctx,
            assets.chest_closed(),
            chest.pos.x as f64 - 16.0,
            chest.pos.y as f64 - 16.0,
            32.0,
            32.0,
        );
    }

    for enemy in &state.enemies {
        draw_enemy(
            ctx,
            enemy,
            state.stage,
            assets,
            previous_enemies.get(&enemy.id).copied(),
            animation_tick,
        );
    }
    for player in &state.players {
        draw_player(
            ctx,
            player,
            Some(player.id) == local_id,
            assets,
            previous_players.get(&player.id).copied(),
            animation_tick,
        );
    }

    for active in active_shots {
        draw_shot(ctx, active, assets);
    }

    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
}

pub fn draw_hud(
    document: &Document,
    state: &State,
    local_id: Option<u32>,
    assets: &Assets,
    choice_pending: bool,
) {
    set_text(document, "stage", &format!("STAGE {:02}", state.stage));
    set_text(
        document,
        "time",
        &format!("{:02}s", state.stage_time_left.max(0.0).ceil() as u32),
    );
    if let Some(player) = state
        .players
        .iter()
        .find(|player| Some(player.id) == local_id)
    {
        set_text(
            document,
            "health",
            &format!("{}%", player.hp.clamp(0.0, 100.0).round() as u32),
        );
        set_text(
            document,
            "power",
            &player.power.map(fruit_name).unwrap_or("Chưa có năng lực"),
        );
        set_text(document, "fruit-count", &player.plain_fruit.to_string());
        set_text(document, "player-name", &player.name);
        set_text(
            document,
            "player-level",
            &format!("CẤP {:02}", player.level),
        );
        set_text(
            document,
            "xp-label",
            &format!("XP {}/{}", player.xp, player.xp_next),
        );
        if let Some(fill) = document
            .get_element_by_id("xp-fill")
            .and_then(|element| element.dyn_into::<HtmlElement>().ok())
        {
            let progress = if player.xp_next == 0 {
                0.0
            } else {
                (player.xp as f64 / player.xp_next as f64 * 100.0).clamp(0.0, 100.0)
            };
            let _ = fill.style().set_property("width", &format!("{progress}%"));
        }
        set_image_source(
            document,
            "power-icon",
            player.power.map(|fruit| assets.fruit(fruit)),
        );
        set_image_source(document, "fruit-icon", Some(assets.plain_fruit()));
        if let Some(fill) = document
            .get_element_by_id("health-fill")
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = fill
                .style()
                .set_property("width", &format!("{}%", player.hp.clamp(0.0, 100.0)));
        }
        update_skill_offers(document, player, assets, choice_pending);
        update_skill_slots(document, player, assets);
        update_skill_tree(document, player, assets);
    } else {
        set_text(document, "health", "—");
        set_text(document, "power", "Đang chờ người chơi…");
        set_text(document, "fruit-count", "0");
        set_text(document, "player-name", "Đang chờ");
        set_text(document, "player-level", "CẤP 01");
        set_text(document, "xp-label", "XP 0/5");
        set_inner_html(document, "skill-slots", "");
        set_inner_html(
            document,
            "skill-tree-content",
            "Chưa có dữ liệu người chơi.",
        );
        set_element_display(document, "skill-offers", "none");
        set_image_source(document, "power-icon", None);
        set_image_source(document, "fruit-icon", Some(assets.plain_fruit()));
    }
}

fn update_skill_offers(
    document: &Document,
    player: &Player,
    assets: &Assets,
    choice_pending: bool,
) {
    if player.offer.is_empty() {
        set_element_display(document, "skill-offers", "none");
        return;
    }
    set_element_display(document, "skill-offers", "grid");
    set_text(
        document,
        "offer-status",
        if choice_pending {
            "Đang gửi lựa chọn…"
        } else {
            "Chọn 1 kỹ năng · phím 1 / 2 / 3"
        },
    );
    for (index, id) in ["offer-1", "offer-2", "offer-3"].into_iter().enumerate() {
        let Some(skill) = player.offer.get(index).copied() else {
            set_element_display(document, id, "none");
            continue;
        };
        set_element_display(document, id, "flex");
        if let Some(button) = document
            .get_element_by_id(id)
            .and_then(|element| element.dyn_into::<HtmlElement>().ok())
        {
            let _ = button.set_attribute(
                "aria-disabled",
                if choice_pending { "true" } else { "false" },
            );
            if choice_pending {
                let _ = button.set_attribute("disabled", "");
            } else {
                let _ = button.remove_attribute("disabled");
            }
        }
        set_text(
            document,
            &format!("offer-{index}-title"),
            skill_name(skill, player.power),
        );
        set_text(
            document,
            &format!("offer-{index}-description"),
            skill_description(skill, player.power),
        );
        set_image_source(
            document,
            &format!("offer-{index}-icon"),
            assets.skill_icon(skill, player.power),
        );
    }
}

fn update_skill_slots(document: &Document, player: &Player, assets: &Assets) {
    let mut html = String::new();
    for (skill, level) in &player.skills {
        if skill.branch() == Branch::Fruit && player.power.is_none() {
            continue;
        }
        let icon = assets
            .skill_icon(*skill, player.power)
            .map(|image| format!("<img src=\"{}\" alt=\"\">", image.src()))
            .unwrap_or_default();
        html.push_str(&format!(
            "<div class=\"skill-slot\" title=\"{} — cấp {}\">{}<span>{}</span><b>{}</b></div>",
            skill_name(*skill, player.power),
            level,
            icon,
            skill_short_name(*skill),
            level
        ));
    }
    if html.is_empty() {
        html.push_str("<div class=\"skill-slot-empty\">Chưa học kỹ năng</div>");
    }
    set_inner_html(document, "skill-slots", &html);
}

fn update_skill_tree(document: &Document, player: &Player, assets: &Assets) {
    let mut html = String::new();
    html.push_str(&render_branch(
        "Ý CHÍ",
        &[SkillId::Observation, SkillId::Armament, SkillId::Conqueror],
        player,
        assets,
    ));
    html.push_str(&render_branch("KIẾM", &[SkillId::Sword], player, assets));
    html.push_str(&render_branch("SÚNG", &[SkillId::Gun], player, assets));
    if let Some(fruit) = player.power {
        let kind = match fruit.kind() {
            shared::skills::FruitKind::Transformation => "Biến hình",
            shared::skills::FruitKind::Element => "Tự nhiên",
            shared::skills::FruitKind::Superhuman => "Siêu nhân",
        };
        let tier = match fruit.tier() {
            shared::skills::FruitTier::Common => "Thường",
            shared::skills::FruitTier::Rare => "Hiếm",
            shared::skills::FruitTier::Mythic => "Huyền thoại",
        };
        html.push_str(&format!(
            "<section class=\"skill-branch fruit-branch\"><h3>TRÁI {} <small>{kind} · {tier}</small></h3>{}</section>",
            fruit_name(fruit),
            render_branch_nodes(
                &[SkillId::FruitStrike, SkillId::FruitBurst, SkillId::FruitBody],
                player,
                assets,
            )
        ));
        set_text(document, "fruit-meta", &format!("{} · {}", kind, tier));
    } else {
        set_text(document, "fruit-meta", "Chưa có trái năng lực");
    }
    set_inner_html(document, "skill-tree-content", &html);
}

fn render_branch(title: &str, skills: &[SkillId], player: &Player, assets: &Assets) -> String {
    format!(
        "<section class=\"skill-branch\"><h3>{title}</h3>{}</section>",
        render_branch_nodes(skills, player, assets)
    )
}

fn render_branch_nodes(skills: &[SkillId], player: &Player, assets: &Assets) -> String {
    let mut html = String::new();
    for skill in skills {
        let level = player.skills.get(skill).copied().unwrap_or(0);
        let max = skill.max_level();
        let icon = assets
            .skill_icon(*skill, player.power)
            .map(|image| format!("<img src=\"{}\" alt=\"\">", image.src()))
            .unwrap_or_default();
        let mut segments = String::new();
        for index in 1..=max {
            let filled = if level >= index { " filled" } else { "" };
            let advanced = if skill.branch() == Branch::Will && index >= ADVANCED_WILL {
                " advanced"
            } else {
                ""
            };
            segments.push_str(&format!("<i class=\"skill-pip{filled}{advanced}\"></i>"));
        }
        html.push_str(&format!(
            "<div class=\"skill-node\">{icon}<div class=\"skill-node-copy\"><b>{}</b><small>{}</small><div class=\"skill-pips\">{segments}</div></div><strong>{level}/{max}</strong></div>",
            skill_name(*skill, player.power),
            skill_description(*skill, player.power)
        ));
    }
    html
}

fn skill_name(skill: SkillId, fruit: Option<Fruit>) -> &'static str {
    match skill {
        SkillId::Observation => "Mắt Hải Đồ",
        SkillId::Armament => "Thép Ý Chí",
        SkillId::Conqueror => "Lệnh Vang Bốn Bể",
        SkillId::Sword => "Trảm Triều",
        SkillId::Gun => "Hỏa Tuyến",
        SkillId::FruitStrike => match fruit {
            Some(Fruit::Whirlwind) => "Liêm Phong",
            Some(Fruit::Boulder) => "Chấn Sơn",
            Some(Fruit::Ember) => "Hỏa Thương",
            Some(Fruit::DeepThunder) => "Lôi Kích",
            None => "Đòn Trái",
        },
        SkillId::FruitBurst => match fruit {
            Some(Fruit::Whirlwind) => "Mắt Bão",
            Some(Fruit::Boulder) => "Núi Sụp",
            Some(Fruit::Ember) => "Bão Tàn Tro",
            Some(Fruit::DeepThunder) => "Vực Lôi",
            None => "Bùng Nổ",
        },
        SkillId::FruitBody => match fruit {
            Some(Fruit::Whirlwind) => "Thân Phong",
            Some(Fruit::Boulder) => "Thạch Cốt",
            Some(Fruit::Ember) => "Lõi Than",
            Some(Fruit::DeepThunder) => "Giáp Điện",
            None => "Thân Trái",
        },
    }
}

fn skill_short_name(skill: SkillId) -> &'static str {
    match skill {
        SkillId::Observation => "QUAN SÁT",
        SkillId::Armament => "VŨ TRANG",
        SkillId::Conqueror => "BÁ VƯƠNG",
        SkillId::Sword => "KIẾM",
        SkillId::Gun => "SÚNG",
        SkillId::FruitStrike => "ĐÒN MẠNH",
        SkillId::FruitBurst => "BÙNG NỔ",
        SkillId::FruitBody => "THÂN THỂ",
    }
}

fn skill_description(skill: SkillId, fruit: Option<Fruit>) -> &'static str {
    match skill {
        SkillId::Observation => "Mỗi cấp giảm 5% sát thương nhận; cấp 5+ tăng tốc chạy 15%.",
        SkillId::Armament => "Mỗi cấp tăng 10% sát thương; cấp 5+ đòn thường lan rộng.",
        SkillId::Conqueror => "Nổ quanh người mỗi 6 giây; cấp 5+ đẩy lùi quái.",
        SkillId::Sword => "Chém lan tầm gần, hồi chiêu 1,5 giây.",
        SkillId::Gun => "Bắn một mục tiêu tầm xa, hồi chiêu 1,2 giây.",
        SkillId::FruitStrike => "Đòn mạnh của trái, hồi chiêu 2 giây.",
        SkillId::FruitBurst => "Nổ quanh người theo trái, hồi chiêu 5 giây.",
        SkillId::FruitBody => match fruit {
            Some(Fruit::Whirlwind) => "Nội tại: tăng tốc chạy.",
            Some(Fruit::Boulder) => "Nội tại: giảm sát thương nhận.",
            Some(Fruit::Ember | Fruit::DeepThunder) => "Nội tại: tăng sát thương gây ra.",
            None => "Nội tại thay đổi theo loại trái.",
        },
    }
}

fn set_inner_html(document: &Document, id: &str, html: &str) {
    if let Some(element) = document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<HtmlElement>().ok())
    {
        if element.inner_html() != html {
            element.set_inner_html(html);
        }
    }
}

fn set_element_display(document: &Document, id: &str, value: &str) {
    if let Some(element) = document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<HtmlElement>().ok())
    {
        let _ = element.style().set_property("display", value);
    }
}

fn draw_map(ctx: &CanvasRenderingContext2d, tileset: &HtmlImageElement) {
    let columns = (MAP_W as f64 / WORLD_TILE).ceil() as u32;
    let rows = (MAP_H as f64 / WORLD_TILE).ceil() as u32;
    for row in 0..rows {
        for column in 0..columns {
            draw_tile(
                ctx,
                tileset,
                0,
                0,
                column as f64 * WORLD_TILE,
                row as f64 * WORLD_TILE,
            );
        }
    }

    draw_island(ctx, tileset, 192.0, 192.0, 10, 7);
    draw_island(ctx, tileset, 896.0, 672.0, 12, 8);
    draw_island(ctx, tileset, 640.0, 256.0, 5, 4);
    draw_dirt_path(ctx, tileset, 320.0, 288.0);
    draw_dirt_path(ctx, tileset, 1024.0, 768.0);
}

fn draw_dirt_path(ctx: &CanvasRenderingContext2d, tileset: &HtmlImageElement, x: f64, y: f64) {
    for row in 0..3 {
        for column in 0..3 {
            draw_tile(
                ctx,
                tileset,
                3 + column,
                6 + row,
                x + column as f64 * WORLD_TILE,
                y + row as f64 * WORLD_TILE,
            );
        }
    }
}

fn draw_map_props(ctx: &CanvasRenderingContext2d, assets: &Assets, stage: u32) {
    let props = assets.map_props(stage);
    let placements = [
        (&props.tree, 232.0, 238.0, 72.0, 72.0),
        (&props.tree, 420.0, 250.0, 72.0, 72.0),
        (&props.tree, 270.0, 365.0, 72.0, 72.0),
        (&props.tall_grass, 335.0, 250.0, 36.0, 36.0),
        (&props.tall_grass, 465.0, 335.0, 36.0, 36.0),
        (&props.rock, 360.0, 385.0, 32.0, 32.0),
        (&props.rock, 470.0, 280.0, 32.0, 32.0),
        (&props.bush, 215.0, 335.0, 36.0, 36.0),
        (&props.bush, 410.0, 365.0, 36.0, 36.0),
        (&props.flower, 325.0, 335.0, 24.0, 24.0),
        (&props.flower, 380.0, 260.0, 24.0, 24.0),
        (&props.tree, 928.0, 700.0, 72.0, 72.0),
        (&props.tree, 1180.0, 840.0, 72.0, 72.0),
        (&props.tall_grass, 1010.0, 860.0, 36.0, 36.0),
        (&props.rock, 1230.0, 730.0, 32.0, 32.0),
        (&props.bush, 1090.0, 715.0, 36.0, 36.0),
        (&props.flower, 1160.0, 755.0, 24.0, 24.0),
        (&props.tree, 655.0, 270.0, 64.0, 64.0),
        (&props.tall_grass, 730.0, 290.0, 32.0, 32.0),
        (&props.rock, 685.0, 355.0, 30.0, 30.0),
        (&props.bush, 750.0, 355.0, 32.0, 32.0),
        (&props.flower, 710.0, 270.0, 20.0, 20.0),
    ];
    for (image, center_x, center_y, width, height) in placements {
        if image.natural_width() > 0 {
            draw_scaled(
                ctx,
                image,
                center_x - width / 2.0,
                center_y - height / 2.0,
                width,
                height,
            );
        }
    }
}

fn draw_island(
    ctx: &CanvasRenderingContext2d,
    tileset: &HtmlImageElement,
    x: f64,
    y: f64,
    columns: u32,
    rows: u32,
) {
    for row in 0..rows {
        for column in 0..columns {
            let left = column == 0;
            let right = column + 1 == columns;
            let top = row == 0;
            let bottom = row + 1 == rows;
            let dest_x = x + column as f64 * WORLD_TILE;
            let dest_y = y + row as f64 * WORLD_TILE;

            if top || bottom || left || right {
                // The atlas's 3x3 coast block is at columns 3..5, rows 3..5.
                let source_column = if left {
                    3
                } else if right {
                    5
                } else {
                    4
                };
                let source_row = if top {
                    3
                } else if bottom {
                    5
                } else {
                    4
                };
                draw_tile(ctx, tileset, source_column, source_row, dest_x, dest_y);
            } else if column == 1 || row == 1 || column + 2 == columns || row + 2 == rows {
                draw_tile(ctx, tileset, 2, 0, dest_x, dest_y);
            } else {
                draw_tile(ctx, tileset, 1, 0, dest_x, dest_y);
            }
        }
    }
}

fn draw_tile(
    ctx: &CanvasRenderingContext2d,
    tileset: &HtmlImageElement,
    column: u32,
    row: u32,
    x: f64,
    y: f64,
) {
    let columns = 10.0;
    let rows = 9.0;
    let source_w = tileset.natural_width() as f64 / columns;
    let source_h = tileset.natural_height() as f64 / rows;
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        tileset,
        column as f64 * source_w,
        row as f64 * source_h,
        source_w,
        source_h,
        x,
        y,
        WORLD_TILE,
        WORLD_TILE,
    );
}

fn draw_player(
    ctx: &CanvasRenderingContext2d,
    player: &Player,
    local: bool,
    assets: &Assets,
    previous: Option<Vec2>,
    animation_tick: u32,
) {
    let moving = previous.is_some_and(|previous| player.pos.dist(previous) > 0.1);
    let row = player_row(player.pos, previous);
    let column = walk_frame(animation_tick, moving, 1, [0, 1, 2, 1]);
    draw_sheet_frame(
        ctx,
        assets.player(player.gender),
        column,
        row,
        3,
        4,
        player.pos.x as f64 - 16.0,
        player.pos.y as f64 - 28.0,
        48.0,
        54.0,
    );
    draw_label(
        ctx,
        &player.name,
        player.pos.x as f64,
        player.pos.y as f64 - 44.0,
        if local { "#fff2b7" } else { "#ffffff" },
    );
}

fn draw_enemy(
    ctx: &CanvasRenderingContext2d,
    enemy: &Enemy,
    stage: u32,
    assets: &Assets,
    previous: Option<Vec2>,
    animation_tick: u32,
) {
    let x = enemy.pos.x as f64;
    let y = enemy.pos.y as f64;
    if let Some(power) = enemy.boss {
        let (image, (width, height)) = assets.boss(power);
        draw_scaled(
            ctx,
            image,
            x - width as f64 / 2.0,
            y - height as f64 / 2.0,
            width as f64,
            height as f64,
        );
        let max_hp = 300.0 * (1.0 + 0.5 * stage.saturating_sub(1) as f32);
        draw_bar(
            ctx,
            x - 28.0,
            y - height as f64 / 2.0 - 7.0,
            72.0,
            5.0,
            enemy.hp,
            max_hp,
        );
        return;
    }

    let (image, index) = assets.enemy(enemy.id);
    let moving = previous.is_some_and(|previous| enemy.pos.dist(previous) > 0.1);
    let row = enemy_row(enemy.pos, previous, index < 2);
    let (columns, rows, standing, walking, dest_w, dest_h) = if index < 2 {
        (4, 4, 0, [0, 1, 2, 3], 48.0, 48.0)
    } else {
        (3, 4, 1, [0, 1, 2, 1], 48.0, 54.0)
    };
    let column = walk_frame(animation_tick, moving, standing, walking);
    draw_sheet_frame(
        ctx,
        image,
        column,
        row,
        columns,
        rows,
        x - dest_w / 2.0,
        y - dest_h / 2.0,
        dest_w,
        dest_h,
    );
}

fn player_row(position: Vec2, previous: Option<Vec2>) -> u32 {
    direction_row(position, previous, (0, 1, 2, 3))
}

fn enemy_row(position: Vec2, previous: Option<Vec2>, compact_sheet: bool) -> u32 {
    let rows = if compact_sheet {
        (3, 2, 0, 1)
    } else {
        (0, 1, 2, 3)
    };
    direction_row(position, previous, rows)
}

fn direction_row(position: Vec2, previous: Option<Vec2>, rows: (u32, u32, u32, u32)) -> u32 {
    let Some(previous) = previous else {
        return rows.2;
    };
    let dx = position.x - previous.x;
    let dy = position.y - previous.y;
    if dx.abs() > dy.abs() {
        if dx >= 0.0 {
            rows.1
        } else {
            rows.3
        }
    } else if dy < 0.0 {
        rows.0
    } else {
        rows.2
    }
}

fn walk_frame(tick: u32, moving: bool, standing: u32, walking: [u32; 4]) -> u32 {
    if moving {
        walking[((tick / 4) % walking.len() as u32) as usize]
    } else {
        standing
    }
}

fn draw_sheet_frame(
    ctx: &CanvasRenderingContext2d,
    image: &HtmlImageElement,
    column: u32,
    row: u32,
    columns: u32,
    rows: u32,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    let source_w = image.natural_width() as f64 / columns as f64;
    let source_h = image.natural_height() as f64 / rows as f64;
    let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        image,
        column as f64 * source_w,
        row as f64 * source_h,
        source_w,
        source_h,
        x,
        y,
        width,
        height,
    );
}

fn draw_shot(ctx: &CanvasRenderingContext2d, active: &ActiveShot, assets: &Assets) {
    if let Some(image) = assets.shot_effect(&active.shot) {
        if image.natural_width() > 0 && image.natural_height() > 0 {
            draw_asset_shot(ctx, active, image);
            return;
        }
    }
    draw_fallback_shot(ctx, active);
}

fn draw_asset_shot(ctx: &CanvasRenderingContext2d, active: &ActiveShot, image: &HtmlImageElement) {
    let progress = (active.elapsed_ms / SHOT_DURATION_MS).clamp(0.0, 1.0);
    let shot = &active.shot;
    let x = shot.from.x as f64 + (shot.to.x - shot.from.x) as f64 * progress;
    let y = shot.from.y as f64 + (shot.to.y - shot.from.y) as f64 * progress;
    let sprite_sheet = image.natural_width() >= 128 && image.natural_height() >= 32;
    let (dest_w, dest_h) = match shot.skill {
        Some(SkillId::Conqueror) => (84.0, 84.0),
        Some(SkillId::FruitBurst) => {
            let diameter = (shot.splash as f64 * 2.0).clamp(44.0, 128.0);
            (diameter, diameter)
        }
        Some(SkillId::Sword | SkillId::FruitStrike) => (44.0, 56.0),
        Some(SkillId::Gun) => (34.0, 48.0),
        _ => (24.0, 32.0),
    };
    ctx.set_global_alpha(if progress < 0.82 {
        1.0 - progress * 0.4
    } else {
        (1.0 - (progress - 0.82) / 0.18).clamp(0.0, 1.0)
    });
    if progress < 0.82 {
        ctx.set_stroke_style_str(effect_color(shot.power));
        ctx.set_line_width(3.0);
        ctx.begin_path();
        ctx.move_to(shot.from.x as f64, shot.from.y as f64);
        ctx.line_to(x, y);
        ctx.stroke();
    }
    if sprite_sheet {
        let frame = ((progress * 4.0).floor() as u32).min(3);
        let frame_w = image.natural_width() as f64 / 4.0;
        let frame_h = image.natural_height() as f64;
        let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            image,
            frame as f64 * frame_w,
            0.0,
            frame_w,
            frame_h,
            x - dest_w / 2.0,
            y - dest_h / 2.0,
            dest_w,
            dest_h,
        );
    } else {
        draw_scaled(
            ctx,
            image,
            x - dest_w / 2.0,
            y - dest_h / 2.0,
            dest_w,
            dest_h,
        );
    }
    if progress >= 0.82 && shot.splash > 0.0 {
        let burst = ((progress - 0.82) / 0.18).clamp(0.0, 1.0);
        ctx.set_global_alpha(1.0 - burst);
        ctx.set_stroke_style_str(effect_color(shot.power));
        ctx.set_line_width(4.0 * (1.0 - burst) + 1.0);
        ctx.begin_path();
        let _ = ctx.arc(
            shot.to.x as f64,
            shot.to.y as f64,
            (shot.splash as f64).max(dest_w / 2.0) * burst,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.stroke();
    }
    ctx.set_global_alpha(1.0);
}

fn effect_color(power: Option<Fruit>) -> &'static str {
    match power {
        None => "#fff3b0",
        Some(Fruit::Whirlwind) => "#8fffc1",
        Some(Fruit::Boulder) => "#d1ad79",
        Some(Fruit::Ember) => "#ff784d",
        Some(Fruit::DeepThunder) => "#d8a5ff",
    }
}

fn draw_fallback_shot(ctx: &CanvasRenderingContext2d, active: &ActiveShot) {
    let progress = (active.elapsed_ms / SHOT_DURATION_MS).clamp(0.0, 1.0);
    let shot = &active.shot;
    let x = shot.from.x as f64 + (shot.to.x - shot.from.x) as f64 * progress;
    let y = shot.from.y as f64 + (shot.to.y - shot.from.y) as f64 * progress;
    let (color, size) = match shot.power {
        None => ("#fff3b0", 7.0),
        Some(Fruit::Whirlwind) => ("#8fffc1", 13.0),
        Some(Fruit::Boulder) => ("#d1ad79", 17.0),
        Some(Fruit::Ember) => ("#ff784d", 14.0),
        Some(Fruit::DeepThunder) => ("#d8a5ff", 16.0),
    };
    if progress < 0.82 {
        ctx.set_global_alpha(1.0 - progress * 0.45);
        ctx.set_fill_style_str(color);
        ctx.set_stroke_style_str(color);
        let radius = size * (0.7 + progress * 0.3);
        match shot.power {
            None => {
                ctx.begin_path();
                let _ = ctx.arc(x, y, radius, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
            Some(Fruit::Whirlwind) => {
                ctx.set_line_width(4.0);
                ctx.begin_path();
                let _ = ctx.arc(x, y, radius, -0.8, 2.4);
                ctx.stroke();
                ctx.begin_path();
                let _ = ctx.arc(x + 3.0, y - 2.0, radius * 0.55, 1.4, 4.8);
                ctx.stroke();
            }
            Some(Fruit::Boulder) => {
                ctx.begin_path();
                ctx.move_to(x - radius, y - radius * 0.4);
                ctx.line_to(x - radius * 0.3, y - radius);
                ctx.line_to(x + radius * 0.8, y - radius * 0.6);
                ctx.line_to(x + radius, y + radius * 0.5);
                ctx.line_to(x + radius * 0.1, y + radius);
                ctx.line_to(x - radius * 0.8, y + radius * 0.4);
                ctx.close_path();
                ctx.fill();
            }
            Some(Fruit::Ember) => {
                ctx.begin_path();
                ctx.move_to(x, y - radius);
                ctx.line_to(x + radius * 0.65, y + radius * 0.65);
                ctx.line_to(x, y + radius * 0.35);
                ctx.line_to(x - radius * 0.7, y + radius * 0.7);
                ctx.close_path();
                ctx.fill();
            }
            Some(Fruit::DeepThunder) => {
                ctx.set_line_width(5.0);
                ctx.begin_path();
                ctx.move_to(x - radius * 0.35, y - radius);
                ctx.line_to(x + radius * 0.2, y - radius * 0.2);
                ctx.line_to(x - radius * 0.15, y);
                ctx.line_to(x + radius * 0.45, y + radius);
                ctx.stroke();
            }
        }
        ctx.set_global_alpha(1.0);
        ctx.set_line_width(3.0);
        ctx.begin_path();
        ctx.move_to(shot.from.x as f64, shot.from.y as f64);
        ctx.line_to(x, y);
        ctx.stroke();
    } else if shot.splash > 0.0 {
        let burst = ((progress - 0.82) / 0.18).clamp(0.0, 1.0);
        let radius = (shot.splash as f64).max(size * 1.5) * burst;
        ctx.set_global_alpha(1.0 - burst);
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(5.0 * (1.0 - burst) + 1.0);
        ctx.begin_path();
        let _ = ctx.arc(
            shot.to.x as f64,
            shot.to.y as f64,
            radius,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.stroke();
        ctx.set_global_alpha(1.0);
    } else {
        ctx.set_global_alpha(1.0 - (progress - 0.82) / 0.18);
        ctx.set_fill_style_str(color);
        ctx.fill_rect(
            shot.to.x as f64 - size / 2.0,
            shot.to.y as f64 - size / 2.0,
            size,
            size,
        );
        ctx.set_global_alpha(1.0);
    }
}

fn draw_scaled(
    ctx: &CanvasRenderingContext2d,
    image: &HtmlImageElement,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(image, x, y, width, height);
}

fn draw_bar(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, hp: f32, max: f32) {
    ctx.set_fill_style_str("#392a34");
    ctx.fill_rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0);
    ctx.set_fill_style_str("#6f3b46");
    ctx.fill_rect(x, y, w, h);
    ctx.set_fill_style_str("#f36b74");
    ctx.fill_rect(x, y, w * (hp.clamp(0.0, max) / max.max(1.0)) as f64, h);
}

fn draw_label(ctx: &CanvasRenderingContext2d, text: &str, x: f64, y: f64, color: &str) {
    ctx.set_font("bold 12px monospace");
    ctx.set_text_align("center");
    ctx.set_fill_style_str("#182029");
    let _ = ctx.fill_text(text, x + 1.0, y + 1.0);
    ctx.set_fill_style_str(color);
    let _ = ctx.fill_text(text, x, y);
}

fn set_image_source(document: &Document, id: &str, image: Option<&HtmlImageElement>) {
    if let (Some(element), Some(image)) = (document.get_element_by_id(id), image) {
        if let Ok(element) = element.dyn_into::<HtmlImageElement>() {
            if element.src() != image.src() {
                element.set_src(&image.src());
            }
            let _ = element.style().set_property("display", "inline-block");
        }
    } else if let Some(element) = document.get_element_by_id(id) {
        if let Ok(element) = element.dyn_into::<HtmlImageElement>() {
            let _ = element.style().set_property("display", "none");
        }
    }
}

fn fruit_name(fruit: Fruit) -> &'static str {
    match fruit {
        Fruit::Whirlwind => "Lốc Xoáy",
        Fruit::Boulder => "Đá Tảng",
        Fruit::Ember => "Than Hồng",
        Fruit::DeepThunder => "Sấm Ngầm",
    }
}
