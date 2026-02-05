use std::{error::Error, fmt::Display, string::FromUtf8Error};

use worker::*;

use crate::server::auth_token::{AuthToken, AuthenticationErrors};

mod auth_token;

#[derive(Clone, Debug, serde::Deserialize)]
struct ExpectedPasswordFormat {
    password: String,
}

#[derive(Clone, Debug)]
enum PasswordFormatErrors {
    DoesntContainPassword,
    ToManyParameters,
    BadEncoding,
}
impl From<FromUtf8Error> for PasswordFormatErrors {
    fn from(_value: FromUtf8Error) -> Self {
        return PasswordFormatErrors::BadEncoding;
    }
}
#[expect(
    clippy::manual_let_else,
    reason = "It makes the code hard to read here"
)]
impl TryFrom<Option<&str>> for ExpectedPasswordFormat {
    type Error = PasswordFormatErrors;
    fn try_from(value: Option<&str>) -> std::result::Result<Self, Self::Error> {
        let value = match value {
            Some(value) => value,
            None => return Err(PasswordFormatErrors::DoesntContainPassword),
        };
        if value.contains('&') {
            return Err(PasswordFormatErrors::ToManyParameters);
        }
        match value.split_once('=') {
            None => return Err(PasswordFormatErrors::DoesntContainPassword),
            Some(param) => {
                if param.0 != "password" {
                    return Err(PasswordFormatErrors::DoesntContainPassword);
                }
                return Ok(ExpectedPasswordFormat {
                    password: urlencoding::decode(param.1)?.to_string(),
                });
            }
        };
    }
}
impl Display for PasswordFormatErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return match self {
            PasswordFormatErrors::DoesntContainPassword => write!(f, "No password provided"),
            PasswordFormatErrors::ToManyParameters => write!(f, "Too many parameters"),
            PasswordFormatErrors::BadEncoding => write!(f, "Invalid password encoding"),
        };
    }
}
impl Error for PasswordFormatErrors {}

pub async fn api(req: Request, env: Env, _context: Context) -> Result<Response> {
    let db = env.d1("worker_test")?;
    let password: ExpectedPasswordFormat = req.url()?.query().try_into().unwrap();

    console_log!("{:?}", password);

    let x = match auth_token::get_auth_token(&password.password, &db).await {
        Ok(token) => token,
        Err(err) => match err {
            AuthenticationErrors::IncorrectPassword => return Response::ok(err.to_string()),
            AuthenticationErrors::WorkerError(err) => return Err(err),
        },
    };

    x.add_to_database(&env.d1("worker_test").unwrap()).await?;
    let fetched_token = AuthToken::get_token_from_database(x.id(), &db)
        .await
        .unwrap();
    assert_eq!(x, fetched_token.unwrap());

    return Response::ok(format!(
        "Id: {}, AccessLevel: {}, TimeCreated: {}, Expiration: {}",
        x.id(),
        x.access_level(),
        x.time_created(),
        x.expiry_time(),
    ));
}
