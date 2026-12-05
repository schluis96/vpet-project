// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Entrada: exactamente 3 botones físicos.

/// Los tres botones del dispositivo.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    /// Navegar / ciclar opciones.
    A,
    /// Confirmar / ejecutar acción.
    B,
    /// Cancelar / volver.
    C,
}
