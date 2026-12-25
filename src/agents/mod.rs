pub mod builtin;
pub mod model;
pub mod orchestrator;

use async_trait::async_trait;
use model::{ModelRegistry, ModelRole};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// Metadata describing an agent (similar to freebuff-main's AgentDefinition).
#[derive(Debug, Clone)]
pub struct AgentDef {
    pub id: &'static str,
    pub display_name: &'static str,
    pub model_role: ModelRole,
    pub system_prompt: &'static str,
}

/// Input payload passed to an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInput {
    pub task: String,
    pub data: Value,
}

impl AgentInput {
    pub fn new(task: impl Into<String>, data: Value) -> Self {
        Self {
            task: task.into(),
            data,
        }
    }
}

/// Structured output returned by an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentOutput {
    pub agent_id: String,
    pub summary: String,
    pub data: Value,
    #[serde(default)]
    pub reasoning: Option<String>,
    #[serde(default)]
    pub next_route: Option<String>,
}

/// Execution context shared across agents.
pub struct AgentContext {
    pub models: Arc<ModelRegistry>,
}

impl AgentContext {
    pub fn new(models: Arc<ModelRegistry>) -> Self {
        Self { models }
    }
}

#[async_trait]
pub trait Agent: Send + Sync {
    fn def(&self) -> &AgentDef;
    async fn run(&self, ctx: &AgentContext, input: AgentInput) -> Result<AgentOutput, String>;
}
