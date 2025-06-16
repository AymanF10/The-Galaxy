use anchor_lang::prelude::*;

/// Comprehensive error codes for the Intra-Pool Arbitrage Platform
/// Provides granular error reporting for various failure scenarios
#[error_code]
pub enum ErrorCode {
    // Ownership and Access Errors
    #[msg("Invalid account owner: Operation not permitted")]
    InvalidOwner,

    #[msg("Only Admin Can Call This Instruction")]
    OnlyAdmin,

    #[msg("Token Mint Are Different. Ensure Same")]
    TokenMismatch,

    #[msg("Specified Strategy Vault Is Disabled")]
    InactiveStrategy,

    #[msg("Cannot Withdraw From Strategy Vault During Delegation")]
    VaultInDelegation,
    
    #[msg("Unauthorized access: User lacks required permissions")]
    Unauthorized,

    // Financial and Trading Errors
    #[msg("Insufficient funds for the requested operation")]
    InsufficientFunds,
    
    #[msg("Trade does not meet minimum profitability threshold")]
    ProfitTooLow,
    
    #[msg("Price deviation exceeds configured risk parameters")]
    PriceDeviationTooHigh,

    // Mint and Token Validation Errors
    #[msg("Invalid token mint: Operation cannot proceed")]
    InvalidMint,
    
    #[msg("Token transfer failed: Validation error")]
    TokenTransferFailed,

    // Strategy and Configuration Errors
    #[msg("Invalid strategy configuration: Parameters out of acceptable range")]
    InvalidStrategyConfiguration,
    
    #[msg("Strategy is not currently active")]
    StrategyInactive,

    // Arithmetic and Computational Errors
    #[msg("Arithmetic overflow detected: Calculation exceeds maximum value")]
    ArithmeticOverflow,
    
    #[msg("Arithmetic underflow detected: Calculation below minimum value")]
    ArithmeticUnderflow,

    // Timing and Execution Errors
    #[msg("Invalid timestamp: Operation timing constraint violated")]
    InvalidTimestamp,
    
    #[msg("Maximum retry limit exceeded")]
    MaxRetriesExceeded,

    // Parameter Validation Errors
    #[msg("Invalid parameter provided: Value does not meet requirements")]
    InvalidParameter,

    // Vault and Account Errors
    #[msg("Vault is empty or has insufficient capital")]
    VaultEmpty,
    
    #[msg("Account initialization failed")]
    AccountInitializationFailed,

    // Generic Operational Errors
    #[msg("Operation not allowed in current state")]
    OperationNotAllowed,
}

/// Extension trait for additional error handling utilities
pub trait ErrorExt {
    /// Provides a more detailed error context
    fn detailed_message(&self) -> String;
}

impl ErrorExt for ErrorCode {
    fn detailed_message(&self) -> String {
        match self {
            ErrorCode::InvalidOwner => "The account owner does not match the required authorization.".to_string(),
            ErrorCode::Unauthorized => "You do not have permission to perform this action.".to_string(),
            ErrorCode::InsufficientFunds => "The account lacks sufficient funds to complete the operation.".to_string(),
            // Add more detailed messages for other error variants
            _ => format!("Error: {:?}", self),
        }
    }
}
