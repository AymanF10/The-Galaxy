use anchor_lang::prelude::*;

pub mod constants;   
pub mod error;       
pub mod instructions;
pub mod state;       


pub use constants::*;
pub use state::*;
pub use instructions::*;


declare_id!("94J1bQPCAyoujZzsiALWCH12UQYSJEfq6neJDtbNHfW6");

// Define the main program module with all the instructions it can process
// This is where we map instruction calls to their handler functions
#[program]
pub mod dummy {
    // Import everything from the parent scope
    use super::*;

    /// Initialize the administrator account with the first admin
    /// This must be called before other initialization steps
    pub fn init_admins(ctx: Context<AdminInfo>, admin_pubkey: Pubkey) -> Result<()> {
        // Call the implementation in the instructions module
        // This creates the administrator account with the specified admin
        instructions::initialize_administrators(ctx, admin_pubkey)?;
        Ok(())
    }

    /// Initialize the platform by creating the global configuration account
    /// This is the first instruction that must be called before using the platform
    pub fn init_config_treasury(
        ctx: Context<Initialize>,
        fee_bps: u64,         // Fee in basis points (1/100th of a percent)
        min_profit_threshold: u64,    // Minimum profit required for operations
        max_retries: u8       // Maximum number of retry attempts  
    ) -> Result<()> {
        // Call the implementation in the instructions module
        // This creates the global config and treasury accounts
        instructions::initialize_config_treasury(
            ctx, 
            fee_bps, 
            min_profit_threshold, 
            max_retries
        )?;

        Ok(())
    }

    /// Create a new trading strategy with specified parameters
    /// Each strategy has its own risk profile and capital pool
    pub fn create_strategy(
        ctx: Context<CreateStrategy>,
        risk_level: u8,       // Risk level determines trading parameters
    ) -> Result<()> {
        // Call the implementation in the instructions module
        // This creates a new strategy vault with the specified risk level
        instructions::init_strategy(
            ctx,
            risk_level
        )?;

        Ok(())
    }

    /// Allow users to deposit tokens into a strategy
    /// Users can participate in strategies by depositing tokens
    pub fn user_deposit(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
        // Call the implementation in the instructions module
        // This handles the deposit of tokens into the strategy vault
        instructions::create_deposit(ctx, risk_level, amount)?;

        Ok(())
    }

    /// Allow users to withdraw their funds from a strategy
    /// Users can retrieve their tokens when they want to exit a strategy
    pub fn user_withdraw(ctx: Context<UserDeposit>, risk_level: u8, amount: u64) -> Result<()> {
        // Call the implementation in the instructions module
        // This handles the withdrawal of tokens from the strategy vault
        instructions::withdraw(ctx, risk_level, amount)?;
        
        Ok(())
    }
}