use super::{Agent, AgentContext, AgentDef, AgentInput, AgentOutput};
use crate::agents::model::ModelRole;
use async_trait::async_trait;
use serde_json::Value;

fn extract_json(raw: &str) -> Value {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return v;
    }
    if let Some(start) = trimmed.find("```json") {
        let rest = &trimmed[start + 7..];
        if let Some(end) = rest.find("```") {
            if let Ok(v) = serde_json::from_str::<Value>(rest[..end].trim()) {
                return v;
            }
        }
    }
    if let (Some(s), Some(e)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if s < e {
            if let Ok(v) = serde_json::from_str::<Value>(&trimmed[s..=e]) {
                return v;
            }
        }
    }
    serde_json::json!({ "raw_text": trimmed })
}

async fn run_llm_agent(
    def: &AgentDef,
    ctx: &AgentContext,
    input: &AgentInput,
) -> Result<AgentOutput, String> {
    let provider = ctx.models.get(def.model_role);
    let prompt = format!(
        "{system}\n\nTask: {task}\nInput Data (JSON):\n{data}\n\nRespond ONLY with valid JSON containing keys: \"summary\" (string), \"data\" (object/array), and optionally \"reasoning\" (string) and \"next_route\" (string).",
        system = def.system_prompt,
        task = input.task,
        data = serde_json::to_string_pretty(&input.data).unwrap_or_else(|_| "{}".to_string()),
    );

    let raw = provider.generate(&prompt).await?;
    let parsed = extract_json(&raw);

    let summary = parsed
        .get("summary")
        .and_then(|v| v.as_str())
        .unwrap_or("Completed")
        .to_string();
    let data = parsed.get("data").cloned().unwrap_or_else(|| parsed.clone());
    let reasoning = parsed
        .get("reasoning")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let next_route = parsed
        .get("next_route")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(AgentOutput {
        agent_id: def.id.to_string(),
        summary,
        data,
        reasoning,
        next_route,
    })
}

/// 1. Router Agent: classifies intent and routes to the right agent or pipeline.
pub struct RouterAgent {
    def: AgentDef,
}

impl RouterAgent {
    pub fn new() -> Self {
        Self {
            def: AgentDef {
                id: "router",
                display_name: "Router Agent",
                model_role: ModelRole::Router,
                system_prompt: "You are the Realish Router Agent. Analyze the user's task and input data, then choose the best next_route among: \"data_processor\", \"analyzer\", \"reasoner\", or \"pipeline\" (runs data_processor -> analyzer -> reasoner).",
            },
        }
    }
}

impl Default for RouterAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for RouterAgent {
    fn def(&self) -> &AgentDef {
        &self.def
    }

    async fn run(&self, ctx: &AgentContext, input: AgentInput) -> Result<AgentOutput, String> {
        run_llm_agent(&self.def, ctx, &input).await
    }
}

/// 2. Data Processor Agent: cleans, normalizes, and structures raw data.
pub struct DataProcessorAgent {
    def: AgentDef,
}

impl DataProcessorAgent {
    pub fn new() -> Self {
        Self {
            def: AgentDef {
                id: "data_processor",
                display_name: "Data Processor Agent",
                model_role: ModelRole::DataProcessor,
                system_prompt: "You are the Realish Data Processor Agent. Clean, deduplicate, normalize, and extract structured JSON fields from raw input data (topics, phrase pairs, video job metadata, or logs).",
            },
        }
    }
}

impl Default for DataProcessorAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for DataProcessorAgent {
    fn def(&self) -> &AgentDef {
        &self.def
    }

    async fn run(&self, ctx: &AgentContext, input: AgentInput) -> Result<AgentOutput, String> {
        run_llm_agent(&self.def, ctx, &input).await
    }
}

/// 3. Analyzer Agent: detects patterns, scores quality, and surfaces insights.
pub struct AnalyzerAgent {
    def: AgentDef,
}

impl AnalyzerAgent {
    pub fn new() -> Self {
        Self {
            def: AgentDef {
                id: "analyzer",
                display_name: "Analyzer Agent",
                model_role: ModelRole::Analyzer,
                system_prompt: "You are the Realish Data Analyzer Agent. Analyze structured data to find patterns, trends, engagement signals, bottlenecks, and quality scores.",
            },
        }
    }
}

impl Default for AnalyzerAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for AnalyzerAgent {
    fn def(&self) -> &AgentDef {
        &self.def
    }

    async fn run(&self, ctx: &AgentContext, input: AgentInput) -> Result<AgentOutput, String> {
        run_llm_agent(&self.def, ctx, &input).await
    }
}

/// 4. Reasoner Agent: performs multi-step reasoning and synthesizes decisions.
pub struct ReasonerAgent {
    def: AgentDef,
}

impl ReasonerAgent {
    pub fn new() -> Self {
        Self {
            def: AgentDef {
                id: "reasoner",
                display_name: "Reasoner Agent",
                model_role: ModelRole::Reasoner,
                system_prompt: "You are the Realish Reasoner Agent. Perform step-by-step reasoning over analysis results, weigh trade-offs, and produce actionable recommendations or execution plans.",
            },
        }
    }
}

impl Default for ReasonerAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for ReasonerAgent {
    fn def(&self) -> &AgentDef {
        &self.def
    }

    async fn run(&self, ctx: &AgentContext, input: AgentInput) -> Result<AgentOutput, String> {
        run_llm_agent(&self.def, ctx, &input).await
    }
}
