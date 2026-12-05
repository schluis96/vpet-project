// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Arnés de simulación para los tests de integración.
//!
//! Sólo usa la API pública (`tick`, `press`, `frame`, `render`): todas las
//! decisiones se toman leyendo `RenderState`, igual que haría un frontend o
//! un jugador. Así los tests también validan que `RenderState` es suficiente.
#![allow(dead_code)]

use vpet_core::config::{DAY, HOUR, MINUTE};
use vpet_core::{
    Button, FeedOption, Game, MenuItem, RenderState, Screen, Sector, Species, TrainSession,
};

/// Día 100 a las 08:00 locales.
pub const START: u64 = 100 * DAY + 8 * HOUR;

pub struct Sim {
    pub g: Game,
    pub now: u64,
}

/// Política de cuidados aplicada cada minuto simulado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// No hace nada.
    Neglect,
    /// Cuidado perfecto. Estabilidad mediante Overclock (no entrena).
    Care,
    /// Cuidado perfecto. Estabilidad mediante entrenamiento perfecto.
    CareTrain,
    /// Sólo limpia y parchea (evita morir) pero ignora hambre, estabilidad y luces.
    Hygiene,
}

impl Sim {
    pub fn new(seed: u64) -> Sim {
        Sim::at(seed, START)
    }

    pub fn at(seed: u64, now: u64) -> Sim {
        Sim {
            g: Game::new(seed, now),
            now,
        }
    }

    pub fn rs(&self) -> RenderState {
        self.g.render()
    }

    pub fn press(&mut self, b: Button) {
        self.g.press(b);
    }

    pub fn advance(&mut self, secs: u64) {
        self.now += secs;
        self.g.tick(self.now);
    }

    pub fn advance_min(&mut self, mins: u64) {
        for _ in 0..mins {
            self.advance(MINUTE);
        }
    }

    /// Completa la compilación inicial con B.
    pub fn boot(&mut self) {
        for _ in 0..self.rs().boot_total {
            self.press(Button::B);
        }
        assert_eq!(self.rs().species, Species::Glint);
    }

    pub fn go_main(&mut self) {
        for _ in 0..4 {
            if self.rs().screen == Screen::Main {
                return;
            }
            self.press(Button::C);
        }
        assert_eq!(self.rs().screen, Screen::Main, "no se pudo volver a Main");
    }

    /// Navega desde Main hasta `item` con A y lo activa con B.
    pub fn select(&mut self, item: MenuItem) {
        self.go_main();
        self.press(Button::C);
        for _ in 0..=item.index() {
            self.press(Button::A);
        }
        assert_eq!(self.rs().menu_cursor, Some(item));
        self.press(Button::B);
    }

    /// Devuelve `true` si se aplicó la comida.
    pub fn feed(&mut self, opt: FeedOption) -> bool {
        self.select(MenuItem::Feed);
        if !matches!(self.rs().screen, Screen::Feed { .. }) {
            return false;
        }
        if opt == FeedOption::Overclock {
            self.press(Button::A);
        }
        let seq = self.rs().event_seq;
        self.press(Button::B);
        let ok = self.rs().event_seq != seq && self.rs().event != vpet_core::Event::Refused;
        self.go_main();
        ok
    }

    fn train_session(&self) -> Option<TrainSession> {
        match self.rs().screen {
            Screen::Train(s) => Some(s),
            _ => None,
        }
    }

    /// Juega una sesión de Train acertando `hits` intentos (leyendo la barra
    /// del RenderState). Devuelve `None` si fue rechazado, o si tuvo éxito.
    pub fn train(&mut self, hits: u8) -> Option<bool> {
        self.select(MenuItem::Train);
        self.train_session()?;
        for attempt in 0..TrainSession::ATTEMPTS {
            if attempt < hits {
                let mut guard = 0;
                while !self.train_session().unwrap().in_zone() {
                    self.g.frame();
                    guard += 1;
                    assert!(guard < 100, "el cursor nunca entró en la zona");
                }
            } else {
                while self.train_session().unwrap().in_zone() {
                    self.g.frame();
                }
            }
            self.press(Button::B);
        }
        let s = self.train_session().expect("sesión terminada visible");
        assert!(s.finished);
        self.press(Button::B);
        assert_eq!(self.rs().screen, Screen::Main);
        Some(s.passed())
    }

    /// Lanza un combate en `sector`. `None` si fue rechazado.
    pub fn battle(&mut self, sector: Sector) -> Option<bool> {
        self.select(MenuItem::Battle);
        let mut cur = match self.rs().screen {
            Screen::BattleSelect { sector } => sector,
            _ => return None,
        };
        while cur != sector {
            self.press(Button::A);
            cur = match self.rs().screen {
                Screen::BattleSelect { sector } => sector,
                s => panic!("pantalla inesperada {s:?}"),
            };
        }
        self.press(Button::B);
        let won = match self.rs().screen {
            Screen::BattleResult { outcome, .. } => Some(outcome.won),
            _ => None,
        };
        self.go_main();
        won
    }

    /// Combate `n` veces en `sector`, alimentando antes si hace falta.
    pub fn battle_many(&mut self, n: u32, sector: Sector) {
        for _ in 0..n {
            if self.rs().energy == 0 {
                assert!(self.feed(FeedOption::Packet));
            }
            self.battle(sector).expect("combate rechazado");
        }
    }

    /// Entrena (perfecto) `n` veces con éxito.
    pub fn train_many(&mut self, n: u16) {
        for _ in 0..n {
            assert_eq!(self.train(5), Some(true));
        }
    }

    /// Aplica una política de cuidados una vez.
    pub fn apply(&mut self, policy: Policy) {
        let rs = self.rs();
        if matches!(rs.screen, Screen::Dead(_)) || policy == Policy::Neglect {
            return;
        }
        if rs.infected {
            self.select(MenuItem::Patch);
        }
        if rs.cache >= 2 {
            self.select(MenuItem::Clean);
        }
        if policy == Policy::Hygiene {
            return;
        }
        if rs.asleep {
            if rs.lights_on {
                self.select(MenuItem::Sleep);
            }
            return;
        }
        while self.rs().energy < 3 {
            assert!(self.feed(FeedOption::Packet));
        }
        while self.rs().stability < 3 {
            if policy == Policy::CareTrain {
                assert_eq!(self.train(5), Some(true));
            } else {
                assert!(self.feed(FeedOption::Overclock));
            }
        }
    }

    /// Simula `mins` minutos aplicando `policy` tras cada minuto.
    pub fn live(&mut self, mins: u64, policy: Policy) {
        for _ in 0..mins {
            self.advance(MINUTE);
            self.apply(policy);
        }
    }

    /// Simula hasta que la especie cambie (o muera). Devuelve la nueva especie.
    pub fn live_until_evolves(&mut self, max_hours: u64, policy: Policy) -> Species {
        let start = self.rs().species;
        for _ in 0..max_hours * 60 {
            self.advance(MINUTE);
            let rs = self.rs();
            if rs.species != start || matches!(rs.screen, Screen::Dead(_)) {
                return rs.species;
            }
            self.apply(policy);
        }
        panic!("{start:?} no evolucionó en {max_hours}h");
    }
}
