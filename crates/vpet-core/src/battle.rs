// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Combate local contra bots (Battle / "Enlace").
//!
//! Simulación por rondas, determinista dado el [`Rng`]. Cada ronda ataca
//! primero el más rápido. Probabilidad de impacto:
//! `75% + 5% * (spd_atacante - spd_defensor)`, limitada a 40..=95%.
//! Daño: `atk * mult / 4` con mult 5 (ventaja), 4 (neutral) o 3 (desventaja),
//! mínimo 1.

use crate::config::BATTLE_MAX_ROUNDS;
use crate::menu::Sector;
use crate::rng::Rng;
use crate::species::{Attribute, Species};

/// Un combatiente ya resuelto (stats efectivos).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fighter {
    pub species: Species,
    pub attribute: Attribute,
    pub hp: u16,
    pub atk: u16,
    pub spd: u16,
}

impl Fighter {
    /// Bot con las stats base de su especie.
    pub fn bot(species: Species) -> Fighter {
        let b = species.base_stats();
        Fighter {
            species,
            attribute: species.attribute(),
            hp: b.hp,
            atk: b.atk,
            spd: b.spd,
        }
    }
}

/// Resultado de un combate.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BattleOutcome {
    pub won: bool,
    pub enemy: Species,
    pub player_hp: u16,
    pub player_max_hp: u16,
    pub enemy_hp: u16,
    pub enemy_max_hp: u16,
    pub rounds: u8,
}

/// Daño de un golpe aplicando el triángulo de tipos.
pub fn damage(atk: u16, attacker: Attribute, defender: Attribute) -> u16 {
    let mult = if attacker.beats(defender) {
        5
    } else if defender.beats(attacker) {
        3
    } else {
        4
    };
    (atk * mult / 4).max(1)
}

/// Probabilidad (%) de impactar.
pub fn hit_chance(attacker_spd: u16, defender_spd: u16) -> u8 {
    let diff = attacker_spd as i32 - defender_spd as i32;
    (75 + 5 * diff).clamp(40, 95) as u8
}

/// Elige el bot rival de un sector.
pub fn pick_opponent(sector: Sector, rng: &mut Rng) -> Species {
    let pool = Species::of_stage(sector.stage());
    pool[rng.below(pool.len() as u64) as usize]
}

fn strike(att: &Fighter, def: &Fighter, def_hp: &mut u16, rng: &mut Rng) {
    if rng.chance(hit_chance(att.spd, def.spd)) {
        *def_hp = def_hp.saturating_sub(damage(att.atk, att.attribute, def.attribute));
    }
}

/// Simula un combate completo.
pub fn simulate(player: Fighter, enemy: Fighter, rng: &mut Rng) -> BattleOutcome {
    let mut php = player.hp;
    let mut ehp = enemy.hp;
    let player_first = player.spd >= enemy.spd;
    let mut rounds = 0;
    while rounds < BATTLE_MAX_ROUNDS && php > 0 && ehp > 0 {
        rounds += 1;
        if player_first {
            strike(&player, &enemy, &mut ehp, rng);
            if ehp > 0 {
                strike(&enemy, &player, &mut php, rng);
            }
        } else {
            strike(&enemy, &player, &mut php, rng);
            if php > 0 {
                strike(&player, &enemy, &mut ehp, rng);
            }
        }
    }
    let won = if ehp == 0 {
        true
    } else if php == 0 {
        false
    } else {
        // Tiempo agotado: gana quien conserve mayor % de HP (empate = bot).
        (php as u32) * (enemy.hp as u32) > (ehp as u32) * (player.hp as u32)
    };
    BattleOutcome {
        won,
        enemy: enemy.species,
        player_hp: php,
        player_max_hp: player.hp,
        enemy_hp: ehp,
        enemy_max_hp: enemy.hp,
        rounds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Attribute::*;

    #[test]
    fn damage_applies_triangle() {
        assert_eq!(damage(8, Protocol, Glitch), 10);
        assert_eq!(damage(8, Glitch, Protocol), 6);
        assert_eq!(damage(8, Firewall, Firewall), 8);
        assert_eq!(damage(1, Glitch, Protocol), 1);
    }

    #[test]
    fn hit_chance_is_clamped() {
        assert_eq!(hit_chance(5, 5), 75);
        assert_eq!(hit_chance(50, 1), 95);
        assert_eq!(hit_chance(1, 50), 40);
    }

    #[test]
    fn stronger_fighter_wins_most_and_sim_is_deterministic() {
        let strong = Fighter::bot(Species::Archon);
        let weak = Fighter::bot(Species::Vex);
        let mut rng = Rng::new(9);
        let wins = (0..100)
            .filter(|_| simulate(strong, weak, &mut rng).won)
            .count();
        assert!(wins >= 95, "wins = {wins}");

        let a = simulate(strong, weak, &mut Rng::new(5));
        let b = simulate(strong, weak, &mut Rng::new(5));
        assert_eq!(a, b);
    }

    #[test]
    fn type_advantage_matters_between_equals() {
        // Mismas stats, distinto atributo: el que tiene ventaja gana más.
        let mut a = Fighter::bot(Species::Krait); // Protocol 16/6/6
        let mut b = Fighter::bot(Species::Wraith); // Glitch 16/6/6
        a.spd = 6;
        b.spd = 6;
        let mut rng = Rng::new(11);
        let wins = (0..200).filter(|_| simulate(a, b, &mut rng).won).count();
        assert!(wins > 120, "wins = {wins}");
    }

    #[test]
    fn opponents_come_from_sector_stage() {
        let mut rng = Rng::new(2);
        for sector in Sector::ALL {
            for _ in 0..20 {
                assert_eq!(pick_opponent(sector, &mut rng).stage(), sector.stage());
            }
        }
    }
}
