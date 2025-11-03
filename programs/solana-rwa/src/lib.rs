use anchor_lang::prelude::*;

mod instructions;
use instructions::*;

declare_id!("9auTbgtF2PK1Z7vCtmrmjXprzCScAxVBZDCiJRRw97x");

#[program]
pub mod solana_rwa {
    use anchor_lang::prelude::borsh::de;

    use super::*;

    pub fn initialize(ctx: Context<InitializeMint>, name: String, symbol: String, uri: String, decimals: u8) -> Result<()> {
        _initialize(ctx, name, symbol, uri, decimals)?;
        Ok(())
    }

    pub fn mint(ctx: Context<MintContext>, amount: u64) -> Result<()> {
        _mint(ctx, amount)?;
        Ok(())
    }

    pub fn transfer(ctx: Context<TransferContext>, amount: u64, decimals: u8) -> Result<()> {
        _transfer(ctx, amount, decimals)?;
        Ok(())
    }
}