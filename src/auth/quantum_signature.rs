// src/auth/quantum_signature.rs
pub struct QuantumSignature {
    public_key: Vec<QuantumState>,
    private_key: Vec<QuantumState>,
}

impl QuantumSignature {
    pub fn generate_keypair(n_qubits: usize) -> Self {
        let mut private_key = Vec::new();
        let mut public_key = Vec::new();
        
        for _ in 0..n_qubits {
            // Создаём запутанную пару
            let (priv_state, pub_state) = Self::create_entangled_pair();
            private_key.push(priv_state);
            public_key.push(pub_state);
        }
        
        Self { public_key, private_key }
    }
    
    pub fn sign(&self, message: &[u8]) -> Result<QuantumSignatureData, SignError> {
        // Хэш сообщения
        let hash = sha256::digest(message);
        
        // Применяем квантовые гейты на основе хэша
        let mut signature_states = Vec::new();
        for (i, bit) in hash.bytes().enumerate() {
            let mut state = self.private_key[i % self.private_key.len()].clone();
            
            if bit % 2 == 0 {
                state.apply_gate(Gate::X);
            } else {
                state.apply_gate(Gate::Z);
            }
            
            signature_states.push(state);
        }
        
        Ok(QuantumSignatureData { states: signature_states })
    }
    
    pub fn verify(&self, message: &[u8], signature: &QuantumSignatureData) -> bool {
        // Квантовая верификация через измерение
        let hash = sha256::digest(message);
        
        for (i, bit) in hash.bytes().enumerate() {
            let pub_state = &self.public_key[i % self.public_key.len()];
            let sig_state = &signature.states[i % signature.states.len()];
            
            // Измеряем корреляцию
            let correlation = pub_state.measure_correlation(sig_state);
            
            if correlation < 0.9 {
                return false;
            }
        }
        
        true
    }
}