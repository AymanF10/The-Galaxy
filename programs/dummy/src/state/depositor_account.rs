use anchor_lang::prelude::*;

// This struct defines the unique PDA created for each depositor
// It tracks their deposits, profits, and withdrawal history
#[account]
#[derive(InitSpace)]
pub struct DepositorAccount {
    // The owner of this depositor account
    pub depositor: Pubkey,
    
    // The mint of the token deposited
    //pub token_mint: Pubkey,
    
    // Total amount deposited by this user (current balance)
    pub total_amount_deposited: u64,
    
    // Timestamp of the initial deposit
    //pub initial_deposit_time: i64,
    
    // Timestamp of the last deposit
    pub last_deposit_time: i64,
    
    // Bump seed for this PDA
    pub depositor_bump: u8,
}

/* 
impl DepositorAccount {
    // Calculate the total size needed for this account
    // 8 bytes for the account discriminator + size of each field
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}*/