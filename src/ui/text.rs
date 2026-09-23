use crate::content::language::Language;

pub fn t(language: Language, key: &str) -> &'static str {
    match (language, key) {
        (_, "title") => "TERMINAL PERSONALITY",
        (Language::English, "intro") => {
            "A satirical personality test for developers, grounded in real engineering trade-offs."
        }
        (Language::Spanish, "intro") => {
            "Un test de personalidad satírico para programadores, basado en dilemas reales de ingeniería."
        }
        (Language::English, "begin") => "begin",
        (Language::Spanish, "begin") => "comenzar",
        (Language::English, "system_ready") => "system ready",
        (Language::Spanish, "system_ready") => "sistema listo",
        (Language::English, "choose_route") => "Choose a route.",
        (Language::Spanish, "choose_route") => "Elige una ruta.",
        (Language::English, "start") => "Start Test",
        (Language::Spanish, "start") => "Iniciar test",
        (Language::Spanish, "about") => "Acerca de",
        (_, "about") => "About",
        (Language::English, "quit") => "Quit",
        (Language::Spanish, "quit") => "Salir",
        (Language::English, "navigate") => "navigate",
        (Language::Spanish, "navigate") => "navegar",
        (Language::English, "select") => "select",
        (Language::Spanish, "select") => "seleccionar",
        (Language::English, "back") => "back",
        (Language::Spanish, "back") => "volver",
        (Language::English, "test_session") => "test session",
        (Language::Spanish, "test_session") => "sesión de test",
        (Language::English, "question") => "QUESTION",
        (Language::Spanish, "question") => "PREGUNTA",
        (Language::English, "result") => "result",
        (Language::Spanish, "result") => "resultado",
        (Language::English, "practices") => "PRACTICES TO TRY",
        (Language::Spanish, "practices") => "PRÁCTICAS A PROBAR",
        (Language::English, "restart") => "restart",
        (Language::Spanish, "restart") => "reiniciar",
        (Language::English, "save") => "save result",
        (Language::Spanish, "save") => "guardar resultado",
        (Language::English, "menu") => "menu",
        (Language::Spanish, "menu") => "menú",
        (Language::English, "return") => "return to menu",
        (Language::Spanish, "return") => "volver al menú",
        (Language::English, "about_copy") => {
            "Eight dilemmas about real engineering trade-offs map you onto five dimensions: craft, \
             momentum, forensics, ritual, and collaboration — and from those onto one of five \
             archetypes.\n\nThe result is a profile with practical next practices, not a verdict. \
             It is keyboard-first, runs entirely in your terminal, and ships in English and Spanish \
             (press l to switch)."
        }
        (Language::Spanish, "about_copy") => {
            "Ocho dilemas sobre trade-offs reales de ingeniería te mapean en cinco dimensiones: \
             criterio, impulso, forense, ritual y equipo — y de ahí a uno de cinco arquetipos.\n\n\
             El resultado es un perfil con prácticas concretas para aplicar, no un veredicto. \
             Funciona 100% con teclado, corre en tu terminal y está disponible en inglés y español \
             (presiona l para cambiar)."
        }
        (Language::Spanish, "you_are") => "TU RESULTADO...",
        (_, "you_are") => "YOU ARE...",
        (Language::English, "language") => "language",
        (Language::Spanish, "language") => "idioma",
        (Language::English, "saved") => "saved →",
        (Language::Spanish, "saved") => "guardado →",
        (Language::English, "save_failed") => "could not write the result file",
        (Language::Spanish, "save_failed") => "no se pudo escribir el archivo de resultado",
        _ => "[MISSING TRANSLATION]",
    }
}
