//! StrategyVault Account Definition
//! 
//! This file defines the StrategyVault struct, which is a central account in the arbitrage platform.
//! It stores all parameters related to an arbitrage strategy and tracks its performance metrics.
//! Each strategy has its own StrategyVault instance with unique configuration and capital.

use anchor_lang::prelude::*;

/// StrategyVault is the core account for storing strategy parameters and execution state
/// Each strategy operates independently with its own risk parameters, tokens, and timing rules
#[account]
#[derive(InitSpace)]
pub struct StrategyVault {
    /// How frequently the strategy should execute trades (in seconds)
    /// Lower values mean more frequent trading attempts
    //pub frequency_sec: u64,
    
    /// Total duration for which this strategy should remain active (in seconds)
    /// After this period expires, the strategy will no longer execute trades
    //pub duration_sec: u64,
    
    /// The token mint address for the primary deposit token
    /// Users deposit this token as capital for the strategy to use
    pub deposit_token_mint: Pubkey,
    
    /// The token mint address for the hedging token
    /// The strategy trades between deposit_token and this token
    //pub hedged_token_mint: Pubkey,
    
    /// Percentage of capital to allocate for hedging in basis points
    /// 10000 basis points = 100%, so 5000 would represent 50% of capital
    //pub percentage_hedge_bps: u64,
    
    /// Address of the AMM (Automated Market Maker) to buy tokens from
    /// The strategy will purchase hedged_token from this AMM
    //pub buy_amm_key: Pubkey,
    
    /// Address of the AMM (Automated Market Maker) to sell tokens to
    /// The strategy will sell hedged_token to this AMM
    //pub sell_amm_key: Pubkey,
    
    /// Risk management: Stop loss threshold in basis points
    /// If losses exceed this percentage, trading halts to prevent further losses
    //pub stop_loss_limit: u64,
    
    /// Risk management: Maximum acceptable price deviation in basis points
    /// Trades won't execute if price movements exceed this threshold
    //pub price_range: u64,
    
    /// Retry mechanism: Delay between operation attempts after failure (in seconds)
    /// Implements exponential backoff for resilience
    //pub back_off_delay: u64,
    
    /// Retry mechanism: Maximum number of retry attempts after a failure
    /// Prevents endless retrying of failed operations
    //pub back_off_retry: u64,
    
    /// Total amount of deposit tokens currently managed by this strategy
    /// Updated on deposits, withdrawals, and after trades
    pub total_deposits: u64,
    
    /// Profit or loss from the most recent trade execution
    /// Positive for profit, negative for loss (in deposit_token units)
    //pub last_trade_profit: i64,
    
    /// Counter for total number of trades executed by this strategy
    /// Used for analytics and performance tracking
    //pub total_trades_executed: u64,
    
    /// Unix timestamp (in seconds) when this strategy was created
    /// Used to track the strategy's age and performance over time
    pub created_at: i64,
    
    /// Unix timestamp (in seconds) of the most recent trade execution
    /// Used to determine when the next trade should be executed
    //pub last_execution_time: i64,

    // Risk Tolerance
    pub risk_level: u8,

    pub is_active: bool,

    pub is_delegated: bool,
    
    /// Bump seed value for this PDA (Program Derived Address)
    /// Required for address derivation and signing operations
    pub strategy_vault_bump: u8,
}

/* 
impl StrategyVault {
    /// Calculate the exact storage space needed for this account
    /// Anchor uses this to allocate the correct amount of account space
    /// 8 bytes for the account discriminator + the sum of all field sizes
    pub const LEN: usize = 8 + 8 + 8 + 32 + 32 + 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
    
    /// Checks if the strategy is due for execution based on frequency and last execution time
    /// @param current_time: The current unix timestamp
    /// @return: true if the strategy should execute now, false otherwise
    pub fn should_execute(&self, current_time: i64) -> bool {
        // If never executed or enough time has passed since last execution
        self.last_execution_time == 0 || 
            (current_time - self.last_execution_time) >= self.frequency_sec as i64
    }
    
    /// Checks if the strategy is still within its active duration period
    /// @param current_time: The current unix timestamp
    /// @return: true if the strategy is still active, false if expired
    pub fn is_active(&self, current_time: i64) -> bool {
        current_time <= self.created_at + self.duration_sec as i64
    }
}*/