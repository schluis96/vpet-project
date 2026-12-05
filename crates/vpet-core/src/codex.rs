// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Códice ("DataDex"): registro persistente de especies obtenidas y rutas
//! recorridas, que sobrevive a la muerte y al reinicio.
//!
//! Reglas de visibilidad (estilo Digimon World):
//! - **Descubierta**: se ha obtenido al menos una vez. Se ve todo.
//! - **Entrevista**: no obtenida, pero alguna especie que evoluciona a ella sí.
//!   Se muestra como silueta "???" en el árbol (el árbol crece al jugar).
//! - **Desconocida**: ni ella ni sus predecesoras. No se muestra.
//!
//! Los requisitos de una arista se revelan cuando su destino está descubierto.

use crate::evolution::{edges_to, EDGES, EDGE_COUNT};
use crate::species::Species;

/// Datos registrados de una especie.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CodexEntry {
    /// Veces que se ha obtenido (eclosión, evolución o debug).
    pub times_obtained: u16,
    /// Generación (vida) en la que se obtuvo por primera vez (0 = nunca).
    pub first_generation: u16,
    /// Combates librados siendo esta especie (todas las vidas).
    pub battles: u32,
    /// Victorias siendo esta especie (todas las vidas).
    pub wins: u32,
}

/// Visibilidad de un nodo del árbol.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeState {
    Discovered,
    Glimpsed,
    Unknown,
}

/// Registro completo del Códice.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Codex {
    /// Bitmask de especies descubiertas (bit = `Species::index`).
    pub discovered: u16,
    /// Bitmask de aristas recorridas evolucionando de verdad (bit = índice en `EDGES`).
    pub known_edges: u32,
    pub entries: [CodexEntry; Species::COUNT],
}

impl Default for Codex {
    fn default() -> Self {
        Codex::new()
    }
}

impl Codex {
    pub const fn new() -> Codex {
        Codex {
            discovered: 0,
            known_edges: 0,
            entries: [CodexEntry {
                times_obtained: 0,
                first_generation: 0,
                battles: 0,
                wins: 0,
            }; Species::COUNT],
        }
    }

    pub fn is_discovered(&self, s: Species) -> bool {
        self.discovered & s.bit() != 0
    }

    pub fn discovered_count(&self) -> u32 {
        self.discovered.count_ones()
    }

    pub fn entry(&self, s: Species) -> &CodexEntry {
        &self.entries[s.index() as usize]
    }

    pub fn node_state(&self, s: Species) -> NodeState {
        if self.is_discovered(s) {
            NodeState::Discovered
        } else if edges_to(s).any(|i| self.is_discovered(EDGES[i].from)) {
            NodeState::Glimpsed
        } else {
            NodeState::Unknown
        }
    }

    /// `true` si se ha recorrido la arista `edge` evolucionando.
    pub fn edge_known(&self, edge: usize) -> bool {
        edge < EDGE_COUNT && self.known_edges & (1 << edge) != 0
    }

    /// `true` si el Códice muestra los requisitos de la arista `edge`
    /// (su destino está descubierto).
    pub fn requirements_visible(&self, edge: usize) -> bool {
        edge < EDGE_COUNT && self.is_discovered(EDGES[edge].to)
    }

    /// `true` si la arista se dibuja en el árbol (su origen está descubierto).
    pub fn edge_visible(&self, edge: usize) -> bool {
        edge < EDGE_COUNT && self.is_discovered(EDGES[edge].from)
    }

    pub(crate) fn record_obtained(&mut self, s: Species, generation: u16) {
        self.discovered |= s.bit();
        let e = &mut self.entries[s.index() as usize];
        e.times_obtained = e.times_obtained.saturating_add(1);
        if e.first_generation == 0 {
            e.first_generation = generation;
        }
    }

    pub(crate) fn record_edge(&mut self, edge: usize) {
        if edge < EDGE_COUNT {
            self.known_edges |= 1 << edge;
        }
    }

    pub(crate) fn record_battle(&mut self, s: Species, won: bool) {
        let e = &mut self.entries[s.index() as usize];
        e.battles = e.battles.saturating_add(1);
        if won {
            e.wins = e.wins.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    #[test]
    fn visibility_grows_with_discoveries() {
        let mut c = Codex::new();
        assert_eq!(c.node_state(Bit0), NodeState::Unknown);
        c.record_obtained(Bit0, 1);
        assert_eq!(c.node_state(Bit0), NodeState::Discovered);
        assert_eq!(c.node_state(Glint), NodeState::Glimpsed);
        assert_eq!(c.node_state(Vex), NodeState::Unknown);

        c.record_obtained(Glint, 1);
        c.record_obtained(Glint, 2);
        assert_eq!(c.node_state(Vex), NodeState::Glimpsed);
        assert_eq!(c.node_state(Mire), NodeState::Glimpsed);
        assert_eq!(c.entry(Glint).times_obtained, 2);
        assert_eq!(c.entry(Glint).first_generation, 1);
        assert_eq!(c.discovered_count(), 2);

        // Requisitos visibles solo con destino descubierto.
        assert!(c.requirements_visible(0));
        assert!(!c.requirements_visible(1));
        assert!(c.edge_visible(1));
        assert!(!c.edge_visible(3));
        assert!(!c.requirements_visible(99));
    }

    #[test]
    fn records_edges_and_battles() {
        let mut c = Codex::new();
        c.record_edge(5);
        c.record_edge(500);
        assert!(c.edge_known(5));
        assert!(!c.edge_known(4));
        c.record_battle(Vex, true);
        c.record_battle(Vex, false);
        assert_eq!((c.entry(Vex).battles, c.entry(Vex).wins), (2, 1));
    }
}
