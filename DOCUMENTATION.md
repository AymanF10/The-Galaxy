# The Galaxy - Complete Documentation

## Overview

This project implements a DeFi strategy vault platform on Solana called "The Galaxy" where users can deposit tokens into risk-categorized strategy vaults. The platform is designed with a modular architecture that separates administrative functions, user interactions, and strategy management. It includes Jupiter swap integration for executing token trades within strategies.

```mermaid
flowchart TD
    User[User] --> Deposit[Deposit Tokens]
    User --> Withdraw[Withdraw Tokens]
    Admin[Admin] --> CreateStrategy[Create Strategy]
    Admin --> ManagePlatform[Manage Platform]
    Admin --> DelegateStrategy[Delegate Strategy]
    Admin --> ExecuteSwap[Execute Jupiter Swap]
    
    Deposit --> StrategyVault[Strategy Vault]
    Withdraw --> StrategyVault
    CreateStrategy --> StrategyVault
    ManagePlatform --> GlobalConfig[Global Config]
    DelegateStrategy --> StrategyVault
    ExecuteSwap --> StrategyVault
    ExecuteSwap --> Jupiter[Jupiter Protocol]
    
    StrategyVault --> TokenAccount[Token Account]
    StrategyVault --> RiskProfile[Risk Profile]
    StrategyVault --> SwapSettings[Swap Settings]
```

## Core Components

### 1. Account Structures

```mermaid
classDiagram
    class Administrator {
        +Vec~Pubkey~ administrators
        +u8 administrators_bump
        +is_admin(Pubkey) bool
    }
    
    class GlobalConfig {
        +u64 fee_bps
        +Pubkey admin
        +u8 max_retries
        +u64 min_profit_threshold
        +u8 global_config_bump
    }
    
    class TreasuryVault {
        +u64 total_fees_collected
        +i64 created_at
        +i64 last_withdrawal_time
        +u64 total_withdrawn
        +Pubkey authority
        +u8 treasury_bump
        +u8 treasury_authority_bump
    }
    
    class StrategyVault {
        +Pubkey deposit_token_mint
        +u64 total_deposits
        +i64 created_at
        +u8 risk_level
        +bool is_active
        +bool is_delegated
        +u8 strategy_vault_bump
        +u16 max_swap_slippage_bps
        +Vec~Pubkey~ allowed_output_mints
        +u64 swap_count
        +i64 last_swap_time
        +is_output_token_allowed(Pubkey) bool
        +get_default_slippage_bps() u16
    }
    
    class DepositorAccount {
        +Pubkey depositor
        +u64 total_amount_deposited
        +i64 last_deposit_time
        +u8 depositor_bump
    }
    
    Administrator --> GlobalConfig: manages
    GlobalConfig --> TreasuryVault: configures
    Administrator --> StrategyVault: creates and delegates
    DepositorAccount --> StrategyVault: deposits to
```

### 2. Instructions

```mermaid
flowchart LR
    subgraph Admin Instructions
        InitAdmins[Init Admins]
        InitConfig[Init Config & Treasury]
        CreateStrategy[Create Strategy]
        DelegateStrategy[Delegate Strategy]
        ExecuteSwap[Execute Jupiter Swap]
    end
    
    subgraph User Instructions
        UserDeposit[User Deposit]
        UserWithdraw[User Withdraw]
    end
    
    InitAdmins --> InitConfig
    InitConfig --> CreateStrategy
    CreateStrategy --> DelegateStrategy
    DelegateStrategy --> ExecuteSwap
    CreateStrategy --> UserDeposit
    UserDeposit --> UserWithdraw
```

## Program Flow

### Initialization Flow

1. **Admin Setup**:
   - The deployer calls `init_admins` to create the administrator account
   - The first admin public key is stored in the administrator account

2. **Platform Setup**:
   - An admin calls `init_config_treasury` to create:
     - Global configuration with fee settings and thresholds
     - Treasury vault for collecting platform fees

```mermaid
sequenceDiagram
    actor Deployer
    actor Admin
    participant AdminAccount as Administrator Account
    participant GlobalConfig
    participant Treasury
    
    Deployer->>AdminAccount: init_admins(admin_pubkey)
    activate AdminAccount
    Note over AdminAccount: Create Administrator Account
    AdminAccount-->>Deployer: Success
    deactivate AdminAccount
    
    Admin->>GlobalConfig: init_config_treasury(fee_bps, min_profit_threshold, max_retries)
    activate GlobalConfig
    Note over GlobalConfig: Create Global Config
    GlobalConfig-->>Admin: Success
    deactivate GlobalConfig
    
    Admin->>Treasury: init_config_treasury(...)
    activate Treasury
    Note over Treasury: Create Treasury Vault
    Treasury-->>Admin: Success
    deactivate Treasury
```

### Strategy Creation Flow

1. **Strategy Definition**:
   - An admin calls `create_strategy` with:
     - A specific token mint (e.g., USDC)
     - A risk level (1=conservative, 2=moderate, 3=aggressive)

2. **Account Creation**:
   - The program creates:
     - A strategy vault PDA (derived from token mint and risk level)
     - An associated token account for the strategy vault
   - The strategy is initialized with risk-based swap parameters:
     - Max slippage based on risk level (Conservative: 0.3%, Moderate: 0.5%, Aggressive: 1%)
     - Empty allowed output mints list (initially allowing any token)
     - Swap statistics counters (swap_count, last_swap_time)

```mermaid
sequenceDiagram
    actor Admin
    participant AdminAccount as Administrator Account
    participant StrategyVault
    participant TokenAccount
    
    Admin->>AdminAccount: Verify admin privileges
    activate AdminAccount
    AdminAccount-->>Admin: Confirmed
    deactivate AdminAccount
    
    Admin->>StrategyVault: create_strategy(token_mint, risk_level)
    activate StrategyVault
    Note over StrategyVault: Create Strategy Vault PDA
    Note over StrategyVault: Set risk-based swap parameters
    StrategyVault-->>Admin: Strategy Created
    deactivate StrategyVault
    
    Admin->>TokenAccount: Create Associated Token Account
    activate TokenAccount
    Note over TokenAccount: Initialize Token Storage
    TokenAccount-->>Admin: Token Account Created
    deactivate TokenAccount
```

### Strategy Delegation Flow

1. **Delegation Process**:
   - An admin calls `delegate_strategy` with:
     - The strategy vault to delegate
     - A boolean flag (true to delegate, false to undelegate)
   - The program:
     - Verifies the caller is an admin
     - Updates the strategy's `is_delegated` status
     - Emits a delegation event

2. **Effect of Delegation**:
   - When delegated, the strategy can execute swaps but users cannot withdraw
   - When undelegated, users can withdraw but the strategy cannot swap

```mermaid
sequenceDiagram
    actor Admin
    participant AdminAccount as Administrator Account
    participant StrategyVault
    
    Admin->>AdminAccount: Verify admin privileges
    activate AdminAccount
    AdminAccount-->>Admin: Confirmed
    deactivate AdminAccount
    
    Admin->>StrategyVault: delegate_strategy(true)
    activate StrategyVault
    Note over StrategyVault: Set is_delegated = true
    StrategyVault-->>Admin: Strategy Delegated
    deactivate StrategyVault
```

### Jupiter Swap Flow

1. **Swap Preparation**:
   - An admin prepares a swap by:
     - Selecting input and output tokens
     - Setting slippage parameters based on risk level
     - Building the swap instruction data using Jupiter SDK

2. **Swap Execution**:
   - The admin calls `execute_swap` with:
     - Swap data from Jupiter SDK
     - Optional slippage override
   - The program:
     - Verifies the strategy is delegated and active
     - Checks if output token is allowed
     - Validates slippage against strategy's risk-based limits
     - Executes the swap via CPI to Jupiter
     - Updates swap statistics
     - Emits a swap event

```mermaid
sequenceDiagram
    actor Admin
    participant StrategyVault
    participant InputToken
    participant JupiterProgram
    participant OutputToken
    
    Admin->>StrategyVault: Verify delegation status
    activate StrategyVault
    StrategyVault-->>Admin: Strategy ready for swap
    deactivate StrategyVault
    
    Admin->>JupiterProgram: execute_swap(swap_data, slippage_bps)
    activate JupiterProgram
    Note over JupiterProgram: Prepare accounts and instruction
    
    JupiterProgram->>InputToken: Debit tokens
    InputToken-->>JupiterProgram: Tokens debited
    
    JupiterProgram->>OutputToken: Credit tokens
    OutputToken-->>JupiterProgram: Tokens credited
    
    JupiterProgram->>StrategyVault: Update swap statistics
    StrategyVault-->>JupiterProgram: Statistics updated
    
    JupiterProgram-->>Admin: Swap complete
    deactivate JupiterProgram
```

### User Interaction Flow

1. **Deposit Flow**:
   - User calls `user_deposit` with:
     - Risk level of the target strategy
     - Amount to deposit
   - The program:
     - Verifies the strategy is active
     - Transfers tokens from user to strategy vault
     - Creates/updates a depositor account to track the user's deposit
     - Updates the strategy vault's total deposits
     - Emits a deposit event

```mermaid
sequenceDiagram
    actor User
    participant StrategyVault
    participant UserTokenAccount
    participant VaultTokenAccount
    participant DepositorAccount
    
    User->>StrategyVault: user_deposit(risk_level, amount)
    activate StrategyVault
    StrategyVault->>StrategyVault: Verify is_active == true
    StrategyVault-->>User: Strategy Verified
    deactivate StrategyVault
    
    User->>UserTokenAccount: Request Token Transfer
    activate UserTokenAccount
    UserTokenAccount->>VaultTokenAccount: Transfer Tokens
    VaultTokenAccount-->>UserTokenAccount: Transfer Complete
    UserTokenAccount-->>User: Success
    deactivate UserTokenAccount
    
    User->>DepositorAccount: Update Deposit Record
    activate DepositorAccount
    DepositorAccount->>DepositorAccount: Increase total_amount_deposited
    DepositorAccount-->>User: Record Updated
    deactivate DepositorAccount
    
    User->>StrategyVault: Update Strategy Totals
    activate StrategyVault
    StrategyVault->>StrategyVault: Increase total_deposits
    StrategyVault-->>User: Strategy Updated
    deactivate StrategyVault
```

2. **Withdrawal Flow**:
   - User calls `user_withdraw` with:
     - Risk level of the target strategy
     - Amount to withdraw
   - The program:
     - Verifies the strategy is not currently delegated (in use)
     - Verifies the user has sufficient funds
     - Updates the user's deposit balance
     - Transfers tokens from strategy vault to user
     - Updates the strategy vault's total deposits
     - Emits a withdrawal event

```mermaid
sequenceDiagram
    actor User
    participant StrategyVault
    participant DepositorAccount
    participant VaultTokenAccount
    participant UserTokenAccount
    
    User->>StrategyVault: user_withdraw(risk_level, amount)
    activate StrategyVault
    StrategyVault->>StrategyVault: Verify is_delegated == false
    StrategyVault-->>User: Strategy Available
    deactivate StrategyVault
    
    User->>DepositorAccount: Check Balance
    activate DepositorAccount
    DepositorAccount->>DepositorAccount: Verify sufficient funds
    DepositorAccount->>DepositorAccount: Decrease total_amount_deposited
    DepositorAccount-->>User: Balance Updated
    deactivate DepositorAccount
    
    User->>StrategyVault: Request Token Transfer
    activate StrategyVault
    StrategyVault->>VaultTokenAccount: Transfer Tokens
    VaultTokenAccount->>UserTokenAccount: Send Tokens
    UserTokenAccount-->>User: Tokens Received
    deactivate StrategyVault
    
    User->>StrategyVault: Update Strategy Totals
    activate StrategyVault
    StrategyVault->>StrategyVault: Decrease total_deposits
    StrategyVault-->>User: Strategy Updated
    deactivate StrategyVault
```

## Jupiter Integration Details

### Implementation Approach

The Jupiter integration is implemented via Cross-Program Invocation (CPI) allowing strategy vaults to execute token swaps through the Jupiter Aggregator protocol. This follows a pattern similar to the jupiter-cpi-swap-example.

### Key Components

1. **Dependencies and Program ID**

```rust
// In lib.rs
use jupiter_aggregator::program::Jupiter;
declare_program!(jupiter_aggregator);

// In jupiter_swap.rs
pub fn jupiter_program_id() -> Pubkey {
    jupiter_aggregator::ID
}
```

2. **Account Structure for Swap**

```rust
#[derive(Accounts)]
pub struct ExecuteJupiterSwap<'info> {
    // Admin executing the swap
    #[account(mut)]
    pub admin: Signer<'info>,

    // Admin authorization check
    #[account(
        mut,
        seeds = [ADMIN_SEED],
        bump = admins.administrators_bump,
        constraint = admins.is_admin(&admin.key()) @ ErrorCode::OnlyAdmin,
    )]
    pub admins: Box<Account<'info, Administrator>>,
    
    // Input and output token information
    pub input_mint: InterfaceAccount<'info, Mint>,
    pub input_mint_program: Interface<'info, TokenInterface>,
    pub output_mint: InterfaceAccount<'info, Mint>,
    pub output_mint_program: Interface<'info, TokenInterface>,

    // Strategy vault with validation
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

    // Strategy token accounts
    pub strategy_input_token_account: InterfaceAccount<'info, TokenAccount>,
    pub strategy_output_token_account: InterfaceAccount<'info, TokenAccount>,

    // Jupiter program
    #[account(address = jupiter_program_id())]
    pub jupiter_program: Program<'info, Jupiter>,
}
```

3. **Swap Execution Logic**

```rust
pub fn execute_jupiter_swap(ctx: Context<ExecuteJupiterSwap>, swap_data: Vec<u8>, slippage_bps: Option<u16>) -> Result<()> {
    // Validate Jupiter program ID
    require_keys_eq!(
        *ctx.accounts.jupiter_program.key,
        jupiter_program_id(),
        ErrorCode::InvalidJupiterProgram
    );
    
    // Apply risk-based slippage checks
    let strategy_vault = &mut ctx.accounts.strategy_vault;
    if let Some(requested_slippage) = slippage_bps {
        require!(
            requested_slippage <= strategy_vault.max_swap_slippage_bps,
            ErrorCode::SlippageTooHigh
        );
    }
    
    // Setup accounts for CPI call
    let accounts = ctx.remaining_accounts.iter().map(|acc| {
        let is_signer = acc.key == &ctx.accounts.strategy_vault.key();
        AccountMeta {
            pubkey: *acc.key,
            is_signer,
            is_writable: acc.is_writable,
        }
    }).collect();
    
    let accounts_infos = ctx.remaining_accounts.iter().map(|acc| acc.clone()).collect();
    
    // Prepare signing seeds for strategy vault PDA
    let seeds = &[
        STRATEGY_VAULT_SEED,
        ctx.accounts.strategy_vault.deposit_token_mint.as_ref(),
        &[ctx.accounts.strategy_vault.risk_level],
        &[ctx.accounts.strategy_vault.strategy_vault_bump],
    ];
    
    let signer_seeds = &[&seeds[..]];
    
    // Track token balances before swap
    let input_balance_before = ctx.accounts.strategy_input_token_account.amount;
    let output_balance_before = ctx.accounts.strategy_output_token_account.amount;

    // Execute the swap via CPI
    invoke_signed(
        &Instruction {
            program_id: ctx.accounts.jupiter_program.key(),
            accounts,
            data: swap_data,
        },
        &accounts_infos,
        signer_seeds,
    )?;
    
    // Track token balances after swap
    let input_balance_after = ctx.accounts.strategy_input_token_account.amount;
    let output_balance_after = ctx.accounts.strategy_output_token_account.amount;
    
    // Update swap statistics
    strategy_vault.swap_count += 1;
    strategy_vault.last_swap_time = Clock::get()?.unix_timestamp;
    
    // Log swap results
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
```

4. **Strategy Vault Jupiter Extensions**

```rust
pub struct StrategyVault {
    // Existing fields...
    
    // Jupiter Integration Fields
    pub max_swap_slippage_bps: u16,
    pub allowed_output_mints: Vec<Pubkey>,
    pub swap_count: u64,
    pub last_swap_time: i64,
}

impl StrategyVault {
    pub fn get_default_slippage_bps(&self) -> u16 {
        match self.risk_level {
            1 => 30,  // Conservative: 0.3% slippage
            2 => 50,  // Moderate: 0.5% slippage
            3 => 100, // Aggressive: 1% slippage
            _ => 50,
        }
    }
    
    pub fn is_output_token_allowed(&self, token_mint: &Pubkey) -> bool {
        if self.allowed_output_mints.is_empty() {
            return true;
        }
        self.allowed_output_mints.contains(token_mint)
    }
}
```

### Risk-Based Slippage Controls

The platform implements risk-based slippage controls based on strategy risk levels:

| Risk Level | Description | Default Slippage |
|------------|-------------|-----------------|
| 1          | Conservative| 0.3% (30 bps)   |
| 2          | Moderate    | 0.5% (50 bps)   |
| 3          | Aggressive  | 1.0% (100 bps)  |

### Usage Steps

1. **Create Strategy**: Admin creates a strategy with appropriate risk level
2. **Delegate Strategy**: Admin enables the strategy for trading by setting `is_delegated = true`
3. **Build Swap Data**: Client builds swap data using Jupiter SDK (off-chain)
4. **Execute Swap**: Admin submits the swap transaction with data from the Jupiter SDK

## Security Mechanisms

1. **Access Control**:
   - Admin-only functions are protected by checking against the administrators list
   - Strategy vaults can only be created by admins
   - Swaps can only be executed by admins
   - Users can only withdraw their own deposits

2. **State Protection**:
   - Strategies can be marked as inactive to prevent new deposits
   - Strategies can be marked as delegated to prevent withdrawals during trading
   - Output token allowlists can restrict which tokens a strategy can swap into

3. **Risk Management**:
   - Risk-based slippage limits based on strategy risk level
   - Strategy isolation by token and risk level
   - PDA-based authority model for secure token transfers

4. **Error Handling**:
   - Comprehensive error codes for different failure scenarios
   - Arithmetic overflow/underflow protection using checked operations
   - Proper validation of all inputs and state transitions

## Conclusion

The Galaxy provides a secure and flexible framework for managing DeFi strategies with different risk profiles. The Jupiter integration enables efficient token swapping within strategies, expanding the platform's capabilities while maintaining strong security controls through risk-based parameters and admin-only access to trading functions. 