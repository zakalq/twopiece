//! Skill tree data shared by server and client. Display names belong to the client.
use crate::protocol::Fruit;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SkillId {
    Observation,
    Armament,
    Conqueror,
    Sword,
    Gun,
    /// The three fruit skills need a fruit power.
    FruitStrike,
    FruitBurst,
    FruitBody,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Branch {
    Will,
    Sword,
    Gun,
    Fruit,
}

/// Will skills at this level or higher are "advanced".
pub const ADVANCED_WILL: u8 = 5;

impl SkillId {
    pub const ALL: [SkillId; 8] = [
        SkillId::Observation,
        SkillId::Armament,
        SkillId::Conqueror,
        SkillId::Sword,
        SkillId::Gun,
        SkillId::FruitStrike,
        SkillId::FruitBurst,
        SkillId::FruitBody,
    ];

    pub fn branch(self) -> Branch {
        match self {
            SkillId::Observation | SkillId::Armament | SkillId::Conqueror => Branch::Will,
            SkillId::Sword => Branch::Sword,
            SkillId::Gun => Branch::Gun,
            SkillId::FruitStrike | SkillId::FruitBurst | SkillId::FruitBody => Branch::Fruit,
        }
    }

    pub fn max_level(self) -> u8 {
        if self.branch() == Branch::Will {
            7
        } else {
            5
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FruitKind {
    /// Turns the body into a creature: FruitBody adds speed.
    Transformation,
    /// Turns into a force of nature: FruitBody reduces damage taken.
    Element,
    /// Changes what the body can do: FruitBody adds damage.
    Superhuman,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum FruitTier {
    Common,
    Rare,
    Mythic,
}

impl Fruit {
    pub fn kind(self) -> FruitKind {
        match self {
            Fruit::Whirlwind => FruitKind::Transformation,
            Fruit::Boulder => FruitKind::Superhuman,
            Fruit::Ember | Fruit::DeepThunder => FruitKind::Element,
        }
    }

    /// No Mythic fruit exists yet.
    pub fn tier(self) -> FruitTier {
        match self {
            Fruit::Whirlwind | Fruit::Boulder | Fruit::Ember => FruitTier::Common,
            Fruit::DeepThunder => FruitTier::Rare,
        }
    }
}
