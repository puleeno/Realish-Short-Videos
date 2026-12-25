use crate::common::models::{PhrasePair, Script};
use crate::db::Db;
use crate::selector::builder::build_script;

const COOLDOWN_DAYS: i64 = 7;

pub struct Picker;

impl Picker {
    pub fn select(db: &Db, topic_id: i64, n: usize, cooldown_days: Option<i64>) -> Result<Vec<PhrasePair>, String> {
        let cd = cooldown_days.unwrap_or(COOLDOWN_DAYS);
        let recently_used = db.get_used_phrase_ids_since(cd).unwrap_or_default();
        let all = db.list_approved_phrases(topic_id)?;
        let mut fresh: Vec<&PhrasePair> = all.iter().filter(|p| p.id.map_or(true, |id| !recently_used.contains(&id))).collect();
        let mut stale: Vec<&PhrasePair> = all.iter().filter(|p| p.id.map_or(false, |id| recently_used.contains(&id))).collect();
        fresh.sort_by(|a, b| a.naturalness_score.cmp(&b.naturalness_score));
        stale.sort_by(|a, b| a.naturalness_score.cmp(&b.naturalness_score));

        let mut chosen: Vec<PhrasePair> = Vec::new();
        let mut pick = |pool: &mut Vec<&PhrasePair>| {
            while chosen.len() < n {
                match pool.pop() {
                    Some(p) => {
                        if estimate_sec(&p.vi_text) > 2.2 || estimate_sec(&p.en_natural) > 2.2 { continue; }
                        chosen.push((*p).clone());
                    }
                    None => break,
                }
            }
        };
        pick(&mut fresh);
        pick(&mut stale);
        chosen.truncate(n);
        Ok(chosen)
    }

    pub fn build_script(hook: &str, phrases: &[PhrasePair], persona: &str, template: &str) -> Script {
        let pairs: Vec<(String, String, Option<String>, Option<String>)> = phrases.iter().map(|p| {
            (p.vi_text.clone(), p.en_natural.clone(), p.en_literal_or_school.clone(), p.ipa.clone())
        }).collect();
        build_script(hook, pairs, persona, template)
    }
}

fn estimate_sec(text: &str) -> f64 {
    let chars = text.chars().count() as f64;
    (chars / 13.0).max(1.0).min(2.5)
}
