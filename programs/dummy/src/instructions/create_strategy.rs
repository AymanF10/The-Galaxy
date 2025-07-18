use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_interface::{Mint, TokenAccount, TokenInterface}};

use crate::state::{GlobalConfig, StrategyVault, Administrator};
use crate::error::ErrorCode;

// Define the accounts needed for creating a new trading strategy
// This instruction sets up a strategy vault with specific risk parameters
#[derive(Accounts)]
#[instruction(risk_level: u8)]
pub struct CreateStrategy<'info> {
    // The admin creating the strategy
    // Must be in the administrators list
    #[account(
        mut,
        constraint = admins.administrators.contains(&admin.key()) @ErrorCode::OnlyAdmin,
    )]
    pub admin: Signer<'info>,

    // The administrator account containing authorized admins
    // Used to verify the signer has admin privileges
    #[account(
        mut,
        seeds = [b"administrators"],
        bump = admins.administrators_bump,
    )]
    pub admins: Account<'info, Administrator>,

    // The global configuration account
    // Contains platform-wide settings
    #[account(
        seeds = [b"global_config"],
        bump = global_config.global_config_bump,
        constraint = global_config.admin == admin.key() @ ErrorCode::Unauthorized,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // The token mint that will be used for this strategy
    // Determines which token can be deposited and traded
    pub deposit_token_mint: InterfaceAccount<'info, Mint>,

    // The strategy vault account being created
    // Stores strategy-specific parameters and state
    #[account(
        init,
        payer = admin,
        space = 8 + StrategyVault::INIT_SPACE,
        seeds = [b"strategy_vault", deposit_token_mint.key().as_ref(), &risk_level.to_be_bytes()],
        bump,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The token account owned by the strategy vault
    // Holds deposited tokens for trading
    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = deposit_token_mint,
        associated_token::authority = strategy_vault,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // Required by Solana for creating new accounts
    pub system_program: Program<'info, System>,
    
    // Required for token operations
    pub token_program: Interface<'info, TokenInterface>,
    
    // Required for creating associated token accounts
    pub associated_token_program: Program<'info, AssociatedToken>,
}

// Implementation of the create_strategy instruction
// This creates a new strategy vault with the specified risk level
pub fn init_strategy(
    ctx: Context<CreateStrategy>,
    risk_level: u8,
) -> Result<()> {
    // Validate the risk level
    // Risk levels are typically 1 (low), 2 (medium), or 3 (high)
    require!(risk_level > 0 && risk_level <= 3, ErrorCode::InvalidParameter);
    
    // Get a mutable reference to the strategy vault account
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    
    // Initialize the strategy vault with its parameters
    strategy_vault_info.deposit_token_mint = ctx.accounts.deposit_token_mint.key();
    strategy_vault_info.total_deposits = 0;
    strategy_vault_info.created_at = Clock::get()?.unix_timestamp;
    strategy_vault_info.risk_level = risk_level;
    strategy_vault_info.is_active = true;
    strategy_vault_info.is_delegated = false;
    strategy_vault_info.strategy_vault_bump = ctx.bumps.strategy_vault;
    
    // Log the successful creation of the strategy vault
    msg!(
        "Strategy vault created for token {} with risk level {}",
        ctx.accounts.deposit_token_mint.key(),
        risk_level
    );
    
    // Emit an event to record the strategy creation
    emit!(CreateStrategyEvent {
        admin: ctx.accounts.admin.key(),
        deposit_token_mint: ctx.accounts.deposit_token_mint.key(),
        risk_level,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

// Event emitted when a new strategy is created
// Records strategy creation details for transparency and tracking
#[event]
pub struct CreateStrategyEvent {
    // The admin who created the strategy
    pub admin: Pubkey,
    
    // The token mint used for this strategy
    pub deposit_token_mint: Pubkey,
    
    // The risk level of the strategy
    pub risk_level: u8,
    
    // Timestamp when the strategy was created
    pub timestamp: i64,
}