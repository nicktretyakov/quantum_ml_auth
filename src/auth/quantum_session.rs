// src/auth/quantum_session.rs
pub struct QuantumSessionStore {
    quantum_memory: QuantumMemory,
    session_map: HashMap<String, QuantumState>,
}

impl QuantumSessionStore {
    pub fn create_session(&mut self, user_id: &str) -> Result<SessionId, SessionError> {
        // Создаём уникальное квантовое состояние для сессии
        let quantum_state = self.quantum_memory.allocate_state(8)?;
        
        // Кодируем информацию о сессии в квантовое состояние
        quantum_state.encode(&SessionData {
            user_id: user_id.to_string(),
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::hours(24),
        })?;
        
        let session_id = quantum_state.id();
        self.session_map.insert(session_id.clone(), quantum_state);
        
        Ok(SessionId::Quantum(session_id))
    }
    
    pub fn validate_session(&self, session_id: &str) -> Result<SessionData, SessionError> {
        let state = self.session_map.get(session_id)
            .ok_or(SessionError::NotFound)?;
        
        // Измерение состояния (не разрушающее если возможно)
        let data = state.decode_non_destructive()?;
        
        // Проверка истечения
        if Utc::now() > data.expires_at {
            return Err(SessionError::Expired);
        }
        
        Ok(data)
    }
    
    pub fn invalidate_session(&mut self, session_id: &str) -> Result<(), SessionError> {
        // Уничтожение квантового состояния (необратимо)
        if let Some(state) = self.session_map.remove(session_id) {
            state.destroy();
        }
        Ok(())
    }
}