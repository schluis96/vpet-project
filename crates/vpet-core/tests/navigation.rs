// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Navegación con A/B/C y minijuego Train.

mod common;

use common::Sim;
use vpet_core::config::{BOOT_DURATION, MINUTE};
use vpet_core::{
    Button, Event, FeedOption, MenuItem, Screen, Species, Stage, StatusPage, TrainSession,
};

#[test]
fn bit_stage_only_accepts_compile_with_b() {
    let mut s = Sim::new(20);
    let rs = s.rs();
    assert_eq!((rs.species, rs.stage), (Species::Bit0, Stage::Bit));
    assert_eq!(rs.discovered_species, Species::Bit0.bit());

    s.press(Button::A);
    s.press(Button::C);
    assert_eq!(s.rs().menu_cursor, None);
    assert_eq!(s.rs().boot_progress, 0);

    for i in 1..rs.boot_total {
        s.press(Button::B);
        assert_eq!(s.rs().boot_progress, i);
        assert_eq!(s.rs().event, Event::Compiling);
    }
    s.press(Button::B);
    let rs = s.rs();
    assert_eq!(rs.species, Species::Glint);
    assert_eq!(
        rs.event,
        Event::Evolved {
            from: Species::Bit0,
            to: Species::Glint
        }
    );
    assert!(rs.discovered_species & Species::Glint.bit() != 0);
}

#[test]
fn bit_stage_compiles_by_itself_after_ten_minutes() {
    let mut s = Sim::new(21);
    s.advance(BOOT_DURATION - MINUTE);
    assert_eq!(s.rs().species, Species::Bit0);
    s.advance(MINUTE);
    assert_eq!(s.rs().species, Species::Glint);
}

#[test]
fn a_cycles_menu_b_opens_c_clears() {
    let mut s = Sim::new(22);
    s.boot();
    assert_eq!(s.rs().menu_cursor, None);
    s.press(Button::B); // B sin cursor no hace nada
    assert_eq!(s.rs().screen, Screen::Main);
    for item in MenuItem::ALL {
        s.press(Button::A);
        assert_eq!(s.rs().menu_cursor, Some(item));
    }
    s.press(Button::A);
    assert_eq!(
        s.rs().menu_cursor,
        Some(MenuItem::Status),
        "vuelve al inicio"
    );
    s.press(Button::C);
    assert_eq!(s.rs().menu_cursor, None);
}

#[test]
fn status_pages_cycle_and_c_goes_back() {
    let mut s = Sim::new(23);
    s.boot();
    s.select(MenuItem::Status);
    let pages = [
        StatusPage::AgeWeight,
        StatusPage::Energy,
        StatusPage::Stability,
        StatusPage::WinRate,
        StatusPage::AgeWeight,
    ];
    for (i, p) in pages.iter().enumerate() {
        assert_eq!(s.rs().screen, Screen::Status { page: *p });
        if i % 2 == 0 {
            s.press(Button::A);
        } else {
            s.press(Button::B);
        }
    }
    s.press(Button::C);
    assert_eq!(s.rs().screen, Screen::Main);
    assert_eq!(
        s.rs().menu_cursor,
        Some(MenuItem::Status),
        "conserva cursor"
    );
}

#[test]
fn feed_packet_and_overclock() {
    let mut s = Sim::new(24);
    s.boot();
    let w0 = s.rs().weight_mb;
    s.select(MenuItem::Feed);
    assert_eq!(
        s.rs().screen,
        Screen::Feed {
            option: FeedOption::Packet
        }
    );
    s.press(Button::B);
    assert_eq!((s.rs().energy, s.rs().weight_mb), (3, w0 + 1));
    s.press(Button::B);
    s.press(Button::B); // Energía 4: lleno => rechazo
    assert_eq!(s.rs().energy, 4);
    assert_eq!(s.rs().event, Event::Refused);
    assert_eq!(s.rs().weight_mb, w0 + 2);

    s.press(Button::A);
    assert_eq!(
        s.rs().screen,
        Screen::Feed {
            option: FeedOption::Overclock
        }
    );
    s.press(Button::B);
    assert_eq!((s.rs().stability, s.rs().weight_mb), (3, w0 + 4));
    assert_eq!(s.rs().event, Event::Overclocked);
    s.press(Button::C);
    assert_eq!(s.rs().screen, Screen::Main);
}

#[test]
fn train_minigame_success_and_failure() {
    let mut s = Sim::new(25);
    s.boot();
    // Engorda un poco para ver bajar el peso.
    for _ in 0..3 {
        s.feed(FeedOption::Overclock);
    }
    s.feed(FeedOption::Overclock);
    let before = s.rs();
    assert_eq!(before.stability, 4);
    // Baja Estabilidad a 3 para ver el +1.
    s.advance_min(6);
    let before = s.rs();
    assert_eq!(before.stability, 3);

    s.select(MenuItem::Train);
    let Screen::Train(t) = s.rs().screen else {
        panic!("no es Train")
    };
    assert_eq!((t.attempts, t.hits, t.cursor), (0, 0, 0));
    assert!(t.zone_start + TrainSession::ZONE_LEN <= TrainSession::BAR_LEN);
    // frame() mueve el cursor; A no hace nada.
    s.g.frame();
    s.press(Button::A);
    let Screen::Train(t) = s.rs().screen else {
        panic!()
    };
    assert_eq!(t.cursor, 1);
    s.press(Button::C);
    assert_eq!(s.rs().event, Event::TrainAborted);
    assert_eq!(s.rs().stage_trainings, 0);

    assert_eq!(s.train(3), Some(true));
    let after = s.rs();
    assert_eq!(after.event, Event::TrainSuccess);
    assert_eq!(after.stability, before.stability + 1);
    assert_eq!(after.weight_mb, before.weight_mb - 2);
    assert_eq!(after.stage_trainings, 1);

    assert_eq!(s.train(2), Some(false));
    let after2 = s.rs();
    assert_eq!(after2.event, Event::TrainFail);
    assert_eq!(after2.stage_trainings, 1);
    assert_eq!(after2.weight_mb, after.weight_mb);
}

#[test]
fn train_press_events_report_each_attempt() {
    let mut s = Sim::new(26);
    s.boot();
    s.select(MenuItem::Train);
    s.press(Button::B); // cursor en 0: fuera de zona
    assert_eq!(s.rs().event, Event::TrainMiss);
    loop {
        let Screen::Train(t) = s.rs().screen else {
            panic!()
        };
        if t.in_zone() {
            break;
        }
        s.g.frame();
    }
    s.press(Button::B);
    assert_eq!(s.rs().event, Event::TrainHit);
    let Screen::Train(t) = s.rs().screen else {
        panic!()
    };
    assert_eq!((t.attempts, t.hits, t.last_hit), (2, 1, Some(true)));
}

#[test]
fn battle_locked_before_proto_and_sleep_toggles_lights() {
    let mut s = Sim::new(27);
    s.boot();
    assert_eq!(s.battle(vpet_core::Sector::Proto), None);
    assert_eq!(s.rs().event, Event::Refused);

    s.select(MenuItem::Sleep);
    assert!(!s.rs().lights_on);
    assert_eq!(s.rs().event, Event::LightsOff);
    s.select(MenuItem::Sleep);
    assert!(s.rs().lights_on);
    assert_eq!(s.rs().event, Event::LightsOn);
}

#[test]
fn event_seq_increments_even_for_repeated_events() {
    let mut s = Sim::new(28);
    s.boot();
    s.select(MenuItem::Clean);
    let a = s.rs().event_seq;
    s.select(MenuItem::Clean);
    let b = s.rs();
    assert_eq!(b.event, Event::Cleaned);
    assert_eq!(b.event_seq, a.wrapping_add(1));
}
