// src/main.rs
use quantum_ml_hybrid::auth::{AuthHandler, SessionStore, TokenManager, PasswordHasher};
use quantum_ml_hybrid::api::{create_router, AppState};
use std::sync::Arc;
use tokio::net::TcpListener;
use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    // Загрузка переменных окружения
    dotenv().ok();
    
    // Инициализация логгера
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info")
    ).init();

    println!("🚀 Запуск квантового ML симулятора с аутентификацией...");

    // Конфигурация из переменных окружения
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://localhost:6379".to_string());
    
    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "change-this-secret-in-production".to_string());
    
    let jwt_expiry = std::env::var("JWT_EXPIRY_HOURS")
        .unwrap_or_else(|_| "24".to_string())
        .parse::<i64>()
        .unwrap_or(24);

    // Инициализация компонентов аутентификации
    println!("📦 Подключение к Redis: {}", redis_url);
    
    let session_store = match SessionStore::new(&redis_url) {
        Ok(store) => {
            println!("✅ Redis подключён");
            store
        },
        Err(e) => {
            eprintln!("⚠️  Redis недоступен (работаем без сессий): {}", e);
            // Создаём заглушку - в production лучше выйти с ошибкой
            panic!("Redis connection failed: {}", e);
        }
    };
    
    let token_manager = TokenManager::new(jwt_secret, jwt_expiry);
    let password_hasher = PasswordHasher::new(12);
    
    let auth_handler = Arc::new(AuthHandler::new(
        session_store,
        token_manager,
        password_hasher,
        5,  // max_attempts
        15, // lockout_duration_minutes
    ));

    let app_state = AppState {
        auth: auth_handler.clone(),
    };

    // Создание роутера с middleware
    let app = create_router(app_state);

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{}:{}", host, port);

    println!("🌐 Сервер запущен на http://{}", addr);
    println!("📊 API Endpoints:");
    println!("   POST /api/auth/register");
    println!("   POST /api/auth/login");
    println!("   POST /api/auth/logout");
    println!("   GET  /api/auth/me");
    println!("   POST /api/quantum/run");
    
    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("🎯 Ожидание подключений...");
    
    axum::serve(listener, app).await.unwrap();
}