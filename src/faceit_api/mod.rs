mod client;
mod models;

pub use client::FaceitClient;
pub use models::FaceitSearchResponse;

use async_trait::async_trait;
use reqwest::Error;

#[async_trait]
pub trait FaceitProvider: Send + Sync {
    async fn get_player(&self, nickname: &str) -> Result<FaceitSearchResponse, Error>;
    // async fn post_alert(&self, message: &str) -> Result<(), Error>;
}