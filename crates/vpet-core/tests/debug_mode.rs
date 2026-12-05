// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Modo debug: saltar ramas, fijar stats y forzar evoluciones.
#![cfg(feature = "debug")]

mod common;

use common::Sim;
use vpet_core::config::{DAY, HOUR, INFECTION_FATAL_AFTER, MINUTE};
use vpet_core::DebugCommand as D;
use vpet_core::{DeathCause, Event, Screen, Species, Stage};

#[test]
fn set_species_jumps_to_any_branch_and_discovers_it() {
    let mut s = Sim::new(1);
    s.g.debug(D::SetSpecies(Species::Titan));
    let rs = s.rs();
    assert_eq!((rs.species, rs.stage), (Species::Titan, Stage::Alpha));
    assert_eq!(rs.weight_mb, Species::Titan.base_weight());
    assert!(rs.discovered_species & Species::Titan.bit() != 0);
    assert_eq!(
        rs.event,
        Event::Evolved {
            from: Species::Bit0,
            to: Species::Titan
        }
    );
    assert_eq!(s.g.debug_info().stage_age_secs, 0);

    s.g.debug(D::SetSpecies(Species::Bit0));
    assert_eq!(s.rs().species, Species::Bit0);
    assert_eq!(s.rs().generation, 1, "no cuenta como nueva vida");
    assert!(s.rs().discovered_species & Species::Titan.bit() != 0);
}

#[test]
fn stats_are_set_and_clamped() {
    let mut s = Sim::new(2);
    s.boot();
    s.g.debug(D::SetEnergy(9));
    s.g.debug(D::SetStability(0));
    s.g.debug(D::SetCache(3));
    s.g.debug(D::SetWeight(77));
    s.g.debug(D::SetRecord {
        battles: 10,
        wins: 50,
    });
    s.g.debug(D::SetLights(false));
    let rs = s.rs();
    assert_eq!((rs.energy, rs.stability, rs.cache), (4, 0, 3));
    assert_eq!(rs.weight_mb, 77);
    assert_eq!((rs.battles, rs.wins, rs.win_rate), (10, 10, 100));
    assert!(!rs.lights_on);
    assert!(rs.ping.any(), "Estabilidad 0 genera Ping al instante");
}

#[test]
fn evolve_now_follows_rules_and_info_predicts_it() {
    let mut s = Sim::new(3);
    s.g.debug(D::SetSpecies(Species::Vex));
    s.g.debug(D::SetTrainings(8));
    s.g.debug(D::SetMistakes(1));
    assert_eq!(s.g.debug_info().next_evolution, Some(Species::Aegis));
    s.g.debug(D::SetMistakes(4));
    assert_eq!(s.g.debug_info().next_evolution, Some(Species::Null));
    s.g.debug(D::EvolveNow);
    assert_eq!(s.rs().species, Species::Null);

    // Core sin requisitos: EvolveNow no hace nada.
    assert_eq!(s.g.debug_info().next_evolution, None);
    s.g.debug(D::EvolveNow);
    assert_eq!(s.rs().species, Species::Null);
    s.g.debug(D::SetRecord {
        battles: 20,
        wins: 15,
    });
    s.g.debug(D::EvolveNow);
    assert_eq!(s.rs().species, Species::Zero);
}

#[test]
fn stage_age_skips_to_evolution_window_and_unlock_reopens_it() {
    let mut s = Sim::new(4);
    s.g.debug(D::SetSpecies(Species::Sovereign));
    s.g.debug(D::SetRecord {
        battles: 30,
        wins: 30,
    });
    s.g.debug(D::SetStageAge(48 * HOUR - MINUTE));
    let info = s.g.debug_info();
    assert_eq!((info.evolve_at, info.evolve_max), (48 * HOUR, 72 * HOUR));
    // START es 08:00: despierto. Un minuto más => entra en la ventana.
    s.advance(MINUTE);
    assert_eq!(s.rs().species, Species::Archon);

    // Ventana expirada y luego reabierta.
    let mut s = Sim::new(5);
    s.g.debug(D::SetSpecies(Species::Sovereign));
    s.g.debug(D::SetStageAge(72 * HOUR - MINUTE));
    s.advance(MINUTE);
    assert!(s.g.debug_info().evolution_locked);
    s.g.debug(D::SetRecord {
        battles: 30,
        wins: 30,
    });
    s.advance(MINUTE);
    assert_eq!(s.rs().species, Species::Sovereign);
    s.g.debug(D::UnlockEvolution);
    s.advance(MINUTE);
    assert_eq!(s.rs().species, Species::Archon);
}

#[test]
fn infection_kill_revive_and_reboot() {
    let mut s = Sim::new(6);
    s.boot();
    s.g.debug(D::SetInfected(true));
    assert!(s.rs().infected);
    s.advance(HOUR);
    assert_eq!(s.g.debug_info().infected_for, Some(HOUR));
    s.g.debug(D::SetCache(0));
    s.advance(INFECTION_FATAL_AFTER - HOUR);
    assert_eq!(s.rs().screen, Screen::Dead(DeathCause::Fragmentation));

    // Revivir directamente en una especie concreta.
    s.g.debug(D::SetSpecies(Species::Krait));
    assert_eq!(s.rs().screen, Screen::Main);
    assert_eq!(s.rs().species, Species::Krait);

    s.g.debug(D::Kill(DeathCause::OldAge));
    assert_eq!(s.rs().screen, Screen::Dead(DeathCause::OldAge));
    s.g.debug(D::Reboot);
    assert_eq!((s.rs().species, s.rs().generation), (Species::Bit0, 2));
}

#[test]
fn ages_discovered_and_pings() {
    let mut s = Sim::new(7);
    s.boot();
    s.g.debug(D::SetAge(3 * DAY));
    assert_eq!(s.rs().age_days, 3);
    s.g.debug(D::SetDiscovered(u16::MAX));
    assert_eq!(s.rs().discovered_species, Species::ALL_MASK);
    s.g.debug(D::SetDiscovered(0));
    assert_eq!(s.rs().discovered_species, Species::Bit0.bit());

    s.g.debug(D::SetEnergy(0));
    s.advance(19 * MINUTE);
    assert_eq!(s.g.debug_info().ping_for[0], Some(19 * MINUTE));
    s.g.debug(D::ClearPings);
    s.advance(19 * MINUTE);
    assert_eq!(
        s.rs().stage_mistakes,
        0,
        "ClearPings reinicia el contador de 20 min"
    );
}

#[test]
fn reseed_is_deterministic() {
    let mut a = Sim::new(8);
    let mut b = Sim::new(999);
    for s in [&mut a, &mut b] {
        s.g.debug(D::Reseed(42));
        s.g.debug(D::SetSpecies(Species::Aegis));
        s.battle_many(10, vpet_core::Sector::Core);
    }
    assert_eq!(a.rs().wins, b.rs().wins);
}
