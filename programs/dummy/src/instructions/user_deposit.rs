//This instruction will handle all logic related to a user depositing funds (SOL or SPL tokens) into the platform, as specified in Requirement 1.1. It will create or credit the user's DepositorAccount and transfer funds to the appropriate StrategyVault

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TransferChecked, transfer_checked, Token2022};
use anchor_lang::prelude::InterfaceAccount;
use crate::state::{DepositorAccount, GlobalConfig, StrategyVault};
use crate::error::ErrorCode;
use anchor_lang::solana_program::clock::Clock;

// This struct defines the accounts required for the user deposit instruction
// It handles depositing tokens from a user wallet into the strategy vault
// and updates the user's depositor account record
#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct UserDeposit<'info> {
    // The user who is depositing funds
    // Must sign the transaction to authorize token transfer
    #[account(mut)]
    pub depositor: Signer<'info>,

    // The token mint of the asset being deposited
    // Used to ensure all accounts are for the same token
    pub token_mint: InterfaceAccount<'info, Mint>,

    // The user's token account from which funds will be transferred
    // Must be owned by the depositor and match the specified token mint
    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
        constraint = depositor_token_account.mint == token_mint.key() @ ErrorCode::InvalidMint,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    // The depositor's account PDA which tracks their deposits and profits
    // Created on first deposit if it doesn't exist yet
    // Uses the depositor's address and token mint as seeds for uniqueness
    #[account(
        init_if_needed,
        payer = depositor,
        space = DepositorAccount::LEN,
        seeds = [b"depositor", depositor.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub depositor_account: Account<'info, DepositorAccount>,

    // The strategy vault where the funds will be deposited
    // Must exist and be configured for the specified token mint
    #[account(
        mut,
        seeds = [b"strategy_vault", token_mint.key().as_ref()],
        bump = strategy_vault.bump,
        constraint = strategy_vault.deposit_token_mint == token_mint.key() @ ErrorCode::InvalidMint,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The token account owned by the strategy vault PDA
    // This is where the deposited tokens will be stored
    #[account(
        mut,
        constraint = vault_token_account.mint == token_mint.key() @ ErrorCode::InvalidMint,
        constraint = vault_token_account.owner == strategy_vault_authority.key() @ ErrorCode::InvalidOwner,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // The PDA that has authority over the vault token account
    // This PDA can sign for token transfers from the vault
    /// CHECK: This is a PDA derived from the strategy vault
    #[account(
        seeds = [b"strategy_authority", strategy_vault.key().as_ref()],
        bump,
    )]
    pub strategy_vault_authority: UncheckedAccount<'info>,

    // Global configuration account
    // Contains platform-wide settings and parameters
    #[account(
        seeds = [b"global_config"],
        bump = global_config.bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,

    // Required programs
    // The token program for token transfers
    pub token_program: Program<'info, Token2022>,
    // The system program for creating accounts
    pub system_program: Program<'info, System>,
    // The rent sysvar for rent-exempt checks
    pub rent: Sysvar<'info, Rent>,
}

// Implementation of the user deposit instruction
// This function handles the logic for depositing tokens into the platform
pub fn handler(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
    // Get the current timestamp for recording deposit time
    // This is used for tracking when deposits occur and for profit calculations
    let current_time = Clock::get()?.unix_timestamp;
    
    // Initialize the depositor account if it's new
    // This happens on the user's first deposit of this token type
    if ctx.accounts.depositor_account.owner == Pubkey::default() {
        // Set the owner to the depositor's wallet address
        // This ensures only the depositor can withdraw these funds
        ctx.accounts.depositor_account.owner = ctx.accounts.depositor.key();
        
        // Record which token this account is for
        // Links this depositor account to the specific token mint
        ctx.accounts.depositor_account.token_mint = ctx.accounts.token_mint.key();
        
        // Initialize all counters to zero
        // Start with clean state for a new depositor
        ctx.accounts.depositor_account.amount_deposited = 0;
        ctx.accounts.depositor_account.total_profits_earned = 0;
        ctx.accounts.depositor_account.total_withdrawn = 0;
        
        // Record initial deposit time for profit calculation purposes
        // This timestamp may be used for calculating time-weighted profits
        ctx.accounts.depositor_account.initial_deposit_time = current_time;
        
        // Initialize profit distribution time
        // Set to current time as baseline for future distributions
        ctx.accounts.depositor_account.last_profit_distribution_time = current_time;
        
        // Store the bump for future reference
        // Used for PDA address verification in constraints
        ctx.accounts.depositor_account.bump = ctx.bumps.depositor_account;
    }
    
    // Update the depositor account with the new deposit amount
    // Using checked_add to prevent overflow errors
    ctx.accounts.depositor_account.amount_deposited = ctx.accounts.depositor_account.amount_deposited
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Update the last deposit timestamp
    // Keeps track of the most recent deposit activity
    ctx.accounts.depositor_account.last_deposit_time = current_time;
    
    // Transfer tokens from the depositor to the vault using the token interface
    // This moves the actual tokens from the user's wallet to the strategy vault
    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.depositor_token_account.to_account_info(),
                to: ctx.accounts.vault_token_account.to_account_info(),
                authority: ctx.accounts.depositor.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
            },
        ),
        amount,
        ctx.accounts.token_mint.decimals,
    )?;
    
    // Update the strategy vault's total capital
    // This ensures the vault tracks all deposited funds
    // Using checked_add to prevent overflow errors
    ctx.accounts.strategy_vault.total_capital = ctx.accounts.strategy_vault.total_capital
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Emit an event for the deposit for transparency and tracking
    // This provides an on-chain record of the deposit
    // Can be used by frontends to show transaction history
    emit!(DepositEvent {
        depositor: ctx.accounts.depositor.key(),
        token_mint: ctx.accounts.token_mint.key(),
        amount: amount,
        timestamp: current_time,
    });
    
    Ok(())
}

// Event emitted when a deposit is made
// This creates an on-chain record of the deposit transaction
#[event]
pub struct DepositEvent {
    // The user who made the deposit
    // Indexed for efficient filtering in event queries
    pub depositor: Pubkey,
    
    // The token mint that was deposited
    // Indexed for efficient filtering by token type
    pub token_mint: Pubkey,
    
    // The amount that was deposited
    // Recorded in the token's native units
    pub amount: u64,
    
    // The timestamp when the deposit occurred
    // Unix timestamp in seconds
    pub timestamp: i64,
}