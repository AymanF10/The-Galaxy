// PDA Seeds
pub const GLOBAL_CONFIG_SEED: &[u8] = b"global_config";
pub const TREASURY_SEED: &[u8] = b"treasury";
pub const STRATEGY_VAULT_SEED: &[u8] = b"strategy_vault";
pub const STRATEGY_AUTHORITY_SEED: &[u8] = b"strategy_authority";
pub const DEPOSITOR_SEED: &[u8] = b"depositor";
pub const TREASURY_AUTHORITY_SEED: &[u8] = b"treasury_authority";
pub const ADMIN_SEED: &[u8] = b"admin";

// Platform parameters
pub const MAX_BPS: u64 = 10000;                 // 100% in basis points
pub const DEFAULT_FEE_BPS: u64 = 50;            // 0.5% default fee
pub const DEFAULT_MIN_PROFIT_THRESHOLD: u64 = 10000;
pub const DEFAULT_JITO_TIP: u64 = 10000;
pub const DEFAULT_MAX_RETRIES: u8 = 3;

// Account size constants
pub const DISCRIMINATOR_LENGTH: usize = 8;
pub const PUBLIC_KEY_LENGTH: usize = 32;
pub const U64_LENGTH: usize = 8;
pub const U8_LENGTH: usize = 1;
pub const I64_LENGTH: usize = 8;
pub const BOOL_LENGTH: usize = 1;
