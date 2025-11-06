import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaRwa } from "../target/types/solana_rwa";
import { TransferHook } from "../target/types/transfer_hook";
import { PublicKey, Connection } from "@solana/web3.js";
import { Keypair, SystemProgram, sendAndConfirmTransaction, Transaction } from '@solana/web3.js';
import bs58 from 'bs58';

import {
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  getAccount,
  getMint,
  getTransferFeeConfig,
  getTransferFeeAmount,
  createTransferCheckedWithTransferHookInstruction
} from "@solana/spl-token";
import { min } from "bn.js";
import { token } from "@coral-xyz/anchor/dist/cjs/utils";

describe("solana-rwa", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const connection = provider.connection as unknown as Connection;

  const programRWA = anchor.workspace.solanaRwa as Program<SolanaRwa>;
  const hookProgram = anchor.workspace.TransferHook as Program<TransferHook>;

  console.log("RWA Program ID:", programRWA.programId.toString());
  console.log("Hook Program ID:", hookProgram.programId.toString());

  const TOKEN_METADATA_PROGRAM_ID = new anchor.web3.PublicKey(
    "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
  )

  const mint = anchor.web3.Keypair.generate();

  const pvtKey = "3M2Bsm2nWjWJ3taTb36LjZTaxKwTNEfNqj4Zvwjb42475g4dmeyE8RF48igiHfop3AeYGPhtbb3CVmh8sFh4SbXT"
  const recipient2 = Keypair.fromSecretKey(bs58.decode(pvtKey));

  const signer = provider.wallet as anchor.Wallet;

  console.log("Signer Address:", signer.publicKey.toString());

  const recipient = anchor.web3.Keypair.generate();

  let name = "IOCL";
  let symbol = "IOCL";
  let uri = "https://api.npoint.io/2d4864fffa9825d11fc4";
  let decimals = 18;
  let id = "one";


  console.log("Mint Address:", mint.publicKey.toString());
  console.log("Recipient2 Address:", recipient2.publicKey.toString());

  it.skip("Create new Account", async () => {
    const rwa = anchor.web3.Keypair.generate();

    console.log("RWA Address:", rwa);
    console.log("RWA PublicKey:", rwa.publicKey.toString());
    const hook = anchor.web3.Keypair.generate();

    console.log("Hook Address:", hook);
    console.log("Hook PublicKey:", hook.publicKey.toString());

  })


  it("Is initialized!", async () => {

    // programRWA.addEventListener("mintInitialized", (event, slot) => {
    //   console.log("MintInitialized event:", event);
    // })

    const [metadataPDA, bump] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("metadata"), TOKEN_METADATA_PROGRAM_ID.toBuffer(), mint.publicKey.toBuffer()],
        TOKEN_METADATA_PROGRAM_ID
    )

     const [mintAuth, bump2] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("mint-authority"), mint.publicKey.toBuffer()],
        programRWA.programId
    )

    // Add your test here.
    const tx = await programRWA.methods.initialize(name, symbol, uri, decimals, id).accounts({
      mint: mint.publicKey,
      signer: signer.publicKey,
      transferHook: hookProgram.programId,
      metaData: metadataPDA,
      mintAuthority: mintAuth,
    }).signers([signer.payer, mint])
    .rpc();
    
    // Fetch the transaction details
    const txDetails = await connection.getTransaction(tx, {
      commitment: "confirmed",
    });
    console.log("Token Account initialized tx:", tx);

  });

  it('Initialize white list PDA for mint', async () => {
  

    // const destinationTokenAccount = getAta(mint.publicKey, recipient.publicKey);

    const addAccountToWhiteListInstruction = await programRWA.methods
      .initializeWhitelist(id)
      .accounts({
        payer: signer.publicKey,
      })
      .instruction();

    const transaction = new Transaction().add(addAccountToWhiteListInstruction);

    const txSig = await sendAndConfirmTransaction(connection, transaction, [signer.payer], { skipPreflight: false, commitment: 'confirmed' });
    console.log('Initialize White List PDA tx:', txSig);
  });

   it('Add account to white list for mint', async () => {

    const destinationTokenAccount = getAta(mint.publicKey, signer.publicKey);

    const addAccountToWhiteListInstruction = await programRWA.methods
      .addToWhitelist(id)
      .accounts({
        newAccount: destinationTokenAccount
      })
      .instruction();

    const transaction = new Transaction().add(addAccountToWhiteListInstruction);

    const txSig = await sendAndConfirmTransaction(connection, transaction, [signer.payer], { skipPreflight: false, commitment: 'confirmed' });
    console.log('White Listed tx:', txSig);
  });

  it("should mint tokens to recipient", async () => {

    const mintAmount = BigInt(100000000000);

    const new_mint = new PublicKey("8RJfhgPUTyzakqp9ZoYV48EWSUdPnf2TUt37gPdEAWeJ")

    const tx = await programRWA.methods
      .mint(new anchor.BN(mintAmount), id)
      .accounts({
        authority: signer.publicKey,
        mint: new_mint,
        recipient: signer.publicKey,
      })
      .signers([signer.payer])
      .rpc();
    console.log("Mint token tx:", tx);

    await connection.confirmTransaction(tx, "confirmed");

  });

   // Account to store extra accounts required by the transfer hook instruction
  it('Create ExtraAccountMetaList Account', async () => {
    const initializeExtraAccountMetaListInstruction = await hookProgram.methods
      .initializeExtraAccountMetaList()
      .accounts({
        mint: mint.publicKey,
      })
      .instruction();

    const transaction = new Transaction().add(initializeExtraAccountMetaListInstruction);

    const txSig = await sendAndConfirmTransaction(provider.connection, transaction, [signer.payer], { skipPreflight: false, commitment: 'confirmed' });

    console.log('ExtraMetalist Account initialize tx:', txSig);
  });

  it('Add account to white list', async () => {

    const destinationTokenAccount = getAta(mint.publicKey, recipient.publicKey);

    const addAccountToWhiteListInstruction = await hookProgram.methods
      .addToWhitelist()
      .accounts({
        newAccount: destinationTokenAccount
      })
      .instruction();

    const transaction = new Transaction().add(addAccountToWhiteListInstruction);

    const txSig = await sendAndConfirmTransaction(connection, transaction, [signer.payer], { skipPreflight: false, commitment: 'confirmed' });
    console.log('White Listed tx:', txSig);
  });


  it("should transfer tokens to recipient", async () => {

    const senderAta = getAta(mint.publicKey, signer.publicKey);
    const recipientAta = getAta(mint.publicKey, recipient.publicKey);

    const [extraAccountList,] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("extra-account-metas"), mint.publicKey.toBuffer()],
        hookProgram.programId
    )

    const [whitelist,] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("white_list")],
        hookProgram.programId
    )

    // console.log("senderAta:", senderAta.toString());
    // console.log("recipientAta:", recipientAta.toString());

    const transferAmount = BigInt(5000000000);

    const tx = await programRWA.methods
                              .transfer(new anchor.BN(transferAmount), decimals)
                              .accounts({
                                extraAccountMetaList: extraAccountList,
                                sender: signer.publicKey,
                                mint: mint.publicKey,
                                recipient: recipient.publicKey,
                                senderAta: senderAta,
                                recipientAta: recipientAta,
                                transferHookProgram: hookProgram.programId,
                                extraAccount : whitelist,
                                tokenProgram: TOKEN_2022_PROGRAM_ID,
                              })
                              .signers([signer.payer])
                              .rpc();

    await connection.confirmTransaction(tx, "confirmed");

    console.log("Transfer token tx:", tx);

  });


});

function getAta(mint: PublicKey, owner: PublicKey) {
  return getAssociatedTokenAddressSync(
    mint,
    owner,
    false,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );
}

async function transferSOL(connection, from: anchor.web3.Keypair, to: anchor.web3.PublicKey, amount: number) {

      const transferInstruction = SystemProgram.transfer({
      fromPubkey: from.publicKey,
      toPubkey: to,
      lamports: amount, // Convert transferAmount to lamports
    });

    // Add the transfer instruction to a new transaction
    const tx = new Transaction().add(transferInstruction);

    // Send the transaction to the network
    const transactionSignature = await sendAndConfirmTransaction(
      connection,
      tx,
      [from] // signer
    );

    console.log("Your transaction signature", transactionSignature);
}