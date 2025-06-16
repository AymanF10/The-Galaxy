use anchor_lang::prelude::*;

// This struct defines the TreasuryVault which secures all profits on the base layer
// before they are distributed to depositors
#[account]
pub struct TreasuryVault {
    // The admin authority that can manage this vault
    pub admin: Pubkey,
    
    // Total profits secured in this vault across all tokens
    // This is a running total of all profits ever collected
    pub total_profits_secured: u64,
    
    // Total amount of profits that have been distributed to depositors
    pub total_profits_distributed: u64,
    
    // Number of successful arbitrage trades that have contributed to this vault
    pub total_successful_trades: u64,
    
    // Timestamp of the last profit distribution
    pub last_distribution_time: i64,
    
    // Bump seed for this PDA
    pub bump: u8,
}

impl TreasuryVault {
    // Calculate the total size needed for this account
    // 8 bytes for the account discriminator + size of each field
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 8 + 1;
}