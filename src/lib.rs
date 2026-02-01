use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    if url.path().starts_with("/api/") {
        return Response::ok("hello world");
    }

    return env.assets("ASSETS")?.fetch_request(req).await;
}
