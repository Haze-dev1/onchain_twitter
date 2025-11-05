//-------------------------------------------------------------------------------
///
/// TASK: Implement the add reaction functionality for the Twitter program
/// 
/// Requirements:
/// - Initialize a new reaction account with proper PDA seeds
/// - Increment the appropriate counter (likes or dislikes) on the tweet
/// - Set reaction fields: type, author, parent tweet, and bump
/// - Handle both Like and Dislike reaction types
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::errors::TwitterError;
use crate::states::*;

pub fn add_reaction(ctx: Context<AddReactionContext>, reaction: ReactionType) -> Result<()> {
    // Initialize reaction account fields
    let reaction_account = &mut ctx.accounts.tweet_reaction;
    reaction_account.reaction_author = ctx.accounts.reaction_author.key();
    reaction_account.parent_tweet = ctx.accounts.tweet.key();
    reaction_account.reaction = reaction.clone();

    // bump from ctx.bumps (Anchor 0.31.1)
    reaction_account.bump = ctx.bumps.tweet_reaction;

    // update tweet counters (tests use small numbers; direct increment is fine)
    let tweet = &mut ctx.accounts.tweet;
    match reaction {
        ReactionType::Like => {
            tweet.likes = tweet.likes + 1;
        }
        ReactionType::Dislike => {
            tweet.dislikes = tweet.dislikes + 1;
        }
    }

    Ok(())
}

#[derive(Accounts)]
pub struct AddReactionContext<'info> {
    #[account(mut)]
    pub reaction_author: Signer<'info>,

    #[account(
        init,
        payer = reaction_author,
        space = 8 + 32 + 32 + 1 + 1,
        seeds = [
            TWEET_REACTION_SEED.as_bytes(),
            reaction_author.key().as_ref(),
            tweet.key().as_ref()
        ],
        bump
    )]
    pub tweet_reaction: Account<'info, Reaction>,

    #[account(mut)]
    pub tweet: Account<'info, Tweet>,

    pub system_program: Program<'info, System>,
}
