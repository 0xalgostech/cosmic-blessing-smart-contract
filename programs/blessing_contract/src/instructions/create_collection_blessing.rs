use crate::error::ErrorCode;
pub use crate::{ constants::*, error::*, instructions::*, state::* };
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use mpl_core::{ instructions::CreateCollectionV2CpiBuilder, types::{Creator, Plugin, PluginAuthority, PluginAuthorityPair, Royalties, RuleSet}, ID as MPL_CORE_ID };
#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CreateBlessingCollectionArgs {
    name: String,
    uri: String,
}


#[derive(Accounts)]
pub struct CreateBlessingCollectionCtx<'info> {
    #[account(
        mut,
        seeds = [b"global-account"],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub collection: Signer<'info>,
    #[account(mut)]
    pub signer: Signer<'info>,
    /// CHECK: this account will be checked by the mpl_core program
    pub update_authority: Option<UncheckedAccount<'info>>,
    pub system_program: Program<'info, System>,
    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,


}

pub fn handler(ctx: Context<CreateBlessingCollectionCtx>, args: CreateBlessingCollectionArgs) -> Result<()> {
    require!(
        ctx.accounts.signer.key() == ctx.accounts.global_account.initializer,
        ErrorCode::NotInitializer
    );
    
    let mut plugins: Vec<PluginAuthorityPair> = vec![];

    plugins.push(PluginAuthorityPair {
        plugin: Plugin::Royalties(Royalties {
            basis_points: 500,
            creators: vec![
                Creator {
                    address: ctx.accounts.global_account.blessing_royalties_address.key(),
                    percentage: 100
                }
            ],
            rule_set: RuleSet::None,
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });
    CreateCollectionV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .collection(&ctx.accounts.collection.to_account_info())
        .update_authority(Some(&ctx.accounts.global_account.to_account_info()))
        .payer(&ctx.accounts.signer.to_account_info())
        .system_program(&ctx.accounts.system_program.to_account_info())
        .name(args.name)
        .uri(args.uri)
        .invoke()?;

    ctx.accounts.global_account.collection_blessing = ctx.accounts.collection.key();

    Ok(())
}
