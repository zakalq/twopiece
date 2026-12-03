use std::{cell::RefCell, collections::HashSet};

use shared::physics::Vec2;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{Element, Event, KeyboardEvent, Window};

use crate::send_input;

thread_local! {
    static KEYS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static LAST_DIR: RefCell<Vec2> = RefCell::new(Vec2::default());
}

pub fn bind_keyboard() {
    let Some(window) = web_sys::window() else {
        return;
    };
    bind_key_event(&window, "keydown", true);
    bind_key_event(&window, "keyup", false);

    let blur = Closure::<dyn FnMut(Event)>::new(move |_| {
        KEYS.with(|keys| keys.borrow_mut().clear());
        update_direction(Vec2::default());
    });
    let _ = window.add_event_listener_with_callback("blur", blur.as_ref().unchecked_ref());
    blur.forget();
}

fn bind_key_event(window: &Window, event_name: &str, pressed: bool) {
    let callback = Closure::<dyn FnMut(_)>::new(move |event: KeyboardEvent| {
        if should_ignore_gameplay_keys(&event) {
            return;
        }
        let key = event.key().to_ascii_lowercase();
        if !matches!(
            key.as_str(),
            "w" | "a" | "s" | "d" | "arrowup" | "arrowleft" | "arrowdown" | "arrowright"
        ) {
            return;
        }
        event.prevent_default();
        KEYS.with(|keys| {
            let mut keys = keys.borrow_mut();
            if pressed {
                keys.insert(key);
            } else {
                keys.remove(&key);
            }
            update_direction(direction(&keys));
        });
    });
    let _ = window.add_event_listener_with_callback(event_name, callback.as_ref().unchecked_ref());
    callback.forget();
}

fn direction(keys: &HashSet<String>) -> Vec2 {
    Vec2 {
        x: (keys.contains("d") || keys.contains("arrowright")) as u8 as f32
            - (keys.contains("a") || keys.contains("arrowleft")) as u8 as f32,
        y: (keys.contains("s") || keys.contains("arrowdown")) as u8 as f32
            - (keys.contains("w") || keys.contains("arrowup")) as u8 as f32,
    }
    .clamp_unit()
}

fn update_direction(next: Vec2) {
    LAST_DIR.with(|last| {
        let mut previous = last.borrow_mut();
        if *previous != next {
            *previous = next;
            send_input(next);
        }
    });
}

pub fn send_current() {
    LAST_DIR.with(|last| send_input(*last.borrow()));
}

pub fn stop() {
    KEYS.with(|keys| keys.borrow_mut().clear());
    LAST_DIR.with(|last| *last.borrow_mut() = Vec2::default());
    send_input(Vec2::default());
}

fn should_ignore_gameplay_keys(event: &KeyboardEvent) -> bool {
    if event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .is_some_and(|element| {
            matches!(element.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA")
        })
    {
        return true;
    }
    web_sys::window()
        .and_then(|window| {
            let document = window.document()?;
            let element = document.get_element_by_id("settings-panel")?;
            window.get_computed_style(&element).ok().flatten()
        })
        .and_then(|style| style.get_property_value("display").ok())
        .is_some_and(|display| display != "none")
}
