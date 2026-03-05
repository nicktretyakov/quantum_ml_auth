// src/auth/quantum_rng.rs
use quantum_rng::QRNG;

pub struct QuantumTokenGenerator {
    qrng: QRNG,
}

impl QuantumTokenGenerator {
    pub fn new() -> Self {
        Self {
            qrng: QRNG::new().unwrap(),
        }
    }
    
    pub fn generate_session_token(&mut self) -> Result<String, TokenError> {
        // 256 бит истинно случайных данных
        let mut random_bytes = [0u8; 32];
        self.qrng.fill_bytes(&mut random_bytes)?;
        
        // Создаём JWT с квантовой случайностью
        let token = jwt::create(
            &Header::default(),
            &Claims {
                session_id: hex::encode(random_bytes),
                exp: Utc::now().timestamp() + 3600,
            },
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )?;
        
        Ok(token)
    }
    
    pub fn generate_password_salt(&mut self) -> Result<Vec<u8>, QRNGError> {
        let mut salt = [0u8; 16];
        self.qrng.fill_bytes(&mut salt)?;
        Ok(salt.to_vec())
    }
}