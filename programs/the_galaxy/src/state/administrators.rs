use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Administrator {
    #[max_len(10)]
    pub administrators: Vec<Pubkey>,
    pub administrators_bump: u8,
}

impl Administrator {
    pub fn is_admin(&self, key: &Pubkey) -> bool {
        self.administrators.contains(key)
    }
}