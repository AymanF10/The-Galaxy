//A foundational instruction to set up the protocol's initial state. This would create the GlobalConfig and TreasuryVault PDAs, setting the admin and initial platform parameters.

use anchor_lang::prelude::*;
use crate::state::GlobalConfig;
use crate::error::ErrorCode;

// This struct defines the accounts required for initializing the platform
#[derive(Accounts)]
#[instruction(fee_bps: u64, min_profit_threshold: u64, jito_tip: u64, max_retries: u8)]
pub struct Initialize<'info> {
    // The admin user who is initializing the platform
    #[account(mut)]
    pub admin: Signer<'info>,

    // The global configuration PDA to be created
    #[account(
        init,
        payer = admin,
        space = GlobalConfig::LEN,
        seeds = [b"global_config"],
        bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // The treasury vault PDA to be created
    /// CHECK: This is a PDA that will be used as the treasury
    #[account(
        seeds = [b"treasury"],
        bump,
    )]
    pub treasury: UncheckedAccount<'info>,

    // Required programs
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

// Implementation of the initialize instruction
pub fn handler(ctx: Context<Initialize>, fee_bps: u64, min_profit_threshold: u64, jito_tip: u64, max_retries: u8) -> Result<()> {
    // Validate parameters
    require!(fee_bps <= 10000, ErrorCode::InvalidParameter); // Max 100%
    
    // Initialize the global configuration
    ctx.accounts.global_config.admin = ctx.accounts.admin.key();
    ctx.accounts.global_config.fee_bps = fee_bps;
    ctx.accounts.global_config.min_profit_threshold = min_profit_threshold;
    ctx.accounts.global_config.jito_tip = jito_tip;
    ctx.accounts.global_config.max_retries = max_retries;
    ctx.accounts.global_config.treasury_bump = ctx.bumps.treasury;
    ctx.accounts.global_config.bump = ctx.bumps.global_config;
    
    // Emit an event for the initialization
    emit!(InitializeEvent {
        admin: ctx.accounts.admin.key(),
        fee_bps,
        min_profit_threshold,
        jito_tip,
        max_retries,
    });
    
    Ok(())
}

// Event emitted when the platform is initialized
#[event]
pub struct InitializeEvent {
    // The admin who initialized the platform
    pub admin: Pubkey,
    
    // The platform fee in basis points
    pub fee_bps: u64,
    
    // The minimum profit threshold for executing trades
    pub min_profit_threshold: u64,
    
    // The amount to tip Jito validators
    pub jito_tip: u64,
    
    // The maximum number of retries for failed transactions
    pub max_retries: u8,
}

