#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
}

impl Language {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::English => Self::Spanish,
            Self::Spanish => Self::English,
        };
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }

    /// Los valores de locale que empiezan por `es` seleccionan español;
    /// cualquier otro valor (incluido vacío) selecciona inglés.
    pub fn from_env_value(value: &str) -> Self {
        if value.to_ascii_lowercase().starts_with("es") {
            Self::Spanish
        } else {
            Self::English
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_code_accepts_known_codes_only() {
        assert_eq!(Language::from_code("en"), Some(Language::English));
        assert_eq!(Language::from_code("es"), Some(Language::Spanish));
        assert_eq!(Language::from_code("fr"), None);
    }

    #[test]
    fn from_env_value_maps_es_locales_to_spanish() {
        for value in ["es", "es_ES", "es_MX.UTF-8", "ES"] {
            assert_eq!(
                Language::from_env_value(value),
                Language::Spanish,
                "{value}"
            );
        }
        for value in ["", "en", "en_US.UTF-8", "fr_FR.UTF-8"] {
            assert_eq!(
                Language::from_env_value(value),
                Language::English,
                "{value}"
            );
        }
    }
}
