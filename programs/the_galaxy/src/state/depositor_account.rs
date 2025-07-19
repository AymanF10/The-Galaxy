use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct DepositorAccount {
    pub depositor: Pubkey,
    
    pub total_amount_deposited: u64,
    
    pub last_deposit_time: i64,
    
    pub depositor_bump: u8,
}