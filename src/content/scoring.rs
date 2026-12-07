use crate::content::{language::Language, localized::Localized};

pub struct DimensionDef {
    pub id: &'static str,
    pub label: Localized<&'static str>,
}

pub const DIMENSIONS: [DimensionDef; 5] = [
    DimensionDef {
        id: "craft",
        label: Localized {
            en: "Craft",
            es: "Criterio",
        },
    },
    DimensionDef {
        id: "momentum",
        label: Localized {
            en: "Momentum",
            es: "Impulso",
        },
    },
    DimensionDef {
        id: "forensics",
        label: Localized {
            en: "Forensics",
            es: "Forense",
        },
    },
    DimensionDef {
        id: "ritual",
        label: Localized {
            en: "Ritual",
            es: "Ritual",
        },
    },
    DimensionDef {
        id: "collaboration",
        label: Localized {
            en: "Collaboration",
            es: "Equipo",
        },
    },
];

pub fn dimension_label(language: Language, dimension: &str) -> &'static str {
    DIMENSIONS
        .iter()
        .find(|def| def.id == dimension)
        .map(|def| *def.label.get(language))
        .unwrap_or("Collaboration")
}

pub struct ArchetypeRule {
    pub id: &'static str,
    pub dimension: &'static str,
    pub min_score: i32,
}

pub const ARCHETYPE_RULES: [ArchetypeRule; 4] = [
    ArchetypeRule {
        id: "log-detective",
        dimension: "forensics",
        min_score: 8,
    },
    ArchetypeRule {
        id: "terminal-purist",
        dimension: "ritual",
        min_score: 8,
    },
    ArchetypeRule {
        id: "rust-architect",
        dimension: "craft",
        min_score: 9,
    },
    ArchetypeRule {
        id: "pragmatic-shipper",
        dimension: "momentum",
        min_score: 9,
    },
];

pub const DEFAULT_ARCHETYPE: &str = "stack-shaman";

/// Código corto y estable por arquetipo; no depende del idioma.
pub fn archetype_code(id: &str) -> &'static str {
    match id {
        "terminal-purist" => "PUR",
        "rust-architect" => "ARC",
        "log-detective" => "LOG",
        "pragmatic-shipper" => "SHP",
        _ => "SHA",
    }
}

pub const NORMALIZATION_DIVISOR: i32 = 16;
pub const SCORE_MIN: i32 = 8;
pub const SCORE_MAX: i32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsightLevel {
    Low,
    Medium,
    High,
}

pub struct DimensionInsight {
    pub dimension: &'static str,
    pub level: InsightLevel,
    pub text: Localized<&'static str>,
}

pub const INSIGHTS: [DimensionInsight; 15] = [
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::Low,
        text: Localized {
            en: "Ship a tiny, test-covered refactor this week. Craft is trained in short reps.",
            es: "Entrega un refactor pequeño y cubierto por tests esta semana. El criterio se entrena en repeticiones cortas.",
        },
    },
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::Medium,
        text: Localized {
            en: "Book a weekly refactor slot and review PRs for accidental complexity.",
            es: "Reserva una ranura semanal de refactor y revisa PRs buscando complejidad accidental.",
        },
    },
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::High,
        text: Localized {
            en: "Put your craft instincts to work: lead a pairing session on design reviews.",
            es: "Pon tu instinto de criterio a trabajar: lidera una sesión de pairing de diseño.",
        },
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::Low,
        text: Localized {
            en: "Ship one small task end to end this week. Momentum comes from closed loops.",
            es: "Entrega una tarea pequeña de principio a fin esta semana. El impulso nace de bucles cerrados.",
        },
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::Medium,
        text: Localized {
            en: "Break larger work into shippable slices with visible progress.",
            es: "Descompón el trabajo grande en porciones entregables con progreso visible.",
        },
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::High,
        text: Localized {
            en: "Protect your momentum: shield the team from scope creep and defend focus.",
            es: "Protege tu impulso: defiende al equipo del scope creep y protege el enfoque.",
        },
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::Low,
        text: Localized {
            en: "Practice structured investigation: reproduce, isolate, then fix. Write a short postmortem after the next incident.",
            es: "Practica investigación estructurada: reproduce, aísla y arregla. Escribe un postmortem breve tras el próximo incidente.",
        },
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::Medium,
        text: Localized {
            en: "Instrument first: add logs and metrics that turn guesswork into evidence.",
            es: "Instrumenta primero: agrega logs y métricas que conviertan conjeturas en evidencia.",
        },
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::High,
        text: Localized {
            en: "Share your detective skills: write a debugging playbook the team can use.",
            es: "Comparte tus dotes de detective: escribe un playbook de debugging usable por el equipo.",
        },
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::Low,
        text: Localized {
            en: "Codify one habit: keep your setup in dotfiles and document how it fits together.",
            es: "Codifica un hábito: guarda tu configuración en dotfiles y documenta cómo encaja.",
        },
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::Medium,
        text: Localized {
            en: "Audit your toolchain: drop automation that costs more than it saves.",
            es: "Audita tu toolchain: elimina automatización que cuesta más de lo que ahorra.",
        },
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::High,
        text: Localized {
            en: "Balance ritual with restraint: share setup that genuinely helps, not gold-plated config.",
            es: "Equilibra el ritual con la contención: comparte setup que ayude de verdad, no config sobredimensionada.",
        },
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::Low,
        text: Localized {
            en: "Leave one helpful review or doc improvement this week to grow the shared surface.",
            es: "Deja una review útil o una mejora de docs esta semana para crecer la superficie compartida.",
        },
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::Medium,
        text: Localized {
            en: "Drive decisions with the team: ask questions before naming solutions.",
            es: "Impulsa decisiones con el equipo: pregunta antes de nombrar soluciones.",
        },
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::High,
        text: Localized {
            en: "Turn collaboration into leverage: set up a feedback loop and a knowledge-sharing rhythm.",
            es: "Convierte la colaboración en ventaja: crea un bucle de feedback y un ritmo de compartición de conocimiento.",
        },
    },
];

fn insight_level(value: u8) -> InsightLevel {
    match value {
        34..=66 => InsightLevel::Medium,
        67..=100 => InsightLevel::High,
        _ => InsightLevel::Low,
    }
}

pub fn insight_for(dimension: &str, value: u8, language: Language) -> Option<&'static str> {
    let level = insight_level(value);
    INSIGHTS
        .iter()
        .find(|insight| insight.dimension == dimension && insight.level == level)
        .map(|insight| *insight.text.get(language))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dimension_has_an_insight_for_every_level() {
        for dimension in DIMENSIONS {
            for level in [InsightLevel::Low, InsightLevel::Medium, InsightLevel::High] {
                let found = INSIGHTS
                    .iter()
                    .any(|insight| insight.dimension == dimension.id && insight.level == level);
                assert!(found, "missing insight for {} @ {:?}", dimension.id, level);
            }
        }
    }

    #[test]
    fn every_archetype_has_a_distinct_code() {
        let ids = [
            "terminal-purist",
            "rust-architect",
            "log-detective",
            "stack-shaman",
            "pragmatic-shipper",
        ];
        let mut codes = std::collections::BTreeSet::new();
        for id in ids {
            assert!(codes.insert(archetype_code(id)), "duplicate code for {id}");
        }
        assert_eq!(archetype_code("unknown"), "SHA");
    }

    #[test]
    fn insight_for_maps_value_buckets_to_levels() {
        let en = Language::English;
        assert!(insight_for("craft", 8, en).is_some());
        assert!(insight_for("craft", 50, en).is_some());
        assert!(insight_for("craft", 100, en).is_some());
        assert!(insight_for("nonexistent", 50, en).is_none());
    }
}
