use crate::repository::{Player, Repository};
pub use crate::repository::{Row, Village};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use std::fmt;

pub mod admin;
pub mod character;
pub mod hunting;

const OUTLAW_MIN_LEVEL: i32 = 3;

pub struct Error(sqlx::Error);

impl Error {
    pub fn message(&self) -> String {
        match &self.0 {
            sqlx::Error::Database(e) if e.is_unique_violation() => "این نام قبلاً ثبت شده است".to_string(),
            sqlx::Error::Database(e) => e.message().to_string(),
            _ => "خطا در ارتباط با دیتابیس".to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        Self(e)
    }
}

pub type Result<T = ()> = std::result::Result<T, Error>;

pub struct VillageInfo {
    pub warehouse: Vec<Row>,
    pub history: Vec<Row>,
    pub contributors: Vec<Row>,
}

pub enum Membership {
    Member(VillageInfo),
    Free { villages: Vec<Village>, is_outlaw: bool, can_be_outlaw: bool },
}

pub struct Dashboard {
    pub player: Player,
    pub resources: Vec<String>,
    pub inventory: Vec<Row>,
    pub membership: Membership,
    pub can_create_village: bool,
    pub deletable: Option<Vec<Village>>,
    pub players: Option<Vec<(String, String)>>,
    pub leaderboard: Vec<Row>,
    pub hunting: hunting::HuntStatus,
    pub character: character::Character,
}

#[derive(Clone)]
pub struct GameService {
    repo: Repository,
}

impl GameService {
    pub fn new(repo: Repository) -> Self {
        Self { repo }
    }

    pub async fn dashboard(&self, username: &str) -> Result<Dashboard> {
        let player = self.repo.player(username).await?;
        let membership = match player.village_id {
            Some(v) => Membership::Member(VillageInfo {
                warehouse: self.repo.warehouse(v).await?,
                history: self.repo.warehouse_history(v).await?,
                contributors: self.repo.top_contributors(v).await?,
            }),
            None => {
                let is_outlaw = player.is_outlaw == 1;
                Membership::Free {
                    villages: self.repo.villages().await?,
                    is_outlaw,
                    can_be_outlaw: !is_outlaw && player.level >= OUTLAW_MIN_LEVEL,
                }
            }
        };
        let role = self.repo.role(username).await?;
        let is_admin = role.as_ref().is_some_and(|r| r.is_admin == 1);
        let can_create_village = role.as_ref().is_some_and(|r| r.is_staff == 1);
        let deletable = if is_admin { Some(self.repo.villages().await?) } else { None };

        let players = if is_admin { Some(self.repo.removable_players().await?) } else { None };

        Ok(Dashboard {
            players,
            character: self.repo.character(username).await?,
            hunting: self.hunt_status(username).await?,
            resources: self.repo.resources().await?,
            inventory: self.repo.inventory(username).await?,
            leaderboard: self.repo.leaderboard().await?,
            player,
            membership,
            can_create_village,
            deletable,
        })
    }

    pub async fn register(&self, username: &str, nickname: &str, password: &str) -> Option<Result> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default().hash_password(password.as_bytes(), &salt).ok()?.to_string();
        Some(self.repo.register_player(username, nickname, &hash).await.map_err(Error::from))
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Option<String> {
        let (name, hash) = self.repo.credentials(username).await.ok()??;
        let hash = PasswordHash::new(&hash).ok()?;
        Argon2::default().verify_password(password.as_bytes(), &hash).ok()?;
        Some(name)
    }

    pub async fn do_activity(&self, user: &str, resource: &str) -> Result {
        let (max, rate) = hunting::energy_rules(&self.repo.pets(user).await?);
        Ok(self.repo.do_activity(user, resource, character::ACTIVITY_COST, max, rate).await?)
    }

    pub async fn donate(&self, user: &str, resource: &str, quantity: Option<i32>) -> Result {
        Ok(self.repo.donate(user, resource, quantity).await?)
    }

    pub async fn join_village(&self, user: &str, village_id: i32) -> Result {
        Ok(self.repo.join_village(user, village_id).await?)
    }

    pub async fn choose_outlaw(&self, user: &str) -> Result {
        Ok(self.repo.choose_outlaw(user).await?)
    }

    pub async fn rename(&self, user: &str, nickname: &str) -> Result {
        Ok(self.repo.rename_player(user, nickname).await?)
    }

    pub async fn create_village(&self, user: &str, name: &str) -> Option<Result> {
        let role = self.repo.role(user).await.ok()??;
        if role.is_staff != 1 {
            return None;
        }
        let r = self.repo.create_village(name, user, role.is_admin == 1).await;
        Some(r.map_err(Error::from))
    }

    pub async fn is_deleted(&self, user: &str) -> bool {
        matches!(self.repo.role(user).await, Ok(None))
    }

    pub async fn delete_player(&self, admin: &str, target: &str) -> Option<Result> {
        let role = self.repo.role(admin).await.ok()??;
        if role.is_admin != 1 {
            return None;
        }
        Some(self.repo.delete_player(target).await.map_err(Error::from))
    }

    pub async fn delete_village(&self, user: &str, village_id: i32) -> Option<Result> {
        let role = self.repo.role(user).await.ok()??;
        if role.is_admin != 1 {
            return None;
        }
        Some(self.repo.delete_village(village_id).await.map_err(Error::from))
    }
}
