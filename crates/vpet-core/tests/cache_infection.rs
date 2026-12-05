// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Caché -> infección -> Patch, y fragmentación por infección ignorada.

mod common;

use common::{Policy, Sim};
use vpet_core::config::{HOUR, INFECTION_FATAL_AFTER};
use vpet_core::{Button, DeathCause, Event, MenuItem, Screen, Species};

/// Cuida todo menos la caché, hasta que se infecte.
fn infect(s: &mut Sim) {
    for _ in 0..120 {
        s.advance_min(1);
        if s.rs().infected {
            return;
        }
        // Alimenta pero nunca limpia.
        if !s.rs().asleep {
            while s.rs().energy < 2 {
                s.feed(vpet_core::FeedOption::Packet);
            }
        }
    }
    panic!("no se infectó");
}

#[test]
fn cache_accumulates_and_four_blocks_infect() {
    let mut s = Sim::new(10);
    s.boot();
    // Spark: 1 bloque cada 15 min.
    s.advance_min(15);
    assert_eq!(s.rs().cache, 1);
    s.advance_min(30);
    assert_eq!(s.rs().cache, 3);
    assert!(!s.rs().infected);
    s.advance_min(15);
    let rs = s.rs();
    assert_eq!(rs.cache, 4);
    assert!(rs.infected);
    // Infected se emite en el mismo paso (puede que luego evolucione).
    assert!(matches!(rs.event, Event::Infected | Event::Evolved { .. }));
}

#[test]
fn infection_blocks_train_and_battle_until_patched() {
    let mut s = Sim::new(11);
    s.boot();
    infect(&mut s);

    assert_eq!(s.train(5), None, "Train rechazado infectado");
    assert_eq!(s.rs().event, Event::Refused);

    // Clean vacía la caché pero NO cura.
    s.select(MenuItem::Clean);
    let rs = s.rs();
    assert_eq!((rs.cache, rs.infected, rs.event), (0, true, Event::Cleaned));

    s.select(MenuItem::Patch);
    let rs = s.rs();
    assert!(!rs.infected);
    assert_eq!(rs.event, Event::Patched);
    assert_eq!(s.train(5), Some(true));

    s.select(MenuItem::Patch);
    assert_eq!(s.rs().event, Event::NothingToPatch);
}

#[test]
fn patch_without_clean_reinfects_on_next_cache_block() {
    let mut s = Sim::new(12);
    s.boot();
    infect(&mut s);
    s.select(MenuItem::Patch);
    assert!(!s.rs().infected);
    assert_eq!(s.rs().cache, 4);
    s.live(15, Policy::Neglect);
    assert!(s.rs().infected, "caché llena sin purgar => reinfección");
}

#[test]
fn unpatched_infection_fragments_and_reboots_keeping_discoveries() {
    let mut s = Sim::new(13);
    s.boot();
    infect(&mut s);
    let before = s.rs();
    assert!(before.discovered_species & Species::Glint.bit() != 0);

    // Sigue cuidando hambre/luces pero sin parchear.
    let mut died = false;
    for _ in 0..(INFECTION_FATAL_AFTER / 60 + 1) {
        s.advance_min(1);
        if matches!(s.rs().screen, Screen::Dead(_)) {
            died = true;
            break;
        }
    }
    assert!(died);
    let rs = s.rs();
    assert_eq!(rs.screen, Screen::Dead(DeathCause::Fragmentation));
    assert_eq!(rs.event, Event::Died(DeathCause::Fragmentation));
    assert!(!rs.ping.any());
    let at_death = rs.discovered_species;
    assert_eq!(
        at_death & before.discovered_species,
        before.discovered_species
    );

    // Muerto: el tiempo no hace nada y sólo B reinicia.
    s.advance(10 * HOUR);
    s.press(Button::A);
    s.press(Button::C);
    assert_eq!(s.rs().screen, Screen::Dead(DeathCause::Fragmentation));
    s.press(Button::B);

    let rs = s.rs();
    assert_eq!(rs.species, Species::Bit0);
    assert_eq!(rs.screen, Screen::Main);
    assert_eq!(rs.generation, 2);
    assert_eq!(rs.event, Event::Rebooted);
    assert_eq!(rs.discovered_species, at_death);
    assert_eq!((rs.battles, rs.cache, rs.infected), (0, 0, false));
    assert_eq!(rs.age_days, 0);
}
