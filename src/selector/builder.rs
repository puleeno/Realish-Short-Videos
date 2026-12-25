use crate::common::models::{Beat, Script};

pub fn build_script(hook: &str, phrases: Vec<(String,String,Option<String>,Option<String>)>, persona: &str, template: &str) -> Script {
    let beats = phrases.into_iter().map(|(vi,en,lit,ipa)| Beat {
        vi_text: vi, en_natural: en, en_literal_or_school: lit, ipa
    }).collect();
    Script { hook_vi: hook.into(), persona_key: persona.into(), template_key: template.into(), beats }
}
