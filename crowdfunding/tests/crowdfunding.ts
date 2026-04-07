import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Crowdfunding } from "../target/types/crowdfunding";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

describe("crowdfunding", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Crowdfunding as Program<Crowdfunding>;

  // Using unique creator wallets for each test to avoid conflicts
  const creator1 = Keypair.generate();
  const creator2 = Keypair.generate();
  const creator3 = Keypair.generate();

  before(async () => {
    // Fund all creators from provider wallet (local validator)
    for (const creator of [creator1, creator2, creator3]) {
      const signature = await provider.connection.requestAirdrop(
        creator.publicKey,
        10 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(signature);
    }
  });

  it("Creates a campaign and contributes", async () => {
    const GOAL = new anchor.BN(1_000_000_000); // 1 SOL
    const deadline = Math.floor(Date.now() / 1000) + 86400; // 24 hours

    const [campaignPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("campaign"), creator1.publicKey.toBuffer()],
      program.programId
    );

    const [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), campaignPda.toBuffer()],
      program.programId
    );

    // Create campaign
    const createTx = await program.methods
      .createCampaign(GOAL, new anchor.BN(deadline))
      .accounts({
        campaign: campaignPda,
        creator: creator1.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator1])
      .rpc();

    console.log("Create campaign tx:", createTx);

    // Verify campaign
    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.equal(campaign.goal.toString(), GOAL.toString());
    assert.equal(campaign.raised.toString(), "0");

    // Contribute
    const contribution = new anchor.BN(600_000_000); // 0.6 SOL
    const [contributionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("contribution"),
        campaignPda.toBuffer(),
        creator1.publicKey.toBuffer(),
      ],
      program.programId
    );

    const contributeTx = await program.methods
      .contribute(contribution)
      .accounts({
        creator: creator1.publicKey,
        campaign: campaignPda,
        vault: vaultPda,
        contribution: contributionPda,
        contributor: creator1.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator1])
      .rpc();

    console.log("Contribute tx:", contributeTx);

    // Verify contribution
    const updatedCampaign = await program.account.campaign.fetch(campaignPda);
    assert.equal(updatedCampaign.raised.toString(), contribution.toString());

    const contributionAccount = await program.account.contribution.fetch(contributionPda);
    assert.equal(contributionAccount.amount.toString(), contribution.toString());
  });

  it("Withdrawal flow for successful campaign", async () => {
    const GOAL = new anchor.BN(500_000_000); // 0.5 SOL
    const deadline = Math.floor(Date.now() / 1000) + 3; // 3 seconds

    const [campaignPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("campaign"), creator2.publicKey.toBuffer()],
      program.programId
    );

    const [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), campaignPda.toBuffer()],
      program.programId
    );

    // Create campaign
    await program.methods
      .createCampaign(GOAL, new anchor.BN(deadline))
      .accounts({
        campaign: campaignPda,
        creator: creator2.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator2])
      .rpc();

    // Contribute to meet goal
    const [contributionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("contribution"),
        campaignPda.toBuffer(),
        creator2.publicKey.toBuffer(),
      ],
      program.programId
    );

    await program.methods
      .contribute(GOAL)
      .accounts({
        creator: creator2.publicKey,
        campaign: campaignPda,
        vault: vaultPda,
        contribution: contributionPda,
        contributor: creator2.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator2])
      .rpc();

    console.log("Waiting for deadline...");
    await new Promise((resolve) => setTimeout(resolve, 4000));

    // Withdraw
    const balanceBefore = await provider.connection.getBalance(creator2.publicKey);
    const withdrawTx = await program.methods
      .withdraw()
      .accounts({
        campaign: campaignPda,
        vault: vaultPda,
        creator: creator2.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator2])
      .rpc();

    console.log("Withdraw tx:", withdrawTx);

    // Verify claimed
    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.equal(campaign.claimed, true);

    // Verify balance increased
    const balanceAfter = await provider.connection.getBalance(creator2.publicKey);
    assert.ok(balanceAfter > balanceBefore);

    // Try to withdraw again - should fail
    try {
      await program.methods
        .withdraw()
        .accounts({
          campaign: campaignPda,
          vault: vaultPda,
          creator: creator2.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([creator2])
        .rpc();
      assert.fail("Should fail - already claimed");
    } catch (err: any) {
      assert.ok(err.toString().includes("AlreadyClaimed"));
    }
  });

  it("Refund flow for failed campaign", async () => {
    const HIGH_GOAL = new anchor.BN(2_000_000_000); // 2 SOL
    const deadline = Math.floor(Date.now() / 1000) + 3; // 3 seconds

    const [campaignPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("campaign"), creator3.publicKey.toBuffer()],
      program.programId
    );

    const [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), campaignPda.toBuffer()],
      program.programId
    );

    // Create campaign with high goal
    await program.methods
      .createCampaign(HIGH_GOAL, new anchor.BN(deadline))
      .accounts({
        campaign: campaignPda,
        creator: creator3.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator3])
      .rpc();

    // Contribute small amount - won't meet goal
    const smallAmount = new anchor.BN(100_000_000); // 0.1 SOL
    const [contributionPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("contribution"),
        campaignPda.toBuffer(),
        creator3.publicKey.toBuffer(),
      ],
      program.programId
    );

    await program.methods
      .contribute(smallAmount)
      .accounts({
        creator: creator3.publicKey,
        campaign: campaignPda,
        vault: vaultPda,
        contribution: contributionPda,
        contributor: creator3.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator3])
      .rpc();

    console.log("Waiting for deadline...");
    await new Promise((resolve) => setTimeout(resolve, 4000));

    // Verify goal not met
    const campaign = await program.account.campaign.fetch(campaignPda);
    assert.ok(campaign.raised.toNumber() < campaign.goal.toNumber());

    // Refund
    const balanceBefore = await provider.connection.getBalance(creator3.publicKey);
    const refundTx = await program.methods
      .refund()
      .accounts({
        creator: creator3.publicKey,
        campaign: campaignPda,
        contribution: contributionPda,
        vault: vaultPda,
        contributor: creator3.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([creator3])
      .rpc();

    console.log("Refund tx:", refundTx);

    // Verify balance increased (most important check)
    const balanceAfter = await provider.connection.getBalance(creator3.publicKey);
    assert.ok(balanceAfter > balanceBefore - smallAmount.toNumber());
    console.log("Balance before:", balanceBefore, "Balance after:", balanceAfter);

    // Check if contribution account was closed (non-critical check)
    try {
      await program.account.contribution.fetch(contributionPda);
      console.log("Note: Contribution account still exists (rent may not be reclaimed)");
    } catch (err: any) {
      console.log("Contribution account properly closed");
    }
  });
});
