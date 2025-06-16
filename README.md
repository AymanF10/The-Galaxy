# Intra-Pool Arbitrage Platform

## Platform Architecture

```mermaid
flowchart TD
    A[User] --> D[Deposit Funds]
    A --> E[Withdraw Funds]
    
    Admin[Admin] --> B[Initialize Administrators]
    Admin --> C[Initialize Config & Treasury]
    Admin --> G[Create Strategy]
    
    B --> F[Administrator PDA]
    C --> H[GlobalConfig PDA]
    C --> I[TreasuryVault PDA]
    G --> J[StrategyVault PDA]
    D --> K[DepositorAccount PDA]
    D --> J
    E --> K
    E --> J
    
    subgraph "Core Platform Components"
        F --> L[Admin Access Control]
        H --> M[Platform Parameters]
        I --> N[Profit Storage]
        J --> O[Strategy Parameters]
        K --> P[User Balances]
    end
```

## Data Model

```mermaid
classDiagram
    class Administrator {
        +Vec<Pubkey> administrators
        +u8 administrators_bump
    }

    class GlobalConfig {
        +Pubkey admin
        +u64 fee_bps
        +u64 min_profit_threshold
        +u8 max_retries
        +u8 global_config_bump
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
    
    class TreasuryVault {
        +Pubkey treasury_admin
        +u64 total_profits_secured
        +u64 total_profits_distributed
        +i64 last_distribution_time
        +u8 treasury_vault_bump
    }
    
    Administrator "1" -- "1" GlobalConfig: authorizes
    GlobalConfig "1" -- "*" StrategyVault: manages
    StrategyVault "1" -- "*" DepositorAccount: contains
    GlobalConfig "1" -- "1" TreasuryVault: controls
```

## Transaction Flow

```mermaid
sequenceDiagram
    participant User
    participant Admin
    participant Program
    participant Administrator
    participant GlobalConfig
    participant StrategyVault
    participant DepositorAccount
    participant TreasuryVault
    participant TokenAccounts
    
    Admin->>Program: init_admins(admin_pubkey)
    Program->>Administrator: Create PDA & Initialize
    
    Admin->>Program: init_config_treasury(fee_bps, min_profit_threshold, max_retries)
    Program->>GlobalConfig: Create PDA & Initialize
    Program->>TreasuryVault: Create PDA & Initialize
    
    Admin->>Program: create_strategy(risk_level)
    Program->>StrategyVault: Create PDA & Initialize
    Program->>TokenAccounts: Create Vault Token Account
    
    User->>Program: user_deposit(amount)
    Program->>DepositorAccount: Create/Update PDA
    Program->>TokenAccounts: Transfer tokens from user to vault
    Program->>StrategyVault: Update total_deposits
    Program->>User: Emit DepositEvent
    
    User->>Program: user_withdraw(amount)
    Program->>DepositorAccount: Update balance
    Program->>TokenAccounts: Transfer tokens from vault to user
    Program->>StrategyVault: Update total_deposits
    Program->>User: Emit WithdrawEvent
```