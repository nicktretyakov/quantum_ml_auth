// src/auth/quantum_jwt.rs
use jsonwebtoken::{encode, decode, Header, Algorithm};
use pqcrypto::dilithium::dilithium2;

pub struct QuantumJWT {
    algorithm: Algorithm,
    dilithium_key: dilithium2::Keypair,
}

impl QuantumJWT {
    pub fn create_token(&self, claims: &Claims) -> Result<String, JWTError> {
        // Подпись токена квантово-устойчивым алгоритмом
        let message = serde_json::to_vec(claims)?;
        let signature = dilithium2::sign(
            &message,
            &self.dilithium_key.secret_key
        )?;
        
        // Формат: header.payload.signature (base64)
        let token = format!(
            "{}.{}.{}",
            base64::encode(&self.header),
            base64::encode(&message),
            base64::encode(&signature)
        );
        
        Ok(token)
    }
}