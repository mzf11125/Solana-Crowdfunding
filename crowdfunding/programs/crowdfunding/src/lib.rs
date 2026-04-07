use anchor_lang::prelude::*;

mod state;
mod error;
mod instructions;

use instructions::*;

declare_id!("3CEuGtMpNZ2jgNNed4bzGwsSw2HE92PoEonrckDzgemL");

#[program]
pub mod crowdfunding {
    use super::*;

    /// Create a new crowdfunding campaign
    ///
    /// # Arguments
    /// * `goal` - The funding goal in lamports
    /// * `deadline` - Unix timestamp when the campaign ends
    pub fn create_campaign(
        ctx: Context<CreateCampaign>,
        goal: u64,
        deadline: i64,
    ) -> Result<()> {
        instructions::create_campaign::handler(ctx, goal, deadline)
    }

    /// Contribute funds to a campaign
    ///
    /// # Arguments
    /// * `amount` - The amount to contribute in lamports
    pub fn contribute(
        ctx: Context<Contribute>,
        amount: u64,
    ) -> Result<()> {
        instructions::contribute::handler(ctx, amount)
    }

    /// Withdraw funds from a successful campaign
    /// Only the campaign creator can call this after the goal is met and deadline passed
    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        instructions::withdraw::handler(ctx)
    }

    /// Refund contribution from a failed campaign
    /// Can only be called after deadline if goal was not met
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        instructions::refund::handler(ctx)
    }
}
