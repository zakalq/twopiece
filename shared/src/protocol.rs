//! JSON text frames over WebSocket at `/ws`.
use crate::physics::Vec2;
use crate::skills::SkillId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Fruit {
    /// Common: longer range.
    Whirlwind,
    /// Common: takes less damage.
    Boulder,
    /// Common: splash damage.
    Ember,
    /// Rare, boss only: strong, wide splash.
    DeepThunder,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMsg {
    /// Must be the first message.
    Join { name: String, gender: Gender },
    /// Movement direction, held until the next Input.
    Input { dir: Vec2 },
    /// Level up one skill from `Player::offer`; anything else is ignored.
    Choose { skill: SkillId },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMsg {
    Welcome { id: u32 },
    State(State),
    Error { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    /// Starts at 1; the client picks the map art from it.
    pub stage: u32,
    pub stage_time_left: f32,
    pub players: Vec<Player>,
    pub enemies: Vec<Enemy>,
    pub chests: Vec<Chest>,
    /// Attacks made since the previous State. Cosmetic: damage is already applied.
    pub shots: Vec<Shot>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shot {
    pub from: Vec2,
    pub to: Vec2,
    /// Fruit that colours the attack; None for basic, will, sword and gun.
    pub power: Option<Fruit>,
    /// None = basic attack.
    pub skill: Option<SkillId>,
    /// Splash radius at `to`; 0 = single target.
    pub splash: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub gender: Gender,
    pub pos: Vec2,
    /// 0 means dead.
    pub hp: f32,
    pub power: Option<Fruit>,
    /// Plain fruit in hand, needed to absorb a boss power.
    pub plain_fruit: u32,
    /// Starts at 1. Each level gained is one skill point.
    pub level: u32,
    pub xp: u32,
    pub xp_next: u32,
    /// Learned skills only, level 1 and up.
    pub skills: BTreeMap<SkillId, u8>,
    /// Up to 3 choices while a skill point is unspent; the game keeps running.
    pub offer: Vec<SkillId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy {
    pub id: u32,
    pub pos: Vec2,
    pub hp: f32,
    /// Some = this enemy is a boss holding that power.
    pub boss: Option<Fruit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chest {
    pub id: u32,
    pub pos: Vec2,
}
