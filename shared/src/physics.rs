use serde::{Deserialize, Serialize};

pub const MAP_W: f32 = 1600.0;
pub const MAP_H: f32 = 1200.0;
pub const PLAYER_SPEED: f32 = 160.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn dist(self, o: Vec2) -> f32 {
        (self.x - o.x).hypot(self.y - o.y)
    }

    /// Length at most 1; non-finite input (untrusted) becomes zero.
    pub fn clamp_unit(self) -> Vec2 {
        let len = self.x.hypot(self.y);
        if !len.is_finite() {
            Vec2::default()
        } else if len > 1.0 {
            Vec2 { x: self.x / len, y: self.y / len }
        } else {
            self
        }
    }
}

/// Used by the server and by client-side prediction.
pub fn step(pos: Vec2, dir: Vec2, speed: f32, dt: f32) -> Vec2 {
    let d = dir.clamp_unit();
    Vec2 {
        x: (pos.x + d.x * speed * dt).clamp(0.0, MAP_W),
        y: (pos.y + d.y * speed * dt).clamp(0.0, MAP_H),
    }
}
