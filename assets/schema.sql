CREATE TABLE IF NOT EXISTS topics (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  slug TEXT UNIQUE NOT NULL,
  name_vi TEXT NOT NULL,
  hook_vi TEXT NOT NULL,
  mode TEXT NOT NULL,
  is_active INTEGER DEFAULT 1
);

CREATE TABLE IF NOT EXISTS phrase_pairs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  topic_id INTEGER REFERENCES topics(id),
  vi_text TEXT NOT NULL,
  en_natural TEXT NOT NULL,
  en_literal_or_school TEXT,
  ipa TEXT,
  register_tag TEXT,
  context_note TEXT,
  naturalness_score INTEGER DEFAULT 80,
  content_hash TEXT UNIQUE NOT NULL,
  status TEXT DEFAULT 'approved',
  created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS video_jobs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  topic_id INTEGER REFERENCES topics(id),
  phrase_ids TEXT NOT NULL,
  persona_key TEXT NOT NULL,
  template_key TEXT NOT NULL,
  status TEXT DEFAULT 'queued',
  script_json TEXT,
  audio_path TEXT,
  video_path TEXT,
  error_msg TEXT,
  created_at TEXT DEFAULT CURRENT_TIMESTAMP,
  published_at TEXT
);

CREATE TABLE IF NOT EXISTS video_phrase_usage (
  phrase_id INTEGER REFERENCES phrase_pairs(id),
  video_job_id INTEGER REFERENCES video_jobs(id),
  used_at TEXT DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (phrase_id, video_job_id)
);

CREATE TABLE IF NOT EXISTS social_publications (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  video_job_id INTEGER REFERENCES video_jobs(id),
  platform TEXT NOT NULL,
  external_id TEXT,
  post_url TEXT,
  status TEXT DEFAULT 'pending',
  payload_json TEXT,
  published_at TEXT
);
