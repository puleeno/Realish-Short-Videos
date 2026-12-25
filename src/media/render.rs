use crate::common::models::Script;
use crate::media::tts::{BeatTiming, Timeline};
use std::path::Path;

pub struct VideoRenderer {
    ffmpeg: String,
    work_dir: String,
}

impl VideoRenderer {
    pub fn new(work_dir: &str) -> Result<Self, String> {
        std::fs::create_dir_all(work_dir).map_err(|e| e.to_string())?;
        Ok(Self { ffmpeg: std::env::var("REALISH_FFMPEG").unwrap_or_else(|_| "ffmpeg".into()), work_dir: work_dir.to_string() })
    }

    pub fn render(&self, script: &Script, timeline: &Timeline, audio_path: &str, out_mp4: &str) -> Result<(), String> {
        let font = resolve_font();
        let avatar = format!("{}/avatar.png", self.work_dir);
        let meme = format!("{}/meme.png", self.work_dir);
        self.gen_avatar(&avatar)?;
        self.gen_meme(&meme, script, &font)?;
        let filter = self.build_filtergraph(script, timeline, &font)?;

        let mut args: Vec<String> = vec![
            "-y".into(), "-i".into(), audio_path.into(),
            "-i".into(), avatar.clone(),
            "-i".into(), meme.clone(),
            "-filter_complex".into(), filter,
            "-map".into(), "[v]".into(),
            "-map".into(), "0:a".into(),
            "-c:v".into(), "libx264".into(),
            "-preset".into(), "veryfast".into(),
            "-crf".into(), "23".into(),
            "-pix_fmt".into(), "yuv420p".into(),
            "-r".into(), "30".into(),
            "-shortest".into(),
            "-c:a".into(), "aac".into(),
            "-b:a".into(), "128k".into(),
            "-movflags".into(), "+faststart".into(),
            out_mp4.into(),
        ];
        let status = std::process::Command::new(&self.ffmpeg)
            .args(args.iter().map(String::as_str))
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() {
            return Err(format!("render failed:\n{}", String::from_utf8_lossy(&status.stderr)));
        }
        Ok(())
    }

    fn gen_avatar(&self, out: &str) -> Result<(), String> {
        let status = std::process::Command::new(&self.ffmpeg)
            .args([
                "-y", "-f", "lavfi", "-i", "color=c=#2563eb:size=300x300",
                "-vf",
                "drawbox=x=50:y=50:w=200:h=220:color=white:thickness=6,\
                 drawbox=x=92:y=108:w=18:h=18:color=black:thickness=fill,\
                 drawbox=x=190:y=108:w=18:h=18:color=black:thickness=fill,\
                 drawbox=x=110:y=150:w=80:h=5:color=black:thickness=fill",
                "-frames:v", "1", out,
            ])
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err(format!("gen_avatar: {}", String::from_utf8_lossy(&status.stderr))); }
        Ok(())
    }

    fn gen_meme(&self, out: &str, script: &Script, font: &str) -> Result<(), String> {
        let mut vf = "drawbox=x=0:y=0:w=668:h=70:color=black@0.5:thickness=fill,".to_string();
        vf.push_str("drawbox=x=0:y=650:w=668:h=70:color=black@0.6:thickness=fill,");
        let title = escape(&script.persona_key);
        if !font.is_empty() {
            vf.push_str(&format!("drawtext=fontfile='{}':text='{}':x=(w-text_w)/2:y=32:fontsize=40:fontcolor=white,", font, title));
        } else {
            vf.push_str(&format!("drawtext=text='{}':x=(w-text_w)/2:y=32:fontsize=40:fontcolor=white,", title));
        }
        let hook = escape(&script.hook_vi);
        if !font.is_empty() {
            vf.push_str(&format!("drawtext=fontfile='{}':text='{}':x=(w-text_w)/2:y=680:fontsize=24:fontcolor=white", font, hook));
        } else {
            vf.push_str(&format!("drawtext=text='{}':x=(w-text_w)/2:y=680:fontsize=24:fontcolor=white", hook));
        }
        let args = [
            "-y", "-f", "lavfi", "-i", "color=c=#334155:size=668x720",
            "-vf", &vf,
            "-frames:v", "1", out,
        ];
        let status = std::process::Command::new(&self.ffmpeg)
            .args(args)
            .output().map_err(|e| e.to_string())?;
        if !status.status.success() { return Err(format!("gen_meme: {}", String::from_utf8_lossy(&status.stderr))); }
        Ok(())
    }

    fn build_filtergraph(&self, script: &Script, timeline: &Timeline, font: &str) -> Result<String, String> {
        let total = format!("{:.2}", timeline.total_dur.max(1.0));
        let mut f: Vec<String> = Vec::new();
        f.push(format!("color=c=black:size=1080x1920:d={}[base]", total));
        f.push(format!("color=c=#111827:size=412x1920:d={}[left]", total));
        f.push("[base][left]overlay=0:0[lr]".into());
        f.push(format!("color=c=#1f2937:size=668x1920:d={}[right]", total));
        f.push("[lr][right]overlay=412:0[panel]".into());
        f.push("[1:v]scale=300:300[avatar]".into());
        f.push("[panel][avatar]overlay=56:610[withavatar]".into());
        f.push("[2:v]scale=668x720[meme]".into());
        f.push("[withavatar][meme]overlay=412:60[basev]".into());
        // animated mouth on avatar area (absolute coords on 1080x1920 canvas)
        f.push("[basev]drawbox=x=166:y=788:w=80:h=52:color=black:thickness=fill:enable='lt(mod(t,0.16),0.09)'[vmouth]".into());
        f.push("[vmouth]drawbox=x=166:y=794:w=80:h=6:color=black:thickness=fill:enable='gte(mod(t,0.16),0.09)'[vmouth2]".into());
        // section divider line between columns
        f.push("[vmouth2]drawbox=x=412:y=0:w=2:h=1920:color=#374151:thickness=fill[vline]".into());

        let mut cur = "vline".to_string();
        // title
        let title_raw = "TIẾNG VIỆT  \u{2194}  TIẾNG ANH";
        let title_esc = escape(title_raw);
        let title = if !font.is_empty() {
            format!("drawtext=fontfile='{}':text='{}':x=460:y=795:fontsize=32:fontcolor=#fbbf24", font, title_esc)
        } else {
            format!("drawtext=text='{}':x=460:y=795:fontsize=32:fontcolor=#fbbf24", title_esc)
        };
        f.push(format!("[{}]{}[vt]", cur, title));
        cur = "vt".to_string();

        let mut row_y: f64 = 845.0;
        for (i, beat) in script.beats.iter().enumerate() {
            let vs = format!("{:.3}", timeline.beats[i].vi_start);
            let be = format!("{:.3}", timeline.beats[i].beat_end);
            let row_text = format!("{}  \u{2192}  {}", escape(&beat.vi_text), escape(&beat.en_natural));
            let normal = if !font.is_empty() {
                format!("drawtext=fontfile='{}':text='{}':x=460:y={:.0}:fontsize=26:fontcolor=white:enable='gte(t,{})'",
                    font, row_text, row_y, vs)
            } else {
                format!("drawtext=text='{}':x=460:y={:.0}:fontsize=26:fontcolor=white:enable='gte(t,{})'",
                    row_text, row_y, vs)
            };
            let highlight = if !font.is_empty() {
                format!("drawtext=fontfile='{}':text='{}':x=460:y={:.0}:fontsize=28:fontcolor=#fbbf24:enable='gte(t,{})*lt(t,({}))'",
                    font, row_text, row_y, vs, be)
            } else {
                format!("drawtext=text='{}':x=460:y={:.0}:fontsize=28:fontcolor=#fbbf24:enable='gte(t,{})*lt(t,({}))'",
                    row_text, row_y, vs, be)
            };
            let boxhl = format!("drawbox=x=450:y={:.0}:w=610:h=40:color=white@0.10:thickness=fill:enable='gte(t,{})*lt(t,({}))'",
                row_y - 8.0, vs, be);
        f.push(format!("[{}]{}[r{}n]", cur, normal, i));
        cur = format!("r{}n", i);
        f.push(format!("[{}]{}[r{}h]", cur, highlight, i));
        cur = format!("r{}h", i);
        f.push(format!("[{}]{}[r{}b]", cur, boxhl, i));
        cur = format!("r{}b", i);
        row_y += 118.0;
    }
    // cinematic polish learned from OpenCut's effects system: subtle vignette
    // plus fade in/out so the Short does not cut abruptly.
    let fade_out_start = (timeline.total_dur - 0.8).max(0.0);
    f.push(format!(
        "[{}]vignette=PI/4,fade=t=in:st=0:d=0.8,fade=t=out:st={:.2}:d=0.8[polished]",
        cur, fade_out_start
    ));
    cur = "polished".to_string();
    // expose final video as [v] and a dummy dump output
    f.push(format!("[{}]split=2[v][dump]; [dump]nullsink", cur));
    Ok(f.join(";"))
    }
}

fn resolve_font() -> String {
    let candidates = [
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/Library/Fonts/Arial.ttf",
        "/System/Library/Fonts/Helvetica.ttf",
        "/System/Library/Fonts/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ];
    for c in candidates {
        if Path::new(c).exists() { return c.to_string(); }
    }
    String::new()
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ':' => out.push_str("\\:"),
            '\'' => out.push_str("\\'"),
            '[' => out.push_str("\\[") ,
            ']' => out.push_str("\\]"),
            ',' => out.push_str("\\,"),
            '%' => out.push_str("\\%"),
            _ => out.push(ch),
        }
    }
    out
}
