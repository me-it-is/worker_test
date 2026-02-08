use std::{
    error::Error,
    fmt::{self, Display},
    time::Duration,
};

use jiff::Timestamp;
use worker::*;
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[expect(
    nonstandard_style,
    reason = "The names must match the names of the columns in the SQL database"
)]
pub struct AuthTokenSQLRepresentation {
    SessionId: i64,
    AccessLevel: String,
    TimeCreated: i64,
    ExpiryTime: i64,
}
impl From<AuthToken> for AuthTokenSQLRepresentation {
    fn from(token: AuthToken) -> AuthTokenSQLRepresentation {
        return AuthTokenSQLRepresentation {
            SessionId: token.id,
            AccessLevel: token.access_level.to_string(),
            TimeCreated: token.time_created.as_second(),
            ExpiryTime: token.expiry_time.as_second(),
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuthToken {
    id: i64,
    access_level: AccessLevel,
    time_created: Timestamp,
    expiry_time: Timestamp,
}
impl AuthToken {
    pub fn id(&self) -> i64 {
        return self.id;
    }
    pub fn access_level(&self) -> AccessLevel {
        return self.access_level;
    }
    pub fn time_created(&self) -> Timestamp {
        return self.time_created;
    }
    pub fn expiry_time(&self) -> Timestamp {
        return self.expiry_time;
    }

    pub async fn verify(&self, db: &D1Database) -> Result<bool, AuthTokenFetchingErrors> {
        if self.time_created < Timestamp::now() || self.expiry_time > Timestamp::now() {
            let token_from_db = AuthToken::get_token_from_database(self.id, db).await?;
            let token_from_db = match token_from_db {
                Some(token) => token,
                // The token has already been deleated from the database
                None => return Ok(false),
            };
            if &token_from_db != self {
                // A new token with the same id has been created sense this token has expired
                return Ok(false);
            }

            query!(db, "DELETE FROM SessionKeys WHERE id=?1", self.id)?;
            return Ok(false);
        }
        return Ok(true);
    }

    pub async fn add_to_database(&self, db: &D1Database) -> Result<()> {
        query!(db,
        format!("INSERT INTO SessionKeys (SessionId, AccessLevel, TimeCreated, ExpiryTime) Values ({}, \'{}\', {}, {})",
        self.id,
        self.access_level.to_string(),
        self.time_created.as_second(),
        self.expiry_time.as_second()))
        .run().await?;

        return Ok(());
    }
    pub async fn get_token_from_database(
        id: i64,
        db: &D1Database,
    ) -> Result<Option<AuthToken>, AuthTokenFetchingErrors> {
        let query_out: Vec<AuthTokenSQLRepresentation> =
            query!(db, "SELECT * FROM SessionKeys WHERE SessionId=?1", id)?
                .run()
                .await?
                .results()?;

        if query_out.len() > 1 {
            return Err(AuthTokenFetchingErrors::MultipleTokens);
        } else if query_out.is_empty() {
            return Ok(None);
        }
        return Ok(Some(AuthToken::try_from(query_out[0].clone())?));
    }
}

#[derive(Clone, Debug)]
pub enum AuthTokenConversionErrs {
    InvalidAccessLevel(String),
    InvalidTimeStamp(i64),
}
impl fmt::Display for AuthTokenConversionErrs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuthTokenConversionErrs::InvalidAccessLevel(string) => {
                return write!(f, "Access level {string} is not known");
            }
            &AuthTokenConversionErrs::InvalidTimeStamp(time_stamp) => {
                return write!(f, "Time stamp {time_stamp} is invalid");
            }
        }
    }
}
impl Error for AuthTokenConversionErrs {}
impl TryFrom<AuthTokenSQLRepresentation> for AuthToken {
    type Error = AuthTokenConversionErrs;
    fn try_from(token: AuthTokenSQLRepresentation) -> Result<AuthToken, Self::Error> {
        return Ok(AuthToken {
            id: token.SessionId,
            access_level: match AccessLevel::from_str(token.AccessLevel.as_str()) {
                Some(token) => token,
                None => {
                    return Err(AuthTokenConversionErrs::InvalidAccessLevel(
                        token.AccessLevel,
                    ))
                }
            },
            time_created: match Timestamp::from_second(token.TimeCreated) {
                Ok(val) => val,
                Err(_) => return Err(AuthTokenConversionErrs::InvalidTimeStamp(token.TimeCreated)),
            },
            expiry_time: match Timestamp::from_second(token.ExpiryTime) {
                Ok(val) => val,
                Err(_) => return Err(AuthTokenConversionErrs::InvalidTimeStamp(token.ExpiryTime)),
            },
        });
    }
}
impl From<AuthTokenConversionErrs> for Result<worker::Response, worker::Error> {
    fn from(value: AuthTokenConversionErrs) -> Self {
        return Ok(Response::error(value.to_string(), 500).expect("500 is in the 400-599 range"));
    }
}

#[derive(Debug)]
pub enum AuthTokenFetchingErrors {
    MultipleTokens,
    WorkerError(worker::Error),
    TokenConversionError(AuthTokenConversionErrs),
}
impl fmt::Display for AuthTokenFetchingErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return match self {
            AuthTokenFetchingErrors::MultipleTokens => {
                write!(f, "Multiple session tokens with the same id",)
            }
            AuthTokenFetchingErrors::TokenConversionError(err) => err.fmt(f),
            AuthTokenFetchingErrors::WorkerError(err) => err.fmt(f),
        };
    }
}
impl Error for AuthenticationErrors {}
impl From<worker::Error> for AuthTokenFetchingErrors {
    fn from(err: worker::Error) -> AuthTokenFetchingErrors {
        return AuthTokenFetchingErrors::WorkerError(err);
    }
}
impl From<AuthTokenConversionErrs> for AuthTokenFetchingErrors {
    fn from(err: AuthTokenConversionErrs) -> AuthTokenFetchingErrors {
        return AuthTokenFetchingErrors::TokenConversionError(err);
    }
}
impl From<AuthTokenFetchingErrors> for Result<worker::Response, worker::Error> {
    fn from(value: AuthTokenFetchingErrors) -> Self {
        match value {
            AuthTokenFetchingErrors::WorkerError(err) => return Err(err),
            _ => {
                return Ok(
                    Response::error(value.to_string(), 500).expect("500 is in the 400-599 range")
                )
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AccessLevel {
    Kiosk,
    Admin,
}
impl Display for AccessLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return match self {
            AccessLevel::Kiosk => write!(f, "Kiosk"),
            AccessLevel::Admin => write!(f, "Admin"),
        };
    }
}
impl AccessLevel {
    pub fn from_str(str: &str) -> Option<AccessLevel> {
        return match str {
            "Kiosk" => Some(AccessLevel::Kiosk),
            "Admin" => Some(AccessLevel::Admin),
            _ => None,
        };
    }
}

#[derive(Debug)]
pub enum AuthenticationErrors {
    IncorrectPassword,
    WorkerError(worker::Error),
}
impl fmt::Display for AuthenticationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return match self {
            AuthenticationErrors::IncorrectPassword => write!(f, "Incorrect password entered",),
            AuthenticationErrors::WorkerError(err) => err.fmt(f),
        };
    }
}
impl Error for AuthTokenFetchingErrors {}

impl From<worker::Error> for AuthenticationErrors {
    fn from(err: worker::Error) -> AuthenticationErrors {
        return AuthenticationErrors::WorkerError(err);
    }
}
impl From<AuthenticationErrors> for Result<worker::Response, worker::Error> {
    fn from(value: AuthenticationErrors) -> Self {
        match value {
            AuthenticationErrors::WorkerError(err) => return Err(err),
            AuthenticationErrors::IncorrectPassword => {
                return Ok(
                    Response::error(value.to_string(), 500).expect("500 is in the 400-599 range")
                )
            }
        }
    }
}

pub async fn get_auth_token(
    password: &str,
    db: &D1Database,
) -> Result<AuthToken, AuthenticationErrors> {
    let access_level = match password {
        "8248" => AccessLevel::Kiosk,
        "admin" => AccessLevel::Admin,
        _ => return Err(AuthenticationErrors::IncorrectPassword),
    };

    let id = generate_session_id_not_in_use(db).await?;

    return Ok(AuthToken {
        id,
        access_level,
        time_created: Timestamp::now().round(jiff::Unit::Second).unwrap(),
        expiry_time: Timestamp::now()
            .round(jiff::Unit::Second)
            .unwrap()
            .saturating_add(Duration::from_secs(30))
            .unwrap(),
    });
}
#[derive(Clone, Debug, serde::Deserialize)]
#[expect(
    nonstandard_style,
    unused,
    reason = "The name must match the SQL database.
    It is unused because we dont care about the data we deserialize from the db just if it exists"
)]
struct IdFromSQL {
    SessionId: i64,
}
async fn session_id_in_use(id: i64, db: &D1Database) -> Result<bool> {
    let query = query!(
        &db,
        "SELECT SessionId FROM SessionKeys WHERE SessionId = ?1",
        &id.to_string()
    )?;
    let out = query.run().await?;
    return Ok(!out.results::<IdFromSQL>()?.is_empty());
}

const MAX_SAFE_INT: i64 = (2_i64.pow(53)) - 1;
const MIN_SAFE_INT: i64 = -((2_i64.pow(53)) - 1);

async fn generate_session_id_not_in_use(db: &D1Database) -> Result<i64> {
    loop {
        let id: i64 = rand::random_range(MIN_SAFE_INT..MAX_SAFE_INT);

        if !session_id_in_use(id, db).await? {
            return Ok(id);
        }
    }
}
