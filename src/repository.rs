use sqlx::MySqlPool;

pub mod admin;
pub mod character;
pub mod hunting;

fn done<T>(r: std::result::Result<T, sqlx::Error>) -> std::result::Result<bool, sqlx::Error> {
    match r {
        Ok(_) => Ok(true),
        Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("45000") => Ok(false),
        Err(e) => Err(e),
    }
}

type Result<T> = std::result::Result<T, sqlx::Error>;

#[derive(sqlx::FromRow)]
pub struct Player {
    pub nickname: String,
    pub xp: i32,
    pub level: i32,
    pub village_id: Option<i32>,
    pub is_outlaw: i64,
}

#[derive(sqlx::FromRow)]
pub struct Village {
    pub village_id: i32,
    pub name: String,
    pub members: i64,
    pub capacity: i32,
}

#[derive(sqlx::FromRow)]
pub struct Role {
    pub is_admin: i64,
    pub is_staff: i64,
}

pub type Row = (String, i64);

#[derive(Clone)]
pub struct Repository {
    db: MySqlPool,
}

impl Repository {
    pub async fn connect(url: &str) -> Result<Self> {
        Ok(Self { db: MySqlPool::connect(url).await? })
    }


    pub async fn player(&self, username: &str) -> Result<Player> {
        sqlx::query_as(
            "SELECT Nickname AS nickname, Xp AS xp, Level AS level, IdVillages AS village_id, CAST(IsOutlaw AS SIGNED) AS is_outlaw FROM Players WHERE Username = ?")
            .bind(username).fetch_one(&self.db).await
    }

    pub async fn role(&self, username: &str) -> Result<Option<Role>> {
        sqlx::query_as(
            "SELECT CAST(Role = 'admin' AS SIGNED) AS is_admin, CAST(Role <> 'player' AS SIGNED) AS is_staff FROM Players WHERE Username = ?")
            .bind(username).fetch_optional(&self.db).await
    }

    pub async fn credentials(&self, username: &str) -> Result<Option<(String, String)>> {
        sqlx::query_as("SELECT Username, PasswordHash FROM Players WHERE Username = ?")
            .bind(username).fetch_optional(&self.db).await
    }

    pub async fn resources(&self) -> Result<Vec<String>> {
        sqlx::query_scalar("SELECT Name FROM Resources ORDER BY Id").fetch_all(&self.db).await
    }

    pub async fn villages(&self) -> Result<Vec<Village>> {
        sqlx::query_as(
            "SELECT Id AS village_id, Name AS name, CAST(Members AS SIGNED) AS members, Capacity AS capacity FROM VillageList")
            .fetch_all(&self.db).await
    }

    pub async fn inventory(&self, username: &str) -> Result<Vec<Row>> {
        sqlx::query_as(
            "SELECT r.Name, CAST(i.Quantity AS SIGNED) FROM Inventory i JOIN Resources r ON r.Id = i.IdResources JOIN Players p ON p.Id = i.IdPlayers WHERE p.Username = ?")
            .bind(username).fetch_all(&self.db).await
    }

    pub async fn warehouse(&self, village_id: i32) -> Result<Vec<Row>> {
        sqlx::query_as(
            "SELECT r.Name, CAST(w.Quantity AS SIGNED) FROM Warehouse w JOIN Resources r ON r.Id = w.IdResources WHERE w.IdVillages = ?")
            .bind(village_id).fetch_all(&self.db).await
    }

    pub async fn warehouse_history(&self, village_id: i32) -> Result<Vec<Row>> {
        sqlx::query_as(
            "SELECT CONCAT(r.Name, ' | ', DATE_FORMAT(l.ChangedAt, '%Y-%m-%d %H:%i')), CAST(l.NewQuantity - l.OldQuantity AS SIGNED) FROM WarehouseLog l JOIN Warehouse w ON w.Id = l.IdWarehouse JOIN Resources r ON r.Id = w.IdResources WHERE w.IdVillages = ? ORDER BY l.Id DESC LIMIT 10")
            .bind(village_id).fetch_all(&self.db).await
    }

    pub async fn top_contributors(&self, village_id: i32) -> Result<Vec<Row>> {
        sqlx::query_as(
            "SELECT p.Nickname, CAST(SUM(c.Quantity) AS SIGNED) AS total FROM Contributions c JOIN Players p ON p.Id = c.IdPlayers WHERE c.IdVillages = ? GROUP BY p.Id, p.Nickname ORDER BY total DESC LIMIT 5")
            .bind(village_id).fetch_all(&self.db).await
    }

    pub async fn leaderboard(&self) -> Result<Vec<Row>> {
        sqlx::query_as("SELECT Nickname, CAST(Xp AS SIGNED) FROM Players ORDER BY Xp DESC LIMIT 10")
            .fetch_all(&self.db).await
    }


    pub async fn register_player(&self, username: &str, nickname: &str, hash: &str) -> Result<()> {
        sqlx::query("CALL register_player(?, ?, ?)")
            .bind(username).bind(nickname).bind(hash).execute(&self.db).await?;
        Ok(())
    }

    pub async fn do_activity(&self, username: &str, resource: &str, cost: f64, max: f64,
                             per_minute: f64) -> Result<()> {
        sqlx::query("CALL do_activity(?, ?, ?, ?, ?)")
            .bind(username).bind(resource).bind(cost).bind(max).bind(per_minute)
            .execute(&self.db).await?;
        Ok(())
    }

    pub async fn donate(&self, username: &str, resource: &str, quantity: Option<i32>) -> Result<()> {
        sqlx::query("CALL donate_to_warehouse(?, ?, ?)")
            .bind(username).bind(resource).bind(quantity).execute(&self.db).await?;
        Ok(())
    }

    pub async fn join_village(&self, username: &str, village_id: i32) -> Result<()> {
        sqlx::query("CALL join_village(?, ?)")
            .bind(username).bind(village_id).execute(&self.db).await?;
        Ok(())
    }

    pub async fn choose_outlaw(&self, username: &str) -> Result<()> {
        sqlx::query("CALL choose_outlaw(?)").bind(username).execute(&self.db).await?;
        Ok(())
    }

    pub async fn rename_player(&self, username: &str, nickname: &str) -> Result<()> {
        sqlx::query("CALL rename_player(?, ?)")
            .bind(username).bind(nickname).execute(&self.db).await?;
        Ok(())
    }

    pub async fn create_village(&self, name: &str, username: &str, is_admin: bool) -> Result<()> {
        sqlx::query("CALL create_village(?, ?, ?)")
            .bind(name).bind(username).bind(is_admin).execute(&self.db).await?;
        Ok(())
    }

    pub async fn removable_players(&self) -> Result<Vec<(String, String)>> {
        sqlx::query_as("SELECT Username, Nickname FROM Players WHERE Role <> 'admin' ORDER BY Username")
            .fetch_all(&self.db).await
    }

    pub async fn delete_player(&self, username: &str) -> Result<()> {
        sqlx::query("CALL delete_player(?)").bind(username).execute(&self.db).await?;
        Ok(())
    }

    pub async fn delete_village(&self, village_id: i32) -> Result<()> {
        sqlx::query("CALL delete_village(?)").bind(village_id).execute(&self.db).await?;
        Ok(())
    }
}
