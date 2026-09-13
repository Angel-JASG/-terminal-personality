use super::{AnswerId, DimensionScore, Question, ResultSummary};
use crate::content::{language::Language, profiles::profiles};
use std::collections::{BTreeMap, HashMap};

pub trait Scorer {
    fn calculate(
        &self,
        questions: &[Question],
        answers: &HashMap<String, AnswerId>,
    ) -> ResultSummary;
}
pub struct PersonalityScorer {
    pub language: Language,
}

impl Scorer for PersonalityScorer {
    fn calculate(
        &self,
        questions: &[Question],
        answers: &HashMap<String, AnswerId>,
    ) -> ResultSummary {
        let mut totals = BTreeMap::<String, i32>::new();
        for question in questions {
            let _metadata = &question.metadata;
            if let Some(answer_id) = answers.get(&question.id)
                && let Some(answer) = question
                    .answers
                    .iter()
                    .find(|answer| &answer.id == answer_id)
            {
                for (dimension, value) in &answer.scoring.values {
                    *totals.entry(dimension.clone()).or_default() += value;
                }
            }
        }
        let dimensions = ["craft", "momentum", "forensics", "ritual", "collaboration"];
        let scores = dimensions
            .iter()
            .map(|dimension| DimensionScore {
                label: dimension_label(self.language, dimension).into(),
                value: (totals.get(*dimension).copied().unwrap_or_default() * 100 / 16)
                    .clamp(8, 100) as u8,
            })
            .collect();
        let winner = if totals.get("forensics").copied().unwrap_or_default() >= 8 {
            "log-detective"
        } else if totals.get("ritual").copied().unwrap_or_default() >= 8 {
            "terminal-purist"
        } else if totals.get("craft").copied().unwrap_or_default() >= 9 {
            "rust-architect"
        } else if totals.get("momentum").copied().unwrap_or_default() >= 9 {
            "pragmatic-shipper"
        } else {
            "stack-shaman"
        };
        let profile = profiles(self.language == Language::Spanish)
            .into_iter()
            .find(|profile| profile.id == winner)
            .expect("internal profile catalog is complete");
        ResultSummary {
            archetype_name: profile.name,
            description: profile.description,
            score_label: if self.language == Language::Spanish {
                "perfil calculado".into()
            } else {
                "profile calculated".into()
            },
            dimensions: scores,
        }
    }
}

fn dimension_label(language: Language, dimension: &str) -> &'static str {
    match (language, dimension) {
        (Language::Spanish, "craft") => "Criterio",
        (Language::Spanish, "momentum") => "Impulso",
        (Language::Spanish, "forensics") => "Forense",
        (Language::Spanish, "ritual") => "Ritual",
        (Language::Spanish, "collaboration") => "Equipo",
        (Language::English, "craft") => "Craft",
        (Language::English, "momentum") => "Momentum",
        (Language::English, "forensics") => "Forensics",
        (Language::English, "ritual") => "Ritual",
        _ => "Collaboration",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scorer_has_a_real_default_archetype() {
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&[], &HashMap::new());
        assert_eq!(result.archetype_name, "The Stack Shaman");
    }
}
