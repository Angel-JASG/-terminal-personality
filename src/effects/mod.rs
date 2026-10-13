use std::time::Duration;

use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use tachyonfx::{Effect, fx};

use crate::app::Screen;

/// Owns short-lived effects so screen code only requests a transition.
pub struct Effects {
    entry: Option<Effect>,
}

impl Effects {
    pub fn new(screen: Screen) -> Self {
        let mut effects = Self { entry: None };
        effects.begin(screen);
        effects
    }
    pub fn begin(&mut self, _screen: Screen) {
        self.entry = Some(fx::fade_from_fg(Color::Rgb(19, 23, 32), 180));
    }
    pub fn is_active(&self) -> bool {
        self.entry.is_some()
    }
    pub fn apply(&mut self, buffer: &mut Buffer, area: Rect, elapsed: Duration) {
        if let Some(effect) = &mut self.entry
            && effect.process(elapsed.into(), buffer, area).is_none()
        {
            self.entry = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_effect_set_is_active() {
        assert!(Effects::new(Screen::Splash).is_active());
    }
}
