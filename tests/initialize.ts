import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapybaraContract } from "../target/types/capybara_contract";
import IDL from "../target/idl/capybara_contract.json";
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";

describe("capybara_contract", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const connection = provider.connection;

  const program = anchor.workspace
    .CapybaraContract as Program<CapybaraContract>;

  const creatorWallet = provider.wallet;
  const [globalAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("global-account")],
    program.programId
  );
  console.log("initializerAccount", creatorWallet.publicKey.toBase58());
  console.log("globalAccount", globalAccount.toBase58());
  console.log("programid", program.programId.toBase58());
  console.log("creatorWallet", creatorWallet.publicKey.toBase58());
  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods
      .initialize({
        proPassCollection: new PublicKey("FqQ8pJYSVuYDqZY2rvMyNnQoQpyrdtPdoW9nAQ1gCyHf"),
        blessingRoyaltiesAddress: new PublicKey("95nNqvZYEZ4b5yc8uTZy79xnyPAV8NPiyRrkRnSxvh3r"),
        proPassMerkleTree: new PublicKey("6r2tL36z4VHsDdpYGucodahBSdjF3Dmdtc59RrhmkPfR"),
      })
      .accountsPartial({
        globalAccount: globalAccount,
        signer: creatorWallet.publicKey,
      })
      .rpc();
    // const latestBlockhash = await connection.getLatestBlockhash();
    // tx.recentBlockhash = latestBlockhash.blockhash;
    // tx.feePayer = creatorWallet.publicKey;
    // tx.sign(creatorWallet);
    // const txHash = await provider.sendAndConfirm(tx);
    console.log("Your transaction signature", tx);
  });
});
