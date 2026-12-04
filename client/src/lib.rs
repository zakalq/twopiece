mod assets;
mod audio;
mod input;
mod render;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use shared::{
    physics::Vec2,
    protocol::{ClientMsg, Enemy, Gender, Player, ServerMsg, State},
};
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};
use web_sys::{
    CanvasRenderingContext2d, Document, Event, HtmlCanvasElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, KeyboardEvent, WebSocket,
};

use assets::Assets;
use audio::{AudioBus, AudioSettings};

struct App {
    document: Document,
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    assets: Assets,
    audio: AudioBus,
    socket: Option<WebSocket>,
    closing_to_lobby: bool,
    local_id: Option<u32>,
    state: Option<State>,
    error: Option<String>,
    previous_players: HashMap<u32, Vec2>,
    previous_enemies: HashMap<u32, Vec2>,
    animation_tick: u32,
    active_shots: Vec<render::ActiveShot>,
    choice_pending: bool,
}

thread_local! {
    static APP: Rc<RefCell<Option<App>>> = Rc::new(RefCell::new(None));
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No browser window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No browser document"))?;
    let canvas = element::<HtmlCanvasElement>(&document, "game")?;
    let context = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("Canvas 2D is unavailable"))?
        .dyn_into::<CanvasRenderingContext2d>()?;
    fit_canvas_to_window(&canvas, &context);
    let assets = Assets::load(&document)?;
    let storage = window.local_storage().ok().flatten();
    let audio = AudioBus::new(&document, storage.as_ref())?;
    let settings = audio.settings();
    set_input_value(&document, "music-volume", &settings.music.to_string());
    set_input_value(&document, "effects-volume", &settings.effects.to_string());
    if let Ok(mute) = element::<HtmlInputElement>(&document, "mute") {
        mute.set_checked(settings.muted);
    }
    update_volume_labels(&document, settings);
    // Default to the host that served the page; the old hardcoded default may still be saved.
    let location = window.location();
    let scheme = if location.protocol()? == "https:" {
        "wss"
    } else {
        "ws"
    };
    let server = storage
        .as_ref()
        .and_then(|storage| storage.get_item("zakalq.server-url").ok().flatten())
        .filter(|saved| saved != "ws://127.0.0.1:8080/ws")
        .unwrap_or(format!("{scheme}://{}/ws", location.host()?));
    set_input_value(&document, "server", &server);

    APP.with(|app| {
        *app.borrow_mut() = Some(App {
            document: document.clone(),
            canvas: canvas.clone(),
            context: context.clone(),
            assets,
            audio,
            socket: None,
            closing_to_lobby: false,
            local_id: None,
            state: None,
            error: None,
            previous_players: HashMap::new(),
            previous_enemies: HashMap::new(),
            animation_tick: 0,
            active_shots: Vec::new(),
            choice_pending: false,
        });
    });

    bind_join(&document)?;
    bind_skill_choices(&document)?;
    bind_skill_tree(&document)?;
    bind_settings(&document)?;
    input::bind_keyboard();
    start_animation_loop();
    bind_canvas_resize(&canvas, &context);
    Ok(())
}

#[wasm_bindgen]
pub fn set_audio_asset(name: String) {
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.audio.set_asset(&name);
        }
    });
}

#[wasm_bindgen]
pub fn available_audio_assets() -> String {
    [
        ("menu", env!("ZAKALQ_AUDIO_MENU")),
        ("battle", env!("ZAKALQ_AUDIO_BATTLE")),
        ("attack", env!("ZAKALQ_AUDIO_ATTACK")),
        ("chest", env!("ZAKALQ_AUDIO_CHEST")),
        ("hurt", env!("ZAKALQ_AUDIO_HURT")),
        ("boss", env!("ZAKALQ_AUDIO_BOSS")),
    ]
    .into_iter()
    .filter_map(|(name, present)| (present == "1").then_some(name))
    .collect::<Vec<_>>()
    .join(",")
}

fn fit_canvas_to_window(canvas: &HtmlCanvasElement, context: &CanvasRenderingContext2d) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let scale = window.device_pixel_ratio();
    let width = window
        .inner_width()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(960.0);
    let height = window
        .inner_height()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(600.0);
    canvas.set_width((width * scale).round() as u32);
    canvas.set_height((height * scale).round() as u32);
    context.set_image_smoothing_enabled(false);
}

fn bind_canvas_resize(canvas: &HtmlCanvasElement, context: &CanvasRenderingContext2d) {
    let canvas = canvas.clone();
    let context = context.clone();
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| {
        fit_canvas_to_window(&canvas, &context);
        APP.with(|app| {
            if let Some(app) = app.borrow_mut().as_mut() {
                redraw(app);
            }
        });
    });
    if let Some(window) = web_sys::window() {
        let _ =
            window.add_event_listener_with_callback("resize", callback.as_ref().unchecked_ref());
    }
    callback.forget();
}

fn bind_join(document: &Document) -> Result<(), JsValue> {
    let button = element::<HtmlElement>(document, "join")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| {
        let result = connect_and_join();
        if let Err(error) = result {
            show_error(&js_error(error));
        }
    });
    button.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

fn bind_skill_choices(document: &Document) -> Result<(), JsValue> {
    for (index, id) in ["offer-1", "offer-2", "offer-3"].into_iter().enumerate() {
        let button = element::<HtmlElement>(document, id)?;
        let callback = Closure::<dyn FnMut(Event)>::new(move |_| choose_offer(index));
        button.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
        callback.forget();
    }

    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No browser window"))?;
    let callback = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|element| {
                matches!(element.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA")
            })
        {
            return;
        }
        let modal_open = web_sys::window()
            .and_then(|window| {
                let document = window.document()?;
                ["settings-panel", "skill-tree-panel"]
                    .into_iter()
                    .filter_map(|id| document.get_element_by_id(id))
                    .find(|panel| {
                        window
                            .get_computed_style(panel)
                            .ok()
                            .flatten()
                            .and_then(|style| style.get_property_value("display").ok())
                            .is_some_and(|display| display != "none")
                    })
                    .and_then(|panel| window.get_computed_style(&panel).ok().flatten())
            })
            .is_some();
        if modal_open {
            return;
        }
        let index = match event.key().as_str() {
            "1" => Some(0),
            "2" => Some(1),
            "3" => Some(2),
            _ => None,
        };
        if let Some(index) = index {
            let available = APP.with(|app| {
                app.borrow().as_ref().is_some_and(|app| {
                    !app.choice_pending
                        && app
                            .state
                            .as_ref()
                            .and_then(|state| {
                                state
                                    .players
                                    .iter()
                                    .find(|player| Some(player.id) == app.local_id)
                            })
                            .is_some_and(|player| player.offer.get(index).is_some())
                })
            });
            if available {
                event.prevent_default();
                choose_offer(index);
            }
        }
    });
    window.add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

fn bind_skill_tree(document: &Document) -> Result<(), JsValue> {
    let open = element::<HtmlElement>(document, "skill-tree-open")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| toggle_skill_tree());
    open.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();

    let close = element::<HtmlElement>(document, "skill-tree-close")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| set_skill_tree_open(false));
    close.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

fn choose_offer(index: usize) {
    let choice = APP.with(|app| {
        let app = app.borrow();
        let app = app.as_ref()?;
        if app.choice_pending {
            return None;
        }
        let player = app
            .state
            .as_ref()?
            .players
            .iter()
            .find(|player| Some(player.id) == app.local_id)?;
        let skill = *player.offer.get(index)?;
        let socket = app.socket.as_ref()?.clone();
        (socket.ready_state() == WebSocket::OPEN).then_some((socket, skill))
    });
    let Some((socket, skill)) = choice else {
        return;
    };
    let Ok(json) = serde_json::to_string(&ClientMsg::Choose { skill }) else {
        return;
    };
    let marked_pending = APP.with(|app| {
        let mut app = app.borrow_mut();
        let Some(app) = app.as_mut() else {
            return false;
        };
        if app.choice_pending {
            false
        } else {
            app.choice_pending = true;
            redraw(app);
            true
        }
    });
    if !marked_pending {
        return;
    }
    if let Err(error) = socket.send_with_str(&json) {
        APP.with(|app| {
            if let Some(app) = app.borrow_mut().as_mut() {
                app.choice_pending = false;
                redraw(app);
            }
        });
        show_error(&format!(
            "Không gửi được lựa chọn kỹ năng: {}",
            js_error(error)
        ));
    }
}

fn toggle_skill_tree() {
    let open = web_sys::window()
        .and_then(|window| {
            let document = window.document()?;
            let element = document.get_element_by_id("skill-tree-panel")?;
            window.get_computed_style(&element).ok().flatten()
        })
        .and_then(|style| style.get_property_value("display").ok())
        .is_some_and(|display| display != "none");
    set_skill_tree_open(!open);
}

fn set_skill_tree_open(open: bool) {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        set_element_display(
            &document,
            "skill-tree-panel",
            if open { "grid" } else { "none" },
        );
        if open {
            if let Ok(button) = element::<HtmlElement>(&document, "skill-tree-close") {
                let _ = button.focus();
            }
        }
    }
}

fn bind_settings(document: &Document) -> Result<(), JsValue> {
    let open = element::<HtmlElement>(document, "settings-open")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| show_settings());
    open.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();

    let close = element::<HtmlElement>(document, "settings-close")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| close_settings());
    close.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();

    let leave = element::<HtmlElement>(document, "leave-game")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| {
        let Some(window) = web_sys::window() else {
            return;
        };
        if window
            .confirm_with_message("Thoát trận và trở về sảnh thủy thủ?")
            .unwrap_or(false)
        {
            leave_to_lobby();
        }
    });
    leave.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();

    for id in ["music-volume", "effects-volume", "mute"] {
        let input = element::<HtmlInputElement>(document, id)?;
        let callback = Closure::<dyn FnMut(Event)>::new(move |_| save_audio_settings());
        input.add_event_listener_with_callback("input", callback.as_ref().unchecked_ref())?;
        input.add_event_listener_with_callback("change", callback.as_ref().unchecked_ref())?;
        callback.forget();
    }
    let server = element::<HtmlInputElement>(document, "server")?;
    let callback = Closure::<dyn FnMut(Event)>::new(move |_| save_server_setting());
    server.add_event_listener_with_callback("change", callback.as_ref().unchecked_ref())?;
    callback.forget();

    let callback = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            let tree_open = web_sys::window()
                .and_then(|window| {
                    let document = window.document()?;
                    let panel = document.get_element_by_id("skill-tree-panel")?;
                    window.get_computed_style(&panel).ok().flatten()
                })
                .and_then(|style| style.get_property_value("display").ok())
                .is_some_and(|display| display != "none");
            if tree_open {
                set_skill_tree_open(false);
            } else {
                toggle_settings();
            }
        }
    });
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No browser window"))?;
    window.add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

fn toggle_settings() {
    let open = web_sys::window()
        .and_then(|window| {
            let document = window.document()?;
            let element = document.get_element_by_id("settings-panel")?;
            window.get_computed_style(&element).ok().flatten()
        })
        .and_then(|style| style.get_property_value("display").ok())
        .is_some_and(|display| display != "none");
    if open {
        close_settings();
    } else {
        show_settings();
    }
}

fn show_settings() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let in_game = APP.with(|app| {
        let mut app = app.borrow_mut();
        let Some(app) = app.as_mut() else {
            return false;
        };
        let in_game = app.state.is_some() && app.local_id.is_some();
        if !in_game {
            app.audio.start_menu();
        }
        in_game
    });
    if in_game {
        input::stop();
    }
    set_skill_tree_open(false);
    set_element_display(
        &document,
        "leave-game",
        if in_game { "block" } else { "none" },
    );
    set_element_display(&document, "settings-panel", "grid");
    if let Ok(server) = element::<HtmlInputElement>(&document, "server") {
        let _ = server.focus();
    }
}

fn close_settings() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    set_element_display(&document, "settings-panel", "none");
    let target = if APP.with(|app| app.borrow().as_ref().is_some_and(|app| app.state.is_some())) {
        "settings-open"
    } else {
        "join"
    };
    if let Ok(element) = element::<HtmlElement>(&document, target) {
        let _ = element.focus();
    }
}

fn save_audio_settings() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let music = element::<HtmlInputElement>(&document, "music-volume")
        .ok()
        .and_then(|input| input.value().parse::<f64>().ok())
        .unwrap_or(0.65);
    let effects = element::<HtmlInputElement>(&document, "effects-volume")
        .ok()
        .and_then(|input| input.value().parse::<f64>().ok())
        .unwrap_or(0.8);
    let muted = element::<HtmlInputElement>(&document, "mute").is_ok_and(|input| input.checked());
    let settings = AudioSettings {
        music,
        effects,
        muted,
    };
    update_volume_labels(&document, settings);
    let storage = web_sys::window().and_then(|window| window.local_storage().ok().flatten());
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.audio.save_settings(settings, storage.as_ref());
        }
    });
}

fn save_server_setting() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(server) = element::<HtmlInputElement>(&document, "server") else {
        return;
    };
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item("zakalq.server-url", &server.value());
    }
}

fn leave_to_lobby() {
    input::stop();
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let socket = APP.with(|app| {
        let mut app = app.borrow_mut();
        let app = app.as_mut()?;
        app.closing_to_lobby = true;
        app.local_id = None;
        app.state = None;
        app.previous_players.clear();
        app.previous_enemies.clear();
        app.active_shots.clear();
        app.choice_pending = false;
        app.audio.start_menu();
        app.error = None;
        Some(app.socket.clone())
    });
    show_lobby_panel(&document);
    set_element_display(&document, "settings-panel", "none");
    set_text(&document, "connection", "Đang thoát trận…");
    hide_error();
    if let Some(Some(socket)) = socket {
        if socket.ready_state() != WebSocket::CLOSED {
            if let Err(error) = socket.close() {
                show_error(&format!("Không thể rời phòng: {}", js_error(error)));
            }
        } else {
            finish_return_to_lobby();
        }
    } else {
        finish_return_to_lobby();
    }
}

fn finish_return_to_lobby() {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        show_lobby_panel(&document);
        set_text(&document, "connection", "Chưa kết nối");
    }
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.socket = None;
            app.closing_to_lobby = false;
        }
    });
}

fn hide_lobby_panel(document: &Document) {
    set_element_display(document, "join-panel", "none");
    set_element_display(document, "game-panel", "block");
}

fn show_lobby_panel(document: &Document) {
    set_element_display(document, "join-panel", "grid");
    set_element_display(document, "game-panel", "none");
}

fn set_element_display(document: &Document, id: &str, value: &str) {
    if let Some(element) = document
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<HtmlElement>().ok())
    {
        let _ = element.style().set_property("display", value);
    }
}

fn set_input_value(document: &Document, id: &str, value: &str) {
    if let Ok(input) = element::<HtmlInputElement>(document, id) {
        input.set_value(value);
    }
}

fn update_volume_labels(document: &Document, settings: AudioSettings) {
    set_text(
        document,
        "music-value",
        &format!("{}%", (settings.music * 100.0).round() as u32),
    );
    set_text(
        document,
        "effects-value",
        &format!("{}%", (settings.effects * 100.0).round() as u32),
    );
}

fn connect_and_join() -> Result<(), JsValue> {
    let (document, old_socket) = APP.with(|app| {
        let app = app.borrow();
        let app = app.as_ref().expect("app initialized");
        (app.document.clone(), app.socket.clone())
    });
    if let Some(socket) = old_socket {
        if socket.ready_state() != WebSocket::CLOSED {
            return Ok(());
        }
    }

    let name = element::<HtmlInputElement>(&document, "name")?
        .value()
        .trim()
        .to_owned();
    if name.is_empty() {
        show_error("Hãy nhập tên trước khi vào phòng.");
        return Ok(());
    }
    let gender = match element::<HtmlSelectElement>(&document, "gender")?
        .value()
        .as_str()
    {
        "Female" => Gender::Female,
        _ => Gender::Male,
    };
    let url = element::<HtmlInputElement>(&document, "server")?.value();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item("zakalq.server-url", &url);
    }
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.audio.start_menu();
        }
    });
    let socket = WebSocket::new(&url)?;

    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.socket = Some(socket.clone());
            app.error = None;
        }
    });
    hide_error();
    set_text(&document, "connection", "Kết nối…");

    let onopen = Closure::<dyn FnMut(Event)>::new(move |_| {
        let msg = shared::protocol::ClientMsg::Join {
            name: name.clone(),
            gender,
        };
        match serde_json::to_string(&msg) {
            Ok(json) => {
                let sent = APP.with(|app| {
                    app.borrow()
                        .as_ref()
                        .and_then(|app| app.socket.as_ref())
                        .map(|ws| ws.send_with_str(&json))
                });
                if let Some(Err(error)) = sent {
                    show_error(&format!("Không gửi được Join: {}", js_error(error)));
                } else {
                    input::send_current();
                }
            }
            Err(error) => show_error(&format!("Không tạo được Join: {error}")),
        }
    });
    socket.set_onopen(Some(onopen.as_ref().unchecked_ref()));
    onopen.forget();

    let onmessage = Closure::<dyn FnMut(_)>::new(move |event: web_sys::MessageEvent| {
        let Some(data) = event.data().as_string() else {
            show_error("Server gửi frame không phải JSON text.");
            return;
        };
        match serde_json::from_str::<ServerMsg>(&data) {
            Ok(ServerMsg::Welcome { id }) => APP.with(|app| {
                if let Some(app) = app.borrow_mut().as_mut() {
                    app.local_id = Some(id);
                    app.closing_to_lobby = false;
                    app.audio.start_battle();
                    set_text(&app.document, "connection", "Đã vào phòng");
                    hide_lobby_panel(&app.document);
                    set_element_display(&app.document, "settings-open", "inline-block");
                }
            }),
            Ok(ServerMsg::State(state)) => {
                let updated = APP.with(|app| {
                    if let Some(app) = app.borrow_mut().as_mut() {
                        let old_player = app.state.as_ref().and_then(|old| {
                            old.players
                                .iter()
                                .find(|player| Some(player.id) == app.local_id)
                        });
                        let old_hp = old_player.map(|player| player.hp);
                        let old_fruit = old_player.map(|player| player.plain_fruit);
                        let was_boss = app.state.as_ref().is_some_and(|old| {
                            old.enemies.iter().any(|enemy| enemy.boss.is_some())
                        });
                        let local_player = state
                            .players
                            .iter()
                            .find(|player| Some(player.id) == app.local_id);
                        let hurt = local_player
                            .zip(old_hp)
                            .is_some_and(|(player, hp)| player.hp < hp);
                        let chest = local_player
                            .zip(old_fruit)
                            .is_some_and(|(player, fruit)| player.plain_fruit > fruit);
                        let boss =
                            !was_boss && state.enemies.iter().any(|enemy| enemy.boss.is_some());
                        let attack = !state.shots.is_empty();
                        app.active_shots
                            .extend(state.shots.iter().cloned().map(|shot| render::ActiveShot {
                                shot,
                                elapsed_ms: 0.0,
                            }));
                        app.previous_players = app
                            .state
                            .as_ref()
                            .map(|old| positions_players(&old.players))
                            .unwrap_or_default();
                        app.previous_enemies = app
                            .state
                            .as_ref()
                            .map(|old| positions_enemies(&old.enemies))
                            .unwrap_or_default();
                        app.animation_tick = app.animation_tick.wrapping_add(1);
                        app.state = Some(state);
                        app.choice_pending = false;
                        app.error = None;
                        if attack {
                            app.audio.play_effect("attack");
                        }
                        if chest {
                            app.audio.play_effect("chest");
                        }
                        if hurt {
                            app.audio.play_effect("hurt");
                        }
                        if boss {
                            app.audio.play_effect("boss");
                        }
                        redraw(app);
                        true
                    } else {
                        false
                    }
                });
                if updated {
                    hide_error();
                }
            }
            Ok(ServerMsg::Error { message }) => show_error(&message),
            Err(error) => show_error(&format!("Không đọc được dữ liệu server: {error}")),
        }
    });
    socket.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();

    let onerror = Closure::<dyn FnMut(Event)>::new(move |_| {
        let expected = APP.with(|app| {
            app.borrow()
                .as_ref()
                .is_some_and(|app| app.closing_to_lobby)
        });
        if !expected {
            show_error("Mất kết nối tới server. Kiểm tra server rồi thử kết nối lại.");
        }
    });
    socket.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    onerror.forget();

    let onclose = Closure::<dyn FnMut(Event)>::new(move |_| {
        let manual = APP.with(|app| {
            if let Some(app) = app.borrow_mut().as_mut() {
                app.socket = None;
                app.local_id = None;
                if app.closing_to_lobby {
                    app.closing_to_lobby = false;
                    set_text(&app.document, "connection", "Chưa kết nối");
                    true
                } else {
                    set_text(&app.document, "connection", "Đã ngắt kết nối");
                    false
                }
            } else {
                false
            }
        });
        if manual {
            if let Some(document) = web_sys::window().and_then(|window| window.document()) {
                show_lobby_panel(&document);
            }
            hide_error();
        } else {
            show_error("Kết nối đã đóng. Tải lại trang để vào lại phòng.");
        }
    });
    socket.set_onclose(Some(onclose.as_ref().unchecked_ref()));
    onclose.forget();
    Ok(())
}

pub(crate) fn send_input(dir: shared::physics::Vec2) {
    let msg = shared::protocol::ClientMsg::Input { dir };
    let Ok(json) = serde_json::to_string(&msg) else {
        return;
    };
    let send_result = APP.with(|app| {
        let app = app.borrow();
        app.as_ref()
            .and_then(|app| app.socket.as_ref())
            .and_then(|socket| {
                if socket.ready_state() == WebSocket::OPEN {
                    Some(socket.send_with_str(&json))
                } else {
                    None
                }
            })
    });
    if let Some(Err(error)) = send_result {
        show_error(&format!("Không gửi được Input: {}", js_error(error)));
    }
}

fn redraw(app: &mut App) {
    if let Some(state) = app.state.as_ref() {
        render::draw(
            &app.context,
            &app.canvas,
            state,
            app.local_id,
            &app.assets,
            &app.previous_players,
            &app.previous_enemies,
            app.animation_tick,
            &app.active_shots,
        );
        render::draw_hud(
            &app.document,
            state,
            app.local_id,
            &app.assets,
            app.choice_pending,
        );
    } else {
        render::draw_lobby_background(&app.context, &app.canvas, &app.assets);
    }
}

fn start_animation_loop() {
    let callback = Closure::<dyn FnMut()>::new(|| {
        APP.with(|app| {
            if let Some(app) = app.borrow_mut().as_mut() {
                app.animation_tick = app.animation_tick.wrapping_add(1);
                for active in &mut app.active_shots {
                    active.elapsed_ms += 16.0;
                }
                app.active_shots.retain(|shot| shot.elapsed_ms < 180.0);
                redraw(app);
            }
        });
    });
    if let Some(window) = web_sys::window() {
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            16,
        );
    }
    callback.forget();
}

fn positions_players(players: &[Player]) -> HashMap<u32, Vec2> {
    players
        .iter()
        .map(|player| (player.id, player.pos))
        .collect()
}

fn positions_enemies(enemies: &[Enemy]) -> HashMap<u32, Vec2> {
    enemies.iter().map(|enemy| (enemy.id, enemy.pos)).collect()
}

fn show_error(message: &str) {
    APP.with(|app| {
        if let Some(app) = app.borrow_mut().as_mut() {
            app.error = Some(message.to_owned());
            if let Some(panel) = app.document.get_element_by_id("error") {
                panel.set_text_content(Some(message));
                let _ = panel.remove_attribute("hidden");
                if let Some(el) = panel.dyn_ref::<HtmlElement>() {
                    let _ = el.style().set_property("display", "block");
                }
            }
        }
    });
}

fn hide_error() {
    APP.with(|app| {
        if let Some(app) = app.borrow().as_ref() {
            if let Some(panel) = app.document.get_element_by_id("error") {
                if let Some(el) = panel.dyn_ref::<HtmlElement>() {
                    let _ = el.style().set_property("display", "none");
                }
            }
        }
    });
}

pub(crate) fn element<T: JsCast>(document: &Document, id: &str) -> Result<T, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("Missing element #{id}")))?
        .dyn_into::<T>()
        .map_err(|_| JsValue::from_str(&format!("Element #{id} has the wrong type")))
}

pub(crate) fn set_text(document: &Document, id: &str, value: &str) {
    if let Some(element) = document.get_element_by_id(id) {
        if element.text_content().as_deref() != Some(value) {
            element.set_text_content(Some(value));
        }
    }
}

fn js_error(error: JsValue) -> String {
    error
        .as_string()
        .unwrap_or_else(|| "lỗi trình duyệt".to_owned())
}
