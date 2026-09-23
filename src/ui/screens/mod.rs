use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Clear, Paragraph, Wrap},
};

use crate::{
    app::{App, Screen},
    ui::{components, text::t, theme},
    utils::clamp_percent,
};

const MIN_WIDTH: u16 = 54;
const MIN_HEIGHT: u16 = 18;

pub fn draw(frame: &mut Frame, app: &App) {
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        frame.area(),
    );
    if frame.area().width < MIN_WIDTH || frame.area().height < MIN_HEIGHT {
        draw_too_small(frame);
        return;
    }
    match app.screen() {
        Screen::Splash => splash(frame, app),
        Screen::Menu => menu(frame, app),
        Screen::About => about(frame, app),
        Screen::Test => test(frame, app),
        Screen::Results => results(frame, app),
    }
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width.min(vertical[1].width)),
            Constraint::Fill(1),
        ])
        .split(vertical[1]);
    horizontal[1]
}

fn splash(frame: &mut Frame, app: &App) {
    let language = app.language();
    let area = centered(frame.area(), 68, 17);
    let lines = vec![
        Line::from("").centered(),
        Line::from(Span::styled(
            t(language, "title"),
            theme::title().add_modifier(Modifier::BOLD),
        ))
        .centered(),
        Line::from("").centered(),
        Line::from(Span::styled(t(language, "intro"), theme::muted())).centered(),
        Line::from("").centered(),
        Line::from(vec![
            Span::styled("Enter", theme::accent()),
            Span::raw(format!("  {}", t(language, "begin"))),
        ])
        .centered(),
        Line::from(vec![
            Span::styled("q", theme::accent()),
            Span::raw(format!("      {}", t(language, "quit"))),
        ])
        .centered(),
        Line::from(vec![
            Span::styled("l", theme::accent()),
            Span::raw(format!(
                "      {}: {}",
                t(language, "language"),
                language.label()
            )),
        ])
        .centered(),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .block(components::panel(t(language, "system_ready")))
            .alignment(Alignment::Center),
        area,
    );
}

fn menu(frame: &mut Frame, app: &App) {
    let language = app.language();
    let area = centered(frame.area(), 62, 18);
    let body = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(8),
            Constraint::Min(1),
        ])
        .split(area);
    frame.render_widget(components::panel("terminal-personality"), area);
    frame.render_widget(
        Paragraph::new(t(language, "choose_route")).style(theme::muted()),
        body[0],
    );
    let options = [
        t(language, "start"),
        t(language, "about"),
        t(language, "quit"),
    ];
    let lines: Vec<Line> = options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            if index == app.menu_index() {
                Line::from(vec![
                    Span::styled("› ", theme::accent()),
                    Span::styled(*option, theme::title()),
                ])
            } else {
                Line::from(Span::styled(format!("  {option}"), theme::muted()))
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), body[2]);
    components::footer(
        frame,
        body[3],
        &[
            ("↑↓", t(language, "navigate")),
            ("Enter", t(language, "select")),
            ("l", t(language, "language")),
            ("q", t(language, "quit")),
        ],
    );
}

fn about(frame: &mut Frame, app: &App) {
    let language = app.language();
    let area = centered(frame.area(), 68, 19);
    let body = area.inner(Margin::new(2, 2));
    let text = Text::from(vec![
        Line::from(Span::styled(t(language, "title"), theme::title())),
        Line::from(""),
        Line::from(Span::styled(t(language, "about_copy"), theme::muted())),
        Line::from(""),
        Line::from(vec![
            Span::styled("Enter / Esc", theme::accent()),
            Span::raw(format!("  {}", t(language, "return"))),
        ]),
    ]);
    frame.render_widget(
        Paragraph::new(text)
            .block(components::panel(t(language, "about")))
            .wrap(Wrap { trim: true }),
        area,
    );
    let _ = body;
}

fn test(frame: &mut Frame, app: &App) {
    let language = app.language();
    let area = centered(frame.area(), 78, 25);
    frame.render_widget(components::panel(t(language, "test_session")), area);
    let body = area.inner(Margin::new(2, 1));
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(8),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(body);
    let (current, total) = app.quiz().progress();
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            format!("{} {current:02} / {total:02}", t(language, "question")),
            theme::accent(),
        )])),
        rows[0],
    );
    components::progress(frame, rows[2], clamp_percent(current, total));
    let question = &app.questions()[app.quiz().current_index()];
    let question_copy = question.description.as_ref().map_or_else(
        || question.text.clone(),
        |description| format!("{}\n{description}", question.text),
    );
    frame.render_widget(
        Paragraph::new(question_copy)
            .style(theme::title())
            .wrap(Wrap { trim: true }),
        rows[3],
    );
    let answers: Vec<Line> = question
        .answers
        .iter()
        .enumerate()
        .map(|(index, answer)| {
            if index == app.quiz().selected_index() {
                Line::from(vec![
                    Span::styled("› ", theme::accent()),
                    Span::styled(answer.text.as_str(), theme::title()),
                ])
            } else {
                Line::from(Span::styled(format!("  {}", answer.text), theme::muted()))
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(answers), rows[5]);
    components::footer(
        frame,
        rows[7],
        &[
            ("↑↓", t(language, "navigate")),
            ("Enter", t(language, "select")),
            ("Esc", t(language, "back")),
            ("l", t(language, "language")),
            ("q", t(language, "quit")),
        ],
    );
}

fn results(frame: &mut Frame, app: &App) {
    let language = app.language();
    let area = centered(frame.area(), 78, 28);
    frame.render_widget(components::panel(t(language, "result")), area);
    let body = area.inner(Margin::new(2, 1));
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(5),
            Constraint::Length(1),
            Constraint::Length(7),
            Constraint::Min(1),
        ])
        .split(body);
    let result = app.result();
    let title = result
        .map(|value| value.archetype_name.as_str())
        .unwrap_or("[PERSONALITY NAME]");
    let description = result
        .map(|value| value.description.as_str())
        .unwrap_or("[PERSONALITY DESCRIPTION]");
    frame.render_widget(
        Paragraph::new(t(language, "you_are")).style(theme::accent()),
        rows[0],
    );
    frame.render_widget(Paragraph::new(title).style(theme::title()), rows[1]);
    frame.render_widget(
        Paragraph::new(description)
            .style(theme::muted())
            .wrap(Wrap { trim: true }),
        rows[2],
    );
    if let Some(result) = result {
        let dimension_lines: Vec<Line> = result
            .dimensions
            .iter()
            .map(|dimension| {
                let filled = "█".repeat((dimension.value / 5) as usize);
                let empty = "░".repeat(20usize.saturating_sub(filled.chars().count()));
                Line::from(vec![
                    Span::styled(format!("{:<16}", dimension.label), theme::muted()),
                    Span::styled(filled, theme::accent()),
                    Span::styled(empty, theme::muted()),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(dimension_lines), rows[4]);
        let practice_lines: Vec<Line> = result
            .recommendations
            .iter()
            .map(|recommendation| {
                Line::from(vec![
                    Span::styled("• ", theme::accent()),
                    Span::raw(recommendation.as_str()),
                ])
            })
            .collect();
        frame.render_widget(
            Paragraph::new(t(language, "practices")).style(theme::accent()),
            rows[5],
        );
        frame.render_widget(
            Paragraph::new(practice_lines).wrap(Wrap { trim: true }),
            rows[6],
        );
    }
    if let Some(notice) = app.notice() {
        let label = if notice.ok {
            format!("{} {}", t(language, "saved"), notice.filename)
        } else {
            t(language, "save_failed").to_string()
        };
        frame.render_widget(Paragraph::new(label).style(theme::accent()), rows[7]);
    } else {
        components::footer(
            frame,
            rows[7],
            &[
                ("r", t(language, "restart")),
                ("s", t(language, "save")),
                ("Enter", t(language, "menu")),
                ("l", t(language, "language")),
                ("q", t(language, "quit")),
            ],
        );
    }
}

fn draw_too_small(frame: &mut Frame) {
    let area = centered(frame.area(), frame.area().width.saturating_sub(4), 5);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(
            "Terminal Personality needs at least 54 × 18 cells.\nResize the terminal to continue.",
        )
        .block(components::panel("more space required"))
        .style(theme::muted())
        .alignment(Alignment::Center),
        area,
    );
}
