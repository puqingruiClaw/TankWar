use super::{BOARD, Dir, Kind, Map, Rng, STEP, TILE, Tank};

type Cell = (i32, i32);
const DIRECTIONS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Patrol,
    Chase,
    AttackBase,
    Retreat,
}

fn adjacent((c, r): Cell, dir: Dir) -> Option<Cell> {
    let (dc, dr) = dir.delta();
    let next = (c + dc, r + dr);
    ((0..13).contains(&next.0) && (0..13).contains(&next.1)).then_some(next)
}
fn tile(map: &Map, (c, r): Cell) -> u8 {
    map[r as usize][c as usize]
}
fn distance(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}
fn corner(tank: &Tank) -> Cell {
    ((tank.x / TILE) as i32, (tank.y / TILE) as i32)
}

// The original AI probes the center of the next tile; actual movement still
// checks the full tank against terrain and the board boundary.
fn can_step(map: &Map, tank: &Tank, dir: Dir) -> bool {
    let (dc, dr) = dir.delta();
    let x = tank.x + dc as f32 * TILE;
    let y = tank.y + dr as f32 * TILE;
    if x < 0.0 || y < 0.0 || x + TILE > BOARD || y + TILE > BOARD {
        return false;
    }
    let col = ((x + TILE / 2.0) / TILE) as usize;
    let row = ((y + TILE / 2.0) / TILE) as usize;
    matches!(map[row][col], 0 | 4 | 5)
}

fn line_of_fire(map: &Map, mut from: Cell, dir: Dir, target: Cell) -> bool {
    while let Some(next) = adjacent(from, dir) {
        if next == target {
            return true;
        }
        if matches!(tile(map, next), 1 | 2 | 9) {
            return false;
        }
        from = next;
    }
    false
}

fn choose_direction(map: &Map, enemy: &Tank, player: &Tank, rng: &mut Rng) -> Dir {
    if enemy.mode != Mode::Patrol {
        let (c, r) = corner(enemy);
        let (tc, tr) = if enemy.mode == Mode::AttackBase {
            (6, 12)
        } else {
            corner(player)
        };
        let (mut dc, mut dr) = (tc - c, tr - r);
        if enemy.mode == Mode::Retreat {
            dc = -dc;
            dr = -dr;
        }
        let horizontal = match dc.cmp(&0) {
            std::cmp::Ordering::Less => Some(Dir::Left),
            std::cmp::Ordering::Greater => Some(Dir::Right),
            std::cmp::Ordering::Equal => None,
        };
        let vertical = match dr.cmp(&0) {
            std::cmp::Ordering::Less => Some(Dir::Up),
            std::cmp::Ordering::Greater => Some(Dir::Down),
            std::cmp::Ordering::Equal => None,
        };
        let preferred = if dc.abs() >= dr.abs() {
            [horizontal, vertical]
        } else {
            [vertical, horizontal]
        };
        if let Some(dir) = preferred
            .into_iter()
            .flatten()
            .find(|&dir| can_step(map, enemy, dir))
        {
            return dir;
        }
    }
    // Shuffle the three alternatives only when the preferred axes fail.
    let mut choices: Vec<_> = DIRECTIONS.into_iter().filter(|&d| d != enemy.dir).collect();
    for i in (1..choices.len()).rev() {
        choices.swap(i, rng.index(i + 1));
    }
    choices
        .into_iter()
        .find(|&dir| can_step(map, enemy, dir))
        .unwrap_or(enemy.dir)
}

pub(super) fn intent(map: &Map, enemy: &mut Tank, player: &Tank, rng: &mut Rng) -> (Dir, bool) {
    enemy.think -= STEP;
    enemy.patrol_hold -= STEP;
    let dir = if enemy.think <= 0.0 {
        enemy.think = 0.5;
        enemy.mode = if enemy.invulnerable > 0.0 {
            Mode::Patrol
        } else if matches!(enemy.kind, Kind::Power | Kind::Armor) && enemy.hp == 1 {
            Mode::Retreat
        } else if player.alive && distance(enemy.cell(), player.cell()) <= 5 {
            Mode::Chase
        } else if map[12][6] == 9 {
            Mode::AttackBase
        } else {
            Mode::Patrol
        };
        choose_direction(map, enemy, player, rng)
    } else if enemy.mode == Mode::Patrol && enemy.patrol_hold <= 0.0 {
        enemy.patrol_hold = 0.5;
        choose_direction(map, enemy, player, rng)
    } else {
        enemy.dir
    };
    let from = enemy.cell();
    let fire = enemy.cooldown <= 0.0
        && ((player.alive && line_of_fire(map, from, dir, corner(player)))
            || (map[12][6] == 9 && line_of_fire(map, from, dir, (6, 12)))
            || (enemy.mode == Mode::Patrol && rng.index(5) == 0));
    (dir, fire)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chase_uses_the_larger_axis_and_checks_secondary_direction_before_wandering() {
        let mut map = [[0; 13]; 13];
        let mut enemy = Tank::spawn(Kind::Basic, 1, 5, 5);
        enemy.invulnerable = 0.0;
        let player = Tank::spawn(Kind::Player, 0, 7, 6);
        let mut rng = Rng(13);
        assert_eq!(intent(&map, &mut enemy, &player, &mut rng).0, Dir::Right);
        assert_eq!(enemy.mode, Mode::Chase);
        map[5][6] = 1;
        enemy.think = 0.0;
        assert_eq!(intent(&map, &mut enemy, &player, &mut rng).0, Dir::Down);
    }

    #[test]
    fn an_attack_on_the_base_needs_a_clear_line_of_fire() {
        let mut map = [[2; 13]; 13];
        map[10][6] = 0;
        map[12][6] = 9;
        let mut enemy = Tank::spawn(Kind::Basic, 1, 6, 10);
        enemy.invulnerable = 0.0;
        enemy.cooldown = 0.0;
        let player = Tank::spawn(Kind::Player, 0, 0, 0);
        let mut rng = Rng(13);
        for (barrier, fire) in [(1, false), (2, false), (3, true), (0, true)] {
            map[11][6] = barrier;
            assert_eq!(
                intent(&map, &mut enemy, &player, &mut rng),
                (Dir::Down, fire)
            );
            assert_eq!(enemy.mode, Mode::AttackBase);
        }
        enemy.cooldown = 0.1;
        assert!(!intent(&map, &mut enemy, &player, &mut rng).1);
    }
}
