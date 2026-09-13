use crate::{
    content::language::Language,
    quiz::{Answer, Question},
};

pub fn placeholder_questions(language: Language) -> Vec<Question> {
    let es = language == Language::Spanish;
    let copy = |english, spanish| if es { spanish } else { english };
    vec![
        q(
            "friday",
            copy(
                "Friday, 17:58. Production returns 500. What is your first move?",
                "Viernes, 17:58. Producción devuelve 500. ¿Cuál es tu primer movimiento?",
            ),
            vec![
                a(
                    "rollback",
                    copy(
                        "Rollback, communicate, then investigate with a calm pulse.",
                        "Rollback, aviso al equipo y luego investigo con pulso estable.",
                    ),
                    &[("momentum", 2), ("collaboration", 3)],
                ),
                a(
                    "logs",
                    copy(
                        "Open logs and follow the first weird timestamp like a detective.",
                        "Abro logs y sigo el primer timestamp raro como detective.",
                    ),
                    &[("forensics", 4)],
                ),
                a(
                    "hotfix",
                    copy(
                        "Patch the one line I am almost certain caused this.",
                        "Parcheo la línea que estoy casi seguro que causó esto.",
                    ),
                    &[("momentum", 4)],
                ),
                a(
                    "wait",
                    copy(
                        "Check whether someone else has already announced an incident.",
                        "Reviso si alguien más ya anunció el incidente.",
                    ),
                    &[("collaboration", 2), ("ritual", 1)],
                ),
            ],
        ),
        q(
            "warning",
            copy(
                "A compiler warning has lived in the project for six months. Today it looks at you.",
                "Un warning del compilador lleva seis meses en el proyecto. Hoy te mira.",
            ),
            vec![
                a(
                    "fix",
                    copy(
                        "Fix it; warnings are future bugs rehearsing their entrance.",
                        "Lo arreglo; los warnings son bugs futuros ensayando su entrada.",
                    ),
                    &[("craft", 4)],
                ),
                a(
                    "ticket",
                    copy(
                        "Create a ticket with impeccable reproduction steps and no deadline.",
                        "Creo un ticket con reproducción impecable y sin fecha límite.",
                    ),
                    &[("collaboration", 2), ("ritual", 2)],
                ),
                a(
                    "suppress",
                    copy(
                        "Suppress it locally. The build is peaceful again.",
                        "Lo suprimo localmente. El build vuelve a estar en paz.",
                    ),
                    &[("momentum", 3)],
                ),
                a(
                    "investigate",
                    copy(
                        "Read the compiler documentation until the warning apologizes.",
                        "Leo la documentación del compilador hasta que el warning se disculpe.",
                    ),
                    &[("forensics", 2), ("craft", 2)],
                ),
            ],
        ),
        q(
            "editor",
            copy(
                "You discover a plugin that saves 0.8 seconds per edit, after two hours of setup.",
                "Descubres un plugin que ahorra 0.8 segundos por edición, tras dos horas de setup.",
            ),
            vec![
                a(
                    "install",
                    copy(
                        "Install it, tune it, and write a dotfiles migration plan.",
                        "Lo instalo, ajusto y escribo un plan de migración para dotfiles.",
                    ),
                    &[("ritual", 4)],
                ),
                a(
                    "default",
                    copy(
                        "Keep defaults. Muscle memory is a production dependency.",
                        "Conservo defaults. La memoria muscular es una dependencia de producción.",
                    ),
                    &[("momentum", 2)],
                ),
                a(
                    "measure",
                    copy(
                        "Benchmark it first. Emotion has no place in keystrokes.",
                        "Primero lo mido. La emoción no tiene lugar en las teclas.",
                    ),
                    &[("forensics", 3)],
                ),
                a(
                    "share",
                    copy(
                        "Ask the team whether this belongs in the shared setup.",
                        "Pregunto al equipo si esto pertenece a la configuración compartida.",
                    ),
                    &[("collaboration", 3)],
                ),
            ],
        ),
        q(
            "mystery",
            copy(
                "A function works, but nobody can explain why. The deadline is today.",
                "Una función funciona, pero nadie puede explicar por qué. El deadline es hoy.",
            ),
            vec![
                a(
                    "tests",
                    copy(
                        "Freeze it with tests, then refactor behind glass.",
                        "La congelo con tests y luego refactorizo detrás de un vidrio.",
                    ),
                    &[("craft", 3), ("forensics", 2)],
                ),
                a(
                    "comment",
                    copy(
                        "Add a comment: 'do not touch; ancient reasons'.",
                        "Agrego un comentario: 'no tocar; razones ancestrales'.",
                    ),
                    &[("ritual", 2), ("momentum", 1)],
                ),
                a(
                    "rewrite",
                    copy(
                        "Rewrite it from first principles and accept the consequences.",
                        "La reescribo desde primeros principios y acepto las consecuencias.",
                    ),
                    &[("craft", 2), ("ritual", 2)],
                ),
                a(
                    "ask",
                    copy(
                        "Find the author or ask in the team channel before changing it.",
                        "Busco al autor o pregunto en el canal del equipo antes de tocarla.",
                    ),
                    &[("collaboration", 4)],
                ),
            ],
        ),
        q(
            "abstraction",
            copy(
                "A three-line helper appears twice. Is it time for a framework?",
                "Un helper de tres líneas aparece dos veces. ¿Ya es hora de un framework?",
            ),
            vec![
                a(
                    "duplicate",
                    copy(
                        "Duplicate it once more; a pattern needs witnesses.",
                        "Lo duplico una vez más; un patrón necesita testigos.",
                    ),
                    &[("momentum", 3), ("craft", 1)],
                ),
                a(
                    "generic",
                    copy(
                        "Build a generic layer with traits, adapters, and a diagram.",
                        "Construyo una capa genérica con traits, adaptadores y un diagrama.",
                    ),
                    &[("ritual", 3), ("craft", 2)],
                ),
                a(
                    "discuss",
                    copy(
                        "Ask what variability actually exists before naming it.",
                        "Pregunto qué variabilidad existe realmente antes de nombrarla.",
                    ),
                    &[("collaboration", 3), ("forensics", 1)],
                ),
                a(
                    "extract",
                    copy(
                        "Extract the small common piece and stop there.",
                        "Extraigo la pieza común pequeña y me detengo ahí.",
                    ),
                    &[("craft", 3), ("momentum", 1)],
                ),
            ],
        ),
        q(
            "review",
            copy(
                "Your pull request receives: 'nit: rename this variable.'",
                "Tu pull request recibe: 'nit: renombra esta variable.'",
            ),
            vec![
                a(
                    "rename",
                    copy(
                        "Rename it, thank them, ship it.",
                        "La renombro, agradezco y la envío.",
                    ),
                    &[("collaboration", 3), ("momentum", 2)],
                ),
                a(
                    "essay",
                    copy(
                        "Reply with a concise 900-word naming philosophy.",
                        "Respondo con una concisa filosofía de nombres de 900 palabras.",
                    ),
                    &[("ritual", 3)],
                ),
                a(
                    "context",
                    copy(
                        "Ask what ambiguity they saw and improve the surrounding code.",
                        "Pregunto qué ambigüedad vio y mejoro el código alrededor.",
                    ),
                    &[("craft", 2), ("collaboration", 3)],
                ),
                a(
                    "ignore",
                    copy(
                        "Resolve conversation. The compiler did not complain.",
                        "Resuelvo conversación. El compilador no se quejó.",
                    ),
                    &[("momentum", 2)],
                ),
            ],
        ),
        q(
            "ai",
            copy(
                "An AI assistant writes 40 lines that compile and look confident.",
                "Un asistente de IA escribe 40 líneas que compilan y se ven seguras.",
            ),
            vec![
                a(
                    "verify",
                    copy(
                        "Read every line, test edge cases, keep only what survives.",
                        "Leo cada línea, pruebo casos límite y conservo solo lo que sobrevive.",
                    ),
                    &[("forensics", 3), ("craft", 2)],
                ),
                a(
                    "ship",
                    copy(
                        "It has types and a green check. That is a contract.",
                        "Tiene tipos y un check verde. Eso es un contrato.",
                    ),
                    &[("momentum", 4)],
                ),
                a(
                    "prompt",
                    copy(
                        "Ask it to critique itself three times, then compare answers.",
                        "Le pido que se critique tres veces y comparo las respuestas.",
                    ),
                    &[("ritual", 2), ("forensics", 2)],
                ),
                a(
                    "pair",
                    copy(
                        "Use it as a draft, then ask a human reviewer the risky question.",
                        "La uso como borrador y luego pregunto lo arriesgado a una persona.",
                    ),
                    &[("collaboration", 3), ("craft", 1)],
                ),
            ],
        ),
        q(
            "docs",
            copy(
                "You solve a nasty incident. Documentation is now waiting.",
                "Resuelves un incidente difícil. Ahora la documentación espera.",
            ),
            vec![
                a(
                    "write",
                    copy(
                        "Document the fix while the pain is still specific.",
                        "Documento el arreglo mientras el dolor aún es específico.",
                    ),
                    &[("collaboration", 4)],
                ),
                a(
                    "template",
                    copy(
                        "Create a documentation generator before writing one sentence.",
                        "Creo un generador de documentación antes de escribir una frase.",
                    ),
                    &[("ritual", 3)],
                ),
                a(
                    "ticket",
                    copy(
                        "Open a follow-up ticket titled 'knowledge capture'.",
                        "Abro un ticket de seguimiento titulado 'captura de conocimiento'.",
                    ),
                    &[("momentum", 1), ("collaboration", 2)],
                ),
                a(
                    "logs",
                    copy(
                        "Attach the logs. They contain the true story.",
                        "Adjunto los logs. Ellos contienen la historia verdadera.",
                    ),
                    &[("forensics", 3)],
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
