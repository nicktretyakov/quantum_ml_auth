// src/auth/quantum_password.rs
use bcrypt::{hash, verify};

pub struct QuantumPasswordStore {
    quantum_vault: QuantumVault,
    password_hasher: PasswordHasher,
}

impl QuantumPasswordStore {
    pub fn store_password(&mut self, user_id: &str, password: &str) -> Result<(), StoreError> {
        // 1. Классическое хеширование
        let password_hash = self.password_hasher.hash(password)?;
        
        // 2. Квантовое шифрование хэша
        let encrypted = self.quantum_vault.encrypt(password_hash.as_bytes())?;
        
        // 3. Сохранение в квантовой памяти
        self.quantum_vault.store(&format!("user:{}", user_id), encrypted)?;
        
        Ok(())
    }
    
    pub fn verify_password(&self, user_id: &str, password: &str) -> Result<bool, VerifyError> {
        // 1. Получение зашифрованного хэша
        let encrypted = self.quantum_vault.retrieve(&format!("user:{}", user_id))?
            .ok_or(VerifyError::UserNotFound)?;
        
        // 2. Квантовая расшифровка
        let password_hash = self.quantum_vault.decrypt(&encrypted)?;
        
        // 3. Классическая верификация
        let is_valid = verify(password, &String::from_utf8_lossy(&password_hash))?;
        
        Ok(is_valid)
    }
}