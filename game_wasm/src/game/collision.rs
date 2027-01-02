//! Tabrakan kotak (AABB), gerak menyusuri dinding, dan garis pandang.

use super::bridge::*;
use super::map::Rect;

pub fn blocked(center: Vector2, size: f32, solids: &[Rect]) -> bool {
    let body = Rect::from_center(center, size, size);
    solids.iter().any(|s| body.overlaps(s))
}

/// Geser sumbu X lalu sumbu Y secara terpisah; sumbu yang menabrak dibatalkan sehingga
/// entitas meluncur menyusuri dinding. Hasil dijepit ke dalam peta.
pub fn move_and_slide(
    position: Vector2,
    delta: Vector2,
    size: f32,
    solids: &[Rect],
    bounds: &Rect,
) -> Vector2 {
    let half = size / 2.0;
    let mut p = position;
    let nx = p.x + delta.x;
    if !blocked(Vector2::new(nx, p.y), size, solids) {
        p.x = nx;
    }
    let ny = p.y + delta.y;
    if !blocked(Vector2::new(p.x, ny), size, solids) {
        p.y = ny;
    }
    p.x = p.x.clamp(bounds.x + half, bounds.x + bounds.w - half);
    p.y = p.y.clamp(bounds.y + half, bounds.y + bounds.h - half);
    p
}

/// Apakah segmen a-b memotong kotak r (metode Liang-Barsky). Dipakai untuk garis pandang.
pub fn segment_intersects(a: Vector2, b: Vector2, r: &Rect) -> bool {
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let checks = [
        (-dx, a.x - r.x),
        (dx, r.x + r.w - a.x),
        (-dy, a.y - r.y),
        (dy, r.y + r.h - a.y),
    ];
    for (p, q) in checks {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                if t > t1 {
                    return false;
                }
                t0 = t0.max(t);
            } else {
                if t < t0 {
                    return false;
                }
                t1 = t1.min(t);
            }
        }
    }
    true
}
