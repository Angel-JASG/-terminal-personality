use crate::content::language::Language;

pub struct DimensionDef {
    pub id: &'static str,
    pub english_label: &'static str,
    pub spanish_label: &'static str,
}

pub const DIMENSIONS: [DimensionDef; 5] = [
    DimensionDef {
        id: "craft",
        english_label: "Craft",
        spanish_label: "Criterio",
    },
    DimensionDef {
        id: "momentum",
        english_label: "Momentum",
        spanish_label: "Impulso",
    },
    DimensionDef {
        id: "forensics",
        english_label: "Forensics",
        spanish_label: "Forense",
    },
    DimensionDef {
        id: "ritual",
        english_label: "Ritual",
        spanish_label: "Ritual",
    },
    DimensionDef {
        id: "collaboration",
        english_label: "Collaboration",
        spanish_label: "Equipo",
    },
];

pub fn dimension_label(language: Language, dimension: &str) -> &'static str {
    DIMENSIONS
        .iter()
        .find(|def| def.id == dimension)
        .map(|def| match language {
            Language::Spanish => def.spanish_label,
            Language::English => def.english_label,
        })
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
    pub english: &'static str,
    pub spanish: &'static str,
}

pub const INSIGHTS: [DimensionInsight; 15] = [
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::Low,
        english: "Ship a tiny, test-covered refactor this week. Craft is trained in short reps.",
        spanish: "Entrega un refactor pequeño y cubierto por tests esta semana. El criterio se entrena en repeticiones cortas.",
    },
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::Medium,
        english: "Book a weekly refactor slot and review PRs for accidental complexity.",
        spanish: "Reserva una ranura semanal de refactor y revisa PRs buscando complejidad accidental.",
    },
    DimensionInsight {
        dimension: "craft",
        level: InsightLevel::High,
        english: "Put your craft instincts to work: lead a pairing session on design reviews.",
        spanish: "Pon tu instinto de criterio a trabajar: lidera una sesión de pairing de diseño.",
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::Low,
        english: "Ship one small task end to end this week. Momentum comes from closed loops.",
        spanish: "Entrega una tarea pequeña de principio a fin esta semana. El impulso nace de bucles cerrados.",
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::Medium,
        english: "Break larger work into shippable slices with visible progress.",
        spanish: "Descompón el trabajo grande en porciones entregables con progreso visible.",
    },
    DimensionInsight {
        dimension: "momentum",
        level: InsightLevel::High,
        english: "Protect your momentum: shield the team from scope creep and defend focus.",
        spanish: "Protege tu impulso: defiende al equipo del scope creep y protege el enfoque.",
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::Low,
        english: "Practice structured investigation: reproduce, isolate, then fix. Write a short postmortem after the next incident.",
        spanish: "Practica investigación estructurada: reproduce, aísla y arregla. Escribe un postmortem breve tras el próximo incidente.",
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::Medium,
        english: "Instrument first: add logs and metrics that turn guesswork into evidence.",
        spanish: "Instrumenta primero: agrega logs y métricas que conviertan conjeturas en evidencia.",
    },
    DimensionInsight {
        dimension: "forensics",
        level: InsightLevel::High,
        english: "Share your detective skills: write a debugging playbook the team can use.",
        spanish: "Comparte tus dotes de detective: escribe un playbook de debugging usable por el equipo.",
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::Low,
        english: "Codify one habit: keep your setup in dotfiles and document how it fits together.",
        spanish: "Codifica un hábito: guarda tu configuración en dotfiles y documenta cómo encaja.",
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::Medium,
        english: "Audit your toolchain: drop automation that costs more than it saves.",
        spanish: "Audita tu toolchain: elimina automatización que cuesta más de lo que ahorra.",
    },
    DimensionInsight {
        dimension: "ritual",
        level: InsightLevel::High,
        english: "Balance ritual with restraint: share setup that genuinely helps, not gold-plated config.",
        spanish: "Equilibra el ritual con la contención: comparte setup que ayude de verdad, no config sobredimensionada.",
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::Low,
        english: "Leave one helpful review or doc improvement this week to grow the shared surface.",
        spanish: "Deja una review útil o una mejora de docs esta semana para crecer la superficie compartida.",
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::Medium,
        english: "Drive decisions with the team: ask questions before naming solutions.",
        spanish: "Impulsa decisiones con el equipo: pregunta antes de nombrar soluciones.",
    },
    DimensionInsight {
        dimension: "collaboration",
        level: InsightLevel::High,
        english: "Turn collaboration into leverage: set up a feedback loop and a knowledge-sharing rhythm.",
        spanish: "Convierte la colaboración en ventaja: crea un bucle de feedback y un ritmo de compartición de conocimiento.",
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
        .map(|insight| match language {
            Language::Spanish => insight.spanish,
            Language::English => insight.english,
        })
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
