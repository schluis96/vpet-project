// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Modo debug (feature `debug`): manipulación directa del estado para
//! probar ramas, pantallas y balance sin esperar horas reales.
//!
//! No se compila en builds normales. Los frontends lo exponen como panel de
//! desarrollo (PWA) o por consola serie (ESP32). Sigue siendo `no_std` y
//! determinista: los comandos son entradas más, igual que `press`.

use super::{Game, Pet, PingTimer};
use crate::codex::Codex;
use crate::config::{MAX_GAUGE, MAX_WEIGHT};
use crate::evolution;
use crate::render::{DeathCause, Screen};
use crate::rng::Rng;
use crate::species::Species;

/// Comandos de depuración. Todos son instantáneos (no avanzan el tiempo:
/// para eso, pasa un `now` mayor a [`Game::tick`]).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugCommand {
    /// Salta a cualquier especie (= rama) como si acabara de evolucionar:
    /// reinicia edad de etapa, errores y entrenamientos de etapa, peso base y
    /// la marca como descubierta. Revive si estaba muerta.
    /// `Bit0` reinicia la criatura (sin sumar generación).
    SetSpecies(Species),
    /// Evalúa ya las reglas de evolución ignorando el tiempo. Si no se
    /// cumplen las condiciones, no hace nada (ver [`DebugInfo::next_evolution`]).
    EvolveNow,
    /// Fija la edad dentro de la etapa (segundos). Útil para llegar al borde
    /// de una ventana de evolución o de vejez y avanzar con `tick`.
    SetStageAge(u64),
    /// Fija la edad total (segundos desde el arranque de Bit0).
    SetAge(u64),
    /// 0..=4 (se recorta).
    SetEnergy(u8),
    /// 0..=4 (se recorta).
    SetStability(u8),
    /// 0..=4 (se recorta). No infecta por sí solo; usa `SetInfected`.
    SetCache(u8),
    SetWeight(u16),
    /// Infecta (con el contador de fragmentación desde ahora) o cura.
    SetInfected(bool),
    /// care_mistakes de la etapa actual.
    SetMistakes(u8),
    /// Entrenamientos exitosos de la etapa actual.
    SetTrainings(u16),
    /// Récord de combates acumulado (`wins` se recorta a `battles`).
    SetRecord {
        battles: u32,
        wins: u32,
    },
    /// Enciende/apaga las luces.
    SetLights(bool),
    /// Reabre una ventana de evolución expirada.
    UnlockEvolution,
    /// Borra los temporizadores de Ping (los errores pendientes se pierden).
    ClearPings,
    /// Mata a la criatura con la causa indicada.
    Kill(DeathCause),
    /// Reinicio completo a Bit0 (suma generación, conserva descubiertas).
    Reboot,
    /// Sobrescribe el bitmask de especies descubiertas (Bit0 siempre queda).
    SetDiscovered(u16),
    /// Vacía el Códice (deja Bit0 y la especie actual).
    ResetCodex,
    /// Re-siembra el generador aleatorio.
    Reseed(u64),
}

/// Estado interno no visible en [`crate::RenderState`].
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DebugInfo {
    pub now: u64,
    pub age_secs: u64,
    pub stage_age_secs: u64,
    /// Edad de etapa a partir de la cual se evalúa la evolución.
    pub evolve_at: u64,
    /// Fin de la ventana de evolución de la etapa.
    pub evolve_max: u64,
    pub evolution_locked: bool,
    /// Lo que daría la evolución si se evaluara ahora (ignorando el tiempo).
    pub next_evolution: Option<Species>,
    pub stage_mistakes: u8,
    pub total_mistakes: u16,
    pub stage_trainings: u16,
    pub total_trainings: u16,
    /// Segundos infectado (None si sana).
    pub infected_for: Option<u64>,
    /// Segundos que lleva activa cada causa de Ping [hambre, debilidad, sueño].
    pub ping_for: [Option<u64>; 3],
}

impl Game {
    /// Aplica un comando de depuración.
    pub fn debug(&mut self, cmd: DebugCommand) {
        let now = self.now;
        let p = &mut self.pet;
        match cmd {
            DebugCommand::SetSpecies(Species::Bit0) => {
                self.pet = Pet::new_bit0(now);
                self.screen = Screen::Main;
                self.menu_cursor = None;
                self.codex.record_obtained(Species::Bit0, self.generation);
            }
            DebugCommand::SetSpecies(s) => {
                if self.is_dead() {
                    self.screen = Screen::Main;
                }
                self.evolve_to(s, None);
            }
            DebugCommand::EvolveNow => {
                let pet = &self.pet;
                if !self.is_dead() {
                    if let Some(e) = evolution::evaluate_edge(pet.species, &pet.evo_context()) {
                        self.evolve_to(evolution::EDGES[e].to, Some(e));
                    }
                }
            }
            DebugCommand::SetStageAge(secs) => {
                p.stage_started_at = now.saturating_sub(secs);
                p.born_at = p.born_at.min(p.stage_started_at);
            }
            DebugCommand::SetAge(secs) => {
                p.born_at = now.saturating_sub(secs).min(p.stage_started_at);
            }
            DebugCommand::SetEnergy(v) => p.energy = v.min(MAX_GAUGE),
            DebugCommand::SetStability(v) => p.stability = v.min(MAX_GAUGE),
            DebugCommand::SetCache(v) => p.cache = v.min(MAX_GAUGE),
            DebugCommand::SetWeight(v) => p.weight = v.clamp(1, MAX_WEIGHT),
            DebugCommand::SetInfected(on) => {
                if on && !p.infected {
                    p.infected_since = now;
                }
                p.infected = on;
            }
            DebugCommand::SetMistakes(v) => p.stage_mistakes = v,
            DebugCommand::SetTrainings(v) => p.stage_trainings = v,
            DebugCommand::SetRecord { battles, wins } => {
                p.battles = battles;
                p.wins = wins.min(battles);
            }
            DebugCommand::SetLights(on) => p.lights_on = on,
            DebugCommand::UnlockEvolution => p.evolution_locked = false,
            DebugCommand::ClearPings => p.pings = [PingTimer::default(); 3],
            DebugCommand::Kill(cause) => {
                if !self.is_dead() {
                    self.die(cause);
                }
            }
            DebugCommand::Reboot => self.reboot(),
            DebugCommand::SetDiscovered(mask) => {
                self.codex.discovered = (mask & Species::ALL_MASK) | Species::Bit0.bit();
            }
            DebugCommand::ResetCodex => {
                self.codex = Codex::new();
                self.codex.record_obtained(Species::Bit0, self.generation);
                let current = self.pet.species;
                self.codex.record_obtained(current, self.generation);
            }
            DebugCommand::Reseed(seed) => self.rng = Rng::new(seed),
        }
        if !matches!(cmd, DebugCommand::ClearPings) {
            self.update_pings();
        }
    }

    /// Snapshot del estado interno para paneles de depuración.
    pub fn debug_info(&self) -> DebugInfo {
        let p = &self.pet;
        let ping_for = core::array::from_fn(|i| p.pings[i].since.map(|s| self.now - s));
        DebugInfo {
            now: self.now,
            age_secs: self.now - p.born_at,
            stage_age_secs: self.now - p.stage_started_at,
            evolve_at: p.evolve_at,
            evolve_max: p.species.stage().params().evolve_max,
            evolution_locked: p.evolution_locked,
            next_evolution: evolution::evaluate(p.species, &p.evo_context()),
            stage_mistakes: p.stage_mistakes,
            total_mistakes: p.total_mistakes,
            stage_trainings: p.stage_trainings,
            total_trainings: p.total_trainings,
            infected_for: p.infected.then(|| self.now - p.infected_since),
            ping_for,
        }
    }
}
