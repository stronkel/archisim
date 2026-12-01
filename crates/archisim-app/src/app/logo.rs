//! ArchiSim's mark (W6): a north arrow whose arms have come down to its
//! feet, so it reads as an A pointing north. Light on an ink tile. The
//! same drawing as the application icon, which `scripts/make_icon.py`
//! makes: keep the two in step (`OUTLINE` there and here).

use eframe::egui::epaint::{Mesh, PathShape, PathStroke};
use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Vec2};

/// The tile and the mark.
pub const INK: Color32 = Color32::from_rgb(18, 18, 18);
pub const PAPER: Color32 = Color32::from_rgb(244, 242, 236);

/// The mark in a 100 square: the tip, the right foot, the notch of the
/// base and the left foot, joined by cubic curves (each `[c1, c2, end]`)
/// and, along the base, by quadratic ones (`[c, end]`).
const TIP: [f32; 2] = [50.0, 6.0];
const RIGHT_FLANK: [[f32; 2]; 3] = [[53.12, 42.66], [59.72, 60.7], [80.0, 88.0]];
const BASE_RIGHT: [[f32; 2]; 2] = [[60.5, 74.0], [50.0, 72.0]];
const BASE_LEFT: [[f32; 2]; 2] = [[39.5, 74.0], [20.0, 88.0]];
const LEFT_FLANK: [[f32; 2]; 3] = [[40.28, 60.7], [46.88, 42.66], [50.0, 6.0]];
/// A point from which the whole outline is seen, to fill it as a fan.
const CENTRE: [f32; 2] = [50.0, 58.0];

/// The outline of the mark in its 100 square, as a closed polygon.
pub fn outline() -> Vec<[f32; 2]> {
    const N: usize = 24;
    let mut out = vec![TIP];
    let cubic = |out: &mut Vec<[f32; 2]>, from: [f32; 2], c: [[f32; 2]; 3]| {
        for i in 1..=N {
            let t = i as f32 / N as f32;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let p = [from, c[0], c[1], c[2]];
            out.push([
                (0..4).map(|k| w[k] * p[k][0]).sum(),
                (0..4).map(|k| w[k] * p[k][1]).sum(),
            ]);
        }
    };
    let quad = |out: &mut Vec<[f32; 2]>, from: [f32; 2], c: [[f32; 2]; 2]| {
        for i in 1..=N {
            let t = i as f32 / N as f32;
            let u = 1.0 - t;
            let w = [u * u, 2.0 * u * t, t * t];
            let p = [from, c[0], c[1]];
            out.push([
                (0..3).map(|k| w[k] * p[k][0]).sum(),
                (0..3).map(|k| w[k] * p[k][1]).sum(),
            ]);
        }
    };
    cubic(&mut out, TIP, RIGHT_FLANK);
    quad(&mut out, RIGHT_FLANK[2], BASE_RIGHT);
    quad(&mut out, BASE_RIGHT[1], BASE_LEFT);
    cubic(&mut out, BASE_LEFT[1], LEFT_FLANK);
    out.pop(); // the tip again
    out
}

/// Paints the mark alone in `colour`, filling the square `rect`.
pub fn paint_mark(painter: &Painter, rect: Rect, colour: Color32) {
    let s = rect.width().min(rect.height());
    let origin = rect.center() - Vec2::splat(s / 2.0);
    let at = |p: [f32; 2]| origin + Vec2::new(p[0], p[1]) * (s / 100.0);
    let points: Vec<Pos2> = outline().into_iter().map(at).collect();
    // The outline is not convex: a fan from a point that sees all of it.
    let mut mesh = Mesh::default();
    mesh.colored_vertex(at(CENTRE), colour);
    for &p in &points {
        mesh.colored_vertex(p, colour);
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(Shape::mesh(mesh));
    // A hairline round it, so its edges are as smooth as the text's.
    painter.add(PathShape::closed_line(
        points,
        PathStroke::new((s / 100.0).clamp(0.5, 1.0), colour),
    ));
}

/// Paints the application icon filling the square `rect`: the ink tile,
/// rounded as the icon, with the mark in paper (larger in small tiles,
/// where its fine tip would vanish; the icon's small sizes do the same).
pub fn paint(painter: &Painter, rect: Rect) {
    let s = rect.width().min(rect.height());
    let tile = Rect::from_center_size(rect.center(), Vec2::splat(s));
    let round = CornerRadius::same((s * 0.225).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(tile, round, INK);
    paint_mark(
        painter,
        Rect::from_center_size(tile.center(), Vec2::splat(s * mark_share(s))),
        PAPER,
    );
}

/// How much of the tile the mark takes, by the tile's size in pixels.
fn mark_share(size: f32) -> f32 {
    if size < 48.0 {
        0.8
    } else {
        0.68
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fan fills the mark only if its centre sees every edge: each
    /// triangle of the fan must turn the same way.
    #[test]
    fn the_mark_is_seen_whole_from_its_centre() {
        let pts = outline();
        let c = CENTRE;
        let mut sign = 0.0f32;
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let cross = (a[0] - c[0]) * (b[1] - c[1]) - (a[1] - c[1]) * (b[0] - c[0]);
            if cross.abs() < 1e-6 {
                continue;
            }
            if sign == 0.0 {
                sign = cross.signum();
            }
            assert_eq!(cross.signum(), sign, "edge {i} is hidden from the centre");
        }
    }
}
