use axum::{
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
    body::Body,  // ← Добавить
};
use std::sync::Arc;
use crate::auth::AuthHandler;
use crate::auth::handler::UserInfo;  // ← Правильный путь

pub struct AuthMiddleware {
    pub auth_handler: Arc<AuthHandler>,
}

impl AuthMiddleware {
    pub fn new(auth_handler: Arc<AuthHandler>) -> Self {
        Self { auth_handler }
    }
}

pub async fn auth_middleware(
    auth: Arc<AuthHandler>,
    mut request: Request<Body>,  // ← Конкретный тип Body
    next: Next,  // ← Без_generic параметров
) -> Result<Response, StatusCode> {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => &header[7..],
        _ => return Err(StatusCode::UNAUTHORIZED),
    };

    match auth.validate_session(token).await {
        Ok(user_info) => {
            request.extensions_mut().insert(user_info);
            Ok(next.run(request).await)
        }
        Err(_) => Err(StatusCode::UNAUTHORIZED),
    }
}