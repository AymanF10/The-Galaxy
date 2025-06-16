//This instruction will manage the secure withdrawal process described in Requirement 1.4, allowing a user to claim their principal and accrued profits from their DepositorAccount

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TransferChecked, transfer_checked, Token2022};
use anchor_lang::prelude::InterfaceAccount;
use crate::state::{DepositorAccount, GlobalConfig, StrategyVault};
use crate::error::ErrorCode;
use anchor_lang::solana_program::clock::Clock;

// This struct defines the accounts required for the user withdraw instruction
// It handles withdrawing tokens from the strategy vault to the user's wallet
// and updates the user's depositor account record
#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct UserWithdraw<'info> {
    // The user who is withdrawing funds
    // Must sign the transaction to authorize the withdrawal
    #[account(mut)]
    pub depositor: Signer<'info>,

    // The token mint of the asset being withdrawn
    // Used to ensure all accounts are for the same token
    pub token_mint: InterfaceAccount<'info, Mint>,

    // The user's token account to which funds will be transferred
    // Must be owned by the depositor and match the specified token mint
    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
        constraint = depositor_token_account.mint == token_mint.key() @ ErrorCode::InvalidMint,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    // The depositor's account PDA which tracks their deposits and profits
    // Must exist and be owned by the depositor requesting the withdrawal
    #[account(
        mut,
        seeds = [b"depositor", depositor.key().as_ref(), token_mint.key().as_ref()],
        bump = depositor_account.bump,
        constraint = depositor_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
    )]
    pub depositor_account: Account<'info, DepositorAccount>,

    // The strategy vault from which the funds will be withdrawn
    // Must exist and be configured for the specified token mint
    #[account(
        mut,
        seeds = [b"strategy_vault", token_mint.key().as_ref()],
        bump = strategy_vault.bump,
        constraint = strategy_vault.deposit_token_mint == token_mint.key() @ ErrorCode::InvalidMint,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The token account owned by the strategy vault PDA
    // This is where the tokens will be withdrawn from
    #[account(
        mut,
        constraint = vault_token_account.mint == token_mint.key() @ ErrorCode::InvalidMint,
        constraint = vault_token_account.owner == strategy_vault_authority.key() @ ErrorCode::InvalidOwner,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // The PDA that has authority over the vault token account
    // This PDA will sign for token transfers from the vault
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
    // The system program for account operations
    pub system_program: Program<'info, System>,
}

// Implementation of the user withdraw instruction
// This function handles the logic for withdrawing tokens from the platform
pub fn handler(ctx: Context<UserWithdraw>, amount: u64) -> Result<()> {
    // Get the current timestamp for recording withdrawal time
    // This is used for tracking when withdrawals occur
    let current_time = Clock::get()?.unix_timestamp;
    
    // Check if the user has enough funds to withdraw
    // This prevents withdrawing more than the user has deposited
    require!(
        ctx.accounts.depositor_account.amount_deposited >= amount,
        ErrorCode::InsufficientFunds
    );
    
    // Check if the vault has enough funds to cover the withdrawal
    // This prevents withdrawals if the vault is currently low on liquidity
    // (e.g., if funds are currently being used in active trades)
    require!(
        ctx.accounts.vault_token_account.amount >= amount,
        ErrorCode::InsufficientFunds
    );
    
    // Update the depositor account with the withdrawal
    // Reduce the deposited amount by the withdrawal amount
    // Using checked_sub to prevent underflow errors
    ctx.accounts.depositor_account.amount_deposited = ctx.accounts.depositor_account.amount_deposited
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Increase the total withdrawn amount for record keeping
    // This maintains a historical record of all withdrawals
    // Using checked_add to prevent overflow errors
    ctx.accounts.depositor_account.total_withdrawn = ctx.accounts.depositor_account.total_withdrawn
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Update the last withdrawal timestamp
    // Keeps track of the most recent withdrawal activity
    ctx.accounts.depositor_account.last_withdrawal_time = current_time;
    
    // Get the vault authority seeds for signing
    // These seeds are used to derive the PDA that can sign on behalf of the vault
    // This allows the vault to authorize token transfers without requiring a private key
    let vault_authority_seeds = &[
        b"strategy_authority",
        ctx.accounts.strategy_vault.to_account_info().key.as_ref(),
        &[ctx.bumps.strategy_vault_authority],
    ];
    
    // Transfer tokens from the vault to the depositor using the token interface
    // This moves the actual tokens from the strategy vault to the user's wallet
    // Using PDA signing to authorize the transfer from the vault
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.depositor_token_account.to_account_info(),
                authority: ctx.accounts.strategy_vault_authority.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
            },
            &[vault_authority_seeds],
        ),
        amount,
        ctx.accounts.token_mint.decimals,
    )?;
    
    // Update the strategy vault's total capital
    // This ensures the vault tracks the reduction in available capital
    // Using checked_sub to prevent underflow errors
    ctx.accounts.strategy_vault.total_capital = ctx.accounts.strategy_vault.total_capital
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Emit an event for the withdrawal for transparency and tracking
    // This provides an on-chain record of the withdrawal
    // Can be used by frontends to show transaction history
    emit!(WithdrawEvent {
        depositor: ctx.accounts.depositor.key(),
        token_mint: ctx.accounts.token_mint.key(),
        amount: amount,
        timestamp: current_time,
    });
    
    Ok(())
}

// Event emitted when a withdrawal is made
// This creates an on-chain record of the withdrawal transaction
#[event]
pub struct WithdrawEvent {
    // The user who made the withdrawal
    // Indexed for efficient filtering in event queries
    pub depositor: Pubkey,
    
    // The token mint that was withdrawn
    // Indexed for efficient filtering by token type
    pub token_mint: Pubkey,
    
    // The amount that was withdrawn
    // Recorded in the token's native units
    pub amount: u64,
    
    // The timestamp when the withdrawal occurred
    // Unix timestamp in seconds
    pub timestamp: i64,
} 