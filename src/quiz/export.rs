use std::{fs, io};

use super::ResultSummary;
use crate::content::language::Language;

pub fn export_result(language: Language, result: &ResultSummary) -> io::Result<String> {
    let filename = "terminal-personality-result.md";
    let (you_are, dimensions_title, practices_title) = match language {
        Language::English => ("YOU ARE...", "Dimensions", "Practices to try"),
        Language::Spanish => ("TU RESULTADO...", "Dimensiones", "Prácticas a probar"),
    };
    let mut report = String::new();
    report.push_str("# Terminal Personality\n\n");
    report.push_str(&format!("## {you_are}\n\n{}\n\n", result.archetype_name));
    report.push_str(&format!("{}\n\n", result.description));
    report.push_str(&format!("## {dimensions_title}\n\n"));
    report.push_str("| Dimension | Value |\n|---|---|\n");
    for dimension in &result.dimensions {
        report.push_str(&format!("| {} | {} |\n", dimension.label, dimension.value));
    }
    report.push('\n');
    report.push_str(&format!("## {practices_title}\n\n"));
    for recommendation in &result.recommendations {
        report.push_str(&format!("- {recommendation}\n"));
    }
    fs::write(filename, report)?;
    Ok(filename.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    use crate::quiz::{PersonalityScorer, Scorer};

    #[test]
    fn export_writes_a_markdown_report() {
        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let summary = scorer.calculate(&[], &HashMap::new());
        let filename = export_result(Language::English, &summary).expect("export succeeds");
        let contents = fs::read_to_string(&filename).expect("file readable");
        assert!(contents.starts_with("# Terminal Personality"));
        assert!(contents.contains(&summary.archetype_name));
        fs::remove_file(&filename).ok();
    }
}