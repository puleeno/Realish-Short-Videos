use crate::common::models::{PhrasePair, Script, VideoJob};
use crate::db::Db;
use crate::media::render::VideoRenderer;
use crate::media::tts::{AudioClip, AudioMixer, Lang, TtsManager};
use crate::publisher::orchestrator::PublisherOrchestrator;
use crate::selector::builder::build_script;
use std::path::Path;

pub struct Worker {
    db: Db,
    tts: TtsManager,
    mixer: AudioMixer,
    renderer: VideoRenderer,
    orch: PublisherOrchestrator,
}

impl Worker {
    pub fn new(db: Db) -> Result<Self, String> {
        Ok(Self {
            tts: TtsManager::new(),
            mixer: AudioMixer::new("data/audio")?,
            renderer: VideoRenderer::new("data/render")?,
            orch: PublisherOrchestrator::new(db.clone()),
            db,
        })
    }

    pub fn tts_manager(&mut self) -> &mut TtsManager { &mut self.tts }

    pub fn set_tts_provider(&mut self, name: &str) -> Result<(), String> {
        self.tts.set_active(name)
    }

    pub async fn run_job(&self, job: &VideoJob) -> Result<(), String> {
        let topic = self.db.get_topic(job.topic_id)?.ok_or("topic not found")?;
        let phrases: Vec<PhrasePair> = self.db.get_phrases_by_ids(&job.phrase_ids)?;

        // build script
        let pairs: Vec<(String, String, Option<String>, Option<String>)> = phrases.iter().map(|p| {
            (p.vi_text.clone(), p.en_natural.clone(), p.en_literal_or_school.clone(), p.ipa.clone())
        }).collect();
        let script = build_script(&topic.hook_vi, pairs, &job.persona_key, &job.template_key);

        // record usage
        for p in &phrases { self.db.record_usage(p.id.unwrap_or(0), job.id.unwrap_or(0))?; }

        // stage: audio
        self.db.update_job(job.id.unwrap_or(0), "audio", None, None, None)?;
        let mut clips: Vec<AudioClip> = Vec::new();
        let hook = self.tts.synthesize(&script.hook_vi, Lang::Vi).await?;
        clips.push(hook.clone());
        for b in &script.beats {
            clips.push(self.tts.synthesize(&b.vi_text, Lang::Vi).await?);
            clips.push(self.tts.synthesize(&b.en_natural, Lang::En).await?);
        }

        let audio_path = format!("data/audio/job_{}.wav", job.id.unwrap_or(0));
        let timeline = self.mixer.build(&self.tts, &script, &audio_path).await?;
        self.db.update_job(job.id.unwrap_or(0), "audio", Some(&audio_path), None, None)?;
        self.db.set_job_script(job.id.unwrap_or(0), &serde_json::to_string(&script).map_err(|e| e.to_string())?)?;

        // stage: rendering
        self.db.update_job(job.id.unwrap_or(0), "rendering", Some(&audio_path), None, None)?;
        let video_path = format!("data/render/job_{}.mp4", job.id.unwrap_or(0));
        self.renderer.render(&script, &timeline, &audio_path, &video_path)?;
        self.db.update_job(job.id.unwrap_or(0), "rendering", Some(&audio_path), Some(&video_path), None)?;

        // stage: publishing
        self.db.update_job(job.id.unwrap_or(0), "publishing", Some(&audio_path), Some(&video_path), None)?;
        self.orch.publish_job(job, &video_path, &script).await?;
        self.db.update_job(job.id.unwrap_or(0), "done", Some(&audio_path), Some(&video_path), None)?;
        Ok(())
    }

    pub fn ensure_dirs() -> Result<(), String> {
        for d in ["data", "data/audio", "data/render"] {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}