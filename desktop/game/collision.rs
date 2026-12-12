use super::{BOARD, Bullet, Defeat, Game, Kind, Map, SHOT, STEP, Sound, TILE, Tank};

pub(super) fn overlap(
    x: f32,
    y: f32,
    size: f32,
    other_x: f32,
    other_y: f32,
    other_size: f32,
) -> bool {
    x < other_x + other_size && x + size > other_x && y < other_y + other_size && y + size > other_y
}

// Rectangles are half-open: touching a tile edge is legal. Clamp projectiles at the board edge.
fn cells(x: f32, y: f32, size: f32) -> impl Iterator<Item = (usize, usize)> {
    let range = move |p: f32| {
        // Adding the width in f32 can round a small overlap back to the tile edge.
        let end = (f64::from(p) + f64::from(size)) / f64::from(TILE);
        ((p / TILE).floor() as i32).max(0)..(end.ceil() as i32).min(13)
    };
    range(y).flat_map(move |r| range(x).map(move |c| (c as usize, r as usize)))
}
pub(super) fn can_occupy(map: &Map, x: f32, y: f32) -> bool {
    x >= 0.0
        && y >= 0.0
        && x + TILE <= BOARD
        && y + TILE <= BOARD
        && !cells(x, y, TILE).any(|(c, r)| matches!(map[r][c], 1 | 2 | 3 | 9))
}

fn advance(b: &mut Bullet, map: &mut Map, ending: &mut Option<(Defeat, u16)>) {
    let (dx, dy) = b.dir.delta();
    b.x += dx as f32 * b.speed * STEP;
    b.y += dy as f32 * b.speed * STEP;
    if b.x + SHOT <= 0.0 || b.x >= BOARD || b.y + SHOT <= 0.0 || b.y >= BOARD {
        b.alive = false;
        return;
    }
    for (c, r) in cells(b.x, b.y, SHOT) {
        let tile = &mut map[r][c];
        match *tile {
            1 => *tile = 0,
            2 => {
                if b.power >= 2 {
                    *tile = 0;
                }
            }
            9 => {
                *tile = 8;
                ending.get_or_insert((Defeat::BaseDestroyed, 90));
            }
            _ => continue,
        }
        b.alive = false;
        break;
    }
}

impl Game {
    pub(super) fn resolve_bullets(&mut self) {
        let mut shots = std::mem::take(&mut self.bullets);
        for shot in &mut shots {
            advance(shot, &mut self.map, &mut self.ending);
            if !shot.alive {
                self.impact(shot);
            }
        }
        for i in 0..shots.len() {
            let (left, right) = shots.split_at_mut(i + 1);
            let a = &mut left[i];
            if !a.alive {
                continue;
            }
            if let Some(b) = right
                .iter_mut()
                .find(|b| b.alive && b.enemy != a.enemy && overlap(a.x, a.y, SHOT, b.x, b.y, SHOT))
            {
                a.alive = false;
                b.alive = false;
                self.impact(a);
            }
        }
        for b in shots.iter_mut().filter(|b| b.alive) {
            let target = if b.enemy {
                Some(&mut self.player)
            } else {
                self.enemies
                    .iter_mut()
                    .find(|t| t.alive && overlap(b.x, b.y, SHOT, t.x, t.y, TILE))
            };
            let Some(t) = target else {
                continue;
            };
            if !t.alive || !overlap(b.x, b.y, SHOT, t.x, t.y, TILE) {
                continue;
            }
            b.alive = false;
            if t.invulnerable <= 0.0 {
                t.hp -= 1;
            }
            if t.hp > 0 {
                self.impact(b);
                continue;
            }
            t.alive = false;
            let (kind, bonus, x, y) = (t.kind, t.bonus, t.x, t.y);
            self.effects_at(x + TILE / 2.0, y + TILE / 2.0, TILE);
            self.events.push(Sound::Explosion);
            if kind == Kind::Player {
                self.lives -= 1;
                self.events.push(Sound::LifeLost);
                if self.lives > 0 {
                    self.player = Tank::spawn(Kind::Player, self.take_id(), 4, 12);
                } else {
                    self.ending.get_or_insert((Defeat::LivesExhausted, 90));
                }
            } else {
                let index = kind.score_index();
                self.kills[index] += 1;
                self.score += (index as u32 + 1) * 100;
                if bonus {
                    self.spawn_pickup();
                }
            }
        }
        shots.retain(|b| b.alive);
        self.bullets = shots;
    }
    fn impact(&mut self, b: &Bullet) {
        self.effects_at(b.x + SHOT / 2.0, b.y + SHOT / 2.0, SHOT);
        self.events.push(Sound::Hit);
    }
}
