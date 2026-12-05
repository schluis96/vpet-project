// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Contrato core → frontend. Todo lo que hace falta para pintar un frame,
//! sin lógica de juego: el frontend sólo lee [`RenderState`] y lo dibuja.

use crate::battle::BattleOutcome;
use crate::menu::{FeedOption, MenuItem, Sector, StatusPage};
use crate::species::{Species, Stage};
use crate::train::TrainSession;

/// Causa de muerte.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeathCause {
    /// Infección sin parchear demasiado tiempo.
    Fragmentation,
    /// Superó el tiempo máximo de su etapa.
    OldAge,
}

/// Pantalla activa (con el estado mínimo para dibujarla).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Vista principal con la criatura (en etapa Bit: barra de compilación).
    Main,
    Status {
        page: StatusPage,
    },
    Feed {
        option: FeedOption,
    },
    Train(TrainSession),
    BattleSelect {
        sector: Sector,
    },
    BattleResult {
        sector: Sector,
        outcome: BattleOutcome,
    },
    /// Detalle de las alertas activas (ver [`RenderState::ping`]).
    Ping,
    Dead(DeathCause),
}

/// Último suceso relevante, para animaciones/sonido. Cada vez que cambia,
/// [`RenderState::event_seq`] se incrementa (permite detectar repeticiones).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    None,
    /// Avance de la compilación inicial (etapa Bit).
    Compiling,
    Evolved {
        from: Species,
        to: Species,
    },
    Ate,
    Overclocked,
    /// Acción rechazada (dormido, infectado, lleno, sin energía, etapa Bit...).
    Refused,
    Cleaned,
    Patched,
    NothingToPatch,
    LightsOff,
    LightsOn,
    FellAsleep,
    WokeUp,
    TrainHit,
    TrainMiss,
    TrainSuccess,
    TrainFail,
    TrainAborted,
    BattleWon,
    BattleLost,
    Infected,
    Silenced,
    Died(DeathCause),
    Rebooted,
}

/// Bitflags de las causas de Ping.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct PingCauses(pub u8);

impl PingCauses {
    /// Energía a 0.
    pub const HUNGER: u8 = 1 << 0;
    /// Estabilidad a 0.
    pub const WEAK: u8 = 1 << 1;
    /// Hora de dormir con las luces encendidas.
    pub const SLEEP: u8 = 1 << 2;

    pub const fn contains(self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    pub const fn any(self) -> bool {
        self.0 != 0
    }
}

/// Snapshot ligero (Copy, sin punteros) de todo lo visible.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderState {
    pub screen: Screen,
    /// Icono resaltado del menú (None = ninguno).
    pub menu_cursor: Option<MenuItem>,

    pub species: Species,
    pub stage: Stage,
    /// Edad en días (1 día = 24 h reales desde el arranque de Bit0).
    pub age_days: u16,
    pub weight_mb: u16,
    /// 0..=4
    pub energy: u8,
    /// 0..=4
    pub stability: u8,
    /// Bloques de caché 0..=4.
    pub cache: u8,
    pub infected: bool,
    pub asleep: bool,
    pub lights_on: bool,

    /// Alertas activas.
    pub ping: PingCauses,
    /// `ping.any()` y no silenciado por el usuario.
    pub alert_sound: bool,

    pub battles: u32,
    pub wins: u32,
    /// 0..=100
    pub win_rate: u8,
    /// Entrenamientos exitosos en la etapa actual.
    pub stage_trainings: u16,
    /// care_mistakes en la etapa actual (oculto en UI normal; útil para depurar).
    pub stage_mistakes: u8,
    /// Progreso de la compilación inicial (solo etapa Bit).
    pub boot_progress: u8,
    pub boot_total: u8,

    /// Bitmask de especies descubiertas (bit = `Species::index`).
    pub discovered_species: u16,
    /// Número de vida actual (1 = primera).
    pub generation: u16,

    /// Reloj local para mostrar en pantalla.
    pub hour: u8,
    pub minute: u8,

    pub event: Event,
    pub event_seq: u16,
}

impl RenderState {
    /// Contexto de evolución de la criatura mostrada (para comparar con los
    /// requisitos del Códice sin duplicar reglas en el frontend).
    pub fn evo_context(&self) -> crate::evolution::EvoContext {
        crate::evolution::EvoContext {
            stage_mistakes: self.stage_mistakes,
            stage_trainings: self.stage_trainings,
            battles: self.battles,
            wins: self.wins,
        }
    }
}
