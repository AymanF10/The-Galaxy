use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken, 
    token::TokenAccount,
    token_interface::{Mint, TokenAccount as InterfaceTokenAccount, TokenInterface}
};

use crate::state::{GlobalConfig, StrategyVault, Administrator};
use crate::constants::*;
use crate::error::ErrorCode;

// ============= CREATE STRATEGY =============

#[derive(Accounts)]
#[instruction(risk_level: u8)]
pub struct CreateStrategy<'info> {
    #[account(
        mut,
        constraint = admins.administrators.contains(&admin.key()) @ErrorCode::OnlyAdmin,
    )]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"administrators"],
        bump = admins.administrators_bump,
    )]
    pub admins: Account<'info, Administrator>,

    #[account(
        seeds = [b"global_config"],
        bump = global_config.global_config_bump,
        constraint = global_config.admin == admin.key() @ ErrorCode::Unauthorized,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    pub deposit_token_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        space = 8 + StrategyVault::INIT_SPACE,
        seeds = [b"strategy_vault", deposit_token_mint.key().as_ref(), &risk_level.to_be_bytes()],
        bump,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = deposit_token_mint,
        associated_token::authority = strategy_vault,
    )]
    pub vault_token_account: InterfaceAccount<'info, InterfaceTokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn init_strategy(
    ctx: Context<CreateStrategy>,
    risk_level: u8,
) -> Result<()> {
    require!(risk_level > 0 && risk_level <= 3, ErrorCode::InvalidParameter);
    
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    
    strategy_vault_info.deposit_token_mint = ctx.accounts.deposit_token_mint.key();
    strategy_vault_info.total_deposits = 0;
    strategy_vault_info.created_at = Clock::get()?.unix_timestamp;
    strategy_vault_info.risk_level = risk_level;
    strategy_vault_info.is_active = true;
    strategy_vault_info.is_delegated = false;
    strategy_vault_info.strategy_vault_bump = ctx.bumps.strategy_vault;
    
    strategy_vault_info.max_swap_slippage_bps = match risk_level {
        1 => 30,  // Conservative: 0.3% slippage
        2 => 50,  // Moderate: 0.5% slippage
        3 => 100, // Aggressive: 1% slippage
        _ => 50,  // Default to moderate if unknown risk level
    };
    
    strategy_vault_info.allowed_output_mints = Vec::new();
    strategy_vault_info.swap_count = 0;
    strategy_vault_info.last_swap_time = 0;
    
    msg!(
        "Strategy vault created for token {} with risk level {}",
        ctx.accounts.deposit_token_mint.key(),
        risk_level
    );
    
    emit!(CreateStrategyEvent {
        admin: ctx.accounts.admin.key(),
        deposit_token_mint: ctx.accounts.deposit_token_mint.key(),
        risk_level,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

#[event]
pub struct CreateStrategyEvent {
    pub admin: Pubkey,
    pub deposit_token_mint: Pubkey,
    pub risk_level: u8,
    pub timestamp: i64,
}

// ============= DELEGATE STRATEGY =============

#[derive(Accounts)]
pub struct DelegateStrategy<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [ADMIN_SEED],
        bump = admins.administrators_bump,
        constraint = admins.is_admin(&admin.key()) @ ErrorCode::OnlyAdmin,
    )]
    pub admins: Box<Account<'info, Administrator>>,
    
    #[account(mut)]
    pub global_config: Box<Account<'info, GlobalConfig>>,
    
    #[account(
        mut,
        constraint = strategy_vault.is_active @ ErrorCode::InactiveStrategy,
        seeds = [
            STRATEGY_VAULT_SEED,
            strategy_vault.deposit_token_mint.key().as_ref(),
            &[strategy_vault.risk_level],
        ],
        bump = strategy_vault.strategy_vault_bump,
    )]
    pub strategy_vault: Box<Account<'info, StrategyVault>>,
    
    #[account(
        mut,
        constraint = vault_token_account.mint == strategy_vault.deposit_token_mint @ ErrorCode::TokenMismatch,
    )]
    pub vault_token_account: Box<Account<'info, TokenAccount>>,
    
    pub system_program: Program<'info, System>,
}

pub fn delegate_strategy(ctx: Context<DelegateStrategy>, delegate: bool) -> Result<()> {
    let strategy_vault = &mut ctx.accounts.strategy_vault;
    strategy_vault.is_delegated = delegate;
    msg!("Strategy vault {} delegated status set to: {}", strategy_vault.key(), delegate);
    
    emit!(DelegateStrategyEvent {
        admin: ctx.accounts.admin.key(),
        strategy_vault: ctx.accounts.strategy_vault.key(),
        delegated: delegate,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

#[event]
pub struct DelegateStrategyEvent {
    pub admin: Pubkey,
    pub strategy_vault: Pubkey,
    pub delegated: bool,
    pub timestamp: i64,
} 