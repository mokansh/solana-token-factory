use anchor_lang::{accounts::signer, prelude::*};

use anchor_spl::{associated_token::AssociatedToken, mint, token_2022::{MintTo, Token2022, mint_to}, token_interface::{Mint, TokenAccount}};

pub fn _mint2(ctx: Context<MintContext>, amount: u64) -> Result<()> {

  if amount == 0 {
    panic! ("Invalid Amount");
  }

  let authority = &ctx.accounts.authority;
  let mint = &ctx.accounts.mint;
  let token_program = &ctx.accounts.token_program;
  let recipient_ata = &ctx.accounts.recipient_ata;

  // let mint_authority = &ctx.accounts.mintAuthority;

  // let bump = ctx.bumps.mintAuthority;
  // let signer_seeds:&[&[&[u8]]] = &[&[b"mint-authority", authority.key().as_ref(), &[bump]]];

  let mint_ctx = CpiContext::new(
    token_program.to_account_info(),
    MintTo {
      mint: mint.to_account_info(),
      to: recipient_ata.to_account_info(),
      authority: authority.to_account_info()
    }
  );
  // .with_signer(signer_seeds);

  mint_to(mint_ctx, amount)?;

  Ok(())
}

#[derive(Accounts)]
pub struct MintContext<'info> {

  #[account(mut)]
  pub authority: Signer<'info>,

  #[account(
    mut,
    mint::authority = authority,
    mint::token_program = token_program,
  )]
  pub mint: InterfaceAccount<'info, Mint>,

  // #[account(
  //   init,
  //   seeds = [b"mint-authority", authority.key().as_ref()],
  //   bump,
  //   space = 72,
  //   payer = authority
  // )]
  // pub mintAuthority: Account<'info, WhiteList>,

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

  pub token_program: Program<'info, Token2022>,
  pub system_program: Program<'info, System>,
  pub associated_token_program: Program<'info, AssociatedToken>,
}

// #[account]
// pub struct WhiteList {
//     pub authority: Pubkey,
//     pub white_list: Vec<Pubkey>,
// }