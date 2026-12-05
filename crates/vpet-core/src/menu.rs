// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Elementos navegables del menú y sus sub-opciones.

use crate::species::Stage;

/// Las 8 funciones del menú principal, en el orden en que A las recorre.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MenuItem {
    Status = 0,
    Feed = 1,
    Train = 2,
    Battle = 3,
    Clean = 4,
    Sleep = 5,
    Patch = 6,
    Ping = 7,
}

impl MenuItem {
    pub const ALL: [MenuItem; 8] = [
        MenuItem::Status,
        MenuItem::Feed,
        MenuItem::Train,
        MenuItem::Battle,
        MenuItem::Clean,
        MenuItem::Sleep,
        MenuItem::Patch,
        MenuItem::Ping,
    ];

    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Siguiente elemento (con vuelta al principio).
    pub fn next(self) -> MenuItem {
        MenuItem::ALL[(self.index() as usize + 1) % MenuItem::ALL.len()]
    }
}

/// Opciones de la pantalla Feed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeedOption {
    /// +1 Energía, +1 MB.
    Packet,
    /// +1 Estabilidad, +2 MB.
    Overclock,
}

impl FeedOption {
    pub fn toggle(self) -> FeedOption {
        match self {
            FeedOption::Packet => FeedOption::Overclock,
            FeedOption::Overclock => FeedOption::Packet,
        }
    }
}

/// Sectores de combate; cada uno enfrenta bots de la etapa homónima.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sector {
    Proto,
    Core,
    Alpha,
    Apex,
}

impl Sector {
    pub const ALL: [Sector; 4] = [Sector::Proto, Sector::Core, Sector::Alpha, Sector::Apex];

    pub fn next(self) -> Sector {
        match self {
            Sector::Proto => Sector::Core,
            Sector::Core => Sector::Alpha,
            Sector::Alpha => Sector::Apex,
            Sector::Apex => Sector::Proto,
        }
    }

    pub const fn stage(self) -> Stage {
        match self {
            Sector::Proto => Stage::Proto,
            Sector::Core => Stage::Core,
            Sector::Alpha => Stage::Alpha,
            Sector::Apex => Stage::Apex,
        }
    }
}

/// Número de páginas de la pantalla Status.
pub const STATUS_PAGES: u8 = 4;

/// Página de Status: 0 = edad/peso, 1 = Energía, 2 = Estabilidad, 3 = % victorias.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusPage {
    AgeWeight,
    Energy,
    Stability,
    WinRate,
}

impl StatusPage {
    pub fn from_index(i: u8) -> StatusPage {
        match i % STATUS_PAGES {
            0 => StatusPage::AgeWeight,
            1 => StatusPage::Energy,
            2 => StatusPage::Stability,
            _ => StatusPage::WinRate,
        }
    }

    pub fn next(self) -> StatusPage {
        StatusPage::from_index(self as u8 + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_cycles_through_eight_items() {
        let mut item = MenuItem::Status;
        for expected in MenuItem::ALL.iter().skip(1) {
            item = item.next();
            assert_eq!(item, *expected);
        }
        assert_eq!(item.next(), MenuItem::Status);
    }

    #[test]
    fn sectors_and_pages_wrap() {
        assert_eq!(Sector::Apex.next(), Sector::Proto);
        assert_eq!(StatusPage::WinRate.next(), StatusPage::AgeWeight);
        assert_eq!(FeedOption::Packet.toggle().toggle(), FeedOption::Packet);
    }
}
