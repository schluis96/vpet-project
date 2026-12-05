// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Máquina de estados principal: tiempo, necesidades, menú y ciclo de vida.

use crate::battle::{self, Fighter};
use crate::codex::Codex;
use crate::config::*;
use crate::evolution::{self, EvoContext};
use crate::input::Button;
use crate::menu::{FeedOption, MenuItem, Sector, StatusPage};
use crate::render::{DeathCause, Event, PingCauses, RenderState, Screen};
use crate::rng::Rng;
use crate::species::{Species, Stage};
use crate::train::{TrainPress, TrainSession};

#[cfg(feature = "debug")]
pub mod debug;

/// Temporizador de una causa de Ping.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct PingTimer {
    since: Option<u64>,
    penalized: bool,
}

/// Estado de la criatura viva.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pet {
    species: Species,
    born_at: u64,
    stage_started_at: u64,
    /// Edad de etapa a partir de la cual se evalúa la evolución.
    evolve_at: u64,
    /// La ventana de evolución expiró sin cumplir condiciones.
    evolution_locked: bool,

    energy: u8,
    stability: u8,
    cache: u8,
    weight: u16,

    infected: bool,
    infected_since: u64,

    asleep: bool,
    lights_on: bool,

    stage_mistakes: u8,
    total_mistakes: u16,
    stage_trainings: u16,
    total_trainings: u16,
    battles: u32,
    wins: u32,

    energy_timer: u64,
    stability_timer: u64,
    cache_timer: u64,
    boot_progress: u8,
    pings: [PingTimer; 3],
}

impl Pet {
    fn new_bit0(now: u64) -> Pet {
        Pet {
            species: Species::Bit0,
            born_at: now,
            stage_started_at: now,
            evolve_at: BOOT_DURATION,
            evolution_locked: false,
            energy: MAX_GAUGE,
            stability: MAX_GAUGE,
            cache: 0,
            weight: Species::Bit0.base_weight(),
            infected: false,
            infected_since: 0,
            asleep: false,
            lights_on: true,
            stage_mistakes: 0,
            total_mistakes: 0,
            stage_trainings: 0,
            total_trainings: 0,
            battles: 0,
            wins: 0,
            energy_timer: 0,
            stability_timer: 0,
            cache_timer: 0,
            boot_progress: 0,
            pings: [PingTimer::default(); 3],
        }
    }

    fn evo_context(&self) -> EvoContext {
        EvoContext {
            stage_mistakes: self.stage_mistakes,
            stage_trainings: self.stage_trainings,
            battles: self.battles,
            wins: self.wins,
        }
    }

    fn add_weight(&mut self, mb: u16) {
        self.weight = self.weight.saturating_add(mb).min(MAX_WEIGHT);
    }

    fn burn_weight(&mut self, mb: u16) {
        self.weight = self
            .weight
            .saturating_sub(mb)
            .max(self.species.min_weight());
    }

    /// Stats de combate efectivos: base + Estabilidad/2 de ataque;
    /// sobrepeso (> 2x base) resta 2 de velocidad.
    fn fighter(&self) -> Fighter {
        let mut f = Fighter::bot(self.species);
        f.atk += (self.stability / 2) as u16;
        if self.weight > self.species.base_weight() * 2 {
            f.spd = f.spd.saturating_sub(2).max(1);
        }
        f
    }
}

/// Partida completa. Determinista: mismo `seed` + misma secuencia de
/// `tick`/`press`/`frame` ⇒ mismo resultado.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pet: Pet,
    screen: Screen,
    menu_cursor: Option<MenuItem>,
    rng: Rng,
    now: u64,
    codex: Codex,
    generation: u16,
    silenced: bool,
    event: Event,
    event_seq: u16,
}

impl Game {
    /// Nueva partida que arranca en Bit0 en el instante `now_secs`.
    ///
    /// `now_secs` es tiempo **local** en segundos (el frontend suma el
    /// desplazamiento de zona horaria); la hora del día se deriva de
    /// `now_secs % 86400`.
    pub fn new(seed: u64, now_secs: u64) -> Game {
        let mut codex = Codex::new();
        codex.record_obtained(Species::Bit0, 1);
        Game {
            pet: Pet::new_bit0(now_secs),
            screen: Screen::Main,
            menu_cursor: None,
            rng: Rng::new(seed),
            now: now_secs,
            codex,
            generation: 1,
            silenced: false,
            event: Event::None,
            event_seq: 0,
        }
    }

    /// Último instante simulado.
    pub fn now(&self) -> u64 {
        self.now
    }

    pub fn species(&self) -> Species {
        self.pet.species
    }

    /// Bitmask de especies descubiertas (persiste entre vidas).
    pub fn discovered_species(&self) -> u16 {
        self.codex.discovered
    }

    /// Códice persistente (especies obtenidas, rutas recorridas…).
    pub fn codex(&self) -> &Codex {
        &self.codex
    }

    pub fn is_discovered(&self, s: Species) -> bool {
        self.codex.is_discovered(s)
    }

    pub fn generation(&self) -> u16 {
        self.generation
    }

    pub fn is_dead(&self) -> bool {
        matches!(self.screen, Screen::Dead(_))
    }

    // ------------------------------------------------------------------ tiempo

    /// Avanza la simulación hasta `now_secs`. Saltos grandes se procesan en
    /// pasos de [`SIM_STEP`]. Un reloj que retrocede se ignora (el juego
    /// espera a que vuelva a superar el último instante simulado).
    pub fn tick(&mut self, now_secs: u64) {
        while self.now < now_secs {
            let dt = (now_secs - self.now).min(SIM_STEP);
            self.now += dt;
            self.step(dt);
        }
    }

    /// Avanza un frame de animación (minijuego Train). Lo llama el frontend
    /// a ritmo fijo (~20 Hz); no afecta al tiempo de juego.
    pub fn frame(&mut self) {
        if let Screen::Train(ref mut s) = self.screen {
            s.frame();
        }
    }

    fn step(&mut self, dt: u64) {
        if self.is_dead() {
            return;
        }
        let t = self.now;
        let params = self.pet.species.stage().params();

        // 1. Horario de sueño.
        if let Some(bed) = params.bedtime {
            let sleep_time = is_sleep_time(t, bed);
            if sleep_time && !self.pet.asleep {
                self.pet.asleep = true;
                self.emit(Event::FellAsleep);
            } else if !sleep_time && self.pet.asleep {
                self.pet.asleep = false;
                self.pet.lights_on = true;
                self.emit(Event::WokeUp);
            }
        }

        // 2. Decaimiento y caché (sólo despierto).
        if !self.pet.asleep {
            if tick_timer(&mut self.pet.energy_timer, dt, params.energy_decay) {
                self.pet.energy = self.pet.energy.saturating_sub(1);
            }
            if tick_timer(&mut self.pet.stability_timer, dt, params.stability_decay) {
                self.pet.stability = self.pet.stability.saturating_sub(1);
            }
            if tick_timer(&mut self.pet.cache_timer, dt, params.cache_interval) {
                self.pet.cache = (self.pet.cache + 1).min(MAX_GAUGE);
                if self.pet.cache >= MAX_GAUGE && !self.pet.infected {
                    self.pet.infected = true;
                    self.pet.infected_since = t;
                    self.emit(Event::Infected);
                }
            }
        }

        // 3. Pings y care_mistakes.
        self.update_pings();

        // 4. Fragmentación por infección.
        if self.pet.infected && t - self.pet.infected_since >= INFECTION_FATAL_AFTER {
            self.die(DeathCause::Fragmentation);
            return;
        }

        // 5. Evolución.
        if !self.pet.asleep {
            self.try_evolve();
        }

        // 6. Vejez.
        let params = self.pet.species.stage().params();
        if let Some(max) = params.max_dwell {
            if t - self.pet.stage_started_at >= max {
                self.die(DeathCause::OldAge);
            }
        }
    }

    fn ping_causes(&self) -> PingCauses {
        if self.is_dead() || self.pet.species.stage() == Stage::Bit {
            return PingCauses(0);
        }
        let p = &self.pet;
        let mut c = 0;
        if !p.asleep && p.energy == 0 {
            c |= PingCauses::HUNGER;
        }
        if !p.asleep && p.stability == 0 {
            c |= PingCauses::WEAK;
        }
        if p.asleep && p.lights_on {
            c |= PingCauses::SLEEP;
        }
        PingCauses(c)
    }

    fn update_pings(&mut self) {
        let causes = self.ping_causes();
        let t = self.now;
        let flags = [PingCauses::HUNGER, PingCauses::WEAK, PingCauses::SLEEP];
        let mut new_cause = false;
        let mut mistakes = 0u8;
        for (i, flag) in flags.iter().enumerate() {
            let timer = &mut self.pet.pings[i];
            if !causes.contains(*flag) {
                *timer = PingTimer::default();
                continue;
            }
            match timer.since {
                None => {
                    timer.since = Some(t);
                    new_cause = true;
                }
                Some(since) if !timer.penalized && t - since > PING_TIMEOUT => {
                    timer.penalized = true;
                    mistakes += 1;
                }
                _ => {}
            }
        }
        if new_cause {
            self.silenced = false;
        }
        self.pet.stage_mistakes = self.pet.stage_mistakes.saturating_add(mistakes);
        self.pet.total_mistakes = self.pet.total_mistakes.saturating_add(mistakes as u16);
    }

    fn try_evolve(&mut self) {
        let p = &self.pet;
        if p.evolution_locked {
            return;
        }
        let params = p.species.stage().params();
        if params.evolve_min.is_none() {
            return;
        }
        let age = self.now - p.stage_started_at;
        if age < p.evolve_at {
            return;
        }
        match evolution::evaluate_edge(p.species, &p.evo_context()) {
            Some(edge) => self.evolve_to(evolution::EDGES[edge].to, Some(edge)),
            None if age >= params.evolve_max => self.pet.evolution_locked = true,
            None => {}
        }
    }

    /// Cambia de especie. `edge` es la arista del árbol recorrida (None en debug).
    fn evolve_to(&mut self, next: Species, edge: Option<usize>) {
        let from = self.pet.species;
        let p = &mut self.pet;
        p.species = next;
        p.stage_started_at = self.now;
        p.stage_mistakes = 0;
        p.stage_trainings = 0;
        p.evolution_locked = false;
        p.weight = next.base_weight();
        p.pings = [PingTimer::default(); 3];
        let params = next.stage().params();
        p.evolve_at = match params.evolve_min {
            Some(min) if params.evolve_random => min + self.rng.below(params.evolve_max - min),
            Some(min) => min,
            None => 0,
        };
        if from == Species::Bit0 {
            p.energy = NEWBORN_ENERGY;
            p.stability = NEWBORN_STABILITY;
            p.energy_timer = 0;
            p.stability_timer = 0;
            p.cache_timer = 0;
            p.boot_progress = 0;
        }
        self.codex.record_obtained(next, self.generation);
        if let Some(e) = edge {
            self.codex.record_edge(e);
        }
        self.screen = Screen::Main;
        self.emit(Event::Evolved { from, to: next });
        self.update_pings();
    }

    fn die(&mut self, cause: DeathCause) {
        self.screen = Screen::Dead(cause);
        self.menu_cursor = None;
        self.emit(Event::Died(cause));
    }

    fn reboot(&mut self) {
        self.pet = Pet::new_bit0(self.now);
        self.screen = Screen::Main;
        self.menu_cursor = None;
        self.silenced = false;
        self.generation = self.generation.saturating_add(1);
        self.codex.record_obtained(Species::Bit0, self.generation);
        self.emit(Event::Rebooted);
    }

    fn emit(&mut self, e: Event) {
        self.event = e;
        self.event_seq = self.event_seq.wrapping_add(1);
    }

    // ------------------------------------------------------------------ entrada

    /// Procesa la pulsación de un botón.
    pub fn press(&mut self, button: Button) {
        match self.screen {
            Screen::Dead(_) => {
                if button == Button::B {
                    self.reboot();
                }
            }
            Screen::Main => self.press_main(button),
            Screen::Status { page } => match button {
                Button::A | Button::B => self.screen = Screen::Status { page: page.next() },
                Button::C => self.back(),
            },
            Screen::Feed { option } => match button {
                Button::A => {
                    self.screen = Screen::Feed {
                        option: option.toggle(),
                    }
                }
                Button::B => self.feed(option),
                Button::C => self.back(),
            },
            Screen::Train(session) => self.press_train(session, button),
            Screen::BattleSelect { sector } => match button {
                Button::A => {
                    self.screen = Screen::BattleSelect {
                        sector: sector.next(),
                    }
                }
                Button::B => self.fight(sector),
                Button::C => self.back(),
            },
            Screen::BattleResult { sector, .. } => match button {
                Button::A => {}
                Button::B => self.screen = Screen::BattleSelect { sector },
                Button::C => self.back(),
            },
            Screen::Ping => match button {
                Button::A => {}
                Button::B => {
                    self.silenced = true;
                    self.emit(Event::Silenced);
                }
                Button::C => self.back(),
            },
        }
        self.update_pings();
    }

    fn back(&mut self) {
        self.screen = Screen::Main;
    }

    fn press_main(&mut self, button: Button) {
        if self.pet.species.stage() == Stage::Bit {
            // Etapa Bit: sólo existe la compilación inicial.
            if button == Button::B {
                self.pet.boot_progress += 1;
                self.emit(Event::Compiling);
                if self.pet.boot_progress >= BOOT_COMPILE_STEPS {
                    self.evolve_to(Species::Glint, Some(0));
                }
            }
            return;
        }
        match button {
            Button::A => {
                self.menu_cursor = Some(self.menu_cursor.map_or(MenuItem::Status, MenuItem::next));
            }
            Button::B => {
                if let Some(item) = self.menu_cursor {
                    self.activate(item);
                }
            }
            Button::C => self.menu_cursor = None,
        }
    }

    fn refuse(&mut self) {
        self.emit(Event::Refused);
    }

    fn activate(&mut self, item: MenuItem) {
        let asleep = self.pet.asleep;
        let infected = self.pet.infected;
        match item {
            MenuItem::Status => {
                self.screen = Screen::Status {
                    page: StatusPage::AgeWeight,
                }
            }
            MenuItem::Feed if asleep => self.refuse(),
            MenuItem::Feed => {
                self.screen = Screen::Feed {
                    option: FeedOption::Packet,
                }
            }
            MenuItem::Train if asleep || infected => self.refuse(),
            MenuItem::Train => self.screen = Screen::Train(TrainSession::new(&mut self.rng)),
            MenuItem::Battle if asleep || infected || self.pet.species.stage() < Stage::Proto => {
                self.refuse()
            }
            MenuItem::Battle => {
                self.screen = Screen::BattleSelect {
                    sector: Sector::Proto,
                }
            }
            MenuItem::Clean => {
                self.pet.cache = 0;
                self.emit(Event::Cleaned);
            }
            MenuItem::Sleep => {
                self.pet.lights_on = !self.pet.lights_on;
                self.emit(if self.pet.lights_on {
                    Event::LightsOn
                } else {
                    Event::LightsOff
                });
            }
            MenuItem::Patch => {
                if self.pet.infected {
                    self.pet.infected = false;
                    self.emit(Event::Patched);
                } else {
                    self.emit(Event::NothingToPatch);
                }
            }
            MenuItem::Ping => self.screen = Screen::Ping,
        }
    }

    fn feed(&mut self, option: FeedOption) {
        match option {
            FeedOption::Packet if self.pet.energy >= MAX_GAUGE => self.refuse(),
            FeedOption::Packet => {
                self.pet.energy += 1;
                self.pet.add_weight(PACKET_MB);
                self.emit(Event::Ate);
            }
            FeedOption::Overclock => {
                self.pet.stability = (self.pet.stability + 1).min(MAX_GAUGE);
                self.pet.add_weight(OVERCLOCK_MB);
                self.emit(Event::Overclocked);
            }
        }
    }

    fn press_train(&mut self, mut session: TrainSession, button: Button) {
        if session.finished {
            if button != Button::A {
                self.back();
            }
            return;
        }
        match button {
            Button::A => return,
            Button::C => {
                self.back();
                self.emit(Event::TrainAborted);
                return;
            }
            Button::B => {}
        }
        let result = session.press(&mut self.rng);
        self.screen = Screen::Train(session);
        match result {
            Some(TrainPress::Hit) => self.emit(Event::TrainHit),
            Some(TrainPress::Miss) => self.emit(Event::TrainMiss),
            Some(TrainPress::Finished { passed: true, .. }) => {
                let p = &mut self.pet;
                p.stability = (p.stability + 1).min(MAX_GAUGE);
                p.burn_weight(TRAIN_MB);
                p.stage_trainings = p.stage_trainings.saturating_add(1);
                p.total_trainings = p.total_trainings.saturating_add(1);
                self.emit(Event::TrainSuccess);
            }
            Some(TrainPress::Finished { passed: false, .. }) => self.emit(Event::TrainFail),
            None => {}
        }
    }

    fn fight(&mut self, sector: Sector) {
        if self.pet.energy == 0 {
            self.refuse();
            return;
        }
        let enemy = battle::pick_opponent(sector, &mut self.rng);
        let outcome = battle::simulate(self.pet.fighter(), Fighter::bot(enemy), &mut self.rng);
        let p = &mut self.pet;
        p.energy -= 1;
        p.burn_weight(BATTLE_MB);
        p.battles = p.battles.saturating_add(1);
        if outcome.won {
            p.wins = p.wins.saturating_add(1);
        }
        self.codex.record_battle(p.species, outcome.won);
        self.screen = Screen::BattleResult { sector, outcome };
        self.emit(if outcome.won {
            Event::BattleWon
        } else {
            Event::BattleLost
        });
    }

    // ------------------------------------------------------------------ salida

    /// Snapshot de todo lo que el frontend necesita para pintar.
    pub fn render(&self) -> RenderState {
        let p = &self.pet;
        let ping = self.ping_causes();
        let win_rate = p.evo_context().win_pct() as u8;
        let tod = self.now % DAY;
        RenderState {
            screen: self.screen,
            menu_cursor: self.menu_cursor,
            species: p.species,
            stage: p.species.stage(),
            age_days: ((self.now - p.born_at) / DAY).min(u16::MAX as u64) as u16,
            weight_mb: p.weight,
            energy: p.energy,
            stability: p.stability,
            cache: p.cache,
            infected: p.infected,
            asleep: p.asleep,
            lights_on: p.lights_on,
            ping,
            alert_sound: ping.any() && !self.silenced,
            battles: p.battles,
            wins: p.wins,
            win_rate,
            stage_trainings: p.stage_trainings,
            stage_mistakes: p.stage_mistakes,
            boot_progress: p.boot_progress,
            boot_total: BOOT_COMPILE_STEPS,
            discovered_species: self.codex.discovered,
            generation: self.generation,
            hour: (tod / HOUR) as u8,
            minute: ((tod % HOUR) / MINUTE) as u8,
            event: self.event,
            event_seq: self.event_seq,
        }
    }
}

/// `true` si la hora local de `t` cae en el horario de sueño.
fn is_sleep_time(t: u64, bedtime: u8) -> bool {
    let hour = ((t % DAY) / HOUR) as u8;
    hour >= bedtime || hour < WAKE_HOUR
}

/// Acumula `dt`; devuelve `true` (y descuenta) cuando se cumple `interval`.
/// `interval == 0` desactiva el temporizador.
fn tick_timer(timer: &mut u64, dt: u64, interval: u64) -> bool {
    if interval == 0 {
        return false;
    }
    *timer += dt;
    if *timer >= interval {
        *timer -= interval;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_window_wraps_midnight() {
        let h = |x: u64| x * HOUR;
        assert!(!is_sleep_time(h(12), 21));
        assert!(is_sleep_time(h(21), 21));
        assert!(is_sleep_time(h(23), 21));
        assert!(is_sleep_time(h(3), 21));
        assert!(!is_sleep_time(h(8), 21));
        assert!(is_sleep_time(DAY * 5 + h(22), 21));
    }

    #[test]
    fn timer_fires_every_interval() {
        let mut t = 0;
        let fires = (0..10).filter(|_| tick_timer(&mut t, 60, 300)).count();
        assert_eq!(fires, 2);
        assert!(!tick_timer(&mut t, 1_000, 0));
    }

    #[test]
    fn weight_never_drops_below_species_minimum() {
        let mut p = Pet::new_bit0(0);
        p.species = Species::Vex;
        p.weight = Species::Vex.min_weight() + 1;
        p.burn_weight(10);
        assert_eq!(p.weight, Species::Vex.min_weight());
        p.add_weight(u16::MAX);
        assert_eq!(p.weight, MAX_WEIGHT);
    }
}
