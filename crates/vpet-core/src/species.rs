// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Etapas, especies, atributos y parámetros por etapa.

use crate::config::{HOUR, MINUTE};

/// Las 6 etapas evolutivas, en orden.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Stage {
    Bit = 0,
    Spark = 1,
    Proto = 2,
    Core = 3,
    Alpha = 4,
    Apex = 5,
}

/// Parámetros de simulación de una etapa. Un intervalo `0` desactiva el efecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageParams {
    /// Cada cuánto baja 1 punto de Energía (despierto).
    pub energy_decay: u64,
    /// Cada cuánto baja 1 punto de Estabilidad (despierto).
    pub stability_decay: u64,
    /// Cada cuánto se genera 1 bloque de caché (despierto).
    pub cache_interval: u64,
    /// Hora local de ir a dormir (`None` = no duerme).
    pub bedtime: Option<u8>,
    /// Edad de etapa mínima a la que se evalúa la evolución.
    pub evolve_min: Option<u64>,
    /// Fin de la ventana de evolución: superada sin evolucionar, la etapa se bloquea.
    pub evolve_max: u64,
    /// `true`: el momento de evolución se sortea una vez en `evolve_min..evolve_max`
    /// (Spark). `false`: las condiciones se comprueban cada minuto despierto
    /// dentro de la ventana `evolve_min..=evolve_max` (Core, Alpha).
    pub evolve_random: bool,
    /// Edad de etapa a la que muere por vejez (`None` = nunca).
    pub max_dwell: Option<u64>,
}

impl Stage {
    pub const ALL: [Stage; 6] = [
        Stage::Bit,
        Stage::Spark,
        Stage::Proto,
        Stage::Core,
        Stage::Alpha,
        Stage::Apex,
    ];

    /// Número de nivel que ve el jugador (1..=6).
    pub const fn level(self) -> u8 {
        self as u8 + 1
    }

    /// Etapa de un nivel (1..=6).
    pub fn from_level(level: u8) -> Option<Stage> {
        Stage::ALL.get(level.checked_sub(1)? as usize).copied()
    }

    /// Título descriptivo del nivel (español), para Status/Códice.
    pub const fn title(self) -> &'static str {
        match self {
            Stage::Bit => "Semilla de datos",
            Stage::Spark => "Chispa",
            Stage::Proto => "Prototipo",
            Stage::Core => "Núcleo",
            Stage::Alpha => "Versión alfa",
            Stage::Apex => "Cumbre",
        }
    }

    /// Descripción breve del nivel.
    pub const fn description(self) -> &'static str {
        match self {
            Stage::Bit => {
                "Un bloque de datos sin compilar. Aún no es un bicho: solo un fallo latente."
            }
            Stage::Spark => {
                "El fallo cobra vida. Frágil y hambriento: necesita atención constante."
            }
            Stage::Proto => {
                "Primer prototipo estable. Su carácter depende de cómo se le cuidó al nacer."
            }
            Stage::Core => "Proceso consolidado. Empieza a combatir y a forjar su reputación.",
            Stage::Alpha => {
                "Casi definitivo. Solo los mejor cuidados y más curtidos llegan más lejos."
            }
            Stage::Apex => "La forma final del bicho. No evoluciona más.",
        }
    }

    /// Nombre oficial del nivel. Es el **único** nombre de nivel del juego:
    /// los frontends no deben inventar otros (p. ej. "Bebé 1", "Niño",
    /// "Adulto"); usan `name`, `level` y `title`.
    pub const fn name(self) -> &'static str {
        match self {
            Stage::Bit => "Bit",
            Stage::Spark => "Spark",
            Stage::Proto => "Proto",
            Stage::Core => "Core",
            Stage::Alpha => "Alpha",
            Stage::Apex => "Apex",
        }
    }

    /// Tabla de balance por etapa (ver GDD §5).
    pub const fn params(self) -> StageParams {
        match self {
            Stage::Bit => StageParams {
                energy_decay: 0,
                stability_decay: 0,
                cache_interval: 0,
                bedtime: None,
                evolve_min: Some(crate::config::BOOT_DURATION),
                evolve_max: crate::config::BOOT_DURATION,
                evolve_random: false,
                max_dwell: None,
            },
            Stage::Spark => StageParams {
                energy_decay: 5 * MINUTE,
                stability_decay: 6 * MINUTE,
                cache_interval: 15 * MINUTE,
                bedtime: Some(20),
                evolve_min: Some(HOUR),
                evolve_max: 2 * HOUR,
                evolve_random: true,
                max_dwell: None,
            },
            Stage::Proto => StageParams {
                energy_decay: 30 * MINUTE,
                stability_decay: 40 * MINUTE,
                cache_interval: 60 * MINUTE,
                bedtime: Some(21),
                evolve_min: Some(24 * HOUR),
                evolve_max: 24 * HOUR,
                evolve_random: false,
                max_dwell: None,
            },
            Stage::Core => StageParams {
                energy_decay: 45 * MINUTE,
                stability_decay: 60 * MINUTE,
                cache_interval: 90 * MINUTE,
                bedtime: Some(22),
                evolve_min: Some(36 * HOUR),
                evolve_max: 48 * HOUR,
                evolve_random: false,
                max_dwell: Some(96 * HOUR),
            },
            Stage::Alpha => StageParams {
                energy_decay: 60 * MINUTE,
                stability_decay: 75 * MINUTE,
                cache_interval: 120 * MINUTE,
                bedtime: Some(23),
                evolve_min: Some(48 * HOUR),
                evolve_max: 72 * HOUR,
                evolve_random: false,
                max_dwell: Some(96 * HOUR),
            },
            Stage::Apex => StageParams {
                energy_decay: 75 * MINUTE,
                stability_decay: 90 * MINUTE,
                cache_interval: 120 * MINUTE,
                bedtime: Some(23),
                evolve_min: None,
                evolve_max: 0,
                evolve_random: false,
                max_dwell: Some(120 * HOUR),
            },
        }
    }
}

/// Triángulo de tipos: Protocol > Glitch > Firewall > Protocol.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attribute {
    Protocol,
    Glitch,
    Firewall,
}

impl Attribute {
    /// `true` si `self` tiene ventaja sobre `other`.
    pub const fn beats(self, other: Attribute) -> bool {
        matches!(
            (self, other),
            (Attribute::Protocol, Attribute::Glitch)
                | (Attribute::Glitch, Attribute::Firewall)
                | (Attribute::Firewall, Attribute::Protocol)
        )
    }
}

/// Estadísticas base de combate de una especie.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseStats {
    pub hp: u16,
    pub atk: u16,
    pub spd: u16,
}

/// Las 14 entidades del árbol evolutivo. El discriminante es el índice del
/// bit en `discovered_species`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Species {
    Bit0 = 0,
    Glint = 1,
    Vex = 2,
    Mire = 3,
    Aegis = 4,
    Krait = 5,
    Bastion = 6,
    Wraith = 7,
    Null = 8,
    Sovereign = 9,
    Titan = 10,
    Zero = 11,
    Archon = 12,
    Singularity = 13,
}

impl Species {
    pub const COUNT: usize = 14;

    pub const ALL: [Species; Species::COUNT] = [
        Species::Bit0,
        Species::Glint,
        Species::Vex,
        Species::Mire,
        Species::Aegis,
        Species::Krait,
        Species::Bastion,
        Species::Wraith,
        Species::Null,
        Species::Sovereign,
        Species::Titan,
        Species::Zero,
        Species::Archon,
        Species::Singularity,
    ];

    /// Bitmask con todas las especies.
    pub const ALL_MASK: u16 = (1 << Species::COUNT) - 1;

    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Bit de esta especie dentro de `discovered_species`.
    pub const fn bit(self) -> u16 {
        1 << (self as u8)
    }

    pub fn from_index(i: u8) -> Option<Species> {
        Species::ALL.get(i as usize).copied()
    }

    pub const fn name(self) -> &'static str {
        match self {
            Species::Bit0 => "Bit0",
            Species::Glint => "Glint",
            Species::Vex => "Vex",
            Species::Mire => "Mire",
            Species::Aegis => "Aegis",
            Species::Krait => "Krait",
            Species::Bastion => "Bastion",
            Species::Wraith => "Wraith",
            Species::Null => "Null",
            Species::Sovereign => "Sovereign",
            Species::Titan => "Titan",
            Species::Zero => "Zero",
            Species::Archon => "Archon",
            Species::Singularity => "Singularity",
        }
    }

    /// Descripción breve para el Códice.
    pub const fn lore(self) -> &'static str {
        match self {
            Species::Bit0 => {
                "Un bloque de datos recién instanciado. Late a la espera de su primera compilación."
            }
            Species::Glint => "Chispa de proceso inestable. Brilla más cuanto mejor la atienden.",
            Species::Vex => "Protocolo joven y disciplinado. Responde bien a la rutina.",
            Species::Mire => "Fragmento de código con errores acumulados. Terco, pero resistente.",
            Species::Aegis => {
                "Cortafuegos ejemplar. Nace de un cuidado impecable y mucho entrenamiento."
            }
            Species::Krait => "Protocolo ágil y mordaz. Rápido en combate, algo descuidado.",
            Species::Bastion => {
                "Muralla de datos forjada a base de esfuerzo pese a un mal comienzo."
            }
            Species::Wraith => "Proceso fantasma que vaga entre fallos. Impredecible en combate.",
            Species::Null => {
                "Puntero a la nada. Surge del abandono, pero el combate puede redimirlo."
            }
            Species::Sovereign => {
                "Protocolo soberano. Dirige el tráfico de su sector con autoridad."
            }
            Species::Titan => "Coloso blindado. Su disciplina de entrenamiento es legendaria.",
            Species::Zero => "Glitch perfecto, nacido de victorias sin piedad.",
            Species::Archon => "Arquitecto supremo de la red. Pocas criaturas llegan tan lejos.",
            Species::Singularity => {
                "El punto donde el error se vuelve infinito. La forma definitiva del glitch."
            }
        }
    }

    pub const fn stage(self) -> Stage {
        match self {
            Species::Bit0 => Stage::Bit,
            Species::Glint => Stage::Spark,
            Species::Vex | Species::Mire => Stage::Proto,
            Species::Aegis
            | Species::Krait
            | Species::Bastion
            | Species::Wraith
            | Species::Null => Stage::Core,
            Species::Sovereign | Species::Titan | Species::Zero => Stage::Alpha,
            Species::Archon | Species::Singularity => Stage::Apex,
        }
    }

    pub const fn attribute(self) -> Attribute {
        match self {
            Species::Bit0
            | Species::Glint
            | Species::Vex
            | Species::Krait
            | Species::Sovereign
            | Species::Archon => Attribute::Protocol,
            Species::Mire
            | Species::Wraith
            | Species::Null
            | Species::Zero
            | Species::Singularity => Attribute::Glitch,
            Species::Aegis | Species::Bastion | Species::Titan => Attribute::Firewall,
        }
    }

    pub const fn base_stats(self) -> BaseStats {
        let (hp, atk, spd) = match self {
            Species::Bit0 => (2, 1, 1),
            Species::Glint => (4, 1, 2),
            Species::Vex => (10, 3, 4),
            Species::Mire => (12, 3, 2),
            Species::Aegis => (18, 5, 5),
            Species::Krait => (16, 6, 6),
            Species::Bastion => (22, 5, 3),
            Species::Wraith => (16, 6, 6),
            Species::Null => (14, 5, 5),
            Species::Sovereign => (26, 8, 7),
            Species::Titan => (30, 8, 5),
            Species::Zero => (24, 9, 8),
            Species::Archon => (34, 11, 9),
            Species::Singularity => (32, 12, 10),
        };
        BaseStats { hp, atk, spd }
    }

    /// Peso (MB) con el que aparece la especie al evolucionar.
    pub const fn base_weight(self) -> u16 {
        match self {
            Species::Bit0 => 1,
            Species::Glint => 5,
            Species::Vex => 10,
            Species::Mire => 12,
            Species::Aegis => 20,
            Species::Krait => 18,
            Species::Bastion => 25,
            Species::Wraith => 18,
            Species::Null => 15,
            Species::Sovereign => 30,
            Species::Titan => 40,
            Species::Zero => 25,
            Species::Archon => 40,
            Species::Singularity => 35,
        }
    }

    /// Peso mínimo al que se puede bajar entrenando/combatiendo.
    pub const fn min_weight(self) -> u16 {
        let half = self.base_weight() / 2;
        if half == 0 {
            1
        } else {
            half
        }
    }

    /// Especies de una etapa (los bots de cada sector salen de aquí).
    pub fn of_stage(stage: Stage) -> &'static [Species] {
        match stage {
            Stage::Bit => &[Species::Bit0],
            Stage::Spark => &[Species::Glint],
            Stage::Proto => &[Species::Vex, Species::Mire],
            Stage::Core => &[
                Species::Aegis,
                Species::Krait,
                Species::Bastion,
                Species::Wraith,
                Species::Null,
            ],
            Stage::Alpha => &[Species::Sovereign, Species::Titan, Species::Zero],
            Stage::Apex => &[Species::Archon, Species::Singularity],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fourteen_species_with_unique_bits() {
        let mut mask = 0u16;
        for s in Species::ALL {
            assert_eq!(mask & s.bit(), 0);
            mask |= s.bit();
            assert_eq!(Species::from_index(s.index()), Some(s));
        }
        assert_eq!(mask, Species::ALL_MASK);
        assert_eq!(Species::from_index(14), None);
    }

    #[test]
    fn stage_groups_cover_all_species() {
        let total: usize = Stage::ALL.iter().map(|s| Species::of_stage(*s).len()).sum();
        assert_eq!(total, Species::COUNT);
        for stage in Stage::ALL {
            for s in Species::of_stage(stage) {
                assert_eq!(s.stage(), stage);
            }
        }
    }

    #[test]
    fn levels_are_one_to_six_in_order() {
        for (i, st) in Stage::ALL.iter().enumerate() {
            assert_eq!(st.level() as usize, i + 1);
            assert_eq!(Stage::from_level(st.level()), Some(*st));
            assert!(!st.title().is_empty() && !st.description().is_empty());
        }
        assert_eq!(Stage::from_level(0), None);
        assert_eq!(Stage::from_level(7), None);
    }

    #[test]
    fn type_triangle() {
        use Attribute::*;
        assert!(Protocol.beats(Glitch));
        assert!(Glitch.beats(Firewall));
        assert!(Firewall.beats(Protocol));
        assert!(!Glitch.beats(Protocol));
        assert!(!Protocol.beats(Protocol));
    }
}
