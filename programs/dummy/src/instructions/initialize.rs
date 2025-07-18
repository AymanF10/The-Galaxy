use anchor_lang::prelude::*;
use crate::state::{Administrator, GlobalConfig, TreasuryVault};
use crate::error::ErrorCode;

// Define the accounts needed for the admin initialization instruction
// This sets up the initial administrator for the platform
#[derive(Accounts)]
pub struct AdminInfo<'info> {
    // The deployer who is creating the admin account
    // Pays for the transaction and account creation
    #[account(mut)]
    pub deployer: Signer<'info>,

    // The administrator account being created
    // Stores the list of admin public keys
    #[account(
        init,  // Initialize a new account
        payer = deployer,  // Deployer pays for the account creation
        space = 8 + Administrator::INIT_SPACE,  // Allocate enough space for the account
        seeds = [b"administrators"],  // PDA seed
        bump,  // Store the bump in the context
    )]
    pub admin: Account<'info, Administrator>,

    // Required by Solana for creating new accounts
    pub system_program: Program<'info, System>,
}

// Define the accounts needed for the platform initialization instruction
// This sets up the global configuration and treasury for the platform
#[derive(Accounts)]
pub struct Initialize<'info> {
    // The admin initializing the platform
    // Must be in the administrators list
    #[account(mut)]
    pub admin: Signer<'info>,

    // The administrator account containing authorized admins
    // Used to verify the signer has admin privileges
    #[account(
        mut,
        seeds = [b"administrators"],
        bump = administrators.administrators_bump,
        constraint = administrators.administrators.contains(&admin.key()) @ErrorCode::OnlyAdmin,
    )]
    pub administrators: Account<'info, Administrator>,

    // The global configuration account being created
    // Stores platform-wide settings
    #[account(
        init,
        payer = admin,
        space = 8 + GlobalConfig::INIT_SPACE,
        seeds = [b"global_config"],
        bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // The treasury account being created
    // Collects and manages platform fees
    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryVault::INIT_SPACE,
        seeds = [b"treasury"],
        bump,
    )]
    pub treasury: Account<'info, TreasuryVault>,

    // Required by Solana for creating new accounts
    pub system_program: Program<'info, System>,
}

// Implementation of the initialize_administrators instruction
// This creates the administrator account with the first admin
pub fn initialize_administrators(ctx: Context<AdminInfo>, admin_pubkey: Pubkey) -> Result<()> {
    // Get a mutable reference to the administrator account
    let admin_info = &mut ctx.accounts.admin;
    
    // Initialize the administrators list with the provided admin public key
    admin_info.administrators = vec![admin_pubkey];
    
    // Store the bump seed for future PDA verification
    admin_info.administrators_bump = ctx.bumps.admin;
    
    // Log the successful initialization
    msg!("Administrator account initialized with admin: {}", admin_pubkey);
    
    Ok(())
}

// Implementation of the initialize_config_treasury instruction
// This creates the global configuration and treasury accounts
pub fn initialize_config_treasury(
    ctx: Context<Initialize>,
    fee_bps: u64,
    min_profit_threshold: u64,
    max_retries: u8,
) -> Result<()> {
    // Validate the input parameters
    // Ensure fee is within reasonable bounds (0-100%)
    require!(fee_bps <= 10000, ErrorCode::InvalidParameter);
    
    // Ensure max retries is not too high (to prevent excessive gas costs)
    require!(max_retries <= 3, ErrorCode::InvalidParameter);
    
    // Get mutable references to the accounts
    let global_config_info = &mut ctx.accounts.global_config;
    let treasury_info = &mut ctx.accounts.treasury;
    
    // Initialize the global configuration
    global_config_info.fee_bps = fee_bps;
    global_config_info.admin = ctx.accounts.admin.key();
    global_config_info.min_profit_threshold = min_profit_threshold;
    global_config_info.max_retries = max_retries;
    global_config_info.global_config_bump = ctx.bumps.global_config;
    
    // Initialize the treasury
    treasury_info.total_fees_collected = 0;
    treasury_info.created_at = Clock::get()?.unix_timestamp;
    treasury_info.last_withdrawal_time = 0;
    treasury_info.total_withdrawn = 0;
    treasury_info.authority = ctx.accounts.admin.key();
    treasury_info.treasury_bump = ctx.bumps.treasury;
    
    // Calculate the treasury authority bump
    // This is used for signing transactions on behalf of the treasury
    let (_, treasury_authority_bump) = 
        Pubkey::find_program_address(&[b"treasury_authority"], ctx.program_id);
    treasury_info.treasury_authority_bump = treasury_authority_bump;
    
    // Log the successful initialization
    msg!(
        "Global config initialized with fee: {}bps, min profit: {}, max retries: {}",
        fee_bps,
        min_profit_threshold,
        max_retries
    );
    
    Ok(())
}

/// Event emitted when the platform is initialized
/// Records the initial configuration parameters
#[event]
pub struct InitializeEvent {
    /// The admin who initialized the platform
    pub admin: Pubkey,
    
    /// The initial fee percentage in basis points
    pub fee_bps: u64,
    
    /// The initial minimum profit threshold
    pub min_profit_threshold: u64,
    
    /// The initial maximum retry count
    pub max_retries: u8,
}
