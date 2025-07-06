# The Nyx Weave

A decentralized intra-pool arbitrage platform built on Solana, leveraging ephemeral rollups for optimized transaction efficiency.

## Table of Contents
- [Overview](#overview)
- [Key Features](#key-features)
- [Architecture](#architecture)
  - [Smart Contract Structure](#smart-contract-structure)
  - [Account Structure](#account-structure)
  - [Program Instructions](#program-instructions)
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
- [Deployment](#deployment)
  - [Local Development](#local-development)
  - [Devnet Deployment](#devnet-deployment)
  - [Mainnet Deployment](#mainnet-deployment)
- [Security Considerations](#security-considerations)
- [Performance Optimizations](#performance-optimizations)
- [Future Roadmap](#future-roadmap)
- [Contributing](#contributing)
- [License](#license)
- [Contact](#contact)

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

## User Flow

The following sequence diagram illustrates the typical user interaction with the platform:

```mermaid
sequenceDiagram
    actor User
    participant UI as Frontend
    participant Program as Nyx Weave Program
    participant Bot as Arbitrage Bot
    
    User->>UI: Connect Wallet
    User->>UI: Select Risk Level
    User->>UI: Deposit Funds
    UI->>Program: Create Deposit
    Program->>Program: Update Strategy Vault
    Program->>Program: Create/Update Depositor Account
    
    Bot->>Program: Execute Arbitrage
    Program->>Program: Capture Profit in Treasury
    Program->>Program: Update Strategy Profit Metrics
    
    User->>UI: Claim Profit
    UI->>Program: Process Claim
    Program->>Program: Calculate User's Share
    Program->>User: Transfer Profit
    
    User->>UI: Withdraw Funds
    UI->>Program: Process Withdrawal
    Program->>User: Return Deposited Funds
```

## Technical Implementation

### Ephemeral Rollups Integration

The platform leverages ephemeral rollups to optimize transaction efficiency. Ephemeral rollups allow for batching multiple operations into a single transaction, reducing latency and gas costs. This is particularly beneficial for arbitrage operations, which require rapid execution to capture fleeting opportunities.

```rust
use ephemeral_rollups_sdk::anchor::ephemeral;

// Example of using ephemeral rollups for optimized transaction processing
#[ephemeral]
pub fn execute_arbitrage(ctx: Context<ExecuteArbitrage>, params: ArbitrageParams) -> Result<()> {
    // Execution logic with optimized transaction processing
}
```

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

## Deployment

### Local Development

1. Start a local Solana validator:
   ```bash
   solana-test-validator
   ```

2. Deploy the program:
   ```bash
   anchor deploy
   ```

3. Start the frontend:
   ```bash
   cd frontend
   yarn dev
   ```

### Devnet Deployment

1. Configure your Solana CLI for devnet:
   ```bash
   solana config set --url devnet
   ```

2. Deploy to devnet:
   ```bash
   anchor deploy --provider.cluster devnet
   ```

3. Fund your wallet on devnet:
   ```bash
   solana airdrop 2
   ```

### Mainnet Deployment

1. Configure your Solana CLI for mainnet:
   ```bash
   solana config set --url mainnet-beta
   ```

2. Deploy to mainnet:
   ```bash
   anchor deploy --provider.cluster mainnet-beta
   ```

3. Initialize the program with secure admin keys:
   ```bash
   ts-node scripts/initialize-mainnet.ts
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

## Performance Optimizations

The platform incorporates several optimizations to maximize efficiency:

1. **Ephemeral Rollups**: Batching multiple operations into single transactions to reduce latency and gas costs.

2. **Compute Budget Management**: Careful allocation of compute units to ensure transaction success.

3. **Data Serialization**: Efficient data encoding and decoding to minimize on-chain storage costs.

4. **Transaction Prioritization**: Strategic fee bumping for critical transactions to ensure timely execution.

## Future Roadmap

The development roadmap includes the following planned features:

1. **Advanced Risk Models**: Implementation of more sophisticated risk assessment algorithms.

2. **Cross-Chain Arbitrage**: Expansion to support arbitrage opportunities across multiple blockchains.

3. **Governance Mechanism**: Introduction of a DAO for decentralized governance of platform parameters.

4. **Yield Farming Integration**: Combining arbitrage with yield farming strategies for enhanced returns.

5. **Mobile Application**: Development of a mobile interface for on-the-go portfolio management.

## Contributing

We welcome contributions from the community! To contribute:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Commit your changes: `git commit -am 'Add new feature'`
4. Push to the branch: `git push origin feature/my-feature`
5. Submit a pull request

Please ensure your code adheres to our coding standards and includes appropriate tests.

## License

ISC

## Contact

For questions or support, please open an issue on GitHub or contact the team at [your-email@example.com](mailto:your-email@example.com).