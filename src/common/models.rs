use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Topic {
    pub id: Option<i64>,
    pub slug: String,
    pub name_vi: String,
    pub hook_vi: String,
    pub mode: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhrasePair {
    pub id: Option<i64>,
    pub topic_id: i64,
    pub vi_text: String,
    pub en_natural: String,
    pub en_literal_or_school: Option<String>,
    pub ipa: Option<String>,
    pub register_tag: Option<String>,
    pub context_note: Option<String>,
    pub naturalness_score: i32,
    pub content_hash: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPhrasePair {
    pub topic_id: i64,
    pub vi_text: String,
    pub en_natural: String,
    pub en_literal_or_school: Option<String>,
    pub ipa: Option<String>,
    pub register_tag: Option<String>,
    pub context_note: Option<String>,
    pub naturalness_score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoJob {
    pub id: Option<i64>,
    pub topic_id: i64,
    pub phrase_ids: Vec<i64>,
    pub persona_key: String,
    pub template_key: String,
    pub status: String,
    pub script_json: Option<String>,
    pub audio_path: Option<String>,
    pub video_path: Option<String>,
    pub error_msg: Option<String>,
    pub created_at: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialPublication {
    pub id: Option<i64>,
    pub video_job_id: i64,
    pub platform: String,
    pub external_id: Option<String>,
    pub post_url: Option<String>,
    pub status: String,
    pub payload_json: Option<String>,
    pub published_at: Option<String>,
}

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

impl Script {
    pub fn total_beats(&self) -> usize {
        self.beats.len()
    }
}
