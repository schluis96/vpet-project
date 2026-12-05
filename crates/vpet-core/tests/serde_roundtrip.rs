// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Guardado/carga: `Game` y `RenderState` se serializan con la feature `serde`.
#![cfg(feature = "serde")]

mod common;

use common::{Policy, Sim};
use vpet_core::{Game, RenderState};

#[test]
fn game_roundtrips_and_continues_identically() {
    let mut s = Sim::new(42);
    s.boot();
    s.live(90, Policy::CareTrain);

    let json = serde_json::to_string(&s.g).unwrap();
    let mut restored: Game = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, s.g);

    s.advance(36 * 3600);
    restored.tick(s.now);
    assert_eq!(restored.render(), s.rs());

    let rs = s.rs();
    let back: RenderState = serde_json::from_str(&serde_json::to_string(&rs).unwrap()).unwrap();
    assert_eq!(back, rs);
}
