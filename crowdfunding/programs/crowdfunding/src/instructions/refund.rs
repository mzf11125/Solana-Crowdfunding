use anchor_lang::prelude::*;

use crate::state::{Campaign, Contribution};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct Refund<'info> {
    /// CHECK: Campaign creator used for PDA derivation
    pub creator: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [b"campaign", creator.key().as_ref(), campaign.id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        close = contributor,
        seeds = [
            b"contribution",
            campaign.key().as_ref(),
            contributor.key().as_ref()
        ],
        bump
    )]
    pub contribution: Account<'info, Contribution>,
    /// CHECK: Vault PDA that holds funds
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump
    )]
    pub vault: UncheckedAccount<'info>,
    #[account(mut)]
    pub contributor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Refund>) -> Result<()> {
    let campaign = &mut ctx.accounts.campaign;
    let contribution = &ctx.accounts.contribution;
    let clock = Clock::get()?;

    // Validate campaign has NOT succeeded (goal not met)
    require!(
        campaign.raised < campaign.goal,
        ErrorCode::CampaignSucceeded
    );

    // Validate deadline has passed
    require!(
        clock.unix_timestamp >= campaign.deadline,
        ErrorCode::DeadlineNotReached
    );

    // Validate contributor has a contribution
    require!(
        contribution.amount > 0,
        ErrorCode::NoContribution
    );

    // Get vault PDA signer seeds
    let campaign_key = campaign.key();
    let vault_seeds = &[
        b"vault",
        campaign_key.as_ref(),
        &[ctx.bumps.vault],
    ];
    let signer_seeds = &[&vault_seeds[..]];

    // Transfer contribution amount from vault to contributor
    let transfer_cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.vault.to_account_info(),
        to: ctx.accounts.contributor.to_account_info(),
    };
    let transfer_cpi_context = CpiContext::new_with_signer(
        ctx.accounts.system_program.key(),
        transfer_cpi_accounts,
        signer_seeds,
    );
    anchor_lang::system_program::transfer(transfer_cpi_context, contribution.amount)?;

    msg!(
        "Refund: {} lamports from campaign {} to contributor {}",
        contribution.amount,
        campaign.key(),
        ctx.accounts.contributor.key()
    );

    // Keep state accurate: subtract refunded amount from campaign raised total
    campaign.raised = campaign.raised.checked_sub(contribution.amount)
        .ok_or(ErrorCode::MathOverflow)?;

    // The contribution account is automatically closed due to `close = contributor`
    // This returns the rent-exempt lamports to the contributor

    Ok(())
}
