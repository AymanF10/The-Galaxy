// Seeds used for PDA (Program Derived Address) derivation
// These string constants ensure we can consistently derive the same addresses for program-owned accounts
// PDAs are a fundamental concept in Solana - they're addresses that no private key can sign for
pub const GLOBAL_CONFIG_SEED: &[u8] = b"global_config";  // Seed for global configuration account
pub const TREASURY_SEED: &[u8] = b"treasury";            // Seed for treasury account that holds fees
pub const STRATEGY_VAULT_SEED: &[u8] = b"strategy_vault"; // Seed for strategy vaults (one per risk level/token)
pub const STRATEGY_AUTHORITY_SEED: &[u8] = b"strategy_authority"; // Seed for strategy authority (can manage strategy)
pub const DEPOSITOR_SEED: &[u8] = b"depositor";          // Seed for user deposit tracking accounts
pub const TREASURY_AUTHORITY_SEED: &[u8] = b"treasury_authority"; // Seed for treasury authority

// Platform-wide constant values for fees and thresholds
// These define the economic parameters of the platform
pub const MAX_BPS: u64 = 10000;                 // 100% in basis points (1 BPS = 0.01%)
pub const DEFAULT_FEE_BPS: u64 = 50;            // 0.5% default fee (50 basis points)
pub const DEFAULT_MIN_PROFIT_THRESHOLD: u64 = 10000; // 0.00001 SOL minimum profit (in lamports)
pub const DEFAULT_JITO_TIP: u64 = 10000;        // 0.00001 SOL tip for Jito MEV (in lamports)
pub const DEFAULT_MAX_RETRIES: u8 = 3;          // Default maximum number of retry attempts

// Constants for account size calculations
// These help us allocate the right amount of space for each account type
// Space in Solana is paid for upfront, so we need to be precise
pub const DISCRIMINATOR_LENGTH: usize = 8;      // Anchor account discriminator (identifies account type)
pub const PUBLIC_KEY_LENGTH: usize = 32;        // Size of a Solana public key (32 bytes)
pub const U64_LENGTH: usize = 8;                // Size of a u64 integer (8 bytes)
pub const U8_LENGTH: usize = 1;                 // Size of a u8 integer (1 byte)
pub const I64_LENGTH: usize = 8;                // Size of an i64 integer (8 bytes)
pub const BOOL_LENGTH: usize = 1;               // Size of a boolean (1 byte)
