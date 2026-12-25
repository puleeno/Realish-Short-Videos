use crate::common::models::NewPhrasePair;
use crate::db::Db;
use crate::mining::ai_provider::{AiManager, parse_phrase_items};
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
    if item.vi_text.len() > 90 || item.en_natural.len() > 90 { return false; }
    let vi_chars = "àáảãạăắằẳẵặâấầẩẫậèéẻẽẹêếềểễệìíỉĩịòóỏõọôốồổỗộơớờởỡợùúủũụưứừửữựỳýỷỹỵđ";
    if item.en_natural.chars().any(|c| vi_chars.contains(c)) { return false; }
    true
}

pub struct Miner {
    db: Db,
    ai: AiManager,
}

impl Miner {
    pub fn new(db: Db, ai: AiManager) -> Self { Self { db, ai } }

    pub fn ai_manager(&self) -> &AiManager { &self.ai }

    pub fn set_active_provider(&mut self, name: &str) -> Result<(), String> {
        self.ai.set_active(name)
    }

    pub fn active_provider(&self) -> &str { self.ai.active_name() }

    pub fn list_providers(&self) -> Vec<String> { self.ai.list_providers() }

    pub async fn mine_topic(&self, topic_id: i64, mode: &str, hook: &str, n: usize) -> Result<usize, String> {
        let prompt = crate::mining::ai_provider::build_prompt(mode, hook, n);
        let json = self.ai.generate(&prompt).await?;
        let items = parse_phrase_items(&json)?;

        let existing_hashes: Vec<String> = {
            let conn = self.db.conn()?;
            let mut stmt = conn.prepare("SELECT content_hash FROM phrase_pairs WHERE topic_id = ?1").map_err(|e| e.to_string())?;
            let rows = stmt.query_map(rusqlite::params![topic_id], |r| r.get(0)).map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for row in rows { out.push(row.map_err(|e| e.to_string())?); }
            out
        };

        let mut inserted = 0usize;
        for item in items {
            if !guardrail(&item) { continue; }
            let hash = crate::common::hash::content_hash(&item.vi_text, &item.en_natural);
            if existing_hashes.iter().any(|h| h == &hash) { continue; }
            let np = NewPhrasePair::from_item(topic_id, &item);
            self.db.insert_phrase_pair(&np)?;
            inserted += 1;
        }
        Ok(inserted)
    }
}
