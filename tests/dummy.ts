import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { Dummy } from "../target/types/dummy";
import { Connection, Keypair, PublicKey, LAMPORTS_PER_SOL, Transaction, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAssociatedTokenAddressSync,
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAccount,
} from "@solana/spl-token";
import { expect, assert } from "chai";
import { publicKey } from "@coral-xyz/anchor/dist/cjs/utils";

describe("Intra-Pool Arbitrage Platform", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  

  const program = anchor.workspace.dummy as Program<Dummy>;


  // ----------------       TEST SETUP       ------------------
  let usdcTokenMint: PublicKey;

  const deployer = provider.wallet;
  //let newAdmin: PublicKey;
  const newAdmin = anchor.web3.Keypair.generate();
  const depositor1 = anchor.web3.Keypair.generate();


  async function airdropSol(provider, publicKey, amountSol) {
    const airdropSig = await provider.connection.requestAirdrop(
      publicKey,
      amountSol * anchor.web3.LAMPORTS_PER_SOL
    );

    await provider.connection.confirmTransaction(airdropSig);
  }

  /* Let's set up the actors in our system for airdrop*/

  async function setupActors(provider, users, amount) {
    for (const user of users) {
      await airdropSol(provider, user, amount);
    }
  
  }

  before(async () => {
    await setupActors(provider, [newAdmin.publicKey, depositor1.publicKey], 5);

    // Mint Creation
    usdcTokenMint = await createMint(
      provider.connection,
      newAdmin,
      newAdmin.publicKey,
      null,
      6,
    );
  });

  it("TEST 1 ::::::: Admins Initialization Test!", async () => {
    // set up AdminPDA
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    // Call instruction
    await program.methods
      .initAdmins(newAdmin.publicKey)
      .accounts({
        //@ts-ignore
        admin: adminPDA
      })
      .signers([])
      .rpc();
    
    // Get Account State, and Make Relevant Assertions
      const AdminData = await program.account.administrator.fetch(adminPDA);
      expect(AdminData.administrators.map(pk => pk.toBase58())).to.include(newAdmin.publicKey.toBase58());
  });

  it("TEST 2 ::::::: Global Config And Treasury Vault Initialization Test", async () => {
    // Get The PDAs
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const [globalConfigPDA, globalConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );

    const [treasuryVaultPDA, treasuryVaulBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury_vault")],
      program.programId
    );

    // Call instruction
    await program.methods
      .initConfigTreasury(new BN(1000), new BN(1000), 2)
      .accounts({
        admin: newAdmin.publicKey,
      })
      .signers([newAdmin])
      .rpc();

    // Get The Account Data, and Make Assertions
    const globalConfigData = await program.account.globalConfig.fetch(globalConfigPDA);
    const treasuryVaultData = await program.account.treasuryVault.fetch(treasuryVaultPDA);

    expect(globalConfigData.admin).deep.equal(newAdmin.publicKey);
    expect(globalConfigData.feeBps.toNumber()).to.eq(1000);
    expect(globalConfigData.maxRetries).to.eq(2);
    expect(globalConfigData.minProfitThreshold.toNumber()).to.eq(1000);

    expect(treasuryVaultData.lastDistributionTime.toNumber()).to.eq(0);
    expect(treasuryVaultData.totalProfitsDistributed.toNumber()).to.eq(0);
    expect(treasuryVaultData.totalProfitsSecured.toNumber()).to.eq(0);
    expect(treasuryVaultData.treasuryAdmin).deep.equal(newAdmin.publicKey);
  })

  it("TEST 3 ::::::: Creating Strategy Vault Testing", async () => {
    // Get PDAs
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const [globalConfigPDA, globalConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );

    

    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // Call instruction
    await program.methods
      .createStrategy(1)
      .accountsPartial({
        admin: newAdmin.publicKey,
        //@ts-ignore
        admins: adminPDA,
        depositTokenMint: usdcTokenMint,
        // @ts-ignore
        strategyVault: strategyVaultPDA,
        vaultTokenAccount: vaultTokenAccount,
        
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([newAdmin])
      .rpc();

    // Get Account Data, And Make Assertions
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    expect(strategyVaultData.isActive).to.be.true;
    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(0);
    expect(strategyVaultData.riskLevel).to.eq(1);
    expect(strategyVaultData.isDelegated).to.be.false;
    expect(strategyVaultData.depositTokenMint).deep.equal(usdcTokenMint);
  })

  it("TEST 4 ::::::: User Making Deposits Into A Strategy Vault", async () => {
    // Get PDAs
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );

    const [depositor1AccountPDA, depositorAccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), depositor1.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // create ATA for depositor 1
    const depositor1ATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      depositor1,
      usdcTokenMint,
      depositor1.publicKey
    );
    // Mint UsdcToken To Depositor1
    await mintTo(
      provider.connection,
      newAdmin,
      usdcTokenMint,
      depositor1ATAaddress.address,
      newAdmin.publicKey,
      500 * 10 ** 6,
      [newAdmin]
    );

    // Call instruction
    await program.methods
      .userDeposit(1, new BN(400 * 10 ** 6))
      .accounts({
        depositor: depositor1.publicKey,
        depositorTokenAccount: depositor1ATAaddress.address,
        depositToken: usdcTokenMint,
        //@ts-ignore
        strategyVault: strategyVaultPDA,
        depositorAccount: depositor1AccountPDA,
        vaultTokenAccount: vaultTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([depositor1])
      .rpc();

    // Get Account Data, And Make Some Assertions
    const depositor1AccountData = await program.account.depositorAccount.fetch(depositor1AccountPDA);
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    const depositor1AtaBalance = await getAccount(provider.connection, depositor1ATAaddress.address);

    expect(depositor1AccountData.depositor).deep.equal(depositor1.publicKey);
    expect(depositor1AccountData.totalAmountDeposited.toNumber()).to.eq(400 * 10 ** 6);

    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(400 * 10 ** 6);

    expect(Number(depositor1AtaBalance.amount)).to.eq(100 * 10 ** 6);
  })

  it("TEST 5 :::::::: User Making Withdrawals From An Undelegated Strategy Vault", async () => {
    // Get PDAs
    // Get PDAs
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );

    const [depositor1AccountPDA, depositorAccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), depositor1.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // create ATA for depositor 1
    const depositor1ATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      depositor1,
      usdcTokenMint,
      depositor1.publicKey
    );

    // Call instruction
     await program.methods
      .userWithdraw(1, new BN(300 * 10 ** 6))
      .accounts({
        depositor: depositor1.publicKey,
        depositorTokenAccount: depositor1ATAaddress.address,
        depositToken: usdcTokenMint,
        //@ts-ignore
        strategyVault: strategyVaultPDA,
        depositorAccount: depositor1AccountPDA,
        vaultTokenAccount: vaultTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([depositor1])
      .rpc();

    // Get Account Data, And Make Assertions
    const depositor1AccountData = await program.account.depositorAccount.fetch(depositor1AccountPDA);
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    const depositor1AtaBalance = await getAccount(provider.connection, depositor1ATAaddress.address);

    expect(depositor1AccountData.depositor).deep.equal(depositor1.publicKey);
    expect(depositor1AccountData.totalAmountDeposited.toNumber()).to.eq(100 * 10 ** 6);

    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(100 * 10 ** 6);

    expect(Number(depositor1AtaBalance.amount)).to.eq(400 * 10 ** 6);
  })
});
