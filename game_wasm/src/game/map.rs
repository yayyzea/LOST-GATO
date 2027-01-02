//! Data peta. `Map::placeholder()` adalah peta sementara berukuran 15360 x 1080 px;
//! semua posisi bisa diganti tanpa mengubah aturan permainan.

use super::bridge::*;
use super::config::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn from_center(c: Vector2, w: f32, h: f32) -> Self {
        Self { x: c.x - w / 2.0, y: c.y - h / 2.0, w, h }
    }
    pub fn center(&self) -> Vector2 {
        Vector2::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
    pub fn contains(&self, p: Vector2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
    /// Jarak terdekat dari titik ke kotak (0 jika di dalam).
    pub fn distance_to(&self, p: Vector2) -> f32 {
        let dx = (self.x - p.x).max(0.0).max(p.x - (self.x + self.w));
        let dy = (self.y - p.y).max(0.0).max(p.y - (self.y + self.h));
        dx.hypot(dy)
    }
    pub fn is_valid(&self) -> bool {
        [self.x, self.y, self.w, self.h].iter().all(|v| v.is_finite()) && self.w > 0.0 && self.h > 0.0
    }
    pub fn as_array(&self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
    /// Sisi terpendek <= 1 tile: bisa dilompati (aturan keputusan tim).
    pub fn jumpable(&self) -> bool {
        self.w.min(self.h) <= TILE_SIZE + EPS
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObstacleKind {
    Tree,
    Rock,
    Fence,
    House,
}

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub kind: ObstacleKind,
    pub rect: Rect,
}

impl Obstacle {
    /// Batu dan pagar setinggi satu tile boleh dilompati.
    pub fn jumpable(&self) -> bool {
        matches!(self.kind, ObstacleKind::Rock | ObstacleKind::Fence) && self.rect.jumpable()
    }
    /// Pohon, pagar, dan bangunan menghalangi pandangan hewan.
    pub fn blocks_sight(&self) -> bool {
        matches!(self.kind, ObstacleKind::Tree | ObstacleKind::Fence | ObstacleKind::House)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterKind {
    River,
    Pond,
    Puddle,
}

#[derive(Clone, Copy, Debug)]
pub struct WaterZone {
    pub kind: WaterKind,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum EnemyKind {
    Mpl,
    Dog,
    WildCat,
    Snake,
}

#[derive(Clone, Debug)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub position: Vector2,
    /// Titik jalur patroli (bolak-balik). Kosong atau satu titik = diam.
    pub patrol: Vec<Vector2>,
    pub facing: Vector2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum VehicleKind {
    Bajaj,
    Motor,
}

#[derive(Clone, Copy, Debug)]
pub struct VehicleLane {
    pub kind: VehicleKind,
    pub start: Vector2,
    pub end: Vector2,
    pub speed: f32,
}

/// Sungai kecil yang melebar. `matrix` bekerja pada setengah-ukuran (half_extent) sungai;
/// nilai eigennya menentukan faktor pelebaran tiap arah eigen.
#[derive(Clone, Copy, Debug)]
pub struct StreamSpec {
    pub center: Vector2,
    pub half_extent: Vector2,
    pub matrix: Matrix2,
}

#[derive(Clone, Debug)]
pub struct Map {
    pub width: f32,
    pub height: f32,
    pub start: Vector2,
    pub goal: Rect,
    pub obstacles: Vec<Obstacle>,
    pub water: Vec<WaterZone>,
    pub mud: Vec<Rect>,
    pub boxes: Vec<Rect>,
    /// Posisi checkpoint urut dari titik awal menuju rumah (x menurun).
    pub checkpoints: Vec<Vector2>,
    pub enemies: Vec<EnemySpawn>,
    pub vehicles: Vec<VehicleLane>,
    pub stream: Option<StreamSpec>,
}

impl Map {
    /// Peta kosong untuk pengujian: tanpa objek, awal di kanan, rumah di kiri.
    pub fn blank() -> Map {
        Map {
            width: MAP_WIDTH,
            height: MAP_HEIGHT,
            start: Vector2::new(15240.0, 540.0),
            goal: Rect::new(120.0, 380.0, 200.0, 320.0),
            obstacles: Vec::new(),
            water: Vec::new(),
            mud: Vec::new(),
            boxes: Vec::new(),
            checkpoints: vec![Vector2::new(11520.0, 540.0), Vector2::new(5760.0, 540.0)],
            enemies: Vec::new(),
            vehicles: Vec::new(),
            stream: None,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.height)
    }

    pub fn placeholder() -> Map {
        let mut m = Map::blank();
        // Rumah di ujung kiri, halaman rumah di depannya.
        m.obstacles.push(Obstacle { kind: ObstacleKind::House, rect: Rect::new(0.0, 380.0, 120.0, 320.0) });
        // Pohon di sisi atas dan bawah; koridor tengah (y 340-740) dibiarkan terbuka.
        for i in 0..40 {
            let x = 700.0 + i as f32 * 350.0;
            let y = if i % 2 == 0 { 120.0 + ((i * 37) % 160) as f32 } else { 830.0 + ((i * 53) % 160) as f32 };
            m.obstacles.push(Obstacle { kind: ObstacleKind::Tree, rect: Rect::new(x, y, 40.0, 56.0) });
        }
        // Batu dan pagar 1 tile yang bisa dilompati.
        for &(x, y) in &[(13200.0, 520.0), (9800.0, 560.0), (3000.0, 500.0)] {
            m.obstacles.push(Obstacle { kind: ObstacleKind::Rock, rect: Rect::new(x, y, 32.0, 32.0) });
        }
        for &(x, y) in &[(12400.0, 480.0), (7000.0, 600.0), (1500.0, 540.0)] {
            m.obstacles.push(Obstacle { kind: ObstacleKind::Fence, rect: Rect::new(x, y, 32.0, 32.0) });
        }
        // Air: kolam, genangan (1 tile, bisa dilompati).
        m.water.push(WaterZone { kind: WaterKind::Pond, rect: Rect::new(12600.0, 600.0, 240.0, 160.0) });
        for &(x, y) in &[(10200.0, 500.0), (4300.0, 560.0), (2100.0, 520.0)] {
            m.water.push(WaterZone { kind: WaterKind::Puddle, rect: Rect::new(x, y, 32.0, 32.0) });
        }
        m.mud.push(Rect::new(7600.0, 480.0, 200.0, 120.0));
        m.mud.push(Rect::new(3500.0, 600.0, 160.0, 100.0));
        // Kardus persembunyian dekat jalur patroli.
        for &(x, y) in &[(13900.0, 430.0), (11200.0, 650.0), (6700.0, 420.0), (4400.0, 620.0)] {
            m.boxes.push(Rect::new(x, y, 32.0, 32.0));
        }
        let v = Vector2::new;
        m.enemies = vec![
            EnemySpawn { kind: EnemyKind::Mpl, position: v(13500.0, 700.0), patrol: vec![v(13500.0, 700.0), v(13500.0, 300.0)], facing: v(0.0, -1.0) },
            EnemySpawn { kind: EnemyKind::Dog, position: v(11000.0, 400.0), patrol: vec![v(11000.0, 400.0), v(11000.0, 800.0)], facing: v(0.0, 1.0) },
            EnemySpawn { kind: EnemyKind::Mpl, position: v(6500.0, 300.0), patrol: vec![v(6500.0, 300.0), v(6500.0, 700.0)], facing: v(0.0, 1.0) },
            EnemySpawn { kind: EnemyKind::Dog, position: v(4200.0, 500.0), patrol: vec![v(4200.0, 500.0), v(4600.0, 500.0)], facing: v(1.0, 0.0) },
            EnemySpawn { kind: EnemyKind::WildCat, position: v(14300.0, 600.0), patrol: vec![], facing: v(-1.0, 0.0) },
            EnemySpawn { kind: EnemyKind::WildCat, position: v(8000.0, 420.0), patrol: vec![], facing: v(-1.0, 0.0) },
            EnemySpawn { kind: EnemyKind::Snake, position: v(12200.0, 620.0), patrol: vec![], facing: v(-1.0, 0.0) },
            EnemySpawn { kind: EnemyKind::Snake, position: v(2600.0, 560.0), patrol: vec![], facing: v(-1.0, 0.0) },
        ];
        // Jalan raya: bajaj 5 tile/detik, motor 8 tile/detik; kendaraan tidak berbalik arah.
        m.vehicles = vec![
            VehicleLane { kind: VehicleKind::Bajaj, start: v(10000.0, -64.0), end: v(10000.0, 1144.0), speed: 160.0 },
            VehicleLane { kind: VehicleKind::Motor, start: v(5000.0, 1144.0), end: v(5000.0, -64.0), speed: 256.0 },
        ];
        // Sungai kecil vertikal selebar 1 tile yang melintang di seluruh tinggi peta.
        m.stream = Some(StreamSpec {
            center: v(9000.0, 540.0),
            half_extent: v(16.0, 540.0),
            matrix: Matrix2 { data: [[3.0, 0.0], [0.0, 1.0]] },
        });
        m
    }

    pub fn validate(&self) -> Result<(), MathError> {
        let points = [self.start, self.width_height()];
        if points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            return Err(MathError::NonFiniteValue);
        }
        if self.width <= 0.0 || self.height <= 0.0 {
            return Err(MathError::InvalidValue);
        }
        let bounds = self.bounds();
        let rects = self
            .obstacles
            .iter()
            .map(|o| &o.rect)
            .chain(self.water.iter().map(|w| &w.rect))
            .chain(&self.mud)
            .chain(&self.boxes)
            .chain([&self.goal]);
        for r in rects {
            if !r.is_valid() {
                return Err(MathError::InvalidValue);
            }
        }
        if !bounds.contains(self.start) {
            return Err(MathError::InvalidValue);
        }
        // Checkpoint harus urut dari kanan ke kiri (x menurun) dan di dalam peta.
        let ordered = self.checkpoints.windows(2).all(|w| w[0].x > w[1].x);
        if !ordered || self.checkpoints.iter().any(|c| !bounds.contains(*c)) {
            return Err(MathError::InvalidValue);
        }
        if self.vehicles.iter().any(|v| v.speed <= 0.0 || !v.speed.is_finite()) {
            return Err(MathError::InvalidValue);
        }
        if let Some(s) = &self.stream {
            if s.half_extent.x <= 0.0 || s.half_extent.y <= 0.0 {
                return Err(MathError::InvalidValue);
            }
        }
        Ok(())
    }

    fn width_height(&self) -> Vector2 {
        Vector2::new(self.width, self.height)
    }
}
