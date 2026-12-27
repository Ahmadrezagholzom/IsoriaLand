use super::{hunting::energy_rules, GameService, Result};
pub use crate::repository::character::Character;

pub const ACTIVITY_COST: f64 = 5.0;
pub const TRAIN_COST: f64 = 10.0;
pub const JOB_LEVEL: i32 = 50;

pub const SKILLS: [(&str, &str, &str); 4] = [
    ("strength", "قدرت", "جنگجو"),
    ("dexterity", "مهارت", "شکارچی"),
    ("knowledge", "دانش", "کیمیاگر"),
    ("stamina", "استقامت", "کشاورز"),
];

pub fn level_of(c: &Character, id: &str) -> i32 {
    match id {
        "strength" => c.strength,
        "dexterity" => c.dexterity,
        "knowledge" => c.knowledge,
        _ => c.stamina,
    }
}

pub fn train_cost(c: &Character, id: &str) -> f64 {
    if c.job.as_deref() == Some(id) { TRAIN_COST * 0.8 } else { TRAIN_COST }
}

fn column(id: &str) -> Option<&'static str> {
    SKILLS.iter().find(|s| s.0 == id).map(|s| s.0)
}

fn answer(ok: bool, yes: &str, no: &str) -> (bool, String) {
    (ok, if ok { yes } else { no }.to_string())
}

impl GameService {
    pub async fn set_gender(&self, user: &str, gender: &str) -> Result<(bool, String)> {
        let ok = matches!(gender, "male" | "female") && self.repo.set_gender(user, gender).await?;
        Ok(answer(ok, "جنسیت ثبت شد", "انتخاب جنسیت ممکن نیست"))
    }

    pub async fn train(&self, user: &str, id: &str) -> Result<(bool, String)> {
        let Some(col) = column(id) else { return Ok(answer(false, "", "مهارت نامعتبر")) };
        let c = self.repo.character(user).await?;
        let (max, rate) = energy_rules(&self.repo.pets(user).await?);
        let ok = self.repo.train(user, col, train_cost(&c, col), max, rate).await?;
        Ok(answer(ok, "مهارت یک سطح بالا رفت", "انرژی کافی ندارید"))
    }

    pub async fn choose_job(&self, user: &str, id: &str, accept: bool) -> Result<(bool, String)> {
        let Some(col) = column(id) else { return Ok(answer(false, "", "شغل نامعتبر")) };
        if !accept {
            self.repo.decline_job(user, col).await?;
            return Ok(answer(true, "پیشنهاد رد شد", ""));
        }
        let ok = self.repo.take_job(user, col, JOB_LEVEL).await?;
        Ok(answer(ok, "شغل جدید مبارک", "شرایط این شغل را ندارید"))
    }
}
