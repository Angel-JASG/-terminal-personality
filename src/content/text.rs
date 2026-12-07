use crate::content::language::Language;

/// Textos de la interfaz. Añadir un idioma exige rellenar todos los campos:
/// el `match` de `Language::text` no compila hasta hacerlo.
#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub title: &'static str,
    pub intro: &'static str,
    pub begin: &'static str,
    pub system_ready: &'static str,
    pub choose_route: &'static str,
    pub start: &'static str,
    pub about: &'static str,
    pub quit: &'static str,
    pub navigate: &'static str,
    pub select: &'static str,
    pub back: &'static str,
    pub test_session: &'static str,
    pub question: &'static str,
    pub result: &'static str,
    pub practices: &'static str,
    pub restart: &'static str,
    pub save: &'static str,
    pub menu: &'static str,
    pub return_hint: &'static str,
    pub about_copy: &'static str,
    pub you_are: &'static str,
    pub language: &'static str,
    pub saved: &'static str,
    pub save_failed: &'static str,
}

impl Language {
    pub fn text(self) -> &'static Text {
        match self {
            Language::English => &ENGLISH,
            Language::Spanish => &SPANISH,
        }
    }
}

pub const ENGLISH: Text = Text {
    title: "TERMINAL PERSONALITY",
    intro: "A satirical personality test for developers, grounded in real engineering trade-offs.",
    begin: "begin",
    system_ready: "system ready",
    choose_route: "Choose a route.",
    start: "Start Test",
    about: "About",
    quit: "Quit",
    navigate: "navigate",
    select: "select",
    back: "back",
    test_session: "test session",
    question: "QUESTION",
    result: "result",
    practices: "PRACTICES TO TRY",
    restart: "restart",
    save: "save result",
    menu: "menu",
    return_hint: "return to menu",
    about_copy: "Twelve dilemmas about real engineering trade-offs map you onto five dimensions: craft, \
                  momentum, forensics, ritual, and collaboration — and from those onto one of five \
                  archetypes.\n\nThe result is a profile with practical next practices, not a verdict. \
                  It is keyboard-first, runs entirely in your terminal, and ships in English and Spanish \
                  (press l to switch).",
    you_are: "YOU ARE...",
    language: "language",
    saved: "saved →",
    save_failed: "could not write the result file",
};

pub const SPANISH: Text = Text {
    title: "TERMINAL PERSONALITY",
    intro: "Un test de personalidad satírico para programadores, basado en dilemas reales de ingeniería.",
    begin: "comenzar",
    system_ready: "sistema listo",
    choose_route: "Elige una ruta.",
    start: "Iniciar test",
    about: "Acerca de",
    quit: "Salir",
    navigate: "navegar",
    select: "seleccionar",
    back: "volver",
    test_session: "sesión de test",
    question: "PREGUNTA",
    result: "resultado",
    practices: "PRÁCTICAS A PROBAR",
    restart: "reiniciar",
    save: "guardar resultado",
    menu: "menú",
    return_hint: "volver al menú",
    about_copy: "Doce dilemas sobre trade-offs reales de ingeniería te mapean en cinco dimensiones: \
                  criterio, impulso, forense, ritual y equipo — y de ahí a uno de cinco arquetipos.\n\n\
                  El resultado es un perfil con prácticas concretas para aplicar, no un veredicto. \
                  Funciona 100% con teclado, corre en tu terminal y está disponible en inglés y español \
                  (presiona l para cambiar).",
    you_are: "TU RESULTADO...",
    language: "idioma",
    saved: "guardado →",
    save_failed: "no se pudo escribir el archivo de resultado",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_distinct_copy_where_it_matters() {
        assert_eq!(
            Language::English.text().title,
            Language::Spanish.text().title
        );
        assert_ne!(
            Language::English.text().intro,
            Language::Spanish.text().intro
        );
        assert_ne!(
            Language::English.text().about_copy,
            Language::Spanish.text().about_copy
        );
    }
}
