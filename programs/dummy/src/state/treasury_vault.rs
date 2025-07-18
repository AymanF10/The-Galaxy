use anchor_lang::prelude::*;

// Define the TreasuryVault account structure
// This account stores collected fees and manages platform revenue
#[account]
#[derive(InitSpace)]
pub struct TreasuryVault {
    // Total amount of fees collected by the platform
    // This increases as operations generate fees
    // Measured in the platform's native token (usually SOL)
    pub total_fees_collected: u64,
    
    // Timestamp when the treasury was created
    // Useful for tracking the platform's lifetime and fee collection rate
    pub created_at: i64,
    
    // Timestamp of the last fee withdrawal
    // Helps track when admins last withdrew funds from the treasury
    pub last_withdrawal_time: i64,
    
    // Total amount withdrawn from the treasury
    // Keeps track of all historical withdrawals by admins
    pub total_withdrawn: u64,
    
    // Authority that can withdraw funds from the treasury
    // Typically the admin who created the platform
    pub authority: Pubkey,
    
    // Bump seed used to derive this PDA (Program Derived Address)
    // Stored for verification in future transactions
    pub treasury_bump: u8,
    
    // Bump seed for the treasury authority PDA
    // Used when signing transactions on behalf of the treasury
    pub treasury_authority_bump: u8,
}
