use std::collections::HashMap;

use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{Document, HtmlAudioElement, Storage};

#[derive(Clone, Copy)]
pub struct AudioSettings {
    pub music: f64,
    pub effects: f64,
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music: 0.65,
            effects: 0.8,
            muted: false,
        }
    }
}

pub struct AudioBus {
    sounds: HashMap<&'static str, HtmlAudioElement>,
    settings: AudioSettings,
    active_music: Option<&'static str>,
    music_paused: bool,
    unlocked: bool,
}

impl AudioBus {
    pub fn new(document: &Document, storage: Option<&Storage>) -> Result<Self, JsValue> {
        let settings = load_settings(storage);
        let mut sounds = HashMap::new();
        for name in ["menu", "battle", "attack", "chest", "hurt", "boss"] {
            let audio = document
                .create_element("audio")?
                .dyn_into::<HtmlAudioElement>()?;
            audio.set_preload("none");
            audio.set_loop(name == "menu" || name == "battle");
            sounds.insert(name, audio);
        }
        let mut bus = Self {
            sounds,
            settings,
            active_music: None,
            music_paused: true,
            unlocked: false,
        };
        bus.apply_volume();
        Ok(bus)
    }

    pub fn settings(&self) -> AudioSettings {
        self.settings
    }

    pub fn save_settings(&mut self, settings: AudioSettings, storage: Option<&Storage>) {
        self.settings = AudioSettings {
            music: settings.music.clamp(0.0, 1.0),
            effects: settings.effects.clamp(0.0, 1.0),
            muted: settings.muted,
        };
        self.apply_volume();
        store_settings(storage, self.settings);
    }

    pub fn start_menu(&mut self) {
        self.unlocked = true;
        self.play_music("menu");
    }

    pub fn start_battle(&mut self) {
        self.unlocked = true;
        self.play_music("battle");
    }

    pub fn set_asset(&mut self, name: &str) {
        let Some(audio) = self.sounds.get(name) else {
            return;
        };
        audio.set_src(&format!("/assets/audio/{name}.ogg"));
        let _ = audio.set_attribute("data-audio-available", "true");
        if self.active_music == Some(name)
            && self.unlocked
            && !self.settings.muted
            && self.settings.music > 0.0
        {
            self.play_audio(audio);
            self.music_paused = false;
        }
    }

    pub fn play_effect(&self, name: &'static str) {
        if !self.settings.muted && self.settings.effects > 0.0 {
            self.play(name);
        }
    }

    fn play_music(&mut self, name: &'static str) {
        if !self.unlocked {
            return;
        }
        if self.active_music == Some(name) && !self.music_paused {
            return;
        }
        if let Some(active) = self.active_music {
            if let Some(audio) = self.sounds.get(active) {
                audio.pause().ok();
            }
        }
        self.active_music = Some(name);
        if let Some(audio) = self.sounds.get(name) {
            if self.settings.muted || self.settings.music == 0.0 {
                self.music_paused = true;
            } else {
                let _ = audio.set_current_time(0.0);
                self.play_audio(audio);
                self.music_paused = false;
            }
        }
    }

    fn play(&self, name: &'static str) {
        if self.unlocked {
            if let Some(audio) = self.sounds.get(name) {
                self.play_audio(audio);
            }
        }
    }

    fn play_audio(&self, audio: &HtmlAudioElement) {
        if audio.get_attribute("data-audio-available").as_deref() != Some("true") {
            return;
        }
        if let Ok(promise) = audio.play() {
            // Missing optional sound files and autoplay restrictions should remain silent.
            let ignored = Closure::<dyn FnMut(JsValue)>::once(|_| {});
            let _ = promise.catch(&ignored);
            ignored.forget();
        }
    }

    fn apply_volume(&mut self) {
        for (name, audio) in &self.sounds {
            let volume = if self.settings.muted {
                0.0
            } else if *name == "menu" || *name == "battle" {
                self.settings.music
            } else {
                self.settings.effects
            };
            audio.set_volume(volume.clamp(0.0, 1.0));
            if *name == self.active_music.unwrap_or("") && volume == 0.0 {
                audio.pause().ok();
                self.music_paused = true;
            } else if *name == self.active_music.unwrap_or("")
                && self.unlocked
                && self.music_paused
                && volume > 0.0
            {
                self.play_audio(audio);
                self.music_paused = false;
            }
        }
    }
}

fn load_settings(storage: Option<&Storage>) -> AudioSettings {
    let Some(storage) = storage else {
        return AudioSettings::default();
    };
    let get_number = |key: &str, fallback: f64| {
        storage
            .get_item(key)
            .ok()
            .flatten()
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(fallback)
            .clamp(0.0, 1.0)
    };
    AudioSettings {
        music: get_number("zakalq.music-volume", 0.65),
        effects: get_number("zakalq.effects-volume", 0.8),
        muted: storage
            .get_item("zakalq.muted")
            .ok()
            .flatten()
            .is_some_and(|value| value == "true"),
    }
}

fn store_settings(storage: Option<&Storage>, settings: AudioSettings) {
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item("zakalq.music-volume", &settings.music.to_string());
    let _ = storage.set_item("zakalq.effects-volume", &settings.effects.to_string());
    let _ = storage.set_item("zakalq.muted", &settings.muted.to_string());
}
