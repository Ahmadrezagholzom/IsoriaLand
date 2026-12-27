use super::{Repository, Result, Row};

impl Repository {
    pub async fn admin_action(&self, admin: &str, action: &str, a: &str, b: &str, n: Option<i32>) -> Result<()> {
        sqlx::query("CALL admin_action(?, ?, ?, ?, ?)")
            .bind(admin).bind(action).bind(a).bind(b).bind(n).execute(&self.db).await?;
        Ok(())
    }

    pub async fn counts(&self) -> Result<(i64, i64)> {
        sqlx::query_as("SELECT (SELECT COUNT(*) FROM Players), (SELECT COUNT(*) FROM Villages)")
            .fetch_one(&self.db).await
    }

    pub async fn village_page(&self, page: u32) -> Result<Vec<Row>> {
        sqlx::query_as("SELECT CONCAT(Id, ' - ', Name), CAST(Members AS SIGNED) FROM VillageList
                        ORDER BY Id LIMIT 10 OFFSET ?")
            .bind(i64::from(page.saturating_sub(1)) * 10).fetch_all(&self.db).await
    }

    pub async fn latest_message(&self) -> Result<Option<String>> {
        sqlx::query_scalar("SELECT Body FROM Messages ORDER BY Id DESC LIMIT 1").fetch_optional(&self.db).await
    }

    pub async fn admin_log(&self) -> Result<Vec<String>> {
        sqlx::query_scalar("SELECT Action FROM AdminLog ORDER BY Id DESC LIMIT 10").fetch_all(&self.db).await
    }

    pub async fn items(&self) -> Result<Vec<String>> {
        sqlx::query_scalar("SELECT Name FROM Items ORDER BY Name").fetch_all(&self.db).await
    }

    pub async fn buildings(&self, username: &str) -> Result<Vec<(i32, String, i64)>> {
        sqlx::query_as(
            "SELECT b.Id, CONCAT(b.Name, ' (', b.Cost, ' ', r.Name, ')'),
             CAST(EXISTS (SELECT 1 FROM VillageBuildings v JOIN Players p ON p.IdVillages = v.IdVillages
                          WHERE v.IdBuildings = b.Id AND p.Username = ?) AS SIGNED)
             FROM Buildings b JOIN Resources r ON r.Id = b.IdResources ORDER BY b.Id")
            .bind(username).fetch_all(&self.db).await
    }

    pub async fn build(&self, username: &str, id: i32) -> Result<()> {
        sqlx::query("CALL build(?, ?)").bind(username).bind(id).execute(&self.db).await?;
        Ok(())
    }
}
