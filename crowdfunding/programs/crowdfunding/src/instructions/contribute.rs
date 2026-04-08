use anchor_lang::prelude::*;

use crate::state::{Campaign, Contribution};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct Contribute<'info> {
    /// CHECK: Campaign creator used for PDA derivation
    pub creator: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [b"campaign", creator.key().as_ref(), campaign.id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        init_if_needed,
        payer = contributor,
        space = 8 + 32 + 32 + 8, // discriminator + Contribution struct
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

pub fn handler(ctx: Context<Contribute>, amount: u64) -> Result<()> {
    let campaign = &mut ctx.accounts.campaign;
    let clock = Clock::get()?;

    // CRITICAL: Prevent contributions after deadline
    require!(
        clock.unix_timestamp < campaign.deadline,
        ErrorCode::CampaignExpired
    );

    // Transfer SOL from contributor to vault
    let transfer_cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.contributor.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
    };
    let transfer_cpi_context = CpiContext::new(
        ctx.accounts.system_program.key(),
        transfer_cpi_accounts,
    );
    anchor_lang::system_program::transfer(transfer_cpi_context, amount)?;

    // Update campaign raised amount with checked math to prevent overflow
    campaign.raised = campaign.raised.checked_add(amount)
        .ok_or(ErrorCode::MathOverflow)?;

    // Initialize or update contribution account (allowing top-ups)
    let contribution = &mut ctx.accounts.contribution;
    if contribution.amount == 0 {
        // First contribution - initialize
        contribution.campaign = campaign.key();
        contribution.contributor = ctx.accounts.contributor.key();
        contribution.amount = amount;
    } else {
        // Additional contribution - add to existing amount
        contribution.amount = contribution.amount.checked_add(amount)
            .ok_or(ErrorCode::MathOverflow)?;
    }

    msg!(
        "Contribution: {} lamports from {} to campaign {}",
        amount,
        ctx.accounts.contributor.key(),
        campaign.key()
    );
    msg!("Campaign total raised: {}", campaign.raised);

    Ok(())
}
