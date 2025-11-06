
use anchor_lang::prelude::*;

pub fn _initialize_white_list_authority(ctx: Context<InitializeWhiteListAccount>, id: String) -> Result<()> {

  if ctx.accounts.white_list.authority != Pubkey::default() {
       panic!("White list already initialized!");
  }

  // set authority field on white_list account as payer address
  ctx.accounts.white_list.authority = ctx.accounts.payer.key();

  emit!(WhiteListInitialized {
      authority: ctx.accounts.payer.key(),
      id
  });

  Ok(())
}

pub fn _add_to_whitelist(ctx: Context<AddToWhiteList>, id: String) -> Result<()> {
  if ctx.accounts.white_listing.authority != ctx.accounts.signer.key() {
     panic!("Only the authority can add to the white list!");
  }

  ctx.accounts
      .white_listing
      .white_list_accounts
      .push(ctx.accounts.new_account.key());
  msg!("New account white listed! {0}", ctx.accounts.new_account.key().to_string());

  emit!(AccountWhiteListed {
      added_account: ctx.accounts.new_account.key(),
      id
  });

  Ok(())
}

#[derive(Accounts)]
pub struct InitializeWhiteListAccount<'info> {
    #[account(mut)]
    payer: Signer<'info>,

    #[account(
        init_if_needed,
        seeds = [b"white_list_account", payer.key().as_ref()],
        bump,
        payer = payer,
        space = 800
    )]
    pub white_list: Account<'info, WhiteList>,

    pub system_program: Program<'info, System>,

}

#[derive(Accounts)]
pub struct AddToWhiteList<'info> {
    /// CHECK: New account to add to white list
    #[account()]
    pub new_account: AccountInfo<'info>,
    #[account(
        mut,
        seeds = [b"white_list_account", signer.key().as_ref()],
        bump
    )]
    pub white_listing: Account<'info, WhiteList>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

#[account]
pub struct WhiteList {
    pub authority: Pubkey,
    pub white_list_accounts: Vec<Pubkey>,
}

#[event]
pub struct AccountWhiteListed {
    pub added_account: Pubkey,
    pub id: String,
}

#[event]
pub struct WhiteListInitialized {
    pub authority: Pubkey,
    pub id: String,
}

