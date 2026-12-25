use crate::publisher::platform::PlatformPublisher;
use crate::publisher::retry;
use async_trait::async_trait;

pub struct ThreadsPublisher {
    client: reqwest::blocking::Client,
}

impl ThreadsPublisher {
    pub fn new() -> Self { Self { client: reqwest::blocking::Client::new() } }
    fn env() -> Option<(String, String)> {
        std::env::var("REALISH_THREADS_TOKEN").ok().zip(std::env::var("REALISH_THREADS_USER_ID").ok())
    }
}

#[async_trait]
impl PlatformPublisher for ThreadsPublisher {
    async fn upload(&self, _video_path: &str, caption: &str) -> Result<String, String> {
        let (token, user_id) = Self::env().ok_or("Threads: REALISH_THREADS_TOKEN/REALISH_THREADS_USER_ID not configured")?;
        let client = self.client.clone();
        let token2 = token.clone();
        let user2 = user_id.clone();
        let caption2 = caption.to_string();
        let result = retry(move || {
            // step 1: container
            let r1: reqwest::Result<reqwest::blocking::Response> = client
                .post(&format!("https://graph.threads.net/{}/publish", user2))
                .bearer_auth(&token2)
                .json(&serde_json::json!({ "media_type": "TEXT", "text": caption2 }))
                .send();
            let r1 = r1.map_err(|e| e.to_string())?;
            if !r1.status().is_success() {
                return Err(format!("Threads container HTTP {}: {}", r1.status(), r1.text().unwrap_or_default()));
            }
            let v: serde_json::Value = serde_json::from_str(&r1.text().unwrap_or_default()).unwrap_or_default();
            let cont = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if cont.is_empty() { return Err("Threads: no container id".into()); }
            // step 2: publish
            let r2: reqwest::Result<reqwest::blocking::Response> = client
                .post(&format!("https://graph.threads.net/{}/publish", user2))
                .bearer_auth(&token2)
                .json(&serde_json::json!({ "creation_id": cont }))
                .send();
            let r2 = r2.map_err(|e| e.to_string())?;
            if !r2.status().is_success() {
                return Err(format!("Threads publish HTTP {}: {}", r2.status(), r2.text().unwrap_or_default()));
            }
            Ok(format!("https://threads.net/@{}/post/{}", user2, cont))
        })?;
        Ok(result)
    }
    fn platform(&self) -> &'static str { "threads" }
}
