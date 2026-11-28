//! What each tool does, shown with more life (W6, as docs.synaps.app): a
//! short explanation, the result to expect and a small animation that
//! draws it, on the tools' cards when the mouse rests on them and in the
//! «Aprender» page of the start screen.

use eframe::egui::{self, Color32, CornerRadius, Painter, Pos2, Rect, Stroke, Ui, Vec2};

use super::theme::Palette;
use super::widgets::strong_font;

/// How a tool's animation draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Wall,
    Slab,
    Door,
    Window,
    Roof,
    Stair,
    Room,
    Dimension,
    Column,
    Object,
}

/// A tool explained.
pub struct Guide {
    /// The tile's name, as in the tools.
    pub tool: &'static str,
    pub what: &'static str,
    pub result: &'static str,
    pub motion: Motion,
}

pub const GUIDES: &[Guide] = &[
    Guide {
        tool: "Muro",
        what: "Dos clics por la línea del muro; sigue pinchando para encadenarlos. Teclea la longitud en mm y Intro para ir exacto.",
        result: "Muros con sus capas, unidos en las esquinas y en T por prioridad de material.",
        motion: Motion::Wall,
    },
    Guide {
        tool: "Forjado",
        what: "Pincha sus esquinas, dibuja un rectángulo o usa la varita dentro de unos muros.",
        result: "Un forjado con su canto y sus capas, a la cota de la planta; los muros lo respetan.",
        motion: Motion::Slab,
    },
    Guide {
        tool: "Puerta",
        what: "Pincha sobre un muro: se coloca centrada en el clic. Espacio o las flechas la giran.",
        result: "El hueco en el muro, la hoja y su barrido en planta, la carpintería en 3D.",
        motion: Motion::Door,
    },
    Guide {
        tool: "Ventana",
        what: "Pincha sobre un muro; el antepecho y la altura salen del tipo.",
        result: "El hueco con su carpintería, vierteaguas y alféizar; en alzado, con sus hojas.",
        motion: Motion::Window,
    },
    Guide {
        tool: "Cubierta",
        what: "Pincha el contorno del alero o elige unos muros; cada lado decide si vierte agua.",
        result: "Faldones con su pendiente, limatesas y limahoyas resueltas y los muros recortados debajo.",
        motion: Motion::Roof,
    },
    Guide {
        tool: "Escalera",
        what: "Dos clics: el arranque y la dirección. La altura de la planta decide cuántos peldaños.",
        result: "Tramos, mesetas y barandillas que cumplen huella y tabica; la planta con su flecha.",
        motion: Motion::Stair,
    },
    Guide {
        tool: "Local",
        what: "Un clic dentro de unos muros cerrados; el local sigue a los muros si se mueven.",
        result: "El nombre, la superficie útil y el pavimento, en planta y en las tablas.",
        motion: Motion::Room,
    },
    Guide {
        tool: "Cota",
        what: "Pincha dos puntos y dónde va la línea; se ata a lo que mide.",
        result: "Una cota que cambia sola cuando cambia lo acotado.",
        motion: Motion::Dimension,
    },
    Guide {
        tool: "Pilar",
        what: "Un clic donde va; en los cruces de ejes se pega a ellos.",
        result: "Un pilar de su sección y material, de suelo a techo, que corta los muros que atraviesa.",
        motion: Motion::Column,
    },
    Guide {
        tool: "Objeto",
        what: "Elige el mueble en la galería y pincha donde va; se apoya en la pared más cercana.",
        result: "El mueble con su dibujo de planta, su modelo 3D y su lugar en las mediciones.",
        motion: Motion::Object,
    },
];

/// The guide of a tool, by the name of its tile.
pub fn guide(tool: &str) -> Option<&'static Guide> {
    GUIDES.iter().find(|g| g.tool == tool)
}

/// The card of a guide: the animation over its words. `t` is the time in
/// seconds; the animation loops every few seconds.
pub fn card(ui: &mut Ui, g: &Guide, width: f32) {
    ui.vertical(|ui| {
        ui.set_width(width);
        card_inner(ui, g, width);
    });
}

fn card_inner(ui: &mut Ui, g: &Guide, width: f32) {
    let p = Palette::current(ui.ctx());
    let t = ui.input(|i| i.time);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, width * 0.5), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), Color32::WHITE);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, p.line),
        egui::StrokeKind::Inside,
    );
    animate(
        &ui.painter().with_clip_rect(rect),
        rect.shrink(10.0),
        g.motion,
        t,
        &p,
    );
    ui.ctx().request_repaint();
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(g.tool)
            .font(strong_font(13.0))
            .color(p.text),
    );
    ui.add_space(2.0);
    ui.add(egui::Label::new(egui::RichText::new(g.what).color(p.text)).wrap());
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(format!("Resultado: {}", g.result))
                .small()
                .color(p.muted),
        )
        .wrap(),
    );
}

/// Draws the moment `t` of a motion in `r`: a few seconds drawing, a
/// moment still, and again.
pub fn animate(painter: &Painter, r: Rect, motion: Motion, t: f64, p: &Palette) {
    const LOOP: f64 = 3.6;
    let k = ((t % LOOP) / (LOOP - 0.9)).min(1.0) as f32;
    let ease = 1.0 - (1.0 - k).powi(3);
    let at = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    let lerp = |a: Pos2, b: Pos2, s: f32| a + (b - a) * s;
    let ink = Color32::from_gray(40);
    let wall = Color32::from_gray(70);
    let soft = Color32::from_rgb(232, 120, 84);
    let thick = r.height() * 0.09;
    let thin = Stroke::new(1.2, ink);
    let cursor = |pos: Pos2| {
        painter.circle_stroke(pos, 4.0, Stroke::new(1.4, p.accent));
        painter.line_segment(
            [pos - Vec2::new(8.0, 0.0), pos + Vec2::new(8.0, 0.0)],
            Stroke::new(1.0, p.accent),
        );
        painter.line_segment(
            [pos - Vec2::new(0.0, 8.0), pos + Vec2::new(0.0, 8.0)],
            Stroke::new(1.0, p.accent),
        );
    };
    // A wall from a to b drawn up to `s`.
    let wall_band = |a: Pos2, b: Pos2, s: f32| {
        let e = lerp(a, b, s);
        if (e - a).length() > 0.5 {
            painter.line_segment([a, e], Stroke::new(thick, wall));
        }
        e
    };
    match motion {
        Motion::Wall => {
            let pts = [at(0.1, 0.8), at(0.1, 0.2), at(0.6, 0.2), at(0.9, 0.2)];
            let total = 3.0;
            let mut last = pts[0];
            for i in 0..3 {
                let s = (ease * total - i as f32).clamp(0.0, 1.0);
                if s > 0.0 {
                    last = wall_band(pts[i], pts[i + 1], s);
                }
            }
            if k < 1.0 {
                cursor(last);
                painter.text(
                    last + Vec2::new(10.0, -10.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{:.0}", 4500.0 * ease),
                    egui::FontId::monospace(10.0),
                    p.accent,
                );
            }
        }
        Motion::Slab => {
            let c = [at(0.15, 0.2), at(0.85, 0.2), at(0.85, 0.8), at(0.15, 0.8)];
            let n = (ease * 4.0).floor() as usize;
            for i in 0..n.min(4) {
                painter.line_segment([c[i], c[(i + 1) % 4]], Stroke::new(1.6, ink));
            }
            if n < 4 {
                let s = ease * 4.0 - n as f32;
                let e = lerp(c[n], c[(n + 1) % 4], s);
                painter.line_segment([c[n], e], Stroke::new(1.6, p.accent));
                cursor(e);
            } else {
                painter.rect_filled(
                    Rect::from_two_pos(c[0], c[2]),
                    0.0,
                    Color32::from_rgb(214, 221, 230),
                );
                painter.rect_stroke(
                    Rect::from_two_pos(c[0], c[2]),
                    0.0,
                    Stroke::new(1.6, ink),
                    egui::StrokeKind::Middle,
                );
            }
        }
        Motion::Door | Motion::Window => {
            let a = at(0.05, 0.55);
            let b = at(0.95, 0.55);
            painter.line_segment([a, b], Stroke::new(thick, wall));
            let w = r.width() * 0.26;
            let x = r.left() + r.width() * (0.3 + 0.2 * ease);
            let gap = Rect::from_center_size(Pos2::new(x, a.y), Vec2::new(w, thick + 2.0));
            painter.rect_filled(gap, 0.0, Color32::WHITE);
            if motion == Motion::Door {
                let hinge = gap.left_top();
                let open = ease * std::f32::consts::FRAC_PI_2;
                let leaf = hinge + Vec2::new(w * open.cos(), -w * open.sin());
                painter.line_segment([hinge, leaf], Stroke::new(2.0, ink));
                let arc: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let a = open * i as f32 / 12.0;
                        hinge + Vec2::new(w * a.cos(), -w * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(arc, thin));
            } else {
                painter.line_segment(
                    [gap.left_center(), gap.right_center()],
                    Stroke::new(1.0, ink),
                );
                painter.line_segment(
                    [
                        gap.left_top() + Vec2::new(0.0, 2.0),
                        gap.right_top() + Vec2::new(0.0, 2.0),
                    ],
                    thin,
                );
                painter.line_segment(
                    [
                        gap.left_bottom() - Vec2::new(0.0, 2.0),
                        gap.right_bottom() - Vec2::new(0.0, 2.0),
                    ],
                    thin,
                );
            }
            if k < 1.0 {
                cursor(Pos2::new(x, a.y));
            }
        }
        Motion::Roof => {
            let c = [at(0.1, 0.15), at(0.9, 0.15), at(0.9, 0.85), at(0.1, 0.85)];
            painter.add(egui::Shape::closed_line(c.to_vec(), Stroke::new(1.6, ink)));
            let ridge = [at(0.35, 0.5), at(0.65, 0.5)];
            let s = ease;
            let lines = [
                (c[0], ridge[0]),
                (c[3], ridge[0]),
                (c[1], ridge[1]),
                (c[2], ridge[1]),
            ];
            for (a, b) in lines {
                painter.line_segment([a, lerp(a, b, s)], thin);
            }
            if s > 0.9 {
                painter.line_segment([ridge[0], ridge[1]], Stroke::new(1.6, ink));
                painter.text(
                    at(0.5, 0.3),
                    egui::Align2::CENTER_CENTER,
                    "30°",
                    egui::FontId::proportional(10.0),
                    soft,
                );
            }
        }
        Motion::Stair => {
            let n = 9;
            let shown = (ease * n as f32).ceil() as usize;
            let w = r.width() * 0.7 / n as f32;
            for i in 0..shown.min(n) {
                let x = r.left() + r.width() * 0.15 + i as f32 * w;
                painter.rect_stroke(
                    Rect::from_min_size(
                        Pos2::new(x, at(0.0, 0.3).y),
                        Vec2::new(w, r.height() * 0.4),
                    ),
                    0.0,
                    thin,
                    egui::StrokeKind::Middle,
                );
            }
            if shown >= n {
                let y = at(0.0, 0.5).y;
                let a = Pos2::new(r.left() + r.width() * 0.15 + w * 0.5, y);
                let b = Pos2::new(r.left() + r.width() * 0.85 - w * 0.3, y);
                painter.line_segment([a, b], Stroke::new(1.2, soft));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        b + Vec2::new(6.0, 0.0),
                        b + Vec2::new(-2.0, -4.0),
                        b + Vec2::new(-2.0, 4.0),
                    ],
                    soft,
                    Stroke::NONE,
                ));
            }
        }
        Motion::Room => {
            let c = [at(0.1, 0.15), at(0.9, 0.15), at(0.9, 0.85), at(0.1, 0.85)];
            let alpha = (ease * 255.0) as u8;
            painter.rect_filled(
                Rect::from_two_pos(c[0], c[2]),
                0.0,
                Color32::from_rgba_unmultiplied(232, 120, 84, alpha / 5),
            );
            painter.add(egui::Shape::closed_line(
                c.to_vec(),
                Stroke::new(thick, wall),
            ));
            if ease > 0.4 {
                painter.text(
                    at(0.5, 0.45),
                    egui::Align2::CENTER_CENTER,
                    "Salón",
                    egui::FontId::proportional(12.0),
                    ink,
                );
                painter.text(
                    at(0.5, 0.62),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.2} m²", 24.6 * ease),
                    egui::FontId::proportional(10.0),
                    Color32::from_gray(90),
                );
            }
            if k < 0.4 {
                cursor(at(0.5, 0.5));
            }
        }
        Motion::Dimension => {
            painter.line_segment([at(0.1, 0.7), at(0.9, 0.7)], Stroke::new(thick, wall));
            let y = at(0.0, 0.35).y;
            let a = Pos2::new(at(0.1, 0.0).x, y);
            let e = lerp(a, Pos2::new(at(0.9, 0.0).x, y), ease);
            painter.line_segment([a, e], thin);
            for x in [a, e] {
                painter.line_segment(
                    [x + Vec2::new(-4.0, 4.0), x + Vec2::new(4.0, -4.0)],
                    Stroke::new(1.6, ink),
                );
                painter.line_segment([x, Pos2::new(x.x, at(0.0, 0.62).y)], Stroke::new(0.8, ink));
            }
            painter.text(
                lerp(a, e, 0.5) - Vec2::new(0.0, 4.0),
                egui::Align2::CENTER_BOTTOM,
                format!("{:.0}", 6250.0 * ease),
                egui::FontId::proportional(10.0),
                ink,
            );
        }
        Motion::Column => {
            painter.line_segment([at(0.05, 0.5), at(0.95, 0.5)], Stroke::new(0.8, soft));
            painter.line_segment([at(0.5, 0.05), at(0.5, 0.95)], Stroke::new(0.8, soft));
            let s = r.height() * 0.22 * ease;
            painter.rect_filled(
                Rect::from_center_size(at(0.5, 0.5), Vec2::splat(s)),
                0.0,
                wall,
            );
            if k < 1.0 {
                cursor(at(0.5, 0.5));
            }
        }
        Motion::Object => {
            painter.line_segment([at(0.05, 0.12), at(0.95, 0.12)], Stroke::new(thick, wall));
            let y = r.top() + r.height() * (0.75 - 0.45 * ease);
            let sofa = Rect::from_center_size(
                Pos2::new(at(0.5, 0.0).x, y + r.height() * 0.15),
                Vec2::new(r.width() * 0.5, r.height() * 0.3),
            );
            painter.rect_filled(
                sofa.translate(Vec2::new(2.0, 2.0)),
                CornerRadius::same(4),
                Color32::from_black_alpha(25),
            );
            painter.rect(
                sofa,
                CornerRadius::same(4),
                Color32::from_rgb(214, 221, 230),
                Stroke::new(1.2, ink),
                egui::StrokeKind::Middle,
            );
            let back = Rect::from_min_size(sofa.min, Vec2::new(sofa.width(), sofa.height() * 0.3));
            painter.rect_stroke(back, CornerRadius::same(3), thin, egui::StrokeKind::Middle);
        }
    }
}
