use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::ephemeral;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;
pub use instructions::*;
pub use error::*;

declare_id!("8LTncTFq6FgFw2n5oNJDZdBqWBfU7PZHDAk9ZzZ6kucW");

/// Events for tracking key platform actions
#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct StrategyCreatedEvent {
    pub strategy_vault: Pubkey,
    pub deposit_token_mint: Pubkey,
    pub hedged_token_mint: Pubkey,
    pub frequency_sec: u64,
    pub created_at: i64,
}

impl anchor_lang::Event for StrategyCreatedEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for StrategyCreatedEvent {
    const DISCRIMINATOR: &'static [u8] = b"strategy_created";
}

#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct ProfitTransferEvent {
    pub strategy_vault: Pubkey,
    pub treasury_vault: Pubkey,
    pub amount_transferred: u64,
    pub timestamp: i64,
}

impl anchor_lang::Event for ProfitTransferEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for ProfitTransferEvent {
    const DISCRIMINATOR: &'static [u8] = b"profit_transfer";
}

#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct UserDepositEvent {
    pub depositor: Pubkey,
    pub strategy_vault: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

impl anchor_lang::Event for UserDepositEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for UserDepositEvent {
    const DISCRIMINATOR: &'static [u8] = b"user_deposit";
}

#[derive(Debug, Clone, AnchorSerialize, AnchorDeserialize)]
pub struct UserWithdrawEvent {
    pub depositor: Pubkey,
    pub strategy_vault: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

impl anchor_lang::Event for UserWithdrawEvent {
    fn data(&self) -> Vec<u8> {
        self.try_to_vec().unwrap_or_default()
    }
}

impl anchor_lang::Discriminator for UserWithdrawEvent {
    const DISCRIMINATOR: &'static [u8] = b"user_withdraw";
}

#[program]
pub mod dummy {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        fee_bps: u64,
        min_profit_threshold: u64,
        jito_tip: u64,
        max_retries: u8
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx, 
            fee_bps, 
            min_profit_threshold, 
            jito_tip, 
            max_retries
        )
    }

    pub fn create_strategy(
        ctx: Context<CreateStrategy>,
        frequency_sec: u64,
        duration_sec: u64,
        percentage_hedge_bps: u64,
        stop_loss_limit: u64,
        price_range: u64,
        back_off_delay: u64,
        back_off_retry: u64
    ) -> Result<()> {
        instructions::create_strategy::handler(
            ctx,
            frequency_sec,
            duration_sec,
            percentage_hedge_bps,
            stop_loss_limit,
            price_range,
            back_off_delay,
            back_off_retry
        )
    }

    #[ephemeral]
    pub fn user_deposit(ctx: Context<UserDeposit>, amount: u64) -> Result<()> {
        instructions::user_deposit::handler(ctx, amount)
    }

    pub fn user_withdraw(ctx: Context<UserWithdraw>, amount: u64) -> Result<()> {
        instructions::user_withdraw::handler(ctx, amount)
    }

    pub fn transfer_profit(ctx: Context<TransferProfit>, amount: u64) -> Result<()> {
        instructions::transfer_profit::handler(ctx, amount)
    }
}
