mod answer;
mod export;
mod question;
mod result;
mod scoring;

pub use answer::{Answer, AnswerId};
pub use export::export_result;
pub(crate) use export::export_result_to;
pub use question::Question;
pub use result::{DimensionScore, ResultSummary};
pub use scoring::{PersonalityScorer, Scorer};

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct QuizState {
    current: usize,
    selected: usize,
    answers: HashMap<String, AnswerId>,
    total: usize,
    remembered: Vec<usize>,
}

impl QuizState {
    pub fn new(total: usize) -> Self {
        Self {
            current: 0,
            selected: 0,
            answers: HashMap::new(),
            total,
            remembered: vec![0; total],
        }
    }
    pub fn current_index(&self) -> usize {
        self.current
    }
    pub fn selected_index(&self) -> usize {
        self.selected
    }
    pub fn answers(&self) -> &HashMap<String, AnswerId> {
        &self.answers
    }
    pub fn progress(&self) -> (usize, usize) {
        (self.current + 1, self.total)
    }
    pub fn is_last(&self) -> bool {
        self.current + 1 == self.total
    }
    pub fn select(&mut self, question_id: String, answer: AnswerId) {
        self.answers.insert(question_id, answer);
    }
    pub fn next(&mut self) {
        self.remember_selection();
        self.current = (self.current + 1).min(self.total.saturating_sub(1));
        self.restore_selection();
    }
    pub fn previous(&mut self) {
        if self.current == 0 {
            return;
        }
        self.remember_selection();
        self.current -= 1;
        self.restore_selection();
    }
    pub fn move_selection_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }
    pub fn move_selection_down(&mut self, answer_count: usize) {
        self.selected = (self.selected + 1).min(answer_count.saturating_sub(1));
    }

    fn remember_selection(&mut self) {
        if let Some(slot) = self.remembered.get_mut(self.current) {
            *slot = self.selected;
        }
    }
    fn restore_selection(&mut self) {
        self.selected = self.remembered.get(self.current).copied().unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_navigation_are_bounded() {
        let mut quiz = QuizState::new(2);
        quiz.move_selection_down(4);
        quiz.select("question-a".into(), AnswerId("answer-b".into()));
        quiz.next();
        assert_eq!(quiz.current_index(), 1);
        assert_eq!(quiz.answers().len(), 1);
    }

    #[test]
    fn navigating_back_restores_the_previous_selection() {
        let mut quiz = QuizState::new(2);
        quiz.move_selection_down(4);
        quiz.next();
        quiz.previous();
        assert_eq!(quiz.current_index(), 0);
        assert_eq!(quiz.selected_index(), 1);
    }
}
