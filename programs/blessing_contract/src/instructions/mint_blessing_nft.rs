pub use crate::{ error::*, state::* };
use crate::error::ErrorCode;
use mpl_bubblegum::types::{ Collection, MetadataArgs, TokenProgramVersion, TokenStandard };
use mpl_bubblegum::accounts::TreeConfig;

use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use mpl_core::{
    accounts::BaseCollectionV1,
    instructions::{ CreateV2CpiBuilder, WriteExternalPluginAdapterDataV1CpiBuilder },
    types::{ Royalties, Creator, RuleSet },
    ID as MPL_CORE_ID,
};
use mpl_core::types::{
    Attribute,
    Attributes,
    FreezeDelegate,
    Plugin,
    PluginAuthorityPair,
    PluginAuthority,
    Creator as MplCoreCreator,
};

use anchor_spl::token::{ mint_to, Mint, MintTo, Token, TokenAccount, Transfer };

#[derive(Clone)]
pub struct SPLCompression;

impl anchor_lang::Id for SPLCompression {
    fn id() -> Pubkey {
        spl_account_compression::id()
    }
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CreateBlessingNftArgs {
    name: String,
    uri: String,
    multiplier: u64,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct ProPassInfo {
    root: [u8; 32],
    data_hash: [u8; 32],
    creator_hash: [u8; 32],
    nonce: u64,
    index: u32,
}

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, CreateBlessingNftCtx<'info>>,
    args: CreateBlessingNftArgs,
    pro_pass_args: ProPassInfo
) -> Result<()> {
    msg!("Burning Pro Pass");
    let tree_config = ctx.accounts.tree_authority.to_account_info();
    let leaf_owner = ctx.accounts.payer.to_account_info();
    let merkle_tree = ctx.accounts.merkle_tree.to_account_info();
    let log_wrapper = ctx.accounts.log_wrapper.to_account_info();
    let compression_program = ctx.accounts.compression_program.to_account_info();
    let system_program = ctx.accounts.system_program.to_account_info();

    let cnft_burn_cpi = mpl_bubblegum::instructions::BurnCpi::new(
        &ctx.accounts.bubblegum_program,
        mpl_bubblegum::instructions::BurnCpiAccounts {
            tree_config: &tree_config,
            leaf_owner: (&leaf_owner, true),
            leaf_delegate: (&leaf_owner, false),
            merkle_tree: &merkle_tree,
            log_wrapper: &log_wrapper,
            compression_program: &compression_program,
            system_program: &system_program,
        },
        mpl_bubblegum::instructions::BurnInstructionArgs {
            root: pro_pass_args.root,
            data_hash: pro_pass_args.data_hash,
            creator_hash: pro_pass_args.creator_hash,
            nonce: pro_pass_args.nonce,
            index: pro_pass_args.index,
        }
    );

    cnft_burn_cpi.invoke_with_remaining_accounts(
        ctx.remaining_accounts
            .iter()
            .map(|account| (account, false, false))
            .collect::<Vec<_>>()
            .as_slice()
    )?;

    msg!("Run mint_to");

    let mut plugins: Vec<PluginAuthorityPair> = vec![];
    plugins.push(PluginAuthorityPair {
        plugin: Plugin::Attributes(Attributes {
            attribute_list: vec![Attribute {
                key: "multiplier".to_string(),
                value: args.multiplier.to_string(),
            }],
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });

    plugins.push(PluginAuthorityPair {
        plugin: Plugin::Royalties(Royalties {
            basis_points: 500,
            creators: vec![Creator {
                address: ctx.accounts.global_account.blessing_royalties_address.key(),
                percentage: 100,
            }],
            rule_set: RuleSet::None,
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });

    let nft_name = args.name;
    let nft_uri = args.uri;
    let signer_seeds = &[b"global-account".as_ref(), &[ctx.bumps.global_account]];

    CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.nft_mint.to_account_info())
        .collection(Some(&ctx.accounts.blessing_collection.to_account_info()))
        .payer(&ctx.accounts.payer.to_account_info())
        .authority(Some(&ctx.accounts.global_account.to_account_info()))
        .owner(Some(&ctx.accounts.payer.to_account_info()))
        .system_program(&ctx.accounts.system_program.to_account_info())
        .name(nft_name)
        .uri(nft_uri)
        .plugins(plugins)
        .invoke_signed(&[signer_seeds])?;

    msg!("Minted NFT successfully");

    Ok(())
}

#[derive(Accounts)]
#[instruction(args: CreateBlessingNftArgs)]
pub struct CreateBlessingNftCtx<'info> {
    #[account(mut)]
    pub nft_mint: Signer<'info>,
    #[account(mut)]
    pub blessing_collection: Account<'info, BaseCollectionV1>,
    #[account(
        mut,
        seeds = [b"global-account" ],
        bump,
    )]
    pub global_account: Box<Account<'info, GlobalAccount>>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    #[account(address = MPL_CORE_ID)]
    /// CHECK: this account is checked by the address constraint
    pub mpl_core_program: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [merkle_tree.key().as_ref()],
        bump,
        seeds::program = bubblegum_program.key()
    )]
    /// CHECK: This account is modified in the downstream program
    pub tree_authority: UncheckedAccount<'info>,
    #[
        account(mut, address=global_account.pro_pass_merkle_tree)
    ]
    /// CHECK: This account is neither written to nor read from.
    pub merkle_tree: UncheckedAccount<'info>,
    /// CHECK: This account is neither written to nor read from.
    pub log_wrapper: UncheckedAccount<'info>,
    pub compression_program: Program<'info, SPLCompression>,
    /// CHECK: This account is neither written to nor read from.
    pub bubblegum_program: UncheckedAccount<'info>,
}
