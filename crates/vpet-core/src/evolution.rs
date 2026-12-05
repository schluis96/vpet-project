// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Reglas del árbol evolutivo (GDD §4) como **tabla de datos** ([`EDGES`]).
//!
//! La misma tabla sirve para evaluar la evolución y para que el Códice muestre
//! los requisitos: no pueden desincronizarse. Funciones puras: sin tiempo ni RNG.

use crate::config::{BATTLES_FOR_ALPHA, BATTLES_FOR_APEX, TRAINING_HIGH, TRAINING_MEDIUM};
use crate::species::Species;

/// Nivel de entrenamiento dentro de la etapa actual.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrainingLevel {
    /// 0 entrenamientos exitosos.
    None,
    /// 1..TRAINING_MEDIUM.
    Low,
    /// TRAINING_MEDIUM..TRAINING_HIGH.
    Medium,
    /// >= TRAINING_HIGH.
    High,
}

impl TrainingLevel {
    pub fn from_count(n: u16) -> TrainingLevel {
        if n >= TRAINING_HIGH {
            TrainingLevel::High
        } else if n >= TRAINING_MEDIUM {
            TrainingLevel::Medium
        } else if n > 0 {
            TrainingLevel::Low
        } else {
            TrainingLevel::None
        }
    }
}

/// Datos que deciden la evolución.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvoContext {
    /// care_mistakes acumulados en la etapa actual.
    pub stage_mistakes: u8,
    /// Entrenamientos exitosos en la etapa actual.
    pub stage_trainings: u16,
    /// Combates acumulados en toda la vida.
    pub battles: u32,
    /// Victorias acumuladas en toda la vida.
    pub wins: u32,
}

impl EvoContext {
    /// Porcentaje de victorias (0..=100), 0 sin combates.
    pub fn win_pct(&self) -> u32 {
        (self.wins as u64 * 100)
            .checked_div(self.battles as u64)
            .unwrap_or(0) as u32
    }

    pub fn training(&self) -> TrainingLevel {
        TrainingLevel::from_count(self.stage_trainings)
    }
}

/// Condiciones de una arista del árbol. Todas deben cumplirse.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Requirement {
    /// care_mistakes de etapa mínimos (inclusive).
    pub min_mistakes: u8,
    /// care_mistakes de etapa máximos (inclusive). `u8::MAX` = sin límite.
    pub max_mistakes: u8,
    pub min_training: TrainingLevel,
    pub max_training: TrainingLevel,
    /// Combates acumulados de por vida.
    pub min_battles: u32,
    /// % de victorias de por vida.
    pub min_win_pct: u8,
}

impl Requirement {
    /// Sin condiciones ("en cualquier otro caso").
    pub const ANY: Requirement = Requirement {
        min_mistakes: 0,
        max_mistakes: u8::MAX,
        min_training: TrainingLevel::None,
        max_training: TrainingLevel::High,
        min_battles: 0,
        min_win_pct: 0,
    };

    pub fn is_met(&self, ctx: &EvoContext) -> bool {
        let t = ctx.training();
        ctx.stage_mistakes >= self.min_mistakes
            && ctx.stage_mistakes <= self.max_mistakes
            && t >= self.min_training
            && t <= self.max_training
            && ctx.battles >= self.min_battles
            && ctx.win_pct() >= self.min_win_pct as u32
    }

    /// Desglose condición a condición (para mostrar "lo que falta").
    pub fn check(&self, ctx: &EvoContext) -> RequirementCheck {
        let t = ctx.training();
        RequirementCheck {
            mistakes: ctx.stage_mistakes >= self.min_mistakes
                && ctx.stage_mistakes <= self.max_mistakes,
            training: t >= self.min_training && t <= self.max_training,
            battles: ctx.battles >= self.min_battles,
            win_rate: ctx.win_pct() >= self.min_win_pct as u32,
        }
    }

    pub fn is_unconditional(&self) -> bool {
        *self == Requirement::ANY
    }
}

/// Resultado de [`Requirement::check`]: `true` = condición cumplida.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequirementCheck {
    pub mistakes: bool,
    pub training: bool,
    pub battles: bool,
    pub win_rate: bool,
}

impl RequirementCheck {
    pub fn all(&self) -> bool {
        self.mistakes && self.training && self.battles && self.win_rate
    }
}

/// Una arista del árbol: `from` evoluciona a `to` si se cumple `req`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvoEdge {
    pub from: Species,
    pub to: Species,
    pub req: Requirement,
}

const fn edge(from: Species, to: Species, req: Requirement) -> EvoEdge {
    EvoEdge { from, to, req }
}

const fn mistakes(min: u8, max: u8) -> Requirement {
    Requirement {
        min_mistakes: min,
        max_mistakes: max,
        ..Requirement::ANY
    }
}

const fn core_req(win: u8) -> Requirement {
    Requirement {
        min_battles: BATTLES_FOR_ALPHA,
        min_win_pct: win,
        ..Requirement::ANY
    }
}

const fn alpha_req(max_mistakes: u8) -> Requirement {
    Requirement {
        max_mistakes,
        min_battles: BATTLES_FOR_APEX,
        min_win_pct: 80,
        ..Requirement::ANY
    }
}

const NO_TRAINING: Requirement = Requirement {
    max_training: TrainingLevel::None,
    ..Requirement::ANY
};

const fn high_training(max_mistakes: u8) -> Requirement {
    Requirement {
        max_mistakes,
        min_training: TrainingLevel::High,
        ..Requirement::ANY
    }
}

/// Número de aristas del árbol.
pub const EDGE_COUNT: usize = 21;

/// El árbol completo. **El orden importa**: para cada especie se aplica la
/// primera arista (en orden) cuyos requisitos se cumplan.
pub const EDGES: [EvoEdge; EDGE_COUNT] = {
    use Species::*;
    [
        // Bit -> Spark (también al completar la compilación con B)
        edge(Bit0, Glint, Requirement::ANY),
        // Spark -> Proto
        edge(Glint, Vex, mistakes(0, 1)),
        edge(Glint, Mire, mistakes(2, u8::MAX)),
        // Proto -> Core (Null primero: descuido explícito)
        edge(Vex, Null, mistakes(4, u8::MAX)),
        edge(Vex, Null, NO_TRAINING),
        edge(Vex, Aegis, high_training(1)),
        edge(Vex, Krait, Requirement::ANY),
        edge(Mire, Null, mistakes(4, u8::MAX)),
        edge(Mire, Null, NO_TRAINING),
        edge(Mire, Bastion, high_training(2)),
        edge(Mire, Wraith, Requirement::ANY),
        // Core -> Alpha (todas requieren >= 15 combates)
        edge(
            Aegis,
            Sovereign,
            Requirement {
                max_mistakes: 2,
                ..core_req(60)
            },
        ),
        edge(
            Krait,
            Sovereign,
            Requirement {
                max_mistakes: 2,
                ..core_req(60)
            },
        ),
        edge(
            Bastion,
            Titan,
            Requirement {
                min_training: TrainingLevel::High,
                ..core_req(60)
            },
        ),
        edge(
            Wraith,
            Titan,
            Requirement {
                min_training: TrainingLevel::High,
                ..core_req(60)
            },
        ),
        edge(Wraith, Zero, core_req(70)),
        edge(Null, Zero, core_req(70)),
        // Alpha -> Apex (>= 30 combates, >= 80 %, <= 1 error)
        edge(Sovereign, Archon, alpha_req(1)),
        edge(Titan, Singularity, alpha_req(0)),
        edge(Titan, Archon, alpha_req(1)),
        edge(Zero, Singularity, alpha_req(1)),
    ]
};

/// Índices (en [`EDGES`]) de las aristas que salen de `from`, en orden.
pub fn edges_from(from: Species) -> impl Iterator<Item = usize> {
    (0..EDGE_COUNT).filter(move |&i| EDGES[i].from == from)
}

/// Índices de las aristas que llegan a `to`.
pub fn edges_to(to: Species) -> impl Iterator<Item = usize> {
    (0..EDGE_COUNT).filter(move |&i| EDGES[i].to == to)
}

/// Índice de la arista que se tomaría ahora desde `from`, si alguna.
pub fn evaluate_edge(from: Species, ctx: &EvoContext) -> Option<usize> {
    edges_from(from).find(|&i| EDGES[i].req.is_met(ctx))
}

/// Especie a la que evoluciona `from` si se cumplen las condiciones ahora.
///
/// Spark y Proto siempre devuelven `Some` (tienen rama por defecto);
/// Core y Alpha pueden devolver `None` (la criatura se queda en su etapa).
pub fn evaluate(from: Species, ctx: &EvoContext) -> Option<Species> {
    evaluate_edge(from, ctx).map(|i| EDGES[i].to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    fn ctx(m: u8, t: u16, battles: u32, wins: u32) -> EvoContext {
        EvoContext {
            stage_mistakes: m,
            stage_trainings: t,
            battles,
            wins,
        }
    }

    #[test]
    fn training_levels() {
        assert_eq!(TrainingLevel::from_count(0), TrainingLevel::None);
        assert_eq!(TrainingLevel::from_count(1), TrainingLevel::Low);
        assert_eq!(
            TrainingLevel::from_count(TRAINING_MEDIUM),
            TrainingLevel::Medium
        );
        assert_eq!(
            TrainingLevel::from_count(TRAINING_HIGH),
            TrainingLevel::High
        );
    }

    #[test]
    fn spark_branches() {
        assert_eq!(evaluate(Bit0, &ctx(9, 0, 0, 0)), Some(Glint));
        assert_eq!(evaluate(Glint, &ctx(0, 0, 0, 0)), Some(Vex));
        assert_eq!(evaluate(Glint, &ctx(1, 0, 0, 0)), Some(Vex));
        assert_eq!(evaluate(Glint, &ctx(2, 0, 0, 0)), Some(Mire));
    }

    #[test]
    fn proto_branches() {
        let high = TRAINING_HIGH;
        let med = TRAINING_MEDIUM;
        assert_eq!(evaluate(Vex, &ctx(1, high, 0, 0)), Some(Aegis));
        assert_eq!(evaluate(Vex, &ctx(2, med, 0, 0)), Some(Krait));
        assert_eq!(evaluate(Vex, &ctx(2, high, 0, 0)), Some(Krait));
        assert_eq!(evaluate(Vex, &ctx(4, high, 0, 0)), Some(Null));
        assert_eq!(evaluate(Vex, &ctx(0, 0, 0, 0)), Some(Null));

        assert_eq!(evaluate(Mire, &ctx(2, high, 0, 0)), Some(Bastion));
        assert_eq!(evaluate(Mire, &ctx(3, med, 0, 0)), Some(Wraith));
        assert_eq!(evaluate(Mire, &ctx(3, high, 0, 0)), Some(Wraith));
        assert_eq!(evaluate(Mire, &ctx(5, high, 0, 0)), Some(Null));
        assert_eq!(evaluate(Mire, &ctx(0, 0, 0, 0)), Some(Null));
    }

    #[test]
    fn core_branches_need_fifteen_battles() {
        let high = TRAINING_HIGH;
        assert_eq!(evaluate(Aegis, &ctx(0, 0, 14, 14)), None);
        assert_eq!(evaluate(Aegis, &ctx(2, 0, 15, 9)), Some(Sovereign));
        assert_eq!(evaluate(Krait, &ctx(3, 0, 15, 15)), None);
        assert_eq!(evaluate(Krait, &ctx(0, 0, 15, 8)), None);
        assert_eq!(evaluate(Bastion, &ctx(9, high, 20, 12)), Some(Titan));
        assert_eq!(evaluate(Bastion, &ctx(0, high - 1, 20, 20)), None);
        assert_eq!(evaluate(Wraith, &ctx(0, high, 20, 20)), Some(Titan));
        assert_eq!(evaluate(Wraith, &ctx(0, 0, 20, 14)), Some(Zero));
        assert_eq!(evaluate(Wraith, &ctx(0, 0, 20, 13)), None);
        assert_eq!(evaluate(Null, &ctx(9, 0, 20, 14)), Some(Zero));
        assert_eq!(evaluate(Null, &ctx(0, 0, 20, 13)), None);
    }

    #[test]
    fn check_matches_is_met() {
        let req = EDGES[11].req; // Aegis -> Sovereign
        let c = ctx(3, 0, 15, 9);
        let chk = req.check(&c);
        assert!(!chk.mistakes && chk.training && chk.battles && chk.win_rate);
        assert_eq!(chk.all(), req.is_met(&c));
        assert!(req.check(&ctx(0, 0, 15, 9)).all());
    }

    #[test]
    fn table_is_well_formed() {
        for (i, e) in EDGES.iter().enumerate() {
            // Cada arista sube exactamente una etapa.
            assert_eq!(e.to.stage() as u8, e.from.stage() as u8 + 1, "arista {i}");
        }
        // Toda especie salvo Bit0 es alcanzable; Apex no tiene salidas.
        for s in Species::ALL {
            assert_eq!(edges_to(s).next().is_some(), s != Bit0, "{s:?}");
            let terminal = s.stage() == crate::species::Stage::Apex;
            assert_eq!(edges_from(s).next().is_none(), terminal, "{s:?}");
        }
        // Spark y Proto siempre tienen una rama por defecto.
        for s in [Glint, Vex, Mire] {
            let last = edges_from(s).last().unwrap();
            assert!(
                EDGES[last].req.is_unconditional() || s == Glint,
                "{s:?} sin fallback"
            );
        }
    }

    #[test]
    fn alpha_branches() {
        assert_eq!(evaluate(Sovereign, &ctx(1, 0, 30, 24)), Some(Archon));
        assert_eq!(evaluate(Sovereign, &ctx(2, 0, 30, 30)), None);
        assert_eq!(evaluate(Sovereign, &ctx(0, 0, 29, 29)), None);
        assert_eq!(evaluate(Sovereign, &ctx(0, 0, 30, 23)), None);
        assert_eq!(evaluate(Titan, &ctx(1, 0, 30, 30)), Some(Archon));
        assert_eq!(evaluate(Titan, &ctx(0, 0, 30, 30)), Some(Singularity));
        assert_eq!(evaluate(Zero, &ctx(1, 0, 40, 32)), Some(Singularity));
        assert_eq!(evaluate(Archon, &ctx(0, 0, 99, 99)), None);
        assert_eq!(evaluate(Singularity, &ctx(0, 0, 99, 99)), None);
    }
}
