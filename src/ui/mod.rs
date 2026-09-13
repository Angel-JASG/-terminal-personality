pub mod components;
pub mod screens;
pub mod text;
pub mod theme;

use crate::app::App;
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &mut App) {
    screens::draw(frame, app);
    let area = frame.area();
    app.effects_mut().apply(
        frame.buffer_mut(),
        area,
        std::time::Duration::from_millis(50),
    );
}
