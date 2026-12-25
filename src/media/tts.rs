use crate::common::models::Script;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang { Vi, En }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioClip {
    pub path: String,
    pub duration_sec: f64,
    pub lang: Lang,
}

#[async_trait]
pub trait TtsProvider: Send + Sync {
    async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String>;
    fn name(&self) -> &'static str;
}

fn estimate_duration(text: &str, lang: Lang) -> f64 {
    let chars = text.chars().count() as f64;
    let cps = if lang == Lang::Vi { 13.0 } else { 14.0 };
    (chars / cps).max(0.9).min(4.0)
}

fn wav_duration(path: &str) -> Result<f64, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.len() < 44 { return Ok(estimate_duration("", Lang::Vi)); }
    // data chunk size at offset 40 (4 bytes, little endian)
    let size = u32::from_le_bytes([data[40], data[41], data[42], data[43]]) as f64;
    let rate = u32::from_le_bytes([data[24], data[25], data[26], data[27]]) as f64;
    let channels = u16::from_le_bytes([data[22], data[23]]) as f64;
    let bits = u16::from_le_bytes([data[34], data[35]]) as f64;
    if rate == 0.0 || channels == 0.0 || bits == 0.0 { return Ok(1.0); }
    Ok(size / (rate * channels * bits / 8.0))
}

#[derive(Debug, Clone)]
pub struct PiperTts {
    model: String,
}

impl PiperTts {
    pub fn new(model: &str) -> Self { Self { model: model.to_string() } }
    fn available() -> bool { std::process::Command::new("piper").arg("--version").output().is_ok() }
}

#[async_trait]
impl TtsProvider for PiperTts {
    async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String> {
        if !Self::available() { return Err("piper binary not found".into()); }
        let out = format!("/tmp/realish_tts_{}.wav", uuid_like());
        let mut child = std::process::Command::new("piper")
            .args(["--model", &self.model, "--output_file", &out])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        use std::io::Write;
        child.stdin.take().ok_or("no stdin")?.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        let _ = child.wait().map_err(|e| e.to_string())?;
        let dur = wav_duration(&out).unwrap_or_else(|_| estimate_duration(text, lang));
        Ok(AudioClip { path: out, duration_sec: dur, lang })
    }
    fn name(&self) -> &'static str { "piper" }
}

#[derive(Debug, Clone)]
pub struct EspeakTts { voice: String }

impl EspeakTts {
    pub fn new(voice: &str) -> Self { Self { voice: voice.to_string() } }
    fn available() -> bool { std::process::Command::new("espeak-ng").arg("--version").output().is_ok() }
}

#[async_trait]
impl TtsProvider for EspeakTts {
    async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String> {
        if !Self::available() { return Err("espeak-ng binary not found".into()); }
        let out = format!("/tmp/realish_tts_{}.wav", uuid_like());
        let status = std::process::Command::new("espeak-ng")
            .args(["-v", &self.voice, "-w", &out, text])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err(format!("espeak failed: {}", String::from_utf8_lossy(&status.stderr))); }
        let dur = wav_duration(&out).unwrap_or_else(|_| estimate_duration(text, lang));
        Ok(AudioClip { path: out, duration_sec: dur, lang })
    }
    fn name(&self) -> &'static str { "espeak-ng" }
}

#[derive(Debug, Clone)]
pub struct FfmpegToneTts;

#[async_trait]
impl TtsProvider for FfmpegToneTts {
    async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String> {
        let dur = estimate_duration(text, lang);
        let freq = if lang == Lang::Vi { 180.0 } else { 300.0 };
        let out = format!("/tmp/realish_tone_{}.wav", uuid_like());
        let ffmpeg_bin = std::env::var("REALISH_FFMPEG").unwrap_or_else(|_| "ffmpeg".into());
        let status = std::process::Command::new(&ffmpeg_bin)
            .args(["-y", "-f", "lavfi", "-i", &format!("sine=frequency={}:duration={}", freq, dur),
                   "-af", &format!("afade=t=in:st=0:d=0.05,afade=t=out:st={}:d=0.05", (dur - 0.05).max(0.0)),
                   "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", &out])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err("ffmpeg tone failed".into()); }
        Ok(AudioClip { path: out, duration_sec: dur, lang })
    }
    fn name(&self) -> &'static str { "ffmpeg-tone" }
}

#[derive(Debug, Clone)]
pub struct MockTts;

#[async_trait]
impl TtsProvider for MockTts {
    async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String> {
        FfmpegToneTts.synthesize(text, lang).await
    }
    fn name(&self) -> &'static str { "mock" }
}

fn uuid_like() -> String {
    use std::time::SystemTime;
    let n = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{:x}", n)
}

pub struct TtsManager {
    providers: HashMap<String, Box<dyn TtsProvider>>,
    active: String,
    fallback: Box<dyn TtsProvider>,
}

impl TtsManager {
    pub fn new() -> Self {
        let mut providers: HashMap<String, Box<dyn TtsProvider>> = HashMap::new();
        providers.insert("mock".to_string(), Box::new(MockTts));
        if let Ok(model) = std::env::var("REALISH_PIPER_MODEL") {
            providers.insert("piper".to_string(), Box::new(PiperTts::new(&model)));
        }
        if let Ok(voice) = std::env::var("REALISH_ESPEAK_VOICE") {
            let v = voice.clone();
            if EspeakTts::available() { providers.insert("espeak".to_string(), Box::new(EspeakTts::new(&v))); }
        }
        providers.insert("ffmpeg-tone".to_string(), Box::new(FfmpegToneTts));
        let active = "ffmpeg-tone".to_string(); // always available offline
        let fallback = Box::new(FfmpegToneTts);
        Self { providers, active, fallback }
    }
    pub fn set_active(&mut self, name: &str) -> Result<(), String> {
        if self.providers.contains_key(name) { self.active = name.to_string(); Ok(()) } else { Err(format!("tts '{}' not registered", name)) }
    }
    pub fn active_name(&self) -> &str { &self.active }
    pub fn list_providers(&self) -> Vec<String> { self.providers.keys().cloned().collect() }
    pub async fn synthesize(&self, text: &str, lang: Lang) -> Result<AudioClip, String> {
        match self.providers[&self.active].synthesize(text, lang).await {
            Ok(c) => Ok(c),
            Err(_) => self.fallback.synthesize(text, lang).await,
        }
    }
}

impl Default for TtsManager { fn default() -> Self { Self::new() } }

#[derive(Debug, Clone)]
pub struct BeatTiming {
    pub vi_start: f64,
    pub vi_dur: f64,
    pub countdown_start: f64,
    pub en_start: f64,
    pub en_dur: f64,
    pub beat_end: f64,
}

#[derive(Debug, Clone)]
pub struct Timeline {
    pub total_dur: f64,
    pub hook_dur: f64,
    pub beats: Vec<BeatTiming>,
}

#[derive(Debug, Clone)]
pub struct AudioMixer {
    ffmpeg: String,
    work_dir: String,
}

impl AudioMixer {
    pub fn new(work_dir: &str) -> Result<Self, String> {
        std::fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;
        Ok(Self { ffmpeg: std::env::var("REALISH_FFMPEG").unwrap_or_else(|_| "ffmpeg".into()), work_dir: work_dir.to_string() })
    }

    pub async fn build(&self, tts: &TtsManager, script: &Script, out_wav: &str) -> Result<Timeline, String> {
        let mut tl = Timeline { total_dur: 0.0, hook_dur: 0.0, beats: Vec::new() };
        std::fs::create_dir_all(&self.work_dir).map_err(|e| e.to_string())?;

        // hook
        let hook_clip = tts.synthesize(&script.hook_vi, Lang::Vi).await?;
        let hook_dur = hook_clip.duration_sec + 0.4;
        tl.hook_dur = hook_dur;

        let mut t = hook_dur;
        let mut pieces: Vec<String> = Vec::new();
        pieces.push(self.segment_wav(&hook_clip, 0.0, "hook")?);

        for (i, beat) in script.beats.iter().enumerate() {
            let vi = tts.synthesize(&beat.vi_text, Lang::Vi).await?;
            let en = tts.synthesize(&beat.en_natural, Lang::En).await?;
            let bt = BeatTiming {
                vi_start: t,
                vi_dur: vi.duration_sec,
                countdown_start: t + vi.duration_sec,
                en_start: t + vi.duration_sec + 2.4,
                en_dur: en.duration_sec,
                beat_end: t + vi.duration_sec + 2.4 + en.duration_sec + 0.5,
            };
            t = bt.beat_end;
            tl.beats.push(bt);

            let seg = format!("{}/seg_{}.wav", self.work_dir, i);
            let countdown = self.gen_countdown()?;
            let chime = self.gen_chime()?;
            // normalize all to 48000 mono s16
            let vi_n = self.normalize(&vi.path, &format!("{}/vi_{}.wav", self.work_dir, i))?;
            let en_n = self.normalize(&en.path, &format!("{}/en_{}.wav", self.work_dir, i))?;
            self.concat(&[&vi_n, &countdown, &en_n, &chime], &seg)?;
            pieces.push(seg);
        }

        let pre = format!("{}/pre_loudnorm.wav", self.work_dir);
        let pieces_ref: Vec<&str> = pieces.iter().map(|s| s.as_str()).collect();
        self.concat(&pieces_ref, &pre)?;
        tl.total_dur = t;

        // loudnorm to -14 LUFS
        let status = std::process::Command::new(&self.ffmpeg)
            .args(["-y", "-i", &pre, "-af", "loudnorm=I=-14:TP=-1.5:LRA=11", "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", out_wav])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() {
            return Err(format!("loudnorm failed: {}", String::from_utf8_lossy(&status.stderr)));
        }
        Ok(tl)
    }

    fn segment_wav(&self, clip: &AudioClip, pad: f64, tag: &str) -> Result<String, String> {
        let out = format!("{}/{}_seg.wav", self.work_dir, tag);
        self.normalize(&clip.path, &out)?;
        Ok(out)
    }

    fn gen_countdown(&self) -> Result<String, String> {
        let out = format!("{}/countdown.wav", self.work_dir);
        let b = format!("{}/beep900.wav", self.work_dir);
        self.gen_tone(900.0, 0.12, &b)?;
        let s = format!("{}/sil68.wav", self.work_dir);
        self.gen_silence(0.68, &s)?;
        self.concat(&[&b, &s, &b, &s, &b, &s], &out)?;
        Ok(out)
    }

    fn gen_chime(&self) -> Result<String, String> {
        let out = format!("{}/chime.wav", self.work_dir);
        let b = format!("{}/beep660.wav", self.work_dir);
        self.gen_tone(660.0, 0.4, &b)?;
        let s = format!("{}/sil10.wav", self.work_dir);
        self.gen_silence(0.1, &s)?;
        self.concat(&[&b, &s], &out)?;
        Ok(out)
    }

    fn gen_tone(&self, freq: f64, dur: f64, out: &str) -> Result<(), String> {
        let status = std::process::Command::new(&self.ffmpeg)
            .args(["-y", "-f", "lavfi", "-i", &format!("sine=frequency={}:duration={}", freq, dur),
                   "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", out])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err("gen_tone failed".into()); }
        Ok(())
    }

    fn gen_silence(&self, dur: f64, out: &str) -> Result<(), String> {
        let status = std::process::Command::new(&self.ffmpeg)
            .args(["-y", "-f", "lavfi", "-i", "anullsrc=channel_layout=mono:sample_rate=48000", "-t", &format!("{}", dur),
                   "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", out])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err("gen_silence failed".into()); }
        Ok(())
    }

    fn normalize(&self, input: &str, out: &str) -> Result<String, String> {
        let status = std::process::Command::new(&self.ffmpeg)
            .args(["-y", "-i", input, "-ar", "48000", "-ac", "1", "-c:a", "pcm_s16le", out])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err(format!("normalize failed: {}", String::from_utf8_lossy(&status.stderr))); }
        Ok(out.to_string())
    }

    fn concat(&self, inputs: &[&str], out: &str) -> Result<(), String> {
        let list = format!("{}/concat_list_{}.txt", self.work_dir, uuid_like());
        let mut content = String::new();
        for inp in inputs {
            content.push_str(&format!("file '{}'\n", Path::new(inp).to_string_lossy()));
        }
        std::fs::write(&list, &content).map_err(|e| e.to_string())?;
        let status = std::process::Command::new(&self.ffmpeg)
            .args(["-y", "-f", "concat", "-safe", "0", "-i", &list, "-c", "copy", out])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err(format!("concat failed: {}", String::from_utf8_lossy(&status.stderr))); }
        Ok(())
    }
}
