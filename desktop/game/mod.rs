//! Deterministic, fixed-step Battle City simulation. Positions are in board pixels.
mod ai;
mod collision;
#[cfg(test)]
mod tests;

use crate::levels::LEVELS;

pub const TILE: f32 = 32.0;
pub const STEP: f32 = 1.0 / 60.0;
// Allow for accumulated rounding error in repeated 1.6-pixel steps.
const LANE_TOLERANCE: f32 = TILE / 4.0 + 0.001;
const BOARD: f32 = 13.0 * TILE;
const SHOT: f32 = 8.0;
type Map = [[u8; 13]; 13];

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }
    fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Kind {
    Player,
    Basic,
    Fast,
    Power,
    Armor,
}
impl Kind {
    fn speed(self) -> f32 {
        match self {
            Self::Player | Self::Power => 96.0,
            Self::Fast => 128.0,
            Self::Basic | Self::Armor => 64.0,
        }
    }
    fn score_index(self) -> usize {
        match self {
            Self::Basic => 0,
            Self::Fast => 1,
            Self::Power => 2,
            Self::Armor => 3,
            Self::Player => unreachable!("only opponents count toward the tally"),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Phase {
    Playing,
    StageClear,
    GameOver,
    Complete,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Defeat {
    BaseDestroyed,
    LivesExhausted,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Power {
    Star,
    Tank,
    Helmet,
    Bomb,
    Shovel,
    Clock,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Sound {
    Shoot,
    EnemyShoot,
    Hit,
    Explosion,
    Appear,
    Pickup,
    LifeLost,
    StageClear,
    GameOver,
}

#[derive(Clone, Debug)]
pub struct Tank {
    pub x: f32,
    pub y: f32,
    pub dir: Dir,
    pub kind: Kind,
    pub hp: u8,
    pub level: u8,
    pub invulnerable: f32,
    pub alive: bool,
    pub bonus: bool,
    id: u32,
    cooldown: f32,
    think: f32,
    patrol_hold: f32,
    mode: ai::Mode,
    slide: f32,
}
impl Tank {
    fn spawn(kind: Kind, id: u32, col: usize, row: usize) -> Self {
        let player = kind == Kind::Player;
        Self {
            x: col as f32 * TILE,
            y: row as f32 * TILE,
            kind,
            id,
            dir: if player { Dir::Up } else { Dir::Down },
            hp: if kind == Kind::Armor { 4 } else { 1 },
            invulnerable: if player { 2.0 } else { 1.0 },
            cooldown: if player { 0.0 } else { 0.9 },
            level: 0,
            alive: true,
            bonus: false,
            think: 0.0,
            patrol_hold: 0.5,
            mode: ai::Mode::Patrol,
            slide: 0.0,
        }
    }
    fn cell(&self) -> (i32, i32) {
        (
            ((self.x + TILE / 2.0) / TILE) as i32,
            ((self.y + TILE / 2.0) / TILE) as i32,
        )
    }
    fn advance(&mut self, map: &Map, input: Option<Dir>) {
        if !self.alive {
            return;
        }
        self.cooldown = (self.cooldown - STEP).max(0.0);
        self.invulnerable = (self.invulnerable - STEP).max(0.0);
        let (c, r) = self.cell();
        if input.is_some() && map[r as usize][c as usize] == 5 {
            self.slide = 0.18;
        } else {
            self.slide = (self.slide - STEP).max(0.0);
        }
        let Some(dir) = input.or_else(|| (self.slide > 0.0).then_some(self.dir)) else {
            return;
        };
        self.dir = dir;
        let (dx, dy) = dir.delta();
        let distance = self.kind.speed() * STEP;
        let x = self.x + dx as f32 * distance;
        let y = self.y + dy as f32 * distance;
        if collision::can_occupy(map, x, y) {
            self.x = x;
            self.y = y;
            return;
        }
        // At a clear entrance, spend part of this step aligning across the lane.
        // Rounding along the travel axis can move a turning tank backwards.
        let (shift_x, shift_y) = if dir.horizontal() {
            (0.0, r as f32 * TILE - self.y)
        } else {
            (c as f32 * TILE - self.x, 0.0)
        };
        let offset = shift_x.abs() + shift_y.abs();
        if offset > 0.0
            && offset <= LANE_TOLERANCE
            && collision::can_occupy(map, x + shift_x, y + shift_y)
        {
            let forward = (distance - offset).max(0.0);
            self.x += shift_x.clamp(-distance, distance) + dx as f32 * forward;
            self.y += shift_y.clamp(-distance, distance) + dy as f32 * forward;
            return;
        }
        // Stop exactly against the edge, even when the tick crosses it.
        let edge = |p: f32, d: i32| {
            if d > 0 {
                (p / TILE).floor() * TILE
            } else if d < 0 {
                (p / TILE).ceil() * TILE
            } else {
                p
            }
        };
        let (x, y) = (edge(x, dx), edge(y, dy));
        if collision::can_occupy(map, x, y) {
            self.x = x;
            self.y = y;
        }
        self.slide = 0.0;
    }
    fn fire(&mut self, bullets: &mut Vec<Bullet>) -> bool {
        let enemy = self.kind != Kind::Player;
        let limit = if enemy { 1 } else { 2 };
        if !self.alive
            || self.cooldown > 0.0
            || bullets.iter().filter(|b| b.owner == self.id).count() >= limit
        {
            return false;
        }
        let (dx, dy) = self.dir.delta();
        bullets.push(Bullet {
            x: self.x + TILE / 2.0 + dx as f32 * TILE / 2.0 - SHOT / 2.0,
            y: self.y + TILE / 2.0 + dy as f32 * TILE / 2.0 - SHOT / 2.0,
            dir: self.dir,
            enemy,
            power: if self.kind == Kind::Power || self.level >= 3 {
                2
            } else {
                1
            },
            speed: if matches!(self.kind, Kind::Fast | Kind::Power) {
                320.0
            } else {
                240.0
            },
            owner: self.id,
            alive: true,
        });
        self.cooldown = if enemy { 0.9 } else { 0.25 };
        true
    }
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub dir: Dir,
    pub power: u8,
    pub enemy: bool,
    speed: f32,
    owner: u32,
    alive: bool,
}
pub struct Explosion {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub ttl: f32,
}
#[derive(Clone, Copy)]
pub struct Pickup {
    pub x: f32,
    pub y: f32,
    pub kind: Power,
    pub lifetime: f32,
}

struct Rng(u64);
impl Rng {
    fn index(&mut self, limit: usize) -> usize {
        // SplitMix64 accepts every seed (including zero).
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((n ^ (n >> 31)) % limit as u64) as usize
    }
}

pub struct Game {
    pub stage: usize,
    pub map: Map,
    pub player: Tank,
    pub enemies: Vec<Tank>,
    pub bullets: Vec<Bullet>,
    pub explosions: Vec<Explosion>,
    pub pickup: Option<Pickup>,
    pub phase: Phase,
    pub lives: u32,
    pub score: u32,
    pub kills: [u32; 4],
    pub spawned: usize,
    pub freeze: f32,
    pub shovel: f32,
    pub elapsed: f32,
    pub events: Vec<Sound>,
    rng: Rng,
    next_id: u32,
    spawn_cursor: usize,
    spawn_ticks: u16,
    bonus_indices: [usize; 4],
    // During fortification, None marks a tile still waiting for a tank to leave.
    fort_original: [Option<u8>; FORT_CELLS.len()],
    ending: Option<(Defeat, u16)>,
    clear_ticks: u16,
}

const FORT_CELLS: [(usize, usize); 5] = [(5, 11), (6, 11), (7, 11), (5, 12), (7, 12)];

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            stage: 0,
            map: LEVELS[0].map,
            player: Tank::spawn(Kind::Player, 0, 4, 12),
            enemies: Vec::new(),
            bullets: Vec::new(),
            explosions: Vec::new(),
            pickup: None,
            phase: Phase::Playing,
            lives: 3,
            score: 0,
            kills: [0; 4],
            spawned: 0,
            freeze: 0.0,
            shovel: 0.0,
            elapsed: 0.0,
            events: Vec::new(),
            rng: Rng(seed),
            next_id: 1,
            spawn_cursor: 0,
            spawn_ticks: 0,
            bonus_indices: [0; 4],
            fort_original: [None; FORT_CELLS.len()],
            ending: None,
            clear_ticks: 0,
        };
        game.roll_bonus();
        game
    }

    fn roll_bonus(&mut self) {
        let mut indices: [usize; 20] = std::array::from_fn(|i| i);
        for i in 0..self.bonus_indices.len() {
            let picked = i + self.rng.index(indices.len() - i);
            indices.swap(i, picked);
            self.bonus_indices[i] = indices[i];
        }
    }
    fn take_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn next_stage(&mut self) {
        if self.stage + 1 == LEVELS.len() {
            self.phase = Phase::Complete;
            return;
        }
        self.stage += 1;
        self.map = LEVELS[self.stage].map;
        self.phase = Phase::Playing;
        self.player = Tank::spawn(Kind::Player, self.take_id(), 4, 12);
        self.enemies.clear();
        self.bullets.clear();
        self.explosions.clear();
        self.pickup = None;
        self.freeze = 0.0;
        self.shovel = 0.0;
        self.fort_original.fill(None);
        self.spawned = 0;
        self.spawn_cursor = 0;
        self.spawn_ticks = 0;
        self.ending = None;
        self.roll_bonus();
    }
    pub fn defeat_reason(&self) -> Option<Defeat> {
        self.ending.map(|(reason, _)| reason)
    }

    pub fn step(&mut self, direction: Option<Dir>, fire: bool) {
        self.events.clear();
        match self.phase {
            Phase::GameOver | Phase::Complete => return,
            Phase::StageClear => {
                self.clear_ticks -= 1;
                if self.clear_ticks == 0 {
                    self.next_stage();
                }
                return;
            }
            Phase::Playing => {}
        }
        self.elapsed += STEP;
        self.player.advance(&self.map, direction);
        if fire && self.player.fire(&mut self.bullets) {
            self.events.push(Sound::Shoot);
        }
        self.spawn();
        if self.freeze <= 0.0 {
            for enemy in &mut self.enemies {
                let (dir, fire) = ai::intent(&self.map, enemy, &self.player, &mut self.rng);
                enemy.advance(&self.map, Some(dir));
                if fire && enemy.fire(&mut self.bullets) {
                    self.events.push(Sound::EnemyShoot);
                }
            }
        }
        self.freeze = (self.freeze - STEP).max(0.0);
        self.tick_fort();
        self.resolve_bullets();
        self.tick_pickup();
        self.enemies.retain(|e| e.alive);
        self.explosions.retain_mut(|e| {
            e.ttl -= STEP;
            e.ttl > 0.0
        });
        if let Some((_, ticks)) = self.ending.as_mut() {
            *ticks = ticks.saturating_sub(1);
            if *ticks == 0 {
                self.phase = Phase::GameOver;
                self.events.push(Sound::GameOver);
            }
        } else if self.spawned == LEVELS[self.stage].queue.len() && self.enemies.is_empty() {
            self.phase = Phase::StageClear;
            self.clear_ticks = 240;
            self.events.push(Sound::StageClear);
        }
    }

    fn tank_on_tile(&self, col: usize, row: usize) -> bool {
        let (x, y) = (col as f32 * TILE, row as f32 * TILE);
        self.enemies
            .iter()
            .chain(std::iter::once(&self.player))
            .any(|t| t.alive && collision::overlap(x, y, TILE, t.x, t.y, TILE))
    }

    fn spawn(&mut self) {
        if self.spawned == LEVELS[self.stage].queue.len() {
            return;
        }
        if self.spawn_ticks > 0 {
            self.spawn_ticks -= 1;
            if self.spawn_ticks > 0 {
                return;
            }
        }
        self.spawn_ticks = 180;
        if self.enemies.len() >= 4 {
            return;
        }
        for offset in 0..3 {
            let index = (self.spawn_cursor + offset) % 3;
            let col = [0, 6, 12][index];
            if !collision::can_occupy(&self.map, col as f32 * TILE, 0.0)
                || self.tank_on_tile(col, 0)
            {
                continue;
            }
            self.spawn_cursor = (index + 1) % 3;
            let kind = LEVELS[self.stage].queue[self.spawned];
            let mut tank = Tank::spawn(kind, self.take_id(), col, 0);
            tank.bonus = self.bonus_indices.contains(&self.spawned);
            self.enemies.push(tank);
            self.spawned += 1;
            break;
        }
    }

    fn spawn_pickup(&mut self) {
        if self.pickup.is_some() {
            return;
        }
        let valid = |c: usize, r: usize| {
            matches!(self.map[r][c], 0 | 4 | 5)
                && !(r == 0 && matches!(c, 0 | 6 | 12))
                && !(r == 12 && matches!(c, 4 | 8))
                && (c.abs_diff(6).max(r.abs_diff(12)) >= 2)
        };
        let options: Vec<_> = (0..13)
            .flat_map(|r| (0..13).map(move |c| (c, r)))
            .filter(|&(c, r)| valid(c, r))
            .collect();
        if options.is_empty() {
            return;
        }
        let (c, r) = options[self.rng.index(options.len())];
        let kind = [
            Power::Star,
            Power::Tank,
            Power::Helmet,
            Power::Bomb,
            Power::Shovel,
            Power::Clock,
        ][self.rng.index(6)];
        self.pickup = Some(Pickup {
            x: c as f32 * TILE,
            y: r as f32 * TILE,
            kind,
            lifetime: 10.0,
        });
        self.events.push(Sound::Appear);
    }

    fn tick_pickup(&mut self) {
        let Some(mut p) = self.pickup.take() else {
            return;
        };
        p.lifetime -= STEP;
        if p.lifetime <= 0.0 {
            return;
        }
        if !self.player.alive
            || !collision::overlap(p.x, p.y, TILE, self.player.x, self.player.y, TILE)
        {
            self.pickup = Some(p);
            return;
        }
        self.score += 500;
        self.events.push(Sound::Pickup);
        self.effects_at(p.x + TILE / 2.0, p.y + TILE / 2.0, SHOT);
        match p.kind {
            Power::Star => self.player.level = (self.player.level + 1).min(3),
            Power::Tank => self.lives += 1,
            Power::Helmet => self.player.invulnerable = 10.0,
            Power::Clock => self.freeze = 10.0,
            Power::Bomb => {
                for e in self.enemies.drain(..).filter(|e| e.alive) {
                    self.kills[e.kind.score_index()] += 1;
                    self.explosions.push(Explosion {
                        x: e.x,
                        y: e.y,
                        size: TILE,
                        ttl: 0.3,
                    });
                }
            }
            Power::Shovel => {
                // A new pickup can rebuild a breach. Keep the original terrain
                // for any steel that survived the previous activation.
                for (i, &(c, r)) in FORT_CELLS.iter().enumerate() {
                    if self.map[r][c] != 2 {
                        self.fort_original[i] = None;
                    }
                }
                self.shovel = 15.0;
                self.fortify_free_tiles();
            }
        }
    }

    fn fortify_free_tiles(&mut self) {
        for (i, &(c, r)) in FORT_CELLS.iter().enumerate() {
            if self.fort_original[i].is_none() && !self.tank_on_tile(c, r) {
                self.fort_original[i] = Some(self.map[r][c]);
                self.map[r][c] = 2;
            }
        }
    }

    fn tick_fort(&mut self) {
        if self.shovel <= 0.0 {
            return;
        }
        self.shovel = (self.shovel - STEP).max(0.0);
        if self.shovel > 0.0 {
            self.fortify_free_tiles();
            return;
        }
        for (i, &(c, r)) in FORT_CELLS.iter().enumerate() {
            if let Some(original) = self.fort_original[i].take()
                && self.map[r][c] == 2
            {
                self.map[r][c] = original;
            }
        }
    }
    fn effects_at(&mut self, cx: f32, cy: f32, size: f32) {
        self.explosions.push(Explosion {
            x: cx - size / 2.0,
            y: cy - size / 2.0,
            size,
            ttl: 0.3,
        });
    }
}
