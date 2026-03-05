// src/lib.rs
use pyo3::prelude::*;
use pyo3::types::{PyList, PyModule};
use std::env;
use std::path::PathBuf;

// ============================================================================
// Объявление модулей (только существующие!)
// ============================================================================
pub mod auth;
pub mod api;

// ============================================================================
// PyO3 функции для экспорта в Python
// ============================================================================

/// Экспортируемая Python-функция для запуска квантового ML
#[pyfunction]
fn run_quantum_ml(py: Python) -> PyResult<String> {
    Python::with_gil(|py| {
        let mut path = PathBuf::from(env::current_exe()?);
        path.pop();
        
        #[cfg(debug_assertions)]
        path.pop();
        
        path.push("python");

        let sys = py.import_bound("sys")?;
        let syspath: Bound<'_, PyList> = sys.getattr("path")?.downcast_into()?;
        syspath.insert(0, path.to_str().unwrap())?;

        let quantum_module: Bound<'_, PyModule> = py.import_bound("quantum_algorithm")?;

        let result: String = quantum_module
            .call_method0("run_advanced_quantum_ml")?
            .extract()?;

        Ok(result)
    })
}

/// Регистрация пользователя через Python
#[pyfunction]
fn register_user(username: &str, password: &str) -> PyResult<String> {
    if username.len() < 3 || password.len() < 8 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "Username must be 3+ chars, password 8+ chars"
        ));
    }
    Ok(format!("User '{}' registered successfully", username))
}

/// Вход пользователя через Python
#[pyfunction]
fn login_user(username: &str, password: &str) -> PyResult<String> {
    if username.is_empty() || password.is_empty() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "Username and password required"
        ));
    }
    Ok(format!("Login successful for '{}'", username))
}

/// Регистрация Python модуля
#[pymodule]
fn quantum_ml_hybrid(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction_bound!(run_quantum_ml, m)?)?;
    m.add_function(wrap_pyfunction_bound!(register_user, m)?)?;
    m.add_function(wrap_pyfunction_bound!(login_user, m)?)?;
    Ok(())
}