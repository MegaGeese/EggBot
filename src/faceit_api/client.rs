use super::models::{FaceitStatsResponse, FaceitSearchResponse};
use super::FaceitProvider;
use async_trait::async_trait;
use reqwest::{Client, Error};

pub struct FaceitClient {
    http: Client,
    base_url: String,
    api_key: String,
}

impl FaceitClient {
    pub fn new(base_url: &str, api_key: &str) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: api_key.to_string(),
        }
    }
}

#[async_trait]
impl FaceitProvider for FaceitClient {
    async fn get_player(&self, nickname: &str) -> Result<FaceitSearchResponse, Error> {
        let url = format!("{}/search/players?nickname={}", self.base_url, nickname);

        let response = self
            .http
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await?
            .error_for_status()?; // Turns HTTP 4xx/5xx into a Rust `Err`
        println!("Response from Faceit API, Status: {}", response.status());
        
        let data = response.json::<FaceitSearchResponse>()
            .await
            .expect("Error fetching faceit user");
        Ok(data)
    }

    // async fn post_alert(&self, message: &str) -> Result<(), Error> {
    //     let url = format!("{}/alerts", self.base_url);
    //     let payload = AlertPayload {
    //         message: message.to_string(),
    //     };

    //     self.http
    //         .post(&url)
    //         .bearer_auth(&self.api_key)
    //         .json(&payload)
    //         .send()
    //         .await?
    //         .error_for_status()?;

    //     Ok(())
    // }
}
