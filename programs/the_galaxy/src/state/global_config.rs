use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct GlobalConfig {

    pub fee_bps: u64,

    pub admin: Pubkey,
    
    pub max_retries: u8,
    
    pub min_profit_threshold: u64,
    
    pub global_config_bump: u8,
}