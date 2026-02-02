use std::{error::Error, fmt, time::Duration};

use jiff::Timestamp;
use worker::*;

#[derive(Clone, Copy, Debug)]
pub struct AuthToken {
    id: i64,
    access_level: AccessLevel,
    time_created: Timestamp,
    expiry_time: Timestamp,
}
impl AuthToken {
    pub fn id(&self) -> i64 {
        self.id
    }
    pub fn access_level(&self) -> AccessLevel {
        self.access_level
    }
    pub fn time_created(&self) -> Timestamp {
        self.time_created
    }
    pub fn expiry_time(&self) -> Timestamp {
        self.expiry_time
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AccessLevel {
    Kiosk,
    Admin,
}
impl AccessLevel {
    pub fn to_string(&self) -> String {
        match self {
            AccessLevel::Kiosk => "Kiosk".to_owned(),
            AccessLevel::Admin => "Admin".to_owned(),
        }
    }
}

#[derive(Debug)]
pub enum AuthenticationErrors {
    IncorrectPassword,
    WorkerError(worker::Error),
}
impl fmt::Display for AuthenticationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthenticationErrors::IncorrectPassword => write!(f, "Incorrect password entered",),
            AuthenticationErrors::WorkerError(err) => err.fmt(f),
        }
    }
}
impl Error for AuthenticationErrors {}

impl From<worker::Error> for AuthenticationErrors {
    fn from(err: worker::Error) -> AuthenticationErrors {
        AuthenticationErrors::WorkerError(err)
    }
}

pub async fn get_auth_token(password: &str, env: Env) -> Result<AuthToken, AuthenticationErrors> {
    let access_level = match password {
        "8248" => AccessLevel::Kiosk,
        "admin" => AccessLevel::Admin,
        _ => return Err(AuthenticationErrors::IncorrectPassword),
    };
    let db = env.d1("worker_test")?;

    let id = generate_session_id_not_in_use(&db).await?;

    Ok(AuthToken {
        id,
        access_level,
        time_created: Timestamp::now(),
        expiry_time: Timestamp::now()
            .saturating_add(Duration::from_secs(30))
            .unwrap(),
    })
}

async fn generate_session_id_not_in_use(db: &D1Database) -> Result<i64, AuthenticationErrors> {
    loop {
        let id: i64 = rand::random();

        let query = query!(
            &db,
            "SELECT SessionId FROM SessionKeys WHERE SessionId = ?1",
            &id.to_string()
        )?;
        let out = query.run().await?;

        if out.results::<i64>()?.len() == 0 {
            return Ok(id);
        }
    }
}
