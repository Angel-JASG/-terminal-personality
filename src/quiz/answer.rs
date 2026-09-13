use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnswerId(pub String);

#[derive(Debug, Clone, Default)]
pub struct ScoringMetadata {
    /// Open-ended storage for future dimensions, weights, affinities, and special rules.
    pub values: BTreeMap<String, i32>,
}

#[derive(Debug, Clone)]
pub struct Answer {
    pub id: AnswerId,
    pub text: String,
    pub scoring: ScoringMetadata,
}

impl Answer {
    pub fn scored(id: impl Into<String>, text: impl Into<String>, scores: &[(&str, i32)]) -> Self {
        Self {
            id: AnswerId(id.into()),
            text: text.into(),
            scoring: ScoringMetadata {
                values: scores
                    .iter()
                    .map(|(key, value)| ((*key).into(), *value))
                    .collect(),
            },
        }
    }
}
