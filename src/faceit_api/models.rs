use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct FaceitSearchResponse {
    pub items: Vec<FaceitUser>
}
#[derive(Debug, Deserialize)]
pub struct FaceitUser {
    pub avatar: String,
    pub country: String,
    pub games: Vec<FaceitGames>,
    pub nickname: String,
    pub player_id: String,
    pub status: String,
    pub verified: bool, 
}

#[derive(Debug, Deserialize)]
pub struct FaceitGames {
    pub name: String,
    pub skill_level: String
}

#[derive(Debug, Deserialize)]
pub struct FaceitStatsResponse {
    pub kills: u32,
    pub deaths: u32,
    pub headshot_percent: u8,
    pub kdr: u32,
    pub wins: u32,
}