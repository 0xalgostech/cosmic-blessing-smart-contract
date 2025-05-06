import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CapybaraContract } from "../target/types/capybara_contract";
import IDL from "../target/idl/capybara_contract.json";
import { Connection, PublicKey } from "@solana/web3.js";
import { PROGRAM_ID as BUBBLEGUM_PROGRAM_ID } from '@metaplex-foundation/mpl-bubblegum';
import { MPL_CORE_PROGRAM_ID } from "@metaplex-foundation/mpl-core";
import { signTransaction } from "@metaplex-foundation/umi";
import { bs58 } from "@coral-xyz/anchor/dist/cjs/utils/bytes";
import { getAsset, getAssetProof } from "./readApi";
import { decode, mapProof } from "./utils";
import { SPL_ACCOUNT_COMPRESSION_PROGRAM_ID, SPL_NOOP_PROGRAM_ID } from "@solana/spl-account-compression";
describe("capybara_contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());
  const connection = anchor.AnchorProvider.env().connection
  const userWallet = anchor.web3.Keypair.fromSecretKey(bs58.decode("AodQj8WHqjvJ5xKPMGF3PYaRosFfexnRP7pWY9PWwv6aR1PReup79nuLzvarLgB9vwS2HMaujRNo6ENax24rpoo"));
  const wallet = new anchor.Wallet(userWallet)
  const provider = new anchor.AnchorProvider(connection, wallet, {commitment: "confirmed"});
  const program = new Program(IDL as CapybaraContract, provider);
  // const creatorWallet = anchor.Wallet.local();
  const nftMint = anchor.web3.Keypair.generate();
  const [globalAccount] = PublicKey.findProgramAddressSync(
    [Buffer.from("global-account")],
    program.programId
  );
 
  // console.log("initializerAccount", creatorWallet.publicKey.toBase58());
  console.log("globalAccount", globalAccount.toBase58());
  console.log("nftMint", nftMint.publicKey.toBase58());
  console.log("userWallet", userWallet.publicKey.toBase58());
  console.log("programid", program.programId.toBase58());
  
  const assetId = "FA8eDRLfDJbsDUJN97MCJiNqjv1Bh29EE1dEW7UAtB73"
  const treeAddress = new PublicKey("6r2tL36z4VHsDdpYGucodahBSdjF3Dmdtc59RrhmkPfR")
  it("Create nft", async () => {
    const asset = await getAsset(assetId);
    const blessingCollectionPubkey = (await program.account.globalAccount.fetch(globalAccount)).collectionBlessing;
    console.log("collection", blessingCollectionPubkey.toBase58());

    const proof = await getAssetProof(assetId);
    const proofPathAsAccounts = mapProof(proof);
    const root = decode(proof.root);
    const dataHash = decode(asset.compression.data_hash);
    const creatorHash = decode(asset.compression.creator_hash);
    const nonce = new anchor.BN(asset.compression.leaf_id);
    const index = asset.compression.leaf_id;
  const MPL_BUBBLEGUM_PROGRAM_ID_KEY = new anchor.web3.PublicKey(BUBBLEGUM_PROGRAM_ID);
  const [treeAuthority, _bump2] = anchor.web3.PublicKey.findProgramAddressSync([treeAddress.toBuffer()], MPL_BUBBLEGUM_PROGRAM_ID_KEY);
    // Add your test here.
    let tx = await program.methods
      .mintBlessingNft({
        name: "Blessing %20",
        uri: "https://info.cosmiccapybaras.com/json/24.json",
        multiplier: new anchor.BN("20")
      }, {
        root: root,
        dataHash: dataHash,
        creatorHash: creatorHash,
        nonce: nonce,
        index: index
      })
      .accountsPartial({
        globalAccount: globalAccount,
        blessingCollection: blessingCollectionPubkey,
        nftMint: nftMint.publicKey,
        payer: userWallet.publicKey,
        mplCoreProgram: MPL_CORE_PROGRAM_ID,
        treeAuthority: treeAuthority,
        merkleTree: treeAddress,
        logWrapper: SPL_NOOP_PROGRAM_ID,
        compressionProgram: SPL_ACCOUNT_COMPRESSION_PROGRAM_ID,
        bubblegumProgram: BUBBLEGUM_PROGRAM_ID,
      })
      .remainingAccounts(proofPathAsAccounts)
      .signers([userWallet, nftMint])
      .transaction();
    const latestBlockhash = await connection.getLatestBlockhash();
    tx.recentBlockhash = latestBlockhash.blockhash;
    tx.feePayer = userWallet.publicKey;
    tx.sign(userWallet, nftMint);
    console.log("tx", tx)
    // tx = await wallet.signTransaction(tx);
    const txHash = await connection.sendRawTransaction(tx.serialize());
    console.log("Your transaction signature", txHash);
  });
});

function numberToUint8Array(value: number) {
  // Create an 8-byte ArrayBuffer
  const buffer = new ArrayBuffer(8);

  // Create a DataView for the buffer
  const view = new DataView(buffer);

  // Set the number as a 64-bit unsigned integer (BigInt)
  view.setBigUint64(0, BigInt(value), false); // true for little-endian

  // Convert the buffer to a Uint8Array
  return new Uint8Array(buffer);
}