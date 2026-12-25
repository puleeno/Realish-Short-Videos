use std::time::Duration;

use realish::mining::ai_provider::AiManager;
use realish::mining::miner::Miner;
use realish::media::render::VideoRenderer;
use realish::media::tts::{AudioMixer, TtsManager, Lang};
use realish::db::Db;
use realish::selector::picker::Picker;

#[tokio::test]
async fn end_to_end_pipeline() {
    let tmp = std::env::temp_dir().join(format!("realish_test_{}", std::process::id()));
    let db_path = tmp.join("test.db");
    let _ = std::fs::remove_dir_all(&tmp);

    let db = Db::open(db_path.to_str().unwrap()).unwrap();
    db.seed_topics().unwrap();
    assert_eq!(db.seed_topics().unwrap(), 0, "second seed should be idempotent");

    let mut ai = AiManager::new();
    ai.set_active("mock").unwrap();
    let miner = Miner::new(db.clone(), ai);
    let inserted = miner.mine_topic(1, "movie_vs_real", "Khi tôi cày phim Mỹ quá nhiều...", 5).await.unwrap();
    assert!(inserted >= 3, "expected some phrases, got {}", inserted);

    let phrases = Picker::select(&db, 1, 3, None).unwrap();
    assert_eq!(phrases.len(), 3);
    assert!(phrases.iter().all(|p| !p.vi_text.is_empty() && !p.en_natural.is_empty()));

    let script = realish::selector::picker::Picker::build_script(
        "Khi tôi cày phim Mỹ quá nhiều...",
        &phrases,
        "mascot_default",
        "two_column",
    );
    assert_eq!(script.beats.len(), 3);

    let audio = AudioMixer::new(tmp.join("audio").to_str().unwrap()).unwrap();
    let tts = TtsManager::new();
    let audio_path = tmp.join("out.wav").to_str().unwrap().to_string();
    let timeline = audio.build(&tts, &script, &audio_path).await.unwrap();
    assert!(timeline.total_dur > 5.0, "audio too short: {}", timeline.total_dur);

    let renderer = VideoRenderer::new(tmp.join("render").to_str().unwrap()).unwrap();
    let video_path = tmp.join("out.mp4").to_str().unwrap().to_string();
    renderer.render(&script, &timeline, &audio_path, &video_path).unwrap();
    assert!(std::path::Path::new(&video_path).exists(), "video not created");
    let size = std::fs::metadata(&video_path).unwrap().len();
    assert!(size > 1000, "video too small: {} bytes", size);
}

#[tokio::test]
async fn miner_avoids_duplicate_hashes() {
    let tmp = std::env::temp_dir().join(format!("realish_dup_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let db = Db::open(tmp.join("t.db").to_str().unwrap()).unwrap();
    db.seed_topics().unwrap();
    let mut ai = AiManager::new();
    ai.set_active("mock").unwrap();
    let miner = Miner::new(db.clone(), ai);
    let first = miner.mine_topic(2, "school_vs_real", "hook", 5).await.unwrap();
    let second = miner.mine_topic(2, "school_vs_real", "hook", 5).await.unwrap();
    assert_eq!(first, 5);
    assert_eq!(second, 0, "mock provider is deterministic so re-mine must add 0 new");
}

#[tokio::test]
async fn tts_and_timing() {
    let tts = TtsManager::new();
    let clip = tts.synthesize("Xin chào", Lang::Vi).await.unwrap();
    assert!(clip.duration_sec > 0.5);
}
