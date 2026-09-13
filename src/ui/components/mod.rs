use crate::ui::theme;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

pub fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::ACCENT_DIM))
        .title(Span::styled(format!(" {title} "), theme::muted()))
}

pub fn footer(frame: &mut Frame, area: Rect, controls: &[(&str, &str)]) {
    let spans = controls
        .iter()
        .enumerate()
        .flat_map(|(index, (key, label))| {
            let separator = if index == 0 { "" } else { "   " };
            [
                Span::raw(separator),
                Span::styled(*key, theme::accent()),
                Span::raw(format!(" {label}")),
            ]
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(theme::muted()),
        area,
    );
}

pub fn progress(frame: &mut Frame, area: Rect, percent: u16) {
    frame.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(theme::ACCENT).bg(theme::SURFACE))
            .label(format!("{percent}%"))
            .percent(percent),
        area,
    );
}
