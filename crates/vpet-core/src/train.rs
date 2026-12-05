// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Minijuego Train ("Compilar"): barra de sincronización.
//!
//! Un cursor recorre la barra `0..TRAIN_BAR_LEN` en vaivén, una posición por
//! [`crate::Game::frame`]. Pulsar B con el cursor dentro de la zona
//! `[zone_start, zone_start + TRAIN_ZONE_LEN)` es un acierto. Tras
//! `TRAIN_ATTEMPTS` intentos la sesión termina; `>= TRAIN_HITS_TO_PASS`
//! aciertos es un éxito.

use crate::config::{TRAIN_ATTEMPTS, TRAIN_BAR_LEN, TRAIN_HITS_TO_PASS, TRAIN_ZONE_LEN};
use crate::rng::Rng;

/// Estado de una sesión de entrenamiento (Copy: se expone tal cual al frontend).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrainSession {
    /// Intentos ya consumidos (0..=TRAIN_ATTEMPTS).
    pub attempts: u8,
    /// Aciertos acumulados.
    pub hits: u8,
    /// Posición actual del cursor (0..TRAIN_BAR_LEN).
    pub cursor: u8,
    /// Inicio de la zona de sincronización del intento actual.
    pub zone_start: u8,
    /// Resultado del último intento (`None` antes del primero).
    pub last_hit: Option<bool>,
    /// `true` cuando se han consumido todos los intentos.
    pub finished: bool,
    moving_right: bool,
}

/// Resultado de pulsar B durante la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainPress {
    Hit,
    Miss,
    /// Último intento consumido; el bool indica si la sesión fue un éxito.
    Finished {
        hit: bool,
        passed: bool,
    },
}

impl TrainSession {
    pub const BAR_LEN: u8 = TRAIN_BAR_LEN;
    pub const ZONE_LEN: u8 = TRAIN_ZONE_LEN;
    pub const ATTEMPTS: u8 = TRAIN_ATTEMPTS;

    pub fn new(rng: &mut Rng) -> Self {
        let mut s = TrainSession {
            attempts: 0,
            hits: 0,
            cursor: 0,
            zone_start: 0,
            last_hit: None,
            finished: false,
            moving_right: true,
        };
        s.reset_attempt(rng);
        s
    }

    fn reset_attempt(&mut self, rng: &mut Rng) {
        self.cursor = 0;
        self.moving_right = true;
        // La zona nunca empieza bajo el cursor: obliga a esperar el momento.
        let min = TRAIN_ZONE_LEN;
        let max = TRAIN_BAR_LEN - TRAIN_ZONE_LEN;
        self.zone_start = min + rng.below((max - min + 1) as u64) as u8;
    }

    /// `true` si el cursor está dentro de la zona de sincronización.
    pub fn in_zone(&self) -> bool {
        self.cursor >= self.zone_start && self.cursor < self.zone_start + TRAIN_ZONE_LEN
    }

    /// Avanza el cursor una posición (vaivén entre los extremos).
    pub fn frame(&mut self) {
        if self.finished {
            return;
        }
        let last = TRAIN_BAR_LEN - 1;
        if self.moving_right {
            if self.cursor >= last {
                self.moving_right = false;
                self.cursor = last - 1;
            } else {
                self.cursor += 1;
            }
        } else if self.cursor == 0 {
            self.moving_right = true;
            self.cursor = 1;
        } else {
            self.cursor -= 1;
        }
    }

    /// Registra una pulsación de B. No hace nada si la sesión ya terminó.
    pub fn press(&mut self, rng: &mut Rng) -> Option<TrainPress> {
        if self.finished {
            return None;
        }
        let hit = self.in_zone();
        self.attempts += 1;
        if hit {
            self.hits += 1;
        }
        self.last_hit = Some(hit);
        if self.attempts >= TRAIN_ATTEMPTS {
            self.finished = true;
            return Some(TrainPress::Finished {
                hit,
                passed: self.passed(),
            });
        }
        self.reset_attempt(rng);
        Some(if hit {
            TrainPress::Hit
        } else {
            TrainPress::Miss
        })
    }

    pub fn passed(&self) -> bool {
        self.hits >= TRAIN_HITS_TO_PASS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_bounces_within_bar() {
        let mut rng = Rng::new(1);
        let mut s = TrainSession::new(&mut rng);
        let mut seen_max = 0;
        for _ in 0..100 {
            s.frame();
            assert!(s.cursor < TRAIN_BAR_LEN);
            seen_max = seen_max.max(s.cursor);
        }
        assert_eq!(seen_max, TRAIN_BAR_LEN - 1);
    }

    #[test]
    fn zone_never_under_start_cursor() {
        let mut rng = Rng::new(7);
        for _ in 0..200 {
            let s = TrainSession::new(&mut rng);
            assert!(!s.in_zone());
            assert!(s.zone_start + TRAIN_ZONE_LEN <= TRAIN_BAR_LEN);
        }
    }

    #[test]
    fn three_hits_pass_two_fail() {
        let mut rng = Rng::new(3);
        let mut s = TrainSession::new(&mut rng);
        // 3 aciertos + 2 fallos
        for i in 0..TRAIN_ATTEMPTS {
            if i < 3 {
                while !s.in_zone() {
                    s.frame();
                }
            }
            let r = s.press(&mut rng).unwrap();
            if i == TRAIN_ATTEMPTS - 1 {
                assert_eq!(
                    r,
                    TrainPress::Finished {
                        hit: false,
                        passed: true
                    }
                );
            }
        }
        assert!(s.finished && s.passed());
        assert_eq!(s.press(&mut rng), None);

        let mut s = TrainSession::new(&mut rng);
        for _ in 0..TRAIN_ATTEMPTS {
            s.press(&mut rng);
        }
        assert!(s.finished && !s.passed());
    }
}
