use std::collections::HashMap;

use shared::{
    protocol::{Fruit, Gender, Shot},
    skills::SkillId,
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, HtmlImageElement};

pub struct MapProps {
    pub tree: HtmlImageElement,
    pub tall_grass: HtmlImageElement,
    pub rock: HtmlImageElement,
    pub bush: HtmlImageElement,
    pub flower: HtmlImageElement,
}

pub struct Assets {
    players: [HtmlImageElement; 2],
    enemies: Vec<HtmlImageElement>,
    bosses: Vec<HtmlImageElement>,
    ship: HtmlImageElement,
    chest_closed: HtmlImageElement,
    fruits: Vec<HtmlImageElement>,
    maps: Vec<HtmlImageElement>,
    skill_icons: HashMap<&'static str, HtmlImageElement>,
    effects: HashMap<&'static str, HtmlImageElement>,
    map_props: [MapProps; 3],
}

impl Assets {
    pub fn load(document: &Document) -> Result<Self, JsValue> {
        let mut skill_icons = HashMap::new();
        for name in [
            "observation",
            "armament",
            "conqueror",
            "sword",
            "gun",
            "whirlwind_strike",
            "whirlwind_burst",
            "whirlwind_body",
            "boulder_strike",
            "boulder_burst",
            "boulder_body",
            "ember_strike",
            "ember_burst",
            "ember_body",
            "deep_thunder_strike",
            "deep_thunder_burst",
            "deep_thunder_body",
        ] {
            skill_icons.insert(name, load_image(document, &format!("skills/{name}.png"))?);
        }

        let mut effects = HashMap::new();
        for name in [
            "basic",
            "conqueror",
            "sword",
            "gun",
            "whirlwind_strike",
            "whirlwind_burst",
            "boulder_strike",
            "boulder_burst",
            "ember_strike",
            "ember_burst",
            "deep_thunder_strike",
            "deep_thunder_burst",
        ] {
            effects.insert(name, load_image(document, &format!("effects/{name}.png"))?);
        }

        Ok(Self {
            players: [
                load_image(document, "characters/pirate_male.png")?,
                load_image(document, "characters/pirate_female.png")?,
            ],
            enemies: [
                "enemies/enemy_slime.png",
                "enemies/enemy_spider.png",
                "enemies/enemy_cultist.png",
                "enemies/enemy_fire_spirit.png",
                "enemies/enemy_water_spirit.png",
                "enemies/enemy_wind_spirit.png",
                "enemies/enemy_earth_spirit.png",
                "enemies/enemy_dark_spirit.png",
            ]
            .into_iter()
            .map(|path| load_image(document, path))
            .collect::<Result<_, _>>()?,
            bosses: [
                "bosses/boss_deep_thunder.png",
                "bosses/boss_ember.png",
                "bosses/boss_shadow.png",
                "bosses/boss_pirate_raider.png",
                "bosses/boss_skeleton_captain.png",
            ]
            .into_iter()
            .map(|path| load_image(document, path))
            .collect::<Result<_, _>>()?,
            ship: load_image(document, "props/pirate_ship.png")?,
            chest_closed: load_image(document, "props/chest_closed.png")?,
            fruits: [
                "fruits/whirlwind.png",
                "fruits/boulder.png",
                "fruits/ember.png",
                "fruits/deep_thunder.png",
                "fruits/plain.png",
            ]
            .into_iter()
            .map(|path| load_image(document, path))
            .collect::<Result<_, _>>()?,
            maps: [
                "maps/map1_tropical_tileset.png",
                "maps/map2_storm_cove_tileset.png",
                "maps/map3_volcanic_tileset.png",
            ]
            .into_iter()
            .map(|path| load_image(document, path))
            .collect::<Result<_, _>>()?,
            skill_icons,
            effects,
            map_props: [
                map_props(document, "tropical")?,
                map_props(document, "storm")?,
                map_props(document, "volcanic")?,
            ],
        })
    }

    pub fn player(&self, gender: Gender) -> &HtmlImageElement {
        &self.players[match gender {
            Gender::Male => 0,
            Gender::Female => 1,
        }]
    }

    pub fn enemy(&self, id: u32) -> (&HtmlImageElement, usize) {
        let index = (id % self.enemies.len() as u32) as usize;
        (&self.enemies[index], index)
    }

    pub fn boss(&self, fruit: Fruit) -> (&HtmlImageElement, (u32, u32)) {
        let (index, size) = match fruit {
            Fruit::DeepThunder => (0, (93, 97)),
            Fruit::Ember => (1, (93, 97)),
            Fruit::Whirlwind => (3, (48, 63)),
            Fruit::Boulder => (4, (44, 69)),
        };
        (&self.bosses[index], size)
    }

    pub fn ship(&self) -> &HtmlImageElement {
        &self.ship
    }

    pub fn chest_closed(&self) -> &HtmlImageElement {
        &self.chest_closed
    }

    pub fn fruit(&self, fruit: Fruit) -> &HtmlImageElement {
        &self.fruits[match fruit {
            Fruit::Whirlwind => 0,
            Fruit::Boulder => 1,
            Fruit::Ember => 2,
            Fruit::DeepThunder => 3,
        }]
    }

    pub fn plain_fruit(&self) -> &HtmlImageElement {
        &self.fruits[4]
    }

    pub fn map(&self, stage: u32) -> &HtmlImageElement {
        &self.maps[stage.saturating_sub(1).rem_euclid(3) as usize]
    }

    pub fn map_props(&self, stage: u32) -> &MapProps {
        &self.map_props[stage.saturating_sub(1).rem_euclid(3) as usize]
    }

    pub fn skill_icon(&self, skill: SkillId, fruit: Option<Fruit>) -> Option<&HtmlImageElement> {
        self.skill_icons.get(skill_asset_name(skill, fruit)?)
    }

    pub fn shot_effect(&self, shot: &Shot) -> Option<&HtmlImageElement> {
        let name = match shot.skill {
            Some(SkillId::Conqueror) => "conqueror",
            Some(SkillId::Sword) => "sword",
            Some(SkillId::Gun) => "gun",
            Some(SkillId::FruitStrike) => fruit_effect_name(shot.power, "strike")?,
            Some(SkillId::FruitBurst) => fruit_effect_name(shot.power, "burst")?,
            Some(SkillId::FruitBody) => return None,
            Some(SkillId::Observation | SkillId::Armament) | None => {
                return self.effects.get(power_effect_name(shot.power));
            }
        };
        self.effects.get(name)
    }
}

fn map_props(document: &Document, theme: &str) -> Result<MapProps, JsValue> {
    Ok(MapProps {
        tree: load_image(document, &format!("props/tree_{theme}.png"))?,
        tall_grass: load_image(document, &format!("props/tall_grass_{theme}.png"))?,
        rock: load_image(document, &format!("props/rock_{theme}.png"))?,
        bush: load_image(document, &format!("props/bush_{theme}.png"))?,
        flower: load_image(document, &format!("props/flower_{theme}.png"))?,
    })
}

fn skill_asset_name(skill: SkillId, fruit: Option<Fruit>) -> Option<&'static str> {
    match skill {
        SkillId::Observation => Some("observation"),
        SkillId::Armament => Some("armament"),
        SkillId::Conqueror => Some("conqueror"),
        SkillId::Sword => Some("sword"),
        SkillId::Gun => Some("gun"),
        SkillId::FruitStrike => fruit_skill_name(fruit, "strike"),
        SkillId::FruitBurst => fruit_skill_name(fruit, "burst"),
        SkillId::FruitBody => fruit_skill_name(fruit, "body"),
    }
}

fn fruit_skill_name(fruit: Option<Fruit>, action: &'static str) -> Option<&'static str> {
    match (fruit?, action) {
        (Fruit::Whirlwind, "strike") => Some("whirlwind_strike"),
        (Fruit::Whirlwind, "burst") => Some("whirlwind_burst"),
        (Fruit::Whirlwind, "body") => Some("whirlwind_body"),
        (Fruit::Boulder, "strike") => Some("boulder_strike"),
        (Fruit::Boulder, "burst") => Some("boulder_burst"),
        (Fruit::Boulder, "body") => Some("boulder_body"),
        (Fruit::Ember, "strike") => Some("ember_strike"),
        (Fruit::Ember, "burst") => Some("ember_burst"),
        (Fruit::Ember, "body") => Some("ember_body"),
        (Fruit::DeepThunder, "strike") => Some("deep_thunder_strike"),
        (Fruit::DeepThunder, "burst") => Some("deep_thunder_burst"),
        (Fruit::DeepThunder, "body") => Some("deep_thunder_body"),
        _ => None,
    }
}

fn fruit_effect_name(fruit: Option<Fruit>, action: &'static str) -> Option<&'static str> {
    fruit_skill_name(fruit, action)
}

fn power_effect_name(power: Option<Fruit>) -> &'static str {
    match power {
        None => "basic",
        Some(Fruit::Whirlwind) => "whirlwind",
        Some(Fruit::Boulder) => "boulder",
        Some(Fruit::Ember) => "ember",
        Some(Fruit::DeepThunder) => "deep_thunder",
    }
}

fn load_image(document: &Document, path: &str) -> Result<HtmlImageElement, JsValue> {
    let image = document
        .create_element("img")?
        .dyn_into::<HtmlImageElement>()?;
    image.set_src(&format!("/assets/{path}"));
    Ok(image)
}
