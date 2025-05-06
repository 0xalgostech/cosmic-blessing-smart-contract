use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Not a NFT of Capybara Collection")]
    CollectionError,
    #[msg("Not an initializer")]
    NotInitializer,
    #[msg("Not an nft owner")]
    NftOwnerError,
    #[msg("Not a free minter")]
    NotFreeMinter,
    #[msg("Unlock is not enabled")]
    UnlockNotEnabled,
    #[msg("Cray token mint is not correct")]
    CrayTokenNotCorrect,
    #[msg("NFT total supply reached")]
    NFTTotalSupplyReached,
    #[msg("Invalid NFT number")]
    InvalidNftNumber,
    #[msg("NFT number already minted")]
    NftNumberAlreadyMinted,
}
