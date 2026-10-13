pub mod components;
pub mod screens;
pub mod text;
pub mod theme;

use crate::app::App;
use ratatui::Frame;
use std::time::Duration;

pub fn draw(frame: &mut Frame, app: &mut App, delta: Duration) {
    screens::draw(frame, app);
    let area = frame.area();
    app.effects_mut().apply(frame.buffer_mut(), area, delta);
}
