use crate::common::hash::content_hash;
use crate::common::models::{NewPhrasePair, PhrasePair, SocialPublication, Topic, VideoJob};
use rusqlite::Connection;
use std::path::Path;

fn sq<T>(r: rusqlite::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

#[derive(Clone)]
pub struct Db {
    path: String,
}

impl Db {
    pub fn open(path: &str) -> Result<Self, String> {
        if let Some(parent) = Path::new(path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let schema = include_str!("../../assets/schema.sql");
        conn.execute_batch(schema).map_err(|e| e.to_string())?;
        Ok(Self { path: path.to_string() })
    }

    pub(crate) fn conn(&self) -> Result<Connection, String> {
        Connection::open(&self.path).map_err(|e| e.to_string())
    }

    pub fn seed_topics(&self) -> Result<usize, String> {
        let conn = self.conn()?;
        let topics = [
            ("movie_vs_real", "Phim Mỹ vs Thực tế", "Khi tôi cày phim Mỹ quá nhiều...", "movie_vs_real"),
            ("school_vs_real", "Tiếng Anh trường vs Thực tế", "Khi tôi học tiếng Anh ở trường quá nhiều...", "school_vs_real"),
        ];
        let mut n = 0;
        for (slug, name, hook, mode) in topics {
            let affected = sq(conn.execute(
                "INSERT OR IGNORE INTO topics (slug,name_vi,hook_vi,mode) VALUES (?1,?2,?3,?4)",
                rusqlite::params![slug, name, hook, mode],
            ))?;
            n += affected;
        }
        Ok(n)
    }

    pub fn list_topics(&self) -> Result<Vec<Topic>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare(
            "SELECT id,slug,name_vi,hook_vi,mode,is_active FROM topics ORDER BY id"
        ))?;
        let rows = sq(stmt.query_map([], |r| {
            Ok(Topic {
                id: r.get(0)?,
                slug: r.get(1)?,
                name_vi: r.get(2)?,
                hook_vi: r.get(3)?,
                mode: r.get(4)?,
                is_active: r.get::<_, i32>(5)? != 0,
            })
        }))?;
        let mut out = Vec::new();
        for row in rows { out.push(sq(row)?); }
        Ok(out)
    }

    pub fn insert_phrase_pair(&self, np: &NewPhrasePair) -> Result<i64, String> {
        let conn = self.conn()?;
        let hash = content_hash(&np.vi_text, &np.en_natural);
        if let Some(id) = self.find_id_by_hash(&conn, &hash)? {
            return Ok(id);
        }
        sq(conn.execute(
            "INSERT INTO phrase_pairs (topic_id,vi_text,en_natural,en_literal_or_school,ipa,register_tag,context_note,naturalness_score,content_hash,status)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,'approved')",
            rusqlite::params![
                np.topic_id, np.vi_text, np.en_natural, np.en_literal_or_school,
                np.ipa, np.register_tag, np.context_note, np.naturalness_score, hash,
            ],
        ))?;
        Ok(conn.last_insert_rowid())
    }

    fn find_id_by_hash(&self, conn: &Connection, hash: &str) -> Result<Option<i64>, String> {
        let mut stmt = sq(conn.prepare("SELECT id FROM phrase_pairs WHERE content_hash = ?1"))?;
        let mut rows = sq(stmt.query(rusqlite::params![hash]))?;
        if let Some(row) = sq(rows.next())? {
            Ok(Some(sq(row.get(0))?))
        } else {
            Ok(None)
        }
    }

    pub fn list_approved_phrases(&self, topic_id: i64) -> Result<Vec<PhrasePair>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare(
            "SELECT id,topic_id,vi_text,en_natural,en_literal_or_school,ipa,register_tag,context_note,naturalness_score,content_hash,status
             FROM phrase_pairs WHERE topic_id = ?1 AND status = 'approved' ORDER BY naturalness_score DESC, id"
        ))?;
        let rows = sq(stmt.query_map(rusqlite::params![topic_id], |r| {
            Ok(PhrasePair {
                id: r.get(0)?,
                topic_id: r.get(1)?,
                vi_text: r.get(2)?,
                en_natural: r.get(3)?,
                en_literal_or_school: r.get(4)?,
                ipa: r.get(5)?,
                register_tag: r.get(6)?,
                context_note: r.get(7)?,
                naturalness_score: r.get(8)?,
                content_hash: r.get(9)?,
                status: r.get(10)?,
            })
        }))?;
        let mut out = Vec::new();
        for row in rows { out.push(sq(row)?); }
        Ok(out)
    }

    pub fn list_used_phrase_ids(&self, video_job_id: i64) -> Result<Vec<i64>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare("SELECT phrase_id FROM video_phrase_usage WHERE video_job_id = ?1"))?;
        let rows = sq(stmt.query_map(rusqlite::params![video_job_id], |r| r.get(0)))?;
        let mut out = Vec::new();
        for row in rows { out.push(sq(row)?); }
        Ok(out)
    }

    pub fn record_usage(&self, phrase_id: i64, video_job_id: i64) -> Result<(), String> {
        let conn = self.conn()?;
        sq(conn.execute(
            "INSERT OR IGNORE INTO video_phrase_usage (phrase_id, video_job_id) VALUES (?1,?2)",
            rusqlite::params![phrase_id, video_job_id],
        ))?;
        Ok(())
    }

    pub fn get_used_phrase_ids_since(&self, days: i64) -> Result<Vec<i64>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare(&format!(
            "SELECT DISTINCT phrase_id FROM video_phrase_usage WHERE used_at >= datetime('now', '-{} days')", days
        )))?;
        let rows = sq(stmt.query_map([], |r| r.get(0)))?;
        let mut out = Vec::new();
        for row in rows { out.push(sq(row)?); }
        Ok(out)
    }

    pub fn get_topic(&self, topic_id: i64) -> Result<Option<Topic>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare("SELECT id,slug,name_vi,hook_vi,mode,is_active FROM topics WHERE id = ?1"))?;
        let mut rows = sq(stmt.query(rusqlite::params![topic_id]))?;
        if let Some(row) = sq(rows.next())? {
            Ok(Some(Topic {
                id: sq(row.get(0))?,
                slug: sq(row.get(1))?,
                name_vi: sq(row.get(2))?,
                hook_vi: sq(row.get(3))?,
                mode: sq(row.get(4))?,
                is_active: sq(row.get::<_, i32>(5))? != 0,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_phrase(&self, id: i64) -> Result<Option<PhrasePair>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare("SELECT id,topic_id,vi_text,en_natural,en_literal_or_school,ipa,register_tag,context_note,naturalness_score,content_hash,status FROM phrase_pairs WHERE id = ?1"))?;
        let mut rows = sq(stmt.query(rusqlite::params![id]))?;
        if let Some(row) = sq(rows.next())? {
            Ok(Some(PhrasePair {
                id: sq(row.get(0))?,
                topic_id: sq(row.get(1))?,
                vi_text: sq(row.get(2))?,
                en_natural: sq(row.get(3))?,
                en_literal_or_school: sq(row.get(4))?,
                ipa: sq(row.get(5))?,
                register_tag: sq(row.get(6))?,
                context_note: sq(row.get(7))?,
                naturalness_score: sq(row.get(8))?,
                content_hash: sq(row.get(9))?,
                status: sq(row.get(10))?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_phrases_by_ids(&self, ids: &[i64]) -> Result<Vec<PhrasePair>, String> {
        let mut out = Vec::new();
        for id in ids {
            if let Some(p) = self.get_phrase(*id)? { out.push(p); }
        }
        Ok(out)
    }

    pub fn create_video_job(&self, job: &VideoJob) -> Result<i64, String> {
        let conn = self.conn()?;
        let ids_json = serde_json::to_string(&job.phrase_ids).map_err(|e| e.to_string())?;
        let script_json = job.script_json.as_deref().unwrap_or("null");
        sq(conn.execute(
            "INSERT INTO video_jobs (topic_id,phrase_ids,persona_key,template_key,status,script_json,audio_path,video_path,error_msg)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            rusqlite::params![
                job.topic_id, ids_json, job.persona_key, job.template_key, job.status,
                script_json, job.audio_path, job.video_path, job.error_msg,
            ],
        ))?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_job(&self, id: i64, status: &str, audio_path: Option<&str>, video_path: Option<&str>, error_msg: Option<&str>) -> Result<(), String> {
        let conn = self.conn()?;
        sq(conn.execute(
            "UPDATE video_jobs SET status = ?1, audio_path = COALESCE(?2,audio_path), video_path = COALESCE(?3,video_path), error_msg = COALESCE(?4,error_msg) WHERE id = ?5",
            rusqlite::params![status, audio_path, video_path, error_msg, id],
        ))?;
        Ok(())
    }

    pub fn set_job_script(&self, id: i64, script_json: &str) -> Result<(), String> {
        let conn = self.conn()?;
        sq(conn.execute("UPDATE video_jobs SET script_json = ?1 WHERE id = ?2", rusqlite::params![script_json, id]))?;
        Ok(())
    }

    pub fn list_jobs(&self) -> Result<Vec<VideoJob>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare(
            "SELECT id,topic_id,phrase_ids,persona_key,template_key,status,script_json,audio_path,video_path,error_msg,created_at,published_at
             FROM video_jobs ORDER BY created_at DESC"
        ))?;
        let rows = sq(stmt.query_map([], |r| {
            let ids: String = r.get(2)?;
            let phrase_ids: Vec<i64> = serde_json::from_str(&ids).unwrap_or_default();
            Ok(VideoJob {
                id: r.get(0)?,
                topic_id: r.get(1)?,
                phrase_ids,
                persona_key: r.get(3)?,
                template_key: r.get(4)?,
                status: r.get(5)?,
                script_json: r.get(6)?,
                audio_path: r.get(7)?,
                video_path: r.get(8)?,
                error_msg: r.get(9)?,
                created_at: r.get(10)?,
                published_at: r.get(11)?,
            })
        }))?;
        let mut out = Vec::new();
        for row in rows { out.push(sq(row)?); }
        Ok(out)
    }

    pub fn insert_publication(&self, pub_: &SocialPublication) -> Result<i64, String> {
        let conn = self.conn()?;
        sq(conn.execute(
            "INSERT OR IGNORE INTO social_publications (video_job_id,platform,external_id,post_url,status,payload_json)
             VALUES (?1,?2,?3,?4,?5,?6)",
            rusqlite::params![
                pub_.video_job_id, pub_.platform, pub_.external_id, pub_.post_url,
                pub_.status, pub_.payload_json,
            ],
        ))?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_publication(&self, video_job_id: i64, platform: &str) -> Result<Option<SocialPublication>, String> {
        let conn = self.conn()?;
        let mut stmt = sq(conn.prepare(
            "SELECT id,video_job_id,platform,external_id,post_url,status,payload_json,published_at
             FROM social_publications WHERE video_job_id = ?1 AND platform = ?2"
        ))?;
        let mut rows = sq(stmt.query(rusqlite::params![video_job_id, platform]))?;
        if let Some(row) = sq(rows.next())? {
            Ok(Some(SocialPublication {
                id: sq(row.get(0))?,
                video_job_id: sq(row.get(1))?,
                platform: sq(row.get(2))?,
                external_id: sq(row.get(3))?,
                post_url: sq(row.get(4))?,
                status: sq(row.get(5))?,
                payload_json: sq(row.get(6))?,
                published_at: sq(row.get(7))?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn update_publication_status(&self, id: i64, status: &str, external_id: Option<&str>, post_url: Option<&str>) -> Result<(), String> {
        let conn = self.conn()?;
        sq(conn.execute(
            "UPDATE social_publications SET status = ?1, external_id = COALESCE(?2,external_id), post_url = COALESCE(?3,post_url), published_at = CASE WHEN ?1 IN ('published','done') THEN datetime('now') ELSE published_at END WHERE id = ?4",
            rusqlite::params![status, external_id, post_url, id],
        ))?;
        Ok(())
    }
}
