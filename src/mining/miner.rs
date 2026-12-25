use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseItem {
    pub vi_text: String,
    pub en_natural: String,
    pub en_literal_or_school: Option<String>,
    pub ipa: Option<String>,
    pub register_tag: Option<String>,
    pub context_note: Option<String>,
    pub naturalness_score: Option<i32>,
}

pub fn guardrail(item: &PhraseItem) -> bool {
    if item.vi_text.is_empty() || item.en_natural.is_empty() { return false; }
    if item.vi_text.len() > 80 || item.en_natural.len() > 80 { return false; }
    // reject vietnamese diacritics in en_natural
    let vi_chars = "àáảãạăắằẳẵặâấầẩẫậèéẻẽẹêếềểễệìíỉĩịòóỏõọôốồổỗộơớờởỡợùúủũụưứừửữựỳýỷỹỵđ";
    if item.en_natural.chars().any(|c| vi_chars.contains(c)) { return false; }
    true
}
