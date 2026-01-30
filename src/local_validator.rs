use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Client-side validator for pipe consumption tracking
/// This provides immediate feedback and prevents wasteful blockchain calls
pub struct LocalValidator {
    address: String,
    state: Arc<Mutex<ValidatorState>>,
}

#[derive(Debug, Clone)]
struct ValidatorState {
    deposited: f64,
    consumed: f64,
    rate_per_unit: f64,
    is_open: bool,
}

impl LocalValidator {
    pub fn new(address: String) -> Self {
        Self {
            address,
            state: Arc::new(Mutex::new(ValidatorState {
                deposited: 0.0,
                consumed: 0.0,
                rate_per_unit: 0.0,
                is_open: false,
            })),
        }
    }

    /// Initialize local tracking for a new pipe session
    pub async fn open(&mut self, deposit: f64, rate_per_unit: f64) -> Result<()> {
        let mut state = self.state.lock().await;

        if state.is_open {
            anyhow::bail!("Pipe is already open");
        }

        // Initialize local state for client-side validation
        state.deposited = deposit;
        state.consumed = 0.0;
        state.rate_per_unit = rate_per_unit;
        state.is_open = true;

        Ok(())
    }

    /// Validate and track consumption locally (prevents failed blockchain calls)
    pub async fn deduct(&self, units: u64) -> Result<()> {
        let mut state = self.state.lock().await;

        if !state.is_open {
            anyhow::bail!("Pipe is not open");
        }

        let cost = units as f64 * state.rate_per_unit;

        if state.deposited < state.consumed + cost {
            anyhow::bail!("Insufficient funds in local validator (would fail on blockchain)");
        }

        // Update local consumption tracking
        state.consumed += cost;

        Ok(())
    }

    /// Reset local state (actual settlement happens on blockchain)
    pub async fn close(&self) -> Result<()> {
        let mut state = self.state.lock().await;

        if !state.is_open {
            anyhow::bail!("Pipe is not open");
        }

        // Reset local state - the real settlement happens via smart contract
        state.is_open = false;
        state.deposited = 0.0;
        state.consumed = 0.0;

        Ok(())
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    pub async fn balance(&self) -> f64 {
        let state = self.state.lock().await;
        state.deposited - state.consumed
    }
}

// Note: Real blockchain interaction happens in registry.rs
// This module only provides client-side validation and tracking



