use {
    crate::constant::*,
    anchor_lang::prelude::*
};

#[account]
#[derive(Default)]
pub struct Stake {
    pub bump: u8,
    pub authority: Pubkey,
    pub collection: Pubkey,
    pub asset: Pubkey,
    
    pub staked_at: u64,
    pub last_claimed_at: u64,

    pub reserved: [u128; 5],
}

impl Stake {
    pub fn get_last_claimed_at(&self) -> u64 {
        if self.last_claimed_at > 0 { self.last_claimed_at } else { self.staked_at }
    }

    pub fn get_claim_amount(&self, now: u64) -> u64 {
        let last_claimed_at = self.get_last_claimed_at();
        let time_diff = now - last_claimed_at;
        
        EMISSION_PER_SECOND * time_diff
    }
}