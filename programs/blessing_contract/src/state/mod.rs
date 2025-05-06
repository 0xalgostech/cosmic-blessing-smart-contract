use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalAccount {
    pub initializer: Pubkey,
    pub initialized: bool,
    pub collection_blessing: Pubkey,
    pub blessing_royalties_address: Pubkey,
    pub pro_pass_merkle_tree: Pubkey,
}

