use anchor_lang::prelude::*;

declare_id!("54iGm3APgEKGbx3mfwDMEZ9qKn8goPYmyvumBuzm1rGX");

/// constant
pub mod constant;
/// error
pub mod error;
/// processor
pub mod processor;
/// states
pub mod state;
/// utils
pub mod utils;

use crate::processor::*;

#[program]
pub mod nft_staking {
    use super::*;

    // User functions
    pub fn stake(ctx: Context<StakeCtx>, ix: StakeIx) -> Result<()> {
        process_stake::handler(ctx, ix)
    }

    pub fn unstake(ctx: Context<UnstakeCtx>) -> Result<()> {
        process_unstake::handler(ctx)
    }

    pub fn claim(ctx: Context<ClaimCtx>, ix: ClaimIx) -> Result<()> {
        process_claim::handler(ctx, ix)
    }
}