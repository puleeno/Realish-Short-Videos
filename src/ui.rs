use iced::widget::{button, container, svg};
use iced::{Color, Length, Theme, border::Radius};

// ─── Color palette (dark video-editor theme) ───────────────────────────────
pub const BG: Color          = Color::from_rgb(0.133, 0.141, 0.161); // #222439 deep slate
pub const TOPBAR: Color      = Color::from_rgb(0.098, 0.102, 0.122); // #19191f
pub const SIDEBAR: Color     = Color::from_rgb(0.106, 0.110, 0.133); // #1b1c22
pub const PANEL: Color       = Color::from_rgb(0.141, 0.149, 0.176); // #24262d – media/timeline panels
pub const CARD: Color        = Color::from_rgb(0.161, 0.169, 0.200); // #292b33
pub const TIMELINE_BG: Color = Color::from_rgb(0.098, 0.102, 0.122); // #19191f
pub const TRACK_BG: Color    = Color::from_rgb(0.118, 0.122, 0.145); // #1e1f25
pub const BORDER: Color      = Color::from_rgb(0.235, 0.247, 0.286); // #3c3f49
pub const BORDER_LIGHT: Color= Color::from_rgb(0.290, 0.302, 0.349); // #4a4d59

// accent colours
pub const TEAL: Color   = Color::from_rgb(0.0,   0.714, 0.722); // #00b6b8  – video track
pub const GREEN: Color  = Color::from_rgb(0.0,   0.753, 0.545); // #00c08b  – done status
pub const PURPLE: Color = Color::from_rgb(0.482, 0.247, 0.894); // #7b3fe4  – overlay track
pub const BLUE: Color   = Color::from_rgb(0.161, 0.502, 0.886); // #2980e2  – audio track
pub const ORANGE: Color = Color::from_rgb(0.922, 0.573, 0.0  ); // #eb9200  – title/text track
pub const RED: Color    = Color::from_rgb(1.0,   0.361, 0.361); // #ff5c5c  – error
pub const ACTIVE_TAB: Color = Color::from_rgb(0.161, 0.502, 0.886); // same as BLUE

// text
pub const TEXT: Color  = Color::from_rgb(0.882, 0.890, 0.910); // #e1e3e8
pub const MUTED: Color = Color::from_rgb(0.541, 0.561, 0.659); // #8a8fa8
pub const DIM: Color   = Color::from_rgb(0.380, 0.400, 0.459); // #616675

// ─── Container styles ──────────────────────────────────────────────────────

pub fn style_topbar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(TOPBAR)),
        border: iced::Border { color: BORDER, width: 0.0, radius: Radius::new(0.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_bg(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(BG)),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_sidebar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(SIDEBAR)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(0.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_panel(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(PANEL)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(4.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(CARD)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(6.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_timeline(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(TIMELINE_BG)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(0.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_track(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(TRACK_BG)),
        border: iced::Border { color: BORDER, width: 0.0, radius: Radius::new(0.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_preview(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(Color::BLACK)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(4.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_preview_mobile(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(Color::BLACK)),
        border: iced::Border {
            // subtle bright border to look like a phone bezel
            color: Color::from_rgb(0.28, 0.30, 0.36),
            width: 3.0,
            radius: Radius::new(14.0),
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn style_ratio_badge(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.07))),
        border: iced::Border {
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            width: 1.0,
            radius: Radius::new(4.0),
        },
        text_color: Some(DIM),
        ..Default::default()
    }
}

pub fn style_media_panel(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(PANEL)),
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(0.0) },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

// ─── Button styles ─────────────────────────────────────────────────────────

pub fn btn_tab_active(_theme: &Theme, _status: button::Status) -> button::Style {
    button::Style {
        background: Some(iced::Background::Color(ACTIVE_TAB)),
        text_color: Color::WHITE,
        border: iced::Border { color: ACTIVE_TAB, width: 0.0, radius: Radius::new(4.0) },
        ..Default::default()
    }
}

pub fn btn_tab_inactive(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.200, 0.212, 0.247),
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: MUTED,
        border: iced::Border { color: Color::TRANSPARENT, width: 0.0, radius: Radius::new(4.0) },
        ..Default::default()
    }
}

pub fn btn_primary(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.549, 0.329, 0.937),
        button::Status::Pressed => Color::from_rgb(0.400, 0.180, 0.780),
        _ => PURPLE,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: Color::WHITE,
        border: iced::Border { color: PURPLE, width: 0.0, radius: Radius::new(5.0) },
        ..Default::default()
    }
}

pub fn btn_secondary(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.200, 0.212, 0.247),
        _ => CARD,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: TEXT,
        border: iced::Border { color: BORDER_LIGHT, width: 1.0, radius: Radius::new(5.0) },
        ..Default::default()
    }
}

pub fn btn_icon(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.200, 0.212, 0.247),
        button::Status::Pressed => Color::from_rgb(0.161, 0.502, 0.886),
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: MUTED,
        border: iced::Border { color: Color::TRANSPARENT, width: 0.0, radius: Radius::new(4.0) },
        ..Default::default()
    }
}

pub fn btn_play(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.200, 0.600, 0.900),
        _ => BLUE,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: Color::WHITE,
        border: iced::Border { color: BLUE, width: 0.0, radius: Radius::new(14.0) },
        ..Default::default()
    }
}

pub fn btn_run(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.0, 0.820, 0.620),
        _ => GREEN,
    };
    button::Style {
        background: Some(iced::Background::Color(bg)),
        text_color: Color::BLACK,
        border: iced::Border { color: GREEN, width: 0.0, radius: Radius::new(5.0) },
        ..Default::default()
    }
}

// ─── SVG Icon helper ───────────────────────────────────────────────────────
pub fn svg_icon(bytes: &'static [u8], size: f32, color: Color) -> svg::Svg<'static> {
    svg::Svg::new(svg::Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
}

// ─── Back-compat aliases used by other modules ─────────────────────────────
pub fn kraken_card(theme: &Theme) -> container::Style { style_card(theme) }
pub fn kraken_panel(theme: &Theme) -> container::Style { style_panel(theme) }
pub fn kraken_bg(theme: &Theme) -> container::Style { style_bg(theme) }
pub fn kraken_sidebar(theme: &Theme) -> container::Style { style_sidebar(theme) }
pub fn kraken_button_primary(theme: &Theme, status: button::Status) -> button::Style { btn_primary(theme, status) }
pub fn kraken_button_secondary(theme: &Theme, status: button::Status) -> button::Style { btn_secondary(theme, status) }
