//! Atlas-free pixel sprites. All coordinates are in the original 416-point arena.
use super::pixels::{Color, Pixels, RED, WHITE, YELLOW};
use crate::game::{Dir, Game, Kind, Power};

const FLOOR: Color = 0x161e19;
const SHADOW: Color = 0x252821;
const HULL: [&[u8]; 16] = [
    b".......hh.......",
    b".......hh.......",
    b".sss...hl...sss.",
    b".lms...hl...sml.",
    b".sms.ddhhdd.sms.",
    b".lms.mmmmmm.sml.",
    b".sms.mhllhm.sms.",
    b".lms.mlhmlm.sml.",
    b".sms.mlhmhm.sms.",
    b".lms.mhhhhm.sml.",
    b".sms.dmmmmd.sms.",
    b".lms.hhhhhm.sml.",
    b".sms.dddddm.sms.",
    b".lms........sml.",
    b".sss........sss.",
    b"................",
];
const EAGLE: [&[u8]; 12] = [
    b"l..........l",
    b"ll........ll",
    b"lhl..ll..lhl",
    b".lhlllhllhl.",
    b".llhhlhhlhl.",
    b"..lhhhhhlh..",
    b"...llhhll...",
    b"....lhhl....",
    b"...hllllh...",
    b"..hh.ll.hh..",
    b".hh..ll..hh.",
    b".....hh.....",
];

fn sprite(
    p: &mut Pixels<'_>,
    x: f64,
    y: f64,
    unit: f64,
    dir: Dir,
    pixels: &[&[u8]],
    palette: &[(u8, Color)],
) {
    let n = pixels.len();
    for &(ink, color) in palette {
        for (iy, row) in pixels.iter().enumerate() {
            let mut ix = 0;
            while ix < row.len() {
                if row[ix] != ink {
                    ix += 1;
                    continue;
                }
                let start = ix;
                while ix < row.len() && row[ix] == ink {
                    ix += 1;
                }
                let len = ix - start;
                let (sx, sy, w, h) = match dir {
                    Dir::Up => (start, iy, len, 1),
                    Dir::Right => (n - 1 - iy, start, 1, len),
                    Dir::Down => (n - ix, n - 1 - iy, len, 1),
                    Dir::Left => (iy, n - ix, 1, len),
                };
                p.span(
                    x + sx as f64 * unit,
                    y + sy as f64 * unit,
                    w as f64 * unit,
                    h as f64 * unit,
                );
            }
        }
        p.flush(color);
    }
}

pub(super) fn tank(
    p: &mut Pixels<'_>,
    x: f64,
    y: f64,
    size: f64,
    dir: Dir,
    kind: Kind,
    flash: bool,
) {
    let (light, middle, dark) = match kind {
        Kind::Player => (0xffe48b, 0xe6b647, 0x9d722b),
        Kind::Basic => (0xf1f1e6, 0xbabfb0, 0x737e6e),
        Kind::Fast => (0xffda94, 0xdf8f42, 0x94562e),
        Kind::Power => (0xc5ddd9, 0x82a7ae, 0x516775),
        Kind::Armor => (0xf0b9e4, 0xb877ae, 0x815783),
    };
    let highlight = if flash { WHITE } else { light };
    sprite(
        p,
        x,
        y,
        size / 16.,
        dir,
        &HULL,
        &[
            (b's', SHADOW),
            (b'd', dark),
            (b'm', middle),
            (b'h', highlight),
            (b'l', middle),
        ],
    );
}

pub(super) fn tile(p: &mut Pixels<'_>, x: f64, y: f64, size: f64, code: u8, phase: usize) {
    let u = size / 32.;
    let mut block =
        |a: f64, b: f64, w: f64, h: f64, c: Color| p.fill(x + a * u, y + b * u, w * u, h * u, c);
    match code {
        1 => {
            block(0., 0., 32., 32., 0x472e23);
            for (row, offset) in [0, 8, 0, 8].iter().copied().enumerate() {
                for start in [-16, 0, 16] {
                    let left = (start + offset).max(0);
                    let right = (start + offset + if size < 32. { 14 } else { 15 }).min(32);
                    if right > left {
                        block(
                            f64::from(left),
                            row as f64 * 8.,
                            f64::from(right - left),
                            6.,
                            0xb75d3b,
                        );
                        block(
                            f64::from(left),
                            row as f64 * 8.,
                            f64::from(right - left),
                            2.,
                            0xd28452,
                        );
                    }
                }
            }
        }
        2 => {
            block(0., 0., 32., 32., 0x47554f);
            for dx in [0., 16.] {
                for dy in [0., 16.] {
                    block(dx + 1., dy + 1., 14., 14., 0x91a7a3);
                    block(dx + 1., dy + 1., 14., 2., 0xc1cdc0);
                    block(dx + 1., dy + 3., 2., 10., 0xa8b9ae);
                    block(dx + 10., dy + 10., 2., 2., 0x6b827d);
                }
            }
        }
        3 => {
            block(0., 0., 32., 32., 0x2d586c);
            for (a, b) in [(2., 5.), (16., 18.), (4., 27.)] {
                let a = a + (phase % 2) as f64 * 2.;
                block(a, b, 8., 2., 0x6095a1);
                block(a + 6., b - 2., 5., 2., 0x457d90);
            }
        }
        4 => {
            block(0., 0., 32., 32., 0x2d5638);
            for (a, b) in [
                (2., 4.),
                (17., 2.),
                (10., 14.),
                (24., 14.),
                (1., 24.),
                (18., 25.),
            ] {
                block(a, b + 3., 7., 3., 0x477543);
                block(a + 2., b, 2., 6., 0x77a65b);
                block(a + 5., b + 1., 2., 4., 0x5a8850);
            }
        }
        5 => {
            block(0., 0., 32., 32., 0x91bdc2);
            for (a, b) in [(3., 10.), (17., 25.), (20., 8.)] {
                block(a, b, 6., 2., 0xc9ddd7);
                block(a + 4., b - 2., 5., 2., 0xc9ddd7);
            }
        }
        8 | 9 => {
            block(0., 0., 32., 32., 0x32392a);
            block(1., 1., 30., 2., 0x566141);
            let (light, dark) = if code == 9 {
                (0xffdb71, 0xb88940)
            } else {
                (0x898e7e, 0x56594d)
            };
            sprite(
                p,
                x + 4. * u,
                y + 4. * u,
                2. * u,
                Dir::Up,
                &EAGLE,
                &[(b'l', light), (b'h', dark)],
            );
        }
        _ => {}
    }
}

pub(super) fn arena(p: &mut Pixels<'_>, game: &Game, x: f64, y: f64) {
    p.fill(x, y, 416., 416., FLOOR);
    let wave = (game.elapsed * 3.) as usize;
    for (r, row) in game.map.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v != 0 && v != 4 {
                tile(p, x + c as f64 * 32., y + r as f64 * 32., 32., v, wave);
            }
        }
    }
    for t in std::iter::once(&game.player).chain(&game.enemies) {
        if !t.alive {
            continue;
        }
        let tx = x + f64::from(t.x.round());
        let ty = y + f64::from(t.y.round());
        let pulse = (game.elapsed * 8.) as usize % 2 == 1;
        tank(p, tx, ty, 32., t.dir, t.kind, pulse && t.bonus);
        if pulse && t.invulnerable > 0. {
            for (dx, dy) in [(0., 0.), (26., 0.), (0., 30.), (26., 30.)] {
                p.fill(tx + dx, ty + dy, 6., 2., 0xb0e5de);
            }
        }
    }
    for b in &game.bullets {
        let bx = x + f64::from(b.x.round());
        let by = y + f64::from(b.y.round());
        p.fill(bx, by, 8., 8., if b.power > 1 { 0xabf1e8 } else { WHITE });
        let (dx, dy) = match b.dir {
            Dir::Up => (3., 8.),
            Dir::Down => (3., -2.),
            Dir::Left => (8., 3.),
            Dir::Right => (-2., 3.),
        };
        p.fill(bx + dx, by + dy, 2., 2., if b.enemy { RED } else { YELLOW });
    }
    for e in &game.explosions {
        let cx = x + f64::from(e.x + e.size * 0.5);
        let cy = y + f64::from(e.y + e.size * 0.5);
        let radius = f64::from(e.size) * (1. - f64::from(e.ttl / 0.3).clamp(0., 1.)) * 0.5 + 3.;
        p.fill(cx - radius, cy - 2., radius * 2., 4., RED);
        p.fill(cx - 2., cy - radius, 4., radius * 2., YELLOW);
        p.fill(cx - 3., cy - 3., 6., 6., WHITE);
    }
    for (r, row) in game.map.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v == 4 {
                tile(p, x + c as f64 * 32., y + r as f64 * 32., 32., v, wave);
            }
        }
    }
    if let Some(item) = &game.pickup
        && (item.lifetime > 3. || ((game.elapsed * 6.) as u32).is_multiple_of(2))
    {
        pickup(p, x + f64::from(item.x), y + f64::from(item.y), item.kind);
    }
}

pub(super) fn power_details(power: Power) -> (&'static str, &'static str, Color) {
    match power {
        Power::Star => ("STAR", "*", YELLOW),
        Power::Tank => ("EXTRA LIFE", "+", 0x9bd780),
        Power::Helmet => ("SHIELD", "H", 0x9ce0ee),
        Power::Bomb => ("BOMB", "B", RED),
        Power::Shovel => ("FORTIFY", "S", 0xe89453),
        Power::Clock => ("FREEZE", "C", 0xbbc9e0),
    }
}

fn pickup(p: &mut Pixels<'_>, x: f64, y: f64, power: Power) {
    let (_, symbol, color) = power_details(power);
    p.fill(x + 2., y + 2., 28., 28., 0xf2d077);
    p.fill(x + 4., y + 4., 24., 24., 0x28352c);
    if matches!(power, Power::Star) {
        p.fill(x + 14., y + 6., 4., 17., color);
        p.fill(x + 6., y + 12., 20., 5., color);
        p.fill(x + 10., y + 17., 12., 4., color);
        p.fill(x + 8., y + 21., 5., 4., color);
        p.fill(x + 19., y + 21., 5., 4., color);
    } else {
        p.centered(x + 16., y + 9., 2., symbol, color);
    }
}

pub(super) fn preview(p: &mut Pixels<'_>, x: f64, y: f64) {
    let map = &crate::levels::LEVELS[0].map;
    let size = 20.;
    p.fill(x, y, 260., 260., FLOOR);
    for (r, row) in map.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            if v != 0 {
                tile(p, x + c as f64 * size, y + r as f64 * size, size, v, 0);
            }
        }
    }
    for (c, r, dir, kind) in [
        (4, 10, Dir::Up, Kind::Player),
        (6, 2, Dir::Down, Kind::Basic),
        (10, 4, Dir::Left, Kind::Fast),
    ] {
        tank(
            p,
            x + f64::from(c) * size,
            y + f64::from(r) * size,
            size,
            dir,
            kind,
            false,
        );
    }
}
