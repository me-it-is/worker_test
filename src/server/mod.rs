use worker::*;

pub async fn api(req: Request, env: Env, context: Context) -> Result<Response> {
    Response::ok("hello world")
}
