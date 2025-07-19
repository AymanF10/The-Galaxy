# The Galaxy

A Solana-based platform for managing risk-categorized DeFi strategy vaults with Jupiter swap integration. Users can deposit tokens into strategies with different risk profiles, and admins can manage these strategies and execute token swaps via Jupiter.

## Features

- **Risk-Based Strategies**: Create vaults with different risk levels (conservative, moderate, aggressive)
- **Token Deposits**: Users can deposit and withdraw tokens from strategy vaults
- **Admin Controls**: Admin-only functions for platform management and strategy creation
- **Jupiter Integration**: Execute token swaps via the Jupiter Aggregator protocol
- **Risk-Based Slippage**: Automatically adjust swap slippage based on strategy risk level
- **Security Focus**: Comprehensive error handling and secure account management

## Architecture

The project follows a modular architecture with clear separation of concerns:

- **State Management**: Structured account types for storing on-chain data
- **Instructions**: Well-defined instructions for user and admin interactions
- **Jupiter Integration**: CPI-based swap functionality via Jupiter
- **Security**: Multi-layered access control and state protection mechanisms

### Program Structure

```mermaid
flowchart TD
    Program["The Galaxy Program"]
    Program --> Constants["Constants Module"]
    Program --> Error["Error Module"]
    Program --> Instructions["Instructions Module"]
    Program --> State["State Module"]
    
    Instructions --> Init["Initialize Instructions"]
    Instructions --> StrategyMgmt["Strategy Management"]
    Instructions --> Deposit["User Deposit Instructions"]
    Instructions --> Withdraw["User Withdraw Instructions"]
    Instructions --> Jupiter["Jupiter Swap Instructions"]
    
    State --> Admin["Administrator Account"]
    State --> Global["Global Config Account"]
    State --> Treasury["Treasury Vault Account"]
    State --> Strategy["Strategy Vault Account"]
    State --> Depositor["Depositor Account"]

    StrategyMgmt --> Create["Create Strategy"]
    StrategyMgmt --> Delegate["Delegate Strategy"]
    
    Jupiter --> Swap["Execute Swap"]
    Jupiter --> RiskControls["Risk-Based Slippage"]
```

## Program Flows

### Initialization Flow

```mermaid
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
```

### Strategy Management Flow

```mermaid
sequenceDiagram
    actor Admin
    participant AdminAcc as Administrator Account
    participant Strategy as Strategy Vault
    participant TokenAcc as Vault Token Account
    
    Admin->>Strategy: create_strategy(token_mint, risk_level)
    Note over Strategy: Create strategy with risk profile
    Note over Strategy: Set risk-based slippage limits
    
    Admin->>TokenAcc: Create associated token account
    Note over TokenAcc: Initialize token storage
    
    Admin->>Strategy: delegate_strategy(true)
    Note over Strategy: Enable strategy for trading
```

### Jupiter Swap Flow

```mermaid
sequenceDiagram
    actor Admin
    participant Strategy as Strategy Vault
    participant Jupiter as Jupiter Program
    participant InputToken as Input Token Account
    participant OutputToken as Output Token Account
    
    Admin->>Jupiter: execute_swap(swap_data, slippage_bps)
    Note over Jupiter: Check strategy delegation status
    Note over Jupiter: Validate slippage against risk level
    
    Jupiter->>InputToken: Debit input tokens
    Jupiter->>OutputToken: Credit output tokens
    Jupiter->>Strategy: Update swap statistics
    
    Jupiter-->>Admin: Swap complete
```

### User Deposit Flow

```mermaid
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
```

### User Withdrawal Flow

```mermaid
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
```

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

### Delegating a Strategy for Trading

```typescript
await program.methods
  .delegateStrategy(true) // Enable trading
  .accounts({
    admin: adminWallet.publicKey,
    admins: adminsPDA,
    globalConfig: globalConfigPDA,
    strategyVault: strategyVaultPDA,
    vaultTokenAccount: vaultTokenAccountPDA,
    // ... other accounts
  })
  .rpc();
```

### Executing a Jupiter Swap

```typescript
// Get swap data from Jupiter SDK
const swapData = await getJupiterSwapData(inputMint, outputMint, amount, slippage);

await program.methods
  .executeSwap(swapData, new BN(slippageBps))
  .accounts({
    admin: adminWallet.publicKey,
    admins: adminsPDA,
    inputMint: inputTokenMint,
    outputMint: outputTokenMint,
    inputMintProgram: TOKEN_PROGRAM_ID,
    outputMintProgram: TOKEN_PROGRAM_ID,
    strategyVault: strategyVaultPDA,
    strategyInputTokenAccount: inputTokenAccount,
    strategyOutputTokenAccount: outputTokenAccount,
    jupiterProgram: jupiterProgramId,
    // ... other accounts
  })
  .remainingAccounts(jupiterAccounts)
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

## Jupiter Integration

The platform integrates with Jupiter Aggregator through Cross-Program Invocation (CPI) to enable efficient token swaps within strategy vaults:

- **Risk-Based Slippage**: Each strategy has slippage limits based on its risk level
- **Admin-Only Access**: Only authorized admins can execute swaps
- **Delegation Control**: Strategies must be explicitly delegated for trading
- **Swap Statistics**: Each strategy tracks swap counts and timestamps

For detailed documentation on the Jupiter integration, see [DOCUMENTATION.md](./DOCUMENTATION.md).

## Future Extensions

```mermaid
flowchart LR
    Current["Current Platform"]
    
    Current --> JupiterAdv["Advanced Jupiter Features"]
    Current --> Performance["Performance Tracking"]
    Current --> Multi["Multi-token Strategies"]
    
    JupiterAdv --> RouteOpt["Route Optimization"]
    JupiterAdv --> AutoSwap["Automated Swap Strategies"]
    
    Performance --> Analytics["Strategy Analytics"]
    Performance --> Profit["Profit Distribution"]
    
    Multi --> Rebalance["Portfolio Rebalancing"]
    Multi --> Diversify["Risk Diversification"]
```

- **Advanced Jupiter Features**: Implement route optimization and automated trading strategies
- **Performance Tracking**: Add metrics to track strategy performance over time
- **Multi-token Strategies**: Extend strategies to support multiple token types

## License

ISC
