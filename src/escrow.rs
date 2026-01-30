use anyhow::{Context, Result};
use ethers::prelude::*;
use std::sync::Arc;
use tokio::sync::Mutex;

// ABI for PipeEscrow contract
abigen!(
    PipeEscrowContract,
    r#"[
        function initialize(address provider) external
        function open(uint256 ratePerUnit) external payable
        function deduct(uint256 units) external
        function close() external
        function balance() external view returns (uint256)
        function canDeduct(uint256 units) external view returns (bool)
        function consumer() external view returns (address)
        function provider() external view returns (address)
        function deposited() external view returns (uint256)
        function consumed() external view returns (uint256)
        function ratePerUnit() external view returns (uint256)
        function isOpen() external view returns (bool)
        event PipeOpened(uint256 deposited, uint256 ratePerUnit)
        event UnitsConsumed(uint256 units, uint256 cost, uint256 totalConsumed)
        event PipeClosed(uint256 consumed, uint256 refunded)
    ]"#
);

/// Interface to deployed PipeEscrow smart contract
#[derive(Debug)]
pub struct PipeEscrow {
    contract: PipeEscrowContract<SignerMiddleware<Provider<Http>, LocalWallet>>,
    state: Arc<Mutex<EscrowState>>,
}

#[derive(Debug, Clone)]
struct EscrowState {
    deposited: f64,
    consumed: f64,
    rate_per_unit: f64,
    is_open: bool,
}

/// Contract state from blockchain (for providers)
#[derive(Debug, Clone)]
pub struct ContractState {
    pub deposited: f64,
    pub consumed: f64,
    pub rate_per_unit: f64,
    pub is_open: bool,
}

impl PipeEscrow {
    /// Create new escrow interface using default consumer private key
    pub async fn new(address: String) -> Result<Self> {
        let config = crate::config::Config::load().await?;
        let private_key = config
            .private_key
            .ok_or_else(|| anyhow::anyhow!("Private key not configured"))?;
        Self::new_with_key(address, private_key).await
    }

    /// Create new escrow interface using specific private key (for providers)
    pub async fn new_with_key(address: String, private_key: String) -> Result<Self> {
        let config = crate::config::Config::load().await?;

        // Set up blockchain client
        let rpc_url = config.get_rpc_url()?;
        let provider = Provider::<Http>::try_from(&rpc_url)?;
        let wallet: LocalWallet = private_key.parse()?;
        let client = SignerMiddleware::new(provider, wallet.with_chain_id(84532u64)); // Base Sepolia
        let client = Arc::new(client);

        // Create contract instance
        let contract_address: Address = address.parse()?;
        let contract = PipeEscrowContract::new(contract_address, client);

        Ok(Self {
            contract,
            state: Arc::new(Mutex::new(EscrowState {
                deposited: 0.0,
                consumed: 0.0,
                rate_per_unit: 0.0,
                is_open: false,
            })),
        })
    }

    /// Create escrow interface for provider using provider private key
    pub async fn new_for_provider(address: String, provider_key: String) -> Result<Self> {
        Self::new_with_key(address, provider_key).await
    }

    /// Open the pipe with a deposit
    pub async fn open(&mut self, deposit: f64, rate_per_unit: f64) -> Result<()> {
        let mut state = self.state.lock().await;

        if state.is_open {
            anyhow::bail!("Pipe is already open");
        }

        // Convert deposit from ETH to wei
        let deposit_wei = U256::from((deposit * 1e18) as u64);
        let rate_wei = U256::from((rate_per_unit * 1e18) as u64);

        // Call smart contract to open pipe
        let tx = self.contract.open(rate_wei).value(deposit_wei);
        let pending = tx.send().await.context("Failed to send open transaction")?;
        let _receipt = pending.await?.context("Open transaction failed")?;

        // Update local state
        state.deposited = deposit;
        state.consumed = 0.0;
        state.rate_per_unit = rate_per_unit;
        state.is_open = true;

        eprintln!(
            "✅ Pipe opened with deposit: {} ETH, rate: {} ETH/unit",
            deposit, rate_per_unit
        );
        Ok(())
    }

    /// Deduct cost for consumed units (consumer-side with local state tracking)
    pub async fn deduct(&self, units: u64) -> Result<()> {
        let mut state = self.state.lock().await;

        if !state.is_open {
            anyhow::bail!("Pipe is not open");
        }

        let cost = units as f64 * state.rate_per_unit;

        if state.deposited < state.consumed + cost {
            anyhow::bail!("Insufficient funds in escrow");
        }

        // Call smart contract to deduct
        let tx = self.contract.deduct(U256::from(units));
        let pending = tx
            .send()
            .await
            .context("Failed to send deduct transaction")?;
        let _receipt = pending.await?.context("Deduct transaction failed")?;

        // Update local state
        state.consumed += cost;

        eprintln!(
            "💰 Deducted {} units (cost: {} ETH, total consumed: {} ETH)",
            units, cost, state.consumed
        );

        Ok(())
    }

    /// Deduct units directly (provider-side, no local state needed)
    pub async fn deduct_as_provider(&self, units: u64) -> Result<()> {
        // Call smart contract to deduct (provider perspective)
        let tx = self.contract.deduct(U256::from(units));
        let pending = tx
            .send()
            .await
            .context("Failed to send deduct transaction")?;
        let receipt = pending.await?.context("Deduct transaction failed")?;

        eprintln!(
            "💰 Provider deducted {} units (tx: {})",
            units, receipt.transaction_hash
        );

        Ok(())
    }

    /// Check if the contract can deduct the specified units (provider utility)
    pub async fn can_deduct(&self, units: u64) -> Result<bool> {
        let can_deduct = self
            .contract
            .can_deduct(U256::from(units))
            .call()
            .await
            .context("Failed to check deduct capability")?;
        Ok(can_deduct)
    }

    /// Get contract state from blockchain (provider utility)
    pub async fn get_contract_state(&self) -> Result<ContractState> {
        let deposited = self
            .contract
            .deposited()
            .call()
            .await
            .context("Failed to get deposited amount")?;
        let consumed = self
            .contract
            .consumed()
            .call()
            .await
            .context("Failed to get consumed amount")?;
        let rate_per_unit = self
            .contract
            .rate_per_unit()
            .call()
            .await
            .context("Failed to get rate per unit")?;
        let is_open = self
            .contract
            .is_open()
            .call()
            .await
            .context("Failed to get open status")?;

        Ok(ContractState {
            deposited: deposited.as_u64() as f64 / 1e18,
            consumed: consumed.as_u64() as f64 / 1e18,
            rate_per_unit: rate_per_unit.as_u64() as f64 / 1e18,
            is_open,
        })
    }

    /// Sync local state with contract state
    pub async fn sync_with_contract(&mut self) -> Result<()> {
        let contract_state = self.get_contract_state().await?;
        let mut state = self.state.lock().await;
        state.deposited = contract_state.deposited;
        state.consumed = contract_state.consumed;
        state.rate_per_unit = contract_state.rate_per_unit;
        state.is_open = contract_state.is_open;
        Ok(())
    }

    /// Close the pipe and settle
    pub async fn close(&self) -> Result<()> {
        let mut state = self.state.lock().await;

        if !state.is_open {
            anyhow::bail!("Pipe is not open");
        }

        // Call smart contract to close and settle
        let tx = self.contract.close();
        let pending = tx
            .send()
            .await
            .context("Failed to send close transaction")?;
        let _receipt = pending.await?.context("Close transaction failed")?;

        eprintln!(
            "🏁 Pipe closed. Consumed: {} ETH, Refunded: {} ETH",
            state.consumed,
            state.deposited - state.consumed
        );

        // Reset local state
        state.is_open = false;
        state.deposited = 0.0;
        state.consumed = 0.0;

        Ok(())
    }

    pub fn address(&self) -> Address {
        self.contract.address()
    }

    pub async fn balance(&self) -> Result<f64> {
        // Get balance from smart contract
        let balance_wei = self
            .contract
            .balance()
            .call()
            .await
            .context("Failed to get balance from contract")?;

        // Convert from wei to ETH
        let balance_eth = balance_wei.as_u64() as f64 / 1e18;
        Ok(balance_eth)
    }
}

// TODO: Implement real blockchain interaction
// This will use ethers-rs to interact with deployed contracts
