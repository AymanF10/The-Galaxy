# DeFi Strategy Vault Platform - Logic and Flow

## Overview

This project implements a DeFi strategy vault platform on Solana where users can deposit tokens into risk-categorized strategy vaults. The platform is designed with a modular architecture that separates administrative functions, user interactions, and strategy management.

<div class="mermaid">
flowchart TD
    User[User] --> Deposit[Deposit Tokens]
    User --> Withdraw[Withdraw Tokens]
    Admin[Admin] --> CreateStrategy[Create Strategy]
    Admin --> ManagePlatform[Manage Platform]
    
    Deposit --> StrategyVault[Strategy Vault]
    Withdraw --> StrategyVault
    CreateStrategy --> StrategyVault
    ManagePlatform --> GlobalConfig[Global Config]
    
    StrategyVault --> TokenAccount[Token Account]
    StrategyVault --> RiskProfile[Risk Profile]
</div>

## Core Components

### 1. Account Structures

<div class="mermaid">
classDiagram
    class Administrator {
        +Vec~Pubkey~ administrators
        +u8 administrators_bump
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
    }
    
    class DepositorAccount {
        +Pubkey depositor
        +u64 total_amount_deposited
        +i64 last_deposit_time
        +u8 depositor_bump
    }
    
    Administrator --> GlobalConfig: manages
    GlobalConfig --> TreasuryVault: configures
    Administrator --> StrategyVault: creates
    DepositorAccount --> StrategyVault: deposits to
</div>

### 2. Instructions

<div class="mermaid">
flowchart LR
    subgraph Admin Instructions
        InitAdmins[Init Admins]
        InitConfig[Init Config & Treasury]
        CreateStrategy[Create Strategy]
    end
    
    subgraph User Instructions
        UserDeposit[User Deposit]
        UserWithdraw[User Withdraw]
    end
    
    InitAdmins --> InitConfig
    InitConfig --> CreateStrategy
    CreateStrategy --> UserDeposit
    UserDeposit --> UserWithdraw
</div>

## Program Flow

### Initialization Flow

1. **Admin Setup**:
   - The deployer calls `init_admins` to create the administrator account
   - The first admin public key is stored in the administrator account

2. **Platform Setup**:
   - An admin calls `init_config_treasury` to create:
     - Global configuration with fee settings and thresholds
     - Treasury vault for collecting platform fees

<div class="mermaid">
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
</div>

### Strategy Creation Flow

1. **Strategy Definition**:
   - An admin calls `create_strategy` with:
     - A specific token mint (e.g., USDC)
     - A risk level (1=conservative, 2=moderate, 3=aggressive)

2. **Account Creation**:
   - The program creates:
     - A strategy vault PDA (derived from token mint and risk level)
     - An associated token account for the strategy vault

<div class="mermaid">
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
    StrategyVault-->>Admin: Strategy Created
    deactivate StrategyVault
    
    Admin->>TokenAccount: Create Associated Token Account
    activate TokenAccount
    Note over TokenAccount: Initialize Token Storage
    TokenAccount-->>Admin: Token Account Created
    deactivate TokenAccount
</div>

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

<div class="mermaid">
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
</div>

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

<div class="mermaid">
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
</div>

## Security Mechanisms

1. **Access Control**:
   - Admin-only functions are protected by checking against the administrators list
   - Strategy vaults can only be created by admins
   - Users can only withdraw their own deposits

2. **State Protection**:
   - Strategies can be marked as inactive to prevent new deposits
   - Strategies can be marked as delegated to prevent withdrawals during trading

3. **Error Handling**:
   - Comprehensive error codes for different failure scenarios
   - Arithmetic overflow/underflow protection using checked operations

4. **PDA Derivation**:
   - Secure derivation of PDAs using appropriate seeds
   - Storage of bump seeds for verification in future transactions

<div class="mermaid">
flowchart TD
    subgraph Access Control
        AdminCheck[Admin Check]
        OwnerCheck[Owner Check]
    end
    
    subgraph State Protection
        ActiveCheck[Active Check]
        DelegatedCheck[Delegated Check]
    end
    
    subgraph Error Handling
        ArithmeticCheck[Arithmetic Check]
        ParameterCheck[Parameter Check]
    end
    
    subgraph PDA Security
        SeedDerivation[Seed Derivation]
        BumpStorage[Bump Storage]
    end
    
    AdminCheck --> CreateStrategy[Create Strategy]
    OwnerCheck --> UserWithdraw[User Withdraw]
    
    ActiveCheck --> UserDeposit[User Deposit]
    DelegatedCheck --> UserWithdraw
    
    ArithmeticCheck --> TokenTransfer[Token Transfer]
    ParameterCheck --> InitConfig[Init Config]
    
    SeedDerivation --> AccountCreation[Account Creation]
    BumpStorage --> SigningVerification[Signing Verification]
</div>

## Risk Management

The platform implements a risk-based approach to strategy management:

1. **Risk Levels**:
   - Strategies are categorized by risk level (1-3)
   - Each risk level can have different parameters and constraints

2. **Strategy Isolation**:
   - Each strategy vault is specific to one token type
   - Strategies are isolated from each other to contain risk

3. **Delegation Control**:
   - Strategies can be delegated for trading operations
   - During delegation, withdrawals are prevented to maintain capital stability

<div class="mermaid">
flowchart LR
    subgraph Risk Levels
        Conservative[Risk Level 1: Conservative]
        Moderate[Risk Level 2: Moderate]
        Aggressive[Risk Level 3: Aggressive]
    end
    
    subgraph Strategy Isolation
        TokenA[Token A Strategy]
        TokenB[Token B Strategy]
        TokenC[Token C Strategy]
    end
    
    subgraph Delegation Control
        Active[Active: Deposits & Withdrawals]
        Delegated[Delegated: Deposits Only]
    end
    
    Conservative --> LowRisk[Low Risk Parameters]
    Moderate --> MediumRisk[Medium Risk Parameters]
    Aggressive --> HighRisk[High Risk Parameters]
    
    TokenA --> IsolatedA[Isolated Risk]
    TokenB --> IsolatedB[Isolated Risk]
    TokenC --> IsolatedC[Isolated Risk]
    
    Active --> NormalOps[Normal Operations]
    Delegated --> TradingOps[Trading Operations]
</div>

## Future Extensions

The platform is designed to be extensible for future features:

1. **Jupiter Swap Integration**:
   - Add functionality to execute token swaps via Jupiter
   - Implement risk-based slippage controls based on strategy risk level

2. **Performance Tracking**:
   - Add metrics to track strategy performance over time
   - Implement profit distribution mechanisms

3. **Multi-token Strategies**:
   - Extend strategies to support multiple token types
   - Implement portfolio rebalancing logic

<div class="mermaid">
flowchart TD
    Platform[Current Platform]
    
    Platform --> JupiterIntegration[Jupiter Swap Integration]
    Platform --> PerformanceTracking[Performance Tracking]
    Platform --> MultiTokenStrategies[Multi-token Strategies]
    
    JupiterIntegration --> SwapInstruction[Swap Instruction]
    JupiterIntegration --> SlippageControl[Risk-Based Slippage]
    
    PerformanceTracking --> Metrics[Strategy Metrics]
    PerformanceTracking --> ProfitSharing[Profit Distribution]
    
    MultiTokenStrategies --> PortfolioManagement[Portfolio Management]
    MultiTokenStrategies --> Rebalancing[Auto Rebalancing]
</div>

## Conclusion

This platform provides a secure and flexible framework for managing DeFi strategies with different risk profiles. The modular design allows for easy extension with additional features while maintaining a strong security model through Solana's account model and PDAs.
