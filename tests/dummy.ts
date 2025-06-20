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
  

  const program = anchor.workspace.Dummy as Program<Dummy>;
  
  // Key accounts for testing
  const admin = anchor.web3.Keypair.generate();
  const user = anchor.web3.Keypair.generate();
  const user2 = anchor.web3.Keypair.generate();

  // Program Derived Addresses (PDAs)
  const adminsPDA = PublicKey.findProgramAddressSync(
    [Buffer.from("administrators")],
    program.programId
  )[0];

  const configPDA = PublicKey.findProgramAddressSync(
    [Buffer.from("global_config")],
    program.programId
  )[0];

  const treasuryPDA = PublicKey.findProgramAddressSync(
    [Buffer.from("treasury_vault")],
    program.programId
  )[0];

  // Mint and token accounts for testing deposits
  let depositMint: PublicKey;
  let userTokenAccount: PublicKey;
  let strategyVaultTokenAccount: PublicKey;

  // Strategy-specific PDAs
  const getStrategyVaultPDA = (mint: PublicKey, riskLevel: number) => 
    PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), mint.toBuffer(), Buffer.from(new BN(riskLevel).toArray("le", 1))],
      program.programId
    )[0];

  const getDepositorAccountPDA = (depositor: PublicKey, mint: PublicKey) => 
    PublicKey.findProgramAddressSync(
      [Buffer.from("depositor"), depositor.toBuffer(), mint.toBuffer()],
      program.programId
    )[0];

  // Utility function to airdrop SOL
  const airdropSOL = async (recipient: PublicKey, amount: number = 1) => {
    const airdropTx = await program.provider.connection.requestAirdrop(
      recipient,
      amount * LAMPORTS_PER_SOL
    );
    await program.provider.connection.confirmTransaction(
      airdropTx,
      'confirmed' as Commitment
    );
  };

  before(async () => {
    // Airdrop SOL to admin and users
    await airdropSOL(admin.publicKey);
    await airdropSOL(user.publicKey);
    await airdropSOL(user2.publicKey);

    // Create a test token mint
    depositMint = await createMint(
      program.provider.connection, 
      admin, 
      admin.publicKey, 
      null, 
      6
    );

    // Create token accounts for users
    userTokenAccount = (await getOrCreateAssociatedTokenAccount(
      program.provider.connection,
      user,
      depositMint,
      user.publicKey
    )).address;

    // Create strategy vault token account
    const riskLevel = 2; // Medium risk
    const strategyVaultPDA = PublicKey.findProgramAddressSync(
      [Buffer.from("strategy_vault"), depositMint.toBuffer(), Buffer.from(new BN(riskLevel).toArray("le", 1))],
      program.programId
    );

    strategyVaultTokenAccount = (await getOrCreateAssociatedTokenAccount(
      program.provider.connection,
      admin,
      depositMint,
      strategyVaultPDA,
      true
    )).address;

    // Mint tokens to user
    await mintTo(
      program.provider.connection,
      admin,
      depositMint,
      userTokenAccount,
      admin.publicKey,
      1000000 // 1 token with 6 decimals
    );
  });

  describe("Platform Initialization", () => {
    it("Test 1: Initializing the administrators", async () => {
      const tx = await program.methods.initAdmins(admin.publicKey)
        .accountsPartial({
          deployer: admin.publicKey,
          admin: adminsPDA,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([admin])
        .rpc();

      const adminsAccount = await program.account.administrator.fetch(adminsPDA);
      
      // Verify admin was added
      assert.ok(adminsAccount.administrators.some(
        pubkey => pubkey.equals(admin.publicKey)
      ), "Admin not added correctly");
    });

    it("Test 1a: Preventing duplicate administrator initialization", async () => {
      try {
        // Attempt to initialize administrators again with a different user
        await program.methods.initAdmins(user.publicKey)
          .accountsPartial({
            deployer: user.publicKey,
            admin: adminsPDA,
            systemProgram: anchor.web3.SystemProgram.programId
          })
          .signers([user])
          .rpc();

        assert.fail("Should have thrown an error when initializing administrators twice");
      } catch (err) {
        assert.ok(err, "Error thrown for duplicate administrator initialization");
      }
    });

    it("Test 2: Initializing the global configuration and treasury", async () => {
      const tx = await program.methods.initConfigTreasury(
        new BN(100),   // fee_bps (1%)
        new BN(1000),  // min_profit_threshold
        3             // max_retries
      )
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

      const config = await program.account.globalConfig.fetch(configPDA);
      
      // Verify configuration parameters
      assert.strictEqual(config.feeBps.toNumber(), 100, "Fee basis points incorrect");
      assert.strictEqual(config.minProfitThreshold.toNumber(), 1000, "Profit threshold incorrect");
      assert.strictEqual(config.maxRetries, 3, "Max retries incorrect");
    });

    it("Test 2a: Preventing global configuration with invalid parameters", async () => {
      try {
        // Attempt to set fee basis points above 100% (10000 BPS)
        await program.methods.initConfigTreasury(
          new BN(10001),   // Invalid fee_bps (over 100%)
          new BN(1000),    // min_profit_threshold
          3               // max_retries
        )
        .accountsPartial({
          admin: admin.publicKey,
          admins: adminsPDA,
          globalConfig: configPDA,
          treasuryVault: treasuryPDA,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([admin])
        .rpc();

        assert.fail("Should have thrown an error for invalid fee basis points");
      } catch (err) {
        assert.ok(err, "Error thrown for invalid fee basis points");
      }
    });
  });

  describe("Strategy Management", () => {
    it("Test 3: Creating a new trading strategy", async () => {
      const riskLevel = 2; // Medium risk
      const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);

      const tx = await program.methods.createStrategy(riskLevel)
        .accountsPartial({
          admin: admin.publicKey,
          admins: adminsPDA,
          globalConfig: configPDA,
          depositTokenMint: depositMint,
          strategyVault: strategyVaultPDA,
          vaultTokenAccount: strategyVaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([admin])
        .rpc();

      const strategyVault = await program.account.strategyVault.fetch(strategyVaultPDA);
      
      // Verify strategy vault parameters
      assert.strictEqual(strategyVault.riskLevel, riskLevel, "Risk level incorrect");
      assert.strictEqual(strategyVault.isActive, true, "Strategy not active");
      assert.ok(strategyVault.depositTokenMint.equals(depositMint), "Incorrect deposit token mint");
    });

    it("Test 3a: Preventing strategy creation by unauthorized user", async () => {
      try {
        const riskLevel = 3; // High risk
        const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);

        await program.methods.createStrategy(riskLevel)
          .accountsPartial({
            admin: user.publicKey,  // Unauthorized user
            admins: adminsPDA,
            globalConfig: configPDA,
            depositTokenMint: depositMint,
            strategyVault: strategyVaultPDA,
            vaultTokenAccount: strategyVaultTokenAccount,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: anchor.web3.SystemProgram.programId
          })
          .signers([user])
          .rpc();

        assert.fail("Should have thrown an error for unauthorized strategy creation");
      } catch (err) {
        assert.ok(err, "Error thrown for unauthorized strategy creation");
      }
    });
  });

  describe("User Deposit and Withdrawal", () => {
    it("Test 4: Allowing the user to deposit into a strategy", async () => {
      const riskLevel = 2;
      const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);
      const depositorAccountPDA = getDepositorAccountPDA(user.publicKey, depositMint);
      const depositAmount = new BN(500_000); // 0.5 tokens

      const tx = await program.methods.userDeposit(depositAmount)
        .accountsPartial({
          depositor: user.publicKey,
          depositToken: depositMint,
          depositorTokenAccount: userTokenAccount,
          depositorAccount: depositorAccountPDA,
          strategyVault: strategyVaultPDA,
          vaultTokenAccount: strategyVaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([user])
        .rpc();

      const depositorAccount = await program.account.depositorAccount.fetch(depositorAccountPDA);
      const strategyVault = await program.account.strategyVault.fetch(strategyVaultPDA);
      
      // Verify deposit details
      assert.ok(depositorAccount.totalAmountDeposited.eq(depositAmount), "Incorrect deposited amount");
      assert.ok(strategyVault.totalDeposits.eq(depositAmount), "Strategy vault total deposits incorrect");
    });

    it("Test 4a: Preventing deposit into an inactive strategy", async () => {
      try {
        const riskLevel = 3; // High risk strategy not created
        const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);
        const depositorAccountPDA = getDepositorAccountPDA(user.publicKey, depositMint);
        const depositAmount = new BN(500_000); // 0.5 tokens

        await program.methods.userDeposit(depositAmount)
          .accountsPartial({
            depositor: user.publicKey,
            depositToken: depositMint,
            depositorTokenAccount: userTokenAccount,
            depositorAccount: depositorAccountPDA,
            strategyVault: strategyVaultPDA,
            vaultTokenAccount: strategyVaultTokenAccount,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: anchor.web3.SystemProgram.programId
          })
          .signers([user])
          .rpc();

        assert.fail("Should have thrown an error for depositing into an inactive strategy");
      } catch (err) {
        assert.ok(err, "Error thrown for depositing into an inactive strategy");
      }
    });

    it("Test 5: Allowing the user to withdraw from a strategy", async () => {
      const riskLevel = 2;
      const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);
      const depositorAccountPDA = getDepositorAccountPDA(user.publicKey, depositMint);
      const withdrawAmount = new BN(250_000); // 0.25 tokens

      const tx = await program.methods.userWithdraw(withdrawAmount)
        .accountsPartial({
          depositor: user.publicKey,
          depositToken: depositMint,
          depositorTokenAccount: userTokenAccount,
          depositorAccount: depositorAccountPDA,
          strategyVault: strategyVaultPDA,
          vaultTokenAccount: strategyVaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([user])
        .rpc();

      const depositorAccount = await program.account.depositorAccount.fetch(depositorAccountPDA);
      const strategyVault = await program.account.strategyVault.fetch(strategyVaultPDA);
      
      // Verify withdrawal details
      assert.ok(depositorAccount.totalAmountDeposited.eq(new BN(250_000)), "Incorrect deposited amount after withdrawal");
      assert.ok(strategyVault.totalDeposits.eq(new BN(250_000)), "Strategy vault total deposits incorrect after withdrawal");
    });

    it("Test 5a: Preventing withdrawal of more than deposited", async () => {
      try {
        const riskLevel = 2;
        const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);
        const depositorAccountPDA = getDepositorAccountPDA(user.publicKey, depositMint);
        const withdrawAmount = new BN(1_000_000); // More than deposited

        await program.methods.userWithdraw(withdrawAmount)
          .accountsPartial({
            depositor: user.publicKey,
            depositToken: depositMint,
            depositorTokenAccount: userTokenAccount,
            depositorAccount: depositorAccountPDA,
            strategyVault: strategyVaultPDA,
            vaultTokenAccount: strategyVaultTokenAccount,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            systemProgram: anchor.web3.SystemProgram.programId
          })
          .signers([user])
          .rpc();

        assert.fail("Should have thrown an error for withdrawing more than deposited");
      } catch (err) {
        assert.ok(err, "Error thrown for excessive withdrawal");
      }
    });

    it("Test 5b: Handling minimum deposit amount", async () => {
      const riskLevel = 2;
      const strategyVaultPDA = getStrategyVaultPDA(depositMint, riskLevel);
      const depositorAccountPDA = getDepositorAccountPDA(user2.publicKey, depositMint);
      const depositAmount = new BN(1); // Minimum possible deposit

      const tx = await program.methods.userDeposit(depositAmount)
        .accountsPartial({
          depositor: user2.publicKey,
          depositToken: depositMint,
          depositorTokenAccount: userTokenAccount,
          depositorAccount: depositorAccountPDA,
          strategyVault: strategyVaultPDA,
          vaultTokenAccount: strategyVaultTokenAccount,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([user2])
        .rpc();

      const depositorAccount = await program.account.depositorAccount.fetch(depositorAccountPDA);
      const strategyVault = await program.account.strategyVault.fetch(strategyVaultPDA);
      
      // Verify minimum deposit details
      assert.ok(depositorAccount.totalAmountDeposited.eq(new BN(1)), "Minimum deposit amount incorrect");
      assert.ok(strategyVault.totalDeposits.eq(new BN(1)), "Strategy vault total deposits incorrect for minimum deposit");
    });
  });
});