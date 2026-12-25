use crate::mining::ai_provider::{AiProvider, OllamaProvider, OpenAiCompatibleProvider};
use std::collections::HashMap;
use std::sync::Arc;

/// Role of an AI model in the multi-agent system, inspired by freebuff-main's
/// role-based model assignment (fast models for routing/extraction, strong models for reasoning).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelRole {
    /// Fast, low-latency model for intent classification and agent routing.
    Router,
    /// Structured extraction, cleaning, and normalization of raw data.
    DataProcessor,
    /// Pattern detection, scoring, and statistical/qualitative analysis.
    Analyzer,
    /// Deep multi-step reasoning, planning, and decision synthesis.
    Reasoner,
}

impl ModelRole {
    pub fn as_str(self) -> &'static str {
        match self {
            ModelRole::Router => "router",
            ModelRole::DataProcessor => "data_processor",
            ModelRole::Analyzer => "analyzer",
            ModelRole::Reasoner => "reasoner",
        }
    }
}

/// Registry mapping each `ModelRole` to a concrete `AiProvider` instance,
/// with a default fallback provider.
pub struct ModelRegistry {
    providers: HashMap<ModelRole, Arc<dyn AiProvider>>,
    default_provider: Arc<dyn AiProvider>,
}

impl ModelRegistry {
    pub fn new(default_provider: Arc<dyn AiProvider>) -> Self {
        Self {
            providers: HashMap::new(),
            default_provider,
        }
    }

    pub fn with_role(mut self, role: ModelRole, provider: Arc<dyn AiProvider>) -> Self {
        self.providers.insert(role, provider);
        self
    }

    pub fn get(&self, role: ModelRole) -> Arc<dyn AiProvider> {
        self.providers
            .get(&role)
            .cloned()
            .unwrap_or_else(|| Arc::clone(&self.default_provider))
    }

    /// Build a `ModelRegistry` from environment variables (FreeBuff-style):
    /// - `REALISH_AI_BASE_URL` (default: `https://openrouter.ai/api/v1` if API key is set, else local Ollama)
    /// - `REALISH_AI_API_KEY` / `OPENROUTER_API_KEY` / `OPENAI_API_KEY`
    /// - `REALISH_ROUTER_MODEL`, `REALISH_PROCESSOR_MODEL`, `REALISH_ANALYZER_MODEL`, `REALISH_REASONER_MODEL`
    pub fn from_env() -> Self {
        let api_key = std::env::var("REALISH_AI_API_KEY")
            .or_else(|_| std::env::var("OPENROUTER_API_KEY"))
            .or_else(|_| std::env::var("OPENAI_API_KEY"))
            .ok()
            .filter(|s| !s.is_empty());

        let router_model = std::env::var("REALISH_ROUTER_MODEL").unwrap_or_else(|_| "qwen2.5:3b".to_string());
        let processor_model = std::env::var("REALISH_PROCESSOR_MODEL").unwrap_or_else(|_| "qwen2.5:7b".to_string());
        let analyzer_model = std::env::var("REALISH_ANALYZER_MODEL").unwrap_or_else(|_| "qwen2.5:7b".to_string());
        let reasoner_model = std::env::var("REALISH_REASONER_MODEL").unwrap_or_else(|_| "qwen2.5:14b".to_string());

        if let Some(key) = api_key {
            let base_url = std::env::var("REALISH_AI_BASE_URL")
                .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());
            let default_p: Arc<dyn AiProvider> =
                Arc::new(OpenAiCompatibleProvider::new(&base_url, Some(key.clone()), &reasoner_model));
            Self::new(default_p)
                .with_role(ModelRole::Router, Arc::new(OpenAiCompatibleProvider::new(&base_url, Some(key.clone()), &router_model)))
                .with_role(ModelRole::DataProcessor, Arc::new(OpenAiCompatibleProvider::new(&base_url, Some(key.clone()), &processor_model)))
                .with_role(ModelRole::Analyzer, Arc::new(OpenAiCompatibleProvider::new(&base_url, Some(key.clone()), &analyzer_model)))
                .with_role(ModelRole::Reasoner, Arc::new(OpenAiCompatibleProvider::new(&base_url, Some(key), &reasoner_model)))
        } else {
            let ollama_base = std::env::var("OLLAMA_HOST")
                .unwrap_or_else(|_| "http://localhost:11434".to_string());
            let default_p: Arc<dyn AiProvider> =
                Arc::new(OllamaProvider::new(&ollama_base, &reasoner_model));
            Self::new(default_p)
                .with_role(ModelRole::Router, Arc::new(OllamaProvider::new(&ollama_base, &router_model)))
                .with_role(ModelRole::DataProcessor, Arc::new(OllamaProvider::new(&ollama_base, &processor_model)))
                .with_role(ModelRole::Analyzer, Arc::new(OllamaProvider::new(&ollama_base, &analyzer_model)))
                .with_role(ModelRole::Reasoner, Arc::new(OllamaProvider::new(&ollama_base, &reasoner_model)))
        }
    }
}
