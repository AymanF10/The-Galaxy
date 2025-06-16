# Turbin3: Intra-Pool Arbitrage Platform

## Platform Architecture

```mermaid
flowchart TD
    A[User] --> D[Deposit Funds]
    A --> E[Withdraw Funds]
    
    Admin[Admin] --> B[Initialize Platform]
    Admin --> C[Create Strategy]
    Admin --> F[Transfer Profit]
    
    B --> G[GlobalConfig PDA]
    C --> H[StrategyVault PDA]
    D --> I[DepositorAccount PDA]
    D --> H
    E --> I
    F --> J[TreasuryVault PDA]
    F --> H
    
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
        +Pubkey buy_amm_key
        +Pubkey sell_amm_key
        +u64 stop_loss_limit
        +u64 price_range
        +u64 back_off_delay
        +u64 back_off_retry
        +u64 total_capital
        +i64 last_trade_profit
        +u64 total_trades_executed
        +i64 created_at
        +i64 last_execution_time
        +u8 bump
    }
    
    class DepositorAccount {
        +Pubkey owner
        +Pubkey token_mint
        +u64 amount_deposited
        +u64 total_profits_earned
        +u64 total_withdrawn
        +i64 initial_deposit_time
        +i64 last_deposit_time
        +i64 last_withdrawal_time
        +i64 last_profit_distribution_time
        +u8 bump
    }
    
    class TreasuryVault {
        +Pubkey admin
        +u64 total_profits_secured
        +u64 total_profits_distributed
        +u64 total_successful_trades
        +i64 last_distribution_time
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
    participant Admin
    participant Program
    participant GlobalConfig
    participant StrategyVault
    participant DepositorAccount
    participant TreasuryVault
    participant TokenAccounts
    
    Admin->>Program: initialize(fee_bps, min_profit_threshold, jito_tip, max_retries)
    Program->>GlobalConfig: Create PDA & Initialize
    Program->>TreasuryVault: Create PDA & Initialize
    
    Admin->>Program: create_strategy(frequency_sec, duration_sec, percentage_hedge_bps, etc.)
    Program->>StrategyVault: Create PDA & Initialize
    
    User->>Program: user_deposit(amount)
    Program->>DepositorAccount: Create/Update PDA
    Program->>TokenAccounts: Transfer tokens from user to vault
    Program->>StrategyVault: Update total capital
    Program->>User: Emit DepositEvent
    
    User->>Program: user_withdraw(amount)
    Program->>DepositorAccount: Update balance
    Program->>TokenAccounts: Transfer tokens from vault to user
    Program->>StrategyVault: Update total capital
    Program->>User: Emit WithdrawEvent
    
    Admin->>Program: transfer_profit(amount)
    Program->>StrategyVault: Deduct profit
    Program->>TokenAccounts: Transfer tokens from strategy to treasury
    Program->>TreasuryVault: Add profit
    Program->>Admin: Emit ProfitTransferEvent
```