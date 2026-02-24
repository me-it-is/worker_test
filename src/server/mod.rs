use worker::*;

use crate::server::{
    auth_token::{AuthToken, AuthTokenSQLRepresentation},
    password::ExpectedPasswordFormat,
    student_record::{StudentRecord, StudentRecordFetchingErrors},
};

mod auth_token;
mod password;
mod student_record;

pub async fn api(req: Request, env: Env, _context: Context) -> Result<Response> {
    return match req.url()?.path() {
        "/api/getAuthToken" => create_auth_token(req, env).await,
        "/api/studentRecord" => match student_record(req, env).await {
            Ok(record) => Ok(record),
            Err(err) => return err.into(),
        },
        _ => Ok(Response::error("endpoint not found", 404).expect("404 is in the 400-599 range")),
    };
}

async fn create_auth_token(req: Request, env: Env) -> Result<Response> {
    let db = env.d1("worker_test")?;
    let password: ExpectedPasswordFormat = match req.url()?.query().try_into() {
        Ok(password) => password,
        Err(err) => return err.into(),
    };

    let token = match auth_token::get_auth_token(&password.password, &db).await {
        Ok(token) => token,
        Err(err) => return err.into(),
    };

    token.add_to_database(&db).await?;

    return Response::from_json::<AuthTokenSQLRepresentation>(&token.into());
}

async fn student_record(req: Request, env: Env) -> Result<Response, StudentRecordFetchingErrors> {
    let db = env.d1("worker_test")?;
    let student_id: i32 = rand::random();
    let record = StudentRecord::new(
        student_id as i64,
        "This is conner\'); DROP TABLE Students; CREATE TABLE IF NOT EXISTS Students (SchoolId INTEGER PRIMARY KEY, Name TEXT); INSERT INTO Students (SchoolId, Name) VALUES (1, \'".to_string(),
    );
    record.add_to_database(&db).await?;
    let musturd = StudentRecord::get_from_database(record.school_id(), &db)
        .await?
        .unwrap();

    return Ok(Response::ok(musturd.to_string())?);
}
