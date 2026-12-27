use super::{GameService, Result};
use crate::repository::hunting::Reward;
pub use crate::repository::Row;
use argon2::password_hash::rand_core::{OsRng, RngCore};

pub const COST: f64 = 10.0;

pub struct Animal {
    pub id: &'static str,
    pub name: &'static str,
    pub hp: i32,
    pub power: i32,
    pub ability: &'static str,
    tame: u32,
    dodge: u32,
    escape: u32,
    crit: u32,
    armor: i32,
    charge: bool,
    berserk: bool,
    pub group: bool,
    drops: &'static [(&'static str, u32)],
}

const BASE: Animal = Animal { id: "", name: "", hp: 0, power: 0, ability: "", tame: 0, dodge: 0,
    escape: 0, crit: 0, armor: 0, charge: false, berserk: false, group: false, drops: &[] };

pub const ANIMALS: [Animal; 6] = [
    Animal { id: "rabbit", name: "خرگوش برفی", hp: 300, power: 25, ability: "Quick Escape", tame: 15,
        dodge: 25, escape: 20, drops: &[("Polar Fur", 40), ("Rabbit Meat", 35), ("Snow Rabbit Pelt", 15),
        ("Arctic Claw", 8), ("White Tail", 2)], ..BASE },
    Animal { id: "reindeer", name: "گوزن شمالی", hp: 800, power: 70, ability: "Cold Resistance", tame: 30,
        charge: true, drops: &[("Reindeer Meat", 40), ("Reindeer Fur", 30), ("Antler", 20),
        ("Reindeer Hide", 10)], ..BASE },
    Animal { id: "fox", name: "روباه قطبی", hp: 600, power: 90, ability: "Swift Attack", dodge: 25,
        escape: 15, drops: &[("Arctic Fur", 40), ("Fox Meat", 30), ("Fox Tail", 15), ("Sharp Claw", 10),
        ("Rare Fang", 5)], ..BASE },
    Animal { id: "wolf", name: "گرگ قطبی", hp: 1500, power: 180, ability: "Pack Hunter", crit: 20,
        drops: &[("Wolf Fur", 40), ("Wolf Meat", 30), ("Wolf Fang", 15), ("Wolf Claw", 10),
        ("Wolf Heart", 5)], ..BASE },
    Animal { id: "ox", name: "گاو مشک", hp: 3500, power: 300, ability: "Heavy Charge", armor: 25,
        charge: true, drops: &[("Musk Ox Meat", 40), ("Thick Fur", 30), ("Musk Ox Hide", 15),
        ("Large Horn", 10), ("Rare Horn", 5)], ..BASE },
    Animal { id: "bear", name: "خرس قطبی", hp: 10000, power: 750, ability: "Berserk", armor: 25,
        berserk: true, group: true, drops: &[("Polar Bear Meat", 40), ("Polar Fur", 30), ("Bear Claw", 15),
        ("Bear Hide", 10), ("Polar Fang", 5)], ..BASE },
];

pub struct HuntStatus {
    pub energy: f64,
    pub max_energy: f64,
    pub per_minute: f64,
    pub pets: Vec<&'static str>,
    pub loot: Vec<Row>,
}

pub struct HuntResult {
    pub ok: bool,
    pub text: String,
    pub animal: &'static str,
    pub log: Vec<String>,
}

fn refused(text: &str) -> HuntResult {
    HuntResult { ok: false, text: text.to_string(), animal: "", log: Vec::new() }
}

enum Fight { Won, Lost, Escaped }

fn chance(percent: u32) -> bool {
    OsRng.next_u32() % 100 < percent
}

fn scale(base: i32, level: i32) -> i32 {
    base * (10 + level - 1) / 10
}

fn fight(a: &Animal, mut hp: i32, power: i32, female: bool, log: &mut Vec<String>) -> Fight {
    let (dodge, taken) = if female { (a.dodge * 9 / 10, 90) } else { (a.dodge, 100) };
    let mut enemy = a.hp;
    for turn in 0..500 {
        if chance(dodge) {
            log.push(format!("💨 {} جاخالی داد", a.name));
        } else {
            let damage = (power * (100 - a.armor) / 100).max(1);
            enemy -= damage;
            log.push(format!("🗡️ ضربه‌ی شما: {damage} | جان {}: {}", a.name, enemy.max(0)));
        }
        if enemy <= 0 {
            return Fight::Won;
        }
        if enemy < a.hp * 3 / 10 && chance(a.escape) {
            return Fight::Escaped;
        }
        let mut hit = a.power;
        if (turn == 0 && a.charge) || chance(a.crit) {
            hit *= 2;
        }
        if a.berserk && enemy < a.hp / 2 {
            hit = hit * 3 / 2;
        }
        let damage = hit * taken / 100;
        hp -= damage;
        log.push(format!("🐾 حمله‌ی {}: {damage} | جان شما: {}", a.name, hp.max(0)));
        if hp <= 0 {
            return Fight::Lost;
        }
    }
    Fight::Escaped
}

fn drop_item(a: &Animal) -> &'static str {
    let mut roll = OsRng.next_u32() % 100;
    for &(item, percent) in a.drops {
        if roll < percent {
            return item;
        }
        roll -= percent;
    }
    a.drops[0].0
}

pub(super) fn energy_rules(pets: &[String]) -> (f64, f64) {
    let has = |id: &str| pets.iter().any(|p| p == id);
    (if has("reindeer") { 103.0 } else { 100.0 }, if has("rabbit") { 1.01 } else { 1.0 })
}

impl GameService {
    pub(super) async fn hunt_status(&self, user: &str) -> Result<HuntStatus> {
        let pets = self.repo.pets(user).await?;
        let (max_energy, rate) = energy_rules(&pets);
        Ok(HuntStatus {
            energy: self.repo.energy(user, max_energy, rate).await?,
            max_energy,
            per_minute: rate,
            pets: ANIMALS.iter().filter(|a| pets.iter().any(|p| p == a.id)).map(|a| a.name).collect(),
            loot: self.repo.loot(user).await?,
        })
    }

    pub async fn hunt(&self, user: &str, id: &str) -> Result<HuntResult> {
        let Some(a) = ANIMALS.iter().find(|a| a.id == id) else {
            return Ok(refused("چنین حیوانی نیست"));
        };
        let player = self.repo.player(user).await?;
        let levels = match (a.group, player.village_id) {
            (false, _) => vec![player.level],
            (true, Some(v)) => self.repo.party_levels(v).await?,
            (true, None) => return Ok(refused("برای این شکار باید عضو یک دهکده باشید")),
        };
        let hp = levels.iter().map(|&l| scale(1000, l)).sum();
        let power = levels.iter().map(|&l| scale(100, l)).sum();

        let pets = self.repo.pets(user).await?;
        let (max, rate) = energy_rules(&pets);
        let female = self.repo.character(user).await?.gender.as_deref() == Some("female");
        let mut log = Vec::new();
        let (reward, ok, text) = match fight(a, hp, power, female, &mut log) {
            Fight::Lost => (Reward::Nothing, false, format!("{} شما را شکست داد", a.name)),
            Fight::Escaped => (Reward::Nothing, false, format!("{} فرار کرد", a.name)),
            Fight::Won if !pets.iter().any(|p| p == a.id) && chance(a.tame) => {
                (Reward::Pet(a.id), true, format!("{} رام شد و همراه شماست", a.name))
            }
            Fight::Won => {
                let item = drop_item(a);
                (Reward::Item(item), true, format!("{} شکار شد و {item} گرفتید", a.name))
            }
        };
        if !self.repo.save_hunt(user, COST, max, rate, reward).await? {
            return Ok(refused("انرژی کافی ندارید"));
        }
        Ok(HuntResult { ok, text, animal: a.id, log })
    }
}
