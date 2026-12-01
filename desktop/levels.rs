use crate::game::Kind::{self, Armor, Basic, Fast, Power};

pub struct Level {
    pub name: &'static str,
    pub tag: &'static str,
    pub hint: &'static str,
    pub map: [[u8; 13]; 13],
    pub queue: [Kind; 20],
}

/// Campaign order, terrain tiles, and spawn queues from the original ten stages.
pub static LEVELS: [Level; 10] = [
    Level {
        name: "STAGE 01",
        tag: "CLASSIC",
        hint: "MOVE WITH WASD, FIRE WITH J",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0],
            [0, 1, 1, 0, 2, 0, 0, 0, 2, 0, 1, 1, 0],
            [0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0],
            [1, 1, 0, 0, 1, 1, 0, 1, 1, 0, 0, 1, 1],
            [1, 1, 0, 3, 3, 0, 0, 0, 3, 3, 0, 1, 1],
            [0, 0, 0, 3, 3, 0, 4, 0, 3, 3, 0, 0, 0],
            [0, 5, 0, 0, 0, 0, 4, 0, 0, 0, 0, 5, 0],
            [0, 5, 0, 1, 1, 0, 0, 0, 1, 1, 0, 5, 0],
            [0, 0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 0, 0],
            [0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0],
            [0, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Basic, Basic, Basic, Basic, Basic, Basic, Basic, Basic, Basic, Basic, Fast, Fast, Fast,
            Fast, Basic, Basic, Basic, Basic, Basic, Basic,
        ],
    },
    Level {
        name: "STAGE 02",
        tag: "STEEL CORRIDOR",
        hint: "STEEL BLOCKS BULLETS UNTIL LV3",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 0, 0, 2, 0, 2, 0, 0, 1, 1, 0],
            [0, 1, 1, 0, 0, 2, 0, 2, 0, 0, 1, 1, 0],
            [0, 0, 0, 1, 1, 2, 0, 2, 1, 1, 0, 0, 0],
            [1, 1, 0, 1, 1, 2, 4, 2, 1, 1, 0, 1, 1],
            [1, 1, 0, 0, 0, 2, 4, 2, 0, 0, 0, 1, 1],
            [0, 0, 0, 3, 3, 0, 0, 0, 3, 3, 0, 0, 0],
            [0, 0, 0, 3, 3, 0, 0, 0, 3, 3, 0, 0, 0],
            [1, 1, 0, 0, 0, 2, 0, 2, 0, 0, 0, 1, 1],
            [1, 1, 0, 1, 1, 2, 0, 2, 1, 1, 0, 1, 1],
            [0, 0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 0, 0],
            [0, 1, 1, 0, 0, 1, 0, 1, 0, 0, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Basic, Basic, Basic, Basic, Basic, Basic, Basic, Basic, Fast, Fast, Basic, Armor, Fast,
            Fast, Basic, Basic, Armor, Fast, Fast, Basic,
        ],
    },
    Level {
        name: "STAGE 03",
        tag: "FROZEN LAKE",
        hint: "ICE = SLIDE! AIM AHEAD OF ENEMIES",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 4, 4, 0],
            [0, 4, 4, 0, 1, 1, 0, 1, 1, 0, 4, 4, 0],
            [0, 0, 0, 0, 5, 5, 5, 5, 5, 0, 0, 0, 0],
            [0, 1, 0, 5, 5, 5, 5, 5, 5, 5, 0, 1, 0],
            [0, 1, 0, 5, 5, 2, 0, 2, 5, 5, 0, 1, 0],
            [0, 0, 0, 5, 5, 0, 0, 0, 5, 5, 0, 0, 0],
            [0, 1, 0, 5, 5, 2, 0, 2, 5, 5, 0, 1, 0],
            [0, 1, 0, 5, 5, 5, 5, 5, 5, 5, 0, 1, 0],
            [0, 0, 0, 0, 5, 5, 5, 5, 5, 0, 0, 0, 0],
            [0, 4, 4, 0, 1, 1, 0, 1, 1, 0, 4, 4, 0],
            [0, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Basic, Fast, Basic, Fast, Basic, Fast, Basic, Fast, Armor, Power, Basic, Fast, Basic,
            Fast, Basic, Fast, Armor, Power, Basic, Fast,
        ],
    },
    Level {
        name: "STAGE 04",
        tag: "RIVER DELTA",
        hint: "HOLD THE 3 CROSSINGS! ARMOR TAKES 4 HITS",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 0, 2, 0, 0, 0, 2, 0, 1, 1, 0],
            [0, 1, 1, 0, 2, 0, 1, 0, 2, 0, 1, 1, 0],
            [3, 3, 0, 3, 3, 3, 0, 3, 3, 3, 0, 3, 3],
            [0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1, 0],
            [0, 1, 0, 2, 0, 1, 4, 1, 0, 2, 0, 1, 0],
            [3, 3, 0, 3, 3, 0, 4, 0, 3, 3, 0, 3, 3],
            [0, 1, 0, 2, 0, 1, 4, 1, 0, 2, 0, 1, 0],
            [0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1, 0],
            [3, 3, 0, 3, 3, 3, 0, 3, 3, 3, 0, 3, 3],
            [0, 0, 0, 1, 1, 4, 4, 4, 1, 1, 0, 0, 0],
            [0, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Basic, Fast, Basic, Power, Armor, Fast, Armor, Basic, Power, Armor, Fast, Armor, Fast,
            Power, Armor, Basic, Armor, Armor, Armor, Power,
        ],
    },
    Level {
        name: "STAGE 05",
        tag: "IRON FORTRESS",
        hint: "FINAL. KILL POWERS FIRST OR LOSE BASE",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 2, 2, 0, 1, 1, 0, 1, 1, 0, 2, 2, 0],
            [0, 2, 2, 0, 1, 1, 0, 1, 1, 0, 2, 2, 0],
            [0, 0, 0, 5, 5, 0, 4, 0, 5, 5, 0, 0, 0],
            [1, 1, 0, 5, 5, 2, 2, 2, 5, 5, 0, 1, 1],
            [1, 1, 0, 0, 0, 2, 0, 2, 0, 0, 0, 1, 1],
            [0, 3, 3, 0, 1, 0, 4, 0, 1, 0, 3, 3, 0],
            [0, 3, 3, 0, 1, 0, 0, 0, 1, 0, 3, 3, 0],
            [1, 1, 0, 0, 0, 2, 0, 2, 0, 0, 0, 1, 1],
            [1, 1, 0, 5, 5, 2, 2, 2, 5, 5, 0, 1, 1],
            [0, 0, 0, 5, 5, 2, 2, 2, 5, 5, 0, 0, 0],
            [0, 2, 2, 0, 0, 1, 1, 1, 0, 0, 2, 2, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Fast, Armor, Power, Armor, Power, Fast, Armor, Power, Armor, Power, Power, Armor,
            Power, Armor, Power, Power, Armor, Power, Armor, Power,
        ],
    },
    Level {
        name: "STAGE 06",
        tag: "LABYRINTH",
        hint: "NARROW LANES: BREAK WALLS TO OUTFLANK",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0],
            [0, 1, 5, 1, 0, 1, 5, 1, 0, 1, 5, 1, 0],
            [0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0],
            [0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0],
            [0, 1, 5, 1, 0, 1, 5, 1, 0, 1, 5, 1, 0],
            [0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0],
            [0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0],
            [0, 1, 5, 1, 0, 1, 5, 1, 0, 1, 5, 1, 0],
            [0, 1, 1, 1, 0, 2, 1, 2, 0, 1, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Basic, Fast, Basic, Fast, Basic, Fast, Basic, Power, Armor, Basic, Power, Fast, Armor,
            Power, Armor, Power, Basic, Armor, Armor, Armor,
        ],
    },
    Level {
        name: "STAGE 07",
        tag: "GRASS AMBUSH",
        hint: "GRASS HIDES TANKS! WATCH THE TRACERS",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 4, 4, 0, 4, 4, 4, 4, 4, 0, 4, 4, 0],
            [0, 4, 2, 4, 4, 2, 4, 2, 4, 4, 2, 4, 0],
            [0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 0],
            [0, 0, 4, 4, 2, 4, 4, 4, 2, 4, 4, 0, 0],
            [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
            [4, 2, 4, 4, 4, 4, 4, 4, 4, 4, 4, 2, 4],
            [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
            [0, 0, 4, 4, 2, 4, 4, 4, 2, 4, 4, 0, 0],
            [0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 0],
            [0, 4, 2, 4, 4, 4, 4, 4, 4, 4, 2, 4, 0],
            [0, 4, 4, 0, 0, 2, 1, 2, 0, 0, 4, 4, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Fast, Basic, Fast, Basic, Fast, Basic, Fast, Power, Armor, Fast, Power, Armor, Basic,
            Armor, Fast, Armor, Power, Armor, Armor, Power,
        ],
    },
    Level {
        name: "STAGE 08",
        tag: "TWIN FEINT",
        hint: "FAKE BASES ON FLANKS! CENTER IS REAL",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 4, 4, 4, 0, 0, 0, 0, 0],
            [0, 2, 2, 0, 0, 4, 2, 4, 0, 0, 2, 2, 0],
            [0, 2, 1, 0, 0, 4, 4, 4, 0, 0, 1, 2, 0],
            [0, 2, 2, 0, 3, 3, 0, 3, 3, 0, 2, 2, 0],
            [0, 0, 0, 0, 3, 3, 4, 3, 3, 0, 0, 0, 0],
            [1, 1, 0, 0, 0, 0, 4, 0, 0, 0, 0, 1, 1],
            [1, 1, 0, 0, 3, 3, 4, 3, 3, 0, 0, 1, 1],
            [0, 0, 0, 0, 3, 3, 0, 3, 3, 0, 0, 0, 0],
            [0, 2, 2, 0, 0, 4, 4, 4, 0, 0, 2, 2, 0],
            [0, 2, 1, 0, 0, 4, 2, 4, 0, 0, 1, 2, 0],
            [0, 2, 2, 0, 0, 1, 1, 1, 0, 0, 2, 2, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Fast, Basic, Armor, Power, Fast, Armor, Power, Basic, Armor, Power, Fast, Armor, Power,
            Armor, Fast, Power, Armor, Armor, Power, Armor,
        ],
    },
    Level {
        name: "STAGE 09",
        tag: "CROSSFIRE",
        hint: "CROSS SPLITS MAP! SWITCH QUADRANTS FAST",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 0, 0, 0, 2, 0, 0, 0, 1, 1, 0],
            [0, 1, 5, 0, 0, 0, 2, 0, 0, 0, 5, 1, 0],
            [0, 0, 0, 0, 4, 0, 2, 0, 4, 0, 0, 0, 0],
            [0, 0, 0, 0, 5, 0, 2, 0, 5, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [2, 2, 2, 2, 2, 0, 0, 0, 2, 2, 2, 2, 2],
            [0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 5, 0, 2, 0, 5, 0, 0, 0, 0],
            [0, 0, 0, 0, 4, 0, 2, 0, 4, 0, 0, 0, 0],
            [0, 1, 5, 0, 0, 0, 2, 0, 0, 0, 5, 1, 0],
            [0, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Fast, Fast, Fast, Fast, Armor, Power, Armor, Power, Armor, Power, Armor, Power, Armor,
            Power, Armor, Power, Armor, Power, Power, Power,
        ],
    },
    Level {
        name: "STAGE 10",
        tag: "OMEGA",
        hint: "FINAL EXAM. KEEP LV3 OR LOSE THE EAGLE",
        map: [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 3, 3, 0, 4, 4, 0, 4, 4, 0, 3, 3, 0],
            [0, 3, 3, 0, 4, 4, 0, 4, 4, 0, 3, 3, 0],
            [0, 0, 0, 1, 1, 0, 4, 0, 1, 1, 0, 0, 0],
            [4, 4, 0, 1, 5, 5, 4, 5, 5, 1, 0, 4, 4],
            [4, 4, 0, 0, 5, 2, 2, 2, 5, 0, 0, 4, 4],
            [0, 2, 2, 0, 5, 2, 0, 2, 5, 0, 2, 2, 0],
            [0, 2, 2, 0, 5, 2, 4, 2, 5, 0, 2, 2, 0],
            [4, 4, 0, 0, 5, 2, 2, 2, 5, 0, 0, 4, 4],
            [4, 4, 0, 1, 5, 5, 4, 5, 5, 1, 0, 4, 4],
            [0, 0, 0, 1, 1, 0, 2, 0, 1, 1, 0, 0, 0],
            [0, 3, 3, 0, 0, 2, 1, 2, 0, 0, 3, 3, 0],
            [0, 0, 0, 0, 0, 1, 9, 1, 0, 0, 0, 0, 0],
        ],
        queue: [
            Fast, Fast, Power, Armor, Power, Power, Armor, Power, Power, Armor, Power, Power,
            Armor, Power, Armor, Power, Armor, Power, Power, Power,
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_ten_stages_have_a_single_base_and_open_spawn_points() {
        for (i, level) in LEVELS.iter().enumerate() {
            assert_eq!(level.name, format!("STAGE {:02}", i + 1));
            assert!(!level.tag.is_empty() && !level.hint.is_empty());
            assert_eq!(level.map[12][6], 9);
            assert_eq!(
                level
                    .map
                    .iter()
                    .flatten()
                    .filter(|&&tile| tile == 9)
                    .count(),
                1
            );
            assert!(
                level
                    .map
                    .iter()
                    .flatten()
                    .all(|tile| matches!(tile, 0..=5 | 9))
            );
            for (x, y) in [(0, 0), (6, 0), (12, 0), (4, 12), (8, 12)] {
                assert_eq!(level.map[y][x], 0, "{} spawn {x},{y}", level.name);
            }
            assert!(level.queue.iter().all(|&kind| kind != Kind::Player));
        }
    }
}
