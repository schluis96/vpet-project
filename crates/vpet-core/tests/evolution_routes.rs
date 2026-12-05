// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Simulación completa de rutas evolutivas, de Bit0 a Apex, jugando sólo
//! con botones + paso del tiempo.

mod common;

use common::{Policy, Sim};
use vpet_core::config::{TRAINING_HIGH, TRAINING_MEDIUM};
use vpet_core::{FeedOption, Sector, Species, Stage};

/// Margen de horas para que una etapa evolucione (incluye noches).
const SPARK_H: u64 = 14;
const PROTO_H: u64 = 36;
const CORE_H: u64 = 60;
const ALPHA_H: u64 = 60;

fn assert_discovered(s: &Sim, species: &[Species]) {
    let mask = s.rs().discovered_species;
    for sp in species {
        assert!(mask & sp.bit() != 0, "{sp:?} no descubierto");
    }
}

/// Bit0 -> Glint con cuidado perfecto -> Vex.
fn reach_vex(seed: u64) -> Sim {
    let mut s = Sim::new(seed);
    s.boot();
    assert_eq!(s.live_until_evolves(SPARK_H, Policy::Care), Species::Vex);
    s
}

/// Bit0 -> Glint descuidado (>= 2 errores) -> Mire.
fn reach_mire(seed: u64) -> Sim {
    let mut s = Sim::new(seed);
    s.boot();
    // Ignora hambre y estabilidad ~50 min: dos Pings ignorados.
    s.live(50, Policy::Hygiene);
    assert!(s.rs().stage_mistakes >= 2);
    assert_eq!(s.live_until_evolves(SPARK_H, Policy::Care), Species::Mire);
    s
}

#[test]
fn route_bit0_glint_vex_aegis_sovereign_archon() {
    let mut s = reach_vex(100);

    // Proto: entrenamiento alto, 0 errores.
    s.train_many(TRAINING_HIGH + 2);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Aegis);
    assert_eq!(s.rs().stage, Stage::Core);

    // Core: >= 15 combates con >= 60% de victorias, <= 2 errores.
    s.battle_many(20, Sector::Proto);
    assert!(s.rs().win_rate >= 60, "win_rate {}", s.rs().win_rate);
    assert_eq!(
        s.live_until_evolves(CORE_H, Policy::Care),
        Species::Sovereign
    );

    // Alpha: >= 30 combates acumulados, >= 80%, <= 1 error.
    s.battle_many(20, Sector::Proto);
    let rs = s.rs();
    assert!(rs.battles >= 30 && rs.win_rate >= 80, "{rs:?}");
    assert_eq!(s.live_until_evolves(ALPHA_H, Policy::Care), Species::Archon);
    assert_eq!(s.rs().stage, Stage::Apex);

    assert_discovered(
        &s,
        &[
            Species::Bit0,
            Species::Glint,
            Species::Vex,
            Species::Aegis,
            Species::Sovereign,
            Species::Archon,
        ],
    );
}

#[test]
fn route_bit0_glint_mire_bastion_titan_singularity() {
    let mut s = reach_mire(200);

    // Proto: entrenamiento alto, <= 2 errores.
    s.train_many(TRAINING_HIGH);
    assert_eq!(
        s.live_until_evolves(PROTO_H, Policy::CareTrain),
        Species::Bastion
    );

    // Core: >= 60% victorias + entrenamiento alto.
    s.train_many(TRAINING_HIGH);
    s.battle_many(20, Sector::Proto);
    assert!(s.rs().win_rate >= 60, "win_rate {}", s.rs().win_rate);
    assert_eq!(
        s.live_until_evolves(CORE_H, Policy::CareTrain),
        Species::Titan
    );

    // Alpha: Titan con 0 errores => Singularity.
    s.battle_many(20, Sector::Proto);
    let rs = s.rs();
    assert!(rs.battles >= 30 && rs.win_rate >= 80, "{rs:?}");
    assert_eq!(
        s.live_until_evolves(ALPHA_H, Policy::CareTrain),
        Species::Singularity
    );
    assert_eq!(s.rs().stage, Stage::Apex);
    assert_discovered(
        &s,
        &[
            Species::Mire,
            Species::Bastion,
            Species::Titan,
            Species::Singularity,
        ],
    );
}

#[test]
fn route_titan_with_one_mistake_goes_archon() {
    let mut s = reach_mire(300);
    s.train_many(TRAINING_HIGH);
    assert_eq!(
        s.live_until_evolves(PROTO_H, Policy::CareTrain),
        Species::Bastion
    );
    s.train_many(TRAINING_HIGH);
    s.battle_many(20, Sector::Proto);
    assert_eq!(
        s.live_until_evolves(CORE_H, Policy::CareTrain),
        Species::Titan
    );
    s.battle_many(20, Sector::Proto);
    // Un único Ping ignorado en Alpha.
    while s.rs().energy > 0 {
        s.battle(Sector::Proto).unwrap();
    }
    s.live(21, Policy::Hygiene);
    assert_eq!(s.rs().stage_mistakes, 1);
    let rs = s.rs();
    assert!(rs.win_rate >= 80, "{rs:?}");
    assert_eq!(
        s.live_until_evolves(ALPHA_H, Policy::CareTrain),
        Species::Archon
    );
}

/// Ruta de descuido: Vex desatendido (>= 4 errores, sin entrenar) -> Null,
/// y Null con >= 70% de victorias -> Zero -> Singularity.
#[test]
fn neglect_route_vex_null_zero() {
    let mut s = reach_vex(400);

    // 24 h de descuido: sólo higiene (para no morir), y de vez en cuando un
    // paquete que reinicia la alerta de hambre para volver a ignorarla.
    let mut minute = 0u64;
    let evolved = loop {
        s.advance_min(1);
        minute += 1;
        let rs = s.rs();
        if rs.species != Species::Vex {
            break rs.species;
        }
        s.apply(Policy::Hygiene);
        if minute % 120 == 0 && !rs.asleep {
            s.feed(FeedOption::Packet);
        }
        assert!(minute < 36 * 60, "Vex no evolucionó");
    };
    assert_eq!(evolved, Species::Null);
    assert_eq!(s.rs().stage, Stage::Core);

    // Null: >= 15 combates con >= 70% de victorias => Zero.
    s.battle_many(20, Sector::Proto);
    assert!(s.rs().win_rate >= 70, "win_rate {}", s.rs().win_rate);
    assert_eq!(s.live_until_evolves(CORE_H, Policy::Care), Species::Zero);

    // Zero bien cuidado y con buen récord => Singularity.
    s.battle_many(20, Sector::Proto);
    assert_eq!(
        s.live_until_evolves(ALPHA_H, Policy::Care),
        Species::Singularity
    );
    assert_discovered(&s, &[Species::Null, Species::Zero, Species::Singularity]);
}

#[test]
fn vex_without_training_but_cared_still_becomes_null() {
    let mut s = reach_vex(500);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Null);
}

#[test]
fn vex_medium_training_becomes_krait() {
    let mut s = reach_vex(600);
    s.train_many(TRAINING_MEDIUM);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Krait);
}

#[test]
fn mire_medium_training_becomes_wraith() {
    let mut s = reach_mire(700);
    s.train_many(TRAINING_MEDIUM);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Wraith);
}

#[test]
fn core_without_enough_battles_stays_and_dies_of_old_age() {
    let mut s = reach_vex(800);
    s.train_many(TRAINING_HIGH);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Aegis);
    s.battle_many(5, Sector::Proto);
    // Pasada la ventana 36-48h sin 15 combates: se queda en Aegis...
    s.live(50 * 60, Policy::Care);
    assert_eq!(s.rs().species, Species::Aegis);
    // ...aunque luego combata: la ventana ya se cerró.
    s.battle_many(20, Sector::Proto);
    let dead = s.live_until_evolves(50, Policy::Care);
    assert_eq!(dead, Species::Aegis);
    assert_eq!(
        s.rs().screen,
        vpet_core::Screen::Dead(vpet_core::DeathCause::OldAge)
    );
}

/// Vex -> Aegis -> Sovereign, con `alpha_battles` combates extra al llegar a Alpha.
fn reach_sovereign(seed: u64, alpha_battles: u32) -> Sim {
    let mut s = reach_vex(seed);
    s.train_many(TRAINING_HIGH);
    assert_eq!(s.live_until_evolves(PROTO_H, Policy::Care), Species::Aegis);
    s.battle_many(20, Sector::Proto);
    assert_eq!(
        s.live_until_evolves(CORE_H, Policy::Care),
        Species::Sovereign
    );
    s.battle_many(alpha_battles, Sector::Proto);
    s
}

#[test]
fn alpha_window_checks_every_minute_between_48h_and_72h() {
    // A las 48 h solo lleva 25 combates (< 30): no evoluciona todavía.
    let mut s = reach_sovereign(900, 5);
    s.live(60 * 60, Policy::Care);
    assert_eq!(s.rs().species, Species::Sovereign);
    // A las 60 h completa los 30 combates: evoluciona en la siguiente comprobación.
    s.battle_many(10, Sector::Proto);
    assert!(s.rs().battles >= 30 && s.rs().win_rate >= 80);
    assert_eq!(s.live_until_evolves(1, Policy::Care), Species::Archon);
}

#[test]
fn alpha_window_closes_after_72h() {
    let mut s = reach_sovereign(901, 5);
    s.live(73 * 60, Policy::Care);
    s.battle_many(10, Sector::Proto);
    s.live(20 * 60, Policy::Care);
    assert_eq!(s.rs().species, Species::Sovereign, "ventana cerrada");
}
