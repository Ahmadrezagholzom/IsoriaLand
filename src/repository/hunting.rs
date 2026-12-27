use super::{Repository, Result, Row};

pub enum Reward<'a> {
    Nothing,
    Item(&'a str),
    Pet(&'a str),
}

impl Repository {
    pub async fn pets(&self, username: &str) -> Result<Vec<String>> {
        sqlx::query_scalar("SELECT a.Name FROM Pets t JOIN Animals a ON a.Id = t.IdAnimals JOIN Players p ON p.Id = t.IdPlayers WHERE p.Username = ?")
            .bind(username).fetch_all(&self.db).await
    }

    pub async fn loot(&self, username: &str) -> Result<Vec<Row>> {
        sqlx::query_as(
            "SELECT i.Name, CAST(l.Quantity AS SIGNED) FROM Loot l JOIN Items i ON i.Id = l.IdItems JOIN Players p ON p.Id = l.IdPlayers WHERE p.Username = ?")
            .bind(username).fetch_all(&self.db).await
    }

    pub async fn energy(&self, username: &str, max: f64, per_minute: f64) -> Result<f64> {
        sqlx::query_scalar(
            "SELECT current_energy(Energy, EnergyAt, ?, ?) FROM Players WHERE Username = ?")
            .bind(max).bind(per_minute).bind(username).fetch_one(&self.db).await
    }

    pub async fn party_levels(&self, village_id: i32) -> Result<Vec<i32>> {
        sqlx::query_scalar("SELECT Level FROM Players WHERE IdVillages = ?")
            .bind(village_id).fetch_all(&self.db).await
    }

    pub async fn save_hunt(&self, username: &str, cost: f64, max: f64, per_minute: f64,
                           reward: Reward<'_>) -> Result<bool> {
        let (kind, name) = match reward {
            Reward::Nothing => ("none", ""),
            Reward::Item(item) => ("item", item),
            Reward::Pet(animal) => ("pet", animal),
        };
        super::done(sqlx::query("CALL save_hunt(?, ?, ?, ?, ?, ?)")
            .bind(username).bind(cost).bind(max).bind(per_minute).bind(kind).bind(name)
            .execute(&self.db).await)
    }
}
