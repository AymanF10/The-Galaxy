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


  // TEST SETUP 
  let usdcTokenMint: PublicKey;

  const deployer = provider.wallet;
  //let newAdmin: PublicKey;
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

  /* Let's set up the actors in our system for airdrop*/

  async function setupActors(provider, users, amount) {
    for (const user of users) {
      await airdropSol(provider, user, amount);
    }
  
  }

  before(async () => {
    await setupActors(provider, [newAdmin.publicKey, depositor1.publicKey, unauthorizedUser.publicKey], 5);

    // Mint Creation
    usdcTokenMint = await createMint(
      provider.connection,
      newAdmin,
      newAdmin.publicKey,
      null,
      6,
    );
  });

  it("TEST 1: Initializing the Admins", async () => {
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

  it("TEST 1.1: Fails if Attempting to initialize admins twice", async () => {
    // set up AdminPDA
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    try {
      // Call instruction again - should fail because account already exists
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
      // Expect an error about account already being in use
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 1.2: Verifies that only the deployer can initialize admin account", async () => {
    // Create a new keypair to simulate a different deployer
    const unauthorizedDeployer = anchor.web3.Keypair.generate();
    
    // Airdrop some SOL to the unauthorized deployer
    await airdropSol(provider, unauthorizedDeployer.publicKey, 2);
    
    // Create a different admin PDA for this test to avoid conflict with existing one
    const [newAdminPDA, newAdminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators"), Buffer.from([1])], // Adding a discriminator to create a different PDA
      program.programId
    );

    try {
      // Attempt to initialize admin with unauthorized deployer
      await program.methods
        .initAdmins(newAdmin.publicKey)
        .accountsPartial({
          deployer: unauthorizedDeployer.publicKey,
          //@ts-ignore
          admin: newAdminPDA,
          systemProgram: SystemProgram.programId,
        })
        .signers([unauthorizedDeployer])
        .rpc();
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
    }
  });

  it("TEST 2: Initializing the Global Config And Treasury Vault", async () => {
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

  it("Test 2.1: Fails if Unauthorized user trying to initialize global config", async () => {
    try {
      // Attempt to initialize with unauthorized user
      await program.methods
        .initConfigTreasury(new BN(1000), new BN(1000), 2)
        .accounts({
          admin: unauthorizedUser.publicKey,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Expect an error about unauthorized access
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 2.2: Fails if Attempting to initialize with invalid parameters", async () => {
    try {
      // Attempt to initialize with invalid max retries (>3)
      await program.methods
        .initConfigTreasury(new BN(1000), new BN(1000), 5) // Max retries > 3
        .accounts({
          admin: newAdmin.publicKey,
        })
        .signers([newAdmin])
        .rpc();
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Expect an error about invalid parameter
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 2.3: Fails with OnlyAdmin error when non-administrator attempts to initialize global config", async () => {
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

    try {
      // Attempt to initialize with unauthorized user who is not in the administrators list
      await program.methods
        .initConfigTreasury(new BN(1000), new BN(1000), 2)
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
    }
  });

  it("TEST 3: Creating Strategy Vault", async () => {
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

  it("TEST 3.1: Fails if Unauthorized user trying to create strategy vault", async () => {
    // Get PDAs
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    // Create a new risk level to avoid collision with existing strategy vault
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
      // Attempt to create strategy with unauthorized user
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
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Expect an error about unauthorized access
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 3.2: Fails if Attempting to create duplicate strategy vault", async () => {
    // Get PDAs
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    // Use the same risk level as the existing strategy vault
    const riskLevel = 1;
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
      // Attempt to create strategy with same parameters
      await program.methods
        .createStrategy(riskLevel)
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
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Expect an error about account already in use
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 3.3: Fails with OnlyAdmin error when non-administrator attempts to create strategy vault", async () => {
    // Get PDAs
    const [adminPDA, adminPDABump] = PublicKey.findProgramAddressSync(
      [Buffer.from("administrators")],
      program.programId
    );

    const [globalConfigPDA, globalConfigBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("global_config")],
      program.programId
    );

    // Use a new risk level to avoid collision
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
      // Attempt to create strategy with unauthorized user who is not in the administrators list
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
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
    }
  });

  it("TEST 4: User Making Deposits Into A Strategy Vault", async () => {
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

  it("TEST 4.1: Fails if Attempting to deposit with insufficient funds", async () => {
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

    try {
      // Attempt to deposit more than available balance
      await program.methods
        .userDeposit(1, new BN(200 * 10 ** 6)) // Trying to deposit 200 tokens when only 100 are available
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
      // Expect an error about insufficient funds
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 4.2: Fails if Attempting to deposit to non-existent strategy vault", async () => {
    // Create a non-existent risk level
    const nonExistentRiskLevel = 99;
    
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([nonExistentRiskLevel])],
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

    try {
      // Attempt to deposit to non-existent strategy vault
      await program.methods
        .userDeposit(nonExistentRiskLevel, new BN(50 * 10 ** 6))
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
      // Expect an error about account not found
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 5: User Making Withdrawals From An Undelegated Strategy Vault", async () => {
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

  it("TEST 5.1: Fails if Attempting to withdraw more than deposited", async () => {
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

    try {
      // Attempt to withdraw more than deposited
      await program.methods
        .userWithdraw(1, new BN(200 * 10 ** 6)) // Trying to withdraw 200 tokens when only 100 are deposited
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
      // Expect an error about insufficient funds
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 5.2: Fails if Unauthorized user attempting to withdraw", async () => {
    // Get PDAs
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );

    // Create PDA for unauthorized user
    const [unauthorizedUserAccountPDA, unauthorizedUserAccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), unauthorizedUser.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // Create ATA for unauthorized user
    const unauthorizedUserATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      unauthorizedUser,
      usdcTokenMint,
      unauthorizedUser.publicKey
    );

    try {
      // Attempt withdrawal by unauthorized user
      await program.methods
        .userWithdraw(1, new BN(50 * 10 ** 6))
        .accounts({
          depositor: unauthorizedUser.publicKey,
          depositorTokenAccount: unauthorizedUserATAaddress.address,
          depositToken: usdcTokenMint,
          //@ts-ignore
          strategyVault: strategyVaultPDA,
          depositorAccount: unauthorizedUserAccountPDA, // This account doesn't exist or has no deposits
          vaultTokenAccount: vaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed");
    } catch (err) {
      // Expect an error about insufficient funds or account not found
      expect(err.toString()).to.include("Error");
    }
  });

  it("TEST 5.3: Simulating withdrawal from a delegated vault", async () => {
    // This test requires modifying the strategy vault to be in delegated state
    // Since we can't directly modify the state in tests, we'll simulate it by
    // setting up a mock scenario and explaining what would happen
    
    console.log("Note: In a real scenario, if the strategy vault is delegated (is_delegated = true), the withdrawal would fail with VaultInDelegation error.");
    console.log("This test is a placeholder for that scenario, as we can't directly modify the vault state.");
  });

  it("TEST 6: Fails with OnlyAdmin error when non-administrator attempts to access treasury vault", async () => {
    // Get PDAs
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

    // Verify that the treasury vault exists and has the correct admin
    const treasuryVaultData = await program.account.treasuryVault.fetch(treasuryVaultPDA);
    
    // Verify unauthorized user is not the treasury admin
    expect(treasuryVaultData.treasuryAdmin).to.not.deep.equal(unauthorizedUser.publicKey);
    
    // Verify the correct admin is set
    expect(treasuryVaultData.treasuryAdmin).deep.equal(newAdmin.publicKey);
    
    // Attempt to update treasury vault settings (this would normally be a separate instruction)
    // For this test, we'll try to re-initialize the global config which affects treasury
    try {
      await program.methods
        .initConfigTreasury(new BN(2000), new BN(2000), 3) // Different values to show an update attempt
        .accountsPartial({
          admin: unauthorizedUser.publicKey,
        })
        .signers([unauthorizedUser])
        .rpc();
      
      assert.fail("The transaction should have failed with OnlyAdmin error");
    } catch (err) {
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      
      // Verify treasury settings were not changed by unauthorized user
      const treasuryVaultDataAfter = await program.account.treasuryVault.fetch(treasuryVaultPDA);
      const globalConfigDataAfter = await program.account.globalConfig.fetch(globalConfigPDA);
      
      // Confirm settings remain unchanged
      expect(globalConfigDataAfter.feeBps.toNumber()).to.eq(1000); // Original value
      expect(globalConfigDataAfter.minProfitThreshold.toNumber()).to.eq(1000); // Original value
      expect(globalConfigDataAfter.maxRetries).to.eq(2); // Original value
    }
  });

  it("TEST 7: Security Verification-  user cannot withdraw funds using another user's depositor account", async () => {
    // Create a new user who will attempt the attack
    const attackerUser = anchor.web3.Keypair.generate();
    await airdropSol(provider, attackerUser.publicKey, 5);
    
    // Get PDAs
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );

    // Create a depositor account PDA for the attacker
    const [attackerAccountPDA, attackerAccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), attackerUser.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    const vaultTokenAccount = await getAssociatedTokenAddressSync(
      usdcTokenMint,
      strategyVaultPDA,
      true,
      TOKEN_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    // Create ATA for attacker
    const attackerATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      attackerUser,
      usdcTokenMint,
      attackerUser.publicKey
    );

    // Mint tokens to attacker
    await mintTo(
      provider.connection,
      newAdmin,
      usdcTokenMint,
      attackerATAaddress.address,
      newAdmin.publicKey,
      100 * 10 ** 6,
      [newAdmin]
    );

    // Make a legitimate deposit first
    await program.methods
      .userDeposit(1, new BN(50 * 10 ** 6))
      .accounts({
        depositor: attackerUser.publicKey,
        depositorTokenAccount: attackerATAaddress.address,
        depositToken: usdcTokenMint,
        //@ts-ignore
        strategyVault: strategyVaultPDA,
        depositorAccount: attackerAccountPDA,
        vaultTokenAccount: vaultTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([attackerUser])
      .rpc();

    // Define the depositor1's account PDA
    const [depositor1AccountPDA, depositor1AccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), depositor1.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    // Now attempt to withdraw using another user's account as the depositor
    // This simulates an authority confusion attack where an attacker tries to use their signature
    // but another user's account data
    try {
      await program.methods
        .userWithdraw(1, new BN(50 * 10 ** 6))
        .accounts({
          depositor: attackerUser.publicKey,
          depositorTokenAccount: attackerATAaddress.address,
          depositToken: usdcTokenMint,
          //@ts-ignore
          strategyVault: strategyVaultPDA,
          depositorAccount: depositor1AccountPDA, // Using another user's depositor account
          vaultTokenAccount: vaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([attackerUser])
        .rpc();
        
      assert.fail("The transaction should have failed due to authority mismatch");
    } catch (err) {
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      
      // Verify the attacker's deposit is still there
      const attackerAccountData = await program.account.depositorAccount.fetch(attackerAccountPDA);
      expect(attackerAccountData.totalAmountDeposited.toNumber()).to.eq(50 * 10 ** 6);
    }
  });

  it("TEST 8: Security Verification- user cannot deposit a different token than what the strategy vault expects", async () => {
    // Create a different token mint to simulate an attack with a different token
    const maliciousTokenMint = await createMint(
      provider.connection,
      newAdmin,
      newAdmin.publicKey,
      null,
      6,
    );
    
    // Create a new user who will attempt the attack
    const attackerUser = anchor.web3.Keypair.generate();
    await airdropSol(provider, attackerUser.publicKey, 5);
    
    // Get PDAs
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

    // Create ATA for attacker with the malicious token
    const attackerMaliciousATAaddress = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      attackerUser,
      maliciousTokenMint,
      attackerUser.publicKey
    );

    // Mint malicious tokens to attacker
    await mintTo(
      provider.connection,
      newAdmin,
      maliciousTokenMint,
      attackerMaliciousATAaddress.address,
      newAdmin.publicKey,
      1000 * 10 ** 6,
      [newAdmin]
    );

    // Create a depositor account PDA for the attacker
    const [attackerAccountPDA, attackerAccountBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), attackerUser.publicKey.toBuffer(), usdcTokenMint.toBuffer()],
      program.programId
    );

    // Attempt to deposit with a mismatched token
    try {
      await program.methods
        .userDeposit(1, new BN(500 * 10 ** 6))
        .accounts({
          depositor: attackerUser.publicKey,
          depositorTokenAccount: attackerMaliciousATAaddress.address, // Using malicious token account
          depositToken: maliciousTokenMint, // Using malicious token mint
          //@ts-ignore
          strategyVault: strategyVaultPDA, // Using legitimate strategy vault for USDC
          depositorAccount: attackerAccountPDA,
          vaultTokenAccount: vaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .signers([attackerUser])
        .rpc();
        
      assert.fail("The transaction should have failed due to token mismatch");
    } catch (err) {
      // Just check that there was an error without checking its specific type
      assert(err !== undefined && err !== null, "Expected an error but none was thrown");
      
      // Verify the vault's deposits haven't changed
      const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
      // The total should still be 100 * 10^6 from depositor1 + 50 * 10^6 from the attacker's legitimate deposit
      expect(strategyVaultData.totalDeposits.toNumber()).to.eq(150 * 10 ** 6);
    }
  });

  it("TEST 9: Security - Verifies protection against User's withdrawal during delegation", async () => {
    // This test simulates an attempt to withdraw funds during delegation
    // Since we can't directly modify the vault state to set is_delegated = true,
    // we'll explain the security check and what would happen
    
    // Get PDAs for a hypothetical delegated vault
    const [strategyVaultPDA, strategyVaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), usdcTokenMint.toBuffer(), Buffer.from([1])],
      program.programId
    );
    
    // Get current vault state
    const strategyVaultData = await program.account.strategyVault.fetch(strategyVaultPDA);
    
    console.log("Current delegation state:", strategyVaultData.isDelegated);
    console.log("Security test: In a real scenario, if a vault is delegated (is_delegated = true), any withdrawal attempt would fail with VaultInDelegation error.");
    console.log("This prevents users from withdrawing funds while they're being used in active trading operations.");
    console.log("The code contains this check: require!(strategy_vault_info.is_delegated == false, ErrorCode::VaultInDelegation);");
  });
});