// src/auth/hybrid_auth.rs
use crate::auth::{JwtManager, QuantumRNG, PQCSigner};

pub struct HybridAuthenticator {
    jwt_manager: JwtManager,           // Классический JWT
    quantum_rng: QuantumRNG,           // Квантовая случайность
    pqc_signer: PQCSigner,             // Постквантовая подпись
    redis_store: SessionStore,         // Redis сессии
}

impl HybridAuthenticator {
    pub async fn login(&self, credentials: &Credentials) -> Result<HybridToken, AuthError> {
        // 1. Классическая верификация пароля
        self.verify_password(&credentials.username, &credentials.password).await?;
        
        // 2. Генерация квантово-случайного session_id
        let mut session_bytes = [0u8; 32];
        self.quantum_rng.fill_bytes(&mut session_bytes)?;
        let session_id = hex::encode(session_bytes);
        
        // 3. Создание JWT с квантовым session_id
        let jwt = self.jwt_manager.create_token(&credentials.username, &session_id)?;
        
        // 4. Постквантовая подпись токена
        let pqc_signature = self.pqc_signer.sign(jwt.as_bytes())?;
        
        // 5. Сохранение сессии в Redis
        self.redis_store.create(&Session {
            id: session_id.clone(),
            user_id: credentials.username.clone(),
            expires_at: Utc::now() + Duration::hours(24),
        }).await?;
        
        Ok(HybridToken {
            jwt,
            session_id,
            pqc_signature: hex::encode(pqc_signature),
            quantum_verified: true,
        })
    }
    
    pub async fn validate_token(&self, token: &HybridToken) -> Result<UserInfo, AuthError> {
        // 1. Верификация JWT
        let claims = self.jwt_manager.verify(&token.jwt)?;
        
        // 2. Верификация постквантовой подписи
        let is_signature_valid = self.pqc_signer.verify(
            token.jwt.as_bytes(),
            &hex::decode(&token.pqc_signature)?
        )?;
        
        if !is_signature_valid {
            return Err(AuthError::InvalidSignature);
        }
        
        // 3. Проверка сессии в Redis
        let session = self.redis_store.get(&token.session_id).await?
            .ok_or(AuthError::SessionExpired)?;
        
        if session.is_expired() {
            return Err(AuthError::SessionExpired);
        }
        
        Ok(UserInfo {
            id: session.user_id,
            username: claims.username,
            quantum_verified: token.quantum_verified,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub struct HybridToken {
    pub jwt: String,
    pub session_id: String,
    pub pqc_signature: String,
    pub quantum_verified: bool,
}