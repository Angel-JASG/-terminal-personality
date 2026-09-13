use crate::content::language::Language;

pub fn t(language: Language, key: &str) -> &'static str {
    match (language, key) {
        (_, "title") => "TERMINAL PERSONALITY",
        (Language::English, "intro") => "A developer personality experience.",
        (Language::Spanish, "intro") => "Una experiencia de personalidad para programadores.",
        (Language::English, "intro_placeholder") => "[INTRODUCTION PLACEHOLDER]",
        (Language::Spanish, "intro_placeholder") => "[INTRODUCCIÓN PLACEHOLDER]",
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
        (Language::English, "result_template") => "result template",
        (Language::Spanish, "result_template") => "plantilla de resultado",
        (Language::English, "restart") => "restart",
        (Language::Spanish, "restart") => "reiniciar",
        (Language::English, "menu") => "menu",
        (Language::Spanish, "menu") => "menú",
        (Language::English, "return") => "return to menu",
        (Language::Spanish, "return") => "volver al menú",
        (Language::English, "about_copy") => {
            "Phase one builds the experience, not its future content."
        }
        (Language::Spanish, "about_copy") => {
            "La primera fase construye la experiencia, no su contenido futuro."
        }
        (Language::English, "about_placeholder") => "[ABOUT PLACEHOLDER]",
        (Language::Spanish, "about_placeholder") => "[ACERCA DE PLACEHOLDER]",
        (Language::Spanish, "you_are") => "TU RESULTADO...",
        (_, "you_are") => "YOU ARE...",
        (Language::English, "language") => "language",
        (Language::Spanish, "language") => "idioma",
        _ => "[MISSING TRANSLATION]",
    }
}
