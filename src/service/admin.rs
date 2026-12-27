use super::{GameService, Result, Row};

pub struct Overview {
    pub counts: (i64, i64),
    pub villages: Vec<Row>,
    pub resources: Vec<String>,
    pub items: Vec<String>,
    pub log: Vec<String>,
}

impl GameService {
    pub async fn is_admin(&self, user: &str) -> bool {
        matches!(self.repo.role(user).await, Ok(Some(r)) if r.is_admin == 1)
    }

    pub async fn overview(&self, page: u32) -> Result<Overview> {
        Ok(Overview {
            counts: self.repo.counts().await?,
            villages: self.repo.village_page(page).await?,
            resources: self.repo.resources().await?,
            items: self.repo.items().await?,
            log: self.repo.admin_log().await?,
        })
    }

    pub async fn belongings(&self, user: &str) -> Result<Vec<Row>> {
        let mut all = self.repo.inventory(user).await?;
        all.extend(self.repo.loot(user).await?);
        Ok(all)
    }

    pub async fn admin_action(&self, admin: &str, action: &str, a: &str, b: &str, n: Option<i32>) -> Result {
        Ok(self.repo.admin_action(admin, action, a, b, n).await?)
    }

    pub async fn broadcast(&self) -> Option<String> {
        self.repo.latest_message().await.ok().flatten()
    }

    pub async fn buildings(&self, user: &str) -> Result<Vec<(i32, String, i64)>> {
        Ok(self.repo.buildings(user).await?)
    }

    pub async fn build(&self, user: &str, id: i32) -> Result {
        Ok(self.repo.build(user, id).await?)
    }
}
