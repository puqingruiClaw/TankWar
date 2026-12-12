use super::*;

fn arena() -> Game {
    let mut game = Game::new(17);
    game.map = [[0; 13]; 13];
    game.map[12][6] = 9;
    game.spawn_ticks = u16::MAX;
    game
}

fn projectile(x: f32, y: f32, enemy: bool) -> Bullet {
    Bullet {
        x,
        y,
        enemy,
        speed: 240.0,
        power: 1,
        dir: Dir::Right,
        owner: if enemy { 100 } else { 0 },
        alive: true,
    }
}

fn collect(game: &mut Game, kind: Power) {
    game.pickup = Some(Pickup {
        x: game.player.x,
        y: game.player.y,
        kind,
        lifetime: 10.0,
    });
    game.tick_pickup();
    assert!(game.pickup.is_none());
}

#[test]
fn movement_respects_terrain_edges_and_slides_on_ice() {
    let mut game = arena();
    game.player.x = TILE;
    game.player.y = TILE;
    game.map[1][3] = 3;
    for _ in 0..40 {
        game.step(Some(Dir::Right), false);
    }
    assert_eq!(game.player.x, 2.0 * TILE);
    game.map[1][2] = 5;
    game.step(Some(Dir::Down), false);
    let y = game.player.y;
    game.step(None, false);
    assert!(game.player.y > y);
    for _ in 0..30 {
        game.step(None, false);
    }
    let stopped = game.player.y;
    game.step(None, false);
    assert_eq!(game.player.y, stopped);
    assert!(!collision::can_occupy(&game.map, -1.0, 0.0));
    assert!(!collision::can_occupy(&game.map, 0.0, BOARD - TILE + 1.0));
}

#[test]
fn a_turn_moves_one_step_in_the_requested_direction_without_rounding() {
    let mut game = arena();
    game.player.x = 44.0;
    game.player.y = 48.0;
    game.player.dir = Dir::Right;
    game.step(Some(Dir::Down), false);
    assert_eq!(game.player.x, 44.0);
    assert!((game.player.y - (48.0 + 96.0 * STEP)).abs() < 0.001);

    let mut game = Game::new(17);
    for _ in 0..7 {
        game.step(Some(Dir::Up), false);
    }
    game.step(Some(Dir::Left), false);
    let (x, y) = (game.player.x, game.player.y);
    game.step(Some(Dir::Up), false);
    assert_eq!(game.player.x, x);
    assert!((game.player.y - (y - 96.0 * STEP)).abs() < 0.001);
}

#[test]
fn pushing_against_a_corner_does_not_jump_to_an_adjacent_lane() {
    let mut game = Game::new(17);
    for _ in 0..29 {
        game.step(Some(Dir::Left), false);
    }
    let before = (game.player.x, game.player.y);
    for _ in 0..10 {
        game.step(Some(Dir::Up), false);
    }
    assert_eq!((game.player.x, game.player.y), before);
    assert_eq!(game.player.dir, Dir::Up);
}

#[test]
fn entering_a_narrow_lane_uses_the_normal_movement_budget() {
    for offset in [-8.0, -1.0, 1.0, 8.0] {
        let mut game = arena();
        game.player.x = 6.0 * TILE + offset;
        game.player.y = 5.0 * TILE;
        game.map[4][5] = 1;
        game.map[4][7] = 2;
        for _ in 0..26 {
            let (x, y) = (game.player.x, game.player.y);
            game.step(Some(Dir::Up), false);
            let p = &game.player;
            assert!(p.y <= y);
            assert!((p.x - x).abs() + (p.y - y) <= p.kind.speed() * STEP + 0.001);
            assert!(collision::can_occupy(&game.map, p.x, p.y));
        }
        assert_eq!(game.player.x, 6.0 * TILE);
        assert!(game.player.y < 4.0 * TILE);
    }
}

#[test]
fn labyrinth_turns_enter_one_tile_corridors_even_early_or_late() {
    // Five ticks of travel equal the eight-pixel alignment limit.
    for (up, right) in [(80, 80), (79, 79), (81, 81), (75, 85), (85, 85)] {
        let mut game = arena();
        game.stage = 5;
        game.map = LEVELS[game.stage].map;
        // From spawn, turn at (4, 8), cross the passage and turn again at (8, 8).
        for _ in 0..up {
            game.step(Some(Dir::Up), false);
        }
        for _ in 0..right {
            game.step(Some(Dir::Right), false);
        }
        assert_eq!(game.player.cell(), (8, 8), "up {up}, right {right}");
        assert_eq!(game.player.y, 8.0 * TILE);
        for _ in 0..80 {
            game.step(Some(Dir::Up), false);
        }
        assert_eq!(game.player.cell(), (8, 4));
        assert_eq!(game.player.x, 8.0 * TILE);
    }
}

#[test]
fn approaching_a_wall_never_moves_backwards() {
    let mut game = arena();
    game.player.y = 0.0;
    game.map[2][4] = 1;
    for _ in 0..22 {
        let before = game.player.y;
        game.step(Some(Dir::Down), false);
        assert!(game.player.y >= before);
        assert!(game.player.y <= TILE);
    }
    assert_eq!(game.player.y, TILE);
}

#[test]
fn a_straight_approach_only_centers_when_the_passage_is_open() {
    let mut game = arena();
    game.player.x = 6.0 * TILE - 2.0;
    game.player.y = 2.0 * TILE;
    game.map[4][5] = 1;
    game.map[4][6] = 3;
    game.map[4][7] = 2;

    for _ in 0..40 {
        game.step(Some(Dir::Down), false);
    }
    assert_eq!(game.player.x, 6.0 * TILE - 2.0);
    assert_eq!(game.player.y, 3.0 * TILE);

    game.map[4][6] = 0;
    for _ in 0..45 {
        game.step(Some(Dir::Down), false);
    }
    assert_eq!(game.player.x, 6.0 * TILE);
    assert!(game.player.y > 5.0 * TILE);
}

#[test]
fn firing_uses_cooldown_two_player_shots_and_level_three_steel_damage() {
    let mut game = arena();
    game.step(None, true);
    assert_eq!(game.events, [Sound::Shoot]);
    assert_eq!(game.bullets[0].speed, 240.0);
    game.step(None, true);
    assert_eq!(game.bullets.len(), 1);
    for _ in 0..40 {
        game.step(None, true);
    }
    assert_eq!(game.bullets.len(), 2);
    for level in 1..=3 {
        collect(&mut game, Power::Star);
        game.bullets.clear();
        for _ in 0..20 {
            game.step(None, false);
        }
        game.step(None, true);
        assert_eq!(game.player.level, level);
        assert_eq!(game.bullets[0].speed, 240.0);
        assert_eq!(game.bullets[0].power, if level == 3 { 2 } else { 1 });
    }
    collect(&mut game, Power::Star);
    assert_eq!(game.player.level, 3);
    for (kind, speed) in [
        (Kind::Basic, 240.0),
        (Kind::Armor, 240.0),
        (Kind::Fast, 320.0),
        (Kind::Power, 320.0),
    ] {
        let mut enemy = Tank::spawn(kind, 15, 2, 2);
        let mut shots = Vec::new();
        enemy.cooldown = 0.0;
        assert!(enemy.fire(&mut shots));
        assert_eq!(shots[0].speed, speed);
        enemy.cooldown = 0.0;
        assert!(!enemy.fire(&mut shots));
    }
}

#[test]
fn shots_handle_cover_water_steel_and_opposing_fire() {
    let mut game = arena();
    for (code, power, remaining, survives) in [
        (1, 1, 0, false),
        (2, 1, 2, false),
        (2, 2, 0, false),
        (3, 1, 3, true),
        (4, 1, 4, true),
        (5, 1, 5, true),
    ] {
        game.map[2][2] = code;
        let mut b = projectile(2.0 * TILE - 4.0, 2.0 * TILE, false);
        b.power = power;
        game.bullets = vec![b];
        game.resolve_bullets();
        assert_eq!(
            (game.map[2][2], !game.bullets.is_empty()),
            (remaining, survives)
        );
    }
    let mut a = projectile(32.0, 32.0, false);
    let mut b = projectile(40.0, 32.0, true);
    b.dir = Dir::Left;
    game.bullets = vec![a.clone(), b.clone()];
    game.resolve_bullets();
    assert!(game.bullets.is_empty());
    a.enemy = true;
    game.bullets = vec![a, b];
    game.resolve_bullets();
    assert_eq!(game.bullets.len(), 2);
    game.bullets = vec![projectile(BOARD, 32.0, false)];
    game.resolve_bullets();
    assert!(game.bullets.is_empty());
}

#[test]
fn spawner_rotates_skips_blocked_ports_and_caps_the_field() {
    let mut game = arena();
    game.spawn_ticks = 0;
    game.map[0][0] = 2;
    game.spawn();
    assert_eq!((game.spawned, game.enemies[0].cell()), (1, (6, 0)));
    for _ in 0..179 {
        game.spawn();
    }
    assert_eq!(game.spawned, 1);
    game.spawn();
    assert_eq!((game.spawned, game.enemies[1].cell()), (2, (12, 0)));
    game.spawn_ticks = 0;
    game.spawn();
    assert_eq!(game.spawned, 2);
    for _ in 0..2 {
        for e in &mut game.enemies {
            e.y = 3.0 * TILE;
        }
        game.spawn_ticks = 0;
        game.spawn();
    }
    assert_eq!(game.spawned, 4);
    game.spawn_ticks = 0;
    game.spawn();
    assert_eq!(game.spawned, 4);
}

#[test]
fn invulnerability_armor_kill_score_and_bonus_drop() {
    let mut game = arena();
    let mut tank = Tank::spawn(Kind::Armor, 23, 3, 3);
    tank.bonus = true;
    game.enemies.push(tank);
    let shot = projectile(3.0 * TILE, 3.0 * TILE, false);
    game.bullets.push(shot.clone());
    game.resolve_bullets();
    assert!(game.bullets.is_empty());
    assert_eq!(game.enemies[0].hp, 4);
    game.enemies[0].invulnerable = 0.0;
    for _ in 0..4 {
        game.bullets.push(shot.clone());
        game.resolve_bullets();
    }
    assert_eq!(game.kills, [0, 0, 0, 1]);
    assert_eq!(game.score, 400);
    assert!(!game.enemies[0].alive);
    let p = game.pickup.unwrap();
    let (c, r) = ((p.x / TILE) as usize, (p.y / TILE) as usize);
    assert_eq!(game.map[r][c], 0);
    assert!(c.abs_diff(6).max(r.abs_diff(12)) >= 2);
    game.spawn_pickup();
    assert_eq!(game.pickup.unwrap().x, p.x);
    game.pickup.as_mut().unwrap().lifetime = STEP;
    game.tick_pickup();
    assert!(game.pickup.is_none());
    game.map = [[2; 13]; 13];
    game.spawn_pickup();
    assert!(game.pickup.is_none());
}

#[test]
fn fortification_waits_for_the_player_to_leave_the_breach() {
    let mut game = Game::new(17);
    game.pickup = Some(Pickup {
        x: 4.0 * TILE,
        y: 11.0 * TILE,
        kind: Power::Shovel,
        lifetime: 10.0,
    });
    // Open two bricks from spawn and collect the shovel on the way out.
    for dir in [Dir::Right, Dir::Up] {
        game.step(Some(dir), true);
        for _ in 0..20 {
            game.step(Some(dir), false);
        }
    }
    game.step(Some(Dir::Left), false);
    assert_eq!(game.shovel, 15.0);
    assert_eq!(game.map[11][5], 0);
    assert_eq!(game.map[12][5], 2);
    for _ in 0..20 {
        game.step(Some(Dir::Left), false);
        let p = &game.player;
        assert!(collision::can_occupy(&game.map, p.x, p.y));
    }
    assert!(game.player.x <= 4.0 * TILE);
    assert_eq!(game.map[11][5], 2);
}

#[test]
fn fortification_defers_each_occupied_tile_and_respects_damage_and_expiry() {
    let mut game = arena();
    let mut enemy = Tank::spawn(Kind::Basic, 1, 5, 11);
    enemy.x += TILE / 2.0;
    game.enemies.push(enemy);
    collect(&mut game, Power::Shovel);
    collect(&mut game, Power::Shovel);
    assert_eq!(&game.map[11][5..=7], &[0, 0, 2]);
    game.enemies[0].x = 6.0 * TILE;
    game.tick_fort();
    assert_eq!(&game.map[11][5..=7], &[2, 0, 2]);
    game.map[11][5] = 0;
    game.tick_fort();
    assert_eq!(game.map[11][5], 0);
    game.shovel = STEP;
    game.tick_fort();
    game.enemies.clear();
    game.tick_fort();
    assert_eq!(&game.map[11][5..=7], &[0, 0, 0]);
}

#[test]
fn powerups_apply_preserve_destroyed_walls_and_expire() {
    let mut game = arena();
    collect(&mut game, Power::Tank);
    collect(&mut game, Power::Helmet);
    assert_eq!((game.lives, game.player.invulnerable), (4, 10.0));
    game.enemies.push(Tank::spawn(Kind::Fast, 11, 1, 1));
    collect(&mut game, Power::Clock);
    game.bullets.push(projectile(3.0 * TILE, 2.0 * TILE, true));
    game.step(None, false);
    assert_eq!((game.enemies[0].x, game.enemies[0].y), (TILE, TILE));
    assert!(game.bullets[0].x > 3.0 * TILE);
    collect(&mut game, Power::Bomb);
    assert!(game.enemies.is_empty());
    assert_eq!(game.kills, [0, 1, 0, 0]);
    assert_eq!(game.score, 2000);
    game.map[11][5] = 1;
    game.map[11][6] = 1;
    collect(&mut game, Power::Shovel);
    collect(&mut game, Power::Shovel);
    game.map[11][6] = 0;
    for _ in 0..901 {
        game.tick_fort();
    }
    assert_eq!((game.shovel, game.map[11][5], game.map[11][6]), (0.0, 1, 0));
}

#[test]
fn last_life_and_base_destruction_trigger_delayed_defeat() {
    for hit_base in [true, false] {
        let mut game = arena();
        game.player.invulnerable = 0.0;
        game.bullets
            .push(projectile(game.player.x, game.player.y, true));
        game.step(None, false);
        assert_eq!(game.lives, 2);
        assert_eq!(game.player.cell(), (4, 12));
        assert!(game.player.invulnerable > 0.0);
        if hit_base {
            game.bullets
                .push(projectile(6.0 * TILE, 12.0 * TILE, false));
        } else {
            game.lives = 1;
            game.player.invulnerable = 0.0;
            game.bullets
                .push(projectile(game.player.x, game.player.y, true));
        }
        game.spawned = 20;
        game.step(None, false);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.map[12][6] == 8, hit_base);
        assert_eq!(game.player.alive, hit_base);
        for _ in 0..89 {
            game.step(None, false);
        }
        assert_eq!(game.phase, Phase::GameOver);
        assert_eq!(game.events, [Sound::GameOver]);
        game.step(None, true);
        assert!(game.events.is_empty());
    }
}

#[test]
fn every_wave_keeps_spawn_order_carries_score_and_reaches_final_victory() {
    let mut game = Game::new(0);
    for (stage, level) in LEVELS.iter().enumerate() {
        assert_eq!(game.stage, stage);
        assert_eq!(game.map, level.map);
        let mut bonuses = 0;
        for &kind in &level.queue {
            game.spawn_ticks = 0;
            game.spawn();
            assert_eq!(game.enemies.len(), 1);
            let enemy = &mut game.enemies[0];
            assert_eq!(enemy.kind, kind);
            bonuses += u8::from(enemy.bonus);
            enemy.invulnerable = 0.0;
            let b = projectile(enemy.x, enemy.y, false);
            for _ in 0..enemy.hp {
                game.bullets.push(b.clone());
            }
            game.resolve_bullets();
            game.enemies.retain(|t| t.alive);
        }
        assert_eq!(bonuses, 4);
        game.step(None, false);
        assert_eq!(game.phase, Phase::StageClear);
        assert!(game.events.contains(&Sound::StageClear));
        let tally = (game.score, game.kills, game.lives);
        for _ in 0..240 {
            game.step(None, false);
        }
        assert_eq!((game.score, game.kills, game.lives), tally);
        assert_eq!(game.kills.iter().sum::<u32>(), 20 * (stage as u32 + 1));
    }
    assert_eq!(game.phase, Phase::Complete);
}

#[test]
fn replay_drives_ai_combat_and_preserves_the_first_defeat_reason() {
    // Only use the public input and clock here, on the original first-stage map.
    let replay = || {
        // This seed supplies a clear line of fire without requiring AI to breach bricks.
        let mut game = Game::new(6);
        let mut enemy_shots = 0;
        let mut first_defeat = None;
        for _ in 0..3600 {
            game.step(None, false);
            enemy_shots += usize::from(game.events.contains(&Sound::EnemyShoot));
            if first_defeat.is_none() {
                first_defeat = game.defeat_reason();
            }
            if game.phase == Phase::GameOver {
                break;
            }
        }
        assert_eq!(game.phase, Phase::GameOver);
        assert!(enemy_shots > 0 && game.spawned > 1);
        assert!(first_defeat.is_some());
        assert_eq!(game.defeat_reason(), first_defeat);
        (
            game.elapsed,
            game.map,
            game.lives,
            enemy_shots,
            first_defeat,
        )
    };
    assert_eq!(replay(), replay());
}

#[test]
fn second_failure_during_the_explosion_does_not_replace_the_first() {
    let mut game = arena();
    game.lives = 1;
    game.player.invulnerable = 0.0;
    game.bullets
        .push(projectile(game.player.x, game.player.y, true));
    game.step(None, false);
    assert_eq!(game.defeat_reason(), Some(Defeat::LivesExhausted));
    game.bullets.push(projectile(6.0 * TILE, 12.0 * TILE, true));
    game.step(None, false);
    assert_eq!(game.map[12][6], 8);
    assert_eq!(game.defeat_reason(), Some(Defeat::LivesExhausted));
}
