use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beat {
    pub vi_text: String,
    pub en_natural: String,
    pub en_literal_or_school: Option<String>,
    pub ipa: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Script {
    pub hook_vi: String,
    pub persona_key: String,
    pub template_key: String,
    pub beats: Vec<Beat>,
}

pub fn build_script(hook: &str, phrases: Vec<(String,String,Option<String>,Option<String>)>, persona: &str, template: &str) -> Script {
    let beats = phrases.into_iter().map(|(vi,en,lit,ipa)| Beat {
        vi_text: vi, en_natural: en, en_literal_or_school: lit, ipa
    }).collect();
    Script { hook_vi: hook.into(), persona_key: persona.into(), template_key: template.into(), beats }
}
