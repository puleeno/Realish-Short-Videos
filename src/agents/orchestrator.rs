use super::builtin::{AnalyzerAgent, DataProcessorAgent, ReasonerAgent, RouterAgent};
use super::model::ModelRegistry;
use super::{Agent, AgentContext, AgentInput, AgentOutput};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// Coordinates multiple specialized agents, inspired by freebuff-main's
/// agent-runtime orchestrator (dispatch, programmatic pipelines, and dynamic routing).
pub struct AgentOrchestrator {
    ctx: AgentContext,
    agents: HashMap<String, Arc<dyn Agent>>,
}

impl AgentOrchestrator {
    pub fn new(models: Arc<ModelRegistry>) -> Self {
        let mut orchestrator = Self {
            ctx: AgentContext::new(models),
            agents: HashMap::new(),
        };
        orchestrator.register(Arc::new(RouterAgent::new()));
        orchestrator.register(Arc::new(DataProcessorAgent::new()));
        orchestrator.register(Arc::new(AnalyzerAgent::new()));
        orchestrator.register(Arc::new(ReasonerAgent::new()));
        orchestrator
    }

    pub fn register(&mut self, agent: Arc<dyn Agent>) {
        self.agents.insert(agent.def().id.to_string(), agent);
    }

    /// Dispatch a task to a specific agent by ID.
    pub async fn dispatch(&self, agent_id: &str, input: AgentInput) -> Result<AgentOutput, String> {
        let agent = self
            .agents
            .get(agent_id)
            .ok_or_else(|| format!("Unknown agent: {}", agent_id))?;
        agent.run(&self.ctx, input).await
    }

    /// Run a sequential pipeline of agents, passing each step's `data` to the next.
    pub async fn run_pipeline(
        &self,
        steps: &[&str],
        initial_task: &str,
        initial_data: Value,
    ) -> Result<Vec<AgentOutput>, String> {
        let mut outputs = Vec::with_capacity(steps.len());
        let mut current_data = initial_data;

        for step in steps {
            let out = self
                .dispatch(step, AgentInput::new(initial_task, current_data))
                .await?;
            current_data = out.data.clone();
            outputs.push(out);
        }

        Ok(outputs)
    }

    /// Ask `RouterAgent` to classify the task and automatically route to either
    /// a single specialized agent or the full `data_processor -> analyzer -> reasoner` pipeline.
    pub async fn route_and_run(
        &self,
        task: &str,
        data: Value,
    ) -> Result<Vec<AgentOutput>, String> {
        let route_out = self
            .dispatch("router", AgentInput::new(task, data.clone()))
            .await?;
        let target = route_out
            .next_route
            .clone()
            .unwrap_or_else(|| "pipeline".to_string());

        let mut results = vec![route_out];
        match target.as_str() {
            "data_processor" | "analyzer" | "reasoner" => {
                results.push(self.dispatch(target.as_str(), AgentInput::new(task, data)).await?);
            }
            _ => {
                let mut pipe = self
                    .run_pipeline(&["data_processor", "analyzer", "reasoner"], task, data)
                    .await?;
                results.append(&mut pipe);
            }
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::model::ModelRole;
    use crate::mining::ai_provider::AiProvider;
    use async_trait::async_trait;

    struct MockProvider {
        reply: String,
    }

    #[async_trait]
    impl AiProvider for MockProvider {
        async fn generate(&self, _prompt: &str) -> Result<String, String> {
            Ok(self.reply.clone())
        }
        fn name(&self) -> &'static str {
            "mock"
        }
    }

    #[tokio::test]
    async fn test_route_and_run_pipeline() {
        let router_mock = Arc::new(MockProvider {
            reply: r#"{"summary":"Routed to pipeline","data":{},"next_route":"pipeline"}"#.to_string(),
        });
        let worker_mock = Arc::new(MockProvider {
            reply: r#"{"summary":"Processed","data":{"score":95},"reasoning":"Looks good"}"#.to_string(),
        });

        let registry = Arc::new(
            ModelRegistry::new(worker_mock.clone())
                .with_role(ModelRole::Router, router_mock),
        );
        let orchestrator = AgentOrchestrator::new(registry);

        let outputs = orchestrator
            .route_and_run("Analyze topic", serde_json::json!({"topic": "Rust AI"}))
            .await
            .unwrap();

        assert_eq!(outputs.len(), 4);
        assert_eq!(outputs[0].agent_id, "router");
        assert_eq!(outputs[1].agent_id, "data_processor");
        assert_eq!(outputs[2].agent_id, "analyzer");
        assert_eq!(outputs[3].agent_id, "reasoner");
        assert_eq!(outputs[3].data["score"], 95);
    }
}
