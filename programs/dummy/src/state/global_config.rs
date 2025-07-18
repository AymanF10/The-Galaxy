use anchor_lang::prelude::*;

// Define the GlobalConfig account structure
// This account stores platform-wide settings that affect all operations
#[account]
#[derive(InitSpace)]
pub struct GlobalConfig {
    // Platform fee percentage in basis points (1 BPS = 0.01%)
    // Example: 50 BPS = 0.5% fee on all profitable operations
    // Fees are collected in the treasury for platform sustainability
    pub fee_bps: u64,

    // The authority that can update this config and manage the platform
    // This is typically the admin who created the platform
    pub admin: Pubkey,
    
    // Maximum number of transaction retry attempts
    // If a transaction fails, it can be retried up to this many times
    // Helps with handling transient failures in a robust way
    pub max_retries: u8,
    
    // Minimum profit threshold for executing trades
    // Trades that would generate less profit than this are rejected
    // Prevents executing trades with negligible returns (in lamports)
    pub min_profit_threshold: u64,
    
    // Bump seed used to derive this PDA (Program Derived Address)
    // Stored for verification in future transactions
    pub global_config_bump: u8,
}