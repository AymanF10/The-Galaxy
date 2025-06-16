// ==================================================================================
// PDA (Program Derived Address) Seeds
// These are used to deterministically derive addresses for different account types
// ==================================================================================

// Seed for the global configuration account that stores platform-wide settings
pub const GLOBAL_CONFIG_SEED: &[u8] = b"global_config";

// Seed for the treasury account that collects platform fees and profits
pub const TREASURY_SEED: &[u8] = b"treasury";

// Seed for strategy vault accounts that hold deposited funds for a specific strategy
pub const STRATEGY_VAULT_SEED: &[u8] = b"strategy_vault";

// Seed for the authority that can sign for a strategy's operations
pub const STRATEGY_AUTHORITY_SEED: &[u8] = b"strategy_authority";

// Seed for user deposit accounts that track individual user's deposits in strategies
pub const DEPOSITOR_SEED: &[u8] = b"depositor";

// Seed for the treasury's authority that can sign for treasury operations
pub const TREASURY_AUTHORITY_SEED: &[u8] = b"treasury_authority";

// ==================================================================================
// Financial Constants
// ==================================================================================

// Maximum basis points value (100% represented as 10000 basis points)
pub const MAX_BPS: u64 = 10000; // 100%

// Default platform fee in basis points (0.5%)
pub const DEFAULT_FEE_BPS: u64 = 50; // 0.5%

// Default minimum profit required for a trade to be executed (0.00001 SOL)
pub const DEFAULT_MIN_PROFIT_THRESHOLD: u64 = 10000; // 0.00001 SOL in lamports

// Default tip amount for Jito MEV extraction (0.00001 SOL)
pub const DEFAULT_JITO_TIP: u64 = 10000; // 0.00001 SOL in lamports

// Default maximum number of retries for failed operations
pub const DEFAULT_MAX_RETRIES: u8 = 3;

// ==================================================================================
// Account Data Size Constants
// These define the sizes of different data types for account space allocation
// ==================================================================================

// Length of the discriminator that identifies account types (8 bytes)
pub const DISCRIMINATOR_LENGTH: usize = 8;

// Length of a public key (32 bytes)
pub const PUBLIC_KEY_LENGTH: usize = 32;

// Length of a u64 integer (8 bytes)
pub const U64_LENGTH: usize = 8;

// Length of a u8 integer (1 byte)
pub const U8_LENGTH: usize = 1;

// Length of an i64 integer (8 bytes)
pub const I64_LENGTH: usize = 8;

// Length of a boolean value (1 byte)
pub const BOOL_LENGTH: usize = 1;
