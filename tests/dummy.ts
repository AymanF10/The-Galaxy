import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import { Dummy } from "../target/types/dummy";
import { LAMPORTS_PER_SOL, PublicKey } from "@solana/web3.js";
import { createMint, getOrCreateAssociatedTokenAccount, mintTo, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID } from "@solana/spl-token";
import * as assert from "assert";

describe("Intra-Pool Arbitrage Platform", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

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
    await program.provider.connection.confirmTransaction(airdropTx);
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
    it("Initializes administrators", async () => {
      const tx = await program.methods.initAdmins(admin.publicKey)
        .accountsPartial({
          deployer: admin.publicKey,
          admin: adminsPDA,
          systemProgram: anchor.web3.SystemProgram.programId
        })
        .signers([admin])
        .rpc();

      const adminsAccount = await program.account.administrator.fetch(adminsPDA);
      console.log("Administrators:", adminsAccount.administrators);
      
      // Verify admin was added
      assert.ok(adminsAccount.administrators.some(
        pubkey => pubkey.equals(admin.publicKey)
      ), "Admin not added correctly");
    });

    it("Initializes global configuration and treasury", async () => {
      const tx = await program.methods.initConfigTreasury(
        new BN(100),   // fee_bps (1%)
        new BN(1000),  // min_profit_threshold
        3             // max_retries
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

      const config = await program.account.globalConfig.fetch(configPDA);
      console.log("Global Config:", config);
      
      // Verify configuration parameters
      assert.strictEqual(config.feeBps.toNumber(), 100, "Fee basis points incorrect");
      assert.strictEqual(config.minProfitThreshold.toNumber(), 1000, "Profit threshold incorrect");
      assert.strictEqual(config.maxRetries, 3, "Max retries incorrect");
    });
  });

  describe("Strategy Management", () => {
    it("Creates a new trading strategy", async () => {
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
      console.log("Strategy Vault:", strategyVault);
      
      // Verify strategy vault parameters
      assert.strictEqual(strategyVault.riskLevel, riskLevel, "Risk level incorrect");
      assert.strictEqual(strategyVault.isActive, true, "Strategy not active");
      assert.ok(strategyVault.depositTokenMint.equals(depositMint), "Incorrect deposit token mint");
    });
  });

  describe("User Deposit and Withdrawal", () => {
    it("Allows user to deposit into strategy", async () => {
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

      console.log("Depositor Account:", depositorAccount);
      console.log("Strategy Vault:", strategyVault);
      
      // Verify deposit details
      assert.ok(depositorAccount.totalAmountDeposited.eq(depositAmount), "Incorrect deposited amount");
      assert.ok(strategyVault.totalDeposits.eq(depositAmount), "Strategy vault total deposits incorrect");
    });

    it("Allows user to withdraw from strategy", async () => {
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

      console.log("Depositor Account after withdrawal:", depositorAccount);
      console.log("Strategy Vault after withdrawal:", strategyVault);
      
      // Verify withdrawal details
      assert.ok(depositorAccount.totalAmountDeposited.eq(new BN(250_000)), "Incorrect deposited amount after withdrawal");
      assert.ok(strategyVault.totalDeposits.eq(new BN(250_000)), "Strategy vault total deposits incorrect after withdrawal");
    });
  });

  // Future test cases to consider:
  // - Test error cases (insufficient funds, unauthorized actions)
  // - Test multiple users depositing and withdrawing
  // - Test strategy delegation
  // - Test profit claiming mechanism
});
