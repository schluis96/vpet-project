// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! # vpet-wasm
//!
//! Puente entre `vpet-core`/`vpet-sprites` y JavaScript. Sin wasm-bindgen:
//! exportaciones `extern "C"` con números, y JSON para todo lo estructurado.
//!
//! Protocolo:
//! - Las funciones que devuelven datos escriben JSON UTF-8 en un búfer de
//!   salida y devuelven su longitud; el puntero se obtiene con `vpet_out_ptr`.
//! - Para enviar JSON (cargar partida, comandos debug), JS pide un búfer con
//!   `vpet_in_buf(len)`, escribe los bytes y llama a la función con `len`.
//! - El tiempo (`now`) llega como `f64` en segundos **locales** (enteros).
//!
//! La lógica vive en [`Bridge`] (testeable en nativo); las exportaciones solo
//! la envuelven en un `thread_local`.

use std::cell::RefCell;

use serde::Serialize;
use serde_json::{json, Value};
use vpet_core::evolution::{EDGES, EDGE_COUNT};
use vpet_core::{Button, DebugCommand, Game, Species, Stage};
use vpet_sprites::{Pose, PALETTE_RGB888, SCREEN_BG, SPRITE_H, SPRITE_W};

/// Estado del puente: la partida actual.
#[derive(Debug)]
pub struct Bridge {
    pub game: Game,
}

impl Bridge {
    pub fn new(seed: u64, now: u64) -> Bridge {
        Bridge {
            game: Game::new(seed, now),
        }
    }

    pub fn press(&mut self, button: u32) {
        let b = match button {
            0 => Button::A,
            1 => Button::B,
            _ => Button::C,
        };
        self.game.press(b);
    }

    pub fn render_json(&self) -> String {
        to_json(&self.game.render())
    }

    pub fn debug_info_json(&self) -> String {
        to_json(&self.game.debug_info())
    }

    pub fn save_json(&self) -> String {
        to_json(&self.game)
    }

    pub fn load_json(&mut self, json: &str) -> Result<(), String> {
        self.game = serde_json::from_str(json).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn debug_json(&mut self, json: &str) -> Result<(), String> {
        let cmd: DebugCommand = serde_json::from_str(json).map_err(|e| e.to_string())?;
        self.game.debug(cmd);
        Ok(())
    }

    /// Estado dinámico del Códice + progreso de la criatura actual hacia
    /// cada una de sus evoluciones posibles.
    pub fn codex_json(&self) -> String {
        let c = self.game.codex();
        let rs = self.game.render();
        let ctx = rs.evo_context();
        let nodes: Vec<_> = Species::ALL.iter().map(|s| c.node_state(*s)).collect();
        let edges: Vec<Value> = (0..EDGE_COUNT)
            .map(|i| {
                let e = &EDGES[i];
                let current = e.from == rs.species && !self.game.is_dead();
                json!({
                    "known": c.edge_known(i),
                    "visible": c.edge_visible(i),
                    "req_visible": c.requirements_visible(i),
                    // Solo para las aristas que salen de la especie actual.
                    "check": current.then(|| e.req.check(&ctx)),
                })
            })
            .collect();
        to_json(&json!({
            "discovered": c.discovered,
            "known_edges": c.known_edges,
            "entries": c.entries,
            "nodes": nodes,
            "edges": edges,
            "current": rs.species,
            "next_evolution": self.game.debug_info().next_evolution,
        }))
    }
}

/// Datos estáticos: especies, árbol, etapas, paleta y sprites. Se pide una vez.
pub fn static_json() -> String {
    let species: Vec<Value> = Species::ALL
        .iter()
        .map(|s| {
            let b = s.base_stats();
            json!({
                "name": s.name(),
                "index": s.index(),
                "stage": s.stage(),
                "attribute": s.attribute(),
                "lore": s.lore(),
                "hp": b.hp, "atk": b.atk, "spd": b.spd,
                "weight": s.base_weight(),
                "has_art": vpet_sprites::has_art(*s),
            })
        })
        .collect();
    let edges: Vec<Value> = EDGES
        .iter()
        .map(|e| {
            json!({
                "from": e.from, "to": e.to, "req": e.req,
                "unconditional": e.req.is_unconditional(),
            })
        })
        .collect();
    let stages: Vec<Value> = Stage::ALL
        .iter()
        .map(|st| {
            let p = st.params();
            json!({
                "name": st.name(),
                "level": st.level(),
                "title": st.title(),
                "description": st.description(),
                "evolve_min": p.evolve_min,
                "evolve_max": p.evolve_max,
                "evolve_random": p.evolve_random,
                "max_dwell": p.max_dwell,
                "bedtime": p.bedtime,
            })
        })
        .collect();
    let mut sprites = serde_json::Map::new();
    for s in Species::ALL {
        let mut poses = serde_json::Map::new();
        for pose in Pose::ALL {
            if let Some(sp) = vpet_sprites::sprite_exact(s, pose) {
                let px: String = (0..SPRITE_H)
                    .flat_map(|y| (0..SPRITE_W).map(move |x| (x, y)))
                    .map(|(x, y)| char::from_digit(sp.pixel(x, y) as u32, 16).unwrap())
                    .collect();
                poses.insert(pose.file_name().into(), Value::String(px));
            }
        }
        if !poses.is_empty() {
            sprites.insert(s.name().into(), Value::Object(poses));
        }
    }
    let palette: Vec<String> = PALETTE_RGB888.iter().map(|c| format!("#{c:06x}")).collect();
    to_json(&json!({
        "species": species,
        "edges": edges,
        "stages": stages,
        "palette": palette,
        "screen_bg": SCREEN_BG,
        "sprites": sprites,
        "wake_hour": vpet_core::config::WAKE_HOUR,
        "training_medium": vpet_core::config::TRAINING_MEDIUM,
        "training_high": vpet_core::config::TRAINING_HIGH,
    }))
}

fn to_json<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("serializable")
}

// ------------------------------------------------------------------ exports

thread_local! {
    static BRIDGE: RefCell<Bridge> = RefCell::new(Bridge::new(1, 0));
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static IN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn emit(s: String) -> u32 {
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = s.into_bytes();
        o.len() as u32
    })
}

fn input(len: u32) -> String {
    IN.with(|i| String::from_utf8_lossy(&i.borrow()[..len as usize]).into_owned())
}

fn with<R>(f: impl FnOnce(&mut Bridge) -> R) -> R {
    BRIDGE.with(|b| f(&mut b.borrow_mut()))
}

#[no_mangle]
pub extern "C" fn vpet_out_ptr() -> u32 {
    OUT.with(|o| o.borrow().as_ptr() as usize as u32)
}

/// Reserva `len` bytes de entrada y devuelve su dirección.
#[no_mangle]
pub extern "C" fn vpet_in_buf(len: u32) -> u32 {
    IN.with(|i| {
        let mut i = i.borrow_mut();
        i.clear();
        i.resize(len as usize, 0);
        i.as_ptr() as usize as u32
    })
}

#[no_mangle]
pub extern "C" fn vpet_new(seed: f64, now: f64) {
    with(|b| *b = Bridge::new(seed as u64, now as u64));
}

#[no_mangle]
pub extern "C" fn vpet_tick(now: f64) {
    with(|b| b.game.tick(now as u64));
}

/// 0 = A, 1 = B, 2 = C.
#[no_mangle]
pub extern "C" fn vpet_press(button: u32) {
    with(|b| b.press(button));
}

#[no_mangle]
pub extern "C" fn vpet_frame() {
    with(|b| b.game.frame());
}

#[no_mangle]
pub extern "C" fn vpet_render() -> u32 {
    emit(with(|b| b.render_json()))
}

#[no_mangle]
pub extern "C" fn vpet_debug_info() -> u32 {
    emit(with(|b| b.debug_info_json()))
}

#[no_mangle]
pub extern "C" fn vpet_codex() -> u32 {
    emit(with(|b| b.codex_json()))
}

#[no_mangle]
pub extern "C" fn vpet_static() -> u32 {
    emit(static_json())
}

#[no_mangle]
pub extern "C" fn vpet_save() -> u32 {
    emit(with(|b| b.save_json()))
}

/// Carga una partida JSON del búfer de entrada. Devuelve 1 si fue bien;
/// si no, 0 y el error queda en el búfer de salida (`vpet_out_len`).
#[no_mangle]
pub extern "C" fn vpet_load(len: u32) -> u32 {
    let json = input(len);
    match with(|b| b.load_json(&json)) {
        Ok(()) => 1,
        Err(e) => {
            emit(e);
            0
        }
    }
}

/// Aplica un `DebugCommand` en JSON (p. ej. `{"SetSpecies":"Vex"}`).
#[no_mangle]
pub extern "C" fn vpet_debug(len: u32) -> u32 {
    let json = input(len);
    match with(|b| b.debug_json(&json)) {
        Ok(()) => 1,
        Err(e) => {
            emit(e);
            0
        }
    }
}

/// Longitud del último contenido del búfer de salida.
#[no_mangle]
pub extern "C" fn vpet_out_len() -> u32 {
    OUT.with(|o| o.borrow().len() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_data_has_tree_and_art() {
        let v: Value = serde_json::from_str(&static_json()).unwrap();
        assert_eq!(v["species"].as_array().unwrap().len(), 14);
        assert_eq!(v["edges"].as_array().unwrap().len(), EDGE_COUNT);
        assert_eq!(v["palette"].as_array().unwrap().len(), 16);
        assert_eq!(v["sprites"]["Glint"]["idle0"].as_str().unwrap().len(), 1024);
        for species in Species::ALL {
            assert_eq!(v["species"][species.index() as usize]["has_art"], true);
            for pose in Pose::ALL {
                assert_eq!(
                    v["sprites"][species.name()][pose.file_name()]
                        .as_str()
                        .unwrap()
                        .len(),
                    1024
                );
            }
        }
        assert_eq!(v["stages"][2]["name"], "Proto");
        assert_eq!(v["stages"][2]["level"], 3);
        assert_eq!(v["stages"][2]["title"], "Prototipo");
    }

    #[test]
    fn debug_commands_and_save_roundtrip() {
        let mut b = Bridge::new(7, 8 * 3600);
        b.debug_json(r#"{"SetSpecies":"Vex"}"#).unwrap();
        b.debug_json(r#"{"SetRecord":{"battles":3,"wins":2}}"#)
            .unwrap();
        b.debug_json(r#""EvolveNow""#).unwrap();
        assert!(b.debug_json(r#"{"Nope":1}"#).is_err());
        let rs: Value = serde_json::from_str(&b.render_json()).unwrap();
        assert_eq!(rs["species"], "Null");
        assert_eq!(rs["battles"], 3);

        let saved = b.save_json();
        let mut c = Bridge::new(1, 0);
        c.load_json(&saved).unwrap();
        assert_eq!(c.render_json(), b.render_json());
        assert!(c.load_json("{}").is_err());
    }

    #[test]
    fn codex_reports_progress_for_current_species() {
        let mut b = Bridge::new(7, 8 * 3600);
        b.debug_json(r#"{"SetSpecies":"Aegis"}"#).unwrap();
        let v: Value = serde_json::from_str(&b.codex_json()).unwrap();
        assert_eq!(v["current"], "Aegis");
        assert_eq!(v["nodes"][Species::Sovereign.index() as usize], "Glimpsed");
        let edges = v["edges"].as_array().unwrap();
        assert_eq!(edges[11]["check"]["battles"], false);
        assert!(edges[0]["check"].is_null());
    }
}
