use realish::common::models::{PhrasePair, SocialPublication, Topic, VideoJob};
use realish::db::Db;
use realish::media::tts::{AudioMixer, Lang, TtsManager};
use realish::media::render::VideoRenderer;
use realish::mining::ai_provider::{AiManager, build_prompt};
use realish::mining::miner::{guardrail, Miner};
use realish::publisher::orchestrator::PublisherOrchestrator;
use realish::selector::picker::Picker;
use realish::worker::Worker;
use realish::ui;
use iced::widget::{button, column, container, pick_list, row, text, text_input, Space};
use iced::{Alignment, Element, Length, Task, Theme};

const DB_PATH: &str = "data/realish.db";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab { Dashboard, Mining, Jobs, Publish, Settings }

impl Tab {
    fn all() -> &'static [Tab] { &[Tab::Dashboard, Tab::Mining, Tab::Jobs, Tab::Publish, Tab::Settings] }
    fn label(self) -> &'static str {
        match self { Tab::Dashboard=>"Tổng quan", Tab::Mining=>"Khai thác AI", Tab::Jobs=>"Công việc", Tab::Publish=>"Xuất bản", Tab::Settings=>"Cài đặt" }
    }
}

#[derive(Debug, Clone)]
enum Message {
    InitDb, DbReady(String), DbError(String),
    SeedTopics, Seeded(String),
    Tab(Tab),
    AiProvider(String), TtsProvider(String),
    MineTopic(usize, usize), MiningDone(Result<String, String>),
    NewJob(usize, usize), JobCreated(Result<i64, String>),
    RunJob(i64), JobUpdate(String), JobFinished(Result<String, String>),
    ListJobs, JobsLoaded(Result<Vec<VideoJob>, String>),
    ListPubs(i64), PubsLoaded(Result<Vec<SocialPublication>, String>),
}

struct App {
    status: String,
    tab: Tab,
    db_initialized: bool,
    ai_provider: String,
    tts_provider: String,
    topics: Vec<Topic>,
    phrases: Vec<PhrasePair>,
    mining_info: String,
    jobs: Vec<VideoJob>,
    job_message: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            status: "Chưa khởi tạo CSDL".into(),
            tab: Tab::Dashboard,
            db_initialized: false,
            ai_provider: "mock".into(),
            tts_provider: "ffmpeg-tone".into(),
            topics: Vec::new(),
            phrases: Vec::new(),
            mining_info: String::new(),
            jobs: Vec::new(),
            job_message: String::new(),
        }
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::InitDb => {
            let db_path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&db_path)?;
                db.seed_topics()?;
                Ok::<_, String>(db_path)
            }, |r| match r {
                Ok(p) => Message::DbReady(p),
                Err(e) => Message::DbError(e),
            })
        }
        Message::DbReady(path) => {
            app.db_initialized = true;
            app.status = "CSDL đã khởi tạo".into();
            Task::none()
        }
        Message::DbError(e) => { app.status = format!("Lỗi CSDL: {}", e); Task::none() }
        Message::SeedTopics => {
            let db_path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&db_path)?;
                let n = db.seed_topics()?;
                Ok::<_, String>(format!("Đã seed {} topic", n))
            }, |r| match r { Ok(s)=>Message::Seeded(s), Err(e)=>Message::DbError(e) })
        }
        Message::Seeded(s) => { app.status = s; Task::none() }
        Message::Tab(t) => { app.tab = t; Task::none() }
        Message::AiProvider(p) => { app.ai_provider = p; Task::none() }
        Message::TtsProvider(p) => { app.tts_provider = p; Task::none() }
        Message::MineTopic(idx, n) => {
            let app_topics = app.topics.clone();
            let provider = app.ai_provider.clone();
            Task::perform(async move {
                let topic = app_topics.into_iter().nth(idx).ok_or("topic không tồn tại")?;
                let db = Db::open(DB_PATH)?;
                let mut ai = AiManager::new();
                ai.set_active(&provider)?;
                let miner = Miner::new(db, ai);
                let inserted = miner.mine_topic(topic.id.unwrap_or(0), &topic.mode, &topic.hook_vi, n).await?;
                Ok(format!("Đã thêm {} câu (provider: {})", inserted, provider))
            }, |r| Message::MiningDone(r))
        }
        Message::MiningDone(r) => match r {
            Ok(s) => { app.mining_info = s.clone(); app.status = s; Task::none() }
            Err(e) => { app.status = format!("Lỗi khai thác: {}", e); Task::none() }
        }
        Message::NewJob(idx, n) => {
            let app_topics = app.topics.clone();
            Task::perform(async move {
                let topic = app_topics.into_iter().nth(idx).ok_or("topic không tồn tại")?;
                let db = Db::open(DB_PATH)?;
                let phrases = Picker::select(&db, topic.id.unwrap_or(0), n, None)?;
                let hook = topic.hook_vi.clone();
                let script = realish::selector::picker::Picker::build_script(&hook, &phrases, "mascot_default", "two_column");
                let script_json = serde_json::to_string(&script).map_err(|e| e.to_string())?;
                let ids: Vec<i64> = phrases.iter().filter_map(|p| p.id).collect();
                let mut job = realish::common::models::VideoJob {
                    id: None, topic_id: topic.id.unwrap_or(0), phrase_ids: ids,
                    persona_key: "mascot_default".into(), template_key: "two_column".into(),
                    status: "queued".into(), script_json: Some(script_json),
                    audio_path: None, video_path: None, error_msg: None,
                    created_at: None, published_at: None,
                };
                let id = db.create_video_job(&job)?;
                Ok::<_, String>(id)
            }, |r| Message::JobCreated(r))
        }
        Message::JobCreated(r) => match r {
            Ok(id) => { app.status = format!("Đã tạo công việc #{}", id); app.job_message.clear(); Task::perform(async move { Ok::<_, String>(id) }, |id| Message::ListJobs) }
            Err(e) => { app.status = format!("Lỗi tạo công việc: {}", e); Task::none() }
        }
        Message::RunJob(job_id) => {
            let db_path = DB_PATH.to_string();
            let tts_provider = app.tts_provider.clone();
            Task::perform(async move {
                let db = Db::open(&db_path)?;
                let jobs = db.list_jobs()?;
                let job = jobs.into_iter().find(|j| j.id == Some(job_id)).ok_or("job không tồn tại")?;
                let mut worker = Worker::new(db)?;
                worker.set_tts_provider(&tts_provider)?;
                worker.run_job(&job).await?;
                Ok::<_, String>(format!("Công việc #{} xong", job_id))
            }, |r| Message::JobFinished(r))
        }
        Message::JobUpdate(s) => { app.job_message = s; Task::none() }
        Message::JobFinished(r) => match r {
            Ok(s) => { app.status = s; app.job_message.clear(); Task::none() }
            Err(e) => { app.status = format!("Lỗi chạy công việc: {}", e); Task::none() }
        }
        Message::ListJobs => {
            let db_path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&db_path)?;
                let jobs = db.list_jobs()?;
                Ok::<_, String>(jobs)
            }, |r| Message::JobsLoaded(r))
        }
        Message::JobsLoaded(r) => match r {
            Ok(jobs) => { app.jobs = jobs; Task::none() }
            Err(e) => { app.status = format!("Lỗi tải công việc: {}", e); Task::none() }
        }
        Message::ListPubs(job_id) => {
            let db_path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&db_path)?;
                let pubs: Vec<SocialPublication> = Vec::new(); // placeholder; loader below
                let _ = (db, pubs, job_id);
                Ok::<_, String>(Vec::new())
            }, |r| Message::PubsLoaded(r))
        }
        Message::PubsLoaded(r) => match r {
            Ok(_) => Task::none(),
            Err(e) => { app.status = format!("Lỗi tải xuất bản: {}", e); Task::none() }
        }
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let sidebar = container(
        column![
            text("REALISH").size(20).color(realish::ui::PURPLE),
            text("Video Studio").size(10).color(realish::ui::MUTED),
            Space::with_height(Length::Fixed(16.0)),
        ]
        .push(
            column(
                Tab::all().iter().map(|t| -> Element<Message> {
                    button(t.label())
                        .on_press(Message::Tab(*t))
                        .width(Length::Fill)
                        .style(if app.tab == *t { realish::ui::kraken_button_primary } else { realish::ui::kraken_button_secondary })
                        .into()
                })
            ).spacing(6)
        )
        .spacing(4)
        .padding(16)
    ).width(Length::Fixed(180.0)).style(realish::ui::kraken_sidebar);

    let header = row![
        text(match app.tab { Tab::Dashboard=>"Tổng quan", Tab::Mining=>"Khai thác AI", Tab::Jobs=>"Công việc", Tab::Publish=>"Xuất bản", Tab::Settings=>"Cài đặt" }).size(20).color(realish::ui::TEXT),
        Space::with_width(Length::Fill),
        text(&app.status).size(12).color(realish::ui::MUTED),
    ].spacing(10);

    let body = match app.tab {
        Tab::Dashboard => view_dashboard(app),
        Tab::Mining => view_mining(app),
        Tab::Jobs => view_jobs(app),
        Tab::Publish => view_publish(app),
        Tab::Settings => view_settings(app),
    };

    let content = container(
        column![header, Space::with_height(Length::Fixed(12.0)), body].spacing(8).padding(20)
    ).width(Length::Fill).style(realish::ui::kraken_bg);

    container(
        row![sidebar, content].spacing(0)
    ).width(Length::Fill).height(Length::Fill).style(realish::ui::kraken_bg).into()
}

fn view_dashboard(app: &App) -> Element<'_, Message> {
    let mut col = column![
        text("Trình điều khiển pipeline Realish").size(18),
        text("Cơ sở dữ liệu: ").size(13),
        button("Khởi tạo CSDL").on_press(Message::InitDb),
        button("Seed chủ đề").on_press(Message::SeedTopics),
        Space::with_height(Length::Fixed(12.0)),
        text(format!("Chủ đề: {}", app.topics.len())),
        text(format!("Công việc: {}", app.jobs.len())),
    ].spacing(6);
    if app.db_initialized { col = col.push(button("Tải công việc").on_press(Message::ListJobs)); }
    container(col).padding(16).style(realish::ui::kraken_card).into()
}

fn view_mining(app: &App) -> Element<'_, Message> {
    let mut col = column![
        text("Khai thác mẫu câu bằng AI (miễn phí)").size(16),
        text("Chủ đề:").size(12),
    ];
    for (i, t) in app.topics.iter().enumerate() {
        col = col.push(
            row![
                text(&t.name_vi).width(Length::FillPortion(2)),
                text(format!("({})", t.mode)).size(11),
                text_input("số câu", "6").width(Length::Fixed(60.0)),
                button("Khai thác").on_press(Message::MineTopic(i, 6)),
            ].spacing(6)
        );
    }
    col = col.push(text(&app.mining_info).size(12));
    col = col.push(text("Provider AI: ").size(12));
    let ai_list: Vec<String> = vec!["mock".to_string(), "ollama".to_string(), "huggingface".to_string()];
    col = col.push(pick_list(ai_list, Some(&app.ai_provider), Message::AiProvider));
    container(col).padding(16).style(realish::ui::kraken_card).into()
}

fn view_jobs(app: &App) -> Element<'_, Message> {
    let mut col = column![text("Công việc render & xuất bản").size(16)];
    col = col.push(button("Làm mới danh sách").on_press(Message::ListJobs));
    for job in &app.jobs {
        let id = job.id.unwrap_or(0);
        col = col.push(
            row![
                text(format!("#{}", id)).width(Length::Fixed(40.0)).color(realish::ui::MUTED),
                text(&job.status).width(Length::Fixed(90.0)).color(match job.status.as_str() {
                    "done" => realish::ui::GREEN,
                    "failed" => realish::ui::RED,
                    _ => realish::ui::MUTED,
                }),
                text(format!("topic={} persona={}", job.topic_id, job.persona_key)).size(11),
                button("Chạy").on_press(Message::RunJob(id)),
                button("Xuất bản").on_press(Message::ListPubs(id)),
            ].spacing(6)
        );
        if let Some(e) = &job.error_msg {
            col = col.push(text(format!("  lỗi: {}", e)).size(11));
        }
        if let Some(v) = &job.video_path { col = col.push(text(format!("  video: {}", v)).size(11)); }
    }
    col = col.push(text(&app.job_message).size(12));
    container(col).padding(16).style(realish::ui::kraken_card).into()
}

fn view_publish(app: &App) -> Element<'_, Message> {
    container(column![
        text("Xuất bản đa kênh (YouTube → Facebook → X → Threads → Instagram)").size(16).color(realish::ui::TEXT),
        text("Chọn công việc ở tab Công việc, sau đó bấm Xuất bản.").size(12).color(realish::ui::MUTED),
        text("Cần cấu hình REALISH_*_TOKEN trong môi trường để thực sự gọi API.").size(11).color(realish::ui::MUTED),
    ].spacing(6)).padding(16).style(realish::ui::kraken_card).into()
}

fn view_settings(app: &App) -> Element<'_, Message> {
    container(column![
        text("Cài đặt").size(16).color(realish::ui::TEXT),
        text("Provider TTS: ").size(12).color(realish::ui::MUTED),
        pick_list(["ffmpeg-tone".to_string(), "piper".to_string(), "espeak".to_string(), "mock".to_string()], Some(&app.tts_provider), Message::TtsProvider),
        text("Provider AI: ").size(12).color(realish::ui::MUTED),
        pick_list(["mock".to_string(), "ollama".to_string(), "huggingface".to_string()], Some(&app.ai_provider), Message::AiProvider),
        text("Biến môi trường miễn phí: REALISH_OLLAMA_BASE, REALISH_HF_MODEL, REALISH_PIPER_MODEL, REALISH_ESPEAK_VOICE").size(10).color(realish::ui::MUTED),
    ].spacing(6)).padding(16).style(realish::ui::kraken_card).into()
}

fn main() -> iced::Result {
    iced::application("Realish", update, view)
        .theme(|_| Theme::Dark)
        .run()
}
