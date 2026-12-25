use iced::widget::container;
use iced::{Color, Theme, border::Radius};

pub const BG: Color = Color::from_rgb(0.051, 0.059, 0.102); // #0d0f1a
pub const CARD: Color = Color::from_rgb(0.082, 0.094, 0.157); // #151828
pub const PANEL: Color = Color::from_rgb(0.098, 0.110, 0.176); // #191c2d
pub const BORDER: Color = Color::from_rgb(0.165, 0.180, 0.247); // #2a2e3f
pub const PURPLE: Color = Color::from_rgb(0.482, 0.247, 0.894); // #7b3fe4
pub const GREEN: Color = Color::from_rgb(0.0, 0.753, 0.545); // #00c08b
pub const RED: Color = Color::from_rgb(1.0, 0.361, 0.361); // #ff5c5c
pub const TEXT: Color = Color::from_rgb(0.910, 0.910, 0.910); // #e8e8e8
pub const MUTED: Color = Color::from_rgb(0.541, 0.561, 0.659); // #8a8fa8

pub fn kraken_card(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(CARD)),
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn kraken_panel(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(PANEL)),
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(6.0),
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn kraken_bg(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(BG)),
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn kraken_sidebar(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(PANEL)),
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(0.0),
        },
        text_color: Some(TEXT),
        ..Default::default()
    }
}

pub fn kraken_button_primary(theme: &Theme, status: iced::widget::button::Status) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: Some(iced::Background::Color(PURPLE)),
        text_color: TEXT,
        border: iced::Border { color: PURPLE, width: 0.0, radius: Radius::new(6.0) },
        ..Default::default()
    }
}

pub fn kraken_button_secondary(theme: &Theme, status: iced::widget::button::Status) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: Some(iced::Background::Color(CARD)),
        text_color: TEXT,
        border: iced::Border { color: BORDER, width: 1.0, radius: Radius::new(6.0) },
        ..Default::default()
    }
}
