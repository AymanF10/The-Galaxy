use anchor_lang::prelude::*;
use jupiter_aggregator::program::Jupiter;

pub mod constants;   
pub mod error;       
pub mod instructions;
pub mod state;       

pub use constants::*;
pub use state::*;
pub use instructions::*;

declare_id!("94J1bQPCAyoujZzsiALWCH12UQYSJEfq6neJDtbNHfW6");
declare_program!(jupiter_aggregator);

#[program]
pub mod the_galaxy {
    use super::*;

    pub fn init_admins(ctx: Context<AdminInfo>, admin_pubkey: Pubkey) -> Result<()> {
        instructions::initialize_administrators(ctx, admin_pubkey)
    }

    pub fn init_config_treasury(
        ctx: Context<Initialize>,
        fee_bps: u64,
        min_profit_threshold: u64,
        max_retries: u8
    ) -> Result<()> {
        instructions::initialize_config_treasury(
            ctx, 
            fee_bps, 
            min_profit_threshold, 
            max_retries
        )
    }

    pub fn create_strategy(
        ctx: Context<CreateStrategy>,
        risk_level: u8,
    ) -> Result<()> {
        instructions::init_strategy(ctx, risk_level)
    }

    pub fn user_deposit(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
        instructions::create_deposit(ctx, risk_level, amount)
    }

    pub fn user_withdraw(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
        instructions::withdraw(ctx, risk_level, amount)
    }
    
    pub fn execute_swap(
        ctx: Context<ExecuteJupiterSwap>, 
        swap_data: Vec<u8>,
        slippage_bps: Option<u16>
    ) -> Result<()> {
        instructions::execute_jupiter_swap(ctx, swap_data, slippage_bps)
    }
    
    pub fn delegate_strategy(ctx: Context<DelegateStrategy>, delegate: bool) -> Result<()> {
        instructions::delegate_strategy(ctx, delegate)
    }
}