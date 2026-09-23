mod answer;
mod export;
mod question;
mod result;
mod scoring;

pub use answer::{Answer, AnswerId};
pub use export::export_result;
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
}

impl QuizState {
    pub fn new(total: usize) -> Self {
        Self {
            current: 0,
            selected: 0,
            answers: HashMap::new(),
            total,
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
        self.current += 1;
        self.selected = 0;
    }
    pub fn previous(&mut self) {
        self.current = self.current.saturating_sub(1);
        self.selected = 0;
    }
    pub fn move_selection_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }
    pub fn move_selection_down(&mut self, answer_count: usize) {
        self.selected = (self.selected + 1).min(answer_count.saturating_sub(1));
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
}
