//! The generated MP galaxy's room (re/screens/start.md, ADR 0014): the original room's options (`Start_Init` exe
//! 0x5bfbf0, click handler 0x5c0120), its AI pick (exe 0x5bd6c0) and the start every machine builds itself
//! (`FRISSIT_Start` exe 0x5bc590 / `ReceiveStartData` 0x5bc9d0 → `InitNewGame(seed, 2, 0, 1)`).

use ig2_sim::game::new_game::{CustomGame, NewMpGalaxy, Side, StartData};
use ig2_sim::game::{Game, GameRules, Libc};
use serde::{Deserialize, Serialize};

use crate::snapshot::state_hash;

/// The room's empire slots (`ProgramPlayers` 8).
pub const SLOTS: u8 = 8;
/// The planet counts the room offers (ids 0x22..0x25: (id − 0x21)·20).
pub const PLANETS: [u8; 4] = [20, 40, 60, 80];
/// The most AI players (ids 0x2A..0x30: 0..=6).
pub const MAX_AIS: u8 = 6;

/// The host's options (re/screens/start.md §1; defaults = `Start_Init`'s).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GalaxyOptions {
    /// `HanyBolygo`: one of [`PLANETS`].
    pub planets: u8,
    /// `HanyGepiJatekos` as the host set it (the AI slots placed may be fewer: at most the free slots).
    pub ais: u8,
    /// `ProgramGalaxyShape`: 1 or 2.
    pub shape: u8,
    /// `MultiplayerBattleStatusz`: 0 space and ground in real time, 1 space only, 2 ground only, 3 neither.
    pub battle_status: u8,
    /// `OnlyServerCanModifyTime`.
    pub host_time: bool,
    /// Ours (ADR 0023, enhanced; off = the original): real-time space battles start with a formation phase for every
    /// human side (`RealTime::formation`).
    pub formation: bool,
    /// Ours (ADR 0026, enhanced; off = the original): a player whose empire dies stays and watches (`Game::spectators`).
    pub spectators: bool,
    /// Ours (ADR 0033, enhanced): the computer's level in each slot (empires 1..=8), the skirmish menu's 1 easy,
    /// 2 normal, 3 hard ([`nehezseg`]); all 1 = the original (`InitNewGame(seed, 2, 0, 1)`). Read for AI slots only.
    pub difficulty: [u8; 8],
    /// Ours (ADR 0045, enhanced; off = the original): the computer empires play the enhanced ruleset
    /// (`Game::enhanced_ai`).
    pub enhanced_ai: bool,
    /// Ours (ADR 0094, enhanced; off = the original): an empire with only allies left alive wins
    /// (`Game::alliance_victory`).
    pub alliance_victory: bool,
    /// Ours (ADR 0085 §4; `None` = the original): a custom game, the galaxy's planet count and seed and each seat's
    /// start values; the seats' holders, races and computer levels stay the room's.
    pub custom: Option<RoomCustom>,
}

impl Default for GalaxyOptions {
    fn default() -> Self {
        Self { planets: 40, ais: 2, shape: 1, battle_status: 0, host_time: false, formation: false, spectators: false, difficulty: [1; 8], enhanced_ai: false, alliance_victory: false, custom: None }
    }
}

/// A room's custom game (ADR 0085 §4): what the host sets beyond the room's own options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomCustom {
    /// `HanyBolygo`, `CUSTOM_PLANETS` (20..=150).
    pub planets: u8,
    /// `RandomInit`'s seed (in place of `FRISSIT_Start`'s).
    pub seed: u32,
    /// Empires 1..=8 (index 0 = empire 1).
    pub seats: [Seat; 8],
}

/// One seat's start values in a [`RoomCustom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub money: i32,
    /// 0..=3 (`ScirmishTalalmanyFejlesztes`'s levels).
    pub tech: u8,
    /// Start planets 1..=8.
    pub planets: u8,
    /// A computer's aggressiveness: 0 low, 1 normal (the original's), 2 high.
    pub aggression: u8,
    /// The start relation towards every other empire: 0 hostile, 1 neutral (the original's), 2 friendly.
    pub relation: u8,
}

/// The custom planet counts and start planets a room offers.
pub const CUSTOM_PLANETS: (u8, u8) = (20, 150);
pub const START_PLANETS: (u8, u8) = (1, 8);
/// The highest start money a room offers (the Custom game page's).
pub const MONEY_MAX: i32 = 1_000_000;

impl RoomCustom {
    /// Every seat with `seat`'s values.
    pub fn new(planets: u8, seed: u32, seat: Seat) -> Self {
        Self { planets, seed, seats: [seat; 8] }.clamped()
    }

    pub fn clamped(mut self) -> Self {
        self.planets = self.planets.clamp(CUSTOM_PLANETS.0, CUSTOM_PLANETS.1);
        for s in &mut self.seats {
            s.money = s.money.clamp(0, MONEY_MAX);
            s.tech = s.tech.min(3);
            s.planets = s.planets.clamp(START_PLANETS.0, START_PLANETS.1);
            s.aggression = s.aggression.min(2);
            s.relation = s.relation.min(2);
        }
        self
    }

    /// The sim's custom game for the room: `ais` the computer seats (the rest of 1..=8 out of the game until
    /// [`GalaxyStart::build`] makes the humans' seats human), `races` and `difficulty` the room's. The game's difficulty
    /// is the computers' mean level and the population the one whose original count comes nearest the first human's
    /// start planets (as the Custom game page's, `ig2-client::custom_game::Settings::custom`).
    pub fn game(&self, races: [u8; 8], ais: &[u8], difficulty: [u8; 8], first_human: u8) -> CustomGame {
        use ig2_sim::game::new_game::{skirmish_start_planets, Aggressiveness, CustomEmpire, StartRelation};
        let c = self.clamped();
        let planets = c.planets as i32;
        let levels: Vec<i32> = ais.iter().map(|&e| difficulty[(e as usize).clamp(1, 8) - 1].clamp(1, 3) as i32).collect();
        let mean = levels.iter().sum::<i32>() as f32 / levels.len().max(1) as f32;
        let me = c.seats[(first_human as usize).clamp(1, 8) - 1].planets as i32;
        let population = [2, 1, 3, 0].into_iter().min_by_key(|&p| (skirmish_start_planets(p, planets, ais.len() as i32) - me).abs()).unwrap_or(2);
        let empires = std::array::from_fn(|i| {
            let s = c.seats[i];
            let e = i as u8 + 1;
            let mut relations = [[StartRelation::Hostile, StartRelation::Neutral, StartRelation::Friendly][s.relation as usize]; 9];
            relations[i + 1] = StartRelation::Neutral;
            CustomEmpire {
                side: if ais.contains(&e) { Side::Computer } else { Side::Off },
                race: races[i],
                name: None,
                money: s.money,
                tech: s.tech as i32,
                planets: s.planets as i32,
                level: if ais.contains(&e) { nehezseg(difficulty[i]) } else { 0 },
                start: None,
                aggressiveness: [Aggressiveness::Low, Aggressiveness::Normal, Aggressiveness::High][s.aggression as usize],
                relations,
            }
        });
        CustomGame { seed: c.seed, ticks: c.seed, random_id: 1, planets, difficulty: (mean.round() as i32).clamp(1, 3), population, en: first_human.clamp(1, 8) as i32, drawn_opponents: None, empires }
    }
}

impl GalaxyOptions {
    /// Clamped to the room's ranges.
    pub fn clamped(self) -> Self {
        Self {
            planets: if PLANETS.contains(&self.planets) { self.planets } else { 40 },
            ais: self.ais.min(MAX_AIS),
            shape: self.shape.clamp(1, 2),
            battle_status: self.battle_status.min(3),
            host_time: self.host_time,
            formation: self.formation,
            spectators: self.spectators,
            difficulty: self.difficulty.map(|d| d.clamp(1, 3)),
            enhanced_ai: self.enhanced_ai,
            alliance_victory: self.alliance_victory,
            custom: self.custom.map(RoomCustom::clamped),
        }
    }
}

/// A room level's `Nehezseg` (the skirmish menu's mapping, `SetScirmishGameOptions` exe 0x503e80: 3, hard, is 4).
pub fn nehezseg(level: u8) -> i32 {
    if level >= 3 { 4 } else { level.max(1) as i32 }
}

/// The start of a generated galaxy as every member gets it (message 3's seed with message 2's room, ours with the
/// host's ticks and the start state's hash).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GalaxyStart {
    /// `RandomSeedNumber`: the host's `rand() % 0x7fff` after `srand(ticks)`.
    pub seed: u32,
    /// The host's `SDL_GetTicks()` for `NEWGAME_Diplomacy`'s reseed (shared: deviation 223).
    pub ticks: u32,
    pub options: GalaxyOptions,
    /// `PlayerFaj` of empires 1..=8 (index 0 = empire 1).
    pub races: [u8; 8],
    /// The AI empires (`BirodalomEl`).
    pub ais: Vec<u8>,
    /// `MultiplayerStartStory` (exe 0xF2148C, the host's; 0 = none): `FRISSIT_Start` (exe 0x5bc590) sends
    /// `Multi_Send(0x65)` right after `InitNewGame` and every peer's `MULTIGET_Story` runs `StartStory(id, 0)`; here
    /// [`GalaxyStart::build`] starts it at the same point on every machine.
    pub story: i32,
    /// Ours (ADR 0085): a custom game in place of the generated galaxy (its seed and ticks are this start's, its
    /// humans the room's).
    pub custom: Option<CustomGame>,
    /// [`state_hash`] of the built start state (the joiners check theirs against it).
    pub hash: u64,
}

/// `FRISSIT_Start`'s seed: `srand(ticks); rand() % 0x7fff`.
pub fn seed_from_ticks(ticks: u32) -> u32 {
    (Libc(ticks).rand() % 0x7fff) as u32
}

impl GalaxyStart {
    /// The host's start (the hash still 0: [`GalaxyStart::build`] fills it in).
    pub fn new(ticks: u32, options: GalaxyOptions, races: [u8; 8], ais: Vec<u8>) -> Self {
        Self { seed: seed_from_ticks(ticks), ticks, options, races, ais, story: 0, custom: None, hash: 0 }
    }

    /// The start state (spec §4): `Game::before_start`, `Game::start_mp_galaxy` with `host` (the host's empire) as
    /// `EN` and `humans`, `Game::start_multiplayer` (the canonical view, ADR 0007 §5) and `session` as libc, as
    /// `session::HostSession::start` does for a scenario.
    pub fn build<'r>(&self, data: &StartData, rules: &'r GameRules, host: u8, humans: &[u8], session: u64) -> Game<'r> {
        let mut races = vec![0u8; 19];
        for (i, r) in races.iter_mut().enumerate().skip(1) {
            *r = match i {
                1..=8 => self.races[i - 1],
                15 | 17 | 18 => 1,
                16 => 3,
                _ => i as u8,
            };
        }
        let cfg = NewMpGalaxy {
            seed: self.seed,
            ticks: self.ticks,
            planets: self.options.planets as i32,
            en: host as i32,
            humans: humans.iter().map(|&e| e as i32).collect(),
            alive: self.ais.iter().map(|&e| e as i32).collect(),
            speed: 4,
            shape: self.options.shape as i32,
            battle_status: self.options.battle_status as i32,
            server_time: self.options.host_time as i32,
            races,
            ai_difficulty: std::array::from_fn(|e| if (1..=8).contains(&e) { nehezseg(self.options.difficulty[e - 1]) } else { 0 }),
        };
        let mut game = Game::before_start(data, rules);
        if let Some(c) = &self.custom {
            let mut c = CustomGame { seed: self.seed, ticks: self.ticks, en: host as i32, ..c.clone() };
            for (i, e) in c.empires.iter_mut().enumerate() {
                if humans.contains(&(i as u8 + 1)) {
                    e.side = Side::Human;
                } else if e.side == Side::Human {
                    e.side = Side::Computer;
                }
            }
            game.start_custom(&c, data);
            // The room's switches `start_mp_galaxy` writes; the skirmish start has no others.
            let m = &mut game.state.mem;
            m.set_i32(0xBAE558, self.options.battle_status as i32);
            m.set_i32(0xBAE55C, self.options.host_time as i32);
        } else {
            game.start_mp_galaxy(&cfg, data);
        }
        game.start_multiplayer(host, humans);
        game.realtime.formation.on = self.options.formation;
        game.spectators = self.options.spectators;
        game.enhanced_ai = self.options.enhanced_ai;
        game.alliance_victory = self.options.alliance_victory;
        game.libc = Libc(session as u32);
        if self.story != 0 {
            game.story_start(self.story);
        }
        game
    }

    /// [`GalaxyStart::build`], the hash filled in (the host).
    pub fn build_hashed<'r>(&mut self, data: &StartData, rules: &'r GameRules, host: u8, humans: &[u8], session: u64) -> Game<'r> {
        let game = self.build(data, rules, host, humans, session);
        self.hash = state_hash(&game, &[]);
        game
    }
}

/// The AI pick (exe 0x5bd6c0): every slot in `free` (neither human nor closed) loses its AI, then `count` (at most
/// `free.len()`) of them are drawn at random, `draw(1..=n)` like `rndlog(1, 1, 8)` with redraws. Returns the AI slots.
pub fn pick_ais(free: &[u8], count: u8, mut draw: impl FnMut(u32) -> u32) -> Vec<u8> {
    let n = (count as usize).min(free.len());
    let mut ais = Vec::with_capacity(n);
    while ais.len() < n {
        let e = free[draw(free.len() as u32) as usize % free.len()];
        if !ais.contains(&e) {
            ais.push(e);
        }
    }
    ais.sort_unstable();
    ais
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_is_the_crt_rand_mod_0x7fff() {
        // MSVC `srand(1); rand()` = 41.
        assert_eq!(seed_from_ticks(1), 41);
        assert!(seed_from_ticks(0xdead_beef) < 0x7fff);
    }

    #[test]
    fn ai_pick_takes_at_most_the_free_slots() {
        let mut k = 0u32;
        let mut draw = |n: u32| {
            k = k.wrapping_mul(1103515245).wrapping_add(12345);
            (k >> 8) % n
        };
        assert_eq!(pick_ais(&[2, 3, 4], 6, &mut draw), vec![2, 3, 4]);
        let two = pick_ais(&[2, 3, 4, 5, 6, 7, 8], 2, &mut draw);
        assert_eq!(two.len(), 2);
        assert!(two[0] < two[1]);
        assert!(pick_ais(&[], 3, &mut draw).is_empty());
    }

    #[test]
    fn options_are_clamped() {
        let o = GalaxyOptions { planets: 33, ais: 9, shape: 0, battle_status: 7, host_time: true, formation: true, spectators: true, difficulty: [0, 1, 2, 3, 4, 9, 1, 1], enhanced_ai: true, alliance_victory: true, custom: None }.clamped();
        assert_eq!(o, GalaxyOptions { planets: 40, ais: 6, shape: 1, battle_status: 3, host_time: true, formation: true, spectators: true, difficulty: [1, 1, 2, 3, 3, 3, 1, 1], enhanced_ai: true, alliance_victory: true, custom: None });
        assert_eq!([1, 2, 3].map(nehezseg), [1, 2, 4]);
    }
}
