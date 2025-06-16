use anchor_lang::prelude::*;

// This struct defines the unique PDA created for each depositor
// It tracks their deposits, profits, and withdrawal history
#[account]
pub struct DepositorAccount {
    // The owner of this depositor account
    pub owner: Pubkey,
    
    // The mint of the token deposited
    pub token_mint: Pubkey,
    
    // Total amount deposited by this user (current balance)
    pub amount_deposited: u64,
    
    // Total profits earned by this depositor (cumulative)
    pub total_profits_earned: u64,
    
    // Total amount withdrawn by this depositor
    pub total_withdrawn: u64,
    
    // Timestamp of the initial deposit
    pub initial_deposit_time: i64,
    
    // Timestamp of the last deposit
    pub last_deposit_time: i64,
    
    // Timestamp of the last withdrawal
    pub last_withdrawal_time: i64,
    
    // Timestamp of the last profit distribution to this account
    pub last_profit_distribution_time: i64,
    
    // Bump seed for this PDA
    pub bump: u8,
}

impl DepositorAccount {
    // Calculate the total size needed for this account
    // 8 bytes for the account discriminator + size of each field
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}