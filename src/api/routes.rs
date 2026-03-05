use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
    Extension,
    body::Body,  // ← Добавить
};
use serde::Serialize;  // ← Только Serialize
use std::sync::Arc;
use crate::auth::{AuthHandler, UserInfo, LoginRequest, RegisterRequest, LoginResponse};

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthHandler>,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health_check))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(get_current_user))
        .route("/api/quantum/run", post(run_quantum_ml))
        .with_state(state)
}

async fn health_check() -> Json<ApiResponse<()>> {
    Json(ApiResponse {
        success: true,
        data: Some(()),
        error: None,
    })
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Json<ApiResponse<UserInfo>> {
    match state.auth.register(req).await {
        Ok(user) => Json(ApiResponse {
            success: true,
            data: Some(user),
            error: None,
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        }),
    }
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Json<ApiResponse<LoginResponse>> {
    match state.auth.login(req, None).await {
        Ok(response) => Json(ApiResponse {
            success: true,
            data: Some(response),
            error: None,
        }),
        Err(e) => Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        }),
    }
}

async fn logout(
    Extension(_user): Extension<UserInfo>,  // ← _ для неиспользуемой переменной
    State(state): State<AppState>,
) -> Json<ApiResponse<()>> {
    // В реальной реализации нужно извлекать session_id из токена
    Json(ApiResponse {
        success: true,
        data: Some(()),
        error: None,
    })
}

async fn get_current_user(
    Extension(user): Extension<UserInfo>,
) -> Json<ApiResponse<UserInfo>> {
    Json(ApiResponse {
        success: true,
        data: Some(user),
        error: None,
    })
}

async fn run_quantum_ml(
    Extension(user): Extension<UserInfo>,
    State(_state): State<AppState>,
) -> Json<ApiResponse<String>> {
    // Заглушка - в реальности вызывается PyO3
    Json(ApiResponse {
        success: true,
        data: Some("Quantum ML executed".to_string()),
        error: None,
    })
}