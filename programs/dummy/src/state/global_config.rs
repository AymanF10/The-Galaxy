use anchor_lang::prelude::*;
use crate::error::{ErrorCode};

/// Global configuration for the Intra-Pool Arbitrage Platform
/// Controls platform-wide parameters and administrative settings
#[account]
pub struct GlobalConfig {
    /// Platform fee percentage in basis points (0.01% increments)
    /// Allows flexible fee adjustment without code modifications
    pub fee_bps: u64,

    /// The authority that can update this config and manage the platform
    pub admin: Pubkey,
    
    /// Maximum number of transaction retry attempts
    /// Provides configurable resilience for trade execution
    pub max_retries: u8,
    
    /// Minimum profit threshold for executing trades
    /// Prevents executing trades with negligible returns
    pub min_profit_threshold: u64,
    
    /// Amount to tip Jito validators for priority transaction execution
    pub jito_tip: u64,
    
    /// Treasury PDA bump seed for deriving the address
    pub treasury_bump: u8,
    
    /// This account's bump seed for verification
    pub bump: u8,
}

impl GlobalConfig {
    /// Calculate the total size needed for this account
    /// Includes 8 bytes for the account discriminator + size of each field
    pub const LEN: usize = 8 + 32 + 8 + 1 + 8 + 8 + 1 + 1;

    /// Validates and updates platform configuration
    /// Ensures changes meet safety and operational constraints
    pub fn update_config(
        &mut self, 
        admin: &Pubkey,
        new_fee_bps: u64, 
        new_max_retries: u8,
        new_min_profit_threshold: u64,
        new_jito_tip: u64
    ) -> Result<()> {
        // Validate admin
        require!(
            self.admin == *admin, 
            ErrorCode::Unauthorized
        );

        // Validate fee basis points (max 100%)
        require!(
            new_fee_bps <= 10000, 
            ErrorCode::InvalidParameter
        );

        // Validate max retries (reasonable limit)
        require!(
            new_max_retries <= 10, 
            ErrorCode::InvalidParameter
        );

        // Update configuration parameters
        self.fee_bps = new_fee_bps;
        self.max_retries = new_max_retries;
        self.min_profit_threshold = new_min_profit_threshold;
        self.jito_tip = new_jito_tip;

        Ok(())
    }

    /// Checks if a trade meets the platform's profitability requirements
    pub fn is_trade_profitable(&self, estimated_profit: u64) -> bool {
        estimated_profit >= self.min_profit_threshold
    }

    /// Calculates platform fees for a given profit amount
    pub fn calculate_platform_fee(&self, gross_profit: u64) -> u64 {
        (gross_profit * self.fee_bps) / 10000
    }
}

/// Extension methods for additional configuration utilities
pub trait GlobalConfigExt {
    /// Provides a comprehensive configuration snapshot
    fn get_config_snapshot(&self) -> GlobalConfigSnapshot;
}

/// Snapshot of global configuration for external reference
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct GlobalConfigSnapshot {
    pub fee_bps: u64,
    pub max_retries: u8,
    pub min_profit_threshold: u64,
    pub jito_tip: u64,
}