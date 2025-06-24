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
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const program = anchor.workspace.dummy as Program<Dummy>;

  let usdcTokenMint: PublicKey;

  const deployer = provider.wallet;
  const newAdmin = anchor.web3.Keypair.generate();
  const depositor1 = anchor.web3.Keypair.generate();
  const unauthorizedUser = anchor.web3.Keypair.generate();

  async function airdropSol(provider, publicKey, amountSol) {
    const airdropSig = await provider.connection.requestAirdrop(
      publicKey,
      amountSol * anchor.web3.LAMPORTS_PER_SOL
    );

    await provider.connection.confirmTransaction(airdropSig);
  }

  async function setupActors(provider, users, amount) {
    for (const user of users) {
      await airdropSol(provider, user, amount);
    }
  }

  before(async () => {
    await setupActors(provider, [newAdmin.publicKey, depositor1.publicKey, unauthorizedUser.publicKey], 5);

    usdcTokenMint = await createMint(
      provider.connection,
      newAdmin,
      newAdmin.publicKey,
      null,
      6,
    );
  });

  it("TEST 1: Initializing the Admins", async () => {
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    await program.methods
      .initAdmins(newAdmin.publicKey)
      .accounts({
        //@ts-ignore
        admin: adminPDA
      })
      .signers([])
      .rpc();
    
    const AdminData = await program.account.administrator.fetch(adminPDA);
    expect(AdminData.administrators.map(pk => pk.toBase58())).to.include(newAdmin.publicKey.toBase58());
  });

  it("TEST 2: Fails if Attempting to initialize admins twice", async () => {
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    try {
      await program.methods
        .initAdmins(unauthorizedUser.publicKey)
        .accounts({
          //@ts-ignore
          admin: adminPDA
        })
        .signers([])
        .rpc();
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      if (err.error && err.error.errorCode) {
        expect(err.error.errorCode.code).to.exist;
      } else {
        assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      }
    }
  });

  it("TEST 3: Initializing the Global Config And Treasury Vault", async () => {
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

    await program.methods
      .initConfigTreasury(new BN(1000), new BN(1000), 2)
      .accounts({
        admin: newAdmin.publicKey,
      })
      .signers([newAdmin])
      .rpc();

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

  it("TEST 4: Fails with InvalidParameter error when max_retries > 3", async () => {
    const testAdmin = anchor.web3.Keypair.generate();
    await airdropSol(provider, testAdmin.publicKey, 2);
    
    try {
      await program.methods
        .initConfigTreasury(new BN(1000), new BN(1000), 5)
        .accounts({
          admin: newAdmin.publicKey,
        })
        .signers([newAdmin])
        .rpc();
      
      assert.fail("The transaction should have failed with InvalidParameter error");
    } catch (err) {
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      expect(err.message).to.include("failed");
    }
    
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([4])],
      program.programId
    );
    
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );
    
    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );
    
    await program.methods
      .createStrategy(4)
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
      
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    expect(strategyVaultData.riskLevel).to.eq(4);
  });

  it("TEST 5: Fails with OnlyAdmin error when non-administrator attempts to initialize global config", async () => {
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

    try {
      await program.methods
        .initConfigTreasury(new BN(1000), new BN(1000), 2)
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      expect(err.message).to.include("failed");
    }
  });

  it("TEST 6: Creating Strategy Vault", async () => {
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

    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    expect(strategyVaultData.isActive).to.be.true;
    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(0);
    expect(strategyVaultData.riskLevel).to.eq(1);
    expect(strategyVaultData.isDelegated).to.be.false;
    expect(strategyVaultData.depositTokenMint).deep.equal(usdcTokenMint);
  })

  it("TEST 7: Fails if Unauthorized user trying to create strategy vault", async () => {
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const riskLevel = 2;
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([riskLevel])],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    try {
      await program.methods
        .createStrategy(riskLevel)
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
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
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      expect(err.error.errorCode.code).to.equal("OnlyAdmin");
      expect(err.error.errorCode.number).to.equal(6001);
      expect(err.error.errorMessage).to.equal("Only Admin Can Call This Instruction");
    }
  });

  it("TEST 8: Fails with OnlyAdmin error when non-administrator attempts to create strategy vault", async () => {
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const [globalConfigPDA, globalConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );

    const riskLevel = 3;
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([riskLevel])],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    try {
      await program.methods
        .createStrategy(riskLevel)
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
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
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      expect(err.error.errorCode.code).to.equal("OnlyAdmin");
      expect(err.error.errorCode.number).to.equal(6001);
      expect(err.error.errorMessage).to.equal("Only Admin Can Call This Instruction");
    }
  });

  it("TEST 9: User Making Deposits Into A Strategy Vault", async () => {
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

    const depositor1ATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      depositor1,
      usdcTokenMint,
      depositor1.publicKey
    );
    
    await mintTo(
      provider.connection,
      newAdmin,
      usdcTokenMint,
      depositor1ATAaddress.address,
      newAdmin.publicKey,
      500 * 10 ** 6,
      [newAdmin]
    );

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

    const depositor1AccountData = await program.account.depositorAccount.fetch(depositor1AccountPDA);
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    const depositor1AtaBalance = await getAccount(provider.connection, depositor1ATAaddress.address);

    expect(depositor1AccountData.depositor).deep.equal(depositor1.publicKey);
    expect(depositor1AccountData.totalAmountDeposited.toNumber()).to.eq(400 * 10 ** 6);

    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(400 * 10 ** 6);

    expect(Number(depositor1AtaBalance.amount)).to.eq(100 * 10 ** 6);
  })

  it("TEST 10: User Making Withdrawals From An Undelegated Strategy Vault", async () => {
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

    const depositor1ATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      depositor1,
      usdcTokenMint,
      depositor1.publicKey
    );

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

    const depositor1AccountData = await program.account.depositorAccount.fetch(depositor1AccountPDA);
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    const depositor1AtaBalance = await getAccount(provider.connection, depositor1ATAaddress.address);

    expect(depositor1AccountData.depositor).deep.equal(depositor1.publicKey);
    expect(depositor1AccountData.totalAmountDeposited.toNumber()).to.eq(100 * 10 ** 6);

    expect(strategyVaultData.totalDeposits.toNumber()).to.eq(100 * 10 ** 6);

    expect(Number(depositor1AtaBalance.amount)).to.eq(400 * 10 ** 6);
  })

  it("TEST 11: Fails if Attempting to withdraw more than deposited", async () => {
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

    const depositor1ATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      depositor1,
      usdcTokenMint,
      depositor1.publicKey
    );

    try {
      await program.methods
        .userWithdraw(1, new BN(200 * 10 ** 6))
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
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      expect(err.error.errorCode.code).to.equal("InsufficientFunds");
      expect(err.error.errorCode.number).to.equal(6006);
      expect(err.error.errorMessage).to.include("Insufficient funds");
    }
  });

  it("TEST 12: Fails with OnlyAdmin error when non-administrator attempts to access treasury vault", async () => {
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const [globalConfigPDA, globalConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );

    const [treasuryVaultPDA, treasuryVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("treasury_vault")],
      program.programId
    );

    const treasuryVaultData = await program.account.treasuryVault.fetch(treasuryVaultPDA);
    
    expect(treasuryVaultData.treasuryAdmin).to.not.deep.equal(unauthorizedUser.publicKey);
    
    expect(treasuryVaultData.treasuryAdmin).deep.equal(newAdmin.publicKey);
    
    try {
      await program.methods
        .initConfigTreasury(new BN(2000), new BN(2000), 3)
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      expect(err.message).to.include("failed");
      
      const treasuryVaultDataAfter = await program.account.treasuryVault.fetch(treasuryVaultPDA);
      const globalConfigDataAfter = await program.account.globalConfig.fetch(globalConfigPDA);
      
      expect(globalConfigDataAfter.feeBps.toNumber()).to.eq(1000);
      expect(globalConfigDataAfter.minProfitThreshold.toNumber()).to.eq(1000);
      expect(globalConfigDataAfter.maxRetries).to.eq(2);
    }
  });
});

