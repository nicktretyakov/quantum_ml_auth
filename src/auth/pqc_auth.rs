// src/auth/pqc_auth.rs
use pqcrypto::kyber::kyber768;
use pqcrypto::dilithium::dilithium2;

pub struct PQCAuthenticator {
    kyber_keypair: Option<kyber768::Keypair>,
    dilithium_keypair: Option<dilithium2::Keypair>,
}

impl PQCAuthenticator {
    pub fn new() -> Self {
        Self {
            kyber_keypair: None,
            dilithium_keypair: None,
        }
    }
    
    pub fn generate_keys(&mut self) -> Result<(), CryptoError> {
        // Генерация ключей для ключевого обмена
        self.kyber_keypair = Some(kyber768::keypair());
        
        // Генерация ключей для подписи
        self.dilithium_keypair = Some(dilithium2::keypair());
        
        Ok(())
    }
    
    pub fn encapsulate(&self) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        // Создание общего секрета
        let (ciphertext, shared_secret) = kyber768::encapsulate(
            &self.kyber_keypair.as_ref().unwrap().public_key
        )?;
        
        Ok((ciphertext, shared_secret))
    }
    
    pub fn sign_message(&self, message: &[u8]) -> Result<Vec<u8>, CryptoError> {
        // Квантово-устойчивая подпись
        let signature = dilithium2::sign(
            message,
            &self.dilithium_keypair.as_ref().unwrap().secret_key
        )?;
        
        Ok(signature)
    }
    
    pub fn verify_signature(&self, message: &[u8], signature: &[u8]) -> Result<bool, CryptoError> {
        let is_valid = dilithium2::verify(
            message,
            signature,
            &self.dilithium_keypair.as_ref().unwrap().public_key
        )?;
        
        Ok(is_valid)
    }
}