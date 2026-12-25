use crate::common::models::NewPhrasePair;
use crate::mining::miner::PhraseItem;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn generate(&self, prompt: &str) -> Result<String, String>;
    fn name(&self) -> &'static str;
}

#[derive(Debug, Clone)]
pub struct OllamaProvider {
    base: String,
    model: String,
    client: reqwest::blocking::Client,
}

impl OllamaProvider {
    pub fn new(base: &str, model: &str) -> Self {
        Self { base: base.to_string(), model: model.to_string(), client: reqwest::blocking::Client::new() }
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    async fn generate(&self, prompt: &str) -> Result<String, String> {
        let base = self.base.clone();
        let model = self.model.clone();
        let prompt = prompt.to_string();
        let client = self.client.clone();
        tokio::task::spawn_blocking(move || {
            let url = format!("{}/api/generate", base.trim_end_matches('/'));
            let body = serde_json::json!({
                "model": model,
                "prompt": prompt,
                "stream": false,
                "format": "json",
                "options": { "temperature": 0.7 }
            });
            let res: Result<OllamaResponse, _> = client.post(&url).json(&body).send().and_then(|r| r.json()).map_err(|e| e.to_string());
            res.map(|r| r.response)
        }).await.map_err(|e| e.to_string())?
    }

    fn name(&self) -> &'static str { "ollama" }
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

#[derive(Debug, Clone)]
pub struct HuggingFaceProvider {
    model: String,
    token: Option<String>,
    client: reqwest::blocking::Client,
}

impl HuggingFaceProvider {
    pub fn new(model: &str, token: Option<String>) -> Self {
        Self { model: model.to_string(), token, client: reqwest::blocking::Client::new() }
    }
}

#[async_trait]
impl AiProvider for HuggingFaceProvider {
    async fn generate(&self, prompt: &str) -> Result<String, String> {
        let model = self.model.clone();
        let token = self.token.clone();
        let prompt = prompt.to_string();
        let client = self.client.clone();
        tokio::task::spawn_blocking(move || {
            let url = format!("https://api-inference.huggingface.co/models/{}", model);
            let mut req = client.post(&url).json(&serde_json::json!({ "inputs": prompt }));
            if let Some(t) = &token { req = req.bearer_auth(t); }
            let res: Result<serde_json::Value, _> = req.send().and_then(|r| r.json()).map_err(|e| e.to_string());
            match res {
                Ok(v) => {
                    if let Some(arr) = v.as_array() {
                        let mut out = String::new();
                        for item in arr {
                            if let Some(t) = item.get("generated_text").and_then(|x| x.as_str()) {
                                out.push_str(t);
                                out.push('\n');
                            }
                        }
                        Ok(out)
                    } else if let Some(t) = v.get("generated_text").and_then(|x| x.as_str()) {
                        Ok(t.to_string())
                    } else {
                        Err(format!("unexpected HF response: {}", v))
                    }
                }
                Err(e) => Err(e),
            }
        }).await.map_err(|e| e.to_string())?
    }

    fn name(&self) -> &'static str { "huggingface" }
}

#[derive(Debug, Clone)]
pub struct MockAiProvider;

#[async_trait]
impl AiProvider for MockAiProvider {
    async fn generate(&self, _prompt: &str) -> Result<String, String> {
        // Deterministic free fallback: no external API required.
        Ok(r#"[{"vi_text":"Bớt nhảm nhí đi","en_natural":"Cut the crap","en_literal_or_school":"Stop talking nonsense","register_tag":"slang","naturalness_score":90},{"vi_text":"Đã bảo bạn rồi mà","en_natural":"I told you so","en_literal_or_school":"I have told you before","register_tag":"idiom","naturalness_score":88},{"vi_text":"Chocolate","en_natural":"Piece of cake","en_literal_or_school":"A piece of cake","register_tag":"idiom","naturalness_score":85},{"vi_text":"Không sao cả","en_natural":"No worries","en_literal_or_school":"It is nothing","register_tag":"casual","naturalness_score":82},{"vi_text":"Đón lấy tận nơi","en_natural":"Door to door","en_literal_or_school":"Pick up at the place","register_tag":"casual","naturalness_score":80}]"#.to_string())
    }

    fn name(&self) -> &'static str { "mock" }
}

pub struct AiManager {
    providers: HashMap<String, Box<dyn AiProvider>>,
    active: String,
}

impl AiManager {
    pub fn new() -> Self {
        let mut providers: HashMap<String, Box<dyn AiProvider>> = HashMap::new();
        providers.insert("mock".to_string(), Box::new(MockAiProvider));
        if let Ok(base) = std::env::var("REALISH_OLLAMA_BASE") {
            let model = std::env::var("REALISH_OLLAMA_MODEL").unwrap_or_else(|_| "llama3.2".into());
            providers.insert("ollama".to_string(), Box::new(OllamaProvider::new(&base, &model)));
        }
        if let Ok(model) = std::env::var("REALISH_HF_MODEL") {
            let token = std::env::var("REALISH_HF_TOKEN").ok();
            providers.insert("huggingface".to_string(), Box::new(HuggingFaceProvider::new(&model, token)));
        }
        let active = providers.keys().next().cloned().unwrap_or_else(|| "mock".into());
        Self { providers, active }
    }

    pub fn register(&mut self, name: impl Into<String>, provider: Box<dyn AiProvider>) {
        self.providers.insert(name.into(), provider);
    }

    pub fn set_active(&mut self, name: &str) -> Result<(), String> {
        if self.providers.contains_key(name) {
            self.active = name.to_string();
            Ok(())
        } else {
            Err(format!("provider '{}' not registered", name))
        }
    }

    pub fn active_name(&self) -> &str { &self.active }

    pub fn list_providers(&self) -> Vec<String> {
        self.providers.keys().cloned().collect()
    }

    pub async fn generate(&self, prompt: &str) -> Result<String, String> {
        self.providers[&self.active].generate(prompt).await
    }
}

impl Default for AiManager {
    fn default() -> Self { Self::new() }
}

pub fn build_prompt(mode: &str, hook: &str, n: usize) -> String {
    match mode {
        "movie_vs_real" => movie_prompt(hook, n),
        "school_vs_real" => school_prompt(hook, n),
        _ => generic_prompt(hook, n),
    }
}

fn movie_prompt(hook: &str, n: usize) -> String {
    format!(r#"
Bạn là biên tập nội dung tiếng Anh cho video Shorts/Reels (tiếng Việt cible).
Chế độ: movie_vs_real. Hãy tạo đúng {} cặp câu theo chủ đề hook: "{}".

Mỗi cặp: câu tiếng Việt (người ta thường NÓI trong phim Mỹ) ↔ câu tiếng Anh tự nhiên (native slang/idiom mà bản xứ thực sự dùng, KHÔNG phải bản dịch lớp học).

Trả về MẢNG JSON thuần túy, mỗi phần tử có các trường:
- vi_text: câu tiếng Việt (≤ 80 chữ)
- en_natural: câu tiếng Anh tự nhiên bản xứ (≤ 80 chữ, KHÔNG chứa dấu tiếng Việt, KHÔNG lẫn tiếng Việt)
- en_literal_or_school: ý nghĩa chính xác / bản dịch dumb (tùy chọn)
- register_tag: một trong ['slang','idiom','casual','movie']
- naturalness_score: số nguyên 70-100

Quy tắc chất lượng:
1. Không trùng lặp cặp câu đã có.
2. Không nhạy cảm, không vi phạm chính sách quảng cáo Meta/YouTube (không vũ lực, không khiêu dâm, không thịnh hành ma túy, không assault).
3. en_natural phải là tiếng Anh thuần túy.
4. Chỉ trả về mảng JSON, không giải thích thêm.
"#, n, hook)
}

fn school_prompt(hook: &str, n: usize) -> String {
    format!(r#"
Bạn là biên tập nội dung tiếng Anh cho video Shorts/Reels (tiếng Việt cible).
Chế độ: school_vs_real. Hãy tạo đúng {} cặp câu theo chủ đề hook: "{}".

Mỗi cặp: câu tiếng Anh sách giáo khoa/trường học (khô khan, ít dùng) ↔ câu tiếng Anh giao tiếp thực tế bản xứ hay dùng.

Trả về MẢNG JSON thuần túy, mỗi phần tử có các trường:
- vi_text: câu tiếng Việt nghĩa (≤ 80 chữ)
- en_natural: câu tiếng Anh giao tiếp thực tế (≤ 80 chữ, KHÔNG chứa dấu tiếng Việt, KHÔNG lẫn tiếng Việt)
- en_literal_or_school: câu tiếng Anh sách giáo khoa (tùy chọn)
- register_tag: một trong ['slang','idiom','casual','movie']
- naturalness_score: số nguyên 70-100

Quy tắc chất lượng:
1. Không trùng lặp cặp câu đã có.
2. Không nhạy cảm, không vi phạm chính sách quảng cáo Meta/YouTube.
3. en_natural phải là tiếng Anh thuần túy.
4. Chỉ trả về mảng JSON, không giải thích thêm.
"#, n, hook)
}

fn generic_prompt(hook: &str, n: usize) -> String {
    format!(r#"
Tạo {} cặp câu tiếng Việt ↔ tiếng Anh theo hook: "{}".
Trả về mảng JSON: [{{vi_text, en_natural, en_literal_or_school, register_tag, naturalness_score}}].
en_natural không được chứa dấu tiếng Việt. Chỉ trả về JSON.
"#, n, hook)
}

pub fn parse_phrase_items(json: &str) -> Result<Vec<PhraseItem>, String> {
    let text = json.trim();
    let text = text.strip_prefix("```json").unwrap_or(text);
    let text = text.strip_suffix("```").unwrap_or(text);
    let arr: Vec<serde_json::Value> = serde_json::from_str(text).map_err(|e| format!("JSON parse error: {}", e))?;
    let mut out = Vec::new();
    for v in arr {
        out.push(PhraseItem {
            vi_text: get_str(&v, "vi_text"),
            en_natural: get_str(&v, "en_natural"),
            en_literal_or_school: opt_str(&v, "en_literal_or_school"),
            ipa: opt_str(&v, "ipa"),
            register_tag: opt_str(&v, "register_tag"),
            context_note: opt_str(&v, "context_note"),
            naturalness_score: v.get("naturalness_score").and_then(|x| x.as_i64()).map(|x| x as i32),
        });
    }
    Ok(out)
}

fn get_str(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}
fn opt_str(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string())
}

impl NewPhrasePair {
    pub fn from_item(topic_id: i64, item: &PhraseItem) -> Self {
        Self {
            topic_id,
            vi_text: item.vi_text.clone(),
            en_natural: item.en_natural.clone(),
            en_literal_or_school: item.en_literal_or_school.clone(),
            ipa: item.ipa.clone(),
            register_tag: item.register_tag.clone(),
            context_note: item.context_note.clone(),
            naturalness_score: item.naturalness_score.unwrap_or(80),
        }
    }
}

/// OpenAI-compatible Chat Completions provider (supports OpenAI, OpenRouter,
/// GLM, DeepSeek, Groq, Together, and local Ollama `/v1` — matching FreeBuff's provider pattern).
#[derive(Debug, Clone)]
pub struct OpenAiCompatibleProvider {
    base_url: String,
    api_key: Option<String>,
    model: String,
    client: reqwest::blocking::Client,
}

impl OpenAiCompatibleProvider {
    pub fn new(base_url: &str, api_key: Option<String>, model: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            model: model.to_string(),
            client: reqwest::blocking::Client::new(),
        }
    }
}

#[async_trait]
impl AiProvider for OpenAiCompatibleProvider {
    async fn generate(&self, prompt: &str) -> Result<String, String> {
        let url = format!("{}/chat/completions", self.base_url);
        let api_key = self.api_key.clone();
        let model = self.model.clone();
        let prompt = prompt.to_string();
        let client = self.client.clone();

        tokio::task::spawn_blocking(move || {
            let body = serde_json::json!({
                "model": model,
                "messages": [
                    { "role": "user", "content": prompt }
                ],
                "temperature": 0.4
            });
            let mut req = client.post(&url).json(&body);
            if let Some(key) = &api_key {
                if !key.is_empty() {
                    req = req.bearer_auth(key);
                }
            }
            let resp = req.send().map_err(|e| e.to_string())?;
            let status = resp.status();
            let json: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
            if !status.is_success() {
                return Err(format!("HTTP {}: {}", status, json));
            }
            json.get("choices")
                .and_then(|c| c.get(0))
                .and_then(|c| c.get("message"))
                .and_then(|m| m.get("content"))
                .and_then(|t| t.as_str())
                .map(|s| s.to_string())
                .ok_or_else(|| format!("Unexpected OpenAI-compatible response: {}", json))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    fn name(&self) -> &'static str {
        "openai_compatible"
    }
}
