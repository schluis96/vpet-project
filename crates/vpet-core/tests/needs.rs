// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Decaimiento de Energía/Estabilidad, Pings y care_mistakes por paso del tiempo.

mod common;

use common::{Policy, Sim, START};
use vpet_core::config::{DAY, HOUR, MINUTE};
use vpet_core::{Button, FeedOption, Game, MenuItem, PingCauses, Screen, Species};

#[test]
fn spark_energy_and_stability_decay_on_schedule() {
    let mut s = Sim::new(1);
    s.boot();
    let rs = s.rs();
    assert_eq!((rs.energy, rs.stability), (2, 2));

    s.advance_min(5);
    assert_eq!((s.rs().energy, s.rs().stability), (1, 2));
    s.advance_min(1);
    assert_eq!((s.rs().energy, s.rs().stability), (1, 1));
    s.advance_min(4); // t = 10 min
    assert_eq!((s.rs().energy, s.rs().stability), (0, 1));
    s.advance_min(2); // t = 12 min
    assert_eq!((s.rs().energy, s.rs().stability), (0, 0));
    s.advance_min(30);
    assert_eq!((s.rs().energy, s.rs().stability), (0, 0), "satura en 0");
}

#[test]
fn ignored_ping_adds_one_mistake_per_cause_after_20_minutes() {
    let mut s = Sim::new(2);
    s.boot();
    s.advance_min(10); // Energía llega a 0 en t=10
    let rs = s.rs();
    assert!(rs.ping.contains(PingCauses::HUNGER));
    assert!(rs.alert_sound);
    assert_eq!(rs.stage_mistakes, 0);

    s.advance_min(20); // t=30: justo 20 min, aún no "> 20"
    assert_eq!(s.rs().stage_mistakes, 0);
    s.advance_min(1); // t=31: hambre ignorada > 20 min
    assert_eq!(s.rs().stage_mistakes, 1);
    s.advance_min(2); // t=33: Estabilidad (0 desde t=12) ignorada > 20 min
    assert_eq!(s.rs().stage_mistakes, 2);

    // Una misma alerta sólo penaliza una vez hasta resolverse.
    s.advance_min(20);
    assert_eq!(s.rs().stage_mistakes, 2);
}

#[test]
fn answering_ping_in_time_avoids_mistake() {
    let mut s = Sim::new(3);
    s.boot();
    s.advance_min(10);
    assert!(s.rs().ping.contains(PingCauses::HUNGER));
    s.advance_min(15); // t=25: hambre desde t=10, debilidad desde t=12
    assert!(s.feed(FeedOption::Packet));
    assert!(s.feed(FeedOption::Overclock));
    assert!(!s.rs().ping.any());
    s.advance_min(10);
    assert_eq!(s.rs().stage_mistakes, 0);
}

#[test]
fn ping_screen_silences_sound_but_mistake_still_counts() {
    let mut s = Sim::new(4);
    s.boot();
    s.advance_min(10);
    s.select(MenuItem::Ping);
    assert_eq!(s.rs().screen, Screen::Ping);
    s.press(Button::B);
    let rs = s.rs();
    assert!(rs.ping.any());
    assert!(!rs.alert_sound);
    s.press(Button::C);
    s.advance_min(21);
    assert_eq!(s.rs().stage_mistakes, 1);
    // Una causa nueva (Estabilidad a 0) vuelve a activar el sonido.
    let mut s = Sim::new(4);
    s.boot();
    s.advance_min(10);
    s.select(MenuItem::Ping);
    s.press(Button::B);
    s.advance_min(2);
    assert!(s.rs().alert_sound);
}

#[test]
fn bedtime_with_lights_on_is_a_ping_and_sleep_pauses_decay() {
    // Arranca a las 19:30: Glint duerme a las 20:00.
    let day0 = START - 8 * HOUR;
    let mut s = Sim::at(5, day0 + 19 * HOUR + 30 * MINUTE);
    s.boot();
    s.live(29, Policy::Care);
    assert!(!s.rs().asleep);
    s.advance_min(1); // 20:00
    let rs = s.rs();
    assert!(rs.asleep);
    assert!(rs.lights_on);
    assert!(rs.ping.contains(PingCauses::SLEEP));
    assert_eq!(rs.species, Species::Glint, "no evoluciona dormido");

    s.advance_min(21);
    assert_eq!(s.rs().stage_mistakes, 1, "luces encendidas > 20 min");

    // Apagar las luces resuelve la alerta.
    s.select(MenuItem::Sleep);
    let rs = s.rs();
    assert!(!rs.lights_on && !rs.ping.any());

    // Durante la noche no hay decaimiento ni nuevos errores.
    let (e, st, c) = (rs.energy, rs.stability, rs.cache);
    s.advance(10 * HOUR); // 06:21
    let rs = s.rs();
    assert!(rs.asleep);
    assert_eq!((rs.energy, rs.stability, rs.cache), (e, st, c));
    assert_eq!(rs.stage_mistakes, 1);

    // A las 08:00 despierta, enciende luces y evoluciona (ya pasó su hora).
    s.advance(2 * HOUR);
    let rs = s.rs();
    assert!(!rs.asleep && rs.lights_on);
    assert_eq!(rs.species, Species::Vex, "1 error en Spark => Vex");
}

#[test]
fn turning_lights_off_in_time_avoids_mistake() {
    let day0 = START - 8 * HOUR;
    let mut s = Sim::at(6, day0 + 19 * HOUR + 50 * MINUTE);
    s.boot();
    s.live(9, Policy::Care);
    s.advance_min(1);
    assert!(s.rs().asleep);
    s.advance_min(10);
    s.select(MenuItem::Sleep);
    s.advance_min(60);
    assert_eq!(s.rs().stage_mistakes, 0);
}

#[test]
fn large_time_jump_equals_minute_by_minute() {
    let mut a = Game::new(77, START);
    let mut b = Game::new(77, START);
    for _ in 0..5 {
        a.press(Button::B);
        b.press(Button::B);
    }
    for m in 1..=(3 * 24 * 60) {
        a.tick(START + m * MINUTE);
    }
    b.tick(START + 3 * DAY);
    assert_eq!(a.render(), b.render());
}

#[test]
fn clock_going_backwards_is_ignored() {
    let mut g = Game::new(1, START);
    g.tick(START + HOUR);
    let before = g.render();
    g.tick(START);
    assert_eq!(g.render(), before);
    assert_eq!(g.now(), START + HOUR);
}
