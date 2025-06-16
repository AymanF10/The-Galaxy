//! Platform Initialization Instruction
//!
//! This instruction is the first that must be called when setting up the platform.
//! It creates the GlobalConfig and Treasury PDAs that will manage platform-wide settings
//! and store accumulated profits. Only one GlobalConfig should exist for the platform.

use anchor_lang::prelude::*;
use crate::state::GlobalConfig;
use crate::error::ErrorCode;

/// Accounts required for initializing the Turbin3 platform
///
/// This instruction creates the foundational accounts needed for platform operation
/// and sets the initial platform parameters like fees and profit thresholds.
#[derive(Accounts)]
#[instruction(fee_bps: u64, min_profit_threshold: u64, jito_tip: u64, max_retries: u8)]
pub struct Initialize<'info> {
    /// The admin user who is initializing the platform
    /// This address will have exclusive rights to update platform settings
    /// and perform administrative actions like transferring profits
    #[account(mut)]
    pub admin: Signer<'info>,

    /// The global configuration PDA that stores platform-wide settings
    /// This is created using the "global_config" seed
    /// There should only be one GlobalConfig for the entire platform
    #[account(
        init,
        payer = admin,
        space = GlobalConfig::LEN,
        seeds = [b"global_config"],
        bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    /// The treasury PDA that will collect platform fees and profits
    /// This account will hold funds that can be withdrawn by the admin
    /// It's created with the "treasury" seed
    /// CHECK: This is a PDA that will be used as the treasury
    #[account(
        seeds = [b"treasury"],
        bump,
    )]
    pub treasury: UncheckedAccount<'info>,

    /// Required to create new accounts
    pub system_program: Program<'info, System>,
    
    /// Required to check if accounts satisfy rent-exempt requirements
    pub rent: Sysvar<'info, Rent>,
}

/// Handler for the initialize instruction
///
/// @param ctx: Context for the instruction including all accounts
/// @param fee_bps: Platform fee in basis points (1 bp = 0.01%)
/// @param min_profit_threshold: Minimum profit required to execute trades
/// @param jito_tip: Amount to tip Jito validators for priority inclusion
/// @param max_retries: Maximum number of retries for failed operations
///
/// @return Result indicating success or failure
pub fn handler(ctx: Context<Initialize>, fee_bps: u64, min_profit_threshold: u64, jito_tip: u64, max_retries: u8) -> Result<()> {
    // Validate that fee is not greater than 100% (10000 basis points)
    require!(fee_bps <= 10000, ErrorCode::InvalidParameter);
    
    // Initialize all fields in the global configuration account
    let global_config = &mut ctx.accounts.global_config;
    global_config.admin = ctx.accounts.admin.key();
    global_config.fee_bps = fee_bps;
    global_config.min_profit_threshold = min_profit_threshold;
    global_config.jito_tip = jito_tip;
    global_config.max_retries = max_retries;
    
    // Store bump seeds for future PDA derivation verification
    global_config.treasury_bump = ctx.bumps.treasury;
    global_config.bump = ctx.bumps.global_config;
    
    // Emit an event to notify listeners that platform initialization occurred
    // This can be monitored by off-chain services to track platform creation
    emit!(InitializeEvent {
        admin: ctx.accounts.admin.key(),
        fee_bps,
        min_profit_threshold,
        jito_tip,
        max_retries,
    });
    
    Ok(())
}

/// Event emitted when the platform is successfully initialized
///
/// This event helps track when and how the platform was set up
/// and provides transparency about initial configuration parameters
#[event]
pub struct InitializeEvent {
    /// The admin who initialized the platform and has administrative privileges
    pub admin: Pubkey,
    
    /// The platform fee in basis points (1/100th of a percent)
    /// e.g., 50 represents 0.5% fee on all profits
    pub fee_bps: u64,
    
    /// The minimum profit threshold for executing trades
    /// Trades with profit below this threshold will be rejected
    pub min_profit_threshold: u64,
    
    /// The amount to tip Jito validators for priority transaction inclusion
    /// Helps ensure critical transactions get processed quickly
    pub jito_tip: u64,
    
    /// The maximum number of retries for failed operations
    /// Provides resilience for transient failures in the network
    pub max_retries: u8,
}

