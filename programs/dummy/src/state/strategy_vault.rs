//This file will contain the StrategyVault struct. This account is central to the arbitrage execution, holding the working capital and tracking trade performance

use anchor_lang::prelude::*;

// This struct defines the StrategyVault which is central to arbitrage execution
// It holds the working capital and tracks trade performance
#[account]
pub struct StrategyVault {
    // Frequency of strategy execution in seconds
    pub frequency_sec: u64,
    
    // Duration for which this strategy should run in seconds
    pub duration_sec: u64,
    
    // Mint address of the token being deposited
    pub deposit_token_mint: Pubkey,
    
    // Mint address of the token being hedged against
    pub hedged_token_mint: Pubkey,
    
    // Percentage to hedge in basis points (1/100 of a percent)
    pub percentage_hedge_bps: u64,
    
    // AMM to buy from
    pub buy_amm_key: Pubkey,
    
    // AMM to sell to
    pub sell_amm_key: Pubkey,
    
    // Optional risk parameters
    // Stop loss limit in basis points
    pub stop_loss_limit: u64,
    
    // Acceptable price range for execution in basis points
    pub price_range: u64,
    
    // Delay before retrying after a failure (in seconds)
    pub back_off_delay: u64,
    
    // Number of retries after backing off
    pub back_off_retry: u64,
    
    // Total capital currently in this vault
    pub total_capital: u64,
    
    // Profit/loss from the last executed trade (negative for loss)
    pub last_trade_profit: i64,
    
    // Total number of trades executed using this strategy
    pub total_trades_executed: u64,
    
    // Timestamp when this strategy was created
    pub created_at: i64,
    
    // Timestamp of the last trade execution
    pub last_execution_time: i64,
    
    // Bump seed for this PDA
    pub bump: u8,
}

impl StrategyVault {
    // Calculate the total size needed for this account
    // 8 bytes for the account discriminator + size of each field
    pub const LEN: usize = 8 + 8 + 8 + 32 + 32 + 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}