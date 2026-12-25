use async_trait::async_trait;

#[async_trait]
pub trait PlatformPublisher: Send + Sync {
    async fn upload(&self, video_path: &str, caption: &str) -> Result<String, String>;
    fn platform(&self) -> &'static str;
}
