use worker::*;

use crate::server::auth_token::{AuthToken, AuthenticationErrors};

mod auth_token;

pub async fn api(_req: Request, env: Env, _context: Context) -> Result<Response> {
    let db = env.d1("worker_test")?;
    let x = match auth_token::get_auth_token("admin", &db).await {
        Ok(token) => Some(token),
        Err(err) => match err {
            AuthenticationErrors::IncorrectPassword => None,
            AuthenticationErrors::WorkerError(err) => return Err(err),
        },
    };

    x.unwrap()
        .add_to_database(&env.d1("worker_test").unwrap())
        .await?;
    let fetched_token = AuthToken::get_token_from_database(x.unwrap().id(), &db)
        .await
        .unwrap();
    assert_eq!(x.unwrap(), fetched_token.unwrap());

    match x {
        Some(token) => Response::ok(format!(
            "Id: {}, AccessLevel: {}, TimeCreated: {}, Expiration: {}",
            token.id().to_string(),
            token.access_level().to_string(),
            token.time_created().to_string(),
            token.expiry_time().to_string()
        )),
        None => Response::ok("Bad password"),
    }
}
