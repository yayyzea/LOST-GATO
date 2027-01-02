use super::*;

fn v(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

fn game_with(map: Map) -> Game {
    let mut g = Game::new(map, GameConfig::default()).unwrap();
    g.command(Command::Start);
    g
}

fn idle() -> GameInput {
    GameInput::default()
}

fn left() -> GameInput {
    GameInput { dx: -1.0, ..GameInput::default() }
}

/// Jalankan banyak langkah 1/30 detik.
fn run(g: &mut Game, input: &GameInput, seconds: f32) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let steps = (seconds * 30.0).round() as usize;
    for _ in 0..steps {
        events.extend(g.update(input, 1.0 / 30.0).unwrap());
    }
    events
}

fn pos(g: &Game) -> Vector2 {
    let s = g.snapshot().unwrap();
    v(s.player.x, s.player.y)
}

#[test]
fn status_flow_menu_start_pause_resume() {
    let mut g = Game::new(Map::blank(), GameConfig::default()).unwrap();
    assert_eq!(g.status(), GameStatus::Menu);
    // Di menu, update tidak menjalankan apa pun.
    g.update(&left(), 1.0).unwrap();
    assert_eq!(g.snapshot().unwrap().rain_percent, 0.0);
    assert_eq!(g.command(Command::Start), vec![GameEvent::Started]);
    assert_eq!(g.command(Command::Pause), vec![GameEvent::Paused]);
    let before = pos(&g);
    g.update(&left(), 1.0).unwrap();
    assert_eq!(pos(&g), before, "saat jeda Gato tidak bergerak");
    assert_eq!(g.command(Command::Resume), vec![GameEvent::Resumed]);
    assert_eq!(g.status(), GameStatus::Playing);
}

#[test]
fn walking_and_running_use_the_right_speed() {
    let mut g = game_with(Map::blank());
    let x0 = pos(&g).x;
    run(&mut g, &left(), 1.0);
    assert!((x0 - pos(&g).x - 96.0).abs() < 1.0, "jalan 96 px/detik");
    let mut g = game_with(Map::blank());
    run(&mut g, &GameInput { dx: -1.0, run: true, ..idle() }, 1.0);
    assert!((x0 - pos(&g).x - 160.0).abs() < 1.0, "lari 160 px/detik");
}

#[test]
fn diagonal_movement_is_not_faster() {
    let mut g = game_with(Map::blank());
    let p0 = pos(&g);
    run(&mut g, &GameInput { dx: -1.0, dy: 1.0, ..idle() }, 1.0);
    let moved = ((p0.x - pos(&g).x).powi(2) + (p0.y - pos(&g).y).powi(2)).sqrt();
    assert!((moved - 96.0).abs() < 1.0, "{moved}");
}

#[test]
fn rain_clock_runs_150_seconds_then_the_game_is_lost() {
    let mut g = game_with(Map::blank());
    run(&mut g, &idle(), 91.0); // 91 detik = 60,7% (batas tepat 90 detik rawan galat pembulatan)
    let s = g.snapshot().unwrap();
    assert!((s.rain_percent - 60.67).abs() < 0.1);
    assert_eq!(s.weather, WeatherPhase::Cloudy);
    assert_eq!(s.wind_stage, 1);
    let events = run(&mut g, &idle(), 61.0);
    assert!(events.contains(&GameEvent::RainExpired));
    assert_eq!(g.status(), GameStatus::Lost);
}

#[test]
fn wind_pushes_an_idle_gato_to_the_right_and_grows_by_stage() {
    let mut g = game_with(Map::blank());
    run(&mut g, &idle(), 89.0);
    let calm = pos(&g).x;
    assert!((calm - 15240.0).abs() < 0.5, "tanpa angin Gato diam");
    run(&mut g, &idle(), 17.0); // total 106 detik = 70,7%: tahap 1, dorongan 24 px/detik
    assert!(pos(&g).x > calm + 100.0);
    let s1 = g.snapshot().unwrap();
    assert_eq!((s1.wind_stage, s1.wind_push), (1, 24.0));
    run(&mut g, &idle(), 8.0); // total 114 detik = 76%: tahap 2, dorongan 32 px/detik
    let s2 = g.snapshot().unwrap();
    assert_eq!((s2.wind_stage, s2.wind_push), (2, 32.0));
}

#[test]
fn gato_can_still_walk_home_against_the_strongest_wind() {
    let mut g = game_with(Map::blank());
    run(&mut g, &idle(), 143.0); // 95%+ : dorongan 72 px/detik
    let x0 = pos(&g).x;
    run(&mut g, &left(), 2.0);
    assert!(pos(&g).x < x0 - 30.0, "jalan 96 - angin 72 = 24 px/detik ke kiri");
}

#[test]
fn checkpoints_are_reached_in_order_and_reported() {
    let mut map = Map::blank();
    map.start = v(11600.0, 540.0);
    let mut g = game_with(map);
    let events = run(&mut g, &GameInput { dx: -1.0, run: true, ..idle() }, 1.0);
    assert!(events
        .iter()
        .any(|e| matches!(e, GameEvent::CheckpointReached { index: 1, .. })));
    assert_eq!(g.checkpoint(), 1);
}

#[test]
fn caught_pauses_the_clock_then_returns_to_the_last_checkpoint() {
    let mut map = Map::blank();
    map.start = v(11600.0, 540.0);
    map.enemies.push(EnemySpawn {
        kind: EnemyKind::Snake,
        position: v(11300.0, 540.0),
        patrol: vec![],
        facing: v(-1.0, 0.0),
    });
    let mut g = game_with(map);
    // Berjalan melewati checkpoint 1 (x = 11520), lalu mendekati ular.
    let mut caught = false;
    let mut elapsed_at_catch = 0.0;
    for _ in 0..600 {
        let events = g.update(&GameInput { dx: -1.0, run: true, ..idle() }, 1.0 / 30.0).unwrap();
        if events.iter().any(|e| matches!(e, GameEvent::Caught { .. })) {
            caught = true;
            elapsed_at_catch = g.save_data().elapsed_seconds;
            break;
        }
    }
    assert!(caught, "ular harus menangkap Gato");
    assert_eq!(g.status(), GameStatus::Respawning);
    // Selama jeda, termometer hujan berhenti.
    g.update(&idle(), 0.5).unwrap();
    assert_eq!(g.save_data().elapsed_seconds, elapsed_at_catch);
    let events = run(&mut g, &idle(), 1.0);
    assert!(events.contains(&GameEvent::Respawned { checkpoint: 1 }));
    assert_eq!(g.status(), GameStatus::Playing);
    assert!((pos(&g).x - 11520.0).abs() < 1.0, "kembali ke checkpoint 1");
    // Termometer tidak direset saat tertangkap.
    assert!(g.save_data().elapsed_seconds >= elapsed_at_catch);
}

#[test]
fn hiding_in_a_box_prevents_capture_and_interact_leaves_it() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.boxes.push(Rect::new(984.0, 560.0, 32.0, 32.0));
    map.enemies.push(EnemySpawn {
        kind: EnemyKind::WildCat,
        position: v(1060.0, 540.0),
        patrol: vec![],
        facing: v(-1.0, 0.0),
    });
    let mut g = game_with(map);
    let events = g.update(&GameInput { interact: true, ..idle() }, 1.0 / 30.0).unwrap();
    assert!(events.contains(&GameEvent::EnteredBox));
    assert!(g.snapshot().unwrap().player.hiding);
    assert_eq!(g.snapshot().unwrap().player.animation, "hide");
    run(&mut g, &idle(), 3.0);
    assert_eq!(g.status(), GameStatus::Playing, "kucing tidak melihat Gato di dalam kardus");
    let events = g.update(&GameInput { interact: true, ..idle() }, 1.0 / 30.0).unwrap();
    assert!(events.contains(&GameEvent::LeftBox));
}

#[test]
fn a_vehicle_hit_sends_gato_back_to_the_checkpoint() {
    let mut map = Map::blank();
    map.start = v(2000.0, 540.0);
    map.vehicles.push(VehicleLane {
        kind: VehicleKind::Bajaj,
        start: v(2400.0, 540.0),
        end: v(100.0, 540.0),
        speed: 160.0,
    });
    let mut g = game_with(map);
    let events = run(&mut g, &idle(), 3.0);
    assert!(events.iter().any(|e| matches!(e, GameEvent::Caught { by } if by == "Vehicle")));
}

#[test]
fn reaching_the_house_yard_wins() {
    let mut map = Map::blank();
    map.start = v(400.0, 540.0);
    let mut g = game_with(map);
    let events = run(&mut g, &left(), 2.0);
    assert!(events.contains(&GameEvent::Won));
    assert_eq!(g.status(), GameStatus::Won);
}

#[test]
fn jumping_clears_a_one_tile_obstacle_but_walking_is_blocked() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.obstacles.push(Obstacle { kind: ObstacleKind::Rock, rect: Rect::new(940.0, 524.0, 32.0, 32.0) });
    let mut blocked = game_with(map.clone());
    run(&mut blocked, &left(), 1.0);
    assert!(pos(&blocked).x > 960.0, "batu menghalangi saat berjalan: {}", pos(&blocked).x);

    let mut g = game_with(map);
    g.update(&GameInput { dx: -1.0, jump: true, ..idle() }, 1.0 / 30.0).unwrap();
    run(&mut g, &left(), 0.5);
    assert!(pos(&g).x < 960.0, "melompat melewati batu: {}", pos(&g).x);
}

#[test]
fn a_tree_cannot_be_jumped() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.obstacles.push(Obstacle { kind: ObstacleKind::Tree, rect: Rect::new(940.0, 500.0, 32.0, 80.0) });
    let mut g = game_with(map);
    g.update(&GameInput { dx: -1.0, jump: true, ..idle() }, 1.0 / 30.0).unwrap();
    run(&mut g, &left(), 1.0);
    assert!(pos(&g).x > 960.0);
}

#[test]
fn water_slows_pushes_with_the_current_and_makes_gato_wet() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.water.push(WaterZone { kind: WaterKind::River, rect: Rect::new(900.0, 400.0, 200.0, 300.0) });
    let mut g = game_with(map);
    let p0 = pos(&g);
    run(&mut g, &left(), 1.0);
    let p1 = pos(&g);
    assert!((p0.x - p1.x - 48.0).abs() < 1.5, "berenang 48 px/detik: {}", p0.x - p1.x);
    assert!((p1.y - p0.y - 40.0).abs() < 1.5, "arus sungai 40 px/detik ke bawah: {}", p1.y - p0.y);
    assert!(g.snapshot().unwrap().player.wet);
    assert_eq!(g.snapshot().unwrap().player.animation, "swim");
}

#[test]
fn mud_slows_to_one_tile_per_second() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.mud.push(Rect::new(800.0, 400.0, 400.0, 300.0));
    let mut g = game_with(map);
    let x0 = pos(&g).x;
    run(&mut g, &left(), 1.0);
    assert!((x0 - pos(&g).x - 32.0).abs() < 1.5);
}

#[test]
fn restart_resets_the_clock_and_checkpoint_and_counts_attempts() {
    let mut g = game_with(Map::blank());
    run(&mut g, &idle(), 151.0);
    assert_eq!(g.status(), GameStatus::Lost);
    assert_eq!(g.command(Command::Restart), vec![GameEvent::Restarted]);
    let s = g.snapshot().unwrap();
    assert_eq!((s.rain_percent, s.checkpoint, s.attempts), (0.0, 0, 1));
    assert_eq!(g.status(), GameStatus::Playing);
}

#[test]
fn save_and_load_round_trip_resumes_at_the_checkpoint() {
    let mut g = game_with(Map::blank());
    run(&mut g, &idle(), 20.0);
    let save = SaveData { checkpoint: 2, elapsed_seconds: 77.5, attempts: 3 };
    let mut fresh = Game::new(Map::blank(), GameConfig::default()).unwrap();
    fresh.load(&save).unwrap();
    assert_eq!(fresh.save_data(), save);
    assert!((pos(&fresh).x - 5760.0).abs() < 1.0);
    assert_eq!(fresh.command(Command::Start), vec![GameEvent::Started], "Start dari menu melanjutkan, bukan mengulang");
    assert_eq!(fresh.save_data().checkpoint, 2);
    assert!(g.save_data().elapsed_seconds >= 19.9);
}

#[test]
fn load_rejects_invalid_save_data() {
    let mut g = Game::new(Map::blank(), GameConfig::default()).unwrap();
    for save in [
        SaveData { checkpoint: 3, elapsed_seconds: 10.0, attempts: 0 },
        SaveData { checkpoint: 0, elapsed_seconds: -1.0, attempts: 0 },
        SaveData { checkpoint: 0, elapsed_seconds: 150.0, attempts: 0 },
    ] {
        assert_eq!(g.load(&save).unwrap_err(), MathError::InvalidValue);
    }
    let nan = SaveData { checkpoint: 0, elapsed_seconds: f32::NAN, attempts: 0 };
    assert_eq!(g.load(&nan).unwrap_err(), MathError::NonFiniteValue);
}

#[test]
fn invalid_update_arguments_are_rejected() {
    let mut g = game_with(Map::blank());
    assert_eq!(g.update(&idle(), f32::NAN).unwrap_err(), MathError::NonFiniteValue);
    assert_eq!(g.update(&idle(), -0.1).unwrap_err(), MathError::InvalidValue);
    let bad = GameInput { dx: f32::INFINITY, ..idle() };
    assert_eq!(g.update(&bad, 0.1).unwrap_err(), MathError::NonFiniteValue);
}

#[test]
fn a_huge_dt_is_split_so_gato_cannot_tunnel_through_walls() {
    let mut map = Map::blank();
    map.start = v(1000.0, 540.0);
    map.obstacles.push(Obstacle { kind: ObstacleKind::House, rect: Rect::new(800.0, 400.0, 20.0, 300.0) });
    let mut g = game_with(map);
    for _ in 0..20 {
        g.update(&GameInput { dx: -1.0, run: true, ..idle() }, 5.0).unwrap();
    }
    assert!(pos(&g).x > 820.0, "dinding tidak tertembus: {}", pos(&g).x);
}

#[test]
fn snapshot_serializes_to_json_for_the_ui() {
    let g = Game::new(Map::placeholder(), GameConfig::default()).unwrap();
    let json = serde_json::to_string(&g.snapshot().unwrap()).unwrap();
    assert!(json.contains("\"status\":\"Menu\""));
    assert!(json.contains("\"enemies\""));
    assert!(json.contains("\"stream\""));
}

#[test]
fn analysis_covers_every_topic_t01_to_t13() {
    let g = Game::new(Map::placeholder(), GameConfig::default()).unwrap();
    let report = g.analysis();
    assert_eq!(report.len(), 13);
    for (entry, topic) in report.iter().zip([
        "T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T09", "T10", "T11", "T12", "T13",
    ]) {
        assert!(entry.topic.starts_with(topic), "{}", entry.topic);
        assert!(!entry.detail.is_empty());
    }
    // Eigen: diag(3,1) memiliki nilai eigen 1 dan 3.
    assert!(report[12].detail.contains("1.0") && report[12].detail.contains("3.0"), "{}", report[12].detail);
    // Gerak dan angin sejajar (keduanya sumbu X): T02 harus melaporkan singular.
    assert!(report[1].detail.contains("Singular"), "{}", report[1].detail);
}

#[test]
fn the_placeholder_map_and_default_config_are_valid() {
    Map::placeholder().validate().unwrap();
    GameConfig::default().validate().unwrap();
    // Gato tidak lahir di dalam benda padat.
    let map = Map::placeholder();
    let body = Rect::from_center(map.start, 32.0, 32.0);
    assert!(map.obstacles.iter().all(|o| !o.rect.overlaps(&body)));
}
