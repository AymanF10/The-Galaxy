use anchor_lang::prelude::*;

// Define the StrategyVault account structure
// Each strategy vault represents a specific trading strategy with its own risk profile
// Users can deposit tokens into these vaults to participate in the strategy
#[account]
#[derive(InitSpace)]
pub struct StrategyVault {
    // The token mint used for deposits in this strategy
    // Each strategy vault is specific to one token type
    // For example, a USDC strategy vault would only accept USDC deposits
    pub deposit_token_mint: Pubkey,
    
    // Total amount of tokens deposited into this strategy
    // This is the sum of all user deposits minus withdrawals
    // Represents the total capital available for trading
    pub total_deposits: u64,
    
    // Timestamp when the strategy was created
    // Useful for tracking strategy performance over time
    pub created_at: i64,
    
    // Risk level of the strategy (higher = more aggressive)
    // Determines trading parameters and risk tolerance
    // Typically ranges from 1 (conservative) to 3 (aggressive)
    pub risk_level: u8,
    
    // Whether the strategy is currently active
    // Inactive strategies cannot accept new deposits
    // Admins can deactivate strategies that aren't performing well
    pub is_active: bool,
    
    // Whether the strategy is currently delegated to a trading bot
    // When delegated, users cannot withdraw their funds
    // This prevents withdrawals during active trading sessions
    pub is_delegated: bool,
    
    // Bump seed used to derive this PDA (Program Derived Address)
    // Stored for verification in future transactions
    pub strategy_vault_bump: u8,
}