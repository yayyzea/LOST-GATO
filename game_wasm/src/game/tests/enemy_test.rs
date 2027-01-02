use super::*;
use crate::game::map::{EnemyKind, EnemySpawn};

fn v(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

fn spawn(kind: EnemyKind, at: Vector2, facing: Vector2, patrol: Vec<Vector2>) -> Enemy {
    Enemy::new(&EnemySpawn { kind, position: at, patrol, facing })
}

fn ctx<'a>(gato: Vector2, hidden: bool, blockers: &'a [Rect], bounds: &'a Rect) -> EnemyContext<'a> {
    EnemyContext {
        gato,
        gato_hidden: hidden,
        wind: v(0.0, 0.0),
        sight_blockers: blockers,
        solids: &[],
        bounds,
        chase_factor: 3.0,
        size: 32.0,
        dt: 1.0 / 30.0,
    }
}

fn bounds() -> Rect {
    Rect::new(0.0, 0.0, 15360.0, 1080.0)
}

#[test]
fn dog_sees_inside_its_cone_but_not_behind_it() {
    let b = bounds();
    let mut front = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    front.update(&ctx(v(1100.0, 500.0), false, &[], &b)).unwrap();
    assert_eq!(front.mode, EnemyMode::Chase);
    let mut behind = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    behind.update(&ctx(v(900.0, 500.0), false, &[], &b)).unwrap();
    assert_eq!(behind.mode, EnemyMode::Patrol);
}

#[test]
fn cat_and_snake_detect_in_a_full_circle() {
    let b = bounds();
    let mut cat = spawn(EnemyKind::WildCat, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    cat.update(&ctx(v(920.0, 500.0), false, &[], &b)).unwrap(); // di belakang, jarak 80 < 104
    assert_eq!(cat.mode, EnemyMode::Chase);
    let mut snake = spawn(EnemyKind::Snake, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    snake.update(&ctx(v(900.0, 500.0), false, &[], &b)).unwrap(); // jarak 100 > 72
    assert_eq!(snake.mode, EnemyMode::Patrol);
}

#[test]
fn a_tree_between_blocks_the_line_of_sight() {
    let b = bounds();
    let tree = [Rect::new(1040.0, 480.0, 20.0, 40.0)];
    let mut dog = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    dog.update(&ctx(v(1100.0, 500.0), false, &tree, &b)).unwrap();
    assert_eq!(dog.mode, EnemyMode::Patrol);
}

#[test]
fn hidden_gato_is_never_detected() {
    let b = bounds();
    let mut cat = spawn(EnemyKind::WildCat, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    cat.update(&ctx(v(1010.0, 500.0), true, &[], &b)).unwrap();
    assert_eq!(cat.mode, EnemyMode::Patrol);
}

#[test]
fn chase_ends_after_three_times_the_detection_range_then_it_returns() {
    let b = bounds();
    let mut snake = spawn(EnemyKind::Snake, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    let gato = v(1060.0, 500.0);
    snake.update(&ctx(gato, false, &[], &b)).unwrap();
    assert_eq!(snake.mode, EnemyMode::Chase);
    // Gato jauh: ular mengejar lurus sampai 3 x 72 = 216 px dari titik awal kejar.
    let far = v(5000.0, 500.0);
    for _ in 0..200 {
        snake.update(&ctx(far, false, &[], &b)).unwrap();
        if snake.mode == EnemyMode::Return {
            break;
        }
    }
    assert_eq!(snake.mode, EnemyMode::Return);
    assert!(snake.position.x - 1000.0 <= 216.0 + 5.0, "{}", snake.position.x);
    for _ in 0..400 {
        snake.update(&ctx(far, false, &[], &b)).unwrap();
    }
    assert_eq!(snake.mode, EnemyMode::Patrol);
    assert_eq!(snake.position, v(1000.0, 500.0), "kembali ke posisi semula");
}

#[test]
fn patrolling_animals_walk_back_and_forth_between_waypoints() {
    let b = bounds();
    let mut mpl = spawn(EnemyKind::Mpl, v(1000.0, 500.0), v(0.0, 1.0), vec![v(1000.0, 500.0), v(1000.0, 560.0)]);
    let far = v(9000.0, 500.0);
    let mut max_y: f32 = 500.0;
    let mut returned = false;
    for _ in 0..300 {
        mpl.update(&ctx(far, false, &[], &b)).unwrap();
        max_y = max_y.max(mpl.position.y);
        if max_y > 555.0 && mpl.position.y < 520.0 {
            returned = true;
        }
    }
    assert!(max_y > 555.0 && max_y <= 561.0, "{max_y}");
    assert!(returned, "MPL harus berbalik ke titik awal");
}

#[test]
fn stationary_animals_do_not_move_while_idle_even_with_wind() {
    let b = bounds();
    let mut cat = spawn(EnemyKind::WildCat, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    let mut c = ctx(v(9000.0, 500.0), false, &[], &b);
    c.wind = v(72.0, 0.0);
    for _ in 0..60 {
        cat.update(&c).unwrap();
    }
    assert_eq!(cat.position, v(1000.0, 500.0));
}

#[test]
fn wind_pushes_a_chasing_animal() {
    let b = bounds();
    let gato = v(1100.0, 500.0);
    let mut calm = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    let mut windy = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    let mut c = ctx(gato, false, &[], &b);
    calm.update(&c).unwrap();
    c.wind = v(72.0, 0.0);
    windy.update(&c).unwrap();
    assert!(windy.position.x > calm.position.x);
}

#[test]
fn reset_restores_the_spawn_state() {
    let b = bounds();
    let mut dog = spawn(EnemyKind::Dog, v(1000.0, 500.0), v(1.0, 0.0), vec![]);
    dog.update(&ctx(v(1100.0, 500.0), false, &[], &b)).unwrap();
    dog.update(&ctx(v(1100.0, 500.0), false, &[], &b)).unwrap();
    dog.reset();
    assert_eq!((dog.position, dog.mode), (v(1000.0, 500.0), EnemyMode::Patrol));
}
