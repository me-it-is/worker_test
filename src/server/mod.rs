use worker::*;

use crate::server::auth_token::AuthenticationErrors;

mod auth_token;

pub async fn api(req: Request, env: Env, context: Context) -> Result<Response> {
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
