use {
    crate::{constant::*, state::*},
    anchor_lang::prelude::*,
    mpl_core::types::{Plugin, PluginAuthority, PluginType, FreezeDelegate},
};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct StakeIx {
  freeze_plugin_exists: bool,
}

#[derive(Accounts)]
#[instruction(ix: StakeIx)]
pub struct StakeCtx<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = std::mem::size_of::<Stake>() + 8,
        seeds = [STAKE_SEED, collection.key().as_ref(), asset.key().as_ref()],
        bump,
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

pub fn handler(ctx: Context<StakeCtx>, ix: StakeIx) -> Result<()> {
    let stake = &mut ctx.accounts.stake;

    if !ix.freeze_plugin_exists {
        // Add FreezeDelegate plugin to asset
        mpl_core::instructions::AddPluginV1Cpi {
            asset: &ctx.accounts.asset.to_account_info(),
            collection: Some(&ctx.accounts.collection.as_ref()),
            authority: Some(&ctx.accounts.authority.as_ref()),
            payer: &ctx.accounts.authority.to_account_info(),
            system_program: &ctx.accounts.system_program.to_account_info(),
            log_wrapper: Some(&ctx.accounts.mpl_core.to_account_info()),
            __program: &ctx.accounts.mpl_core,
            __args: mpl_core::instructions::AddPluginV1InstructionArgs {
                plugin: Plugin::FreezeDelegate(FreezeDelegate {
                    frozen: false,
                }),
                init_authority: Some(PluginAuthority::Address {
                    address: ctx.accounts.authority.key(),
                }),
            },
        }
        .invoke()?;
    }

    // Revoke FreezeDelegate plugin authority from owner
    mpl_core::instructions::RevokePluginAuthorityV1Cpi {
        asset: &ctx.accounts.asset.to_account_info(),
        collection: Some(&ctx.accounts.collection.as_ref()),
        authority: Some(&ctx.accounts.authority.as_ref()),
        payer: &ctx.accounts.authority.to_account_info(),
        system_program: &ctx.accounts.system_program.to_account_info(),
        log_wrapper: Some(&ctx.accounts.mpl_core.to_account_info()),
        __program: &ctx.accounts.mpl_core,
        __args: mpl_core::instructions::RevokePluginAuthorityV1InstructionArgs {
            plugin_type: PluginType::FreezeDelegate,
        },
    }
    .invoke()?;

    // Approve FreezeDelegate plugin authority to stake PDA
    mpl_core::instructions::ApprovePluginAuthorityV1Cpi {
        asset: &ctx.accounts.asset.to_account_info(),
        collection: Some(&ctx.accounts.collection.as_ref()),
        authority: Some(&ctx.accounts.authority.as_ref()),
        payer: &ctx.accounts.authority.to_account_info(),
        system_program: &ctx.accounts.system_program.to_account_info(),
        log_wrapper: Some(&ctx.accounts.mpl_core.to_account_info()),
        __program: &ctx.accounts.mpl_core,
        __args: mpl_core::instructions::ApprovePluginAuthorityV1InstructionArgs {
            plugin_type: PluginType::FreezeDelegate,
            new_authority: PluginAuthority::Address {
                address: stake.key(),
            },
        },
    }
    .invoke()?;

    // Freeze asset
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
                frozen: true,
            }),
        },
    }
    .invoke()?;

    // Update stake
    stake.bump = ctx.bumps.stake;
    stake.authority = ctx.accounts.authority.key();
    stake.asset = ctx.accounts.asset.key();
    stake.collection = ctx.accounts.collection.key();
    stake.staked_at = Clock::get()?.unix_timestamp as u64;
    stake.last_claimed_at = 0;

    Ok(())
}
