pub use crate::{ constants::*, error::*, instructions::*, state::* };
use crate::error::ErrorCode;
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
#[derive(Accounts)]
pub struct InitializeCtx<'info> {
    #[account(
        init_if_needed,
        payer = signer,
        seeds = [b"global-account"],
        bump,
        space = 8 + std::mem::size_of::<GlobalAccount>()
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeCtx>, args: InitializeArgs) -> Result<()> {
    require!(ctx.accounts.global_account.initialized == false || ctx.accounts.global_account.initializer == ctx.accounts.signer.key(), ErrorCode::NotInitializer);
    ctx.accounts.global_account.initializer = ctx.accounts.signer.key();
    ctx.accounts.global_account.blessing_royalties_address = args.blessing_royalties_address;
    ctx.accounts.global_account.pro_pass_merkle_tree = args.pro_pass_merkle_tree;

    ctx.accounts.global_account.initialized = true;
    Ok(())
}


#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct InitializeArgs {
    pub pro_pass_collection: Pubkey,
    pub blessing_royalties_address: Pubkey,
    pub pro_pass_merkle_tree: Pubkey,
}
