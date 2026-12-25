use crate::common::models::{Script, SocialPublication, VideoJob};
use crate::db::Db;
use crate::publisher::platform::PlatformPublisher;
use crate::publisher::providers::{FacebookPublisher, InstagramPublisher, ThreadsPublisher, XPublisher, YouTubePublisher};
use std::collections::HashMap;

pub struct PublisherOrchestrator {
    db: Db,
    publishers: Vec<Box<dyn PlatformPublisher>>,
}

impl PublisherOrchestrator {
    pub fn new(db: Db) -> Self {
        let publishers: Vec<Box<dyn PlatformPublisher>> = vec![
            Box::new(YouTubePublisher::new()),
            Box::new(FacebookPublisher::new()),
            Box::new(XPublisher::new()),
            Box::new(ThreadsPublisher::new()),
            Box::new(InstagramPublisher::new()),
        ];
        Self { db, publishers }
    }

    pub async fn publish_job(&self, job: &VideoJob, video_path: &str, script: &Script) -> Result<Vec<SocialPublication>, String> {
        let job_id = job.id.ok_or("video_job has no id")?;
        let mut results: Vec<SocialPublication> = Vec::new();
        let mut links: HashMap<String, String> = HashMap::new();

        for p in &self.publishers {
            let platform = p.platform().to_string();
            let idem = self.db.get_publication(job_id, &platform)?;
            if let Some(existing) = &idem {
                if existing.status == "done" || existing.status == "published" {
                    if let Some(u) = &existing.post_url { links.insert(platform.clone(), u.clone()); }
                    results.push(existing.clone());
                    continue;
                }
            }

            let caption = self.caption_for(&platform, job, script, &links);
            match p.upload(video_path, &caption).await {
                Ok(url) => {
                    links.insert(platform.clone(), url.clone());
                    let pub_ = SocialPublication {
                        id: None,
                        video_job_id: job_id, platform: platform.clone(), external_id: Some(url.clone()),
                        post_url: Some(url.clone()), status: "done".into(), payload_json: None, published_at: None,
                    };
                    let pub_id = self.db.insert_publication(&pub_)?;
                    self.db.update_publication_status(pub_id, "done", Some(&url), Some(&url))?;
                    results.push(pub_);
                }
                Err(e) => {
                    let pub_ = SocialPublication {
                        id: None,
                        video_job_id: job_id, platform: platform.clone(), external_id: None, post_url: None,
                        status: "failed".into(), payload_json: Some(e.clone()), published_at: None,
                    };
                    let pub_id = self.db.insert_publication(&pub_)?;
                    let _ = self.db.update_publication_status(pub_id, "failed", None, None);
                    results.push(pub_);
                }
            }
        }
        Ok(results)
    }

    fn caption_for(&self, platform: &str, job: &VideoJob, script: &Script, links: &HashMap<String, String>) -> String {
        let pairs: Vec<String> = script.beats.iter().map(|b| format!("• {} → {}", b.vi_text, b.en_natural)).collect();
        let summary = pairs.join("\n");
        let yt = links.get("youtube").cloned().unwrap_or_else(|| "link-youtube".into());
        let fb = links.get("facebook").cloned().unwrap_or_else(|| "link-facebook".into());
        match platform {
            "x" => format!("{} 🎬 {}\n{} #TiengAnh #Shorts #HocTiengAnh", script.hook_vi, yt, summary.lines().take(3).collect::<Vec<_>>().join(" ")),
            "threads" => format!("{}\n\n{}\n\n🔗 {}\n🔗 {}", script.hook_vi, summary, yt, fb),
            "instagram" => format!("{}\n\n{}\n\nLink Reels trong bình luận/bio.\n🔗 {}", script.hook_vi, summary, yt),
            _ => format!("{}\n\n{}\n🔗 {}", script.hook_vi, summary, yt),
        }
    }
}
