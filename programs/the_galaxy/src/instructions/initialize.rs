use anchor_lang::prelude::*;
use crate::state::{Administrator, GlobalConfig, TreasuryVault};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct AdminInfo<'info> {
    #[account(mut)]
    pub deployer: Signer<'info>,

    #[account(
        init,
        payer = deployer,
        space = 8 + Administrator::INIT_SPACE,
        seeds = [b"administrators"],
        bump,
    )]
    pub admin: Account<'info, Administrator>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"administrators"],
        bump = administrators.administrators_bump,
        constraint = administrators.administrators.contains(&admin.key()) @ErrorCode::OnlyAdmin,
    )]
    pub administrators: Account<'info, Administrator>,

    #[account(
        init,
        payer = admin,
        space = 8 + GlobalConfig::INIT_SPACE,
        seeds = [b"global_config"],
        bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryVault::INIT_SPACE,
        seeds = [b"treasury"],
        bump,
    )]
    pub treasury: Account<'info, TreasuryVault>,

    pub system_program: Program<'info, System>,
}

pub fn initialize_administrators(ctx: Context<AdminInfo>, admin_pubkey: Pubkey) -> Result<()> {
    let admin_info = &mut ctx.accounts.admin;
    admin_info.administrators = vec![admin_pubkey];
    admin_info.administrators_bump = ctx.bumps.admin;
    msg!("Administrator account initialized with admin: {}", admin_pubkey);
    Ok(())
}

pub fn initialize_config_treasury(
    ctx: Context<Initialize>,
    fee_bps: u64,
    min_profit_threshold: u64,
    max_retries: u8,
) -> Result<()> {
    require!(fee_bps <= 10000, ErrorCode::InvalidParameter);
    require!(max_retries <= 3, ErrorCode::InvalidParameter);
    
    let global_config_info = &mut ctx.accounts.global_config;
    let treasury_info = &mut ctx.accounts.treasury;
    
    global_config_info.fee_bps = fee_bps;
    global_config_info.admin = ctx.accounts.admin.key();
    global_config_info.min_profit_threshold = min_profit_threshold;
    global_config_info.max_retries = max_retries;
    global_config_info.global_config_bump = ctx.bumps.global_config;
    
    treasury_info.total_fees_collected = 0;
    treasury_info.created_at = Clock::get()?.unix_timestamp;
    treasury_info.last_withdrawal_time = 0;
    treasury_info.total_withdrawn = 0;
    treasury_info.authority = ctx.accounts.admin.key();
    treasury_info.treasury_bump = ctx.bumps.treasury;
    
    let (_, treasury_authority_bump) = 
        Pubkey::find_program_address(&[b"treasury_authority"], ctx.program_id);
    treasury_info.treasury_authority_bump = treasury_authority_bump;
    
    msg!(
        "Global config initialized with fee: {}bps, min profit: {}, max retries: {}",
        fee_bps,
        min_profit_threshold,
        max_retries
    );
    
    Ok(())
}

#[event]
pub struct InitializeEvent {
    pub admin: Pubkey,
    pub fee_bps: u64,
    pub min_profit_threshold: u64,
    pub max_retries: u8,
}
