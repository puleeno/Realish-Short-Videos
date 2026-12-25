use crate::publisher::platform::PlatformPublisher;
use crate::publisher::retry;
use async_trait::async_trait;

pub struct InstagramPublisher {
    client: reqwest::blocking::Client,
}

impl InstagramPublisher {
    pub fn new() -> Self { Self { client: reqwest::blocking::Client::new() } }
    fn env() -> Option<(String, String)> {
        std::env::var("REALISH_IG_TOKEN").ok().zip(std::env::var("REALISH_IG_USER_ID").ok())
    }
}

#[async_trait]
impl PlatformPublisher for InstagramPublisher {
    async fn upload(&self, _video_path: &str, caption: &str) -> Result<String, String> {
        let (_token, _user_id) = Self::env().ok_or("Instagram: REALISH_IG_TOKEN/REALISH_IG_USER_ID not configured")?;
        // Instagram Reels upload requires a publicly accessible media_url for the container;
        // local-file direct upload is not supported by the Graph API in MVP.
        Err("Instagram: Graph API video container requires a public media_url; configure and re-run".into())
    }
    fn platform(&self) -> &'static str { "instagram" }
}
