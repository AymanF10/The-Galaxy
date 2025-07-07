# The Nyx Weave

A decentralized intra-pool arbitrage platform built on Solana, leveraging ephemeral rollups for optimized transaction efficiency.

## Table of Contents
Project Background
Problem Statement
Solution Overview
Key Features
Architecture
Backend Systems
System Flow Charts
Technical Implementation
Development Components
Technical Stack
Development Setup
Testing
Security Considerations

## Project Background

The Nyx Weave emerges from the complex landscape of decentralized finance, addressing critical challenges in arbitrage trading through innovative blockchain technology.

## Problem Statement

Traditional arbitrage trading suffers from:
High technical barriers to entry
Significant capital requirements
Rapid, time-sensitive execution windows
Risk of front-running
High transaction costs

## Solution Overview

```mermaid
flowchart TD
    A[Decentralized Arbitrage Platform]
    A --> B[Risk-Stratified Vaults]
    A --> C[Automated Execution]
    A --> D[Transparent Profit Distribution]
    
    B --> B1[Conservative Vault]
    B --> B2[Moderate Vault]
    B --> B3[Aggressive Vault]
    
    C --> C1[Price Monitoring]
    C --> C2[Arbitrage Bot]
    C --> C3[Ephemeral Rollups]
    
    D --> D1[On-Chain Tracking]
    D --> D2[Proportional Allocation]
```

## Key Features

Risk-Stratified Strategy Vaults
Automated Arbitrage Execution
Transparent Profit Distribution
Secure Fund Management
Real-time Performance Monitoring
Multi-token Support

## Backend Systems

### Price Monitoring System

The ts-backend is a critical component responsible for identifying arbitrage opportunities across Solana's decentralized exchanges.

#### Architecture

```mermaid
flowchart TD
    subgraph "Price Monitoring Backend"
        Scheduler[Periodic Scheduler]
        PriceQuoteService[Price Quote Service]
        ConfigManager[Configuration Manager]
        LoggingSystem[Logging System]
    end
    
    subgraph "External Systems"
        SolanaRPC[Solana RPC]
        LiquidityPools[DEX Liquidity Pools]
    end
    
    subgraph "Arbitrage Execution"
        ArbitrageBot[Arbitrage Execution Bot]
        OnChainProgram[Solana Program]
    end
    
    Scheduler -->|Trigger| PriceQuoteService
    PriceQuoteService -->|Query| SolanaRPC
    SolanaRPC -->|Fetch Data| LiquidityPools
    
    PriceQuoteService -->|Identify Opportunities| ArbitrageBot
    ArbitrageBot -->|Execute| OnChainProgram
```

#### Detailed Flow

```mermaid
sequenceDiagram
    participant Scheduler as Periodic Scheduler
    participant PriceQuote as Price Quote Service
    participant RPC as Solana RPC
    participant DEX as Liquidity Pools
    participant Bot as Arbitrage Bot
    
    loop Every 30 Seconds
        Scheduler->>PriceQuote: Trigger Price Check
        PriceQuote->>RPC: Query Pool States
        RPC->>DEX: Fetch Current Prices
        DEX-->>RPC: Return Price Data
        RPC-->>PriceQuote: Provide Price Information
        
        alt Arbitrage Opportunity Detected
            PriceQuote-->>Bot: Trigger Execution
            Bot->>Bot: Validate Opportunity
            Bot->>Bot: Prepare Transaction
        end
    end
```

#### Implementation Details

```typescript
class PriceQuoteService {
    private connection: Connection;
    private pools: PoolConfig[];

    async getPriceQuotes(): Promise<PriceQuote[]> {
        const quotes: PriceQuote[] = [];
        
        for (const pool of this.pools) {
            const swapQuote = await this.calculateSwapQuote(pool);
            
            if (this.isArbitrageOpportunity(swapQuote)) {
                quotes.push(swapQuote);
            }
        }
        
        return quotes;
    }

    private isArbitrageOpportunity(quote: SwapQuote): boolean {
        return quote.profitPotential > this.minimumProfitThreshold;
    }
}
```

### Arbitrage Execution Engine

```mermaid
flowchart TD
    A[Arbitrage Opportunity] --> B{Validation}
    B -->|Valid| C[Transaction Preparation]
    B -->|Invalid| D[Discard]
    
    C --> E[Ephemeral Rollup Creation]
    E --> F[Multi-DEX Execution]
    F --> G[Profit Calculation]
    G --> H[Treasury Update]
    H --> I[User Profit Distribution]
```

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

## Ephemeral Rollups Detailed Structure

### Visualization Diagrams

#### 1. User Flow Diagram
```mermaid
graph TD
    A[User] -->|1. Connect Wallet| B[Frontend UI]
    B -->|2. Select Strategy Vault| C{Choose Risk Level}
    C -->|Low Risk| D[Conservative Vault]
    C -->|Medium Risk| E[Moderate Vault]
    C -->|High Risk| F[Aggressive Vault]
    
    D -->|3. Deposit Tokens| G[Deposit Instruction]
    E -->|3. Deposit Tokens| G
    F -->|3. Deposit Tokens| G
    
    G -->|4. Validate Deposit| H[The Nyx Weave Program]
    H -->|5. Update User Account| I[Depositor PDA]
    I -->|6. Track Deposits| J[Strategy Vault]
    
    J -->|7. Arbitrage Execution| K[Arbitrage Bot]
    K -->|8. Generate Profits| L[Treasury Vault]
    
    L -->|9. Claim Profits| M[Profit Claim Instruction]
    M -->|10. Distribute Profits| A
```

#### 2. Ephemeral Rollup Architecture
```mermaid
flowchart TD
    A[Arbitrage Opportunity Detected] -->|1. Initiate| B[Ephemeral Rollups Module]
    
    subgraph "Ephemeral Rollup Components"
        B --> C[Commitment Manager]
        B --> D[Delegation State Manager]
        B --> E[Transaction Processor]
        B --> F[Verification System]
    end
    
    C -->|Create Commitment| G[Commitment Log PDA]
    D -->|Temporary Authority| H[Delegation State PDA]
    
    E -->|Batch Transactions| I{Multiple DEX Trades}
    I -->|Trade 1| J[DEX 1]
    I -->|Trade 2| K[DEX 2]
    
    F -->|Verify Results| L[Update Commitment Log]
    L -->|Release Authority| M[Restore Original Vault State]
    
    M -->|Transfer Profits| N[Treasury Vault]
```

#### 3. Instructions Inside Ephemeral Rollup
```mermaid
classDiagram
    class EphemeralRollupInstructions {
        +create_commitment(params: ArbitrageParams)
        +delegate_authority(delegation_id: Pubkey)
        +execute_batch_trades(commitment_id: Pubkey)
        +verify_execution_results(commitment_id: Pubkey)
        +transfer_profits(actual_profit: u64)
        +release_delegation(delegation_id: Pubkey)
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
        +error_code: Option<u8>
    }
```

#### 4. Data Holding Locations
```mermaid
graph TD
    subgraph "On-Chain PDAs"
        A[Commitment Log PDA]
        B[Delegation State PDA]
        C[Strategy Vault PDA]
        D[Treasury Vault PDA]
        E[Depositor Account PDA]
    end
    
    subgraph "Off-Chain Storage"
        F[Event Logs]
        G[Monitoring System]
        H[Frontend Database]
    end
    
    subgraph "Blockchain State"
        I[Global Configuration]
        J[Token Accounts]
    end
    
    A -->|Store Execution Details| F
    B -->|Track Delegation| G
    C -->|Manage Funds| J
    D -->|Collect Profits| I
    E -->|User Deposit Info| H
```

#### 5. Data Delegation Flow
```mermaid
sequenceDiagram
    participant Arbitrage Opportunity
    participant Ephemeral Rollup Module
    participant Delegation Manager
    participant Strategy Vault
    participant Decentralized Exchanges
    participant Treasury Vault
    
    Arbitrage Opportunity->>Ephemeral Rollup Module: Detect Opportunity
    Ephemeral Rollup Module->>Delegation Manager: Request Temporary Authority
    Delegation Manager->>Strategy Vault: Authorize Limited Access
    
    Ephemeral Rollup Module->>Decentralized Exchanges: Execute Batch Trades
    Decentralized Exchanges-->Strategy Vault: Return Traded Assets
    
    Strategy Vault->>Treasury Vault: Transfer Realized Profits
    
    Ephemeral Rollup Module->>Delegation Manager: Revoke Authority
    Delegation Manager->>Strategy Vault: Restore Original State
```

## Security Considerations

The platform implements several security measures to protect user funds and ensure system integrity:

Segregated Fund Storage
Multi-signature Administration
Access Control
Vault Locking
Profit Thresholds
Error Handling
Transaction Retry Limits


