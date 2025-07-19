use anchor_lang::prelude::*;


#[account]
#[derive(InitSpace)]
pub struct TreasuryVault {
   
    pub total_fees_collected: u64,
    
    pub created_at: i64,
 
    pub last_withdrawal_time: i64,
    
    pub total_withdrawn: u64,
    
    pub authority: Pubkey,
    
    pub treasury_bump: u8,
    
    pub treasury_authority_bump: u8,
}
