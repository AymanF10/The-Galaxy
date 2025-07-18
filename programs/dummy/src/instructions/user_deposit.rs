use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TransferChecked, transfer_checked, TokenInterface}
};

use crate::state::{DepositorAccount, StrategyVault};
use crate::error::ErrorCode;

// Define the accounts needed for depositing and withdrawing funds
// This instruction handles user interactions with strategy vaults
#[derive(Accounts)]
#[instruction(risk_level: u8)]
pub struct UserDeposit<'info> {
    // The user making the deposit or withdrawal
    // Signs the transaction and pays for any account creation
    #[account(mut)]
    pub depositor: Signer<'info>,

    // The token mint being deposited or withdrawn
    // Must match the strategy vault's deposit token
    #[account()]
    pub deposit_token: InterfaceAccount<'info, Mint>,

    // The user's token account
    // Source for deposits and destination for withdrawals
    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
        constraint = depositor_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    // The account tracking this user's deposits
    // Created if this is the user's first deposit
    #[account(
        init_if_needed,
        payer = depositor,
        space = 8 + DepositorAccount::INIT_SPACE,
        // We derive a unique PDA for each depositor-token combination
        seeds = [b"depositor", depositor.key().as_ref(), deposit_token.key().as_ref()],
        bump,
    )]
    pub depositor_account: Account<'info, DepositorAccount>,

    // The strategy vault receiving the deposit or processing the withdrawal
    // Must be active for deposits and not delegated for withdrawals
    #[account(
        mut,
        seeds = [b"strategy_vault", deposit_token.key().as_ref(), &risk_level.to_be_bytes()],
        bump = strategy_vault.strategy_vault_bump,
        constraint = strategy_vault.deposit_token_mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The token account owned by the strategy vault
    // Destination for deposits and source for withdrawals
    #[account(
        mut,
        constraint = vault_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
        constraint = vault_token_account.owner == strategy_vault.key() @ ErrorCode::InvalidOwner,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    // Required for token operations
    pub token_program: Interface<'info, TokenInterface>,

    // Required for creating associated token accounts
    pub associated_token_program: Program<'info, AssociatedToken>,

    // Required by Solana for creating new accounts
    pub system_program: Program<'info, System>,
}

// Implementation of the user deposit instruction
// This function handles the logic for depositing tokens into the platform
pub fn create_deposit(ctx: Context<UserDeposit>, _risk_level: u8, amount: u64) -> Result<()> {
    // Get mutable references to the relevant accounts
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    
    // Verify the strategy is active before accepting deposits
    require!(strategy_vault_info.is_active == true, ErrorCode::InactiveStrategy);
    
    // Transfer tokens from the user's account to the strategy vault
    // This is a checked transfer that verifies the token mint and decimals
    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.depositor_token_account.to_account_info(),
                to: ctx.accounts.vault_token_account.to_account_info(),
                authority: ctx.accounts.depositor.to_account_info(),
                mint: ctx.accounts.deposit_token.to_account_info(),
            },
        ),
        amount,
        ctx.accounts.deposit_token.decimals,
    )?;

    // Update the depositor account with the new deposit information
    depositor_account_info.depositor = ctx.accounts.depositor.key();
    depositor_account_info.total_amount_deposited = depositor_account_info
        .total_amount_deposited
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    depositor_account_info.last_deposit_time = Clock::get()?.unix_timestamp;
    depositor_account_info.depositor_bump = ctx.bumps.depositor_account;
    
    // Update the strategy vault's total deposits
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Emit an event to record the deposit
    emit!(DepositEvent {
        depositor: ctx.accounts.depositor.key(),
        deposit_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

// Implementation of the user withdraw instruction
// This function handles the logic for withdrawing tokens from the platform
pub fn withdraw(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
    // Get mutable references to the relevant accounts
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    
    // Verify the strategy is not currently delegated (in use by a trading bot)
    // This prevents withdrawals during active trading sessions
    require!(strategy_vault_info.is_delegated == false, ErrorCode::VaultInDelegation);

    // Verify the user has enough funds to withdraw
    require!(
        depositor_account_info.total_amount_deposited >= amount,
        ErrorCode::InsufficientFunds
    );
    
    // Verify the vault has enough tokens to process the withdrawal
    require!(
        ctx.accounts.vault_token_account.amount >= amount,
        ErrorCode::InsufficientFunds
    );
    
    // Update the depositor's balance
    depositor_account_info.total_amount_deposited = depositor_account_info.total_amount_deposited
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    // Create the seeds for the strategy vault PDA signer
    // This allows the vault to sign for token transfers
    let vault_authority_seeds = &[
        b"strategy_vault",
        strategy_vault_info.deposit_token_mint.as_ref(),
        &risk_level.to_be_bytes(),
        &[strategy_vault_info.strategy_vault_bump],
    ];
    
    // Transfer tokens from the strategy vault to the user's account
    // This is a checked transfer that verifies the token mint and decimals
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.depositor_token_account.to_account_info(),
                authority: strategy_vault_info.to_account_info(),
                mint: ctx.accounts.deposit_token.to_account_info(),
            },
            &[vault_authority_seeds],
        ),
        amount,
        ctx.accounts.deposit_token.decimals,
    )?;
    
    // Update the strategy vault's total deposits
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    // Emit an event to record the withdrawal
    emit!(WithdrawEvent {
        depositor: ctx.accounts.depositor.key(),
        withdraw_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        withdrawal_time: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

// Event emitted when a user makes a deposit
// Records deposit details for transparency and tracking
#[event]
pub struct DepositEvent {
    // The user who made the deposit
    pub depositor: Pubkey,
    
    // The token mint that was deposited
    pub deposit_token: Pubkey,
    
    // The amount of tokens deposited
    pub amount: u64,
    
    // Timestamp when the deposit was made
    pub timestamp: i64,
}

// Event emitted when a user makes a withdrawal
// Records withdrawal details for transparency and tracking
#[event]
pub struct WithdrawEvent {
    // The user who made the withdrawal
    pub depositor: Pubkey,
    
    // The token mint that was withdrawn
    pub withdraw_token: Pubkey,
    
    // The amount of tokens withdrawn
    amount: u64,
    
    // Timestamp when the withdrawal was made
    withdrawal_time: i64,
}