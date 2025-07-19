use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TransferChecked, transfer_checked, TokenInterface}
};

use crate::state::{DepositorAccount, StrategyVault};
use crate::error::ErrorCode;

#[derive(Accounts)]
#[instruction(risk_level: u8)]
pub struct UserDeposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    #[account()]
    pub deposit_token: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        constraint = depositor_token_account.owner == depositor.key() @ ErrorCode::InvalidOwner,
        constraint = depositor_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = depositor,
        space = 8 + DepositorAccount::INIT_SPACE,
        seeds = [b"depositor", depositor.key().as_ref(), deposit_token.key().as_ref()],
        bump,
    )]
    pub depositor_account: Account<'info, DepositorAccount>,

    #[account(
        mut,
        seeds = [b"strategy_vault", deposit_token.key().as_ref(), &risk_level.to_be_bytes()],
        bump = strategy_vault.strategy_vault_bump,
        constraint = strategy_vault.deposit_token_mint == deposit_token.key() @ ErrorCode::InvalidMint,
    )]
    pub strategy_vault: Account<'info, StrategyVault>,

    #[account(
        mut,
        constraint = vault_token_account.mint == deposit_token.key() @ ErrorCode::InvalidMint,
        constraint = vault_token_account.owner == strategy_vault.key() @ ErrorCode::InvalidOwner,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn create_deposit(ctx: Context<UserDeposit>, _risk_level: u8, amount: u64) -> Result<()> {
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    
    require!(strategy_vault_info.is_active == true, ErrorCode::InactiveStrategy);
    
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

    depositor_account_info.depositor = ctx.accounts.depositor.key();
    depositor_account_info.total_amount_deposited = depositor_account_info
        .total_amount_deposited
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    depositor_account_info.last_deposit_time = Clock::get()?.unix_timestamp;
    depositor_account_info.depositor_bump = ctx.bumps.depositor_account;
    
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;
    
    emit!(DepositEvent {
        depositor: ctx.accounts.depositor.key(),
        deposit_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

pub fn withdraw(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
    let strategy_vault_info = &mut ctx.accounts.strategy_vault;
    let depositor_account_info = &mut ctx.accounts.depositor_account;
    
    require!(strategy_vault_info.is_delegated == false, ErrorCode::VaultInDelegation);

    require!(
        depositor_account_info.total_amount_deposited >= amount,
        ErrorCode::InsufficientFunds
    );
    
    require!(
        ctx.accounts.vault_token_account.amount >= amount,
        ErrorCode::InsufficientFunds
    );
    
    depositor_account_info.total_amount_deposited = depositor_account_info.total_amount_deposited
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    let vault_authority_seeds = &[
        b"strategy_vault",
        strategy_vault_info.deposit_token_mint.as_ref(),
        &risk_level.to_be_bytes(),
        &[strategy_vault_info.strategy_vault_bump],
    ];
    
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
    
    strategy_vault_info.total_deposits = strategy_vault_info.total_deposits
        .checked_sub(amount)
        .ok_or(ErrorCode::ArithmeticUnderflow)?;
    
    emit!(WithdrawEvent {
        depositor: ctx.accounts.depositor.key(),
        withdraw_token: ctx.accounts.deposit_token.key(),
        amount: amount,
        withdrawal_time: Clock::get()?.unix_timestamp,
    });
    
    Ok(())
}

#[event]
pub struct DepositEvent {
    pub depositor: Pubkey,
    pub deposit_token: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawEvent {
    pub depositor: Pubkey,
    pub withdraw_token: Pubkey,
    pub amount: u64,
    pub withdrawal_time: i64,
}