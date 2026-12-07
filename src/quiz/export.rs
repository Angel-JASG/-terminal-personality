use std::{
    fs,
    io::{self, Write},
    path::Path,
};

use super::ResultSummary;
use crate::content::language::Language;

pub fn export_result(language: Language, result: &ResultSummary) -> io::Result<String> {
    export_result_to(
        Path::new("terminal-personality-result.md"),
        language,
        result,
    )
}

pub(crate) fn export_result_to(
    path: &Path,
    language: Language,
    result: &ResultSummary,
) -> io::Result<String> {
    let (you_are, code_title, dimensions_title, practices_title) = match language {
        Language::English => ("YOU ARE...", "Code", "Dimensions", "Practices to try"),
        Language::Spanish => (
            "TU RESULTADO...",
            "Código",
            "Dimensiones",
            "Prácticas a probar",
        ),
    };
    let mut report = String::new();
    report.push_str("# Terminal Personality\n\n");
    report.push_str(&format!("## {you_are}\n\n{}\n\n", result.archetype_name));
    report.push_str(&format!("{code_title}: {}\n\n", result.code));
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
/// half-written report. `create_new` makes the temp open exclusive: an existing
/// regular file, symlink or hardlink at that name fails instead of being
/// truncated or followed.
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
    if tmp
        .symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to write through a symlinked temp file",
        ));
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    file.write_all(bytes)?;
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
        assert!(contents.contains(&format!("Code: {}", summary.code)));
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

    #[cfg(unix)]
    #[test]
    fn export_refuses_a_symlinked_temp_file() {
        let target = "terminal-personality-result-temp-link.md";
        let tmp = "terminal-personality-result-temp-link.md.tmp";
        let link_target = "terminal-personality-result-temp-target.md";
        fs::write(link_target, "keep me").expect("seed target");
        fs::remove_file(tmp).ok();
        std::os::unix::fs::symlink(link_target, tmp).expect("plant symlink");

        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let summary = scorer.calculate(&[], &HashMap::new());
        let error = export_result_to(Path::new(target), Language::English, &summary)
            .expect_err("symlinked temp file is rejected");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(link_target).unwrap(), "keep me");

        fs::remove_file(tmp).ok();
        fs::remove_file(link_target).ok();
    }

    #[test]
    fn export_refuses_an_existing_temp_file() {
        let target = "terminal-personality-result-existing-temp.md";
        let tmp = "terminal-personality-result-existing-temp.md.tmp";
        fs::write(tmp, "keep me").expect("seed temp file");

        let scorer = PersonalityScorer {
            language: Language::English,
        };
        let summary = scorer.calculate(&[], &HashMap::new());
        let error = export_result_to(Path::new(target), Language::English, &summary)
            .expect_err("existing temp file is rejected");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(tmp).unwrap(), "keep me");

        fs::remove_file(tmp).ok();
    }
}
