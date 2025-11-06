use anchor_lang::{prelude::*, system_program::{CreateAccount, create_account}};

use anchor_spl::{token_2022::{initialize_mint2, spl_token_2022::{extension::ExtensionType, pod::PodMint}, InitializeMint2, Token2022}, token_interface::{ TransferHookInitialize, transfer_hook_initialize}};

use mpl_token_metadata::{instructions::{CreateV1Cpi, CreateV1CpiAccounts, CreateV1InstructionArgs}, types::{TokenStandard, PrintSupply}, ID as MetadataID};


pub fn _initialize(ctx: Context<InitializeMint>, name: String, symbol: String, uri: String, decimals: u8, id: String) -> Result<()> {

  let signer = &ctx.accounts.signer;
  let mint = &ctx.accounts.mint;
  let token_program = &ctx.accounts.token_program;
  let system_program = &ctx.accounts.system_program;
  let transfer_hook_program = &ctx.accounts.transfer_hook;

  let metadata_program = &ctx.accounts.token_metadata_program.to_account_info();

  let mint_authority = &ctx.accounts.mint_authority;

  let extension = [
    ExtensionType:: TransferHook
  ];

  let space = ExtensionType::try_calculate_account_len::<PodMint>(&extension)?;
  let lamports = Rent::get()?.minimum_balance(space);

  let create_context = CpiContext::new(
    system_program.to_account_info(),
    CreateAccount {
      from: signer.to_account_info(),
      to: mint.to_account_info(),
    }
  );

  create_account(create_context, lamports, space as u64, &token_program.key())?;

  let transfer_hook_context = CpiContext::new(
    token_program.to_account_info(),
    TransferHookInitialize {
      token_program_id: token_program.to_account_info(),
      mint: mint.to_account_info(),
    }
  );

  transfer_hook_initialize(
    transfer_hook_context,
    Some(signer.key()),
    Some(transfer_hook_program.key()),
  )?;

  let initialize_mint_ctx = CpiContext::new(
    token_program.to_account_info(), 
    InitializeMint2 {
      mint: mint.to_account_info()
    }
  );

  initialize_mint2(
    initialize_mint_ctx,
    decimals,
    &mint_authority.key(),
    None,

  )?;

  let bump = ctx.bumps.mint_authority;
  let mint_binding = ctx.accounts.mint.key();
  let signer_seeds:&[&[&[u8]]] = &[&[b"mint-authority",mint_binding.as_ref(), &[bump]]];
  
  let binding = token_program.to_account_info();

  let accounts = CreateV1CpiAccounts {
            metadata: &ctx.accounts.meta_data.to_account_info(),
            master_edition: None,
            mint: (&ctx.accounts.mint.to_account_info(), true),
            authority: &ctx.accounts.mint_authority.to_account_info(),
            payer: &ctx.accounts.signer.to_account_info(),
            update_authority: (&ctx.accounts.mint_authority.to_account_info(), true),
            system_program: &ctx.accounts.system_program.to_account_info(),
            sysvar_instructions: &ctx.accounts.sysvar_account.to_account_info(),
            spl_token_program: Some(&binding),
  };

  let args = CreateV1InstructionArgs {
            name: name,
            symbol: symbol,
            uri: uri,
            seller_fee_basis_points: 10,
            creators: None,
            primary_sale_happened: false,
            is_mutable: true,
            token_standard: (TokenStandard::Fungible),
            collection: None,
            rule_set: None,
            uses: None,
            decimals: Some(decimals),
            collection_details: None,
            print_supply: Some(PrintSupply::Unlimited),
  };
  
  CreateV1Cpi::new(metadata_program, accounts, args).invoke_signed(signer_seeds)?;

  emit!(MintInitialized {
      mint: mint.key(),
      mint_authority: mint_authority.key(),
      id: id,
  });

  Ok(())

}

#[derive(Accounts)]
pub struct InitializeMint<'info> {

  /// CHECK: metadata
  #[account(
          mut,
          seeds = [b"metadata", MetadataID.as_ref(), mint.key().as_ref()],
          bump,
          seeds::program = MetadataID
  )]
  pub meta_data: AccountInfo<'info>,

  #[account(mut)]
  signer: Signer<'info>,
  
  #[account(mut)]
  mint: Signer<'info>,

  /// CHECK: transfer hook program
  transfer_hook: AccountInfo<'info>,

  /// CHECK: Mint Authority PDA
  #[account(
    init,
    seeds = [b"mint-authority", mint.key().as_ref()],
    bump,
    space = 72,
    payer = signer
  )]
  pub mint_authority: AccountInfo<'info>,

  token_program: Program<'info, Token2022>,
  system_program: Program<'info, System>,

  pub token_metadata_program: Program<'info, TokenMetaData>,


  /// CHECK: sysvar account
  #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
  pub sysvar_account: UncheckedAccount<'info>,
}

#[derive(Clone)]
pub struct TokenMetaData;
impl anchor_lang::Id for TokenMetaData {
    fn id() -> Pubkey {
        MetadataID
    }
}

#[event]
pub struct MintInitialized {
    pub mint: Pubkey,
    pub mint_authority: Pubkey,
    pub id: String,
}