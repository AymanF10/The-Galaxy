Intra-Pool Arbitrage Platform: Architecture

1. Depositor & Vault Management
 This section defines how users interact with the platform to deposit, manage, and withdraw their funds 
●	Requirement 1.1: The platform must allow depositors to deposit SOL and various SPL tokens into a central Arbitrage Vault, with clear on-chain confirmations for each transaction 
●	Requirement 1.2: A unique Program Derived Address (PDA) shall be created for each depositor to securely track their individual balance and segregate funds. The depositor's wallet address will be used as a seed for this PDA 
●	Requirement 1.3: The platform must provide a real-time, transparent dashboard that displays the depositor's current balance, total accumulated profits, and the amount available for withdrawal 
●	Requirement 1.4: The protocol shall implement a secure withdrawal mechanism, allowing users to claim their principal and profits.
●	Requirement 1.5: Depositors can withdraw their assets at any time


2. Profit Calculation & Distribution for Arbitrage
 This component outlines the primary fund management structures for pooling assets and distributing profits, the logic for calculating and distributing profits fairly and accurately.
●	Requirement 2.1: All depositor funds will be pooled into a central Arbitrage Vault, which serves as the capital source for the Execution Bot's trading activities 

●	Requirement 2.2: A separate Treasury Vault will be used to collect all profits generated from successful arbitrage trades before they are distributed to depositors 

●	Requirement 2.3: Profit distribution from the Treasury Vault to individual depositor PDAs shall be triggered automatically following each successful arbitrage trade 

●	Requirement 2.4: Both the Arbitrage and Treasury Vaults must be secured with appropriate on-chain access controls and multi-signature requirements for critical operations 

●	Requirement 2.5: Profits will be calculated and distributed proportionally to each depositor based on their share of the total deposit pool and the duration of their deposit 

●	Requirement 2.6: Platform fees and gas costs will be automatically deducted from the gross profit of each trade before profits are sent to the Treasury Vault 

●	Requirement 2.7: The system must use precise decimal arithmetic to handle all financial calculations, preventing rounding errors and ensuring accuracy 
●	Requirement 2.8: All profit distributions must be processed as atomic transactions to prevent double-spending and ensure the integrity of the system's ledger 


3. Execution Bot (Arbitrage Engine)
 The Execution Bot (EB) is the automated system responsible for identifying and executing profitable trades 
●	Requirement 3.1: The EB must continuously monitor and query token prices and liquidity across a whitelisted set of 2-3 major pools (e.g., Meteora) to identify price discrepancies 

●	Requirement 3.2: A "watchdog" feature must be available, allowing the bot to continuously scan for price parity on a user-selected list of tokens 

●	Requirement 3.3: The EB must calculate the optimal trade amount by factoring in available liquidity, pool fee tiers, and potential slippage to maximize profitability 

●	Requirement 3.4: Trades will only be executed when the potential profit margin exceeds a configurable minimum threshold after accounting for all associated fees (gas, platform, pool) 

●	Requirement 3.5: The EB must use transaction prioritization mechanisms, such as JitoTips, to increase the likelihood of successful and timely transaction execution 

●	Requirement 3.6: A configurable maximum retry limit (e.g., 3-4 attempts) will be implemented for landing transactions in case of initial failures.
Monitoring & Discovery
This initial step relies on a central on-chain account to store the bot's configuration, including the list of liquidity pools to monitor.
●	Action: The Execution Bot continuously scans a whitelist of liquidity pools (e.g., Meteora) using direct on-chain queries (Cross-Program Invocations).
●	Data Queried:
○	Real-time token prices.
○	Available liquidity in each pool.
●	Trigger: The workflow proceeds when a price discrepancy between two pools for the same token is identified.
GlobalConfig (PDA)
 [b"global_config", admin_key]
// Global configuration for the arbitrage bot (ER)
pub struct GlobalConfig {
{
   // platform fee 
   Pub fee_bps: u64,
   // The authority that can update this config
   Pub admin: PubKey,
   // Max number of retries for a failed transaction
   pub max_retries: u8,
}

Opportunity Calculation
After identifying a price discrepancy, the bot performs an off-chain calculation using data queried from the relevant liquidity pool accounts. This logic does not have its own on-chain account but produces a data structure in memory.
●	Action: An algorithm calculates the ideal trade size (optimalAmountIn) to maximize profit without causing significant negative price impact.
●	Factors Considered:
○	Liquidity Depth: Ensures the trade is sized appropriately for the pool.
○	Pool Fee Tiers: Accounts for the specific fees of the pools involved.
○	Slippage: Estimates potential price changes during execution.
Opportunity Calculation Logic (Off-Chain)
Input Accounts:
●	LiquidityPoolA

●	LiquidityPoolB

In-Memory Data Structure:

// Represents a potential arbitrage opportunity (ER)
pub struct StrategyVault {
 // schedule
 pub frequency_sec: u64
 pub duration_sec: u64

 // AMM inputs
 deposit_token_mint: pubkey
 hedged_token_mint: pubkey
 percentage_hedge_bps:u64 // amount to hedge
 buy_amm_key: pubkey
 sell_amm_key: pubkey

 //risk (optional)
 pub stop_loss_limit: u64
 pub price_range: u64
 pub back_off_delay: u64
 pub back_off_retry: u64
}
Profitability Validation
This is a critical off-chain decision point where the bot validates if the potential trade is profitable enough after accounting for all fees, using thresholds from the ArbitrageConfig account.
●	Condition: Is Calculated Net Profit > Configurable Minimum Threshold?
●	Formula: Net Profit = Gross Profit - (Gas Fees + Platform Fees + Jito Tip)
●	Outcome:
○	Yes: Proceed to the next step.
○	No: Abort the trade and return to the monitoring loop
Net Profit Validation (Off-Chain)
Account Referenced:
●	ArbitrageConfig (PDA)

Logic:

// Checks if the trade is worth executing
let config = fetch_account::<ArbitrageConfig>();
let estimated_fees = estimate_gas_fees() + config.jito_tip;
let net_profit = opportunity.expected_gross_profit - estimated_fees;

if net_profit > config.min_profit_threshold {
    // Proceed to transaction preparation
} else {
    // Abort and return to monitoring
}
 Transaction Preparation
If an opportunity is deemed profitable, the bot constructs an atomic transaction that calls the main on-chain program. This requires several key accounts to hold capital, secure profits, and authorize the swaps. Consider solana transaction fees and a jito bundler if needed
●	Action: A single, atomic transaction is constructed containing all required instructions for the 2 leg-swap.
●	Components:
○	Program: The on-chain arbitrage program.
○	Instruction: Execute the 2-leg swap

ArbitrageVault (PDA)
 [b"arbitrage_vault", config_key]

// Holds the working capital for trades
pub struct StrategyVault (ER) {
	….
    pub bump: u8,
    pub total_capital: u64,
    pub last_trade_profit: i64,
    pub total_trades_executed: u64,
}

TreasuryVault (PDA)
 [b"treasury_vault", config_key]
// Secures profits post-trade. Owns multiple ATAs. holds fees in native sol (Base Layer)
pub struct TreasuryVault {
    pub admin: Pubkey,
    pub total_profits_secured: u64,
    pub bump: u8,
}

TreasuryVaultToken (ATA) (Base Layer)
 (TreasuryVault PDA, token_mint)

// Associated Token Accounts owned by the Treasury
// Example: One for USDC, one for wSOL,consider(JITO,JLP) etc.
// Profits are transferred directly into these accounts.




 Execution & Retry Logic
The transaction is submitted by the off-chain bot, which then handles confirmation and potential retries based on the on-chain configuration.
●	Action: The transaction is submitted
●	Condition: Transaction Confirmed on Base Layer?
●	Outcome:
○	Yes: The trade is successful. Proceed to Box 6.
○	No: A failure occurred. The bot checks if the Retry Count < Max Retries (e.g., 3 attempts). If yes, it returns to Box 3 to re-validate the entire opportunity before trying again, ensuring to rescan before retry. If no, the trade is aborted. 

Transaction Submission Loop (Off-Chain)
Account Referenced:
●	GlobalConfig (PDA)

Logic:
// Submits transaction and handles retries

let config = fetch_account::<ArbitrageConfig>();
let mut retry_count = 0;

loop {
    let result = send_transaction(&bundle);
    if result.is_ok() {
        // Success, proceed to finalization
        break;
    }

    retry_count += 1;
    if retry_count >= config.max_retries {
        // Abort trade after max retries
        break;
    }
    // Optional: Re-validate opportunity before next attempt
}


Success & Finalization
Upon successful on-chain execution, the state of the core accounts is updated to reflect the trade's outcome, and profits are securely segregated.
●	Result: The arbitrage trade has been successfully executed on-chain.
●	State Update:
○	The Arbitrage Vault is updated with the results of the trade.
○	Profits are immediately transferred to the separate Treasury Vault to await distribution to depositors.
On-Chain State Update
Accounts Modified by the Program:
●	ArbitrageVault (PDA): The last_trade_profit and total_trades_executed fields are updated by the on-chain program to reflect the result.

●	TreasuryVaultToken (ATA): The net profit from the trade is atomically transferred from the ArbitrageVault's token account to the corresponding TreasuryVaultToken account.

5. Security & Transparency
 This outlines the foundational principles for ensuring the platform is secure, auditable, and transparent for all users 
Requirement 6.1: All user funds must be held in secure, individual PDA accounts to ensure proper segregation and access control 
●	Requirement 6.2: A transparent and immutable on-chain record of all arbitrage trades, profit calculations, and distributions must be maintained for accountability and user verification 


