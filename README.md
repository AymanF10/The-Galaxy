# DeFi Strategy Vault Platform

A Solana-based platform for managing risk-categorized DeFi strategy vaults. Users can deposit tokens into strategies with different risk profiles, and admins can manage these strategies.

## Features

- **Risk-Based Strategies**: Create vaults with different risk levels (conservative, moderate, aggressive)
- **Token Deposits**: Users can deposit and withdraw tokens from strategy vaults
- **Admin Controls**: Admin-only functions for platform management and strategy creation
- **Security Focus**: Comprehensive error handling and secure account management

## Architecture

The project follows a modular architecture with clear separation of concerns:

- **State Management**: Structured account types for storing on-chain data
- **Instructions**: Well-defined instructions for user and admin interactions
- **Security**: Access control and state protection mechanisms

### Program Structure

<div class="mermaid">
flowchart TD
    Program["DeFi Strategy Vault Program"]
    Program --> Constants["Constants Module"]
    Program --> Error["Error Module"]
    Program --> Instructions["Instructions Module"]
    Program --> State["State Module"]
    
    Instructions --> Init["Initialize Instructions"]
    Instructions --> Create["Create Strategy Instructions"]
    Instructions --> Deposit["User Deposit Instructions"]
    Instructions --> Withdraw["User Withdraw Instructions"]
    
    State --> Admin["Administrator Account"]
    State --> Global["Global Config Account"]
    State --> Treasury["Treasury Vault Account"]
    State --> Strategy["Strategy Vault Account"]
    State --> Depositor["Depositor Account"]
</div>

## Program Flows

### Initialization Flow

<div class="mermaid">
sequenceDiagram
    actor Deployer
    actor Admin
    participant AdminAcc as Administrator Account
    participant GlobalCfg as Global Config
    participant Treasury as Treasury Vault
    
    Deployer->>AdminAcc: init_admins(admin_pubkey)
    Note over AdminAcc: Store admin public key
    
    Admin->>GlobalCfg: init_config_treasury(fee_bps, min_profit, max_retries)
    Note over GlobalCfg: Store platform parameters
    Admin->>Treasury: Create treasury vault
    Note over Treasury: Initialize fee collection
</div>

### Strategy Creation Flow

<div class="mermaid">
sequenceDiagram
    actor Admin
    participant AdminAcc as Administrator Account
    participant GlobalCfg as Global Config
    participant Strategy as Strategy Vault
    participant TokenAcc as Vault Token Account
    
    Admin->>Strategy: create_strategy(token_mint, risk_level)
    Note over Strategy: Create strategy with risk profile
    Admin->>TokenAcc: Create associated token account
    Note over TokenAcc: Initialize token storage
</div>

### User Deposit Flow

<div class="mermaid">
sequenceDiagram
    actor User
    participant UserToken as User Token Account
    participant Depositor as Depositor Account
    participant Strategy as Strategy Vault
    participant VaultToken as Vault Token Account
    
    User->>Strategy: user_deposit(risk_level, amount)
    Note over Strategy: Verify strategy is active
    User->>VaultToken: Transfer tokens
    Note over VaultToken: Receive user tokens
    User->>Depositor: Create/update deposit record
    Note over Depositor: Track user deposit
    User->>Strategy: Update total deposits
</div>

### User Withdrawal Flow

<div class="mermaid">
sequenceDiagram
    actor User
    participant UserToken as User Token Account
    participant Depositor as Depositor Account
    participant Strategy as Strategy Vault
    participant VaultToken as Vault Token Account
    
    User->>Strategy: user_withdraw(risk_level, amount)
    Note over Strategy: Verify not delegated
    User->>Depositor: Update deposit balance
    Note over Depositor: Reduce user deposit
    Strategy->>UserToken: Transfer tokens
    Note over UserToken: Receive withdrawn tokens
    User->>Strategy: Update total deposits
</div>

## Getting Started

### Prerequisites

- Solana CLI (v1.14.19+ recommended)
- Anchor Framework (v0.31.1+)
- Node.js and yarn/npm

### Installation

1. Clone the repository
2. Install dependencies:
   ```bash
   yarn install
   ```
3. Build the program:
   ```bash
   anchor build
   ```

### Testing

Run the test suite:
```bash
anchor test
```

## Usage

### Creating a Strategy

```typescript
await program.methods
  .createStrategy(riskLevel)
  .accounts({
    admin: adminWallet.publicKey,
    admins: adminsPDA,
    globalConfig: globalConfigPDA,
    depositTokenMint: tokenMint,
    strategyVault: strategyVaultPDA,
    // ... other accounts
  })
  .rpc();
```

### Depositing Tokens

```typescript
await program.methods
  .userDeposit(riskLevel, new BN(amount))
  .accounts({
    depositor: userWallet.publicKey,
    depositToken: tokenMint,
    depositorTokenAccount: userTokenAccount,
    // ... other accounts
  })
  .rpc();
```

### Withdrawing Tokens

```typescript
await program.methods
  .userWithdraw(riskLevel, new BN(amount))
  .accounts({
    depositor: userWallet.publicKey,
    depositToken: tokenMint,
    depositorTokenAccount: userTokenAccount,
    // ... other accounts
  })
  .rpc();
```

## Future Extensions

<div class="mermaid">
flowchart LR
    Current["Current Platform"]
    
    Current --> Jupiter["Jupiter Swap Integration"]
    Current --> Performance["Performance Tracking"]
    Current --> Multi["Multi-token Strategies"]
    
    Jupiter --> RiskControls["Risk-Based Slippage Controls"]
    Jupiter --> AutoSwap["Automated Swap Strategies"]
    
    Performance --> Analytics["Strategy Analytics"]
    Performance --> Profit["Profit Distribution"]
    
    Multi --> Rebalance["Portfolio Rebalancing"]
    Multi --> Diversify["Risk Diversification"]
</div>

- **Jupiter Swap Integration**: Add functionality to execute token swaps via Jupiter
- **Performance Tracking**: Add metrics to track strategy performance over time
- **Multi-token Strategies**: Extend strategies to support multiple token types

## License

ISC
