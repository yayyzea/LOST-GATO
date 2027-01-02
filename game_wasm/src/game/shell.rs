//! Game shell: mesin aturan permainan tanpa tampilan. UI nanti hanya memanggil
//! `command`, `update`, dan `snapshot`; seluruh aturan (gerak, cuaca, angin, hewan,
//! kendaraan, checkpoint, sungai) ada di sini dan di modul `game/*`.

use serde::{Deserialize, Serialize};

use super::analysis::{self, AnalysisEntry, AnalysisInputs};
use super::bridge::*;
use super::collision::move_and_slide;
use super::config::*;
use super::enemy::{Enemy, EnemyContext, EnemyMode};
use super::environment::{step, MoveInput};
use super::game_state::GameState;
use super::map::*;
use super::player::{Player, PlayerState};
use super::river::Stream;
use super::vehicle::Vehicle;
use super::weather::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum GameStatus {
    Menu,
    Playing,
    Paused,
    /// Gato tertangkap atau tertabrak; termometer hujan berhenti sampai kembali ke checkpoint.
    Respawning,
    Won,
    /// Termometer hujan mencapai 100%.
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Start,
    Pause,
    Resume,
    Restart,
    Menu,
}

impl Command {
    pub fn parse(name: &str) -> Option<Command> {
        match name {
            "start" => Some(Command::Start),
            "pause" => Some(Command::Pause),
            "resume" => Some(Command::Resume),
            "restart" => Some(Command::Restart),
            "menu" => Some(Command::Menu),
            _ => None,
        }
    }
}

/// `jump` dan `interact` adalah sinyal sekali tekan (edge), bukan tombol yang ditahan.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameInput {
    pub dx: f32,
    pub dy: f32,
    pub run: bool,
    pub jump: bool,
    pub interact: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum GameEvent {
    Started,
    Paused,
    Resumed,
    Restarted,
    CheckpointReached { index: u32, elapsed_seconds: f32 },
    Caught { by: String },
    Respawned { checkpoint: u32 },
    StreamTriggered,
    EnteredBox,
    LeftBox,
    Jumped,
    RainExpired,
    Won,
}

/// Data yang disimpan ke SQLite oleh server.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub checkpoint: u32,
    pub elapsed_seconds: f32,
    pub attempts: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct PlayerView {
    pub x: f32,
    pub y: f32,
    pub facing: [f32; 2],
    pub animation: String,
    pub wet: bool,
    pub hiding: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct EnemyView {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub facing: [f32; 2],
    pub mode: EnemyMode,
    pub range: f32,
    pub cone_degrees: Option<f32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VehicleView {
    pub kind: VehicleKind,
    pub rect: [f32; 4],
}

#[derive(Clone, Debug, Serialize)]
pub struct StreamView {
    pub rect: [f32; 4],
    pub progress: f32,
    pub eigenvalues: Vec<f32>,
    pub jumpable: bool,
}

/// Data render untuk UI: tidak ada penggambaran di sini.
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub status: GameStatus,
    pub rain_percent: f32,
    pub remaining_seconds: f32,
    pub weather: WeatherPhase,
    /// 0 = belum ada angin, 1-3 = tahap angin.
    pub wind_stage: u8,
    pub wind_push: f32,
    pub checkpoint: u32,
    pub attempts: u32,
    pub camera_x: f32,
    pub player: PlayerView,
    pub enemies: Vec<EnemyView>,
    pub vehicles: Vec<VehicleView>,
    pub stream: Option<StreamView>,
}

struct Terrain {
    pond: t06::T06Output,
    river: t06::T06Output,
    mud: t06::T06Output,
    table: Matrix,
}

pub struct Game {
    config: GameConfig,
    map: Map,
    terrain: Terrain,
    status: GameStatus,
    player: Player,
    enemies: Vec<Enemy>,
    vehicles: Vec<Vehicle>,
    stream: Option<Stream>,
    clock: RainClock,
    /// Banyaknya checkpoint yang sudah dilewati (0 = posisi awal).
    checkpoint: usize,
    respawn_timer: f32,
    attempts: u32,
    events: Vec<GameEvent>,
    wind: Vector2,
    moving: bool,
    last_movement: Vector2,
    last_current: Vector2,
}

impl Game {
    pub fn new(map: Map, config: GameConfig) -> Result<Game, MathError> {
        config.validate()?;
        map.validate()?;
        let table = Matrix {
            data: vec![
                vec![config.water_speed, 0.0, 0.0],
                vec![config.water_speed, config.river_current.x, config.river_current.y],
                vec![config.mud_speed, 0.0, 0.0],
            ],
        };
        let eval = |index: usize| {
            t06::evaluate_terrain(
                &GameState::default(),
                &t06::T06Input { parameters: table.clone(), terrain_index: index },
            )
            .map(|r| r.0)
        };
        let terrain = Terrain { pond: eval(0)?, river: eval(1)?, mud: eval(2)?, table: table.clone() };
        let stream = map.stream.map(Stream::new).transpose()?;
        let enemies = map.enemies.iter().map(Enemy::new).collect();
        let vehicles = map.vehicles.iter().map(|l| Vehicle::new(*l)).collect();
        let player = Player::new(map.start);
        let clock = RainClock::new(config.rain_duration);
        Ok(Game {
            config,
            map,
            terrain,
            status: GameStatus::Menu,
            player,
            enemies,
            vehicles,
            stream,
            clock,
            checkpoint: 0,
            respawn_timer: 0.0,
            attempts: 0,
            events: Vec::new(),
            wind: Vector2::new(0.0, 0.0),
            moving: false,
            last_movement: Vector2::new(0.0, 0.0),
            last_current: Vector2::new(0.0, 0.0),
        })
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }
    pub fn config(&self) -> &GameConfig {
        &self.config
    }
    pub fn checkpoint(&self) -> usize {
        self.checkpoint
    }

    // ---------- perintah ----------

    pub fn command(&mut self, command: Command) -> Vec<GameEvent> {
        match (command, self.status) {
            (Command::Start, GameStatus::Menu) => {
                self.status = GameStatus::Playing;
                self.events.push(GameEvent::Started);
            }
            (Command::Start, GameStatus::Won) | (Command::Start, GameStatus::Lost) => self.restart(),
            (Command::Pause, GameStatus::Playing) => {
                self.status = GameStatus::Paused;
                self.events.push(GameEvent::Paused);
            }
            (Command::Resume, GameStatus::Paused) => {
                self.status = GameStatus::Playing;
                self.events.push(GameEvent::Resumed);
            }
            (Command::Restart, _) => self.restart(),
            (Command::Menu, _) => self.status = GameStatus::Menu,
            _ => {}
        }
        std::mem::take(&mut self.events)
    }

    fn restart(&mut self) {
        self.attempts += 1;
        self.checkpoint = 0;
        self.clock.reset();
        self.reset_world();
        self.status = GameStatus::Playing;
        self.events.push(GameEvent::Restarted);
    }

    fn checkpoint_position(&self, count: usize) -> Vector2 {
        if count == 0 { self.map.start } else { self.map.checkpoints[count - 1] }
    }

    /// Posisi Gato di checkpoint terakhir; hewan, sungai, dan kendaraan dikembalikan ke awal.
    fn reset_world(&mut self) {
        let at = self.checkpoint_position(self.checkpoint);
        self.player.reset_at(at);
        for e in &mut self.enemies {
            e.reset();
        }
        for v in &mut self.vehicles {
            v.reset();
        }
        if let Some(s) = self.stream.as_mut() {
            s.reset();
        }
        self.moving = false;
    }

    // ---------- simpan dan muat ----------

    pub fn save_data(&self) -> SaveData {
        SaveData {
            checkpoint: self.checkpoint as u32,
            elapsed_seconds: self.clock.elapsed(),
            attempts: self.attempts,
        }
    }

    pub fn load(&mut self, save: &SaveData) -> Result<(), MathError> {
        if !save.elapsed_seconds.is_finite() {
            return Err(MathError::NonFiniteValue);
        }
        if save.checkpoint as usize > self.map.checkpoints.len()
            || save.elapsed_seconds < 0.0
            || save.elapsed_seconds >= self.config.rain_duration
        {
            return Err(MathError::InvalidValue);
        }
        self.checkpoint = save.checkpoint as usize;
        self.attempts = save.attempts;
        self.clock.set_elapsed(save.elapsed_seconds);
        self.reset_world();
        Ok(())
    }

    // ---------- pembaruan ----------

    pub fn update(&mut self, input: &GameInput, dt: f32) -> Result<Vec<GameEvent>, MathError> {
        if !dt.is_finite() || !input.dx.is_finite() || !input.dy.is_finite() {
            return Err(MathError::NonFiniteValue);
        }
        if dt < 0.0 {
            return Err(MathError::InvalidValue);
        }
        let dt = dt.min(0.25);
        let steps = ((dt / self.config.max_step).ceil() as usize).max(1);
        let sub = dt / steps as f32;
        for i in 0..steps {
            match self.status {
                GameStatus::Playing => self.simulate(input, sub, i == 0)?,
                GameStatus::Respawning => {
                    self.respawn_timer -= sub;
                    if self.respawn_timer <= 0.0 {
                        self.reset_world();
                        self.status = GameStatus::Playing;
                        self.events.push(GameEvent::Respawned { checkpoint: self.checkpoint as u32 });
                    }
                }
                _ => break,
            }
        }
        Ok(std::mem::take(&mut self.events))
    }

    fn player_solids(&self, airborne: bool) -> Vec<Rect> {
        self.map
            .obstacles
            .iter()
            .filter(|o| !(airborne && o.jumpable()))
            .map(|o| o.rect)
            .collect()
    }

    fn water_at(&self, p: Vector2) -> Result<Option<(WaterKind, bool)>, MathError> {
        for zone in &self.map.water {
            if zone.rect.contains(p) {
                return Ok(Some((zone.kind, zone.rect.jumpable())));
            }
        }
        if let Some(stream) = &self.stream {
            let rect = stream.rect()?;
            if rect.contains(p) {
                return Ok(Some((WaterKind::River, rect.jumpable())));
            }
        }
        Ok(None)
    }

    fn simulate(&mut self, input: &GameInput, dt: f32, first: bool) -> Result<(), MathError> {
        self.clock.advance(dt);
        if self.clock.expired() {
            self.status = GameStatus::Lost;
            self.events.push(GameEvent::RainExpired);
            return Ok(());
        }
        let wind = wind_vector(&self.config, self.clock.percent());
        self.wind = wind;

        if let Some(stream) = self.stream.as_mut() {
            if stream.update(self.player.position, dt, &self.config)? {
                self.events.push(GameEvent::StreamTriggered);
            }
        }

        self.update_player(input, dt, first, wind)?;
        self.update_checkpoint();
        self.update_enemies(dt, wind)?;
        if self.status != GameStatus::Playing {
            return Ok(());
        }
        self.update_vehicles(dt)?;
        if self.status != GameStatus::Playing {
            return Ok(());
        }

        let body = Rect::from_center(self.player.position, self.config.entity_size, self.config.entity_size);
        if body.overlaps(&self.map.goal) {
            self.status = GameStatus::Won;
            self.events.push(GameEvent::Won);
        }
        Ok(())
    }

    fn update_player(&mut self, input: &GameInput, dt: f32, first: bool, wind: Vector2) -> Result<(), MathError> {
        let zero = Vector2::new(0.0, 0.0);
        if self.player.hiding() {
            self.player.velocity = zero;
            self.moving = false;
            if first && input.interact {
                self.player.state = PlayerState::Normal;
                self.events.push(GameEvent::LeftBox);
            }
            return Ok(());
        }
        if first && input.interact && self.player.state == PlayerState::Normal {
            let p = self.player.position;
            let range = self.config.hide_range;
            if let Some(index) = self.map.boxes.iter().position(|b| b.distance_to(p) <= range) {
                self.player.position = self.map.boxes[index].center();
                self.player.state = PlayerState::Hiding(index);
                self.player.velocity = zero;
                self.moving = false;
                self.events.push(GameEvent::EnteredBox);
                return Ok(());
            }
        }
        if first && input.jump && self.player.state == PlayerState::Normal {
            self.player.state = PlayerState::Jumping(self.config.jump_duration);
            self.events.push(GameEvent::Jumped);
        }

        let airborne = self.player.airborne();
        let position = self.player.position;
        let water = self.water_at(position)?;
        let in_water = water.is_some_and(|(_, jumpable)| !(airborne && jumpable));
        let in_mud = !in_water && !airborne && self.map.mud.iter().any(|r| r.contains(position));
        let (terrain_speed, current) = if in_water {
            match water {
                Some((WaterKind::River, _)) => (Some(self.terrain.river.speed), self.terrain.river.current),
                _ => (Some(self.terrain.pond.speed), self.terrain.pond.current),
            }
        } else if in_mud {
            (Some(self.terrain.mud.speed), zero)
        } else {
            (None, zero)
        };
        let base_speed = if input.run { self.config.run_speed } else { self.config.walk_speed };
        let direction = Vector2::new(input.dx, input.dy);
        let move_input = MoveInput {
            direction,
            base_speed,
            terrain_speed,
            in_water,
            current,
            wet_speed: self.config.wet_speed,
            wind,
        };
        // T01 + T07 + T12 dirangkai oleh environment::step.
        let result = step(self.player.position, self.player.wet_timer, &move_input, dt)?;
        let delta = displacement(result.velocity, dt)?;
        let solids = self.player_solids(airborne);
        self.player.position = move_and_slide(
            self.player.position,
            delta,
            self.config.entity_size,
            &solids,
            &self.map.bounds(),
        );
        self.player.velocity = result.velocity;
        self.player.wet_timer = result.wet_timer;
        self.player.in_water = in_water;
        self.player.in_mud = in_mud;

        let unit = vektor::input_direction(direction)?;
        self.moving = vektor::magnitude(unit)? > EPS;
        if self.moving {
            self.player.facing = unit;
        }
        self.player.running = input.run && self.moving && !in_water && !in_mud;
        self.last_movement = vektor::scale(unit, terrain_speed.unwrap_or(base_speed))?;
        self.last_current = if in_water { current } else { zero };

        if let PlayerState::Jumping(remaining) = self.player.state {
            let remaining = remaining - dt;
            self.player.state = if remaining <= 0.0 { PlayerState::Normal } else { PlayerState::Jumping(remaining) };
        }
        Ok(())
    }

    fn update_checkpoint(&mut self) {
        while self.checkpoint < self.map.checkpoints.len()
            && self.player.position.x <= self.map.checkpoints[self.checkpoint].x
        {
            self.checkpoint += 1;
            self.events.push(GameEvent::CheckpointReached {
                index: self.checkpoint as u32,
                elapsed_seconds: self.clock.elapsed(),
            });
        }
    }

    fn update_enemies(&mut self, dt: f32, wind: Vector2) -> Result<(), MathError> {
        let blockers: Vec<Rect> = self.map.obstacles.iter().filter(|o| o.blocks_sight()).map(|o| o.rect).collect();
        let solids: Vec<Rect> = self.map.obstacles.iter().map(|o| o.rect).collect();
        let bounds = self.map.bounds();
        let hidden = self.player.hiding();
        let ctx = EnemyContext {
            gato: self.player.position,
            gato_hidden: hidden,
            wind,
            sight_blockers: &blockers,
            solids: &solids,
            bounds: &bounds,
            chase_factor: self.config.chase_limit_factor,
            size: self.config.entity_size,
            dt,
        };
        for enemy in &mut self.enemies {
            enemy.update(&ctx)?;
        }
        if hidden {
            return Ok(());
        }
        for enemy in &self.enemies {
            let distance = vektor::magnitude(vektor::subtract(enemy.position, self.player.position)?)?;
            if distance <= self.config.catch_radius {
                let by = format!("{:?}", enemy.kind);
                self.go_down(by);
                break;
            }
        }
        Ok(())
    }

    fn update_vehicles(&mut self, dt: f32) -> Result<(), MathError> {
        for v in &mut self.vehicles {
            v.update(dt)?;
        }
        if self.player.hiding() {
            return Ok(());
        }
        let body = Rect::from_center(self.player.position, self.config.entity_size, self.config.entity_size);
        if self.vehicles.iter().any(|v| v.rect().overlaps(&body)) {
            self.go_down("Vehicle".to_string());
        }
        Ok(())
    }

    fn go_down(&mut self, by: String) {
        self.status = GameStatus::Respawning;
        self.respawn_timer = self.config.caught_pause;
        self.events.push(GameEvent::Caught { by });
    }

    // ---------- keluaran ----------

    pub fn snapshot(&self) -> Result<Snapshot, MathError> {
        let percent = self.clock.percent();
        let level = wind_level(&self.config, percent);
        let stream = match &self.stream {
            Some(s) => Some(StreamView {
                rect: s.rect()?.as_array(),
                progress: s.progress(),
                eigenvalues: s.eigenvalues().to_vec(),
                jumpable: s.jumpable()?,
            }),
            None => None,
        };
        let camera_max = (self.map.width - SCREEN_WIDTH).max(0.0);
        Ok(Snapshot {
            status: self.status,
            rain_percent: percent,
            remaining_seconds: self.clock.remaining(),
            weather: phase(&self.config, percent),
            wind_stage: wind_stage(level),
            wind_push: level.map_or(0.0, |i| self.config.wind_push[i]),
            checkpoint: self.checkpoint as u32,
            attempts: self.attempts,
            camera_x: (self.player.position.x - SCREEN_WIDTH / 2.0).clamp(0.0, camera_max),
            player: PlayerView {
                x: self.player.position.x,
                y: self.player.position.y,
                facing: [self.player.facing.x, self.player.facing.y],
                animation: if self.status == GameStatus::Respawning {
                    "down".to_string()
                } else {
                    self.player.animation(self.moving).to_string()
                },
                wet: self.player.wet_timer > 0.0,
                hiding: self.player.hiding(),
            },
            enemies: self
                .enemies
                .iter()
                .map(|e| EnemyView {
                    kind: e.kind,
                    x: e.position.x,
                    y: e.position.y,
                    facing: [e.facing.x, e.facing.y],
                    mode: e.mode,
                    range: e.profile().range,
                    cone_degrees: e.profile().cone_degrees,
                })
                .collect(),
            vehicles: self
                .vehicles
                .iter()
                .map(|v| VehicleView { kind: v.kind, rect: v.rect().as_array() })
                .collect(),
            stream,
        })
    }

    /// Menjalankan analisis T01-T13. Jika Gato diam atau belum ada angin, dipakai contoh
    /// (berjalan ke kiri dan angin tahap 1) agar analisis tetap bermakna.
    pub fn analysis(&self) -> Vec<AnalysisEntry> {
        let zero = Vector2::new(0.0, 0.0);
        let movement = if self.last_movement == zero {
            Vector2::new(-self.config.walk_speed, 0.0)
        } else {
            self.last_movement
        };
        let wind = if self.wind == zero { Vector2::new(self.config.wind_push[0], 0.0) } else { self.wind };
        let current = if self.last_current == zero { self.config.river_current } else { self.last_current };
        let velocity = vektor::add(vektor::add(movement, wind).unwrap_or(movement), zero).unwrap_or(movement);
        let (matrix, half_extent) = match &self.map.stream {
            Some(s) => (s.matrix, s.half_extent),
            None => (Matrix2 { data: [[3.0, 0.0], [0.0, 1.0]] }, Vector2::new(16.0, 540.0)),
        };
        let terrain_index = if self.player.in_mud { 2 } else if self.player.in_water { 1 } else { 0 };
        analysis::report(&AnalysisInputs {
            movement,
            wind,
            current,
            velocity,
            terrain_table: self.terrain.table.clone(),
            terrain_index,
            stream_matrix: matrix,
            stream_half_extent: half_extent,
        })
    }
}

#[cfg(test)]
#[path = "tests/shell_test.rs"]
mod tests;
