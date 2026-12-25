use crate::mining::ai_provider::AiProvider;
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
}
