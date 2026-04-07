use anchor_lang::prelude::*;

use crate::state::{Campaign, Contribution};

#[derive(Accounts)]
pub struct Contribute<'info> {
    /// CHECK: Campaign creator used for PDA derivation
    pub creator: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [b"campaign", creator.key().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        init,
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

    // Update campaign raised amount
    let campaign = &mut ctx.accounts.campaign;
    campaign.raised += amount;

    // Initialize contribution account
    let contribution = &mut ctx.accounts.contribution;
    contribution.campaign = campaign.key();
    contribution.contributor = ctx.accounts.contributor.key();
    contribution.amount = amount;

    msg!(
        "Contribution: {} lamports from {} to campaign {}",
        amount,
        ctx.accounts.contributor.key(),
        campaign.key()
    );
    msg!("Campaign total raised: {}", campaign.raised);

    Ok(())
}
