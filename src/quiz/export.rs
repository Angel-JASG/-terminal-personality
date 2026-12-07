use std::{fs, io, path::Path};

use super::ResultSummary;
use crate::content::language::Language;

pub fn export_result(language: Language, result: &ResultSummary) -> io::Result<String> {
    export_result_to(
        Path::new("terminal-personality-result.md"),
        language,
        result,
    )
}

fn export_result_to(path: &Path, language: Language, result: &ResultSummary) -> io::Result<String> {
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
    write_atomic(path, report.as_bytes())?;
    Ok(path.to_string_lossy().into_owned())
}

/// Writes via a sibling temp file then renames, so a crash never leaves a
/// half-written report and a planted symlink is never followed.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path
        .symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to overwrite a symlink",
        ));
    }
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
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
        let path = Path::new("terminal-personality-result-test.md");
        let filename =
            export_result_to(path, Language::English, &summary).expect("export succeeds");
        let contents = fs::read_to_string(&filename).expect("file readable");
        assert!(contents.starts_with("# Terminal Personality"));
        assert!(contents.contains(&summary.archetype_name));
        fs::remove_file(&filename).ok();
    }

    #[cfg(unix)]
    #[test]
    fn export_refuses_to_overwrite_a_symlink() {
        let target = "terminal-personality-result-symlink.md";
        let link_target = "terminal-personality-result-symlink-target.md";
        fs::write(link_target, "keep me").expect("seed target");
        fs::remove_file(target).ok();
        std::os::unix::fs::symlink(link_target, target).expect("plant symlink");

        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let summary = scorer.calculate(&[], &HashMap::new());
        let error = export_result_to(Path::new(target), Language::English, &summary)
            .expect_err("symlink is rejected");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(link_target).unwrap(), "keep me");

        fs::remove_file(target).ok();
        fs::remove_file(link_target).ok();
    }
}
