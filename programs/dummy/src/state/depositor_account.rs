use anchor_lang::prelude::*;

// Define the DepositorAccount account structure
// This account tracks a user's deposits into a specific strategy vault
// Each user has one depositor account per strategy they participate in
#[account]
#[derive(InitSpace)]
pub struct DepositorAccount {
    // The public key of the user who made the deposit
    // This links the deposit to a specific wallet
    pub depositor: Pubkey,
    
    // Total amount of tokens deposited by this user
    // This is updated when the user deposits or withdraws
    // Represents the user's current balance in the strategy
    pub total_amount_deposited: u64,
    
    // Timestamp of the user's last deposit
    // Useful for tracking deposit history and calculating returns
    pub last_deposit_time: i64,
    
    // Bump seed used to derive this PDA (Program Derived Address)
    // Stored for verification in future transactions
    pub depositor_bump: u8,
}