use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StrategyVault {
    pub deposit_token_mint: Pubkey,
    pub total_deposits: u64,
    pub created_at: i64,
    pub risk_level: u8,
    pub is_active: bool,
    pub is_delegated: bool,
    pub strategy_vault_bump: u8,
    
    // Jupiter Integration Fields
    pub max_swap_slippage_bps: u16,
    
    #[max_len(10)]
    pub allowed_output_mints: Vec<Pubkey>,
    
    pub swap_count: u64,
    pub last_swap_time: i64,
}

impl StrategyVault {
    pub fn get_default_slippage_bps(&self) -> u16 {
        match self.risk_level {
            1 => 30,  // Conservative: 0.3% slippage
            2 => 50,  // Moderate: 0.5% slippage
            3 => 100, // Aggressive: 1% slippage
            _ => 50,  // Default to moderate if unknown risk level
        }
    }
    
    pub fn is_output_token_allowed(&self, token_mint: &Pubkey) -> bool {
        if self.allowed_output_mints.is_empty() {
            return true;
        }
        
        self.allowed_output_mints.contains(token_mint)
    }
}