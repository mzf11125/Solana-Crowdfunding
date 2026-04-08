use anchor_lang::prelude::*;

use crate::state::Campaign;
use crate::error::ErrorCode;

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct CreateCampaign<'info> {
    #[account(
        init,
        payer = creator,
        space = 8 + 32 + 8 + 8 + 8 + 8 + 1, // discriminator + Campaign struct (added id field)
        seeds = [b"campaign", creator.key().as_ref(), id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<CreateCampaign>, id: u64, goal: u64, deadline: i64) -> Result<()> {
    let clock = Clock::get()?;

    // Validate deadline is in the future
    require!(
        deadline > clock.unix_timestamp,
        ErrorCode::InvalidDeadline
    );

    let campaign = &mut ctx.accounts.campaign;
    campaign.creator = ctx.accounts.creator.key();
    campaign.id = id;
    campaign.goal = goal;
    campaign.raised = 0;
    campaign.deadline = deadline;
    campaign.claimed = false;

    msg!("Campaign created: id={}, goal={}, deadline={}", id, goal, deadline);
    Ok(())
}
