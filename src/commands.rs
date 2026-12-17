use poise::serenity_prelude as serenity;
use crate::lib;

// const ALL_COMMANDS = [
// {
//   name: 'schedule_match',
//   description: 'Schedules a faceit match by URL',
//   type: 1,
// },

// {
//   name: 'update_match',
//   type: 3
// },

// {
//   name: 'update_all_matches',
//   description: 'Update all matches in #match-schedule',
//   type: 1
// },

// {
//   name: 'faceit_stats',
//   description: 'Display a user\'s stats',
//   type: 1,
// },

// {
//   name: 'add_team',
//   description: "Add a team to the list",
//   type: 1
// },

// {
//   name: 'ping',
//   description: "Responds with 'Pong'",
//   type: 1
// }]


/// Description of the command here
///
/// Here you can explain how the command \
/// is used and how it works.
// #[poise::command(prefix_command, /* add more optional command settings here, like slash_command */)]
// pub async fn command_name(
//     ctx: lib::Context<'_>,
//     #[description = "Description of arg1 here"] arg1: serenity::Member,
//     #[description = "Description of arg2 here"] arg2: Option<u32>,
// ) -> Result<(), lib::Error> {
//     // Command code here

//     Ok(())
// }

#[poise::command(slash_command, prefix_command)]
pub async fn faceit_stats(
    ctx: lib::Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>
) -> Result<(), lib::Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    
    let body = reqwest::get("https://www.rust-lang.org")
    .await?
    .text()
    .await?;
    ctx.say(body).await?;
    Ok(())
}

/// Displays your or another user's account creation date
#[poise::command(slash_command, prefix_command)]
pub async fn age(
    ctx: lib::Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), lib::Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let response = format!("{}'s account was created at {}", u.name, u.created_at());
    ctx.say(response).await?;
    Ok(())
}