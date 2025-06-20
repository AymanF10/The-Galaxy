// An administrative instruction to initialize a new StrategyVault. This allows for the future possibility of running multiple, concurrent arbitrage strategies, each with its own vault

use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken ,token_interface::{Mint, TokenAccount, TokenInterface}};

use crate::state::{GlobalConfig, StrategyVault, Administrator};
use crate::error::ErrorCode;

// This struct defines the accounts required for creating a new strategy vault
// It handles initializing a new arbitrage strategy with specific parameters
// and creates the necessary token accounts for holding deposited funds
#[derive(Accounts)]
#[instruction(risk_level: u8)]
pub struct CreateStrategy<'info> {
    // The admin user who is creating the strategy
    // Must sign the transaction and must be the authorized admin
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

    // The global configuration account
    // Contains platform-wide settings and admin authority
    // Used to verify the admin's authority to create strategies
    #[account(
        seeds = [b"global_config"],
        bump = global_config.global_config_bump,
        constraint = global_config.admin == admin.key() @ ErrorCode::Unauthorized,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // The deposit token mint
    // This is the token that users will deposit into the strategy
    pub deposit_token_mint: InterfaceAccount<'info, Mint>,

    // The strategy vault PDA to be created
    // This account will store the strategy parameters
    // Uses the deposit token mint as a seed for uniqueness
    #[account(
        init,
        payer = admin,
        space = 8 + StrategyVault::INIT_SPACE,
        seeds = [b"strategy_vault", deposit_token_mint.key().as_ref(), &risk_level.to_be_bytes()],
        bump,// !note will be delegated to ER
    )]
    pub strategy_vault: Account<'info, StrategyVault>,
/* 
    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryVault::INIT_SPACE,
        seeds = [b"treasury_vault", deposit_token_mint.key().as_ref()],
        bump,// ! note will be delegated to ER
    )]
    pub treasury_vault: Account<'info, TreasuryVault>,*/

    /*  The PDA that will have authority over the vault token account
    // This PDA can sign for token transfers from the vault
    /// CHECK: This is a PDA derived from the strategy vault
    #[account(
        seeds = [b"strategy_authority", strategy_vault.key().as_ref()],
        bump,
    )]
    pub strategy_vault_authority: UncheckedAccount<'info>,*/

    // The token account that will hold the deposited tokens
    // Initialized here and owned by the strategy_vault_authority PDA
    #[account(
        init,
        payer = admin,
        associated_token::mint = deposit_token_mint,
        associated_token::authority = strategy_vault,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // Required programs
    // The token program for token operations
    pub token_program: Interface<'info, TokenInterface>,
    // The associated token program for creating token accounts
    pub associated_token_program: Program<'info, AssociatedToken>,
    // The system program for creating accounts
    pub system_program: Program<'info, System>,
    // The rent sysvar for rent-exempt checks
    //pub rent: Sysvar<'info, Rent>,
}

// Implementation of the create strategy instruction
// This function handles the logic for initializing a new arbitrage strategy
pub fn init_strategy(
    ctx: Context<CreateStrategy>,
    risk_level: u8,
) -> Result<()> {
    
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    strategy_vault_info.set_inner(StrategyVault {
        deposit_token_mint: ctx.accounts.deposit_token_mint.key(),
        total_deposits: 0,
        created_at: Clock::get()?.unix_timestamp,
        risk_level,
        is_active: true,
        is_delegated: false,
        strategy_vault_bump: ctx.bumps.strategy_vault
    });

    
    // Emit an event for the strategy creation for transparency and tracking
    // This provides an on-chain record of the strategy creation
    // Can be used by frontends to show available strategies
    emit!(StrategyCreatedEvent {
        strategy_vault: ctx.accounts.strategy_vault.key(),
        deposit_token_mint: ctx.accounts.deposit_token_mint.key(),
        risk_level: risk_level,
        created_at: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

// Event emitted when a strategy is created
// This creates an on-chain record of the strategy creation
#[event]
pub struct StrategyCreatedEvent {
    // The address of the created strategy vault
    // Indexed for efficient filtering in event queries
    pub strategy_vault: Pubkey,
    
    // The deposit token mint
    // Indexed for efficient filtering by token type
    pub deposit_token_mint: Pubkey,
    
    pub risk_level: u8,
    
    // The timestamp when the strategy was created
    // Unix timestamp in seconds
    pub created_at: i64,
}