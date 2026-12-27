use super::{Repository, Result};

#[derive(sqlx::FromRow)]
pub struct Character {
    pub gender: Option<String>,
    pub strength: i32,
    pub dexterity: i32,
    pub knowledge: i32,
    pub stamina: i32,
    pub job: Option<String>,
    pub declined: String,
}

impl Repository {
    pub async fn character(&self, username: &str) -> Result<Character> {
        sqlx::query_as(
            "SELECT p.Gender AS gender, p.Strength AS strength, p.Dexterity AS dexterity,
             p.Knowledge AS knowledge, p.Stamina AS stamina, p.Job AS job,
             COALESCE((SELECT CONCAT(GROUP_CONCAT(d.Job), ',') FROM DeclinedJobs d
                       WHERE d.IdPlayers = p.Id), '') AS declined
             FROM Players p WHERE p.Username = ?")
            .bind(username).fetch_one(&self.db).await
    }

    pub async fn set_gender(&self, username: &str, gender: &str) -> Result<bool> {
        super::done(sqlx::query("CALL set_gender(?, ?)")
            .bind(username).bind(gender).execute(&self.db).await)
    }

    pub async fn train(&self, username: &str, skill: &str, cost: f64, max: f64,
                       per_minute: f64) -> Result<bool> {
        super::done(sqlx::query("CALL train_skill(?, ?, ?, ?, ?)")
            .bind(username).bind(skill).bind(cost).bind(max).bind(per_minute)
            .execute(&self.db).await)
    }

    pub async fn take_job(&self, username: &str, job: &str, min: i32) -> Result<bool> {
        super::done(sqlx::query("CALL take_job(?, ?, ?)")
            .bind(username).bind(job).bind(min).execute(&self.db).await)
    }

    pub async fn decline_job(&self, username: &str, job: &str) -> Result<()> {
        sqlx::query("CALL decline_job(?, ?)").bind(username).bind(job).execute(&self.db).await?;
        Ok(())
    }
}
