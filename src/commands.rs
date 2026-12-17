use poise::serenity_prelude as serenity;
use crate::{Context, Error};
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
    ctx: Context<'_>,
    #[description = "Selected user"] user: String
) -> Result<(), Error> {
    use egg_bot::faceit_api::{FaceitClient, FaceitProvider};
    let faceit_token = std::env::var("FACEIT_CLIENT").expect("missing FACEIT_CLIENT");
    let api = FaceitClient::new("https://open.faceit.com/data/v4/", &faceit_token);
    let faceit_response = api
        .get_player(&user)
        .await?;
    let faceit_user = faceit_response
        .items
        .first()
        .ok_or("No users returned from Faceit API")?;
    ctx.say(format!("{}'s account grabbed successfully", faceit_user.nickname)).await?;
    // if let Some(faceit_user) = faceit_response.items.first() {
    //     ctx.say(format!("{} account grabbed successfully", faceit_user.nickname)).await?;
    // } else {

    // }
    Ok(())
}

/// Displays your or another user's account creation date
#[poise::command(slash_command, prefix_command)]
pub async fn age(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let response = format!("{}'s account was created at {}", u.name, u.created_at());
    ctx.say(response).await?;
    Ok(())
}