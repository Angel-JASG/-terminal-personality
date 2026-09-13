#[derive(Debug, Clone)]
pub struct DimensionScore {
    pub label: String,
    pub value: u8,
}

#[derive(Debug, Clone)]
pub struct ResultSummary {
    pub archetype_name: String,
    pub description: String,
    pub score_label: String,
    pub dimensions: Vec<DimensionScore>,
}
