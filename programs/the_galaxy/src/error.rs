use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    // Authentication and authorization errors
    #[msg("Invalid account owner: Operation not permitted")]
    InvalidOwner,

    #[msg("Only Admin Can Call This Instruction")]
    OnlyAdmin,

    #[msg("Unauthorized access: User lacks required permissions")]
    Unauthorized,
    
    // Token and vault operation errors
    #[msg("Token Mint Are Different. Ensure Same")]
    TokenMismatch,

    #[msg("Specified Strategy Vault Is Disabled")]
    InactiveStrategy,

    #[msg("Cannot Withdraw From Strategy Vault During Delegation")]
    VaultInDelegation,
    
    #[msg("Insufficient funds for the requested operation")]
    InsufficientFunds,
    
    // Trading and profitability errors
    #[msg("Trade does not meet minimum profitability threshold")]
    ProfitTooLow,
    
    #[msg("Price deviation exceeds safety threshold")]
    PriceDeviationTooHigh,
    
    // Arithmetic errors
    #[msg("Arithmetic operation overflowed")]
    ArithmeticOverflow,
    
    #[msg("Arithmetic operation underflowed")]
    ArithmeticUnderflow,
    
    // Validation errors
    #[msg("Invalid token mint: Operation cannot proceed")]
    InvalidMint,
    
    #[msg("Token transfer failed: Validation error")]
    TokenTransferFailed,

    #[msg("Invalid parameter provided: Value does not meet requirements")]
    InvalidParameter,

    // Jupiter integration errors
    #[msg("Strategy is not delegated: Cannot execute swap")]
    NotDelegated,
    
    #[msg("Invalid Jupiter program ID: Security check failed")]
    InvalidJupiterProgram,
    
    #[msg("Jupiter swap operation failed")]
    SwapFailed,
    
    #[msg("Slippage exceeds threshold for the strategy's risk level")]
    SlippageTooHigh,
}
