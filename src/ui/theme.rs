use ratatui::style::{Color, Modifier, Style};

pub const BACKGROUND: Color = Color::Rgb(19, 23, 32);
pub const SURFACE: Color = Color::Rgb(29, 35, 47);
pub const TEXT: Color = Color::Rgb(226, 232, 240);
pub const MUTED: Color = Color::Rgb(139, 152, 171);
pub const ACCENT: Color = Color::Rgb(103, 232, 190);
pub const ACCENT_DIM: Color = Color::Rgb(48, 120, 106);

pub fn title() -> Style {
    Style::default().fg(TEXT).add_modifier(Modifier::BOLD)
}
pub fn accent() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}
pub fn muted() -> Style {
    Style::default().fg(MUTED)
}
