use anchor_lang::prelude::*;

// Define the Administrator account structure
// This account keeps track of all admin public keys that have special privileges
#[account]
#[derive(InitSpace)]
pub struct Administrator {
    // List of public keys that have admin privileges
    // Admins can perform special operations like creating strategies and managing the platform
    #[max_len(10)]  // Maximum of 10 admins allowed
    pub administrators: Vec<Pubkey>,
    
    // Bump seed used to derive this PDA (Program Derived Address)
    // Stored for verification in future transactions
    pub administrators_bump: u8,
}