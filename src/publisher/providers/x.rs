use crate::publisher::platform::PlatformPublisher;
use crate::publisher::retry;
use async_trait::async_trait;

pub struct XPublisher {
    client: reqwest::blocking::Client,
}

impl XPublisher {
    pub fn new() -> Self {
        Self { client: reqwest::blocking::Client::new() }
    }
    fn token() -> Option<String> { std::env::var("REALISH_X_TOKEN").ok() }
}

#[async_trait]
impl PlatformPublisher for XPublisher {
    async fn upload(&self, _video_path: &str, caption: &str) -> Result<String, String> {
        let token = Self::token().ok_or("X: REALISH_X_TOKEN not configured")?;
        let client = self.client.clone();
        let caption = caption.to_string();
        let body = serde_json::json!({ "text": caption });
        let result = retry(move || {
            let req = client.post("https://api.twitter.com/2/tweets")
                .bearer_auth(&token)
                .json(&body);
            let res: reqwest::Result<reqwest::blocking::Response> = req.send();
            match res {
                Ok(r) => {
                    let status = r.status();
                    let txt = r.text().unwrap_or_default();
                    if status.is_success() {
                        let v: serde_json::Value = serde_json::from_str(&txt).unwrap_or_default();
                        let id = v.get("data").and_then(|d| d.get("id")).and_then(|x| x.as_str()).unwrap_or("");
                        Ok(format!("https://twitter.com/i/web/status/{}", id))
                    } else if status.as_u16() == 429 || status.is_server_error() {
                        Err(format!("X HTTP {}: {}", status, txt))
                    } else {
                        Err(format!("X HTTP {}: {}", status, txt))
                    }
                }
                Err(e) => Err(format!("X request error: {}", e)),
            }
        })?;
        Ok(result)
    }
    fn platform(&self) -> &'static str { "x" }
}
