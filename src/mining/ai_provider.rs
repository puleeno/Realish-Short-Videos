use async_trait::async_trait;

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn generate(&self, prompt: &str) -> Result<String, String>;
    fn name(&self) -> &'static str;
}
