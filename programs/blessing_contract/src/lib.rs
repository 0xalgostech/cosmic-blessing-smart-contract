pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

// Re-export all modules
pub use crate::{
    constants::*,
    error::*,
    instructions::*,
    state::*,
};

declare_id!("G2xFxCAVr5ccAvxU6ry2kb98Rrh44YzW4b1vwZFGfqzT");

#[program]
pub mod capybara_contract {
    use super::*;

    pub fn initialize(ctx: Context<InitializeCtx>, args: InitializeArgs) -> Result<()> {
        initialize::handler(ctx, args)
    }
    pub fn create_collection_blessing(ctx: Context<CreateBlessingCollectionCtx>, args: CreateBlessingCollectionArgs) -> Result<()> {
        create_collection_blessing::handler(ctx, args)
    }
    pub fn mint_blessing_nft<'info>(ctx: Context<'_, '_, '_, 'info, CreateBlessingNftCtx<'info>>, args: CreateBlessingNftArgs, pro_pass_info: ProPassInfo) -> Result<()> {
        mint_blessing_nft::handler(ctx, args, pro_pass_info)
    }
}
