# The Nyx Weave

A decentralized intra-pool arbitrage platform built on Solana, leveraging ephemeral rollups for optimized transaction efficiency.

## Table of Contents
- [Overview](#overview)
- [Key Features](#key-features)
- [Architecture](#architecture)
  - [Smart Contract Structure](#smart-contract-structure)
  - [Account Structure](#account-structure)
  - [Program Instructions](#program-instructions)
- [System Flow Charts](#system-flow-charts)
  - [Platform Architecture](#platform-architecture)
  - [Architecture Overview](#architecture-overview)
  - [Deposit Flow](#deposit-flow)
  - [Arbitrage Execution Flow](#arbitrage-execution-flow)
  - [Profit Distribution Flow](#profit-distribution-flow)
  - [Withdrawal Flow](#withdrawal-flow)
- [Data Model Relationships](#data-model-relationships)
- [User Flow](#user-flow)
- [Technical Implementation](#technical-implementation)
  - [Ephemeral Rollups Integration](#ephemeral-rollups-integration)
  - [Risk Management](#risk-management)
  - [Profit Distribution Algorithm](#profit-distribution-algorithm)
- [Frontend Interface](#frontend-interface)
- [SDK](#sdk)
- [Technical Stack](#technical-stack)
- [Development Setup](#development-setup)
  - [Prerequisites](#prerequisites)
  - [Installation](#installation)
  - [Configuration](#configuration)
- [Testing](#testing)
  - [Unit Tests](#unit-tests)
  - [Integration Tests](#integration-tests)
- [Security Considerations](#security-considerations)
- [License](#license)

## Overview

The Nyx Weave is an advanced automated arbitrage platform built on Solana that enables users to deposit funds into risk-stratified strategy vaults. These vaults serve as capital pools for executing profitable arbitrage opportunities across Solana's DeFi ecosystem. The platform leverages Solana's high-performance capabilities and enhances them with ephemeral rollups to achieve near-instantaneous trade execution.

The platform is designed with a focus on security, transparency, and efficiency. All user funds are stored in segregated Program Derived Addresses (PDAs) with strict access controls, while profits are tracked on-chain and distributed proportionally to depositors based on their contribution to the strategy vault.

```mermaid
graph TD
    A[Users] -->|Deposit Funds| B[Strategy Vaults]
    B -->|Execute Trades| C[Arbitrage Bot]
    C -->|Capture Profit| D[Treasury Vault]
    D -->|Distribute Profits| A
    E[Admin] -->|Configure Platform| F[Global Config]
    F -->|Set Parameters| B
    F -->|Set Parameters| C
```

## Key Features

- **Risk-Stratified Strategy Vaults**: Multiple vaults with different risk profiles allow users to choose their preferred risk-reward balance. Each vault has specific parameters that determine its trading strategy and risk tolerance.

- **Automated Arbitrage Execution**: The platform utilizes ephemeral rollups for high-performance trade execution, allowing it to capture fleeting arbitrage opportunities with minimal latency. The arbitrage bot continuously monitors price discrepancies across various Solana liquidity pools.

- **Transparent Profit Distribution**: All profits are tracked on-chain and distributed proportionally to depositors based on their share of the strategy vault. The distribution mechanism ensures fair allocation of profits while incentivizing larger deposits.

- **Secure Fund Management**: User funds are stored in segregated PDAs with robust access controls. The platform implements multiple security measures to protect user assets, including:
  - Strict validation of transaction signers
  - Checks for sufficient balances before operations
  - Prevention of double-spending and front-running

- **Real-time Performance Monitoring**: The dashboard provides comprehensive insights into platform performance, including:
  - Total Value Locked (TVL)
  - Historical profit metrics
  - Trade success rates
  - Individual user portfolio performance

- **Multi-token Support**: The platform supports multiple SPL tokens, allowing users to participate in arbitrage strategies across various assets.

## Architecture

The Nyx Weave platform consists of several interconnected components that work together to provide a seamless arbitrage experience:

```mermaid
graph TD
    subgraph "On-chain Program"
        GC[Global Config] --- SV[Strategy Vaults]
        SV --- TV[Treasury Vault]
        SV --- DA[Depositor Accounts]
        AA[Admin Account] --- GC
    end
    
    subgraph "Client Applications"
        SDK[SDK] --- UI[Frontend UI]
        SDK --- BOT[Arbitrage Bot]
    end
    
    UI -->|User Interactions| SV
    BOT -->|Execute Arbitrage| SV
    BOT -->|Capture Profit| TV
    TV -->|Distribute| DA
```

### Smart Contract Structure

The program is built using the Anchor framework and consists of the following main components:

```mermaid
classDiagram
    class GlobalConfig {
        +fee_bps: u64
        +admin: Pubkey
        +max_retries: u8
        +min_profit_threshold: u64
        +global_config_bump: u8
    }
    
    class StrategyVault {
        +deposit_token_mint: Pubkey
        +total_deposits: u64
        +created_at: i64
        +risk_level: u8
        +is_active: bool
        +is_delegated: bool
        +total_profit: u64
        +strategy_vault_bump: u8
    }
    
    class TreasuryVault {
        +treasury_admin: Pubkey
        +total_profits_secured: u64
        +total_profits_distributed: u64
        +last_distribution_time: i64
        +treasury_vault_bump: u8
    }
    
    class DepositorAccount {
        +depositor: Pubkey
        +total_amount_deposited: u64
        +last_deposit_time: i64
        +depositor_bump: u8
    }
    
    class Administrator {
        +administrators: Vec<Pubkey>
        +administrators_bump: u8
    }
    
    GlobalConfig --> StrategyVault
    StrategyVault --> DepositorAccount
    StrategyVault --> TreasuryVault
    Administrator --> GlobalConfig
```

### Account Structure

The platform utilizes several Program Derived Addresses (PDAs) to manage different aspects of the system:

1. **Administrator Account**: Stores the list of admin public keys with privileged access.
   - Seed: `"administrators"`
   - Purpose: Manages administrative access control

2. **Global Config Account**: Stores platform-wide parameters.
   - Seed: `"global_config"`
   - Purpose: Centralizes configuration management

3. **Treasury Vault Account**: Manages profit collection and distribution.
   - Seed: `"treasury_vault"`
   - Purpose: Secures profits before distribution

4. **Strategy Vault Account**: Manages trading capital and strategy parameters.
   - Seeds: `["strategy_vault", token_mint, risk_level]`
   - Purpose: Segregates funds by risk profile and token type

5. **Depositor Account**: Tracks individual user deposits.
   - Seeds: `["depositor", user_pubkey, strategy_vault_pubkey]`
   - Purpose: Maintains user-specific deposit information

### Program Instructions

The program exposes the following instructions:

1. **init_admins**: Initialize the administrator account with the first admin.
   ```rust
   pub fn init_admins(ctx: Context<AdminInfo>, admin_pubkey: Pubkey) -> Result<()>
   ```

2. **init_config_treasury**: Initialize the platform by creating the global configuration account.
   ```rust
   pub fn init_config_treasury(
       ctx: Context<Initialize>,
       fee_bps: u64,
       min_profit_threshold: u64,    
       max_retries: u8         
   ) -> Result<()>
   ```

3. **create_strategy**: Create a new trading strategy with specified parameters.
   ```rust
   pub fn create_strategy(
       ctx: Context<CreateStrategy>,
       risk_level: u8,
   ) -> Result<()>
   ```

4. **user_deposit**: Allow users to deposit funds into a strategy vault.
   ```rust
   pub fn user_deposit(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()>
   ```

5. **user_withdraw**: Allow users to withdraw their funds from a strategy.
   ```rust
   pub fn user_withdraw(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()>
   ```

6. **claim_profit**: Allow users to claim their share of profits from the treasury.
   ```rust
   pub fn claim_profit(ctx: Context<ClaimProfit>, risk_level: u8) -> Result<()>
   ```

7. **execute_arbitrage_mock**: Execute an arbitrage operation for a given risk level (mock implementation for testing).
   ```rust
   pub fn execute_arbitrage_mock(ctx: Context<ExecuteArbitrageMock>, risk_level: u8, amount: u64) -> Result<()>
   ```

## System Flow Charts

### Platform Architecture

The following diagram shows the complete architecture of The Nyx Weave platform, including all components and their interactions:

```mermaid
flowchart TB
    %% Main Components
    User([User])
    Admin([Admin])
    Bot([Arbitrage Bot])
    
    %% On-chain Components
    subgraph "Solana Blockchain"
        subgraph "Core Accounts"
            AdminPDA[Administrator PDA]
            GlobalPDA[Global Config PDA]
            TreasuryPDA[Treasury Vault PDA]
        end
        
        subgraph "Strategy Vaults by Risk Level"
            SV_Low[Low Risk<br>Strategy Vault]
            SV_Med[Medium Risk<br>Strategy Vault]
            SV_High[High Risk<br>Strategy Vault]
        end
        
        subgraph "Token Accounts"
            TA_Low[Low Risk<br>Token Account]
            TA_Med[Medium Risk<br>Token Account]
            TA_High[High Risk<br>Token Account]
            TA_Treasury[Treasury<br>Token Account]
        end
        
        subgraph "User Accounts"
            UserPDA1[Depositor<br>Account 1]
            UserPDA2[Depositor<br>Account 2]
            UserPDA3[Depositor<br>Account 3]
        end
        
        subgraph "External Liquidity"
            DEX1[DEX 1]
            DEX2[DEX 2]
            DEX3[DEX 3]
        end
    end
    
    %% Off-chain Components
    subgraph "Client Applications"
        UI[Frontend<br>Dashboard]
        SDK[SDK]
        Monitor[Monitoring<br>System]
    end
    
    %% Relationships - Administration
    Admin -->|Initialize & Manage| AdminPDA
    AdminPDA -->|Authorize| GlobalPDA
    GlobalPDA -->|Configure| SV_Low
    GlobalPDA -->|Configure| SV_Med
    GlobalPDA -->|Configure| SV_High
    GlobalPDA -->|Configure| TreasuryPDA
    
    %% Relationships - User Operations
    User -->|Interact| UI
    UI -->|Use| SDK
    SDK -->|Call Instructions| GlobalPDA
    
    %% Relationships - Token Flow
    User -->|Deposit| UserPDA1
    User -->|Deposit| UserPDA2
    User -->|Deposit| UserPDA3
    
    UserPDA1 -.->|Track Deposits| SV_Low
    UserPDA2 -.->|Track Deposits| SV_Med
    UserPDA3 -.->|Track Deposits| SV_High
    
    SV_Low -.->|Hold Funds| TA_Low
    SV_Med -.->|Hold Funds| TA_Med
    SV_High -.->|Hold Funds| TA_High
    TreasuryPDA -.->|Hold Profits| TA_Treasury
    
    %% Relationships - Arbitrage Operations
    Bot -->|Monitor| DEX1
    Bot -->|Monitor| DEX2
    Bot -->|Monitor| DEX3
    
    Bot -->|Execute Trades| TA_Low
    Bot -->|Execute Trades| TA_Med
    Bot -->|Execute Trades| TA_High
    
    TA_Low -->|Transfer Profit| TA_Treasury
    TA_Med -->|Transfer Profit| TA_Treasury
    TA_High -->|Transfer Profit| TA_Treasury
    
    TA_Treasury -->|Distribute| UserPDA1
    TA_Treasury -->|Distribute| UserPDA2
    TA_Treasury -->|Distribute| UserPDA3
    
    %% Monitoring
    Monitor -->|Track| SV_Low
    Monitor -->|Track| SV_Med
    Monitor -->|Track| SV_High
    Monitor -->|Track| TreasuryPDA
    Monitor -->|Display| UI
```

### Architecture Overview

This diagram provides a clearer view of the system's core components and data flow:

```mermaid
flowchart TD
    User([Users])
    Admin([Administrators])
    Bot([Arbitrage Bot])
    
    CoreSystem[Core System]
    StrategyLayer[Strategy Layer]
    UserLayer[User Layer]
    ExecutionLayer[Execution Layer]
    
    DEXs[Decentralized Exchanges]
    Wallets[User Wallets]
    
    Admin -->|Configure| CoreSystem
    CoreSystem -->|Configure| StrategyLayer
    CoreSystem -->|Manage| UserLayer
    
    User -->|Connect| Wallets
    Wallets -->|Authorize| UserLayer
    
    User -->|Deposit/Withdraw| UserLayer
    UserLayer -->|Fund| StrategyLayer
    StrategyLayer -->|Return Funds| UserLayer
    
    Bot -->|Monitor| DEXs
    Bot -->|Control| ExecutionLayer
    ExecutionLayer -->|Execute on| DEXs
    ExecutionLayer -->|Use Capital from| StrategyLayer
    ExecutionLayer -->|Transfer Profit to| CoreSystem
    
    CoreSystem -->|Distribute Profit| UserLayer
    UserLayer -->|Pay| User
```

### Deposit Flow

This diagram illustrates the detailed flow of a user deposit operation:

```mermaid
graph TD
    A[User] -->|1. Initiates Deposit| B[Frontend UI]
    B -->|2. Calls user_deposit Instruction| C[The Nyx Weave Program]
    
    subgraph "The Nyx Weave Program"
        C -->|3. Validate Parameters| D{Validation}
        D -->|4a. Invalid| E[Return Error]
        D -->|4b. Valid| F[Create/Update Depositor Account]
        F -->|5. Transfer Tokens| G[User Token Account]
        G -->|6. Tokens Transferred| H[Strategy Vault Token Account]
        H -->|7. Update| I[Strategy Vault PDA]
        I -->|8. Update| J[Depositor Account PDA]
    end
    
    J -->|9. Emit DepositEvent| K[Event Log]
    K -->|10. Return Success| B
    B -->|11. Update UI| A
```

### Arbitrage Execution Flow

This diagram shows the process of executing an arbitrage operation:

```mermaid
graph TD
    A[Arbitrage Bot] -->|1. Monitors Price Discrepancies| B{Opportunity Detected}
    B -->|2a. No Opportunity| A
    B -->|2b. Opportunity Found| C[Calculate Expected Profit]
    
    C -->|3. Check Against Threshold| D{Profit > Threshold?}
    D -->|4a. Below Threshold| A
    D -->|4b. Above Threshold| E[Select Strategy Vault]
    
    E -->|5. Call execute_arbitrage Instruction| F[The Nyx Weave Program]
    
    subgraph "The Nyx Weave Program"
        F -->|6. Validate Parameters| G{Validation}
        G -->|7a. Invalid| H[Return Error]
        G -->|7b. Valid| I[Lock Strategy Vault]
        
        I -->|8. Execute Trade| J[DEX Interaction]
        J -->|9a. Trade Failed| K[Unlock Vault & Return Error]
        J -->|9b. Trade Successful| L[Calculate Actual Profit]
        
        L -->|10. Transfer Profit| M[Strategy Vault Token Account]
        M -->|11. Transfer to Treasury| N[Treasury Vault Token Account]
        
        N -->|12. Update| O[Strategy Vault PDA]
        O -->|13. Update| P[Treasury Vault PDA]
        P -->|14. Unlock Vault| Q[Emit ArbitrageEvent]
    end
    
    Q -->|15. Return Success| A
    A -->|16. Log Results| R[Monitoring System]
```

### Profit Distribution Flow

This diagram illustrates how profits are distributed to users:

```mermaid
graph TD
    A[User] -->|1. Initiates Profit Claim| B[Frontend UI]
    B -->|2. Calls claim_profit Instruction| C[The Nyx Weave Program]
    
    subgraph "The Nyx Weave Program"
        C -->|3. Validate Parameters| D{Validation}
        D -->|4a. Invalid| E[Return Error]
        D -->|4b. Valid| F[Fetch Depositor Account]
        
        F -->|5. Fetch Strategy Vault| G[Calculate User's Share]
        G -->|6. Calculate Share Based on Deposit| H[Calculate Profit Amount]
        
        H -->|7. Apply Platform Fee| I{Profit > 0?}
        I -->|8a. No Profit| E
        I -->|8b. Has Profit| J[Transfer Tokens]
        
        J -->|9. Transfer From| K[Treasury Vault Token Account]
        K -->|10. Transfer To| L[User Token Account]
        
        L -->|11. Update| M[Treasury Vault PDA]
        M -->|12. Emit ProfitClaimEvent| N[Event Log]
    end
    
    N -->|13. Return Success| B
    B -->|14. Update UI| A
```

### Withdrawal Flow

This diagram shows the process of a user withdrawing funds:

```mermaid
graph TD
    A[User] -->|1. Initiates Withdrawal| B[Frontend UI]
    B -->|2. Calls user_withdraw Instruction| C[The Nyx Weave Program]
    
    subgraph "The Nyx Weave Program"
        C -->|3. Validate Parameters| D{Validation}
        D -->|4a. Invalid| E[Return Error]
        D -->|4b. Valid| F{Strategy Delegated?}
        
        F -->|5a. Is Delegated| G[Return VaultInDelegation Error]
        F -->|5b. Not Delegated| H[Check User Balance]
        
        H -->|6. Validate| I{Sufficient Balance?}
        I -->|7a. Insufficient| J[Return InsufficientFunds Error]
        I -->|7b. Sufficient| K[Transfer Tokens]
        
        K -->|8. Transfer From| L[Strategy Vault Token Account]
        L -->|9. Transfer To| M[User Token Account]
        
        M -->|10. Update| N[Strategy Vault PDA]
        N -->|11. Update| O[Depositor Account PDA]
        O -->|12. Emit WithdrawEvent| P[Event Log]
    end
    
    P -->|13. Return Success| B
    B -->|14. Update UI| A
```

## Data Model Relationships

This diagram shows the detailed relationships between all data structures in the system:

```mermaid
classDiagram
    class Administrator {
        +administrators: Vec<Pubkey>
        +administrators_bump: u8
        +initialize()
        +validate_admin(Pubkey)
    }
    
    class GlobalConfig {
        +fee_bps: u64
        +admin: Pubkey
        +max_retries: u8
        +min_profit_threshold: u64
        +global_config_bump: u8
        +initialize(fee_bps, min_profit_threshold, max_retries)
        +update_parameters(fee_bps, min_profit_threshold, max_retries)
        +validate_profit_threshold(amount)
    }
    
    class StrategyVault {
        +deposit_token_mint: Pubkey
        +total_deposits: u64
        +created_at: i64
        +risk_level: u8
        +is_active: bool
        +is_delegated: bool
        +total_profit: u64
        +strategy_vault_bump: u8
        +initialize(token_mint, risk_level)
        +deposit(amount)
        +withdraw(amount)
        +add_profit(amount)
        +delegate()
        +undelegate()
        +deactivate()
    }
    
    class TreasuryVault {
        +treasury_admin: Pubkey
        +total_profits_secured: u64
        +total_profits_distributed: u64
        +last_distribution_time: i64
        +treasury_vault_bump: u8
        +initialize(admin)
        +secure_profit(amount)
        +distribute_profit(amount)
        +calculate_available_profit()
    }
    
    class DepositorAccount {
        +depositor: Pubkey
        +total_amount_deposited: u64
        +last_deposit_time: i64
        +depositor_bump: u8
        +initialize(depositor)
        +deposit(amount)
        +withdraw(amount)
        +calculate_share(strategy_vault)
    }
    
    class TokenAccount {
        +mint: Pubkey
        +owner: Pubkey
        +amount: u64
        +transfer(destination, amount)
        +get_balance()
    }
    
    class ArbitrageExecution {
        +strategy_vault: Pubkey
        +amount: u64
        +timestamp: i64
        +success: bool
        +profit: u64
        +execute()
        +calculate_profit()
        +record_result()
    }
    
    Administrator "1" --> "1" GlobalConfig : authorizes
    GlobalConfig "1" --> "*" StrategyVault : configures
    GlobalConfig "1" --> "1" TreasuryVault : manages
    StrategyVault "1" --> "*" DepositorAccount : tracks deposits for
    StrategyVault "1" --> "1" TokenAccount : holds funds in
    TreasuryVault "1" --> "1" TokenAccount : holds profits in
    DepositorAccount "1" --> "1" TokenAccount : user funds from/to
    ArbitrageExecution --> "1" StrategyVault : executes on
    ArbitrageExecution --> "1" TreasuryVault : transfers profit to
```

## User Flow

The following sequence diagram illustrates the typical user interaction with the platform:

```mermaid
sequenceDiagram
    actor User
    participant UI as Frontend UI
    participant Program as Nyx Weave Program
    participant Bot as Arbitrage Bot
    participant DEX as DEX Platforms
    participant Treasury as Treasury Vault
    
    User->>UI: Connect Wallet
    UI->>Program: Fetch Available Strategies
    Program->>UI: Return Strategy List
    
    User->>UI: Select Risk Level (1-3)
    User->>UI: Input Deposit Amount
    UI->>User: Display Estimated Returns
    
    User->>UI: Confirm Deposit
    UI->>Program: Create Deposit Transaction
    Program->>Program: Validate Parameters
    Program->>Program: Create/Update Depositor Account
    Program->>Program: Transfer Tokens to Strategy Vault
    Program->>Program: Update Strategy Vault State
    Program->>UI: Confirm Deposit Success
    UI->>User: Display Updated Balance
    
    Note over Bot,DEX: Arbitrage Execution (Automated)
    Bot->>DEX: Monitor Price Discrepancies
    Bot->>Program: Execute Arbitrage When Profitable
    Program->>DEX: Execute Trade
    DEX->>Program: Return Trade Result
    Program->>Treasury: Transfer Profit
    Program->>Program: Update Profit Metrics
    
    User->>UI: View Portfolio
    UI->>Program: Fetch User's Deposits and Profits
    Program->>UI: Return User Data
    UI->>User: Display Portfolio Stats
    
    User->>UI: Request Profit Claim
    UI->>Program: Process Claim Transaction
    Program->>Program: Calculate User's Share
    Program->>Treasury: Request Profit Distribution
    Treasury->>User: Transfer Profit to User Wallet
    Program->>UI: Confirm Claim Success
    UI->>User: Display Updated Balance
    
    User->>UI: Request Withdrawal
    UI->>Program: Process Withdrawal Transaction
    Program->>Program: Validate Withdrawal Request
    Program->>Program: Transfer Tokens to User
    Program->>Program: Update Strategy Vault State
    Program->>Program: Update Depositor Account
    Program->>UI: Confirm Withdrawal Success
    UI->>User: Display Updated Balance
```

## Technical Implementation

### Ephemeral Rollups Integration

The platform leverages ephemeral rollups to optimize transaction efficiency. Ephemeral rollups allow for batching multiple operations into a single transaction, reducing latency and gas costs. This is particularly beneficial for arbitrage operations, which require rapid execution to capture fleeting opportunities.

#### Ephemeral Rollups Architecture

The following diagram illustrates how Ephemeral Rollups are integrated into The Nyx Weave platform:

```mermaid
flowchart TD
    subgraph "Ephemeral Rollups Integration"
        ERModule[Ephemeral Rollups Module]
        ERProcessor[ER Transaction Processor]
        ERCommitment[Commitment Manager]
        ERVerifier[Verification System]
    end
    
    subgraph "The Nyx Weave Platform"
        ArbitrageExecutor[Arbitrage Executor]
        StrategyManager[Strategy Manager]
        TreasurySystem[Treasury System]
    end
    
    subgraph "Solana Accounts"
        SVault[Strategy Vault PDA]
        TVault[Treasury Vault PDA]
        DelegationState[Delegation State PDA]
        CommitLog[Commitment Log PDA]
        ERBuffer[ER Buffer Account]
    end
    
    subgraph "External DEXs"
        DEX1[DEX 1]
        DEX2[DEX 2]
    end
    
    ArbitrageExecutor -->|1. Initiate Arbitrage| ERModule
    ERModule -->|2. Create Commitment| ERCommitment
    ERCommitment -->|3. Generate Commitment| CommitLog
    ERCommitment -->|4. Delegate Authority| DelegationState
    
    DelegationState -->|5. Temporary Authority| SVault
    ERModule -->|6. Batch Transactions| ERProcessor
    ERProcessor -->|7. Execute Batch| ERBuffer
    
    ERBuffer -->|8a. Trade on DEX 1| DEX1
    ERBuffer -->|8b. Trade on DEX 2| DEX2
    
    ERBuffer -->|9. Capture Profit| SVault
    SVault -->|10. Transfer Profit| TVault
    
    ERProcessor -->|11. Complete Execution| ERVerifier
    ERVerifier -->|12. Verify Results| CommitLog
    ERVerifier -->|13. Release Delegation| DelegationState
    
    ERVerifier -->|14. Update State| StrategyManager
    StrategyManager -->|15. Update Profit| TreasurySystem
```

#### Ephemeral Rollups Delegation Flow

This diagram shows the detailed delegation flow when executing arbitrage operations using Ephemeral Rollups:

```mermaid
sequenceDiagram
    participant AE as Arbitrage Executor
    participant ER as Ephemeral Rollups Module
    participant SV as Strategy Vault
    participant DS as Delegation State
    participant CL as Commitment Log
    participant DEXs as External DEXs
    participant TV as Treasury Vault
    
    AE->>ER: Request arbitrage execution
    ER->>CL: Create commitment record
    Note over CL: Stores execution intent and parameters
    
    ER->>DS: Initialize delegation state
    DS->>SV: Request authority delegation
    SV->>DS: Delegate temporary authority
    Note over SV,DS: Strategy vault is now in delegated state
    
    ER->>DEXs: Execute batch transactions
    Note over ER,DEXs: Multiple trades executed atomically
    DEXs->>SV: Return traded assets
    
    ER->>SV: Calculate profit
    SV->>TV: Transfer profit
    
    ER->>CL: Update commitment with results
    ER->>DS: Release delegation
    DS->>SV: Restore original authority
    Note over SV: Strategy vault returns to non-delegated state
    
    ER->>AE: Return execution results
```

#### Ephemeral Rollups Account Structure

This diagram illustrates the account structure and relationships for Ephemeral Rollups integration:

```mermaid
classDiagram
    class EphemeralRollupModule {
        +initialize()
        +create_commitment(params)
        +execute_batch(commitment_id)
        +verify_results(commitment_id)
        +release_delegation(delegation_id)
    }
    
    class DelegationState {
        +delegation_id: Pubkey
        +original_authority: Pubkey
        +delegated_authority: Pubkey
        +strategy_vault: Pubkey
        +is_active: bool
        +expiration_time: i64
        +delegate()
        +release()
    }
    
    class CommitmentLog {
        +commitment_id: Pubkey
        +strategy_vault: Pubkey
        +parameters: ArbitrageParams
        +status: CommitmentStatus
        +result: ExecutionResult
        +timestamp: i64
        +create()
        +update_status(status)
        +record_result(result)
    }
    
    class StrategyVault {
        +deposit_token_mint: Pubkey
        +total_deposits: u64
        +risk_level: u8
        +is_delegated: bool
        +delegate_authority(delegated_to)
        +restore_authority()
    }
    
    class ArbitrageParams {
        +token_pairs: Vec<TokenPair>
        +expected_profit: u64
        +max_slippage: u64
        +deadline: i64
    }
    
    class ExecutionResult {
        +success: bool
        +actual_profit: u64
        +gas_used: u64
        +execution_time: i64
        +error_code: Option<u8>
    }
    
    EphemeralRollupModule --> DelegationState: manages
    EphemeralRollupModule --> CommitmentLog: creates/updates
    DelegationState --> StrategyVault: delegates
    CommitmentLog --> ArbitrageParams: contains
    CommitmentLog --> ExecutionResult: records
```

#### Implementation Example

```rust
use ephemeral_rollups_sdk::anchor::ephemeral;

#[ephemeral]
pub fn execute_arbitrage(ctx: Context<ExecuteArbitrage>, params: ArbitrageParams) -> Result<()> {
    // 1. Create commitment record
    let commitment = create_commitment(&ctx, &params)?;
    
    // 2. Delegate authority temporarily
    delegate_strategy_vault_authority(&ctx, &commitment.id)?;
    
    // 3. Execute batch transactions atomically
    let result = execute_batch_trades(&ctx, &params)?;
    
    // 4. Calculate and transfer profit
    if result.success {
        transfer_profit_to_treasury(&ctx, result.actual_profit)?;
    }
    
    // 5. Release delegation and restore original authority
    release_delegation(&ctx, &commitment.id)?;
    
    // 6. Update commitment with results
    update_commitment_result(&ctx, &commitment.id, &result)?;
    
    Ok(())
}
```

The Ephemeral Rollups integration provides several key benefits to The Nyx Weave platform:

1. **Atomic Execution**: Multiple trades can be executed as a single atomic transaction, ensuring all steps succeed or fail together.
2. **Reduced Latency**: Batch processing reduces the time between trades, allowing the platform to capture time-sensitive arbitrage opportunities.
3. **Lower Gas Costs**: By combining multiple operations, the overall transaction fees are reduced.
4. **Improved Security**: The delegation system ensures that authority is only temporarily granted and automatically revoked after execution.
5. **Transparent Audit Trail**: All operations are recorded in commitment logs, providing a clear audit trail of all arbitrage executions.

### Risk Management

The platform implements a comprehensive risk management system through risk-stratified strategy vaults. Each vault has a specific risk level that determines its trading parameters:

- **Risk Level 1 (Conservative)**: Lower risk, lower reward strategies focusing on stable pairs with high liquidity.
- **Risk Level 2 (Moderate)**: Balanced risk-reward strategies targeting medium volatility pairs.
- **Risk Level 3 (Aggressive)**: Higher risk, higher reward strategies that may include newer tokens or more volatile pairs.

The risk level affects:
- Maximum position size
- Slippage tolerance
- Token pair selection
- Rebalancing frequency

### Profit Distribution Algorithm

Profits are distributed proportionally to users based on their share of the strategy vault. The distribution algorithm takes into account:

1. User's deposit amount
2. Total deposits in the vault
3. Total profit generated
4. Platform fee (in basis points)

The formula for calculating a user's profit share is:

```
user_profit = (user_deposit / total_deposits) * (total_profit * (1 - fee_bps / 10000))
```

## Frontend Interface

The frontend is built with Next.js and provides a modern, intuitive interface for users to interact with the platform. Key features include:

1. **Dashboard**: Overview of platform metrics and user portfolio performance
2. **Deposit/Withdraw**: Interface for managing funds across different strategy vaults
3. **Profit Claiming**: Tools for claiming and tracking profits
4. **Analytics**: Detailed performance metrics and historical data

### Dashboard Screenshot

The dashboard provides real-time metrics on:
- Total Value Locked (TVL)
- Total Profit (24h)
- Success Rate
- Active Trades

### Deposit Interface

The deposit interface allows users to:
- Select token to deposit
- Choose risk level
- Specify deposit amount
- Review expected returns based on historical performance

## SDK

The platform provides a comprehensive SDK for developers to integrate with the Nyx Weave protocol:

```typescript
// Example SDK usage
import { NyxClient } from "../sdk/nyx-weave-client";

// Initialize client
const client = await NyxClient.init({
  provider: anchorProvider,
  programId: new PublicKey("2N1TRSvQTNxH52mhqbgn3XShtXZuPQoaAk1puGw2uJeF")
});

// Make a deposit
await client.userDeposit({
  depositor: userKeypair,
  mint: tokenMintPublicKey,
  riskLevel: 1,
  amount: 100_000_000 // 100 tokens with 6 decimals
});

// Claim profit
await client.claimProfit({
  depositor: userKeypair,
  mint: tokenMintPublicKey,
  riskLevel: 1
});
```

## Technical Stack

- **Blockchain**: Solana
- **Smart Contract Framework**: Anchor v0.31.1
- **Performance Optimization**: Ephemeral Rollups SDK v0.2.5
- **Token Management**: SPL Token v0.4.13
- **Frontend**: 
  - Next.js
  - React
  - TailwindCSS
  - Lucide React (icons)
- **Wallet Integration**: 
  - @solana/wallet-adapter-react
  - @solana/wallet-adapter-react-ui
- **Testing**: 
  - Mocha
  - Chai
  - ts-mocha

## Development Setup

### Prerequisites

- Node.js 16+
- Yarn
- Rust and Cargo
- Solana CLI v1.14.0+
- Anchor CLI v0.31.0+

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/your-username/the-nyx-weave.git
   cd the-nyx-weave
   ```

2. Install dependencies:
   ```bash
   yarn install
   ```

3. Build the program:
   ```bash
   anchor build
   ```

4. Generate the program ID:
   ```bash
   solana-keygen new -o target/deploy/the_nyx_weave-keypair.json
   ```

5. Update the program ID in `Anchor.toml` and `programs/the_nyx_weave/src/lib.rs`.

### Configuration

1. Configure your Solana wallet:
   ```bash
   solana-keygen new -o ~/.config/solana/id.json
   solana config set --url localhost
   ```

2. Fund your wallet for development:
   ```bash
   solana airdrop 10
   ```

3. Configure environment variables (create a `.env` file):
   ```
   ANCHOR_WALLET=/home/user/.config/solana/id.json
   ANCHOR_PROVIDER_URL=http://localhost:8899
   ```

## Testing

### Unit Tests

The project includes comprehensive unit tests for all program instructions. To run the tests:

```bash
anchor test
```

The tests cover:
- Admin initialization
- Global config setup
- Strategy vault creation
- User deposits and withdrawals
- Profit claiming
- Error handling

### Integration Tests

Integration tests simulate real-world scenarios with multiple users and vaults:

```bash
yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/integration/*.ts
```

## Security Considerations

The platform implements several security measures to protect user funds and ensure system integrity:

1. **Segregated Fund Storage**: All user deposits are stored in individual PDAs, preventing commingling of funds.

2. **Multi-signature Administration**: Admin operations require approval from multiple authorized signers, preventing single points of failure.

3. **Access Control**: Strict validation of transaction signers ensures only authorized users can access specific functions.

4. **Vault Locking**: Strategy vaults can be locked during active trading to prevent front-running and other exploitative behaviors.

5. **Profit Thresholds**: Minimum profit thresholds prevent execution of unprofitable trades, protecting against malicious or erroneous transactions.

6. **Error Handling**: Comprehensive error handling with specific error codes for different failure scenarios.

7. **Transaction Retry Limits**: Maximum retry attempts for failed transactions to prevent resource exhaustion.

## License



