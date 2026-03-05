use redis::{AsyncCommands, Client, RedisResult};  // ← RedisResult без generics
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};  // ← Duration используется

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl Session {
    pub fn new(user_id: String, username: String, timeout_minutes: i64) -> Self {
        let now = Utc::now().timestamp();
        let expires = now + (timeout_minutes * 60);

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            user_id,
            username,
            created_at: now,
            expires_at: expires,
            ip_address: None,
            user_agent: None,
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now().timestamp() > self.expires_at
    }
}

pub struct SessionStore {
    client: Client,
    key_prefix: String,
}

impl SessionStore {
    pub fn new(redis_url: &str) -> Result<Self, redis::RedisError> {  // ← Исправленный тип
        let client = Client::open(redis_url)?;
        Ok(Self {
            client,
            key_prefix: "session:".to_string(),
        })
    }

    pub async fn create(&self, session: &Session) -> Result<(), redis::RedisError> {
        let mut conn = self.client.get_multiplexed_async_connection().await?;
        let key = format!("{}{}", self.key_prefix, session.id);
        let data = serde_json::to_string(session).unwrap();
        
        let ttl = (session.expires_at - session.created_at) as u64;  // ← u64
        conn.set_ex::<_, _, ()>(&key, data, ttl).await
    }

    pub async fn get(&self, session_id: &str) -> Result<Option<Session>, redis::RedisError> {
        let mut conn = self.client.get_multiplexed_async_connection().await?;
        let key = format!("{}{}", self.key_prefix, session_id);
        
        let data: Option<String> = conn.get(&key).await?;
        match data {
            Some(d) => Ok(serde_json::from_str(&d).ok()),
            None => Ok(None),
        }
    }

    pub async fn delete(&self, session_id: &str) -> Result<(), redis::RedisError> {
        let mut conn = self.client.get_multiplexed_async_connection().await?;
        let key = format!("{}{}", self.key_prefix, session_id);
        conn.del::<_, ()>(&key).await
    }

    pub async fn extend(&self, session_id: &str, timeout_minutes: i64) -> Result<(), redis::RedisError> {
        let mut conn = self.client.get_multiplexed_async_connection().await?;
        let key = format!("{}{}", self.key_prefix, session_id);
        
        if let Some(mut session) = self.get(session_id).await? {
            session.expires_at = Utc::now().timestamp() + (timeout_minutes * 60);
            let data = serde_json::to_string(&session).unwrap();
            let ttl = (timeout_minutes * 60) as u64;  // ← u64
            conn.set_ex::<_, _, ()>(&key, data, ttl).await
        } else {
            Ok(())
        }
    }
}