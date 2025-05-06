import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapybaraContract } from "../target/types/capybara_contract";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import { MPL_CORE_PROGRAM_ID } from "@metaplex-foundation/mpl-core";
import { signTransaction } from "@metaplex-foundation/umi";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
describe("capybara_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.AnchorProvider.env();
  const connection = new Connection(
    "https://mainnet.helius-rpc.com/?api-key=d230a983-edae-4341-b9bf-c01528678f46"
  );
  const program = anchor.workspace
    .CapybaraContract as Program<CapybaraContract>;
  const creatorWallet = anchor.Wallet.local();
  const capyTokenMint = new PublicKey(
    "GgE14zkUVi1qeqoEQWZRL6MYf8oqDzfD2c7dgDzagef3"
  );
  const [globalAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("global-account")],
    program.programId
  );
  const [vaultTokenAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("token-vault")],
    program.programId
  );
  const collection = Keypair.generate();
  console.log("initializerAccount", creatorWallet.publicKey.toBase58());
  console.log("globalAccount", globalAccount.toBase58());
  console.log("programid", program.programId.toBase58());
  console.log("collection", collection.publicKey.toBase58());
  it("Create collection", async () => {
    // Add your test here.
    let tx = await program.methods
      .createCollectionBlessing({
        name: "Capybara Blessing Collection",
        uri: "https://ipfs.io/ipfs/QmRZsJuoKAoJGnvWbkZ1HxWmb3qUhw1weJgaKiMra2Msty",
      })
      .accountsPartial({
        globalAccount: globalAccount,
        collection: collection.publicKey,
        signer: creatorWallet.publicKey,
        updateAuthority: creatorWallet.publicKey,
        mplCoreProgram: MPL_CORE_PROGRAM_ID,
      })
      .signers([collection, creatorWallet.payer])
      .rpc();
    // const latestBlockhash = await connection.getLatestBlockhash();
    // tx.recentBlockhash = latestBlockhash.blockhash;
    // tx.feePayer = creatorWallet.publicKey;
    // tx.sign(collection);
    // tx = await creatorWallet.signTransaction(tx);
    // const txHash = await connection.sendRawTransaction(tx.serialize());
    console.log("Your transaction signature", tx);
  });
});
