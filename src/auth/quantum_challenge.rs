// src/auth/quantum_challenge.rs
pub struct QuantumChallengeResponse {
    secret_basis: Vec<BasisType>,
}

impl QuantumChallengeResponse {
    pub fn generate_challenge(&self, n_qubits: usize) -> QuantumChallenge {
        let mut states = Vec::new();
        
        for i in 0..n_qubits {
            let bit = random_bit();
            let basis = self.secret_basis[i % self.secret_basis.len()];
            
            // Создаём квантовое состояние
            let state = match basis {
                BasisType::X => {
                    if bit == 0 { QuantumState::plus() }
                    else { QuantumState::minus() }
                },
                BasisType::Z => {
                    if bit == 0 { QuantumState::zero() }
                    else { QuantumState::one() }
                },
            };
            
            states.push(QuantumQubit { state, basis, bit });
        }
        
        QuantumChallenge { qubits: states }
    }
    
    pub fn verify_response(&self, challenge: &QuantumChallenge, response: &QuantumResponse) -> bool {
        let mut correct = 0;
        
        for (i, qubit) in challenge.qubits.iter().enumerate() {
            if response.basis[i] == qubit.basis {
                // Правильный базис — результат должен совпадать
                if response.bits[i] == qubit.bit {
                    correct += 1;
                }
            }
        }
        
        // Допускаем небольшую ошибку из-за шума
        let accuracy = correct as f64 / challenge.qubits.len() as f64;
        accuracy > 0.9
    }
}