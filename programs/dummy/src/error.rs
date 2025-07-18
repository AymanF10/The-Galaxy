use anchor_lang::prelude::*;


#[error_code]
pub enum ErrorCode {
    // Authentication and authorization errors
    
    /// Error when an account's owner is not as expected
    /// Prevents unauthorized operations on accounts
    #[msg("Invalid account owner: Operation not permitted")]
    InvalidOwner,  // Thrown when an account is owned by the wrong program or user

    /// Error when a non-admin attempts to call an admin-only instruction
    /// Enforces access control for privileged operations
    #[msg("Only Admin Can Call This Instruction")]
    OnlyAdmin,  // Thrown when someone who isn't an admin tries to perform admin actions

    /// Error when an unauthorized user attempts a restricted operation
    /// Enforces access control throughout the platform
    #[msg("Unauthorized access: User lacks required permissions")]
    Unauthorized,  // General authorization error for non-admin specific cases
    
    // Token and vault operation errors
    
    /// Error when token mints don't match in a transaction
    /// Ensures operations only occur between compatible tokens
    #[msg("Token Mint Are Different. Ensure Same")]
    TokenMismatch,  // Thrown when trying to interact with mismatched token types

    /// Error when attempting to use a strategy vault that is disabled
    /// Prevents operations on inactive strategies
    #[msg("Specified Strategy Vault Is Disabled")]
    InactiveStrategy,  // Thrown when trying to use a strategy that's been disabled

    /// Error when attempting to withdraw from a strategy during delegation
    /// Prevents withdrawals during active trading operations
    #[msg("Cannot Withdraw From Strategy Vault During Delegation")]
    VaultInDelegation,  // Thrown when trying to withdraw while strategy is being used
    
    /// Error when an account has insufficient funds for an operation
    /// Prevents operations that would result in negative balances
    #[msg("Insufficient funds for the requested operation")]
    InsufficientFunds,  // Thrown when trying to withdraw/transfer more than available
    
    // Trading and profitability errors
    
    /// Error when a trade's profit is below the minimum threshold
    /// Prevents executing unprofitable or marginally profitable trades
    #[msg("Trade does not meet minimum profitability threshold")]
    ProfitTooLow,  // Thrown when a trade would generate too little profit
    
    /// Error when price deviation exceeds safety parameters
    /// Protects against extreme market volatility and manipulation
    #[msg("Price deviation exceeds safety threshold")]
    PriceDeviationTooHigh,  // Thrown when price movement is suspiciously large
    
    // Arithmetic errors
    
    /// Error when arithmetic operation overflows
    /// Prevents numeric overflows that could lead to incorrect balances
    #[msg("Arithmetic operation overflowed")]
    ArithmeticOverflow,  // Thrown when adding numbers would exceed maximum value
    
    /// Error when arithmetic operation underflows
    /// Prevents numeric underflows that could lead to incorrect balances
    #[msg("Arithmetic operation underflowed")]
    ArithmeticUnderflow,  // Thrown when subtracting would result in negative value
    
    // Validation errors
    
    /// Error when an incorrect token mint is used
    /// Ensures operations only use the expected tokens
    #[msg("Invalid token mint: Operation cannot proceed")]
    InvalidMint,  // Thrown when the wrong token type is provided
    
    /// Error when a token transfer fails validation
    /// Indicates issues with the token transfer operation
    #[msg("Token transfer failed: Validation error")]
    TokenTransferFailed,  // Thrown when a token transfer fails for any reason

    /// Error when an invalid parameter is provided
    /// Ensures all instruction parameters meet requirements
    #[msg("Invalid parameter provided: Value does not meet requirements")]
    InvalidParameter,  // Thrown when an instruction parameter is invalid
}
