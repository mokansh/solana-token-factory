use anchor_lang::{prelude::*};

use anchor_spl::{associated_token::AssociatedToken, token_2022::{MintTo, Token2022, mint_to}, token_interface::{Mint, TokenAccount}};

use crate::WhiteList;

pub fn _mint(ctx: Context<MintContext>, amount: u64, id: String) -> Result<()> {

  if amount == 0 {
    panic! ("Invalid Amount");
  }

  // let authority = &ctx.accounts.authority;
  let mint = &ctx.accounts.mint;
  let token_program = &ctx.accounts.token_program;
  let recipient_ata = &ctx.accounts.recipient_ata;

  let mint_authority = &ctx.accounts.mint_authority;

  let mint_binding = ctx.accounts.mint.key();

  if !ctx.accounts.white_list.white_list_accounts.contains(&ctx.accounts.recipient_ata.key()) {
      panic!("Account not in white list!");
  }

  let bump = ctx.bumps.mint_authority;
  let signer_seeds:&[&[&[u8]]] = &[&[b"mint-authority", mint_binding.as_ref(), &[bump]]];

  let mint_ctx = CpiContext::new_with_signer(
    token_program.to_account_info(),
    MintTo {
      mint: mint.to_account_info(),
      to: recipient_ata.to_account_info(),
      authority: mint_authority.to_account_info()
    },
    signer_seeds
  );
  mint_to(mint_ctx, amount)?;

  emit!(TokenMinted {
      mint: mint.key(),
      recipient: ctx.accounts.recipient.key(),
      amount,
      id,
  });

  Ok(())
}

#[derive(Accounts)]
pub struct MintContext<'info> {

  #[account(mut)]
  pub authority: Signer<'info>,

  #[account(
    mut,
    mint::authority = mint_authority,
    mint::token_program = token_program,
  )]
  pub mint: InterfaceAccount<'info, Mint>,

  /// CHECK: Mint Authority PDA
  #[account(
    mut,
    seeds = [b"mint-authority", mint.key().as_ref()],
    bump
  )]
  pub mint_authority: AccountInfo<'info>,

  /// CHECK: Recipient of minted tokens
  #[account(mut)]
  pub recipient: UncheckedAccount<'info>,
  
  #[account(
    init_if_needed,
    payer = authority,
    associated_token::mint = mint,
    associated_token::authority = recipient,
    associated_token::token_program = token_program
  )]
  pub recipient_ata : InterfaceAccount<'info, TokenAccount>,

  #[account(
        mut,
        seeds = [b"white_list_account", authority.key().as_ref()],
        bump
    )]
  pub white_list: Account<'info, WhiteList>,

  pub token_program: Program<'info, Token2022>,
  pub system_program: Program<'info, System>,
  pub associated_token_program: Program<'info, AssociatedToken>,
}


#[event]
pub struct TokenMinted {
    pub mint: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub id: String,
}