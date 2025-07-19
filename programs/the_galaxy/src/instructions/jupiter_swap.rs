use anchor_lang::{
    prelude::*,
    solana_program::{instruction::Instruction, program::invoke_signed},
};
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use jupiter_aggregator::program::Jupiter;
use crate::{
    constants::*,
    error::ErrorCode,
    state::*,
};

declare_program!(jupiter_aggregator);

pub fn jupiter_program_id() -> Pubkey {
    jupiter_aggregator::ID
}

#[derive(Accounts)]
pub struct ExecuteJupiterSwap<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [ADMIN_SEED],
        bump = admins.administrators_bump,
        constraint = admins.is_admin(&admin.key()) @ ErrorCode::OnlyAdmin,
    )]
    pub admins: Box<Account<'info, Administrator>>,
    
    pub input_mint: InterfaceAccount<'info, Mint>,
    pub input_mint_program: Interface<'info, TokenInterface>,
    pub output_mint: InterfaceAccount<'info, Mint>,
    pub output_mint_program: Interface<'info, TokenInterface>,

    #[account(
        mut,
        constraint = strategy_vault.is_active @ ErrorCode::InactiveStrategy,
        constraint = strategy_vault.is_delegated @ ErrorCode::NotDelegated,
        constraint = strategy_vault.is_output_token_allowed(&output_mint.key()) @ ErrorCode::InvalidMint,
        seeds = [
            STRATEGY_VAULT_SEED,
            strategy_vault.deposit_token_mint.key().as_ref(),
            &[strategy_vault.risk_level],
        ],
        bump = strategy_vault.strategy_vault_bump,
    )]
    pub strategy_vault: Box<Account<'info, StrategyVault>>,

    #[account(
        mut,
        associated_token::mint=input_mint,
        associated_token::authority=strategy_vault,
        associated_token::token_program=input_mint_program,
    )]
    pub strategy_input_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint=output_mint,
        associated_token::authority=strategy_vault,
        associated_token::token_program=output_mint_program,
    )]
    pub strategy_output_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(address = jupiter_program_id())]
    pub jupiter_program: Program<'info, Jupiter>,
}

pub fn execute_jupiter_swap(ctx: Context<ExecuteJupiterSwap>, swap_data: Vec<u8>, slippage_bps: Option<u16>) -> Result<()> {
    require_keys_eq!(
        *ctx.accounts.jupiter_program.key,
        jupiter_program_id(),
        ErrorCode::InvalidJupiterProgram
    );
    
    let strategy_vault = &mut ctx.accounts.strategy_vault;
    
    if let Some(requested_slippage) = slippage_bps {
        require!(
            requested_slippage <= strategy_vault.max_swap_slippage_bps,
            ErrorCode::SlippageTooHigh
        );
    }
    
    let accounts: Vec<solana_program::instruction::AccountMeta> = ctx
        .remaining_accounts
        .iter()
        .map(|acc| {
            let is_signer = acc.key == &ctx.accounts.strategy_vault.key();
            solana_program::instruction::AccountMeta {
                pubkey: *acc.key,
                is_signer,
                is_writable: acc.is_writable,
            }
        })
        .collect();

    let accounts_infos: Vec<AccountInfo> = ctx
        .remaining_accounts
        .iter()
        .map(|acc| acc.clone())
        .collect();

    let seeds = &[
        STRATEGY_VAULT_SEED,
        ctx.accounts.strategy_vault.deposit_token_mint.as_ref(),
        &[ctx.accounts.strategy_vault.risk_level],
        &[ctx.accounts.strategy_vault.strategy_vault_bump],
    ];
    
    let signer_seeds = &[&seeds[..]];

    let input_balance_before = ctx.accounts.strategy_input_token_account.amount;
    let output_balance_before = ctx.accounts.strategy_output_token_account.amount;

    invoke_signed(
        &Instruction {
            program_id: ctx.accounts.jupiter_program.key(),
            accounts,
            data: swap_data,
        },
        &accounts_infos,
        signer_seeds,
    )?;

    let input_balance_after = ctx.accounts.strategy_input_token_account.amount;
    let output_balance_after = ctx.accounts.strategy_output_token_account.amount;

    strategy_vault.swap_count += 1;
    strategy_vault.last_swap_time = Clock::get()?.unix_timestamp;

    msg!("Swap executed successfully");
    msg!("Input token {} amount: {} -> {}", 
        ctx.accounts.input_mint.key(), 
        input_balance_before, 
        input_balance_after
    );
    msg!("Output token {} amount: {} -> {}", 
        ctx.accounts.output_mint.key(),
        output_balance_before,
        output_balance_after
    );

    emit!(SwapEvent {
        strategy_vault: ctx.accounts.strategy_vault.key(),
        input_mint: ctx.accounts.input_mint.key(),
        output_mint: ctx.accounts.output_mint.key(),
        input_amount: input_balance_before - input_balance_after,
        output_amount: output_balance_after - output_balance_before,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[event]
pub struct SwapEvent {
    pub strategy_vault: Pubkey,
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub input_amount: u64,
    pub output_amount: u64,
    pub timestamp: i64,
} 