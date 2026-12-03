//! Authoritative game simulation. No I/O here.
use shared::physics::{step, Vec2, MAP_H, MAP_W, PLAYER_SPEED};
use shared::protocol::{Chest, Enemy, Fruit, Gender, Player, Shot, State};

pub const MAX_PLAYERS: usize = 8;
const MAX_HP: f32 = 100.0;
const STAGE_SECS: f32 = 60.0;
const BOSS_AT: f32 = 20.0;
const MAX_ENEMIES: usize = 60;
const SPAWN_EVERY: f32 = 1.0;
const ATTACK_EVERY: f32 = 0.5;
const CHESTS_PER_STAGE: u32 = 3;
const TOUCH: f32 = 24.0;
const ENEMY_SPEED: f32 = 70.0;
const SPAWN_DIST: f32 = 400.0;

/// (damage, range, splash radius, damage taken multiplier)
fn stats(power: Option<Fruit>) -> (f32, f32, f32, f32) {
    match power {
        None => (10.0, 80.0, 0.0, 1.0),
        Some(Fruit::Whirlwind) => (10.0, 180.0, 0.0, 1.0),
        Some(Fruit::Boulder) => (12.0, 80.0, 0.0, 0.5),
        Some(Fruit::Ember) => (10.0, 100.0, 60.0, 1.0),
        Some(Fruit::DeepThunder) => (30.0, 200.0, 100.0, 0.8),
    }
}

struct Member {
    p: Player,
    dir: Vec2,
}

#[derive(Default)]
pub struct Room {
    members: Vec<Member>,
    enemies: Vec<Enemy>,
    chests: Vec<Chest>,
    shots: Vec<Shot>,
    stage: u32,
    time: f32,
    spawn_cd: f32,
    attack_cd: f32,
    boss_spawned: bool,
    next_id: u32,
    seed: u32,
}

impl Room {
    pub fn new() -> Self {
        let mut r = Room { seed: 0x9E37_79B9, ..Default::default() };
        r.enter_stage(1);
        r
    }

    pub fn join(&mut self, name: &str, gender: Gender) -> Option<u32> {
        if self.members.len() >= MAX_PLAYERS {
            return None;
        }
        let name: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
        let id = self.id();
        self.members.push(Member {
            p: Player { id, name, gender, pos: center(), hp: MAX_HP, power: None, plain_fruit: 0 },
            dir: Vec2::default(),
        });
        Some(id)
    }

    pub fn leave(&mut self, id: u32) {
        self.members.retain(|m| m.p.id != id);
        if self.members.is_empty() {
            self.enter_stage(1);
        }
    }

    pub fn input(&mut self, id: u32, dir: Vec2) {
        if let Some(m) = self.members.iter_mut().find(|m| m.p.id == id) {
            m.dir = dir.clamp_unit();
        }
    }

    pub fn state(&self) -> State {
        State {
            stage: self.stage,
            stage_time_left: STAGE_SECS - self.time,
            players: self.members.iter().map(|m| m.p.clone()).collect(),
            enemies: self.enemies.clone(),
            chests: self.chests.clone(),
            shots: self.shots.clone(),
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.shots.clear();
        if self.members.is_empty() {
            return;
        }
        if self.members.iter().all(|m| m.p.hp <= 0.0) {
            for m in &mut self.members {
                m.p.hp = MAX_HP;
                m.p.pos = center();
                m.p.power = None;
                m.p.plain_fruit = 0;
            }
            self.enter_stage(1);
            return;
        }
        self.time += dt;
        if self.time >= STAGE_SECS {
            self.enter_stage(self.stage + 1);
        }
        for m in self.members.iter_mut().filter(|m| m.p.hp > 0.0) {
            m.p.pos = step(m.p.pos, m.dir, PLAYER_SPEED, dt);
        }
        self.open_chests();
        self.spawn(dt);
        self.move_enemies(dt);
        self.attack_cd -= dt;
        if self.attack_cd <= 0.0 {
            self.attack_cd = ATTACK_EVERY;
            self.attack();
        }
    }

    fn enter_stage(&mut self, stage: u32) {
        self.stage = stage;
        self.time = 0.0;
        self.spawn_cd = SPAWN_EVERY;
        self.boss_spawned = false;
        self.enemies.clear();
        self.chests.clear();
        // Chests sit on the deck of the ship in the middle of the map.
        for i in 0..CHESTS_PER_STAGE {
            let id = self.id();
            let pos = Vec2 { x: MAP_W / 2.0 - 120.0 + 120.0 * i as f32, y: MAP_H / 2.0 - 100.0 };
            self.chests.push(Chest { id, pos });
        }
    }

    fn open_chests(&mut self) {
        let mut i = 0;
        while i < self.chests.len() {
            let pos = self.chests[i].pos;
            let Some(m) = self.members.iter().position(|m| m.p.hp > 0.0 && m.p.pos.dist(pos) <= TOUCH)
            else {
                i += 1;
                continue;
            };
            let fruit = [Fruit::Whirlwind, Fruit::Boulder, Fruit::Ember][self.rand() as usize % 3];
            let p = &mut self.members[m].p;
            if p.power.is_none() {
                p.power = Some(fruit);
            } else {
                p.plain_fruit += 1;
            }
            self.chests.remove(i);
        }
    }

    fn spawn(&mut self, dt: f32) {
        if !self.boss_spawned && self.time >= BOSS_AT {
            self.boss_spawned = true;
            self.spawn_enemy(Some(Fruit::DeepThunder));
        }
        self.spawn_cd -= dt;
        if self.spawn_cd <= 0.0 {
            self.spawn_cd = SPAWN_EVERY / self.difficulty();
            if self.enemies.len() < MAX_ENEMIES {
                self.spawn_enemy(None);
            }
        }
    }

    fn spawn_enemy(&mut self, boss: Option<Fruit>) {
        let alive: Vec<Vec2> =
            self.members.iter().filter(|m| m.p.hp > 0.0).map(|m| m.p.pos).collect();
        if alive.is_empty() {
            return;
        }
        let at = alive[self.rand() as usize % alive.len()];
        let angle = (self.rand() % 360) as f32 * std::f32::consts::PI / 180.0;
        let pos = Vec2 {
            x: (at.x + angle.cos() * SPAWN_DIST).clamp(0.0, MAP_W),
            y: (at.y + angle.sin() * SPAWN_DIST).clamp(0.0, MAP_H),
        };
        let hp = if boss.is_some() { 300.0 } else { 20.0 } * self.difficulty();
        let id = self.id();
        self.enemies.push(Enemy { id, pos, hp, boss });
    }

    fn move_enemies(&mut self, dt: f32) {
        let difficulty = self.difficulty();
        for e in &mut self.enemies {
            let target = self
                .members
                .iter_mut()
                .filter(|m| m.p.hp > 0.0)
                .min_by(|a, b| a.p.pos.dist(e.pos).total_cmp(&b.p.pos.dist(e.pos)));
            let Some(m) = target else { return };
            if e.pos.dist(m.p.pos) <= TOUCH {
                let dps = if e.boss.is_some() { 25.0 } else { 8.0 };
                m.p.hp = (m.p.hp - dps * difficulty * stats(m.p.power).3 * dt).max(0.0);
            } else {
                let dir = Vec2 { x: m.p.pos.x - e.pos.x, y: m.p.pos.y - e.pos.y };
                e.pos = step(e.pos, dir, ENEMY_SPEED, dt);
            }
        }
    }

    fn attack(&mut self) {
        for m in self.members.iter_mut().filter(|m| m.p.hp > 0.0) {
            let (damage, range, splash, _) = stats(m.p.power);
            let from = m.p.pos;
            let Some(hit) = self
                .enemies
                .iter()
                .map(|e| e.pos)
                .filter(|p| p.dist(from) <= range)
                .min_by(|a, b| a.dist(from).total_cmp(&b.dist(from)))
            else {
                continue;
            };
            self.shots.push(Shot { from, to: hit, power: m.p.power, splash });
            let mut one_done = false;
            self.enemies.retain_mut(|e| {
                let d = e.pos.dist(hit);
                if d > splash || (splash == 0.0 && one_done) {
                    return true;
                }
                one_done = true;
                e.hp -= damage;
                if e.hp > 0.0 {
                    return true;
                }
                // Last hit on a boss with a plain fruit in hand takes its power.
                if let Some(fruit) = e.boss {
                    if m.p.plain_fruit > 0 {
                        m.p.plain_fruit -= 1;
                        m.p.power = Some(fruit);
                    }
                }
                false
            });
        }
    }

    fn difficulty(&self) -> f32 {
        1.0 + 0.5 * (self.stage - 1) as f32
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// xorshift: enough for loot and spawn angles.
    fn rand(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }
}

fn center() -> Vec2 {
    Vec2 { x: MAP_W / 2.0, y: MAP_H / 2.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> (Room, u32) {
        let mut r = Room::new();
        let id = r.join("a", Gender::Female).unwrap();
        (r, id)
    }

    fn kill_boss(r: &mut Room) {
        let pos = r.members[0].p.pos;
        r.enemies = vec![Enemy { id: 99, pos, hp: 1.0, boss: Some(Fruit::DeepThunder) }];
        r.attack();
        assert!(r.enemies.is_empty());
        assert_eq!(r.state().shots.last().unwrap().to, pos);
    }

    #[test]
    fn boss_power_needs_a_fruit_in_hand() {
        let (mut r, _) = room();
        kill_boss(&mut r);
        assert_eq!(r.members[0].p.power, None);
        r.members[0].p.plain_fruit = 1;
        kill_boss(&mut r);
        assert_eq!(r.members[0].p.power, Some(Fruit::DeepThunder));
        assert_eq!(r.members[0].p.plain_fruit, 0);
    }

    #[test]
    fn chest_gives_power_first_then_plain_fruit() {
        let (mut r, _) = room();
        for _ in 0..2 {
            r.members[0].p.pos = r.chests[0].pos;
            r.open_chests();
        }
        assert!(r.members[0].p.power.is_some());
        assert_eq!(r.members[0].p.plain_fruit, 1);
        assert_eq!(r.chests.len(), 1);
    }

    #[test]
    fn stage_advances_and_wipe_restarts() {
        let (mut r, _) = room();
        r.time = STAGE_SECS;
        r.tick(0.05);
        assert_eq!(r.stage, 2);
        r.members[0].p.hp = 0.0;
        r.tick(0.05);
        assert_eq!((r.stage, r.members[0].p.hp), (1, MAX_HP));
    }

    #[test]
    fn untrusted_input_and_room_limit() {
        let (mut r, id) = room();
        r.input(id, Vec2 { x: f32::INFINITY, y: 0.0 });
        assert_eq!(r.members[0].dir, Vec2::default());
        r.input(id, Vec2 { x: 100.0, y: 0.0 });
        assert_eq!(r.members[0].dir.x, 1.0);
        for _ in 1..MAX_PLAYERS {
            assert!(r.join("b", Gender::Male).is_some());
        }
        assert!(r.join("c", Gender::Male).is_none());
    }
}
