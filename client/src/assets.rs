use shared::protocol::{Fruit, Gender};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, HtmlImageElement};

pub struct Assets {
    players: [HtmlImageElement; 2],
    enemies: Vec<HtmlImageElement>,
    bosses: Vec<HtmlImageElement>,
    ship: HtmlImageElement,
    chest_closed: HtmlImageElement,
    fruits: Vec<HtmlImageElement>,
    maps: Vec<HtmlImageElement>,
}

impl Assets {
    pub fn load(document: &Document) -> Result<Self, JsValue> {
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
}

fn load_image(document: &Document, path: &str) -> Result<HtmlImageElement, JsValue> {
    let image = document
        .create_element("img")?
        .dyn_into::<HtmlImageElement>()?;
    image.set_src(&format!("/assets/{path}"));
    Ok(image)
}
