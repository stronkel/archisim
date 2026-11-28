//! ArchiSim's mark (W6): the section of a house under a gable roof, white
//! on a blue tile, with one wall cut in terracotta and hatched and a door's
//! swing on the floor. The same drawing as the application icon, which
//! `scripts/make_icon.py` makes: keep the two in step.

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, Vec2};

const WHITE: Color32 = Color32::WHITE;
const TERRACOTTA: Color32 = Color32::from_rgb(232, 120, 84);
const HATCH: Color32 = Color32::from_rgb(255, 236, 226);
const TILE: Color32 = Color32::from_rgb(44, 104, 231);

/// Paints the mark filling the square `rect` (its tile is the whole
/// square, rounded as the icon).
pub fn paint(painter: &Painter, rect: Rect) {
    let s = rect.width().min(rect.height());
    let tile = Rect::from_center_size(rect.center(), Vec2::splat(s));
    // The tile, in the blue of the icon (its gradient is too fine to
    // see at the sizes of the window).
    let round = CornerRadius::same((s * 0.225).round().clamp(0.0, 255.0) as u8);
    painter.rect_filled(tile, round, TILE);
    // The drawing, from the icon's 1024 square (its tile is 100–924).
    let at = |x: f32, y: f32| {
        Pos2::new(
            tile.min.x + (x - 100.0) / 824.0 * s,
            tile.min.y + (y - 100.0) / 824.0 * s,
        )
    };
    let k = s / 824.0;
    let rect_of = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    painter.rect_filled(
        rect_of(220.0, 784.0, 804.0, 806.0),
        CornerRadius::ZERO,
        WHITE,
    );
    painter.rect_filled(
        rect_of(318.0, 410.0, 380.0, 784.0),
        CornerRadius::ZERO,
        WHITE,
    );
    let cut = rect_of(644.0, 410.0, 706.0, 784.0);
    painter.rect_filled(cut, CornerRadius::ZERO, TERRACOTTA);
    if s >= 40.0 {
        let hatch = painter.with_clip_rect(cut.intersect(painter.clip_rect()));
        let step = 30.0 * k;
        let mut x = cut.min.x - cut.height();
        while x < cut.max.x {
            hatch.line_segment(
                [
                    Pos2::new(x, cut.min.y),
                    Pos2::new(x + cut.height(), cut.max.y),
                ],
                Stroke::new((7.0 * k).max(0.8), HATCH),
            );
            x += step;
        }
    }
    painter.add(Shape::line(
        vec![at(214.0, 500.0), at(512.0, 236.0), at(810.0, 500.0)],
        Stroke::new(64.0 * k, WHITE),
    ));
    painter.circle_filled(at(512.0, 236.0), 32.0 * k, WHITE);
    // The door: its leaf and its swing.
    painter.rect_filled(
        rect_of(380.0, 614.0, 392.0, 784.0),
        CornerRadius::ZERO,
        WHITE,
    );
    let hinge = at(380.0, 784.0);
    let r = 170.0 * k;
    let swing: Vec<Pos2> = (0..=16)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_2 * i as f32 / 16.0;
            hinge + Vec2::new(r * a.sin(), -r * a.cos())
        })
        .collect();
    painter.add(Shape::line(swing, Stroke::new((8.0 * k).max(1.0), WHITE)));
}
