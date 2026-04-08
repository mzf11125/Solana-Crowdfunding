use anchor_lang::prelude::*;

use crate::state::Campaign;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"campaign", creator.key().as_ref(), campaign.id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    /// CHECK: Vault PDA that holds funds
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump
    )]
    pub vault: UncheckedAccount<'info>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Withdraw>) -> Result<()> {
    let campaign = &ctx.accounts.campaign;
    let clock = Clock::get()?;

    // Validate goal is met
    require!(
        campaign.raised >= campaign.goal,
        ErrorCode::GoalNotMet
    );

    // Validate deadline has passed
    require!(
        clock.unix_timestamp >= campaign.deadline,
        ErrorCode::DeadlineNotReached
    );

    // Validate caller is the creator
    require!(
        ctx.accounts.creator.key() == campaign.creator,
        ErrorCode::UnauthorizedWithdraw
    );

    // Validate not already claimed
    require!(
        !campaign.claimed,
        ErrorCode::AlreadyClaimed
    );

    // Get vault PDA signer seeds
    let campaign_key = campaign.key();
    let vault_seeds = &[
        b"vault",
        campaign_key.as_ref(),
        &[ctx.bumps.vault],
    ];
    let signer_seeds = &[&vault_seeds[..]];

    // Get vault balance
    let vault_balance = ctx.accounts.vault.to_account_info().lamports();

    // Transfer all SOL from vault to creator
    let transfer_cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.vault.to_account_info(),
        to: ctx.accounts.creator.to_account_info(),
    };
    let transfer_cpi_context = CpiContext::new_with_signer(
        ctx.accounts.system_program.key(),
        transfer_cpi_accounts,
        signer_seeds,
    );
    anchor_lang::system_program::transfer(transfer_cpi_context, vault_balance)?;

    // Mark campaign as claimed
    let campaign = &mut ctx.accounts.campaign;
    campaign.claimed = true;

    msg!(
        "Withdrawal: {} lamports from campaign {} to creator {}",
        vault_balance,
        campaign.key(),
        ctx.accounts.creator.key()
    );

    Ok(())
}
