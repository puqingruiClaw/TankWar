use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

const LIMIT: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub stage: usize,
    created: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub muted: bool,
    pub volume: f32,
    pub scores: Vec<Entry>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            muted: false,
            volume: 0.6,
            scores: Vec::new(),
        }
    }
}

impl Profile {
    pub fn qualifies(&self, score: u32) -> bool {
        score > 0 && (self.scores.len() < LIMIT || score > self.scores[LIMIT - 1].score)
    }

    fn sort(&mut self) {
        self.scores
            .sort_by_key(|e| (Reverse(e.score), Reverse(e.stage), e.created));
        self.scores.truncate(LIMIT);
    }

    pub fn record(&mut self, name: &str, score: u32, stage: usize, created: u64) -> Option<usize> {
        if !self.qualifies(score) {
            return None;
        }
        let name = name
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_uppercase())
            .chain(std::iter::repeat('A'))
            .take(3)
            .collect();
        let entry = Entry {
            name,
            score,
            stage,
            created,
        };
        self.scores.push(entry.clone());
        self.sort();
        self.rank(&entry)
    }

    pub fn rank(&self, entry: &Entry) -> Option<usize> {
        self.scores.iter().rposition(|e| e == entry).map(|i| i + 1)
    }

    /// Apply only local edits since the first failed save to the latest disk profile.
    pub fn merge_changes(&mut self, base: &Self, local: &Self) {
        if local.muted != base.muted {
            self.muted = local.muted;
        }
        if local.volume != base.volume {
            self.volume = local.volume;
        }
        // A pending clear only removes scores the player saw before clearing.
        self.scores
            .retain(|e| !base.scores.contains(e) || local.scores.contains(e));
        for entry in &local.scores {
            if !base.scores.contains(entry) && !self.scores.contains(entry) {
                self.record(&entry.name, entry.score, entry.stage, entry.created);
            }
        }
    }
}

pub struct Store {
    directory: PathBuf,
}

impl Store {
    pub fn standard() -> Option<Self> {
        std::env::home_dir()
            .map(|home| Self::at(home.join("Library/Application Support/com.puqingrui.tankwar")))
    }

    pub fn at(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn load(&self) -> io::Result<Profile> {
        let data = match fs::read(self.directory.join("profile.json")) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Profile::default()),
            Err(err) => return Err(err),
        };
        let mut profile: Profile = serde_json::from_slice(&data)?;
        if !(0.0..=1.0).contains(&profile.volume) {
            profile.volume = Profile::default().volume;
        }
        profile.scores.retain(|e| {
            e.score > 0
                && e.name.len() == 3
                && e.name.bytes().all(|c| c.is_ascii_uppercase())
                && (1..=10).contains(&e.stage)
        });
        profile.sort();
        Ok(profile)
    }

    /// Re-read under lock so separate launches cannot overwrite each other's scores.
    pub fn update<T>(&self, change: impl FnOnce(&mut Profile) -> T) -> io::Result<(Profile, T)> {
        fs::create_dir_all(&self.directory)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.directory.join("profile.lock"))?;
        lock.lock()?;
        let mut profile = self.load()?;
        let result = change(&mut profile);
        let data = serde_json::to_vec_pretty(&profile)?;
        let temporary = self.directory.join("profile.json.tmp");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&data)?;
        file.sync_all()?;
        fs::rename(temporary, self.directory.join("profile.json"))?;
        Ok((profile, result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn ties_sort_by_stage_then_time_and_full_table_rejects_equal_last() {
        let mut p = Profile::default();
        assert_eq!(p.record("1", 0, 1, 0), None);
        p.record("r!", 200, 2, 2);
        p.record("bbb", 200, 3, 3);
        p.record("first", 200, 2, 1);
        assert_eq!(
            p.scores.iter().map(|e| &*e.name).collect::<Vec<_>>(),
            ["BBB", "FIR", "RAA"]
        );
        for time in 4..11 {
            p.record("abc", 100, 1, time);
        }
        assert_eq!(p.scores.len(), 10);
        assert!(!p.qualifies(100));
        assert_eq!(p.record("xyz", 101, 1, 12), Some(4));
    }

    #[test]
    fn retry_respects_an_external_clear_and_the_latest_top_ten() {
        let mut base = Profile::default();
        base.record("OLD", 9000, 1, 1);
        let mut local = base.clone();
        local.record("ACE", 550, 3, 2);
        local.record("TIE", 200, 9, 3);

        // Another instance cleared the board and filled it with new scores.
        let mut latest = Profile {
            muted: true,
            volume: 0.3,
            ..Profile::default()
        };
        for i in 1..=10 {
            latest.record("NEW", 100 * i, 1, u64::from(i));
        }
        let mut expected = latest.clone();
        assert_eq!(expected.record("ACE", 550, 3, 2), Some(6));
        latest.merge_changes(&base, &local);
        latest.merge_changes(&base, &local);
        assert_eq!(latest.scores, expected.scores);
        assert!(latest.muted);
        assert_eq!(latest.volume, 0.3);
    }

    #[test]
    fn updates_merge_across_handles_and_bad_json_is_preserved() {
        let dir = std::env::temp_dir().join(format!(
            "tankwar-store-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let store = Store::at(dir.clone());
        let other = Store::at(dir.clone());
        store
            .update(|p| {
                p.record("ace", 100, 1, 1);
            })
            .unwrap();
        other.update(|p| p.muted = true).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.scores[0].name, "ACE");
        assert!(loaded.muted);
        fs::write(dir.join("profile.json"), b"broken").unwrap();
        assert!(store.update(|p| p.scores.clear()).is_err());
        assert_eq!(fs::read(dir.join("profile.json")).unwrap(), b"broken");
        fs::remove_dir_all(dir).unwrap();
    }
}
