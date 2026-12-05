// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! # vpet-core
//!
//! Lógica pura del V-Pet. `#![no_std]`, sin `alloc`, sin reloj ni E/S:
//!
//! * El tiempo entra **sólo** por [`Game::tick`] (segundos locales) y, para
//!   animaciones del minijuego, por [`Game::frame`].
//! * La entrada entra **sólo** por [`Game::press`] con un [`Button`] (A/B/C).
//! * La salida sale **sólo** por [`Game::render`], que devuelve un
//!   [`RenderState`] `Copy` listo para pintar en Canvas o TFT.
//!
//! ```
//! use vpet_core::{Button, Game, Species};
//! let mut g = Game::new(0xC0FFEE, 8 * 3600);
//! for _ in 0..5 { g.press(Button::B); } // compilación inicial
//! assert_eq!(g.render().species, Species::Glint);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod battle;
pub mod codex;
pub mod config;
pub mod evolution;
pub mod input;
pub mod menu;
pub mod render;
pub mod rng;
pub mod species;
pub mod train;

mod game;

pub use battle::BattleOutcome;
pub use codex::{Codex, CodexEntry, NodeState};
pub use evolution::{EvoEdge, Requirement, RequirementCheck, TrainingLevel, EDGES};
#[cfg(feature = "debug")]
pub use game::debug::{DebugCommand, DebugInfo};
pub use game::Game;
pub use input::Button;
pub use menu::{FeedOption, MenuItem, Sector, StatusPage};
pub use render::{DeathCause, Event, PingCauses, RenderState, Screen};
pub use species::{Attribute, Species, Stage};
pub use train::TrainSession;
