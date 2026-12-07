use std::{
    collections::HashMap,
    error::Error,
    fmt,
    io::{self, Write},
};

use serde_json::{Value, json};

use crate::{
    content::{language::Language, questions::placeholder_questions, scoring::archetype_code},
    quiz::{AnswerId, PersonalityScorer, ResultSummary, Scorer},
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
    },
}

pub fn parse<I>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut language = Language::English;
    let mut list = false;
    let mut json = false;
    let mut spec = None;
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
    if list {
        if !json {
            return Err(CliError(
                "--list-questions requires --json. Try --help.".into(),
            ));
        }
        return Ok(Command::Headless(HeadlessCommand::ListQuestions(language)));
    }
    if let Some(spec) = spec {
        if !json {
            return Err(CliError("--answers requires --json. Try --help.".into()));
        }
        return Ok(Command::Headless(HeadlessCommand::Answer {
            language,
            spec,
            json,
        }));
    }
    if json {
        return Err(CliError(
            "--json requires --list-questions or --answers. Try --help.".into(),
        ));
    }
    Ok(Command::Tui(language))
}

/// Runs without touching the terminal, so pipes and redirection work.
pub fn run_headless(command: HeadlessCommand) -> Result<(), CliError> {
    let value = match command {
        HeadlessCommand::ListQuestions(language) => questions_json(language),
        HeadlessCommand::Answer { language, spec, .. } => {
            let questions = placeholder_questions(language);
            let selected = parse_answers(&spec, &questions)?;
            let result = PersonalityScorer { language }.calculate(&questions, &selected);
            result_json(&result)
        }
    };
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{value}").map_err(|error| CliError(format!("cannot write output: {error}")))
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
        placeholder_questions(language)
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
        "code": result_code(result),
        "dimensions": result.dimensions.iter().map(|dimension| json!({
            "id": &dimension.id,
            "label": &dimension.label,
            "value": dimension.value,
        })).collect::<Vec<Value>>(),
        "recommendations": &result.recommendations,
    })
}

fn result_code(result: &ResultSummary) -> String {
    let dominant = result
        .dimensions
        .iter()
        .fold(0, |highest, dimension| highest.max(dimension.value));
    format!("TP-{}-{}", archetype_code(&result.archetype_id), dominant)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).into()).collect()
    }

    #[test]
    fn no_args_selects_the_tui() {
        assert_eq!(parse(args(&[])).unwrap(), Command::Tui(Language::English));
    }

    #[test]
    fn lang_selects_the_tui_language() {
        assert_eq!(
            parse(args(&["--lang", "es"])).unwrap(),
            Command::Tui(Language::Spanish)
        );
    }

    #[test]
    fn help_and_version_do_not_open_the_tui() {
        assert_eq!(parse(args(&["--help"])).unwrap(), Command::Help);
        assert_eq!(parse(args(&["-V"])).unwrap(), Command::Version);
    }

    #[test]
    fn unknown_argument_asks_for_help() {
        let error = parse(args(&["--nope"])).unwrap_err().to_string();
        assert!(error.contains("unknown argument '--nope'"), "{error}");
        assert!(error.contains("Try --help."), "{error}");
    }

    #[test]
    fn headless_output_requires_an_explicit_mode() {
        assert!(parse(args(&["--json"])).is_err());
        assert!(parse(args(&["--list-questions"])).is_err());
        assert!(parse(args(&["--answers", "friday=rollback"])).is_err());
        assert!(parse(args(&["--save", "out.md"])).is_err());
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
        let questions = placeholder_questions(Language::English);
        let selected = parse_answers(spec, &questions).unwrap();
        assert_eq!(selected["friday"].0, "rollback");
        assert_eq!(selected["warning"].0, "fix");
        let expected = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&questions, &selected);
        let actual = result_json(&expected);
        assert_eq!(actual["archetype"], expected.archetype_name);
        assert_eq!(actual["dimensions"].as_array().unwrap().len(), 5);
        assert_eq!(actual["recommendations"], json!(expected.recommendations));
        assert!(actual["code"].as_str().unwrap().starts_with("TP-"));
    }

    #[test]
    fn spanish_dimensions_are_localized() {
        let questions = placeholder_questions(Language::Spanish);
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
        let questions = placeholder_questions(Language::English);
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
        let questions = placeholder_questions(Language::English);
        let selected = parse_answers("friday=rollback,warning=fix", &questions).unwrap();
        let english = PersonalityScorer {
            language: Language::English,
        }
        .calculate(&questions, &selected);
        let spanish = PersonalityScorer {
            language: Language::Spanish,
        }
        .calculate(&placeholder_questions(Language::Spanish), &selected);
        let code = result_code(&english);
        assert!(code.starts_with("TP-SHA-"), "{code}");
        let suffix = code.trim_start_matches("TP-SHA-");
        assert!(
            english
                .dimensions
                .iter()
                .any(|dimension| dimension.value.to_string() == suffix),
            "{code} does not match any dimension value"
        );
        assert_eq!(code, result_code(&spanish));
    }
}
