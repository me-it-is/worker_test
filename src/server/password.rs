use std::{error::Error, fmt::Display, string::FromUtf8Error};

use worker::Response;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct ExpectedPasswordFormat {
    pub password: String,
}

#[derive(Clone, Debug)]
pub enum PasswordFormatErrors {
    DoesntContainPassword,
    ToManyParameters,
    BadEncoding,
}
impl From<FromUtf8Error> for PasswordFormatErrors {
    fn from(_value: FromUtf8Error) -> Self {
        return PasswordFormatErrors::BadEncoding;
    }
}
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
impl From<PasswordFormatErrors> for Result<worker::Response, worker::Error> {
    fn from(value: PasswordFormatErrors) -> Self {
        return Ok(Response::error(value.to_string(), 401).expect("401 is in the 400-599 range"));
    }
}
