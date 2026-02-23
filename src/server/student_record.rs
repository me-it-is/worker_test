use std::fmt::Display;

use worker::{query, D1Database, Response};

#[derive(Debug)]
pub enum StudentRecordFetchingErrors {
    WorkerError(worker::Error),
    MultipleStudentRecords,
}
impl From<worker::Error> for StudentRecordFetchingErrors {
    fn from(value: worker::Error) -> Self {
        return StudentRecordFetchingErrors::WorkerError(value);
    }
}
impl From<StudentRecordFetchingErrors> for Result<worker::Response, worker::Error> {
    fn from(value: StudentRecordFetchingErrors) -> Self {
        match value {
            StudentRecordFetchingErrors::WorkerError(err) => return Err(err),
            StudentRecordFetchingErrors::MultipleStudentRecords => {
                return Ok(Response::error("Multiple students with the same id", 500)
                    .expect("500 is in the 400-599 range"))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StudentRecord {
    school_id: i64,
    name: String,
}
impl StudentRecord {
    pub fn school_id(&self) -> i64 {
        return self.school_id;
    }
    pub fn new(school_id: i64, name: String) -> Self {
        StudentRecord { school_id, name }
    }
    pub async fn add_to_database(
        &self,
        db: &D1Database,
    ) -> Result<(), StudentRecordFetchingErrors> {
        query!(
            db,
            format!(
                "INSERT INTO Students (SchoolId, Name) Values ({}, \'{}\')",
                self.school_id, self.name
            )
        )
        .run()
        .await?;

        return Ok(());
    }

    pub async fn get_from_database(
        school_id: i64,
        db: &D1Database,
    ) -> Result<Option<StudentRecord>, StudentRecordFetchingErrors> {
        let query_result: Vec<StudentRecordSQLRepresentation> =
            query!(db, "SELECT * FROM Students WHERE SchoolId=?1", school_id)?
                .run()
                .await?
                .results()?;

        if query_result.len() > 1 {
            return Err(StudentRecordFetchingErrors::MultipleStudentRecords);
        } else if query_result.is_empty() {
            return Ok(None);
        }

        return Ok(Some(query_result[0].clone().into()));
    }
}
impl From<StudentRecordSQLRepresentation> for StudentRecord {
    fn from(value: StudentRecordSQLRepresentation) -> Self {
        return StudentRecord {
            school_id: value.SchoolId,
            name: value.Name,
        };
    }
}
impl Display for StudentRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "School id: {}, Name: {}", self.school_id, self.name);
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[expect(
    nonstandard_style,
    reason = "The names must match the names of the columns in the SQL database"
)]
struct StudentRecordSQLRepresentation {
    SchoolId: i64,
    Name: String,
}
impl StudentRecordSQLRepresentation {}
impl From<StudentRecord> for StudentRecordSQLRepresentation {
    fn from(value: StudentRecord) -> Self {
        return StudentRecordSQLRepresentation {
            SchoolId: value.school_id,
            Name: value.name,
        };
    }
}
