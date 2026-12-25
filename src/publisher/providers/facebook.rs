use crate::publisher::platform::PlatformPublisher;
use crate::publisher::retry;
use async_trait::async_trait;

pub struct FacebookPublisher {
    client: reqwest::blocking::Client,
}

impl FacebookPublisher {
    pub fn new() -> Self { Self { client: reqwest::blocking::Client::new() } }
    fn env() -> Option<(String, String)> {
        std::env::var("REALISH_FB_TOKEN").ok().zip(std::env::var("REALISH_FB_PAGE_ID").ok())
    }
}

#[async_trait]
impl PlatformPublisher for FacebookPublisher {
    async fn upload(&self, video_path: &str, caption: &str) -> Result<String, String> {
        let (token, page_id) = Self::env().ok_or("Facebook: REALISH_FB_TOKEN/REALISH_FB_PAGE_ID not configured")?;
        let client = self.client.clone();
        let token2 = token.clone();
        let page2 = page_id.clone();
        let caption2 = caption.to_string();
        let vp = video_path.to_string();
        let result = retry(move || {
            let form = reqwest::blocking::multipart::Form::new()
                .file("video_file", &vp).map_err(|e| e.to_string())?
                .text("access_token", token2.clone())
                .text("description", caption2.clone());
            let res: reqwest::Result<reqwest::blocking::Response> = client
                .post(&format!("https://graph-video.facebook.com/{}/videos", page2))
                .multipart(form).send();
            match res {
                Ok(r) => {
                    let status = r.status();
                    let txt = r.text().unwrap_or_default();
                    if status.is_success() {
                        let v: serde_json::Value = serde_json::from_str(&txt).unwrap_or_default();
                        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
                        return Ok(format!("https://facebook.com/{}/videos/{}", page2, id));
                    }
                    Err(format!("Facebook: HTTP {}: {}", status, txt))
                }
                Err(e) => Err(format!("Facebook request error: {}", e)),
            }
        })?;
        Ok(result)
    }
    fn platform(&self) -> &'static str { "facebook" }
}
