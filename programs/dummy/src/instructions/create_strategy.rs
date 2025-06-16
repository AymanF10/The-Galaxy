// An administrative instruction to initialize a new StrategyVault. This allows for the future possibility of running multiple, concurrent arbitrage strategies, each with its own vault

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, Token2022};
use anchor_lang::prelude::InterfaceAccount;
use anchor_spl::associated_token::AssociatedToken;
use crate::state::{GlobalConfig, StrategyVault};
use crate::error::ErrorCode;
use anchor_lang::solana_program::clock::Clock;

// This struct defines the accounts required for creating a new strategy vault
// It handles initializing a new arbitrage strategy with specific parameters
// and creates the necessary token accounts for holding deposited funds
#[derive(Accounts)]
#[instruction(
    frequency_sec: u64,
    duration_sec: u64,
    percentage_hedge_bps: u64,
    stop_loss_limit: u64,
    price_range: u64,
    back_off_delay: u64,
    back_off_retry: u64
)]
pub struct CreateStrategy<'info> {
    // The admin user who is creating the strategy
    // Must sign the transaction and must be the authorized admin
    #[account(mut)]
    pub admin: Signer<'info>,

    // The global configuration account
    // Contains platform-wide settings and admin authority
    // Used to verify the admin's authority to create strategies
    #[account(
        seeds = [b"global_config"],
        bump = global_config.bump,
        constraint = global_config.admin == admin.key() @ ErrorCode::Unauthorized,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // The deposit token mint
    // This is the token that users will deposit into the strategy
    pub deposit_token_mint: InterfaceAccount<'info, Mint>,

    // The hedged token mint
    // This is the token that will be used for hedging in the strategy
    pub hedged_token_mint: InterfaceAccount<'info, Mint>,

    // The AMM to buy from
    // The decentralized exchange where the first leg of the arbitrage will execute
    /// CHECK: This is the address of the AMM to buy from
    pub buy_amm: UncheckedAccount<'info>,

    // The AMM to sell to
    // The decentralized exchange where the second leg of the arbitrage will execute
    /// CHECK: This is the address of the AMM to sell to
    pub sell_amm: UncheckedAccount<'info>,

    // The strategy vault PDA to be created
    // This account will store the strategy parameters and track performance
    // Uses the deposit token mint as a seed for uniqueness
    #[account(
        init,
        payer = admin,
        space = StrategyVault::LEN,
        seeds = [b"strategy_vault", deposit_token_mint.key().as_ref()],
        bump,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The PDA that will have authority over the vault token account
    // This PDA can sign for token transfers from the vault
    /// CHECK: This is a PDA derived from the strategy vault
    #[account(
        seeds = [b"strategy_authority", strategy_vault.key().as_ref()],
        bump,
    )]
    pub strategy_vault_authority: UncheckedAccount<'info>,

    // The token account that will hold the deposited tokens
    // Initialized here and owned by the strategy_vault_authority PDA
    #[account(
        init,
        payer = admin,
        token::mint = deposit_token_mint,
        token::authority = strategy_vault_authority,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // Required programs
    // The token program for token operations
    pub token_program: Program<'info, Token2022>,
    // The associated token program for creating token accounts
    pub associated_token_program: Program<'info, AssociatedToken>,
    // The system program for creating accounts
    pub system_program: Program<'info, System>,
    // The rent sysvar for rent-exempt checks
    pub rent: Sysvar<'info, Rent>,
}

// Implementation of the create strategy instruction
// This function handles the logic for initializing a new arbitrage strategy
pub fn handler(
    ctx: Context<CreateStrategy>,
    frequency_sec: u64,
    duration_sec: u64,
    percentage_hedge_bps: u64,
    stop_loss_limit: u64,
    price_range: u64,
    back_off_delay: u64,
    back_off_retry: u64
) -> Result<()> {
    // Get the current timestamp for recording creation time
    // This marks when the strategy was created
    let current_time = Clock::get()?.unix_timestamp;
    
    // Validate parameters to ensure they're within acceptable ranges
    // This prevents creating strategies with invalid parameters
    // Frequency must be positive to ensure periodic execution
    require!(frequency_sec > 0, ErrorCode::InvalidParameter);
    // Duration must be positive to set a valid timeframe
    require!(duration_sec > 0, ErrorCode::InvalidParameter);
    // Hedge percentage cannot exceed 100% (10000 basis points)
    require!(percentage_hedge_bps <= 10000, ErrorCode::InvalidParameter); // Max 100%
    
    // Initialize the strategy vault with all the provided parameters
    // This sets up the complete configuration for this arbitrage strategy
    
    // Set the execution schedule parameters
    ctx.accounts.strategy_vault.frequency_sec = frequency_sec;
    ctx.accounts.strategy_vault.duration_sec = duration_sec;
    
    // Set the token parameters
    ctx.accounts.strategy_vault.deposit_token_mint = ctx.accounts.deposit_token_mint.key();
    ctx.accounts.strategy_vault.hedged_token_mint = ctx.accounts.hedged_token_mint.key();
    ctx.accounts.strategy_vault.percentage_hedge_bps = percentage_hedge_bps;
    
    // Set the AMM parameters
    ctx.accounts.strategy_vault.buy_amm_key = ctx.accounts.buy_amm.key();
    ctx.accounts.strategy_vault.sell_amm_key = ctx.accounts.sell_amm.key();
    
    // Set the risk management parameters
    ctx.accounts.strategy_vault.stop_loss_limit = stop_loss_limit;
    ctx.accounts.strategy_vault.price_range = price_range;
    ctx.accounts.strategy_vault.back_off_delay = back_off_delay;
    ctx.accounts.strategy_vault.back_off_retry = back_off_retry;
    
    // Initialize counters and timestamps
    // Start with zero capital since no deposits have been made yet
    ctx.accounts.strategy_vault.total_capital = 0;
    // No trades executed yet, so profit is zero
    ctx.accounts.strategy_vault.last_trade_profit = 0;
    // No trades executed yet, so counter is zero
    ctx.accounts.strategy_vault.total_trades_executed = 0;
    // Record when this strategy was created
    ctx.accounts.strategy_vault.created_at = current_time;
    // No executions yet, so last execution time is zero
    ctx.accounts.strategy_vault.last_execution_time = 0;
    
    // Store the bump for future reference
    // Used for PDA address verification in constraints
    ctx.accounts.strategy_vault.bump = ctx.bumps.strategy_vault;
    
    // Emit an event for the strategy creation for transparency and tracking
    // This provides an on-chain record of the strategy creation
    // Can be used by frontends to show available strategies
    emit!(StrategyCreatedEvent {
        strategy_vault: ctx.accounts.strategy_vault.key(),
        deposit_token_mint: ctx.accounts.deposit_token_mint.key(),
        hedged_token_mint: ctx.accounts.hedged_token_mint.key(),
        created_at: current_time,
    });
    
    Ok(())
}

// Event emitted when a strategy is created
// This creates an on-chain record of the strategy creation
#[event]
pub struct StrategyCreatedEvent {
    // The address of the created strategy vault
    // Indexed for efficient filtering in event queries
    pub strategy_vault: Pubkey,
    
    // The deposit token mint
    // Indexed for efficient filtering by token type
    pub deposit_token_mint: Pubkey,
    
    // The hedged token mint
    // Identifies the token being hedged against
    pub hedged_token_mint: Pubkey,
    
    // The timestamp when the strategy was created
    // Unix timestamp in seconds
    pub created_at: i64,
}