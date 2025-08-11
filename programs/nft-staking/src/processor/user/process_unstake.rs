use {
    crate::{constant::*, error::ContractError, state::*},
    anchor_lang::prelude::*,
    mpl_core::types::{Plugin, PluginType, FreezeDelegate},
};

#[derive(Accounts)]
#[instruction()]
pub struct UnstakeCtx<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [STAKE_SEED, collection.key().as_ref(), asset.key().as_ref()],
        bump,
        constraint = stake.authority == authority.key() @ ContractError::InvalidAuthority,
        close = authority
    )]
    pub stake: Box<Account<'info, Stake>>,

    /// CHECK: The collection to which the asset belongs.
    #[account(mut)]
    pub collection: UncheckedAccount<'info>,

    /// CHECK: Checked in mpl-core.
    #[account(mut)]
    pub asset: UncheckedAccount<'info>,

    /// The MPL Core program.
    /// CHECK: Checked in mpl-core.
    #[account(address = mpl_core::ID)]
    pub mpl_core: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<UnstakeCtx>) -> Result<()> {
    let stake = &ctx.accounts.stake;

    let signer_seeds = &[STAKE_SEED, stake.collection.as_ref(), stake.asset.as_ref(), &[stake.bump]];
    let signer = &[&signer_seeds[..]];

    // Unfreeze asset
    mpl_core::instructions::UpdatePluginV1Cpi {
        asset: &ctx.accounts.asset.to_account_info(),
        collection: Some(&ctx.accounts.collection.as_ref()),
        authority: Some(&stake.to_account_info()),
        payer: &ctx.accounts.authority.to_account_info(),
        system_program: &ctx.accounts.system_program.to_account_info(),
        log_wrapper: Some(&ctx.accounts.mpl_core.to_account_info()),
        __program: &ctx.accounts.mpl_core,
        __args: mpl_core::instructions::UpdatePluginV1InstructionArgs {
            plugin: Plugin::FreezeDelegate(FreezeDelegate {
                frozen: false,
            }),
        },
    }
    .invoke_signed(signer)?;

    // Revoke FreezeDelegate plugin authority from stake PDA
    mpl_core::instructions::RevokePluginAuthorityV1Cpi {
        asset: &ctx.accounts.asset.to_account_info(),
        collection: Some(&ctx.accounts.collection.as_ref()),
        authority: Some(&stake.to_account_info()),
        payer: &ctx.accounts.authority.to_account_info(),
        system_program: &ctx.accounts.system_program.to_account_info(),
        log_wrapper: Some(&ctx.accounts.mpl_core.to_account_info()),
        __program: &ctx.accounts.mpl_core,
        __args: mpl_core::instructions::RevokePluginAuthorityV1InstructionArgs {
            plugin_type: PluginType::FreezeDelegate,
        },
    }
    .invoke_signed(signer)?;

    Ok(())
}
