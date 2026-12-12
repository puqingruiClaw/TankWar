use crate::game::{Dir, Game, Phase, Sound};
use crate::storage::{Profile, Store};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Play,
    Paused,
    Help,
    Leaderboard,
    NameEntry,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Space,
    Enter,
    Escape,
    Backspace,
    Char(char),
}

impl Key {
    fn direction(self) -> Option<Dir> {
        match self {
            Self::Up | Self::Char('w') => Some(Dir::Up),
            Self::Down | Self::Char('s') => Some(Dir::Down),
            Self::Left | Self::Char('a') => Some(Dir::Left),
            Self::Right | Self::Char('d') => Some(Dir::Right),
            _ => None,
        }
    }

    fn shoots(self) -> bool {
        matches!(self, Self::Space | Self::Char('j'))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    MenuItem(usize),
    Back,
    Resume,
    Restart,
    Submit,
    Clear,
    CancelClear,
    Mute,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Cue {
    Shoot,
    EnemyShoot,
    Hit,
    Explosion,
    Pickup,
    Appear,
    LifeLost,
    StageClear,
    GameOver,
    Complete,
    MenuMove,
    MenuSelect,
}

impl From<Sound> for Cue {
    fn from(sound: Sound) -> Self {
        match sound {
            Sound::Shoot => Self::Shoot,
            Sound::EnemyShoot => Self::EnemyShoot,
            Sound::Hit => Self::Hit,
            Sound::Explosion => Self::Explosion,
            Sound::Pickup => Self::Pickup,
            Sound::Appear => Self::Appear,
            Sound::LifeLost => Self::LifeLost,
            Sound::StageClear => Self::StageClear,
            Sound::GameOver => Self::GameOver,
        }
    }
}

pub struct Session {
    pub screen: Screen,
    pub game: Game,
    pub menu_index: usize,
    pub profile: Profile,
    pub initials: String,
    pub initials_cursor: usize,
    pub confirm_clear: bool,
    pub last_rank: Option<usize>,
    pub notice: Option<String>,
    pub sounds: Vec<Cue>,
    store: Option<Store>,
    unsaved_base: Option<Profile>,
    held: Vec<Key>,
    fire_pressed: bool,
    clear_ticks: u16,
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

impl Session {
    pub fn new() -> Self {
        Self::with_store(Store::standard())
    }

    fn with_store(store: Option<Store>) -> Self {
        let (profile, notice) = match store.as_ref().map(Store::load).transpose() {
            Ok(Some(p)) => (p, None),
            Ok(None) | Err(_) => (Profile::default(), Some("Local save unavailable".into())),
        };
        Self {
            screen: Screen::Menu,
            game: Game::new(timestamp()),
            menu_index: 0,
            profile,
            initials: "AAA".into(),
            initials_cursor: 0,
            confirm_clear: false,
            last_rank: None,
            notice,
            sounds: Vec::new(),
            store,
            unsaved_base: None,
            held: Vec::new(),
            fire_pressed: false,
            clear_ticks: 0,
        }
    }

    fn update_profile<T>(&mut self, change: impl Fn(&mut Profile) -> T) -> T {
        if let Some(store) = &self.store {
            let saved = store.update(|profile| {
                if let Some(base) = &self.unsaved_base {
                    profile.merge_changes(base, &self.profile);
                }
                change(profile)
            });
            if let Ok((profile, value)) = saved {
                self.last_rank = self
                    .last_rank
                    .and_then(|rank| self.profile.scores.get(rank - 1))
                    .and_then(|entry| profile.rank(entry));
                self.profile = profile;
                self.unsaved_base = None;
                self.notice = None;
                return value;
            }
            self.unsaved_base
                .get_or_insert_with(|| self.profile.clone());
        }
        self.notice = Some("Changes saved for this session only".into());
        change(&mut self.profile)
    }

    fn clear_input(&mut self) {
        self.held.clear();
        self.fire_pressed = false;
    }

    fn goto(&mut self, screen: Screen) {
        self.clear_input();
        self.confirm_clear = false;
        self.clear_ticks = 0;
        self.screen = screen;
    }

    pub fn lose_focus(&mut self) {
        self.clear_input();
        if self.screen == Screen::Play
            && matches!(self.game.phase, Phase::Playing | Phase::StageClear)
        {
            self.goto(Screen::Paused);
        }
    }

    pub fn tick(&mut self) {
        if self.confirm_clear {
            self.clear_ticks = self.clear_ticks.saturating_sub(1);
            if self.clear_ticks == 0 {
                self.confirm_clear = false;
            }
        }
        if self.screen != Screen::Play {
            return;
        }
        let before = self.game.phase;
        let direction = self.held.iter().rev().find_map(|k| k.direction());
        self.game
            .step(direction, std::mem::take(&mut self.fire_pressed));
        self.sounds
            .extend(self.game.events.drain(..).map(Cue::from));
        if before != self.game.phase && matches!(self.game.phase, Phase::GameOver | Phase::Complete)
        {
            if self.game.phase == Phase::Complete {
                self.sounds.push(Cue::Complete);
            }
            self.clear_input();
            if self.profile.qualifies(self.game.score) {
                self.initials = "AAA".into();
                self.initials_cursor = 0;
                self.goto(Screen::NameEntry);
            }
        }
    }

    pub fn key_down(&mut self, key: Key, repeat: bool) {
        let key = match key {
            Key::Char(c) => Key::Char(c.to_ascii_lowercase()),
            k => k,
        };
        if self.screen == Screen::NameEntry {
            self.edit_name(key, repeat);
            return;
        }
        if repeat {
            return;
        }
        if key == Key::Char('m') {
            self.act(Action::Mute);
            return;
        }
        match self.screen {
            Screen::Menu => match key {
                Key::Up | Key::Char('w') => self.move_menu(3),
                Key::Down | Key::Char('s') => self.move_menu(1),
                Key::Enter | Key::Space => self.act(Action::MenuItem(self.menu_index)),
                _ => {}
            },
            Screen::Help => {
                if matches!(key, Key::Escape | Key::Enter) {
                    self.act(Action::Back);
                }
            }
            Screen::Leaderboard => match key {
                Key::Char('c') => self.act(Action::Clear),
                Key::Enter if self.confirm_clear => self.act(Action::Clear),
                Key::Escape if self.confirm_clear => self.act(Action::CancelClear),
                Key::Escape | Key::Enter => self.act(Action::Back),
                _ => {}
            },
            Screen::Paused => match key {
                Key::Escape | Key::Enter => self.act(Action::Resume),
                Key::Char('q') => self.act(Action::Back),
                _ => {}
            },
            Screen::Play => match self.game.phase {
                Phase::GameOver | Phase::Complete => match key {
                    Key::Enter => self.act(Action::Restart),
                    Key::Escape => self.act(Action::Back),
                    _ => {}
                },
                Phase::Playing | Phase::StageClear => {
                    if key == Key::Escape {
                        self.goto(Screen::Paused);
                    } else if !self.held.contains(&key)
                        && (key.direction().is_some() || key.shoots())
                    {
                        self.held.push(key);
                        if key.shoots() {
                            self.fire_pressed = true;
                        }
                    }
                }
            },
            Screen::NameEntry => unreachable!(),
        }
    }

    pub fn key_up(&mut self, key: Key) {
        let key = match key {
            Key::Char(c) => Key::Char(c.to_ascii_lowercase()),
            k => k,
        };
        self.held.retain(|k| *k != key);
    }

    fn edit_name(&mut self, key: Key, repeat: bool) {
        let mut chars = self.initials.as_bytes().to_vec();
        let i = self.initials_cursor;
        match key {
            Key::Up => chars[i] = b'A' + (chars[i] - b'A' + 1) % 26,
            Key::Down => chars[i] = b'A' + (chars[i] - b'A' + 25) % 26,
            Key::Left => self.initials_cursor = (i + 2) % 3,
            Key::Right => self.initials_cursor = (i + 1) % 3,
            Key::Backspace => {
                self.initials_cursor = i.saturating_sub(1);
                chars[self.initials_cursor] = b'A';
            }
            Key::Char(c) if !repeat && c.is_ascii_alphabetic() => {
                chars[i] = c.to_ascii_uppercase() as u8;
                self.initials_cursor = (i + 1).min(2);
            }
            Key::Enter | Key::Escape if !repeat => {
                self.act(Action::Submit);
                return;
            }
            _ => return,
        }
        self.initials = String::from_utf8(chars).expect("three ASCII initials");
    }

    fn move_menu(&mut self, offset: usize) {
        self.menu_index = (self.menu_index + offset) % 4;
        self.sounds.push(Cue::MenuMove);
    }

    pub fn act(&mut self, action: Action) {
        match action {
            Action::MenuItem(i) if self.screen == Screen::Menu && i < 4 => {
                self.menu_index = i;
                self.sounds.push(Cue::MenuSelect);
                match i {
                    0 => self.start(),
                    1 => {
                        self.last_rank = None;
                        self.goto(Screen::Leaderboard);
                    }
                    2 => self.goto(Screen::Help),
                    _ => self.act(Action::Mute),
                }
            }
            Action::Back => self.goto(Screen::Menu),
            Action::Resume if self.screen == Screen::Paused => self.goto(Screen::Play),
            Action::Restart => self.start(),
            Action::Mute => {
                let muted = !self.profile.muted;
                self.update_profile(|p| p.muted = muted);
            }
            Action::Submit if self.screen == Screen::NameEntry => {
                let name = self.initials.clone();
                let (score, stage, when) = (self.game.score, self.game.stage + 1, timestamp());
                self.last_rank = self.update_profile(|p| p.record(&name, score, stage, when));
                self.goto(Screen::Leaderboard);
            }
            Action::Clear
                if self.screen == Screen::Leaderboard && !self.profile.scores.is_empty() =>
            {
                if self.confirm_clear {
                    self.update_profile(|p| p.scores.clear());
                    self.last_rank = None;
                    self.confirm_clear = false;
                } else {
                    self.confirm_clear = true;
                    self.clear_ticks = 300;
                }
            }
            Action::CancelClear => self.confirm_clear = false,
            _ => {}
        }
    }

    fn start(&mut self) {
        self.game = Game::new(timestamp());
        self.last_rank = None;
        self.goto(Screen::Play);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_score_save_merges_with_other_scores_on_the_next_write() {
        let directory = std::env::temp_dir().join(format!("tankwar-retry-{}", timestamp()));
        let temporary = directory.join("profile.json.tmp");
        std::fs::create_dir_all(&temporary).unwrap();
        let mut session = Session::with_store(Some(Store::at(directory.clone())));
        session.goto(Screen::NameEntry);
        session.initials = "ACE".into();
        session.game.score = 1400;
        session.key_down(Key::Enter, false);
        assert_eq!(session.last_rank, Some(1));
        assert!(session.notice.is_some());
        assert_eq!(session.profile.scores[0].score, 1400);

        std::fs::remove_dir(&temporary).unwrap();
        let other = Store::at(directory.clone());
        other.update(|p| p.record("BOB", 2000, 2, 1)).unwrap();
        session.key_down(Key::Char('m'), false);
        assert!(session.notice.is_none());
        assert_eq!(session.last_rank, Some(2));
        assert_eq!(session.profile.scores[1].name, "ACE");
        assert!(other.load().unwrap().muted);
        session.key_down(Key::Char('m'), false);
        let saved = other.load().unwrap();
        assert_eq!(saved.scores.len(), 2);
        assert_eq!(saved.scores[0].name, "BOB");
        assert_eq!(saved.scores[1].score, 1400);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn failed_clear_and_mute_preserve_later_scores_from_another_session() {
        let directory = std::env::temp_dir().join(format!("tankwar-clear-{}", timestamp()));
        let other = Store::at(directory.clone());
        other.update(|p| p.record("OLD", 100, 1, 1)).unwrap();
        let mut session = Session::with_store(Some(Store::at(directory.clone())));
        let temporary = directory.join("profile.json.tmp");
        std::fs::create_dir(&temporary).unwrap();
        session.act(Action::MenuItem(1));
        session.act(Action::Clear);
        session.act(Action::Clear);
        session.act(Action::Mute);
        assert!(session.profile.scores.is_empty() && session.profile.muted);

        std::fs::remove_dir(&temporary).unwrap();
        other.update(|p| p.record("NEW", 300, 2, 2)).unwrap();
        session.goto(Screen::NameEntry);
        session.game.score = 200;
        session.act(Action::Submit);
        let saved = other.load().unwrap();
        assert!(saved.muted);
        assert_eq!(saved.scores.len(), 2);
        assert_eq!(saved.scores[0].name, "NEW");
        assert_eq!(saved.scores[1].score, 200);
        assert_eq!(session.last_rank, Some(2));
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn menu_and_focus_clear_input_and_pause_time() {
        let mut s = Session::with_store(None);
        s.key_down(Key::Down, false);
        s.key_down(Key::Enter, false);
        assert_eq!(s.screen, Screen::Leaderboard);
        s.key_down(Key::Escape, false);
        s.key_down(Key::Up, false);
        s.key_down(Key::Enter, false);
        assert_eq!(s.screen, Screen::Play);
        s.key_down(Key::Right, false);
        s.key_down(Key::Space, false);
        s.lose_focus();
        assert_eq!(s.screen, Screen::Paused);
        let t = s.game.elapsed;
        s.tick();
        assert_eq!(s.game.elapsed, t);
        s.key_down(Key::Escape, false);
        assert!(s.held.is_empty() && !s.fire_pressed);
    }

    #[test]
    fn a_played_round_records_its_score_and_survives_a_relaunch() {
        let directory = std::env::temp_dir().join(format!(
            "tankwar-round-{}-{}",
            std::process::id(),
            timestamp()
        ));
        let mut session = Session::with_store(Some(Store::at(directory.clone())));
        session.key_down(Key::Enter, false);
        session.game = Game::new(2);

        // Drive to the left lane, face north, and fire with individual key presses.
        session.key_down(Key::Left, false);
        for _ in 0..80 {
            session.tick();
        }
        session.key_up(Key::Left);
        session.key_down(Key::Up, false);
        session.tick();
        session.key_up(Key::Up);
        for frame in 81..1_200 {
            if session.game.score > 0 {
                // A shot toward the eagle ends the round after the first kill.
                session.key_down(Key::Right, false);
            }
            if frame % 18 == 0 {
                session.key_down(Key::Space, false);
                session.key_up(Key::Space);
            }
            session.tick();
            if session.screen == Screen::NameEntry {
                break;
            }
        }
        assert_eq!(session.game.phase, Phase::GameOver);
        assert_eq!(session.screen, Screen::NameEntry);
        assert_eq!(session.game.score, 100);
        for letter in ['p', 'u', 'q'] {
            session.key_down(Key::Char(letter), false);
        }
        session.key_down(Key::Enter, false);
        assert_eq!(session.screen, Screen::Leaderboard);
        assert_eq!(session.last_rank, Some(1));
        drop(session);

        let reopened = Session::with_store(Some(Store::at(directory.clone())));
        let entry = &reopened.profile.scores[0];
        assert_eq!(
            (entry.name.as_str(), entry.score, entry.stage),
            ("PUQ", 100, 1)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn initials_use_letters_including_global_shortcuts_and_clear_needs_confirmation() {
        let mut s = Session::with_store(None);
        s.goto(Screen::NameEntry);
        s.game.score = 300;
        for c in ['m', 'a', 'x'] {
            s.key_down(Key::Char(c), false);
        }
        assert!(!s.profile.muted);
        s.key_down(Key::Enter, false);
        assert_eq!(
            (s.screen, s.profile.scores[0].name.as_str()),
            (Screen::Leaderboard, "MAX")
        );
        s.key_down(Key::Char('c'), false);
        for _ in 0..300 {
            s.tick();
        }
        assert!(!s.confirm_clear);
        assert_eq!(s.profile.scores.len(), 1);
        s.act(Action::Clear);
        s.act(Action::Clear);
        assert!(s.profile.scores.is_empty());
    }
}
