use crate::response::ErrorResponse;
use anyhow::Error as AnyError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;
use tracing::error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Not Found: {0}")]
    NotFound(String),

    #[error("Bad Request: {0}")]
    BadRequest(String),

    #[error("Internal server error")]
    Internal(#[from] AnyError), // cleaner conversion

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // log once here, at the boundary
        match &self {
            AppError::NotFound(msg) => error!("Not found: {}", msg),
            AppError::BadRequest(msg) => error!("Bad request: {}", msg),
            AppError::Unauthorized => error!("Unauthorized"),
            AppError::Forbidden => error!("Forbidden"),
            AppError::Internal(err) => error!("Internal error: {:?}", err),
        };

        match self {
            AppError::NotFound(msg) => {
                ErrorResponse::with_detail(StatusCode::NOT_FOUND, "Not Found", msg).into_response()
            }
            AppError::BadRequest(msg) => {
                ErrorResponse::with_detail(StatusCode::BAD_REQUEST, "Bad Request", msg)
                    .into_response()
            }
            AppError::Unauthorized => {
                ErrorResponse::new(StatusCode::UNAUTHORIZED, "Unauthorized").into_response()
            }
            AppError::Forbidden => {
                ErrorResponse::new(StatusCode::FORBIDDEN, "Forbidden").into_response()
            }
            AppError::Internal(_) => {
                // don’t leak details to clients, only log them
                ErrorResponse::new(StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
                    .into_response()
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UsecaseError {
    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sea_orm::DbErr),
}

impl From<UsecaseError> for AppError {
    fn from(err: UsecaseError) -> Self {
        match err {
            UsecaseError::Validation(msg) => AppError::BadRequest(msg),
            UsecaseError::BusinessRule(msg) => AppError::BadRequest(msg),
            UsecaseError::DatabaseError(db_err) => AppError::Internal(db_err.into()),
        }
    }
}
