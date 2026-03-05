// src/auth/quantum_entanglement.rs
pub struct EntanglementAuth {
    entangled_pairs: Vec<EntangledPair>,
}

struct EntangledPair {
    client_particle: QuantumParticle,
    server_particle: QuantumParticle,
    pair_id: String,
}

impl EntanglementAuth {
    pub fn distribute_pairs(&mut self, n_pairs: usize) -> Result<(), AuthError> {
        for i in 0..n_pairs {
            // Создаём запутанную пару (Bell state)
            let pair = Self::create_bell_state();
            self.entangled_pairs.push(EntangledPair {
                client_particle: pair.client,
                server_particle: pair.server,
                pair_id: format!("pair_{}", i),
            });
        }
        Ok(())
    }
    
    pub async fn authenticate(&mut self, challenge: Vec<usize>) -> Result<bool, AuthError> {
        let mut client_results = Vec::new();
        let mut server_results = Vec::new();
        
        // Обе стороны измеряют свои частицы
        for pair_index in challenge {
            let pair = &self.entangled_pairs[pair_index];
            
            // Измерение в случайном базисе
            let basis = random_basis();
            let client_result = pair.client_particle.measure(basis);
            let server_result = pair.server_particle.measure(basis);
            
            client_results.push(client_result);
            server_results.push(server_result);
        }
        
        // Проверка корреляции (для Bell state должны совпадать)
        let correlation = self.calculate_correlation(&client_results, &server_results);
        
        Ok(correlation > 0.95)
    }
    
    fn calculate_correlation(&self, a: &[Bit], b: &[Bit]) -> f64 {
        let matches = a.iter().zip(b.iter()).filter(|(x, y)| x == y).count();
        matches as f64 / a.len() as f64
    }
}