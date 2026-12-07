use crate::content::language::Language;

/// Un par de textos, uno por idioma. Añadir un idioma obliga a ampliar el
/// `match` de `get`, así que no puede aparecer un fallback silencioso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Localized<T> {
    pub en: T,
    pub es: T,
}

impl<T> Localized<T> {
    pub fn get(&self, language: Language) -> &T {
        match language {
            Language::English => &self.en,
            Language::Spanish => &self.es,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_selects_the_requested_language() {
        let text = Localized {
            en: "start",
            es: "comenzar",
        };
        assert_eq!(*text.get(Language::English), "start");
        assert_eq!(*text.get(Language::Spanish), "comenzar");
    }
}
