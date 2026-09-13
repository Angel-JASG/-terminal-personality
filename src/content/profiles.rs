#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
}

pub fn profiles(spanish: bool) -> Vec<ProfileDefinition> {
    let copy = |english, spanish_text| if spanish { spanish_text } else { english };
    vec![
        ProfileDefinition { id: "terminal-purist".into(), name: copy("The Terminal Purist", "El Purista de la Terminal").into(), description: copy("Your setup is a personal operating system. The mouse is an emergency device.", "Tu setup es un sistema operativo personal. El mouse es un dispositivo de emergencia.").into() },
        ProfileDefinition { id: "rust-architect".into(), name: copy("The Rust Architect", "El Arquitecto de Rust").into(), description: copy("You see a tiny helper and immediately consider its lifetime, interface, and escape route.", "Ves un helper pequeño e inmediatamente consideras su lifetime, interfaz y ruta de escape.").into() },
        ProfileDefinition { id: "log-detective".into(), name: copy("The Log Detective", "El Detective de Logs").into(), description: copy("Every incident is a mystery; every timestamp is a witness with something to hide.", "Cada incidente es un misterio; cada timestamp es un testigo con algo que ocultar.").into() },
        ProfileDefinition { id: "stack-shaman".into(), name: copy("The Stack Shaman", "El Chamán de Stack Overflow").into(), description: copy("You turn fragments of collective wisdom into working software, then verify the spell.", "Conviertes fragmentos de sabiduría colectiva en software funcional y luego verificas el hechizo.").into() },
        ProfileDefinition { id: "pragmatic-shipper".into(), name: copy("The Pragmatic Shipper", "El Shipper Pragmático").into(), description: copy("You respect elegance, but you know a customer cannot use a perfect branch that never merged.", "Respetas la elegancia, pero sabes que un cliente no puede usar una rama perfecta que nunca se fusionó.").into() },
    ]
}
