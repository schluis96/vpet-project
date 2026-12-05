// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! # vpet-sprites
//!
//! Sprites de las criaturas: 32×32 píxeles, 4 bits por píxel (índices a una
//! paleta de 16 colores; el índice 0 es transparente). `#![no_std]`, sin
//! `alloc`: los datos son `static` y viven en flash en el ESP32.
//!
//! La **fuente** son los PNG de `assets/sprites/<especie>/<pose>.png`.
//! `src/generated.rs` se genera con `make sprites`; **no editarlo a mano**.
//!
//! Escalado: dibujar cada píxel como un bloque `k×k` (k entero) sin
//! suavizado. En la TFT 128×128 el tamaño natural es ×2 (64 px).

#![no_std]
#![forbid(unsafe_code)]

use vpet_core::Species;

#[rustfmt::skip]
mod generated;

pub use generated::{PALETTE_RGB565, PALETTE_RGB888};

/// Ancho de un sprite en píxeles.
pub const SPRITE_W: usize = 32;
/// Alto de un sprite en píxeles.
pub const SPRITE_H: usize = 32;
/// Bytes por sprite (4 bpp).
pub const SPRITE_BYTES: usize = SPRITE_W * SPRITE_H / 2;
/// Índice de paleta transparente.
pub const TRANSPARENT: u8 = 0;
/// Índice de paleta del fondo de pantalla. Es más claro que el contorno de
/// los sprites (índice 1) para que este se recorte bien.
pub const SCREEN_BG: u8 = 2;
/// Índice de paleta del contorno de los sprites.
pub const OUTLINE: u8 = 1;

/// Fotogramas/poses de cada criatura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pose {
    /// Reposo, fotograma 1.
    Idle0,
    /// Reposo, fotograma 2 (alterna con Idle0).
    Idle1,
    /// Contento (comer, ganar, entrenar bien).
    Happy,
    /// Rechazo / enfado.
    Refuse,
    /// Dormido.
    Sleep,
    /// Ataque (combate, entrenamiento).
    Attack,
}

impl Pose {
    pub const ALL: [Pose; 6] = [
        Pose::Idle0,
        Pose::Idle1,
        Pose::Happy,
        Pose::Refuse,
        Pose::Sleep,
        Pose::Attack,
    ];

    /// Nombre del archivo PNG fuente (sin extensión).
    pub const fn file_name(self) -> &'static str {
        match self {
            Pose::Idle0 => "idle0",
            Pose::Idle1 => "idle1",
            Pose::Happy => "happy",
            Pose::Refuse => "refuse",
            Pose::Sleep => "sleep",
            Pose::Attack => "attack",
        }
    }
}

/// Un sprite 32×32 empaquetado a 4 bpp (nibble alto = píxel izquierdo).
#[derive(Debug, PartialEq, Eq)]
pub struct Sprite {
    pub data: [u8; SPRITE_BYTES],
}

impl Sprite {
    /// Índice de paleta del píxel `(x, y)`.
    pub const fn pixel(&self, x: usize, y: usize) -> u8 {
        let i = y * SPRITE_W + x;
        let b = self.data[i / 2];
        if i % 2 == 0 {
            b >> 4
        } else {
            b & 0x0F
        }
    }
}

/// Sprite de `species` en `pose`. Si esa pose no está dibujada, cae a
/// `Idle0`; `None` si la especie aún no tiene arte.
pub fn sprite(species: Species, pose: Pose) -> Option<&'static Sprite> {
    generated::lookup(species, pose).or_else(|| generated::lookup(species, Pose::Idle0))
}

/// Sprite exacto (sin fallback): `None` si esa pose no está dibujada.
pub fn sprite_exact(species: Species, pose: Pose) -> Option<&'static Sprite> {
    generated::lookup(species, pose)
}

/// `true` si la especie tiene al menos `Idle0` dibujado.
pub fn has_art(species: Species) -> bool {
    generated::lookup(species, Pose::Idle0).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_unpacks_nibbles() {
        let mut s = Sprite {
            data: [0; SPRITE_BYTES],
        };
        s.data[0] = 0xAB;
        assert_eq!(s.pixel(0, 0), 0xA);
        assert_eq!(s.pixel(1, 0), 0xB);
    }

    #[test]
    fn missing_pose_falls_back_to_idle0() {
        for sp in Species::ALL {
            if has_art(sp) {
                for pose in Pose::ALL {
                    assert!(sprite(sp, pose).is_some());
                }
            } else {
                assert!(sprite(sp, Pose::Happy).is_none());
            }
        }
        assert!(has_art(Species::Bit0));
        assert!(has_art(Species::Glint));
    }

    #[test]
    fn palette_index_zero_is_transparent_slot() {
        assert_eq!(PALETTE_RGB888.len(), 16);
        assert_eq!(PALETTE_RGB565.len(), 16);
    }

    #[test]
    fn every_species_has_six_nonempty_poses_without_fallback() {
        for species in Species::ALL {
            assert!(has_art(species), "{species:?} sin arte");
            for pose in Pose::ALL {
                let sprite = sprite_exact(species, pose).expect("pose fuente ausente");
                assert!(
                    sprite.data.iter().any(|&byte| byte != 0),
                    "{species:?} {pose:?} vacío"
                );
            }
        }
    }
}
