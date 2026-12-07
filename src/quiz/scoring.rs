//! La normalización por el máximo alcanzable afecta a la presentación: el
//! arquetipo no cambia porque `ARCHETYPE_RULES` sigue comparando sumas crudas,
//! pero el orden de las recomendaciones usa los valores normalizados.

use super::{AnswerId, DimensionScore, Question, ResultSummary};
use crate::content::{
    language::Language,
    profiles::{ProfileDefinition, profiles},
    scoring::{
        ARCHETYPE_RULES, DEFAULT_ARCHETYPE, DIMENSIONS, SCORE_MAX, archetype_code, dimension_label,
        insight_for,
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

/// Suma del mayor peso que cada pregunta puede dar a una dimensión.
fn max_for(questions: &[Question], dimension: &str) -> i32 {
    questions
        .iter()
        .filter_map(|question| {
            question
                .answers
                .iter()
                .filter_map(|answer| answer.scoring.values.get(dimension))
                .max()
                .copied()
        })
        .sum()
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
                let maximum = max_for(questions, dimension.id);
                let value = if maximum > 0 {
                    (raw.saturating_mul(100) / maximum).clamp(0, SCORE_MAX) as u8
                } else {
                    0
                };
                (dimension.id, value)
            })
            .collect();
        let scores: Vec<DimensionScore> = ranked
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
        let dominant = scores.iter().map(|score| score.value).max().unwrap_or(0);
        let code = format!("TP-{}-{}", archetype_code(winner), dominant);
        ResultSummary {
            code,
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
    use crate::content::questions::questions;

    fn select(spec: &str) -> HashMap<String, AnswerId> {
        spec.split(',')
            .map(|token| {
                let (question, answer) = token.split_once('=').unwrap();
                (question.into(), AnswerId(answer.into()))
            })
            .collect()
    }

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

    #[test]
    fn every_dimension_can_reach_one_hundred() {
        use crate::content::scoring::DIMENSIONS;

        let scorer = PersonalityScorer {
            language: Language::English,
        };
        for dimension in DIMENSIONS {
            let catalog = questions(Language::English);
            let selected: HashMap<String, AnswerId> = catalog
                .iter()
                .map(|question| {
                    let best = question
                        .answers
                        .iter()
                        .max_by_key(|answer| {
                            answer
                                .scoring
                                .values
                                .get(dimension.id)
                                .copied()
                                .unwrap_or(0)
                        })
                        .unwrap();
                    (question.id.clone(), best.id.clone())
                })
                .collect();
            let result = scorer.calculate(&catalog, &selected);
            let score = result
                .dimensions
                .iter()
                .find(|score| score.id == dimension.id)
                .unwrap();
            assert_eq!(score.value, 100, "dimension {}", dimension.id);
        }
    }

    #[test]
    fn craft_leading_answers_produce_a_distinct_archetype() {
        let catalog = questions(Language::English);
        let spec = "friday=rollback,warning=fix,editor=default,mystery=rewrite,\
                    abstraction=extract,review=context,ai=pair,docs=write,\
                    flaky=rewrite,cve=fork,attention=focus,handoff=format";
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&catalog, &select(spec));
        assert!(result.code.starts_with("TP-ARC-"), "{}", result.code);
    }

    #[test]
    fn same_answers_produce_the_same_code() {
        let questions = questions(Language::English);
        let selected = select("friday=logs,warning=investigate,editor=measure,mystery=tests");
        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let first = scorer.calculate(&questions, &selected);
        let second = scorer.calculate(&questions, &selected);
        assert_eq!(first.code, second.code);
        assert!(first.code.starts_with("TP-LOG-"));
    }

    #[test]
    fn different_archetypes_produce_different_codes() {
        let questions = questions(Language::English);
        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let detective = scorer.calculate(
            &questions,
            &select("friday=logs,warning=investigate,editor=measure,mystery=tests,abstraction=discuss,review=rename,ai=verify,docs=logs,flaky=seed,cve=reachability,attention=agenda,handoff=verify"),
        );
        let purist = scorer.calculate(
            &questions,
            &select("friday=wait,warning=ticket,editor=install,mystery=comment,abstraction=generic,review=essay,ai=prompt,docs=template,flaky=retry,cve=pin,attention=focus,handoff=format"),
        );
        assert_ne!(detective.code, purist.code);
        assert_eq!(detective.code, "TP-LOG-100");
        assert_eq!(purist.code, "TP-PUR-100");
    }

    #[test]
    fn no_answers_reports_zero_for_every_dimension() {
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&[], &HashMap::new());
        assert!(
            result
                .dimensions
                .iter()
                .all(|dimension| dimension.value == 0)
        );
    }

    #[test]
    fn full_momentum_reaches_one_hundred() {
        let spec = "friday=hotfix,warning=suppress,editor=default,mystery=comment,\
                    abstraction=duplicate,review=rename,ai=ship,docs=ticket,\
                    flaky=retry,cve=fork,attention=focus,handoff=trust";
        let selected: HashMap<String, AnswerId> = spec
            .split(',')
            .map(|token| {
                let (question, answer) = token.split_once('=').unwrap();
                (question.into(), AnswerId(answer.into()))
            })
            .collect();
        let questions = questions(Language::English);
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&questions, &selected);
        let momentum = result
            .dimensions
            .iter()
            .find(|dimension| dimension.id == "momentum")
            .unwrap();
        assert_eq!(momentum.value, 100);
    }

    #[test]
    fn partial_momentum_is_proportional() {
        let selected: HashMap<String, AnswerId> = [
            ("friday".into(), AnswerId("hotfix".into())),
            ("warning".into(), AnswerId("suppress".into())),
            ("editor".into(), AnswerId("default".into())),
            ("docs".into(), AnswerId("ticket".into())),
            ("flaky".into(), AnswerId("retry".into())),
            ("cve".into(), AnswerId("fork".into())),
        ]
        .into_iter()
        .collect();
        let questions = questions(Language::English);
        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&questions, &selected);
        let momentum = result
            .dimensions
            .iter()
            .find(|dimension| dimension.id == "momentum")
            .unwrap();
        // 16 puntos de un máximo de 33 con el catálogo de 12 preguntas.
        assert_eq!(momentum.value, 48);
    }
}
