use anchor_lang::prelude::*;


// ADMINISTRATOR ACCOUNT
#[account]
#[derive(InitSpace)]
pub struct Administrator {

    #[max_len(3)]
    pub administrators: Vec<Pubkey>,

    pub administrators_bump: u8,
}