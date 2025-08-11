
use anchor_lang::prelude::*;

#[error_code]
pub enum ContractError {
    #[msg("Invalid Authority.")]
    InvalidAuthority,

    #[msg("Invalid Instruction.")]
    InvalidInstruction,

    #[msg("No available reward.")]
    NoAvailableReward,
}
