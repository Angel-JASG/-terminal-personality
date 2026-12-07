use crate::{
    content::{language::Language, localized::Localized},
    quiz::{Answer, Question},
};

pub fn questions(language: Language) -> Vec<Question> {
    vec![
        q(
            "friday",
            localized(
                language,
                "Friday, 17:58. Production returns 500. What is your first move?",
                "Viernes, 17:58. Producción devuelve 500. ¿Cuál es tu primer movimiento?",
            ),
            vec![
                a(
                    "rollback",
                    localized(
                        language,
                        "Rollback, communicate, then investigate with a calm pulse.",
                        "Rollback, aviso al equipo y luego investigo con pulso estable.",
                    ),
                    &[("momentum", 2), ("collaboration", 3)],
                ),
                a(
                    "logs",
                    localized(
                        language,
                        "Open logs and follow the first weird timestamp like a detective.",
                        "Abro logs y sigo el primer timestamp raro como detective.",
                    ),
                    &[("forensics", 4)],
                ),
                a(
                    "hotfix",
                    localized(
                        language,
                        "Patch the one line I am almost certain caused this.",
                        "Parcheo la línea que estoy casi seguro que causó esto.",
                    ),
                    &[("momentum", 4)],
                ),
                a(
                    "wait",
                    localized(
                        language,
                        "Check whether someone else has already announced an incident.",
                        "Reviso si alguien más ya anunció el incidente.",
                    ),
                    &[("collaboration", 2), ("ritual", 1)],
                ),
            ],
        ),
        q(
            "warning",
            localized(
                language,
                "A compiler warning has lived in the project for six months. Today it looks at you.",
                "Un warning del compilador lleva seis meses en el proyecto. Hoy te mira.",
            ),
            vec![
                a(
                    "fix",
                    localized(
                        language,
                        "Fix it; warnings are future bugs rehearsing their entrance.",
                        "Lo arreglo; los warnings son bugs futuros ensayando su entrada.",
                    ),
                    &[("craft", 4)],
                ),
                a(
                    "ticket",
                    localized(
                        language,
                        "Create a ticket with impeccable reproduction steps and no deadline.",
                        "Creo un ticket con reproducción impecable y sin fecha límite.",
                    ),
                    &[("collaboration", 2), ("ritual", 2)],
                ),
                a(
                    "suppress",
                    localized(
                        language,
                        "Suppress it locally. The build is peaceful again.",
                        "Lo suprimo localmente. El build vuelve a estar en paz.",
                    ),
                    &[("momentum", 3)],
                ),
                a(
                    "investigate",
                    localized(
                        language,
                        "Read the compiler documentation until the warning apologizes.",
                        "Leo la documentación del compilador hasta que el warning se disculpe.",
                    ),
                    &[("forensics", 2), ("craft", 2)],
                ),
            ],
        ),
        q(
            "editor",
            localized(
                language,
                "You discover a plugin that saves 0.8 seconds per edit, after two hours of setup.",
                "Descubres un plugin que ahorra 0.8 segundos por edición, tras dos horas de setup.",
            ),
            vec![
                a(
                    "install",
                    localized(
                        language,
                        "Install it, tune it, and write a dotfiles migration plan.",
                        "Lo instalo, ajusto y escribo un plan de migración para dotfiles.",
                    ),
                    &[("ritual", 4)],
                ),
                a(
                    "default",
                    localized(
                        language,
                        "Keep defaults. Muscle memory is a production dependency.",
                        "Conservo defaults. La memoria muscular es una dependencia de producción.",
                    ),
                    &[("momentum", 2)],
                ),
                a(
                    "measure",
                    localized(
                        language,
                        "Benchmark it first. Emotion has no place in keystrokes.",
                        "Primero lo mido. La emoción no tiene lugar en las teclas.",
                    ),
                    &[("forensics", 3)],
                ),
                a(
                    "share",
                    localized(
                        language,
                        "Ask the team whether this belongs in the shared setup.",
                        "Pregunto al equipo si esto pertenece a la configuración compartida.",
                    ),
                    &[("collaboration", 3)],
                ),
            ],
        ),
        q(
            "mystery",
            localized(
                language,
                "A function works, but nobody can explain why. The deadline is today.",
                "Una función funciona, pero nadie puede explicar por qué. El deadline es hoy.",
            ),
            vec![
                a(
                    "tests",
                    localized(
                        language,
                        "Freeze it with tests, then refactor behind glass.",
                        "La congelo con tests y luego refactorizo detrás de un vidrio.",
                    ),
                    &[("craft", 3), ("forensics", 2)],
                ),
                a(
                    "comment",
                    localized(
                        language,
                        "Add a comment: 'do not touch; ancient reasons'.",
                        "Agrego un comentario: 'no tocar; razones ancestrales'.",
                    ),
                    &[("ritual", 2), ("momentum", 1)],
                ),
                a(
                    "rewrite",
                    localized(
                        language,
                        "Rewrite it from first principles and accept the consequences.",
                        "La reescribo desde primeros principios y acepto las consecuencias.",
                    ),
                    &[("craft", 2), ("ritual", 2)],
                ),
                a(
                    "ask",
                    localized(
                        language,
                        "Find the author or ask in the team channel before changing it.",
                        "Busco al autor o pregunto en el canal del equipo antes de tocarla.",
                    ),
                    &[("collaboration", 4)],
                ),
            ],
        ),
        q(
            "abstraction",
            localized(
                language,
                "A three-line helper appears twice. Is it time for a framework?",
                "Un helper de tres líneas aparece dos veces. ¿Ya es hora de un framework?",
            ),
            vec![
                a(
                    "duplicate",
                    localized(
                        language,
                        "Duplicate it once more; a pattern needs witnesses.",
                        "Lo duplico una vez más; un patrón necesita testigos.",
                    ),
                    &[("momentum", 3), ("craft", 1)],
                ),
                a(
                    "generic",
                    localized(
                        language,
                        "Build a generic layer with traits, adapters, and a diagram.",
                        "Construyo una capa genérica con traits, adaptadores y un diagrama.",
                    ),
                    &[("ritual", 3), ("craft", 2)],
                ),
                a(
                    "discuss",
                    localized(
                        language,
                        "Ask what variability actually exists before naming it.",
                        "Pregunto qué variabilidad existe realmente antes de nombrarla.",
                    ),
                    &[("collaboration", 3), ("forensics", 1)],
                ),
                a(
                    "extract",
                    localized(
                        language,
                        "Extract the small common piece and stop there.",
                        "Extraigo la pieza común pequeña y me detengo ahí.",
                    ),
                    &[("craft", 3), ("momentum", 1)],
                ),
            ],
        ),
        q(
            "review",
            localized(
                language,
                "Your pull request receives: 'nit: rename this variable.'",
                "Tu pull request recibe: 'nit: renombra esta variable.'",
            ),
            vec![
                a(
                    "rename",
                    localized(
                        language,
                        "Rename it, thank them, ship it.",
                        "La renombro, agradezco y la envío.",
                    ),
                    &[("collaboration", 3), ("momentum", 2)],
                ),
                a(
                    "essay",
                    localized(
                        language,
                        "Reply with a concise 900-word naming philosophy.",
                        "Respondo con una concisa filosofía de nombres de 900 palabras.",
                    ),
                    &[("ritual", 3)],
                ),
                a(
                    "context",
                    localized(
                        language,
                        "Ask what ambiguity they saw and improve the surrounding code.",
                        "Pregunto qué ambigüedad vio y mejoro el código alrededor.",
                    ),
                    &[("craft", 2), ("collaboration", 3)],
                ),
                a(
                    "ignore",
                    localized(
                        language,
                        "Resolve conversation. The compiler did not complain.",
                        "Resuelvo conversación. El compilador no se quejó.",
                    ),
                    &[("momentum", 2)],
                ),
            ],
        ),
        q(
            "ai",
            localized(
                language,
                "An AI assistant writes 40 lines that compile and look confident.",
                "Un asistente de IA escribe 40 líneas que compilan y se ven seguras.",
            ),
            vec![
                a(
                    "verify",
                    localized(
                        language,
                        "Read every line, test edge cases, keep only what survives.",
                        "Leo cada línea, pruebo casos límite y conservo solo lo que sobrevive.",
                    ),
                    &[("forensics", 3), ("craft", 2)],
                ),
                a(
                    "ship",
                    localized(
                        language,
                        "It has types and a green check. That is a contract.",
                        "Tiene tipos y un check verde. Eso es un contrato.",
                    ),
                    &[("momentum", 4)],
                ),
                a(
                    "prompt",
                    localized(
                        language,
                        "Ask it to critique itself three times, then compare answers.",
                        "Le pido que se critique tres veces y comparo las respuestas.",
                    ),
                    &[("ritual", 2), ("forensics", 2)],
                ),
                a(
                    "pair",
                    localized(
                        language,
                        "Use it as a draft, then ask a human reviewer the risky question.",
                        "La uso como borrador y luego pregunto lo arriesgado a una persona.",
                    ),
                    &[("collaboration", 3), ("craft", 1)],
                ),
            ],
        ),
        q(
            "docs",
            localized(
                language,
                "You solve a nasty incident. Documentation is now waiting.",
                "Resuelves un incidente difícil. Ahora la documentación espera.",
            ),
            vec![
                a(
                    "write",
                    localized(
                        language,
                        "Document the fix while the pain is still specific.",
                        "Documento el arreglo mientras el dolor aún es específico.",
                    ),
                    &[("collaboration", 4)],
                ),
                a(
                    "template",
                    localized(
                        language,
                        "Create a documentation generator before writing one sentence.",
                        "Creo un generador de documentación antes de escribir una frase.",
                    ),
                    &[("ritual", 3)],
                ),
                a(
                    "ticket",
                    localized(
                        language,
                        "Open a follow-up ticket titled 'knowledge capture'.",
                        "Abro un ticket de seguimiento titulado 'captura de conocimiento'.",
                    ),
                    &[("momentum", 1), ("collaboration", 2)],
                ),
                a(
                    "logs",
                    localized(
                        language,
                        "Attach the logs. They contain the true story.",
                        "Adjunto los logs. Ellos contienen la historia verdadera.",
                    ),
                    &[("forensics", 3)],
                ),
            ],
        ),
        q(
            "flaky",
            localized(
                language,
                "A test fails in CI once every twenty runs. Locally it has never failed.",
                "Un test falla en CI una de cada veinte ejecuciones. En local nunca falla.",
            ),
            vec![
                a(
                    "retry",
                    localized(
                        language,
                        "Add a bounded retry and surface a warning when it fires.",
                        "Añado un reintento con límite y aviso cuando salta.",
                    ),
                    &[("momentum", 3), ("ritual", 1)],
                ),
                a(
                    "seed",
                    localized(
                        language,
                        "Reproduce it with a fixed seed and a loop until it confesses.",
                        "Lo reproduzco con semilla fija y un bucle hasta que confiese.",
                    ),
                    &[("forensics", 4)],
                ),
                a(
                    "rewrite",
                    localized(
                        language,
                        "Rewrite the test around the invariant instead of the timing.",
                        "Reescribo el test alrededor de la invariante, no del timing.",
                    ),
                    &[("craft", 4)],
                ),
                a(
                    "pair",
                    localized(
                        language,
                        "Pair with whoever owns that area before deciding.",
                        "Hago pair con quien conoce esa zona antes de decidir.",
                    ),
                    &[("collaboration", 4)],
                ),
            ],
        ),
        q(
            "cve",
            localized(
                language,
                "A transitive dependency is flagged critical by the scanner. The fix breaks the API.",
                "El escáner marca como crítico una dependencia transitiva. El arreglo rompe la API.",
            ),
            vec![
                a(
                    "fork",
                    localized(
                        language,
                        "Patch or fork now and schedule the upstream migration.",
                        "Parcheo o hago fork ahora y agenda la migración upstream.",
                    ),
                    &[("momentum", 3), ("craft", 2)],
                ),
                a(
                    "pin",
                    localized(
                        language,
                        "Pin the version, open an upgrade ticket with a real owner.",
                        "Fijo la versión y abro un ticket de actualización con dueño real.",
                    ),
                    &[("ritual", 3), ("collaboration", 2)],
                ),
                a(
                    "reachability",
                    localized(
                        language,
                        "Audit whether the vulnerable path is reachable before touching code.",
                        "Audito si la ruta vulnerable es alcanzable antes de tocar código.",
                    ),
                    &[("forensics", 4)],
                ),
                a(
                    "accept",
                    localized(
                        language,
                        "Accept the scanner finding for 48 hours with an owner and a date.",
                        "Acepto el hallazgo del escáner 48 horas con dueño y fecha.",
                    ),
                    &[("collaboration", 3), ("ritual", 1)],
                ),
            ],
        ),
        q(
            "attention",
            localized(
                language,
                "Deep work is interrupted by a meeting that could have been a message.",
                "El trabajo concentrado se corta con una reunión que pudo ser un mensaje.",
            ),
            vec![
                a(
                    "focus",
                    localized(
                        language,
                        "Protect the block and propose an async summary afterwards.",
                        "Protejo el bloque y propongo un resumen asíncrono después.",
                    ),
                    &[("momentum", 3), ("ritual", 1)],
                ),
                a(
                    "attend",
                    localized(
                        language,
                        "Attend and take notes so nobody repeats the question.",
                        "Asisto y tomo notas para que nadie repita la pregunta.",
                    ),
                    &[("collaboration", 4)],
                ),
                a(
                    "agenda",
                    localized(
                        language,
                        "Ask for the agenda first and decide if your presence changes it.",
                        "Pido el orden del día antes y decido si mi presencia lo cambia.",
                    ),
                    &[("forensics", 3), ("momentum", 1)],
                ),
                a(
                    "unblock",
                    localized(
                        language,
                        "Join because it unblocks a decision, then return to the work.",
                        "Me uno porque desbloquea una decisión y luego vuelvo al trabajo.",
                    ),
                    &[("collaboration", 2), ("momentum", 2)],
                ),
            ],
        ),
        q(
            "handoff",
            localized(
                language,
                "An incident arrives with a one-line handover note and no owner online.",
                "Llega un incidente con una nota de traspaso de una línea y sin nadie disponible del equipo dueño.",
            ),
            vec![
                a(
                    "trust",
                    localized(
                        language,
                        "Trust the note and act on it immediately.",
                        "Confío en la nota y actúo de inmediato.",
                    ),
                    &[("momentum", 4)],
                ),
                a(
                    "verify",
                    localized(
                        language,
                        "Contrast the note with the live system before acting.",
                        "Contrasto la nota con el sistema en vivo antes de actuar.",
                    ),
                    &[("forensics", 4)],
                ),
                a(
                    "wake",
                    localized(
                        language,
                        "Wake the author and ask what the line meant.",
                        "Despierto a quien la escribió y pregunto qué quiso decir.",
                    ),
                    &[("collaboration", 4)],
                ),
                a(
                    "format",
                    localized(
                        language,
                        "Keep the note and add one line about what was already ruled out.",
                        "La conservo y añado una línea sobre lo que ya se descartó.",
                    ),
                    &[("ritual", 3), ("craft", 1)],
                ),
            ],
        ),
    ]
}

fn q(id: &str, text: &str, answers: Vec<Answer>) -> Question {
    Question::new(id, text, None, answers)
}
fn a(id: &str, text: &str, scores: &[(&str, i32)]) -> Answer {
    Answer::scored(id, text, scores)
}

fn localized(language: Language, english: &'static str, spanish: &'static str) -> &'static str {
    Localized {
        en: english,
        es: spanish,
    }
    .get(language)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_twelve_four_answer_questions() {
        for language in [Language::English, Language::Spanish] {
            let catalog = questions(language);
            assert_eq!(catalog.len(), 12);
            assert!(catalog.iter().all(|question| question.answers.len() == 4));
        }
    }

    #[test]
    fn both_languages_have_parallel_questions() {
        let english = questions(Language::English);
        let spanish = questions(Language::Spanish);
        assert_eq!(english.len(), spanish.len());
        for (en, es) in english.iter().zip(&spanish) {
            assert_eq!(en.id, es.id);
            assert_eq!(en.answers.len(), es.answers.len());
            for (en_answer, es_answer) in en.answers.iter().zip(&es.answers) {
                assert_eq!(en_answer.id, es_answer.id);
            }
        }
    }
}
