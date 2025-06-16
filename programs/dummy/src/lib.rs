// Import the Anchor framework which provides a simplified way to write
// secure and verifiable Solana smart contracts
use anchor_lang::prelude::*;
// Import the ephemeral rollups SDK which allows for improved efficiency in certain Solana transaction types
use ephemeral_rollups_sdk::anchor::ephemeral;

// Import submodules of the program
pub mod constants;    // Contains program-wide constants like seeds and default values
pub mod error;        // Contains custom error definitions for the program
pub mod instructions; // Contains instruction logic for all program operations
pub mod state;        // Contains account state definitions for all program data structures

// Re-export submodules for easier access in other parts of the codebase
pub use constants::*;
pub use state::*;
pub use instructions::*;
pub use error::*;

// Define the program ID - this is the unique identifier for this Solana program
declare_id!("8LTncTFq6FgFw2n5oNJDZdBqWBfU7PZHDAk9ZzZ6kucW");

/// Events for tracking key platform actions
/// This event is emitted when a new strategy is created
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct StrategyCreatedEvent {
    pub strategy_vault: Pubkey,           // Address of the newly created strategy vault
    pub deposit_token_mint: Pubkey,       // Address of the token mint that users will deposit
    pub hedged_token_mint: Pubkey,        // Address of the token mint that will be used for hedging
    pub frequency_sec: u64,               // How often the strategy executes (in seconds)
    pub created_at: i64,                  // Timestamp when the strategy was created
}

// Implementation of Anchor's Event trait for serialization
impl anchor_lang::Event for StrategyCreatedEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

// Implementation of the discriminator for the event type
// This helps identify the event type in transaction logs
impl anchor_lang::Discriminator for StrategyCreatedEvent {
    const DISCRIMINATOR: &'static [u8] = b"strategy_created";
}

/// Event emitted when profits are transferred from strategy vault to treasury
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct ProfitTransferEvent {
    pub strategy_vault: Pubkey,       // Strategy vault from which profit was taken
    pub treasury_vault: Pubkey,       // Treasury vault to which profit was transferred
    pub amount_transferred: u64,      // Amount of tokens transferred
    pub timestamp: i64,               // When the transfer happened
}

impl anchor_lang::Event for ProfitTransferEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for ProfitTransferEvent {
    const DISCRIMINATOR: &'static [u8] = b"profit_transfer";
}

/// Event emitted when a user deposits funds into a strategy
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct UserDepositEvent {
    pub depositor: Pubkey,            // User who made the deposit
    pub strategy_vault: Pubkey,       // Strategy vault that received the funds
    pub amount: u64,                  // Amount of tokens deposited
    pub timestamp: i64,               // When the deposit was made
}

impl anchor_lang::Event for UserDepositEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for UserDepositEvent {
    const DISCRIMINATOR: &'static [u8] = b"user_deposit";
}

/// Event emitted when a user withdraws funds from a strategy
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct UserWithdrawEvent {
    pub depositor: Pubkey,            // User who withdrew funds
    pub strategy_vault: Pubkey,       // Strategy vault from which funds were withdrawn
    pub amount: u64,                  // Amount of tokens withdrawn
    pub timestamp: i64,               // When the withdrawal was made
}

impl anchor_lang::Event for UserWithdrawEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for UserWithdrawEvent {
    const DISCRIMINATOR: &'static [u8] = b"user_withdraw";
}

/// Main program module that defines all program instructions
#[program]
pub mod dummy {
    use super::*;

    /// Initialize the platform by creating the global configuration account
    /// This is the first instruction that must be called before using the platform
    pub fn initialize(
        ctx: Context<Initialize>,
        fee_bps: u64,                 // Fee in basis points (1/100th of a percent)
        min_profit_threshold: u64,    // Minimum profit required for a trade to execute
        jito_tip: u64,                // Tip amount for Jito MEV extraction
        max_retries: u8               // Maximum number of retries for failed operations
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx, 
            fee_bps, 
            min_profit_threshold, 
            jito_tip, 
            max_retries
        )
    }

    /// Create a new trading strategy with specified parameters
    pub fn create_strategy(
        ctx: Context<CreateStrategy>,
        frequency_sec: u64,           // How often the strategy executes (in seconds)
        duration_sec: u64,            // How long the strategy will be active (in seconds)
        percentage_hedge_bps: u64,    // Percentage of funds to hedge in basis points
        stop_loss_limit: u64,         // Price at which to trigger stop loss
        price_range: u64,             // Acceptable price range for trading
        back_off_delay: u64,          // Delay before retrying after failure
        back_off_retry: u64           // How many times to retry after failure
    ) -> Result<()> {
        instructions::create_strategy::handler(
            ctx,
            frequency_sec,
            duration_sec,
            percentage_hedge_bps,
            stop_loss_limit,
            price_range,
            back_off_delay,
            back_off_retry
        )
    }

    /// Allow users to deposit funds into a strategy
    /// Uses ephemeral transaction for efficiency
    #[ephemeral]
    pub fn user_deposit(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
        instructions::user_deposit::handler(ctx, amount)
    }

    /// Allow users to withdraw their funds from a strategy
    pub fn user_withdraw(ctx: Context<UserWithdraw>, amount: u64) -> Result<()> {
        instructions::user_withdraw::handler(ctx, amount)
    }

    /// Transfer profits from a strategy to the treasury
    /// Can only be called by the admin
    pub fn transfer_profit(ctx: Context<TransferProfit>, amount: u64) -> Result<()> {
        instructions::transfer_profit::handler(ctx, amount)
    }
}
