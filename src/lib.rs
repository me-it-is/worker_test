#![warn(clippy::all, clippy::pedantic)]
use worker::*;

mod server;

#[event(fetch)]
async fn fetch(req: Request, env: Env, context: Context) -> Result<Response> {
    let url = req.url()?;
    if url.path().starts_with("/api/") {
        return server::api(req, env, context).await;
    }

    return env.assets("ASSETS")?.fetch_request(req).await;
}
