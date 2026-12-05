// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Constantes de balance del juego.
//!
//! Todas las duraciones están en **segundos** de reloj externo (el que se
//! pasa a [`crate::Game::tick`]). Cambiar un valor aquí implica actualizar
//! `docs/GDD.md`.

/// Un minuto en segundos.
pub const MINUTE: u64 = 60;
/// Una hora en segundos.
pub const HOUR: u64 = 60 * MINUTE;
/// Un día en segundos.
pub const DAY: u64 = 24 * HOUR;

/// Paso máximo de simulación. `tick` trocea saltos grandes de tiempo en pasos
/// de este tamaño para que la recuperación tras horas apagado sea exacta.
pub const SIM_STEP: u64 = MINUTE;

/// Valor máximo de los medidores Energía, Estabilidad y Caché.
pub const MAX_GAUGE: u8 = 4;

/// Energía/Estabilidad con las que nace Glint al salir de Bit0.
pub const NEWBORN_ENERGY: u8 = 2;
/// Ver [`NEWBORN_ENERGY`].
pub const NEWBORN_STABILITY: u8 = 2;

/// Duración máxima de la etapa Bit antes de compilar sola.
pub const BOOT_DURATION: u64 = 10 * MINUTE;
/// Pulsaciones de B necesarias para completar la compilación inicial.
pub const BOOT_COMPILE_STEPS: u8 = 5;

/// Un Ping ignorado más de este tiempo genera +1 care_mistake.
pub const PING_TIMEOUT: u64 = 20 * MINUTE;

/// Una infección sin parchear durante este tiempo fragmenta (mata) a la criatura.
pub const INFECTION_FATAL_AFTER: u64 = 6 * HOUR;

/// Hora local (0-23) a la que todas las etapas despiertan.
pub const WAKE_HOUR: u8 = 8;

/// MB que añade un Paquete de datos.
pub const PACKET_MB: u16 = 1;
/// MB que añade un Overclock.
pub const OVERCLOCK_MB: u16 = 2;
/// MB que quema un entrenamiento exitoso.
pub const TRAIN_MB: u16 = 2;
/// MB que quema un combate.
pub const BATTLE_MB: u16 = 1;
/// Peso máximo representable.
pub const MAX_WEIGHT: u16 = 999;

/// Intentos por sesión del minijuego Train.
pub const TRAIN_ATTEMPTS: u8 = 5;
/// Aciertos necesarios para que la sesión sea un éxito.
pub const TRAIN_HITS_TO_PASS: u8 = 3;
/// Posiciones de la barra de sincronización (0..TRAIN_BAR_LEN).
pub const TRAIN_BAR_LEN: u8 = 16;
/// Anchura de la zona de sincronización.
pub const TRAIN_ZONE_LEN: u8 = 4;

/// Entrenamientos exitosos en la etapa para nivel "medio".
pub const TRAINING_MEDIUM: u16 = 3;
/// Entrenamientos exitosos en la etapa para nivel "alto".
pub const TRAINING_HIGH: u16 = 8;

/// Combates acumulados necesarios para pasar de Core a Alpha.
pub const BATTLES_FOR_ALPHA: u32 = 15;
/// Combates acumulados necesarios para pasar de Alpha a Apex.
pub const BATTLES_FOR_APEX: u32 = 30;

/// Rondas máximas de un combate antes de decidir por % de HP restante.
pub const BATTLE_MAX_ROUNDS: u8 = 30;
