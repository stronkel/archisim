//! The numbered materials and legend of a section or a detail view: made
//! on request in the view's properties («Numerar los materiales»), then
//! the drawing's own: shape, size and letters chosen there, each number's
//! text, and the numbers and the legend moved with the mouse in the view.

use archisim_core::{
    DetailLegend, DraftViewId, LegendPlace, MarkShape, Point2, SectionId, UnderlaySource,
};
use eframe::egui::{self, Id, Rect, Ui};

use super::props::{self, group, row};
use super::*;

/// What is held while moving the legend's pieces with the mouse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum LegendGrab {
    /// A number (its index in the legend), and how far from its middle it
    /// was taken.
    Mark(usize, Point2),
    /// The legend's box, by a point that far from its corner.
    Box(Point2),
}

/// Where the legend of a view takes its section from: the section, the
/// zone of it shown (in its own metres) and how it is placed in the view
/// (a detail view's underlay: moved, turned and scaled).
#[derive(Debug, Clone, Copy)]
pub(super) struct LegendSource {
    pub view: u64,
    pub section: SectionId,
    pub frame: Option<(Point2, Point2)>,
    pub offset: Point2,
    pub rotation: f64,
    pub scale: f64,
    /// The view's scale (1:n).
    pub drawn: f64,
}

impl LegendSource {
    pub fn of_section(id: SectionId, drawn: f64) -> Self {
        LegendSource {
            view: id.0,
            section: id,
            frame: None,
            offset: Point2::new(0.0, 0.0),
            rotation: 0.0,
            scale: 1.0,
            drawn,
        }
    }

    /// A detail view's: its first section underlay.
    pub fn of_detail(model: &archisim_core::Model, id: DraftViewId) -> Option<Self> {
        let dv = model.draft_view(id)?;
        let u = dv
            .underlays
            .iter()
            .find(|u| !u.hidden && matches!(u.source, UnderlaySource::Section(_)))?;
        let UnderlaySource::Section(section) = u.source else {
            return None;
        };
        Some(LegendSource {
            view: id.0,
            section,
            frame: u.crop.map(|[a, b]| {
                (
                    Point2::new(a.x.min(b.x), a.y.min(b.y)),
                    Point2::new(a.x.max(b.x), a.y.max(b.y)),
                )
            }),
            offset: u.offset,
            rotation: u.rotation,
            scale: u.scale,
            drawn: dv.scale,
        })
    }

    /// A point of the section's drawing where it is in the view.
    pub fn in_view(&self, p: Point2) -> Point2 {
        let (s, c) = self.rotation.sin_cos();
        let q = Point2::new(p.x * self.scale, p.y * self.scale);
        Point2::new(
            self.offset.x + q.x * c - q.y * s,
            self.offset.y + q.x * s + q.y * c,
        )
    }

    /// A point of the view in the section's drawing.
    pub fn in_section(&self, p: Point2) -> Point2 {
        let (s, c) = self.rotation.sin_cos();
        let q = Point2::new(p.x - self.offset.x, p.y - self.offset.y);
        let r = Point2::new(q.x * c + q.y * s, -q.x * s + q.y * c);
        let k = self.scale.max(1e-9);
        Point2::new(r.x / k, r.y / k)
    }
}

impl ArchiSimApp {
    /// The group «Números y leyenda» of a section's or a detail view's
    /// properties.
    pub(super) fn legend_group(&mut self, ui: &mut Ui, src: LegendSource) {
        let legend = self.ed.model().detail_legend(src.view).cloned();
        group(
            ui,
            &format!("legend-{}", src.view),
            "Números y leyenda",
            |ui| {
                let Some(l) = legend else {
                    ui.label(
                    egui::RichText::new(
                        "Numera los materiales que corta la sección, con su leyenda. Luego puedes mover cada número y la leyenda en la vista.",
                    )
                    .small(),
                );
                    if ui
                        .add_sized(
                            [ui.available_width(), 24.0],
                            egui::Button::new("Numerar los materiales cortados"),
                        )
                        .clicked()
                    {
                        self.number_materials(src, None);
                    }
                    return;
                };
                let mut changed = l.clone();
                row(ui, "Forma", "Alrededor de cada número", |ui, w| {
                    let opts: Vec<(MarkShape, &str)> =
                        MarkShape::ALL.iter().map(|s| (*s, s.name())).collect();
                    changed.shape =
                        props::choice(ui, ("legend-shape", src.view), w, l.shape, &opts);
                });
                row(
                    ui,
                    "Tamaño (mm)",
                    "Radio de la forma, en el papel",
                    |ui, w| {
                        let mut v = l.size;
                        if ui
                            .add_sized(
                                [w - 8.0, 20.0],
                                egui::DragValue::new(&mut v)
                                    .range(0.8..=8.0)
                                    .speed(0.05)
                                    .fixed_decimals(1),
                            )
                            .changed()
                        {
                            changed.size = v;
                        }
                    },
                );
                row(
                    ui,
                    "Letra (mm)",
                    "Altura del texto de la leyenda",
                    |ui, w| {
                        let mut v = l.text_size;
                        if ui
                            .add_sized(
                                [w - 8.0, 20.0],
                                egui::DragValue::new(&mut v)
                                    .range(1.0..=8.0)
                                    .speed(0.05)
                                    .fixed_decimals(1),
                            )
                            .changed()
                        {
                            changed.text_size = v;
                        }
                    },
                );
                row(
                    ui,
                    "Leyenda",
                    "Dónde va; arrástrala en la vista para dejarla en otro sitio",
                    |ui, w| {
                        let mut opts: Vec<(u8, &str)> = LegendPlace::SIDES
                            .iter()
                            .enumerate()
                            .map(|(i, p)| (i as u8, p.name()))
                            .collect();
                        let current = match l.place {
                            LegendPlace::Right => 0,
                            LegendPlace::Left => 1,
                            LegendPlace::Above => 2,
                            LegendPlace::Below => 3,
                            LegendPlace::At(_) => {
                                opts.push((4, LegendPlace::At(Point2::new(0.0, 0.0)).name()));
                                4
                            }
                        };
                        let v = props::choice(ui, ("legend-place", src.view), w, current, &opts);
                        if v != current && v < 4 {
                            changed.place = LegendPlace::SIDES[v as usize];
                        }
                    },
                );
                row(
                    ui,
                    "Título",
                    "Encabeza la leyenda (vacío: sin título)",
                    |ui, w| {
                        if let Some(t) = super::text_edit_committed(
                            ui,
                            Id::unique(("legend-title", src.view)),
                            &l.title,
                            w - 8.0,
                        ) {
                            changed.title = t.trim().to_string();
                        }
                    },
                );
                ui.add_space(2.0);
                for (i, m) in l.marks.iter().enumerate() {
                    row(
                        ui,
                        &format!("{}", m.number),
                        "Lo que dice la leyenda",
                        |ui, w| {
                            if let Some(t) = super::text_edit_committed(
                                ui,
                                Id::unique(("legend-mark", src.view, i)),
                                &m.text,
                                w - 8.0,
                            ) {
                                if !t.trim().is_empty() {
                                    changed.marks[i].text = t.trim().to_string();
                                }
                            }
                        },
                    );
                }
                ui.horizontal(|ui| {
                ui.add_space(4.0);
                if ui
                    .button("Volver a numerar")
                    .on_hover_text("De nuevo desde lo que corta ahora la sección; los textos que cambiaste se quedan")
                    .clicked()
                {
                    self.number_materials(src, Some(&l));
                }
                if ui.button("Quitar").clicked() {
                    let r = self.ed.transact("Quitar la leyenda", |m| {
                        m.set_detail_legend(src.view, None)
                    });
                    self.report(r, "Números y leyenda quitados.");
                }
            });
                if changed != l {
                    let r = self.ed.transact("Leyenda del detalle", |m| {
                        m.set_detail_legend(src.view, Some(changed))
                    });
                    self.report(r, "Leyenda cambiada.");
                }
            },
        );
    }

    /// Numbers the materials the section cuts (within the detail's zone),
    /// keeping what was set before: the look, the texts changed.
    fn number_materials(&mut self, src: LegendSource, before: Option<&DetailLegend>) {
        let model = self.ed.model();
        let Some(sec) = model.section(src.section) else {
            return;
        };
        let d = archisim_plan::section::section_drawing(model, sec);
        let mut marks = archisim_plan::section::number_materials(model, &d, src.frame, src.drawn);
        if marks.is_empty() {
            self.complain("La sección no corta ningún material ahí.");
            return;
        }
        let mut legend = before.cloned().unwrap_or_default();
        if let Some(b) = before {
            for m in &mut marks {
                if let Some(old) = b.marks.iter().find(|o| o.material == m.material) {
                    m.text = old.text.clone();
                }
            }
        }
        legend.marks = marks;
        let n = legend.marks.len();
        let r = self.ed.transact("Numerar los materiales", |m| {
            m.set_detail_legend(src.view, Some(legend))
        });
        self.report(r, &format!("{n} materiales numerados, con su leyenda."));
    }

    /// The legend's numbers and box taken and moved with the mouse, in a
    /// view drawing the section through `src` (`rect` and `self.view`:
    /// the view on screen). Returns whether it took the mouse.
    pub(super) fn legend_drag(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        src: LegendSource,
    ) -> bool {
        let key = Id::unique(("legend-grab", src.view));
        let Some(l) = self.ed.model().detail_legend(src.view).cloned() else {
            ctx.data_mut(|d| d.remove::<LegendGrab>(key));
            return false;
        };
        let model = self.ed.model();
        let k = src.drawn / 1000.0;
        let frame = src.frame.unwrap_or_else(|| {
            match self
                .section_cache
                .as_ref()
                .filter(|c| c.section == src.section)
            {
                Some(c) => (c.drawing.lo, c.drawing.hi),
                None => model
                    .section(src.section)
                    .map(|s| {
                        let d = archisim_plan::section::section_drawing(model, s);
                        (d.lo, d.hi)
                    })
                    .unwrap_or((Point2::new(0.0, 0.0), Point2::new(1.0, 1.0))),
            }
        });
        let corner = archisim_plan::section::legend_corner(&l, frame, k);
        let (w, tall) = archisim_plan::section::legend_size(&l, k);
        let screen = |p: Point2| self.view.to_screen(rect, src.in_view(p));
        let r_px =
            (screen(Point2::new(0.0, 0.0)).distance(screen(Point2::new(l.size * k, 0.0)))).max(7.0);
        let held: Option<LegendGrab> = ctx.data(|d| d.get_temp(key));
        let pointer = response.hover_pos().or(response.interact_pointer_pos());
        let at = |pos: egui::Pos2| src.in_section(self.view.to_model(rect, pos));
        // What is under the cursor: a number first, then the box.
        let hit = |pos: egui::Pos2| -> Option<LegendGrab> {
            let p = at(pos);
            if let Some(i) = l
                .marks
                .iter()
                .position(|m| screen(m.label).distance(pos) <= r_px)
            {
                let m = &l.marks[i];
                return Some(LegendGrab::Mark(
                    i,
                    Point2::new(p.x - m.label.x, p.y - m.label.y),
                ));
            }
            let inside = p.x >= corner.x - 2.0 * k
                && p.x <= corner.x + w
                && p.y <= corner.y + 1.5 * k
                && p.y >= corner.y - tall;
            inside.then(|| LegendGrab::Box(Point2::new(p.x - corner.x, p.y - corner.y)))
        };
        if held.is_none() {
            if let Some(pos) = pointer.filter(|_| response.hovered()) {
                if hit(pos).is_some() {
                    ctx.set_cursor_icon(egui::CursorIcon::Grab);
                }
            }
            if response.drag_started_by(egui::PointerButton::Primary) {
                if let Some(g) = ctx.input(|i| i.pointer.press_origin()).and_then(hit) {
                    ctx.data_mut(|d| d.insert_temp(key, g));
                    return true;
                }
            }
            return false;
        }
        let Some(grab) = held else {
            return false;
        };
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        let Some(pos) = pointer else {
            return true;
        };
        let p = at(pos);
        let ink = egui::Color32::from_rgb(40, 110, 220);
        match grab {
            LegendGrab::Mark(i, off) => {
                let to = Point2::new(p.x - off.x, p.y - off.y);
                if let Some(m) = l.marks.get(i) {
                    painter
                        .line_segment([screen(m.anchor), screen(to)], egui::Stroke::new(1.5, ink));
                    painter.circle_stroke(screen(to), r_px, egui::Stroke::new(2.0, ink));
                }
                if response.drag_stopped() {
                    ctx.data_mut(|d| d.remove::<LegendGrab>(key));
                    let mut next = l.clone();
                    next.marks[i].label = to;
                    let r = self.ed.transact("Mover un número del detalle", |m| {
                        m.set_detail_legend(src.view, Some(next))
                    });
                    self.report(r, "Número movido.");
                }
            }
            LegendGrab::Box(off) => {
                let c = Point2::new(p.x - off.x, p.y - off.y);
                let a = screen(Point2::new(c.x - 2.0 * k, c.y + 1.5 * k));
                let b = screen(Point2::new(c.x + w, c.y - tall));
                painter.rect_stroke(
                    Rect::from_two_pos(a, b),
                    0.0,
                    egui::Stroke::new(2.0, ink),
                    egui::StrokeKind::Middle,
                );
                if response.drag_stopped() {
                    ctx.data_mut(|d| d.remove::<LegendGrab>(key));
                    let mut next = l.clone();
                    next.place = LegendPlace::At(c);
                    let r = self.ed.transact("Mover la leyenda", |m| {
                        m.set_detail_legend(src.view, Some(next))
                    });
                    self.report(r, "Leyenda movida.");
                }
            }
        }
        true
    }
}
