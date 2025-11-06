use anchor_lang::prelude::*;

mod instructions;
use instructions::*;

declare_id!("5yDKhoaBXnN1iXNPHwYL6HSHAMDja6HZNxKbfKLpUfcd");

#[program]
pub mod solana_rwa {
    use anchor_lang::prelude::borsh::de;

    use super::*;

    pub fn initialize(ctx: Context<InitializeMint>, name: String, symbol: String, uri: String, decimals: u8, id: String) -> Result<()> {
        _initialize(ctx, name, symbol, uri, decimals, id)?;
        Ok(())
    }

    pub fn mint(ctx: Context<MintContext>, amount: u64, id: String) -> Result<()> {
        _mint(ctx, amount, id)?;
        Ok(())
    }

    pub fn transfer(ctx: Context<TransferContext>, amount: u64, decimals: u8) -> Result<()> {
        _transfer(ctx, amount, decimals)?;
        Ok(())
    }

    pub fn initialize_whitelist(ctx: Context<InitializeWhiteListAccount>, id: String) -> Result<()> {
        _initialize_white_list_authority(ctx, id)?;
        Ok(())
    }

    pub fn add_to_whitelist(ctx: Context<AddToWhiteList>, id: String) -> Result<()> {
        _add_to_whitelist(ctx, id)?;
        Ok(())
    }
}