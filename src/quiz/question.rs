use super::Answer;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Question {
    pub id: String,
    pub text: String,
    pub description: Option<String>,
    pub answers: Vec<Answer>,
    pub metadata: BTreeMap<String, String>,
}

impl Question {
    pub fn new(
        id: impl Into<String>,
        text: impl Into<String>,
        description: Option<String>,
        answers: Vec<Answer>,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            description,
            answers,
            metadata: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn question_keeps_content_separate_from_ui() {
        let question = Question::new(
            "q",
            "Question",
            None,
            vec![Answer::scored("a", "Answer", &[])],
        );
        assert_eq!(question.id, "q");
        assert_eq!(question.answers.len(), 1);
    }
}
