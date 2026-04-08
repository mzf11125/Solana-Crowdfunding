use anchor_lang::prelude::*;

/// Campaign account that tracks the crowdfunding state
/// Space: 8 (discriminator) + 32 (creator) + 8 (id) + 8 (goal) + 8 (raised) + 8 (deadline) + 1 (claimed) = 73 bytes
#[account]
pub struct Campaign {
    pub creator: Pubkey,    // 32 bytes - The campaign creator's public key
    pub id: u64,            // 8 bytes - Unique campaign ID for creator (allows multiple campaigns per creator)
    pub goal: u64,          // 8 bytes - Funding goal in lamports
    pub raised: u64,        // 8 bytes - Total amount raised in lamports
    pub deadline: i64,      // 8 bytes - Unix timestamp for campaign deadline
    pub claimed: bool,      // 1 byte - Whether funds have been withdrawn
}

/// Contribution account that tracks individual contributions
/// Space: 8 (discriminator) + 32 (campaign) + 32 (contributor) + 8 (amount) = 80 bytes
#[account]
pub struct Contribution {
    pub campaign: Pubkey,    // 32 bytes - The campaign this contribution belongs to
    pub contributor: Pubkey, // 32 bytes - The contributor's public key
    pub amount: u64,         // 8 bytes - Amount contributed in lamports
}
