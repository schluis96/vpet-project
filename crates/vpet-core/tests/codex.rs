// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Códice: registro de especies, rutas y visibilidad a lo largo de varias vidas.

mod common;

use common::{Policy, Sim};
use vpet_core::config::INFECTION_FATAL_AFTER;
use vpet_core::evolution::{edges_from, evaluate_edge, EvoContext};
use vpet_core::{Button, NodeState, Sector, Species, EDGES};

fn edge_index(from: Species, to: Species) -> usize {
    edges_from(from).find(|&i| EDGES[i].to == to).unwrap()
}

#[test]
fn new_game_knows_only_bit0_and_glimpses_glint() {
    let s = Sim::new(1);
    let c = s.g.codex();
    assert_eq!(c.node_state(Species::Bit0), NodeState::Discovered);
    assert_eq!(c.node_state(Species::Glint), NodeState::Glimpsed);
    assert_eq!(c.node_state(Species::Vex), NodeState::Unknown);
    assert_eq!(c.entry(Species::Bit0).times_obtained, 1);
    assert_eq!(c.known_edges, 0);
}

#[test]
fn playing_records_species_edges_and_battles() {
    let mut s = Sim::new(2);
    s.boot();
    assert_eq!(s.live_until_evolves(14, Policy::Care), Species::Vex);
    let c = *s.g.codex();
    assert!(c.edge_known(0), "Bit0 -> Glint");
    assert!(c.edge_known(edge_index(Species::Glint, Species::Vex)));
    assert!(!c.edge_known(edge_index(Species::Glint, Species::Mire)));
    assert!(c.requirements_visible(edge_index(Species::Glint, Species::Vex)));
    assert!(!c.requirements_visible(edge_index(Species::Glint, Species::Mire)));
    assert_eq!(c.node_state(Species::Mire), NodeState::Glimpsed);
    for s in [Species::Aegis, Species::Krait, Species::Null] {
        assert_eq!(c.node_state(s), NodeState::Glimpsed);
    }
    assert_eq!(c.node_state(Species::Bastion), NodeState::Unknown);

    s.battle_many(4, Sector::Proto);
    let e = s.g.codex().entry(Species::Vex);
    assert_eq!(e.battles, 4);
    assert_eq!(e.wins, s.rs().wins);
}

#[test]
fn codex_survives_death_and_counts_generations() {
    let mut s = Sim::new(3);
    s.boot();
    // Deja que se infecte y muera.
    s.advance(INFECTION_FATAL_AFTER + 3 * 3600);
    assert!(s.g.is_dead());
    let before = *s.g.codex();
    s.press(Button::B);
    let c = s.g.codex();
    assert_eq!(c.discovered & before.discovered, before.discovered);
    assert_eq!(c.entry(Species::Bit0).times_obtained, 2);
    assert_eq!(c.entry(Species::Glint).first_generation, 1);
    s.boot();
    assert_eq!(s.g.codex().entry(Species::Glint).times_obtained, 2);
    assert_eq!(s.g.codex().entry(Species::Glint).first_generation, 1);
}

#[test]
fn evaluate_edge_takes_first_matching_edge_in_order() {
    // Vex con 5 errores y entreno alto: gana la regla de Null (va antes).
    let ctx = EvoContext {
        stage_mistakes: 5,
        stage_trainings: 20,
        battles: 0,
        wins: 0,
    };
    let e = evaluate_edge(Species::Vex, &ctx).unwrap();
    assert_eq!(EDGES[e].to, Species::Null);
    assert_eq!(e, edge_index(Species::Vex, Species::Null));
}
