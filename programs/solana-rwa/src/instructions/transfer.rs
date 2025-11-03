use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_2022::{Token2022, TransferChecked, spl_token_2022::{extension::transfer_hook, onchain::invoke_transfer_checked}, transfer_checked}, token_interface::TokenAccount};

use spl_tlv_account_resolution::{
    account::{self, ExtraAccountMeta}, seeds::Seed, state::ExtraAccountMetaList,
};

// use spl_transfer_hook_interface::{get_extra_account_metas_address};

pub fn _transfer(ctx: Context<TransferContext>, amount: u64, decimals: u8) -> Result<()> {

  if amount == 0 {
    panic! ("Invalid Amount");
  }

  let sender = &ctx.accounts.sender;
  let mint = &ctx.accounts.mint;
  let token_program = &ctx.accounts.token_program;
  let recipient_ata = &ctx.accounts.recipient_ata;
  let sender_ata = &ctx.accounts.sender_ata;

  invoke_transfer_checked(token_program.key, sender_ata.to_account_info(), mint.to_account_info(), recipient_ata.to_account_info(), sender.to_account_info(), &[ctx.accounts.extra_account_meta_list.to_account_info(), ctx.accounts.extra_account.to_account_info(), ctx.accounts.transfer_hook_program.to_account_info()], amount, decimals, &[])?;

  Ok(())
}

#[derive(Accounts)]
pub struct TransferContext<'info> {
  #[account(mut)]
  pub sender: Signer<'info>,

  /// CHECK: Mint of the token
  pub mint: UncheckedAccount<'info>,

  /// CHECK: Recipient of minted tokens
  #[account(mut)]
  pub recipient: UncheckedAccount<'info>,

  #[account(
    init_if_needed,
    payer = sender,
    associated_token::mint = mint,
    associated_token::authority = recipient,
    associated_token::token_program = token_program
  )]
  pub recipient_ata : InterfaceAccount<'info, TokenAccount>,

  #[account(
    mut,
    associated_token::mint = mint,
    associated_token::authority = sender,
    associated_token::token_program = token_program
  )]
  pub sender_ata : InterfaceAccount<'info, TokenAccount>,

  /// CHECK: Transfer Hook Program
  pub transfer_hook_program: UncheckedAccount<'info>,

  /// CHECK: ExtraAccountMetaList Account,
  #[account(
        mut,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        seeds::program = transfer_hook_program.key(),
        bump,
    )]
  pub extra_account_meta_list: UncheckedAccount<'info>,

  /// CHECK: extra account from ExtraAccountMetaList
  #[account(
        mut,
        seeds = [b"white_list"], 
        seeds::program = transfer_hook_program.key(),
        bump,
    )]
  pub extra_account: UncheckedAccount<'info>,

  pub token_program: Program<'info, Token2022>,
  pub system_program: Program<'info, System>,
  pub associated_token_program: Program<'info, AssociatedToken>,
}
