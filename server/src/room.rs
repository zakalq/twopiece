//! Authoritative game simulation. No I/O here.
use shared::physics::{step, Vec2, MAP_H, MAP_W, PLAYER_SPEED};
use shared::protocol::{Chest, Enemy, Fruit, Gender, Player, Shot, State};
use shared::skills::{Branch, FruitKind, SkillId, ADVANCED_WILL};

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
const BOSS_XP: u32 = 20;
const KNOCKBACK: f32 = 80.0;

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
    /// Seconds until each skill can fire again, indexed like SkillId::ALL.
    cooldowns: [f32; SkillId::ALL.len()],
}

impl Member {
    fn rank(&self, skill: SkillId) -> u8 {
        self.p.skills.get(&skill).copied().unwrap_or(0)
    }

    /// FruitBody level, if the current fruit is of this kind.
    fn body(&self, kind: FruitKind) -> f32 {
        match self.p.power {
            Some(f) if f.kind() == kind => self.rank(SkillId::FruitBody) as f32,
            _ => 0.0,
        }
    }

    fn speed(&self) -> f32 {
        let will = if self.rank(SkillId::Observation) >= ADVANCED_WILL { 0.15 } else { 0.0 };
        PLAYER_SPEED * (1.0 + will + 0.06 * self.body(FruitKind::Transformation))
    }

    fn damage_taken(&self) -> f32 {
        stats(self.p.power).3
            * (1.0 - 0.05 * self.rank(SkillId::Observation) as f32)
            * (1.0 - 0.04 * self.body(FruitKind::Element))
    }

    fn damage_bonus(&self) -> f32 {
        1.0 + 0.1 * self.rank(SkillId::Armament) as f32 + 0.08 * self.body(FruitKind::Superhuman)
    }

    fn reset_progress(&mut self) {
        self.p.power = None;
        self.p.plain_fruit = 0;
        self.p.level = 1;
        self.p.xp = 0;
        self.p.xp_next = xp_next(1);
        self.p.skills.clear();
        self.p.offer.clear();
        self.cooldowns = Default::default();
    }

    fn gain_xp(&mut self, xp: u32) {
        self.p.xp += xp;
        while self.p.xp >= self.p.xp_next {
            self.p.xp -= self.p.xp_next;
            self.p.level += 1;
            self.p.xp_next = xp_next(self.p.level);
        }
    }

    /// Skills that can still go up.
    fn upgradable(&self) -> Vec<SkillId> {
        SkillId::ALL
            .into_iter()
            .filter(|&s| self.rank(s) < s.max_level())
            .filter(|&s| s.branch() != Branch::Fruit || self.p.power.is_some())
            .collect()
    }

    fn unspent_points(&self) -> u32 {
        (self.p.level - 1).saturating_sub(self.p.skills.values().map(|&l| l as u32).sum())
    }
}

fn xp_next(level: u32) -> u32 {
    5 * level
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
        let p = Player {
            id,
            name,
            gender,
            pos: center(),
            hp: MAX_HP,
            power: None,
            plain_fruit: 0,
            level: 1,
            xp: 0,
            xp_next: xp_next(1),
            skills: Default::default(),
            offer: Vec::new(),
        };
        self.members.push(Member { p, dir: Vec2::default(), cooldowns: Default::default() });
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

    pub fn choose(&mut self, id: u32, skill: SkillId) {
        if let Some(m) = self.members.iter_mut().find(|m| m.p.id == id) {
            if m.p.offer.contains(&skill) {
                *m.p.skills.entry(skill).or_insert(0) += 1;
                m.p.offer.clear();
            }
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
                m.reset_progress();
            }
            self.enter_stage(1);
            return;
        }
        self.time += dt;
        if self.time >= STAGE_SECS {
            self.enter_stage(self.stage + 1);
        }
        for m in self.members.iter_mut().filter(|m| m.p.hp > 0.0) {
            m.p.pos = step(m.p.pos, m.dir, m.speed(), dt);
        }
        self.open_chests();
        self.spawn(dt);
        self.move_enemies(dt);
        self.attack_cd -= dt;
        if self.attack_cd <= 0.0 {
            self.attack_cd = ATTACK_EVERY;
            self.attack();
        }
        self.cast_skills(dt);
        self.make_offers();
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
                m.p.hp = (m.p.hp - dps * difficulty * m.damage_taken() * dt).max(0.0);
            } else {
                let dir = Vec2 { x: m.p.pos.x - e.pos.x, y: m.p.pos.y - e.pos.y };
                e.pos = step(e.pos, dir, ENEMY_SPEED, dt);
            }
        }
    }

    fn attack(&mut self) {
        for i in 0..self.members.len() {
            let m = &self.members[i];
            if m.p.hp <= 0.0 {
                continue;
            }
            let (damage, range, mut splash, _) = stats(m.p.power);
            if m.rank(SkillId::Armament) >= ADVANCED_WILL {
                splash = splash.max(30.0);
            }
            let (from, power) = (m.p.pos, m.p.power);
            let Some(to) = self.nearest(from, range) else { continue };
            self.shots.push(Shot { from, to, power, skill: None, splash });
            self.damage(i, to, splash, damage);
        }
    }

    fn cast_skills(&mut self, dt: f32) {
        for i in 0..self.members.len() {
            for (slot, skill) in SkillId::ALL.into_iter().enumerate() {
                let m = &mut self.members[i];
                m.cooldowns[slot] = (m.cooldowns[slot] - dt).max(0.0);
                let level = m.rank(skill) as f32;
                let fruit_branch = skill.branch() == Branch::Fruit;
                if m.p.hp <= 0.0 || level == 0.0 || m.cooldowns[slot] > 0.0 {
                    continue;
                }
                if fruit_branch && m.p.power.is_none() {
                    continue;
                }
                let (from, power) = (m.p.pos, m.p.power);
                let (fruit_damage, fruit_range, ..) = stats(power);
                // (cooldown, aim range: 0 = around self, splash, damage)
                let (cooldown, range, splash, damage) = match skill {
                    SkillId::Conqueror => (6.0, 0.0, 60.0 + 10.0 * level, 5.0 * level),
                    SkillId::Sword => (1.5, 90.0, 40.0 + 5.0 * level, 8.0 + 4.0 * level),
                    SkillId::Gun => (1.2, 260.0, 0.0, 8.0 + 6.0 * level),
                    SkillId::FruitStrike => {
                        (2.0, fruit_range + 60.0, 30.0, fruit_damage + 6.0 * level)
                    }
                    SkillId::FruitBurst => (5.0, 0.0, 70.0 + 10.0 * level, 6.0 + 5.0 * level),
                    // Passives.
                    SkillId::Observation | SkillId::Armament | SkillId::FruitBody => continue,
                };
                let target = if range > 0.0 {
                    self.nearest(from, range)
                } else {
                    self.nearest(from, splash).map(|_| from)
                };
                // No target: stay ready.
                let Some(to) = target else { continue };
                self.members[i].cooldowns[slot] = cooldown;
                let power = if fruit_branch { power } else { None };
                self.shots.push(Shot { from, to, power, skill: Some(skill), splash });
                self.damage(i, to, splash, damage);
                if skill == SkillId::Conqueror && level >= ADVANCED_WILL as f32 {
                    self.knock_back(from, splash);
                }
            }
        }
    }

    fn nearest(&self, from: Vec2, range: f32) -> Option<Vec2> {
        self.enemies
            .iter()
            .map(|e| e.pos)
            .filter(|p| p.dist(from) <= range)
            .min_by(|a, b| a.dist(from).total_cmp(&b.dist(from)))
    }

    /// Damage by member `i` around `at`; splash 0 hits one enemy.
    fn damage(&mut self, i: usize, at: Vec2, splash: f32, base: f32) {
        let damage = base * self.members[i].damage_bonus();
        let m = &mut self.members[i];
        let mut one_done = false;
        let mut xp = 0;
        self.enemies.retain_mut(|e| {
            let d = e.pos.dist(at);
            if d > splash || (splash == 0.0 && one_done) {
                return true;
            }
            one_done = true;
            e.hp -= damage;
            if e.hp > 0.0 {
                return true;
            }
            xp += if e.boss.is_some() { BOSS_XP } else { 1 };
            // Last hit on a boss with a plain fruit in hand takes its power.
            if let Some(fruit) = e.boss {
                if m.p.plain_fruit > 0 {
                    m.p.plain_fruit -= 1;
                    m.p.power = Some(fruit);
                }
            }
            false
        });
        // Co-op: everyone alive shares the experience.
        for m in self.members.iter_mut().filter(|m| m.p.hp > 0.0) {
            m.gain_xp(xp);
        }
    }

    fn knock_back(&mut self, from: Vec2, radius: f32) {
        for e in self.enemies.iter_mut().filter(|e| e.pos.dist(from) <= radius) {
            let away = Vec2 { x: e.pos.x - from.x, y: e.pos.y - from.y };
            e.pos = step(e.pos, away, KNOCKBACK, 1.0);
        }
    }

    fn make_offers(&mut self) {
        for i in 0..self.members.len() {
            let m = &self.members[i];
            if !m.p.offer.is_empty() || m.unspent_points() == 0 {
                continue;
            }
            let mut pool = m.upgradable();
            let mut offer = Vec::new();
            while offer.len() < 3 && !pool.is_empty() {
                let pick = self.rand() as usize % pool.len();
                offer.push(pool.swap_remove(pick));
            }
            self.members[i].p.offer = offer;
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
        assert!(r.members[0].p.skills.is_empty() && r.members[0].p.level == 1);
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

    #[test]
    fn level_up_offers_three_and_only_accepts_offered() {
        let (mut r, id) = room();
        r.members[0].gain_xp(xp_next(1) + xp_next(2));
        r.make_offers();
        let offer = r.members[0].p.offer.clone();
        assert_eq!((r.members[0].p.level, offer.len()), (3, 3));
        assert!(offer.iter().all(|s| s.branch() != Branch::Fruit));
        let other = SkillId::ALL.into_iter().find(|s| !offer.contains(s)).unwrap();
        r.choose(id, other);
        assert!(r.members[0].p.skills.is_empty());
        r.choose(id, offer[0]);
        r.choose(id, offer[0]);
        assert_eq!(r.members[0].rank(offer[0]), 1);
        r.make_offers();
        assert_eq!(r.members[0].p.offer.len(), 3);
    }

    #[test]
    fn max_levels_and_fruit_branch() {
        let (mut r, _) = room();
        for s in SkillId::ALL {
            r.members[0].p.skills.insert(s, s.max_level());
        }
        r.members[0].p.skills.remove(&SkillId::FruitStrike);
        assert!(r.members[0].upgradable().is_empty());
        r.members[0].p.power = Some(Fruit::Ember);
        assert_eq!(r.members[0].upgradable(), vec![SkillId::FruitStrike]);
        assert_eq!((SkillId::Conqueror.max_level(), SkillId::Gun.max_level()), (7, 5));
    }

    #[test]
    fn learned_skill_fires_on_cooldown_and_gives_xp() {
        let (mut r, _) = room();
        r.members[0].p.skills.insert(SkillId::Gun, 1);
        let pos = r.members[0].p.pos;
        let far = Vec2 { x: pos.x + 200.0, y: pos.y };
        r.enemies = vec![Enemy { id: 99, pos: far, hp: 1.0, boss: None }];
        r.cast_skills(0.05);
        assert!(r.enemies.is_empty());
        assert_eq!(r.members[0].p.xp, 1);
        r.enemies = vec![Enemy { id: 100, pos: far, hp: 1.0, boss: None }];
        r.cast_skills(0.05);
        assert_eq!(r.enemies.len(), 1);
    }
}
