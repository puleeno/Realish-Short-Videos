use crate::publisher::platform::PlatformPublisher;
use crate::publisher::retry;
use async_trait::async_trait;

pub struct YouTubePublisher {
    client: reqwest::blocking::Client,
}

impl YouTubePublisher {
    pub fn new() -> Self {
        Self { client: reqwest::blocking::Client::new() }
    }
    fn token() -> Option<String> { std::env::var("REALISH_YT_TOKEN").ok() }
}

#[async_trait]
impl PlatformPublisher for YouTubePublisher {
    async fn upload(&self, video_path: &str, caption: &str) -> Result<String, String> {
        let token = Self::token().ok_or("YouTube: REALISH_YT_TOKEN not configured")?;
        let client = self.client.clone();
        let token2 = token.clone();
        let caption2 = caption.to_string();
        let vp = video_path.to_string();
        let len = std::fs::metadata(&vp).map(|m| m.len()).unwrap_or(0);
        let result = retry(move || {
            let req = client.post("https://upload.youtube.com/upload/resumable/v2/videos?part=snippet,status")
                .bearer_auth(&token2)
                .header("X-Upload-Content-Type", "video/mp4")
                .header("X-Upload-Content-Length", len.to_string())
                .header("Content-Type", "application/json; charset=UTF-8")
                .body(serde_json::json!({
                    "snippet": { "title": caption2, "description": caption2, "categoryId": "23" },
                    "status": { "privacyStatus": "public", "selfDeclaredMadeForKids": false }
                }).to_string());
            let res: reqwest::Result<reqwest::blocking::Response> = req.send();
            match res {
                Ok(r) => {
                    let status = r.status();
                    let loc = r.headers().get("Location").and_then(|v| v.to_str().ok()).map(|s| s.to_string());
                    let txt = r.text().unwrap_or_default();
                    if status.is_success() {
                        if let Some(loc) = loc {
                            return Err(format!("YouTube: resumable session created at {} but video ID requires completed PUT (configure OAuth flow)", loc));
                        }
                        return Err(format!("YouTube: HTTP {} no Location", status));
                    }
                    Err(format!("YouTube: HTTP {}: {}", status, txt))
                }
                Err(e) => Err(format!("YouTube request error: {}", e)),
            }
        })?;
        let _ = result;
        Err("YouTube: resumable flow requires completed PUT; video ID not obtained".into())
    }
    fn platform(&self) -> &'static str { "youtube" }
}
