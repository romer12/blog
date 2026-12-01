use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::auth::Security;
use crate::captcha::BehaviorCaptcha;
use crate::config::Config;
use crate::db::Db;
use crate::markdown::Markdown;
use crate::static_files::Assets;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Db>,
    pub security: Arc<Security>,
    pub markdown: Arc<Markdown>,
    pub assets: Arc<Assets>,
    pub config: Arc<Config>,
    pub captcha: Arc<BehaviorCaptcha>,
}

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub message: String,
}

impl AppError {
    pub fn not_found() -> Self {
        Self { status: StatusCode::NOT_FOUND, message: "内容不存在".into() }
    }
    pub fn unauthorized() -> Self {
        Self { status: StatusCode::UNAUTHORIZED, message: "请先登录".into() }
    }
    pub fn unauthorized_with_message(message: &str) -> Self {
        Self { status: StatusCode::UNAUTHORIZED, message: message.into() }
    }
    pub fn bad_request(message: &str) -> Self {
        Self { status: StatusCode::BAD_REQUEST, message: message.into() }
    }
    pub fn forbidden(message: &str) -> Self {
        Self { status: StatusCode::FORBIDDEN, message: message.into() }
    }
    pub fn conflict(message: &str) -> Self {
        Self { status: StatusCode::CONFLICT, message: message.into() }
    }
    pub fn internal(message: &str) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, message: message.into() }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "code": -1, "message": self.message, "data": null })),
        )
            .into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub fn map_db<T>(result: anyhow::Result<T>) -> AppResult<T> {
    result.map_err(|e| {
        if e.to_string() == "CONFLICT" {
            AppError::conflict("文章已在别处被修改，请刷新后重试")
        } else {
            AppError::internal(&e.to_string())
        }
    })
}
