use super::{AnswerId, DimensionScore, Question, ResultSummary};
use crate::content::{
    language::Language,
    profiles::{ProfileDefinition, profiles},
    scoring::{
        ARCHETYPE_RULES, DEFAULT_ARCHETYPE, DIMENSIONS, NORMALIZATION_DIVISOR, SCORE_MAX,
        SCORE_MIN, dimension_label, insight_for,
    },
};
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
        let ranked: Vec<(&str, u8)> = DIMENSIONS
            .iter()
            .map(|dimension| {
                let raw = totals.get(dimension.id).copied().unwrap_or_default();
                let value = (raw * 100 / NORMALIZATION_DIVISOR).clamp(SCORE_MIN, SCORE_MAX) as u8;
                (dimension.id, value)
            })
            .collect();
        let scores = ranked
            .iter()
            .map(|(dimension, value)| DimensionScore {
                id: (*dimension).into(),
                label: dimension_label(self.language, dimension).into(),
                value: *value,
            })
            .collect();
        let mut strongest = ranked;
        strongest.sort_by_key(|(_, value)| std::cmp::Reverse(*value));
        let recommendations: Vec<String> = strongest
            .iter()
            .take(2)
            .filter_map(|(dimension, value)| insight_for(dimension, *value, self.language))
            .map(String::from)
            .collect();
        let winner = ARCHETYPE_RULES
            .iter()
            .find(|rule| totals.get(rule.dimension).copied().unwrap_or_default() >= rule.min_score)
            .map(|rule| rule.id)
            .unwrap_or(DEFAULT_ARCHETYPE);
        let catalog = profiles();
        let profile = catalog
            .get(self.language)
            .iter()
            .find(|profile| profile.id == winner)
            .cloned()
            .unwrap_or_else(|| ProfileDefinition {
                id: winner.into(),
                name: winner.into(),
                description: String::new(),
            });
        ResultSummary {
            archetype_id: winner.into(),
            archetype_name: profile.name,
            description: profile.description,
            dimensions: scores,
            recommendations,
        }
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
        assert!(!result.recommendations.is_empty());
    }

    #[test]
    fn all_five_dimensions_are_reported() {
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&[], &HashMap::new());
        assert_eq!(result.dimensions.len(), 5);
    }
}
