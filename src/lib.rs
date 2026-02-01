use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    return env.assets("ASSETS").unwrap().fetch_request(req).await;
    // Response::ok("hello world")
}
