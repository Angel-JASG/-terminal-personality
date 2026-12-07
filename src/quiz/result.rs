#[derive(Debug, Clone)]
pub struct DimensionScore {
    pub id: String,
    pub label: String,
    pub value: u8,
}

#[derive(Debug, Clone)]
pub struct ResultSummary {
    pub archetype_id: String,
    pub archetype_name: String,
    pub description: String,
    pub dimensions: Vec<DimensionScore>,
    pub recommendations: Vec<String>,
}
