use std::{
    collections::HashMap,
    error::Error,
    fmt,
    io::{self, Write},
    path::Path,
};

use serde_json::{Value, json};

use crate::{
    content::{language::Language, questions::questions},
    quiz::{AnswerId, PersonalityScorer, ResultSummary, Scorer, export_result_to},
};

#[derive(Debug)]
pub struct CliError(String);

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for CliError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Tui(Language),
    Help,
    Version,
    Headless(HeadlessCommand),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadlessCommand {
    ListQuestions(Language),
    Answer {
        language: Language,
        spec: String,
        json: bool,
        save: Option<String>,
    },
}

/// Idioma del sistema: --lang manda, luego LC_ALL, LC_MESSAGES y LANG.
pub fn environment_language() -> Language {
    language_from_values(
        std::env::var("LC_ALL").ok().as_deref(),
        std::env::var("LC_MESSAGES").ok().as_deref(),
        std::env::var("LANG").ok().as_deref(),
    )
}

fn language_from_values(
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    lang: Option<&str>,
) -> Language {
    [lc_all, lc_messages, lang]
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
        .map_or(Language::English, Language::from_env_value)
}

pub fn parse<I>(args: I, default: Language) -> Result<Command, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut language = default;
    let mut list = false;
    let mut json = false;
    let mut spec = None;
    let mut save = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--lang" => {
                let value = args
                    .next()
                    .ok_or_else(|| CliError("--lang needs a value: en or es".into()))?;
                language = Language::from_code(&value).ok_or_else(|| {
                    CliError(format!(
                        "unknown language '{}': use en or es",
                        value.escape_debug()
                    ))
                })?;
            }
            "--list-questions" => list = true,
            "--json" => json = true,
            "--answers" => {
                if spec.is_some() {
                    return Err(CliError(
                        "--answers given more than once. Try --help.".into(),
                    ));
                }
                spec = Some(args.next().ok_or_else(|| {
                    CliError("--answers needs a value like friday=rollback".into())
                })?);
            }
            "--save" => {
                if save.is_some() {
                    return Err(CliError("--save given more than once. Try --help.".into()));
                }
                let value = args
                    .next()
                    .ok_or_else(|| CliError("--save needs a path".into()))?;
                if value.starts_with('-') {
                    return Err(CliError(
                        "--save needs a path; use --save=<path> for paths starting with '-'".into(),
                    ));
                }
                save = Some(value);
            }
            option if option.starts_with("--save=") => {
                if save.is_some() {
                    return Err(CliError("--save given more than once. Try --help.".into()));
                }
                save = Some(option.trim_start_matches("--save=").into());
            }
            other => {
                return Err(CliError(format!(
                    "unknown argument '{}'. Try --help.",
                    other.escape_debug()
                )));
            }
        }
    }

    if list && spec.is_some() {
        return Err(CliError(
            "--list-questions and --answers cannot be combined. Try --help.".into(),
        ));
    }
    if save.is_some() && spec.is_none() {
        return Err(CliError("--save requires --answers. Try --help.".into()));
    }
    if list {
        if !json {
            return Err(CliError(
                "--list-questions requires --json. Try --help.".into(),
            ));
        }
        return Ok(Command::Headless(HeadlessCommand::ListQuestions(language)));
    }
    if let Some(spec) = spec {
        if !json && save.is_none() {
            return Err(CliError(
                "--answers requires --json or --save. Try --help.".into(),
            ));
        }
        return Ok(Command::Headless(HeadlessCommand::Answer {
            language,
            spec,
            json,
            save,
        }));
    }
    if json || save.is_some() {
        return Err(CliError(
            "--json and --save require --list-questions or --answers. Try --help.".into(),
        ));
    }
    Ok(Command::Tui(language))
}

/// Runs without touching the terminal, so pipes and redirection work.
pub fn run_headless(command: HeadlessCommand) -> Result<(), CliError> {
    let (value, saved, json) = match command {
        HeadlessCommand::ListQuestions(language) => (questions_json(language), None, true),
        HeadlessCommand::Answer {
            language,
            spec,
            json,
            save,
        } => {
            let questions = questions(language);
            let selected = parse_answers(&spec, &questions)?;
            let result = PersonalityScorer { language }.calculate(&questions, &selected);
            let saved = match save {
                Some(target) => {
                    let path = Path::new(&target);
                    Some(export_result_to(path, language, &result).map_err(|error| {
                        CliError(format!(
                            "cannot save result to '{}': {error}",
                            target.escape_debug()
                        ))
                    })?)
                }
                None => None,
            };
            (result_json(&result), saved, json)
        }
    };
    let mut stdout = io::stdout().lock();
    if json {
        writeln!(stdout, "{value}")
            .map_err(|error| CliError(format!("cannot write output: {error}")))
    } else if let Some(target) = saved {
        writeln!(stdout, "{}", target.escape_debug())
            .map_err(|error| CliError(format!("cannot write output: {error}")))
    } else {
        Ok(())
    }
}

fn parse_answers(
    spec: &str,
    questions: &[crate::quiz::Question],
) -> Result<HashMap<String, AnswerId>, CliError> {
    let mut selected = HashMap::new();
    for token in spec.split(',') {
        let (question_id, answer_id) = token.split_once('=').ok_or_else(|| {
            CliError(format!(
                "invalid answer '{}': use question=answer",
                token.escape_debug()
            ))
        })?;
        if question_id.is_empty() || answer_id.is_empty() {
            return Err(CliError(format!(
                "invalid answer '{}': question and answer ids are required",
                token.escape_debug()
            )));
        }
        let question = questions
            .iter()
            .find(|question| question.id == question_id)
            .ok_or_else(|| {
                CliError(format!(
                    "unknown question id '{}'",
                    question_id.escape_debug()
                ))
            })?;
        if !question
            .answers
            .iter()
            .any(|answer| answer.id.0 == answer_id)
        {
            return Err(CliError(format!(
                "unknown answer id '{}' for question '{}'",
                answer_id.escape_debug(),
                question_id.escape_debug()
            )));
        }
        if selected
            .insert(question_id.into(), AnswerId(answer_id.into()))
            .is_some()
        {
            return Err(CliError(format!(
                "duplicate question id '{}'",
                question_id.escape_debug()
            )));
        }
    }
    Ok(selected)
}

fn questions_json(language: Language) -> Value {
    Value::Array(
        questions(language)
            .iter()
            .map(|question| {
                json!({
                    "id": &question.id,
                    "text": &question.text,
                    "answers": question.answers.iter().map(|answer| json!({
                        "id": &answer.id.0,
                        "text": &answer.text,
                    })).collect::<Vec<Value>>(),
                })
            })
            .collect(),
    )
}

fn result_json(result: &ResultSummary) -> Value {
    json!({
        "archetype": &result.archetype_name,
        "code": &result.code,
        "dimensions": result.dimensions.iter().map(|dimension| json!({
            "id": &dimension.id,
            "label": &dimension.label,
            "value": dimension.value,
        })).collect::<Vec<Value>>(),
        "recommendations": &result.recommendations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).into()).collect()
    }

    #[test]
    fn no_args_selects_the_tui() {
        for default in [Language::English, Language::Spanish] {
            assert_eq!(parse(args(&[]), default).unwrap(), Command::Tui(default));
        }
    }

    #[test]
    fn locale_precedence_uses_the_first_nonempty_value() {
        assert_eq!(
            language_from_values(Some("es_MX.UTF-8"), Some("en_US"), Some("en_US")),
            Language::Spanish
        );
        assert_eq!(
            language_from_values(Some(""), Some("es_ES.UTF-8"), Some("en_US")),
            Language::Spanish
        );
        assert_eq!(
            language_from_values(Some(""), Some(""), Some("es_MX.UTF-8")),
            Language::Spanish
        );
        assert_eq!(language_from_values(None, None, None), Language::English);
        assert_eq!(
            language_from_values(Some("en_US.UTF-8"), Some("es_ES"), Some("es_ES")),
            Language::English
        );
    }

    #[test]
    fn lang_selects_the_tui_language() {
        assert_eq!(
            parse(args(&["--lang", "es"]), Language::English).unwrap(),
            Command::Tui(Language::Spanish)
        );
        assert_eq!(
            parse(args(&["--lang", "en"]), Language::Spanish).unwrap(),
            Command::Tui(Language::English)
        );
    }

    #[test]
    fn help_and_version_do_not_open_the_tui() {
        assert_eq!(
            parse(args(&["--help"]), Language::English).unwrap(),
            Command::Help
        );
        assert_eq!(
            parse(args(&["-V"]), Language::English).unwrap(),
            Command::Version
        );
    }

    #[test]
    fn unknown_argument_asks_for_help() {
        let error = parse(args(&["--nope"]), Language::English)
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown argument '--nope'"), "{error}");
        assert!(error.contains("Try --help."), "{error}");
    }

    #[test]
    fn headless_output_requires_an_explicit_mode() {
        assert!(parse(args(&["--json"]), Language::English).is_err());
        assert!(parse(args(&["--list-questions"]), Language::English).is_err());
        assert!(parse(args(&["--answers", "friday=rollback"]), Language::English).is_err());
        assert!(parse(args(&["--save", "out.md"]), Language::English).is_err());
    }

    #[test]
    fn both_languages_expose_the_same_ids() {
        let english = questions_json(Language::English);
        let spanish = questions_json(Language::Spanish);
        assert_eq!(
            english.as_array().unwrap().len(),
            spanish.as_array().unwrap().len()
        );
        for (en, es) in english
            .as_array()
            .unwrap()
            .iter()
            .zip(spanish.as_array().unwrap())
        {
            assert_eq!(en["id"], es["id"]);
            assert_eq!(
                en["answers"].as_array().unwrap().len(),
                es["answers"].as_array().unwrap().len()
            );
            for (en_answer, es_answer) in en["answers"]
                .as_array()
                .unwrap()
                .iter()
                .zip(es["answers"].as_array().unwrap())
            {
                assert_eq!(en_answer["id"], es_answer["id"]);
            }
            assert_ne!(en["text"], es["text"]);
        }
    }

    #[test]
    fn answers_reuse_the_scorer_without_reimplementing_it() {
        let spec = "friday=rollback,warning=fix";
        let questions = questions(Language::English);
        let selected = parse_answers(spec, &questions).unwrap();
        assert_eq!(selected["friday"].0, "rollback");
        assert_eq!(selected["warning"].0, "fix");
        let expected = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&questions, &selected);
        let actual = result_json(&expected);
        assert_eq!(actual["archetype"], expected.archetype_name);
        assert_eq!(actual["code"], expected.code);
        assert_eq!(actual["dimensions"].as_array().unwrap().len(), 5);
        assert_eq!(actual["recommendations"], json!(expected.recommendations));
        assert!(actual["code"].as_str().unwrap().starts_with("TP-"));
    }

    #[test]
    fn spanish_dimensions_are_localized() {
        let questions = questions(Language::Spanish);
        let selected = parse_answers("friday=rollback", &questions).unwrap();
        let result = PersonalityScorer {
            language: Language::Spanish,
        }
        .calculate(&questions, &selected);
        assert_eq!(result_json(&result)["dimensions"][0]["label"], "Criterio");
        assert_eq!(result_json(&result)["dimensions"][0]["id"], "craft");
    }

    #[test]
    fn unknown_ids_and_bad_tokens_are_rejected_without_panicking() {
        let questions = questions(Language::English);
        let cases = [
            "friday=nope",
            "nope=rollback",
            "friday",
            "friday=",
            "=rollback",
            "friday=rollback,friday=logs",
        ];
        for case in cases {
            assert!(parse_answers(case, &questions).is_err(), "{case}");
        }
    }

    #[test]
    fn code_is_stable_and_language_independent() {
        let english_questions = questions(Language::English);
        let selected = parse_answers("friday=rollback,warning=fix", &english_questions).unwrap();
        let english = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&english_questions, &selected);
        let spanish = PersonalityScorer {
            language: Language::Spanish,
        }
        .calculate(&questions(Language::Spanish), &selected);
        let code = &english.code;
        assert!(code.starts_with("TP-SHA-"), "{code}");
        let suffix = code.trim_start_matches("TP-SHA-");
        assert!(
            english
                .dimensions
                .iter()
                .any(|dimension| dimension.value.to_string() == suffix),
            "{code} does not match any dimension value"
        );
        assert_eq!(code, &spanish.code);
    }

    #[test]
    fn code_with_no_answers_uses_zero() {
        use std::collections::HashMap;

        let result = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&[], &HashMap::new());
        assert_eq!(result.code, "TP-SHA-0");
    }

    #[test]
    fn save_reuses_the_atomic_writer() {
        let path = std::env::temp_dir().join(format!("tp-cli-save-{}.md", std::process::id()));
        let target = path.to_string_lossy().into_owned();
        let command = HeadlessCommand::Answer {
            language: Language::English,
            spec: "friday=rollback".into(),
            json: false,
            save: Some(target),
        };
        run_headless(command).unwrap();
        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(contents.starts_with("# Terminal Personality"));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_parsing_requires_a_path_and_answers() {
        assert!(
            parse(
                args(&["--answers", "friday=rollback", "--save"]),
                Language::English
            )
            .is_err()
        );
        assert!(parse(args(&["--save", "out.md"]), Language::English).is_err());
        assert!(
            parse(
                args(&["--answers", "friday=rollback", "--save", "--json"]),
                Language::English
            )
            .is_err()
        );
    }

    #[test]
    fn save_accepts_the_equals_form_and_json_together() {
        let command = parse(
            args(&["--answers", "friday=rollback", "--save=out.md", "--json"]),
            Language::English,
        )
        .unwrap();
        assert!(matches!(
            command,
            Command::Headless(HeadlessCommand::Answer {
                json: true,
                save: Some(path),
                ..
            }) if path == "out.md"
        ));
    }

    #[test]
    fn save_reports_write_errors_without_panicking() {
        let command = HeadlessCommand::Answer {
            language: Language::English,
            spec: "friday=rollback".into(),
            json: false,
            save: Some("/proc/nope/report.md".into()),
        };
        assert!(run_headless(command).is_err());
    }

    #[test]
    fn saved_markdown_follows_the_language() {
        let path = std::env::temp_dir().join(format!("tp-cli-save-es-{}.md", std::process::id()));
        let target = path.to_string_lossy().into_owned();
        let command = HeadlessCommand::Answer {
            language: Language::Spanish,
            spec: "friday=rollback".into(),
            json: false,
            save: Some(target),
        };
        run_headless(command).unwrap();
        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(contents.contains("TU RESULTADO..."));
        std::fs::remove_file(&path).ok();
    }
}
