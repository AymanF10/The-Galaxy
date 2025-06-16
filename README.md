# Turbin3: Intra-Pool Arbitrage Platform

## Platform Architecture

```mermaid
flowchart TD
    A[User] --> B[Initialize Platform]
    A --> C[Create Strategy]
    A --> D[Deposit Funds]
    A --> E[Withdraw Funds]
    A --> F[Transfer Profit]
    
    B --> G[GlobalConfig PDA]
    C --> H[StrategyVault PDA]
    D --> I[DepositorAccount PDA]
    E --> I
    F --> J[TreasuryVault PDA]
    
    subgraph "Core Platform Components"
        G --> K[Platform Parameters]
        H --> L[Strategy Parameters]
        I --> M[User Balances]
        J --> N[Profit Storage]
    end
```

## Data Model

```mermaid
classDiagram
    class GlobalConfig {
        +Pubkey admin
        +u64 fee_bps
        +u64 min_profit_threshold
        +u64 jito_tip
        +u8 max_retries
        +u8 treasury_bump
        +u8 bump
    }
    
    class StrategyVault {
        +Pubkey deposit_token_mint
        +Pubkey hedged_token_mint
        +u64 frequency_sec
        +u64 duration_sec
        +u64 percentage_hedge_bps
        +u64 stop_loss_limit
        +u64 price_range
        +u64 back_off_delay
        +u64 back_off_retry
        +u8 bump
    }
    
    class DepositorAccount {
        +Pubkey owner
        +Pubkey strategy_vault
        +u64 amount_deposited
        +i64 last_deposit_time
        +u8 bump
    }
    
    class TreasuryVault {
        +Pubkey admin
        +u64 total_profits_secured
        +u8 bump
    }
    
    GlobalConfig "1" -- "*" StrategyVault: manages
    StrategyVault "1" -- "*" DepositorAccount: contains
    GlobalConfig "1" -- "1" TreasuryVault: controls
```

## Transaction Flow

```mermaid
sequenceDiagram
    participant User
    participant Program
    participant GlobalConfig
    participant StrategyVault
    participant DepositorAccount
    participant TreasuryVault
    
    User->>Program: initialize(fee_bps, min_profit_threshold, jito_tip, max_retries)
    Program->>GlobalConfig: Create PDA & Initialize
    
    User->>Program: create_strategy(frequency_sec, duration_sec, percentage_hedge_bps, etc.)
    Program->>StrategyVault: Create PDA & Initialize
    
    User->>Program: user_deposit(amount)
    Program->>DepositorAccount: Create/Update PDA
    Program->>StrategyVault: Update total capital
    
    User->>Program: user_withdraw(amount)
    Program->>DepositorAccount: Update balance
    Program->>User: Return funds
    
    User->>Program: transfer_profit(amount)
    Program->>StrategyVault: Deduct profit
    Program->>TreasuryVault: Add profit
```