//This instruction will handle all logic related to a user depositing funds (SOL or SPL tokens) into the platform, as specified in Requirement 1.1. It will create or credit the user's DepositorAccount and transfer funds to the appropriate StrategyVault

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
token_interface::{Mint, TokenAccount, TransferChecked, transfer_checked, TokenInterface}
};

use crate::state::{DepositorAccount, /*GlobalConfig,*/ StrategyVault};
use crate::error::ErrorCode;


// This struct defines the accounts required for the user deposit instruction
// It handles depositing tokens from a user wallet into the strategy vault
// and updates the user's depositor account record
#[derive(Accounts)]
#[instruction(token_to_deposit: Pubkey, risk_level: u8)]
pub struct UserDeposit<'info> {
    // The user who is depositing funds
    // Must sign the transaction to authorize token transfer
    #[account(mut)]
    pub depositor: Signer<'info>,

    // The token mint of the asset being deposited
    // Used to ensure all accounts are for the same token
    #[account(
        constraint = deposit_token.key() == token_to_deposit @ErrorCode::TokenMismatch,
    )]
    pub deposit_token: InterfaceAccount<'info, Mint>,

    // The user's token account from which funds will be transferred
    // Must be owned by the depositor and match the specified token mint
    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
        constraint = depositor_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    // The depositor's account PDA which tracks their deposits and profits
    // Created on first deposit if it doesn't exist yet
    // Uses the depositor's address and token mint as seeds for uniqueness
    #[account(
        init_if_needed,
        payer = depositor,
        space = 8 + DepositorAccount::INIT_SPACE,
        // todo!() prolly needs to tie depositor_account to risk level so user can deposit into many
        // todo!() risk levels.... might not be needed as deposit_token is unique across each strategy vault
        seeds = [b"depositor", depositor.key().as_ref(), token_to_deposit.key().as_ref()],
        bump,
    )]
    pub depositor_account: Account<'info, DepositorAccount>,

    // The strategy vault where the funds will be deposited
    // Must exist and be configured for the specified token mint
    #[account(
        mut,
        seeds = [b"strategy_vault", deposit_token.key().as_ref(), &risk_level.to_be_bytes()],
        bump = strategy_vault.strategy_vault_bump,
        constraint = strategy_vault.deposit_token_mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    // The token account owned by the strategy vault PDA: created on first deposit
    // This is where the deposited tokens will be stored
    #[account(
        mut,
        constraint = vault_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
        constraint = vault_token_account.owner == strategy_vault.key() @ ErrorCode::InvalidOwner,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    /*  The PDA that has authority over the vault token account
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
        bump = global_config.global_config_bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,*/

    // Required programs
    // The token program for token transfers
    pub token_program: Interface<'info, TokenInterface>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    // The system program for creating accounts
    pub system_program: Program<'info, System>,
    // The rent sysvar for rent-exempt checks
    //pub rent: Sysvar<'info, Rent>,
}

// Implementation of the user deposit instruction
// This function handles the logic for depositing tokens into the platform
pub fn create_deposit(ctx: Context<UserDeposit>, /*risk_level: u8,*/ amount: u64) -> Result<()> {
    
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    
    // Ensure Strategy Is Active
    require!(strategy_vault_info.is_active == true, ErrorCode::InactiveStrategy);
    
    // Transfer tokens from the depositor Token Account to the vault token Account
    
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

    // Update the depositor account with the new deposit amount
    depositor_account_info.depositor = ctx.accounts.depositor.key();
    depositor_account_info.total_amount_deposited = depositor_account_info
        .total_amount_deposited
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    depositor_account_info.last_deposit_time = Clock::get()?.unix_timestamp;
    depositor_account_info.depositor_bump = ctx.bumps.depositor_account;
    

    // Update the strategy vault's total capital
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    
    // Emit an event for the deposit for transparency and tracking
    // This provides an on-chain record of the deposit
    // Can be used by frontends to show transaction history
    emit!(DepositEvent {
        depositor: ctx.accounts.depositor.key(),
        deposit_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}


pub fn withdraw(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    
    // User Can Only Withdraw When Strategy Vault Is Not Delegated
    require!(strategy_vault_info.is_delegated == false, ErrorCode::VaultInDelegation);

    // Check if the user has enough funds to withdraw
    require!(
        depositor_account_info.total_amount_deposited >= amount,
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
    depositor_account_info.total_amount_deposited = depositor_account_info.total_amount_deposited
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    
    // Get the vault authority seeds for signing
    // These seeds are used to derive the PDA that can sign on behalf of the vault
    // This allows the vault to authorize token transfers without requiring a private key
    let vault_authority_seeds = &[
        b"strategy_vault",
        strategy_vault_info.to_account_info().key.as_ref(),
        &strategy_vault_info.risk_level.to_be_bytes(),
        &[strategy_vault_info.strategy_vault_bump],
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
                authority: strategy_vault_info.to_account_info(),
                mint: ctx.accounts.deposit_token.to_account_info(),
            },
            &[vault_authority_seeds],
        ),
        amount,
        ctx.accounts.deposit_token.decimals,
    )?;
    
    // Update the strategy vault's total capital
    // This ensures the vault tracks the reduction in available capital
    // Using checked_sub to prevent underflow errors
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    // Emit an event for the withdrawal for transparency and tracking
    // This provides an on-chain record of the withdrawal
    // Can be used by frontends to show transaction history
    emit!(WithdrawEvent {
        depositor: ctx.accounts.depositor.key(),
        withdraw_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        withdrawal_time: Clock::get()?.unix_timestamp,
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
    pub deposit_token: Pubkey,
    
    // The amount that was deposited
    // Recorded in the token's native units
    pub amount: u64,
    
    // The timestamp when the deposit occurred
    // Unix timestamp in seconds
    pub timestamp: i64,
}

#[event]
pub struct WithdrawEvent {
    pub depositor: Pubkey,

    pub withdraw_token: Pubkey,

    amount: u64,

    withdrawal_time: i64,
}