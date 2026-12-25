use realish::common::models::{SocialPublication, Topic, VideoJob};
use realish::db::Db;
use realish::mining::ai_provider::AiManager;
use realish::mining::miner::Miner;
use realish::worker::Worker;
use realish::ui;
use iced::Color;

use iced::widget::{
    button, column, container, horizontal_rule, row, scrollable, text,
    text_input, pick_list, Space, vertical_rule,
};
use iced::{Alignment, Element, Length, Task, Theme};

const DB_PATH: &str = "data/realish.db";

// ─── Tabs ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopTab { Capture, Edit, Share }

impl TopTab {
    fn all() -> &'static [TopTab] { &[TopTab::Capture, TopTab::Edit, TopTab::Share] }
    fn label(self) -> &'static str {
        match self { TopTab::Capture => "Capture", TopTab::Edit => "Edit", TopTab::Share => "Share" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidePanel { Project, Transitions, Titles, Graphics, Fx, Motion }

impl SidePanel {
    fn all() -> &'static [SidePanel] {
        &[SidePanel::Project, SidePanel::Transitions, SidePanel::Titles,
          SidePanel::Graphics, SidePanel::Fx, SidePanel::Motion]
    }
    fn icon(self) -> &'static str {
        match self {
            SidePanel::Project     => "🎬",
            SidePanel::Transitions => "✦",
            SidePanel::Titles      => "T",
            SidePanel::Graphics    => "⬡",
            SidePanel::Fx         => "FX",
            SidePanel::Motion      => "↗",
        }
    }
    fn label(self) -> &'static str {
        match self {
            SidePanel::Project     => "Project",
            SidePanel::Transitions => "Transitions",
            SidePanel::Titles      => "Titles",
            SidePanel::Graphics    => "Graphics",
            SidePanel::Fx         => "FX",
            SidePanel::Motion      => "Motion",
        }
    }
}

// ─── Message ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
enum Message {
    // db / data
    InitDb,
    DbReady(String),
    DbError(String),
    SeedTopics,
    Seeded(String),
    ListJobs,
    JobsLoaded(Result<Vec<VideoJob>, String>),
    RunJob(i64),
    JobFinished(Result<String, String>),
    MineTopic(usize, usize),
    MiningDone(Result<String, String>),
    // navigation
    TopTab(TopTab),
    SidePanel(SidePanel),
    // settings
    AiProvider(String),
    TtsProvider(String),
    // timeline
    ScrubberMoved(f32),
    // publish stub
    ListPubs(i64),
    PubsLoaded(Result<Vec<SocialPublication>, String>),
}

// ─── App state ─────────────────────────────────────────────────────────────

struct App {
    status:         String,
    top_tab:        TopTab,
    side_panel:     SidePanel,
    db_initialized: bool,
    ai_provider:    String,
    tts_provider:   String,
    topics:         Vec<Topic>,
    mining_info:    String,
    jobs:           Vec<VideoJob>,
    job_message:    String,
    scrubber:       f32, // 0.0 – 1.0
}

impl Default for App {
    fn default() -> Self {
        Self {
            status:         "Chưa khởi tạo CSDL".into(),
            top_tab:        TopTab::Edit,
            side_panel:     SidePanel::Project,
            db_initialized: false,
            ai_provider:    "ollama".into(),
            tts_provider:   "ffmpeg-tone".into(),
            topics:         Vec::new(),
            mining_info:    String::new(),
            jobs:           Vec::new(),
            job_message:    String::new(),
            scrubber:       0.25,
        }
    }
}

// ─── Update ────────────────────────────────────────────────────────────────

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::InitDb => {
            let path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&path)?;
                db.seed_topics()?;
                Ok::<_, String>(path)
            }, |r| match r { Ok(p) => Message::DbReady(p), Err(e) => Message::DbError(e) })
        }
        Message::DbReady(p) => {
            app.db_initialized = true;
            app.status = "CSDL sẵn sàng".into();
            Task::none()
        }
        Message::DbError(e) => { app.status = format!("Lỗi CSDL: {}", e); Task::none() }
        Message::SeedTopics => {
            let path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&path)?;
                let n = db.seed_topics()?;
                Ok::<_, String>(format!("Đã seed {} topic", n))
            }, |r| match r { Ok(s) => Message::Seeded(s), Err(e) => Message::DbError(e) })
        }
        Message::Seeded(s) => { app.status = s; Task::none() }
        Message::ListJobs => {
            let path = DB_PATH.to_string();
            Task::perform(async move {
                let db = Db::open(&path)?;
                let jobs = db.list_jobs()?;
                Ok(jobs)
            }, |r| Message::JobsLoaded(r))
        }
        Message::JobsLoaded(r) => match r {
            Ok(jobs) => { app.jobs = jobs; Task::none() }
            Err(e) => { app.status = format!("Lỗi tải job: {}", e); Task::none() }
        }
        Message::RunJob(id) => {
            let path = DB_PATH.to_string();
            let tts = app.tts_provider.clone();
            app.status = format!("Đang chạy job #{}…", id);
            Task::perform(async move {
                let db = Db::open(&path)?;
                let jobs = db.list_jobs()?;
                let job = jobs.into_iter().find(|j| j.id == Some(id)).ok_or("job không tồn tại")?;
                let mut worker = Worker::new(db)?;
                worker.set_tts_provider(&tts)?;
                worker.run_job(&job).await?;
                Ok::<_, String>(format!("Job #{} hoàn thành", id))
            }, |r| Message::JobFinished(r))
        }
        Message::JobFinished(r) => match r {
            Ok(s) => { app.status = s; Task::perform(async { () }, |_| Message::ListJobs) }
            Err(e) => { app.status = format!("Lỗi: {}", e); Task::none() }
        }
        Message::MineTopic(idx, n) => {
            let topics = app.topics.clone();
            let provider = app.ai_provider.clone();
            Task::perform(async move {
                let topic = topics.into_iter().nth(idx).ok_or("topic không tồn tại")?;
                let db = Db::open(DB_PATH)?;
                let mut ai = AiManager::new();
                ai.set_active(&provider)?;
                let miner = Miner::new(db, ai);
                let n = miner.mine_topic(topic.id.unwrap_or(0), &topic.mode, &topic.hook_vi, n).await?;
                Ok(format!("Đã thêm {} câu", n))
            }, |r| Message::MiningDone(r))
        }
        Message::MiningDone(r) => match r {
            Ok(s) => { app.mining_info = s.clone(); app.status = s; Task::none() }
            Err(e) => { app.status = format!("Lỗi khai thác: {}", e); Task::none() }
        }
        Message::TopTab(t) => { app.top_tab = t; Task::none() }
        Message::SidePanel(p) => { app.side_panel = p; Task::none() }
        Message::AiProvider(p) => { app.ai_provider = p; Task::none() }
        Message::TtsProvider(p) => { app.tts_provider = p; Task::none() }
        Message::ScrubberMoved(v) => { app.scrubber = v; Task::none() }
        Message::ListPubs(_) | Message::PubsLoaded(_) => Task::none(),
    }
}

// ═══════════════════════════════════════════════════════════════════════════
//  VIEW
// ═══════════════════════════════════════════════════════════════════════════

fn view(app: &App) -> Element<'_, Message> {
    column![
        view_topbar(app),
        // main workspace: left icon-rail | center(preview + media) | right options
        container(
            row![
                view_icon_rail(app),
                view_left_pane(app),
                view_right_pane(app),
            ]
            .spacing(0)
        )
        .width(Length::Fill)
        .height(Length::FillPortion(6))
        .style(ui::style_bg),
        view_timeline(app),
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

// ─── Top bar ───────────────────────────────────────────────────────────────

fn view_topbar(app: &App) -> Element<'_, Message> {
    let logo = container(
        row![
            ui::svg_icon(include_bytes!("../assets/icons/logo.svg"), 16.0, ui::TEAL),
            text("  Realish").size(14).color(ui::TEXT),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding([0, 20]);

    let tabs = row(
        TopTab::all().iter().map(|t| -> Element<Message> {
            let active = app.top_tab == *t;
            button(text(t.label()).size(13))
                .on_press(Message::TopTab(*t))
                .padding([6, 18])
                .style(if active { ui::btn_tab_active } else { ui::btn_tab_inactive })
                .into()
        })
    )
    .spacing(2);

    let status_bar = container(
        text(&app.status).size(11).color(ui::MUTED)
    )
    .padding([0, 16]);

    container(
        row![
            logo,
            Space::with_width(Length::Fixed(24.0)),
            tabs,
            Space::with_width(Length::Fill),
            status_bar,
        ]
        .align_y(Alignment::Center)
        .spacing(0),
    )
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .style(ui::style_topbar)
    .into()
}

// ─── Narrow icon rail (tool icons, like Corel's left strip) ────────────────

fn view_icon_rail(app: &App) -> Element<'_, Message> {
    let icons: &[(&[u8], SidePanel)] = &[
        (include_bytes!("../assets/icons/project.svg"), SidePanel::Project),
        (include_bytes!("../assets/icons/transitions.svg"), SidePanel::Transitions),
        (include_bytes!("../assets/icons/titles.svg"), SidePanel::Titles),
        (include_bytes!("../assets/icons/graphics.svg"), SidePanel::Graphics),
        (include_bytes!("../assets/icons/fx.svg"), SidePanel::Fx),
        (include_bytes!("../assets/icons/motion.svg"), SidePanel::Motion),
    ];

    let buttons = column(
        icons.iter().map(|(icon_bytes, panel)| -> Element<Message> {
            let active = app.side_panel == *panel;
            let color = if active { ui::TEXT } else { ui::MUTED };
            button(
                container(ui::svg_icon(icon_bytes, 18.0, color))
                    .width(Length::Fixed(36.0))
                    .height(Length::Fixed(36.0))
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .on_press(Message::SidePanel(*panel))
            .padding(0)
            .style(if active { ui::btn_tab_active } else { ui::btn_icon })
            .into()
        })
    )
    .spacing(2)
    .padding([8, 4]);

    container(buttons)
        .width(Length::Fixed(44.0))
        .height(Length::Fill)
        .style(ui::style_sidebar)
        .into()
}

// ─── Left pane: preview player (9:16 mobile ratio) ────────────────────────
//
// Reels/Shorts are 9:16.  We fix the preview width at PREVIEW_W px and
// derive the height so the ratio is exact, then center it inside the pane.
// A thin rounded "bezel" border mimics a phone screen.

const PREVIEW_W: f32 = 216.0;                          // phone width in px
const PREVIEW_H: f32 = PREVIEW_W * 16.0 / 9.0;        // = 384.0 px  (9:16)

fn view_left_pane(app: &App) -> Element<'_, Message> {
    // ── 9:16 phone-shaped preview screen ──
    let screen_content = column![
        Space::with_height(Length::Fill),
        // ratio badge
        container(
            text("9 : 16").size(10).color(ui::DIM)
        )
        .padding([3, 8])
        .style(ui::style_ratio_badge),
        Space::with_height(Length::Fixed(8.0)),
        // placeholder icon + label
        ui::svg_icon(include_bytes!("../assets/icons/phone-portrait.svg"), 32.0, ui::DIM),
        Space::with_height(Length::Fixed(6.0)),
        text("no clip selected").size(11).color(ui::DIM),
        Space::with_height(Length::Fill),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill);

    let preview = container(screen_content)
        .width(Length::Fixed(PREVIEW_W))
        .height(Length::Fixed(PREVIEW_H))
        .style(ui::style_preview_mobile);

    // ── scrubber timecode ──
    let tc_secs = app.scrubber * 90.0; // pretend clip is 90 s
    let scrubber_text = text(format!(
        "00:{:02}:{:04.1}",
        tc_secs as u32 / 60,
        tc_secs % 60.0,
    ))
    .size(10)
    .color(ui::MUTED);

    // ── playback controls ──
    let controls = row![
        Space::with_width(Length::Fixed(4.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/skip-start.svg"), 14.0, ui::TEXT)).padding([4,7]).style(ui::btn_icon).on_press(Message::ScrubberMoved(0.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/rewind.svg"), 14.0, ui::TEXT)).padding([4,7]).style(ui::btn_icon).on_press(Message::ScrubberMoved(0.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/play.svg"), 14.0, ui::TEXT)).padding([6,12]).style(ui::btn_play).on_press(Message::ScrubberMoved(0.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/fast-forward.svg"), 14.0, ui::TEXT)).padding([4,7]).style(ui::btn_icon).on_press(Message::ScrubberMoved(1.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/skip-end.svg"), 14.0, ui::TEXT)).padding([4,7]).style(ui::btn_icon).on_press(Message::ScrubberMoved(1.0)),
        Space::with_width(Length::Fill),
        scrubber_text,
        Space::with_width(Length::Fixed(6.0)),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    // ── quick-action buttons ──
    let actions = row![
        button(text("+ DB").size(11))
            .on_press(Message::InitDb)
            .padding([4,8])
            .style(ui::btn_secondary),
        button(text("Seed").size(11))
            .on_press(Message::SeedTopics)
            .padding([4,8])
            .style(ui::btn_secondary),
        button(text("Jobs").size(11))
            .on_press(Message::ListJobs)
            .padding([4,8])
            .style(ui::btn_secondary),
    ]
    .spacing(6)
    .padding([4, 0]);

    // Centre the preview box horizontally
    let preview_row = row![
        Space::with_width(Length::Fill),
        preview,
        Space::with_width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    container(
        column![
            Space::with_height(Length::Fill),
            preview_row,
            Space::with_height(Length::Fixed(8.0)),
            container(
                column![
                    controls,
                    horizontal_rule(1),
                    actions,
                ]
                .spacing(2),
            )
            .padding([4, 6])
            .style(ui::style_panel),
        ]
        .spacing(0),
    )
    .width(Length::FillPortion(3))
    .height(Length::Fill)
    .padding(8)
    .style(ui::style_bg)
    .into()
}

// ─── Right pane: media library / panel content ─────────────────────────────

fn view_right_pane(app: &App) -> Element<'_, Message> {
    let header = row![
        text(app.side_panel.label()).size(13).color(ui::TEXT),
        Space::with_width(Length::Fill),
        button(text("+ Thêm").size(11))
            .on_press(Message::SeedTopics)
            .padding([3, 10])
            .style(ui::btn_secondary),
    ]
    .align_y(Alignment::Center)
    .padding([6, 10]);

    let col_header = container(
        row![
            text("Tên").size(11).color(ui::MUTED).width(Length::FillPortion(3)),
            text("Loại").size(11).color(ui::MUTED).width(Length::FillPortion(2)),
            text("Thời lượng").size(11).color(ui::MUTED).width(Length::FillPortion(2)),
            text("Trạng thái").size(11).color(ui::MUTED).width(Length::FillPortion(2)),
        ]
        .spacing(4)
        .padding([4, 10]),
    )
    .style(ui::style_track);

    let body: Element<_> = match app.top_tab {
        TopTab::Edit => view_media_library(app),
        TopTab::Capture => view_capture_panel(app),
        TopTab::Share => view_share_panel(app),
    };

    container(
        column![
            header,
            horizontal_rule(1),
            col_header,
            horizontal_rule(1),
            scrollable(body).height(Length::Fill),
        ]
        .spacing(0),
    )
    .width(Length::FillPortion(5))
    .height(Length::Fill)
    .style(ui::style_media_panel)
    .into()
}

fn view_media_library(app: &App) -> Element<'_, Message> {
    if app.jobs.is_empty() {
        return container(
            column![
                Space::with_height(Length::Fixed(24.0)),
                text("Chưa có media — hãy khởi tạo DB và tải jobs").size(12).color(ui::DIM),
            ]
            .padding([0, 16]),
        )
        .into();
    }

    let rows = column(
        app.jobs.iter().map(|job| -> Element<Message> {
            let id = job.id.unwrap_or(0);
            let status_color = match job.status.as_str() {
                "done"   => ui::GREEN,
                "failed" => ui::RED,
                "running"=> ui::TEAL,
                _        => ui::MUTED,
            };
            let type_icon = "🎬";
            let duration = job.published_at.as_deref().unwrap_or("N/A");

            container(
                row![
                    // thumbnail placeholder
                    container(text(type_icon).size(16))
                        .width(Length::Fixed(28.0))
                        .height(Length::Fixed(20.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center),
                    text(format!("Job #{} · topic {}", id, job.topic_id))
                        .size(12)
                        .color(ui::TEXT)
                        .width(Length::FillPortion(3)),
                    text("Video").size(11).color(ui::MUTED).width(Length::FillPortion(2)),
                    text(duration).size(11).color(ui::MUTED).width(Length::FillPortion(2)),
                    text(&job.status).size(11).color(status_color).width(Length::FillPortion(1)),
                    button(text("▶ Chạy").size(11))
                        .on_press(Message::RunJob(id))
                        .padding([3, 8])
                        .style(ui::btn_run),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .padding([4, 10]),
            )
            .style(ui::style_track)
            .into()
        })
    )
    .spacing(1);

    container(rows).padding([4, 0]).into()
}

fn view_capture_panel(app: &App) -> Element<'_, Message> {
    container(
        column![
            Space::with_height(Length::Fixed(16.0)),
            text("Capture — chưa triển khai").size(13).color(ui::DIM),
            Space::with_height(Length::Fixed(8.0)),
            text("Kết nối thiết bị hoặc nhập file video để bắt đầu capture.").size(11).color(ui::MUTED),
        ]
        .padding([0, 16]),
    )
    .into()
}

fn view_share_panel(app: &App) -> Element<'_, Message> {
    container(
        column![
            Space::with_height(Length::Fixed(16.0)),
            text("Share / Xuất bản").size(13).color(ui::TEXT),
            Space::with_height(Length::Fixed(8.0)),
            text("Chọn job ở tab Edit, sau đó bấm Xuất bản.").size(11).color(ui::MUTED),
            Space::with_height(Length::Fixed(4.0)),
            text("Cần cấu hình REALISH_*_TOKEN trong môi trường.").size(10).color(ui::DIM),
            Space::with_height(Length::Fixed(16.0)),
            text("Provider AI:").size(11).color(ui::MUTED),
            pick_list(
                vec!["ollama".to_string(), "openai_compatible".to_string(), "huggingface".to_string()],
                Some(&app.ai_provider),
                Message::AiProvider,
            ),
            Space::with_height(Length::Fixed(8.0)),
            text("Provider TTS:").size(11).color(ui::MUTED),
            pick_list(
                vec!["ffmpeg-tone".to_string(), "piper".to_string(), "espeak".to_string(), "espeak-vi".to_string()],
                Some(&app.tts_provider),
                Message::TtsProvider,
            ),
        ]
        .spacing(6)
        .padding([0, 16]),
    )
    .into()
}

// ─── Timeline ──────────────────────────────────────────────────────────────

fn view_timeline(app: &App) -> Element<'_, Message> {
    let toolbar = row![
        button(ui::svg_icon(include_bytes!("../assets/icons/undo.svg"), 14.0, ui::MUTED)).padding([4,8]).style(ui::btn_icon).on_press(Message::ListJobs),
        button(ui::svg_icon(include_bytes!("../assets/icons/redo.svg"), 14.0, ui::MUTED)).padding([4,8]).style(ui::btn_icon).on_press(Message::ListJobs),
        Space::with_width(Length::Fixed(8.0)),
        button(ui::svg_icon(include_bytes!("../assets/icons/split.svg"), 14.0, ui::MUTED)).padding([4,8]).style(ui::btn_icon).on_press(Message::ListJobs),
        button(ui::svg_icon(include_bytes!("../assets/icons/delete.svg"), 14.0, ui::MUTED)).padding([4,8]).style(ui::btn_icon).on_press(Message::ListJobs),
        Space::with_width(Length::Fill),
        text("00:00:00.00").size(11).color(ui::MUTED),
        Space::with_width(Length::Fixed(8.0)),
        text("–").size(11).color(ui::DIM),
        Space::with_width(Length::Fixed(4.0)),
        text("1×").size(11).color(ui::MUTED),
        Space::with_width(Length::Fixed(8.0)),
    ]
    .spacing(2)
    .align_y(Alignment::Center)
    .padding([4, 6]);

    // timecode ruler
    let ruler = container(
        row(
            (0..=20).map(|i| -> Element<Message> {
                let mins = i * 2;
                text(format!("{:02}:{:02}", mins / 60, mins % 60))
                    .size(9)
                    .color(ui::DIM)
                    .width(Length::FillPortion(1))
                    .into()
            })
        )
        .spacing(0)
        .padding([2, 10]),
    )
    .height(Length::Fixed(18.0))
    .style(ui::style_track);

    // Build track rows
    let track_defs: &[(&[u8], &str, Color, &str, bool)] = &[
        (include_bytes!("../assets/icons/track-video.svg"),   "Video",   ui::TEAL,   "Capture 53.wmv  ·············  Capture 12.wmv", true),
        (include_bytes!("../assets/icons/track-overlay.svg"), "Overlay", ui::TEAL,   "gooseGOPRO_15.MP4", true),
        (include_bytes!("../assets/icons/titles.svg"),        "Titles",  ui::ORANGE, "",  false),
        (include_bytes!("../assets/icons/track-clip.svg"),    "Clip",    ui::PURPLE, "Freeze frame.mp4", true),
        (include_bytes!("../assets/icons/track-audio.svg"),   "Audio",   ui::BLUE,   "City Streets.aav", true),
    ];

    let tracks = column(
        track_defs.iter().map(|(icon_bytes, label, color, content, has_clip)| -> Element<Message> {
            let clip: Element<Message> = if *has_clip && !content.is_empty() {
                container(
                    text(*content).size(11).color(ui::TEXT),
                )
                .width(Length::FillPortion(9))
                .height(Length::Fixed(28.0))
                .padding([5, 10])
                .style(move |_theme: &Theme| -> container::Style {
                    container::Style {
                        background: Some(iced::Background::Color(*color)),
                        border: iced::Border {
                            color: iced::Color::from_rgba(1.0, 1.0, 1.0, 0.15),
                            width: 1.0,
                            radius: iced::border::Radius::new(3.0),
                        },
                        text_color: Some(iced::Color::BLACK),
                        ..Default::default()
                    }
                })
                .into()
            } else {
                Space::with_width(Length::FillPortion(9)).into()
            };

            container(
                row![
                    // track label
                    container(
                        row![
                            ui::svg_icon(icon_bytes, 13.0, *color),
                            text(*label).size(11).color(ui::MUTED),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center)
                    )
                    .width(Length::Fixed(110.0))
                    .height(Length::Fill)
                    .padding([6, 8])
                    .align_y(Alignment::Center),
                    // divider
                    vertical_rule(1),
                    // clip area
                    clip,
                ]
                .spacing(0)
                .align_y(Alignment::Center),
            )
            .height(Length::Fixed(36.0))
            .width(Length::Fill)
            .style(ui::style_track)
            .into()
        })
    )
    .spacing(1);

    container(
        column![
            toolbar,
            horizontal_rule(1),
            ruler,
            scrollable(tracks).height(Length::Fill),
        ]
        .spacing(0),
    )
    .width(Length::Fill)
    .height(Length::FillPortion(4))
    .style(ui::style_timeline)
    .into()
}

// ─── Main ──────────────────────────────────────────────────────────────────

fn main() -> iced::Result {
    iced::application("Realish Studio", update, view)
        .theme(|_| Theme::Dark)
        .window_size((1280.0, 780.0))
        .run()
}
