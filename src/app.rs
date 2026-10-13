use std::time::{Duration, Instant};

use crate::{
    content::{language::Language, questions::placeholder_questions},
    effects::Effects,
    input::Action,
    quiz::{PersonalityScorer, Question, QuizState, ResultSummary, Scorer, export_result},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Splash,
    Menu,
    About,
    Test,
    Results,
}

pub struct SaveNotice {
    pub ok: bool,
    pub filename: String,
    pub expires: Instant,
}

pub struct App {
    screen: Screen,
    language: Language,
    menu_index: usize,
    questions: Vec<Question>,
    quiz: QuizState,
    result: Option<ResultSummary>,
    effects: Effects,
    notice: Option<SaveNotice>,
    quit: bool,
}

impl App {
    #[cfg(test)]
    pub fn new() -> Self {
        Self::with_language(Language::English)
    }

    pub fn with_language(language: Language) -> Self {
        let questions = placeholder_questions(language);
        Self {
            screen: Screen::Splash,
            language,
            menu_index: 0,
            quiz: QuizState::new(questions.len()),
            questions,
            result: None,
            effects: Effects::new(Screen::Splash),
            notice: None,
            quit: false,
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }
    pub fn language(&self) -> Language {
        self.language
    }
    pub fn menu_index(&self) -> usize {
        self.menu_index
    }
    pub fn questions(&self) -> &[Question] {
        &self.questions
    }
    pub fn quiz(&self) -> &QuizState {
        &self.quiz
    }
    pub fn result(&self) -> Option<&ResultSummary> {
        self.result.as_ref()
    }
    pub fn effects_mut(&mut self) -> &mut Effects {
        &mut self.effects
    }
    pub fn should_quit(&self) -> bool {
        self.quit
    }
    pub fn notice(&self) -> Option<&SaveNotice> {
        self.notice.as_ref()
    }
    pub fn is_animating(&self) -> bool {
        self.notice.is_some() || self.effects.is_active()
    }

    /// Returns `true` when something changed and a redraw is required.
    pub fn tick(&mut self) -> bool {
        if let Some(notice) = &self.notice
            && notice.expires <= Instant::now()
        {
            self.notice = None;
            return true;
        }
        false
    }

    pub fn handle(&mut self, action: Action) {
        if action == Action::Quit {
            self.quit = true;
            return;
        }
        if action == Action::ToggleLanguage {
            self.language.toggle();
            self.questions = placeholder_questions(self.language);
            if self.result.is_some() {
                let scorer = PersonalityScorer {
                    language: self.language,
                };
                self.result = Some(scorer.calculate(&self.questions, self.quiz.answers()));
            }
            return;
        }
        match self.screen {
            Screen::Splash => {
                if matches!(action, Action::Confirm | Action::Back) {
                    self.go_to(Screen::Menu);
                }
            }
            Screen::Menu => self.handle_menu(action),
            Screen::About => {
                if matches!(action, Action::Confirm | Action::Back) {
                    self.go_to(Screen::Menu);
                }
            }
            Screen::Test => self.handle_test(action),
            Screen::Results => match action {
                Action::Restart => self.restart(),
                Action::Save => self.save_result(),
                Action::Confirm | Action::Back => self.go_to(Screen::Menu),
                _ => {}
            },
        }
    }

    fn handle_menu(&mut self, action: Action) {
        match action {
            Action::Up => self.menu_index = self.menu_index.saturating_sub(1),
            Action::Down => self.menu_index = (self.menu_index + 1).min(2),
            Action::Back => self.go_to(Screen::Splash),
            Action::Confirm => match self.menu_index {
                0 => self.go_to(Screen::Test),
                1 => self.go_to(Screen::About),
                _ => self.quit = true,
            },
            _ => {}
        }
    }

    fn handle_test(&mut self, action: Action) {
        let answer_count = self.questions[self.quiz.current_index()].answers.len();
        match action {
            Action::Up => self.quiz.move_selection_up(),
            Action::Down => self.quiz.move_selection_down(answer_count),
            Action::Back => {
                if self.quiz.current_index() == 0 {
                    self.go_to(Screen::Menu);
                } else {
                    self.quiz.previous();
                }
            }
            Action::Confirm => {
                let question = &self.questions[self.quiz.current_index()];
                let answer = question.answers[self.quiz.selected_index()].id.clone();
                self.quiz.select(question.id.clone(), answer);
                if self.quiz.is_last() {
                    let scorer = PersonalityScorer {
                        language: self.language,
                    };
                    self.result = Some(scorer.calculate(&self.questions, self.quiz.answers()));
                    self.go_to(Screen::Results);
                } else {
                    self.quiz.next();
                }
            }
            _ => {}
        }
    }

    fn restart(&mut self) {
        self.quiz = QuizState::new(self.questions.len());
        self.result = None;
        self.go_to(Screen::Test);
    }

    fn save_result(&mut self) {
        if let Some(result) = &self.result {
            let filename = export_result(self.language, result);
            self.notice = Some(SaveNotice {
                ok: filename.is_ok(),
                filename: filename.unwrap_or_default(),
                expires: Instant::now() + Duration::from_secs(4),
            });
        }
    }

    fn go_to(&mut self, screen: Screen) {
        self.screen = screen;
        self.effects.begin(screen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_start_transitions_to_test() {
        let mut app = App::new();
        app.handle(Action::Confirm);
        app.handle(Action::Confirm);
        assert_eq!(app.screen(), Screen::Test);
    }

    #[test]
    fn language_switch_reloads_localized_content_without_changing_ids() {
        let mut app = App::new();
        app.handle(Action::ToggleLanguage);
        assert_eq!(app.language(), Language::Spanish);
        assert_eq!(
            app.questions()[0].text,
            "Viernes, 17:58. Producción devuelve 500. ¿Cuál es tu primer movimiento?"
        );
        assert_eq!(app.questions()[0].id, "friday");
    }

    #[test]
    fn language_switch_relocalizes_an_existing_result() {
        let mut app = App::new();
        app.handle(Action::Confirm);
        app.handle(Action::Confirm);
        for _ in 0..app.questions().len() {
            app.handle(Action::Confirm);
        }
        assert_eq!(app.screen(), Screen::Results);
        let english = app.result().unwrap().archetype_name.clone();
        app.handle(Action::ToggleLanguage);
        let spanish = app.result().unwrap().archetype_name.clone();
        assert_ne!(english, spanish);
        assert_eq!(app.screen(), Screen::Results);
    }
}
