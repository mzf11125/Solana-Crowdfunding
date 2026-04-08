use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Deadline must be in the future")]
    InvalidDeadline,
    #[msg("Campaign goal not met")]
    GoalNotMet,
    #[msg("Campaign already claimed")]
    AlreadyClaimed,
    #[msg("Deadline not reached")]
    DeadlineNotReached,
    #[msg("Only creator can withdraw")]
    UnauthorizedWithdraw,
    #[msg("Campaign succeeded, no refunds available")]
    CampaignSucceeded,
    #[msg("No contribution found for this contributor")]
    NoContribution,
    #[msg("Invalid vault authority")]
    InvalidVaultAuthority,
    #[msg("Campaign deadline has passed, cannot contribute")]
    CampaignExpired,
    #[msg("Math operation would overflow")]
    MathOverflow,
}
