use {
    crate::{constant::*, error::ContractError, state::*},
    anchor_lang::prelude::*,
    anchor_spl::token::{Mint, TokenAccount, transfer, Transfer, Token},
};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct ClaimIx {
  claim_timestamp: u64, // optional timestamp for claiming at a specific time
}

#[derive(Accounts)]
#[instruction(ix: ClaimIx)]
pub struct ClaimCtx<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        constraint = stake.authority == authority.key() @ ContractError::InvalidAuthority,
    )]
    pub stake: Box<Account<'info, Stake>>,

    /// CHECK: The collection to which the asset belongs.
    #[account(mut)]
    pub collection: UncheckedAccount<'info>,

    pub reward_mint: Account<'info, Mint>,

    #[account(
      mut,
      token::mint = reward_mint.key(),
      token::authority = stake,
    )]
    pub reward_vault: Account<'info, TokenAccount>,

    #[account(
      mut,
      token::mint = reward_mint.key(),
      token::authority = authority,
    )]
    pub user_reward_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClaimCtx>, ix: ClaimIx) -> Result<()> {
    let now = if ix.claim_timestamp > 0 { ix.claim_timestamp } else { Clock::get()?.unix_timestamp as u64 };
    let stake = &mut ctx.accounts.stake;

    let signer_seeds = &[STAKE_SEED, stake.collection.as_ref(), stake.asset.as_ref(), &[stake.bump]];
    let signer = &[&signer_seeds[..]];

    let claim_amount = stake.get_claim_amount(now);

    if claim_amount > 0 {
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.reward_vault.to_account_info(),
                    to: ctx.accounts.user_reward_vault.to_account_info(),
                    authority: stake.to_account_info(),
                },
                signer
            ),
            claim_amount,
        )?;

        stake.last_claimed_at = now;
    } else {
        return Err(error!(ContractError::NoAvailableReward));
    }

    Ok(())
}
