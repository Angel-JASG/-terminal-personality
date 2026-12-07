use crate::content::localized::Localized;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
}

pub fn profiles() -> Localized<Vec<ProfileDefinition>> {
    Localized {
        en: vec![
            ProfileDefinition {
                id: "terminal-purist".into(),
                name: "The Terminal Purist".into(),
                description: "Your setup is a personal operating system. The mouse is an emergency device.".into(),
            },
            ProfileDefinition {
                id: "rust-architect".into(),
                name: "The Rust Architect".into(),
                description: "You see a tiny helper and immediately consider its lifetime, interface, and escape route.".into(),
            },
            ProfileDefinition {
                id: "log-detective".into(),
                name: "The Log Detective".into(),
                description: "Every incident is a mystery; every timestamp is a witness with something to hide.".into(),
            },
            ProfileDefinition {
                id: "stack-shaman".into(),
                name: "The Stack Shaman".into(),
                description: "You turn fragments of collective wisdom into working software, then verify the spell.".into(),
            },
            ProfileDefinition {
                id: "pragmatic-shipper".into(),
                name: "The Pragmatic Shipper".into(),
                description: "You respect elegance, but you know a customer cannot use a perfect branch that never merged.".into(),
            },
        ],
        es: vec![
            ProfileDefinition {
                id: "terminal-purist".into(),
                name: "El Purista de la Terminal".into(),
                description: "Tu setup es un sistema operativo personal. El mouse es un dispositivo de emergencia.".into(),
            },
            ProfileDefinition {
                id: "rust-architect".into(),
                name: "El Arquitecto de Rust".into(),
                description: "Ves un helper pequeño e inmediatamente consideras su lifetime, interfaz y ruta de escape.".into(),
            },
            ProfileDefinition {
                id: "log-detective".into(),
                name: "El Detective de Logs".into(),
                description: "Cada incidente es un misterio; cada timestamp es un testigo con algo que ocultar.".into(),
            },
            ProfileDefinition {
                id: "stack-shaman".into(),
                name: "El Chamán de Stack Overflow".into(),
                description: "Conviertes fragmentos de sabiduría colectiva en software funcional y luego verificas el hechizo.".into(),
            },
            ProfileDefinition {
                id: "pragmatic-shipper".into(),
                name: "El Shipper Pragmático".into(),
                description: "Respetas la elegancia, pero sabes que un cliente no puede usar una rama perfecta que nunca se fusionó.".into(),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::language::Language;

    #[test]
    fn both_languages_have_the_same_profiles() {
        let catalog = profiles();
        let english = catalog.get(Language::English);
        let spanish = catalog.get(Language::Spanish);
        assert_eq!(english.len(), spanish.len());
        for (en, es) in english.iter().zip(spanish) {
            assert_eq!(en.id, es.id);
            assert_ne!(en.name, es.name);
        }
    }
}
