//! Native arcade display. Drawing and hit-testing share one letterboxed coordinate space.
mod battle;
mod pixels;

use crate::game::{Defeat, Dir, Kind, Phase, Power};
use crate::levels::LEVELS;
use crate::session::{Action, Screen, Session};
use objc2_app_kit::NSGraphicsContext;
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSPoint, NSRect};
use pixels::{BG, Color, EDGE, GREEN, INK, PANEL, Pixels, RED, SUB, WHITE, YELLOW};

const WIDTH: f64 = 800.;
const HEIGHT: f64 = 520.;

#[derive(Clone, Copy)]
struct Area(f64, f64, f64, f64);
impl Area {
    fn contains(self, x: f64, y: f64) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
}

const SOUND: Area = Area(650., 8., 123., 31.);
const BACK: Area = Area(28., 468., 120., 34.);
const CLEAR: Area = Area(569., 468., 203., 34.);
const PRIMARY: Area = Area(220., 300., 172., 38.);
const SECONDARY: Area = Area(408., 300., 172., 38.);
const SUBMIT: Area = Area(295., 344., 210., 40.);
fn menu_area(index: usize) -> Area {
    Area(38., 238. + index as f64 * 48., 366., 41.)
}

fn viewport(bounds: NSRect) -> (f64, f64, f64) {
    let scale = (bounds.size.width / WIDTH).min(bounds.size.height / HEIGHT);
    (
        scale,
        bounds.origin.x + (bounds.size.width - WIDTH * scale) / 2.,
        bounds.origin.y + (bounds.size.height - HEIGHT * scale) / 2.,
    )
}

pub fn draw(bounds: NSRect, state: &Session) {
    let Some(native) = NSGraphicsContext::currentContext() else {
        return;
    };
    let cg = native.CGContext();
    let (scale, x, y) = viewport(bounds);
    if scale <= 0. {
        return;
    }
    CGContext::save_g_state(Some(&cg));
    let mut p = Pixels::new(&cg);
    p.fill(
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.width,
        bounds.size.height,
        INK,
    );
    CGContext::translate_ctm(Some(&cg), x, y);
    CGContext::scale_ctm(Some(&cg), scale, scale);
    CGContext::clip_to_rect(Some(&cg), pixels::rect(0., 0., WIDTH, HEIGHT));
    CGContext::set_should_antialias(Some(&cg), false);
    p.fill(0., 0., WIDTH, HEIGHT, BG);
    match state.screen {
        Screen::Menu => menu(&mut p, state),
        Screen::Help => help(&mut p, state),
        Screen::Leaderboard => leaderboard(&mut p, state),
        Screen::Play | Screen::Paused | Screen::NameEntry => play(&mut p, state),
    }
    if let Some(message) = state.notice.as_deref() {
        let width = pixels::width(message, 1.5) + 20.;
        p.fill(400. - width / 2., 491., width, 24., PANEL);
        p.centered(400., 497., 1.5, message, YELLOW);
    }
    CGContext::restore_g_state(Some(&cg));
}

pub fn hit_test(bounds: NSRect, point: NSPoint, state: &Session) -> Option<Action> {
    let (scale, offset_x, offset_y) = viewport(bounds);
    if scale <= 0. {
        return None;
    }
    let x = (point.x - offset_x) / scale;
    let y = (point.y - offset_y) / scale;
    if SOUND.contains(x, y) && !matches!(state.screen, Screen::Menu | Screen::NameEntry) {
        return Some(Action::Mute);
    }
    match state.screen {
        Screen::Menu => (0..4)
            .find(|&i| menu_area(i).contains(x, y))
            .map(Action::MenuItem),
        Screen::Help if BACK.contains(x, y) => Some(Action::Back),
        Screen::Leaderboard if state.confirm_clear => {
            if PRIMARY.contains(x, y) {
                Some(Action::Clear)
            } else if SECONDARY.contains(x, y) {
                Some(Action::CancelClear)
            } else {
                None
            }
        }
        Screen::Leaderboard if BACK.contains(x, y) => Some(Action::Back),
        Screen::Leaderboard if CLEAR.contains(x, y) && !state.profile.scores.is_empty() => {
            Some(Action::Clear)
        }
        Screen::Paused if PRIMARY.contains(x, y) => Some(Action::Resume),
        Screen::Paused if SECONDARY.contains(x, y) => Some(Action::Back),
        Screen::Play
            if matches!(state.game.phase, Phase::GameOver | Phase::Complete)
                && PRIMARY.contains(x, y) =>
        {
            Some(Action::Restart)
        }
        Screen::Play
            if matches!(state.game.phase, Phase::GameOver | Phase::Complete)
                && SECONDARY.contains(x, y) =>
        {
            Some(Action::Back)
        }
        Screen::NameEntry if SUBMIT.contains(x, y) => Some(Action::Submit),
        _ => None,
    }
}

fn button(p: &mut Pixels<'_>, a: Area, label: &str, primary: bool) {
    let (bg, fg) = if primary {
        (YELLOW, INK)
    } else {
        (EDGE, WHITE)
    };
    p.fill(a.0, a.1, a.2, a.3, bg);
    p.centered(a.0 + a.2 / 2., a.1 + (a.3 - 14.) / 2., 2., label, fg);
}

fn header(p: &mut Pixels<'_>, s: &Session, label: &str) {
    p.fill(0., 0., 800., 47., 0x172019);
    p.fill(0., 46., 800., 1., EDGE);
    for i in 0..3 {
        p.fill(
            28. + i as f64 * 6.,
            18. + (2 - i) as f64 * 2.,
            4.,
            12. - (2 - i) as f64 * 2.,
            YELLOW,
        );
    }
    p.text(58., 17., 2., label, WHITE);
    if !matches!(s.screen, Screen::Menu | Screen::NameEntry) {
        let status = if s.profile.muted {
            "SOUND OFF"
        } else {
            "SOUND ON"
        };
        p.right(
            773.,
            18.,
            1.5,
            status,
            if s.profile.muted { SUB } else { GREEN },
        );
    }
}

fn menu(p: &mut Pixels<'_>, s: &Session) {
    let high = s.profile.scores.first().map_or(0, |e| e.score);
    header(p, s, &format!("HI-SCORE  {high:06}"));
    p.text(42., 68., 9., "TANK", 0x433c28);
    p.text(38., 64., 9., "TANK", WHITE);
    p.text(42., 146., 10., "WAR", 0x654827);
    p.text(38., 141., 10., "WAR", YELLOW);
    p.fill(237., 200., 156., 3., EDGE);
    let names = [
        "1 PLAYER",
        "LEADERBOARD",
        "HOW TO PLAY",
        if s.profile.muted {
            "SOUND OFF"
        } else {
            "SOUND ON"
        },
    ];
    for (i, name) in names.iter().enumerate() {
        let a = menu_area(i);
        let selected = s.menu_index == i;
        p.fill(a.0, a.1, a.2, a.3, if selected { YELLOW } else { PANEL });
        if selected {
            p.text(a.0 + 15., a.1 + 13., 2., ">", INK);
        }
        p.text(
            a.0 + 40.,
            a.1 + 13.,
            2.,
            name,
            if selected { INK } else { WHITE },
        );
        if i == 3 {
            for n in 0..3 {
                p.fill(
                    a.0 + a.2 - 36. + n as f64 * 6.,
                    a.1 + 24. - n as f64 * 3.,
                    4.,
                    4. + n as f64 * 3.,
                    if s.profile.muted {
                        EDGE
                    } else if selected {
                        INK
                    } else {
                        GREEN
                    },
                );
            }
        }
    }
    let (x, y) = (453., 72.);
    p.fill(x, y, 309., 354., PANEL);
    p.fill(x + 2., y + 2., 305., 350., 0x202b23);
    p.text(x + 24., y + 18., 1.5, "STAGE 01", YELLOW);
    p.right(x + 285., y + 18., 1.5, "CLASSIC", SUB);
    p.fill(x + 23., y + 41., 262., 262., EDGE);
    battle::preview(p, x + 24., y + 42.);
    p.centered(x + 154., y + 322., 1.5, "PROTECT THE EAGLE", WHITE);
    p.fill(28., 460., 744., 1., EDGE);
    p.text(38., 479., 1.5, "UP / DOWN   SELECT", SUB);
    p.right(764., 479., 1.5, "ENTER   CONFIRM", YELLOW);
}

fn help(p: &mut Pixels<'_>, s: &Session) {
    header(p, s, "TANKWAR");
    p.text(34., 66., 4., "HOW TO PLAY", YELLOW);
    p.text(
        34.,
        111.,
        2.,
        "DEFEND THE EAGLE. CLEAR ALL 10 STAGES.",
        WHITE,
    );
    p.fill(34., 146., 732., 1., EDGE);
    p.text(36., 169., 2., "CONTROLS", GREEN);
    for (i, (key, what)) in [
        ("WASD / ARROWS", "MOVE"),
        ("SPACE / J", "FIRE"),
        ("ESC", "PAUSE"),
        ("M", "SOUND"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 207. + i as f64 * 48.;
        p.text(36., y, 1.5, key, YELLOW);
        p.text(36., y + 17., 2., what, WHITE);
    }
    p.fill(305., 163., 1., 251., EDGE);
    p.text(332., 169., 2., "PICKUPS", GREEN);
    for (i, (power, description)) in [
        (Power::Star, "3 STARS BREAK STEEL"),
        (Power::Tank, "ONE EXTRA LIFE"),
        (Power::Helmet, "TEMPORARY SHIELD"),
        (Power::Bomb, "CLEAR ENEMIES"),
        (Power::Shovel, "FORTIFY THE BASE"),
        (Power::Clock, "FREEZE ENEMIES"),
    ]
    .into_iter()
    .enumerate()
    {
        let (name, _, color) = battle::power_details(power);
        let y = 211. + i as f64 * 31.;
        p.fill(332., y + 1., 8., 8., color);
        p.text(353., y, 1.5, name, WHITE);
        p.text(482., y, 1.5, description, SUB);
    }
    p.text(
        36.,
        426.,
        1.5,
        "ICE SLIDES. TREES HIDE TANKS. WATER BLOCKS MOVEMENT.",
        SUB,
    );
    p.fill(28., 454., 744., 1., EDGE);
    button(p, BACK, "BACK", false);
}

fn leaderboard(p: &mut Pixels<'_>, s: &Session) {
    header(p, s, "TANKWAR");
    p.text(34., 65., 4., "LEADERBOARD", YELLOW);
    p.fill(34., 113., 732., 32., PANEL);
    for (x, text) in [(48., "RANK"), (170., "PLAYER"), (424., "STAGE")] {
        p.text(x, 124., 1.5, text, SUB);
    }
    p.right(751., 124., 1.5, "SCORE", SUB);
    if s.profile.scores.is_empty() {
        p.centered(400., 242., 3., "NO SCORES YET", WHITE);
        p.centered(400., 282., 1.5, "PLAY A ROUND TO SET YOUR RECORD", SUB);
    }
    for (i, e) in s.profile.scores.iter().take(10).enumerate() {
        let y = 155. + i as f64 * 29.;
        let highlight = s.last_rank == Some(i + 1);
        if highlight {
            p.fill(34., y - 4., 732., 26., PANEL);
        }
        let color = if i == 0 || highlight { YELLOW } else { WHITE };
        p.text(48., y, 2., &format!("{:02}", i + 1), color);
        p.text(170., y, 2., &e.name, color);
        p.text(424., y, 2., &format!("{:02}", e.stage), SUB);
        p.right(751., y, 2., &format!("{:06}", e.score), color);
    }
    p.fill(28., 454., 744., 1., EDGE);
    button(p, BACK, "BACK", false);
    if !s.profile.scores.is_empty() {
        button(p, CLEAR, "CLEAR SCORES", false);
    }
    if s.confirm_clear {
        modal(p, "CLEAR SCORES?", "THIS ERASES THE LOCAL TOP 10.", RED);
        button(p, PRIMARY, "CLEAR", true);
        button(p, SECONDARY, "CANCEL", false);
    }
}

fn play(p: &mut Pixels<'_>, s: &Session) {
    let g = &s.game;
    let level = &LEVELS[g.stage];
    header(p, s, &format!("{}  /  {}", level.name, level.tag));
    p.fill(26., 64., 420., 420., EDGE);
    p.clipped(pixels::rect(28., 66., 416., 416.), |p| {
        battle::arena(p, g, 28., 66.);
    });
    let x = 473.;
    p.text(x, 68., 1.5, "SCORE", SUB);
    p.text(x, 93., 4., &format!("{:06}", g.score), YELLOW);
    p.fill(x, 139., 299., 1., EDGE);
    p.text(x, 157., 1.5, "ENEMIES LEFT", SUB);
    let enemies = 20_usize.saturating_sub(g.spawned) + g.enemies.iter().filter(|t| t.alive).count();
    p.right(771., 155., 2., &format!("{enemies:02}"), WHITE);
    for i in 0..20 {
        p.fill(
            x + i as f64 * 15.,
            182.,
            11.,
            9.,
            if i < enemies { GREEN } else { EDGE },
        );
    }
    p.text(x, 221., 1.5, "LIVES", SUB);
    p.text(x + 155., 221., 1.5, "FIREPOWER", SUB);
    battle::tank(p, x, 243., 30., Dir::Up, Kind::Player, false);
    p.text(x + 43., 248., 2.5, &format!("X{}", g.lives), WHITE);
    for i in 0..4 {
        p.fill(
            x + 155. + i as f64 * 25.,
            251.,
            19.,
            13.,
            if i <= g.player.level { YELLOW } else { EDGE },
        );
    }
    p.fill(x, 294., 299., 1., EDGE);
    p.text(x, 313., 1.5, "BASE", SUB);
    let down = g.map[12][6] == 8;
    p.text(
        x,
        337.,
        2.,
        if down { "DESTROYED" } else { "INTACT" },
        if down { RED } else { GREEN },
    );
    p.text(x + 155., 310., 1.5, "EFFECTS", SUB);
    let mut line = 331.;
    for (label, seconds) in [
        ("FREEZE", g.freeze),
        ("FORTIFY", g.shovel),
        ("SHIELD", g.player.invulnerable),
    ] {
        if seconds > 0. {
            p.text(x + 155., line, 1.5, label, GREEN);
            p.right(772., line, 1.5, &format!("{:.0} S", seconds.ceil()), WHITE);
            line += 15.;
        }
    }
    if line == 331. {
        p.text(x + 155., line, 1.5, "NONE", SUB);
    }
    p.fill(x, 378., 299., 1., EDGE);
    p.text(x, 398., 1.5, "STAGE TIP", YELLOW);
    wrap(p, x, 422., 1.5, 31, level.hint, SUB);
    if s.screen == Screen::Paused {
        modal(p, "PAUSED", "ESC / ENTER   RESUME      Q   MENU", YELLOW);
        button(p, PRIMARY, "RESUME", true);
        button(p, SECONDARY, "MENU", false);
    } else if s.screen == Screen::NameEntry {
        panel(p, 154., 107., 492., 300.);
        p.centered(400., 137., 3., "NEW HIGH SCORE", YELLOW);
        let result = if g.phase == Phase::Complete {
            "VICTORY"
        } else {
            "GAME OVER"
        };
        p.centered(
            400.,
            181.,
            1.5,
            &format!("{result}  /  {}  /  SCORE {:06}", level.name, g.score),
            WHITE,
        );
        for (i, c) in s.initials.bytes().take(3).enumerate() {
            let x = 317. + i as f64 * 58.;
            let current = s.initials_cursor == i;
            p.fill(x, 225., 50., 56., if current { YELLOW } else { EDGE });
            p.centered(
                x + 25.,
                239.,
                4.,
                &char::from(c).to_string(),
                if current { INK } else { WHITE },
            );
        }
        p.centered(400., 305., 1.5, "TYPE 3 LETTERS OR USE ARROW KEYS", SUB);
        button(p, SUBMIT, "SAVE SCORE", true);
    } else {
        match g.phase {
            Phase::Playing => {}
            Phase::StageClear => {
                panel(p, 156., 115., 488., 284.);
                p.centered(400., 141., 4., "STAGE CLEAR", GREEN);
                p.centered(
                    400.,
                    193.,
                    2.,
                    &format!("{}   SCORE {:06}", level.name, g.score),
                    WHITE,
                );
                for (i, (kind, name)) in [
                    (Kind::Basic, "BASIC"),
                    (Kind::Fast, "FAST"),
                    (Kind::Power, "POWER"),
                    (Kind::Armor, "ARMOR"),
                ]
                .into_iter()
                .enumerate()
                {
                    let center = 223. + i as f64 * 118.;
                    battle::tank(p, center - 16., 238., 32., Dir::Up, kind, false);
                    p.centered(center, 282., 1.5, name, SUB);
                    p.centered(center, 304., 2.5, &format!("{:02}", g.kills[i]), WHITE);
                }
                p.centered(
                    400.,
                    362.,
                    1.5,
                    if g.stage + 1 == LEVELS.len() {
                        "CAMPAIGN COMPLETE"
                    } else {
                        "NEXT STAGE LOADING"
                    },
                    YELLOW,
                );
            }
            Phase::GameOver | Phase::Complete => {
                let complete = g.phase == Phase::Complete;
                let reason = match g.defeat_reason() {
                    Some(Defeat::BaseDestroyed) => "YOUR BASE FELL",
                    Some(Defeat::LivesExhausted) => "ALL LIVES LOST",
                    None => "ALL STAGES CLEARED",
                };
                modal(
                    p,
                    if complete { "VICTORY" } else { "GAME OVER" },
                    &format!("{reason}  /  SCORE  {:06}", g.score),
                    if complete { GREEN } else { RED },
                );
                button(p, PRIMARY, "REPLAY", true);
                button(p, SECONDARY, "MENU", false);
            }
        }
    }
    match (s.screen, g.phase) {
        (Screen::NameEntry, _) => {
            p.text(29., 495., 1.5, "ARROWS  EDIT INITIALS", SUB);
            p.right(770., 495., 1.5, "ENTER  SAVE", YELLOW);
        }
        (Screen::Play, Phase::GameOver | Phase::Complete) => {
            p.text(29., 495., 1.5, "ESC  MENU", SUB);
            p.right(770., 495., 1.5, "ENTER  REPLAY", YELLOW);
        }
        (Screen::Play, Phase::Playing) => {
            p.text(29., 495., 1.5, "WASD / ARROWS  MOVE", SUB);
            p.text(254., 495., 1.5, "SPACE / J  FIRE", SUB);
            p.right(770., 495., 1.5, "ESC  PAUSE", SUB);
        }
        _ => {}
    }
}

fn panel(p: &mut Pixels<'_>, x: f64, y: f64, w: f64, h: f64) {
    p.dim(pixels::rect(0., 47., WIDTH, HEIGHT - 47.));
    p.fill(x + 6., y + 7., w, h, INK);
    p.fill(x, y, w, h, EDGE);
    p.fill(x + 2., y + 2., w - 4., h - 4., PANEL);
    p.fill(x, y, w, 3., YELLOW);
}

fn modal(p: &mut Pixels<'_>, title: &str, message: &str, color: Color) {
    panel(p, 176., 155., 448., 213.);
    p.centered(400., 190., 4., title, color);
    p.centered(400., 252., 1.5, message, WHITE);
}
fn wrap(p: &mut Pixels<'_>, x: f64, y: f64, scale: f64, limit: usize, text: &str, color: Color) {
    let mut line = String::new();
    let mut top = y;
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > limit {
            p.text(x, top, scale, &line, color);
            line.clear();
            top += scale * 12.;
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    p.text(x, top, scale, &line, color);
}
