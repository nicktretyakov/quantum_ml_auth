use crate::auth::{PasswordHasher, Session, SessionStore, TokenManager};
use crate::auth::token::TokenError;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use chrono::Utc;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("User already exists")]
    UserExists,
    #[error("User not found")]
    UserNotFound,
    #[error("Session expired")]
    SessionExpired,
    #[error("Too many login attempts")]
    TooManyAttempts,
    #[error("Account locked")]
    AccountLocked,
    #[error("Token error: {0}")]
    Token(#[from] TokenError),  // ← Для конвертации через ?
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),  // ← Для конвертации Redis ошибок
}

#[derive(Debug, Serialize, Deserialize, Clone)]  // ← Clone обязателен!
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub created_at: i64,
    pub login_attempts: u32,
    pub locked_until: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub session_id: String,
    pub expires_at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]  // ← Clone для Extension
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub created_at: i64,
}

pub struct AuthHandler {
    users: Arc<Mutex<HashMap<String, User>>>,
    session_store: SessionStore,
    password_hasher: PasswordHasher,
    token_manager: TokenManager,
    max_attempts: u32,
    lockout_duration: i64,
}

impl AuthHandler {
    pub fn new(
        session_store: SessionStore,
        token_manager: TokenManager,
        password_hasher: PasswordHasher,
        max_attempts: u32,
        lockout_duration: i64,
    ) -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
            session_store,
            token_manager,
            password_hasher,
            max_attempts,
            lockout_duration,
        }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<UserInfo, AuthError> {
        let mut users = self.users.lock().await;

        if users.contains_key(&req.username) {
            return Err(AuthError::UserExists);
        }

        let password_hash = self.password_hasher.hash(&req.password)
            .map_err(|_| AuthError::InvalidCredentials)?;

        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: req.username.clone(),
            password_hash,
            created_at: Utc::now().timestamp(),
            login_attempts: 0,
            locked_until: None,
        };

        users.insert(req.username.clone(), user.clone());

        Ok(UserInfo {
            id: user.id,
            username: user.username,
            created_at: user.created_at,
        })
    }

    pub async fn login(&self, req: LoginRequest, ip: Option<String>) -> Result<LoginResponse, AuthError> {
        let mut users = self.users.lock().await;

        let user = users.get_mut(&req.username)
            .ok_or(AuthError::InvalidCredentials)?;

        // Проверка блокировки
        if let Some(locked_until) = user.locked_until {
            if Utc::now().timestamp() < locked_until {
                return Err(AuthError::AccountLocked);
            } else {
                user.locked_until = None;
                user.login_attempts = 0;
            }
        }

        // Проверка пароля
        if !self.password_hasher.verify(&req.password, &user.password_hash)
            .unwrap_or(false) {
            
            user.login_attempts += 1;
            
            if user.login_attempts >= self.max_attempts {
                user.locked_until = Some(
                    Utc::now().timestamp() + (self.lockout_duration * 60)
                );
                return Err(AuthError::AccountLocked);
            }
            
            return Err(AuthError::InvalidCredentials);
        }

        // Сброс попыток при успешном входе
        user.login_attempts = 0;

        // Создание сессии
        let mut session = Session::new(
            user.id.clone(),
            user.username.clone(),
            60, // timeout_minutes
        );
        session.ip_address = ip;

        self.session_store.create(&session).await?;

        // Создание токена (с явной конвертацией ошибки)
        let token = self.token_manager.create_token(
            &user.id,
            &user.username,
            &session.id,
        ).map_err(|e| AuthError::Token(e))?;

        Ok(LoginResponse {
            token,
            session_id: session.id,
            expires_at: session.expires_at,
        })
    }

    pub async fn logout(&self, session_id: &str) -> Result<(), AuthError> {
        self.session_store.delete(session_id).await?;
        Ok(())
    }

    pub async fn validate_session(&self, token: &str) -> Result<UserInfo, AuthError> {
        let claims = self.token_manager.validate_token(token)?;

        let session = self.session_store.get(&claims.session_id).await?
            .ok_or(AuthError::SessionExpired)?;

        if session.is_expired() {
            return Err(AuthError::SessionExpired);
        }

        Ok(UserInfo {
            id: session.user_id,
            username: session.username,
            created_at: session.created_at,
        })
    }

    pub async fn get_user_count(&self) -> usize {
        let users = self.users.lock().await;
        users.len()
    }
}