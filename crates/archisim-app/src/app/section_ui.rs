//! Sections and elevations: the section tool in plan, their views in tabs
//! (drawn by `archisim_plan::section` from the same solids as the 3D and
//! the IFC) and their properties.

use super::widgets::SwitchExt as _;
use archisim_core::{OpeningId, SectionId, SectionKind, ViewRef};
use archisim_plan::section::{render_section, section_drawing, SectionDrawing};
use eframe::egui::{self, Id, Ui};

use super::icons::Icon;
use super::props::{self, group, row, text_row};
use super::*;

/// The section tool: its first point while drawing, and how deep the next
/// section sees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionTool {
    pub anchor: Option<Point2>,
    pub depth: f64,
}

impl Default for SectionTool {
    fn default() -> Self {
        Self {
            anchor: None,
            depth: 8.0,
        }
    }
}

/// What the picture of a section on screen depends on.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionKey {
    lo: Point2,
    hi: Point2,
    size: [usize; 2],
    scale: f64,
    thin_lines: bool,
    focus: archisim_core::DisciplineFocus,
    hidden: std::collections::BTreeSet<archisim_core::ElementDiscipline>,
    /// The section's own look (its style, its discipline).
    style: archisim_core::ViewStyle,
}

/// How a section is drawn for the picture of `key`.
fn section_options(key: &SectionKey) -> archisim_plan::PlanOptions {
    let (lo, hi) = (key.lo, key.hi);
    let px_per_m = key.size[0] as f64 / (hi.x - lo.x).max(1e-9);
    archisim_plan::PlanOptions {
        viewport: Some((lo, hi)),
        scale: key.scale,
        thin_lines: key.thin_lines,
        px_per_mm: Some(px_per_m * key.scale / 1000.0),
        style: archisim_core::ViewStyle {
            focus: key.focus,
            hidden_disciplines: key.hidden.clone(),
            ..key.style.clone()
        },
        ..archisim_plan::PlanOptions::default()
    }
}

/// How many sections seen before keep their drawing.
const STASHED: usize = 4;

/// The drawing of the section shown, worked out once per revision of the
/// model, and its picture on screen.
impl SectionCache {
    /// The lowest and highest point of its drawing.
    pub(super) fn bounds(&self) -> (archisim_core::Point2, archisim_core::Point2) {
        (self.drawing.lo, self.drawing.hi)
    }
}

pub struct SectionCache {
    pub(super) revision: u64,
    pub(super) section: SectionId,
    phase_view: archisim_plan::phases::PhaseView,
    pub(super) drawing: std::sync::Arc<SectionDrawing>,
    pub(super) picture: super::picture::Picture<SectionKey>,
}

/// What a section's drawing is of: the model's revision, the section and
/// the phases shown.
pub type DrawingKey = (u64, SectionId, archisim_plan::phases::PhaseView);

/// Depths offered by the tool (metres).
const DEPTHS: [f64; 5] = [2.0, 4.0, 8.0, 15.0, 30.0];

impl ArchiSimApp {
    /// The section of the active tab, if it shows one.
    pub(super) fn active_section(&self) -> Option<SectionId> {
        match self.tabs.get(self.active_tab).map(|t| t.kind) {
            Some(TabKind::Section(id)) => Some(id),
            _ => None,
        }
    }

    /// A click of the section tool.
    pub(super) fn section_click(&mut self, p: Point2) {
        match self.section_tool.anchor {
            None => self.section_tool.anchor = Some(p),
            Some(a) if a.approx_eq(p) => {}
            Some(a) => {
                self.section_tool.anchor = None;
                match self.ed.add_section(a, p, self.section_tool.depth) {
                    Ok(id) => {
                        self.ed.selection = [Element::Section(id)].into_iter().collect();
                        let title = self
                            .ed
                            .model()
                            .section(id)
                            .map(|s| s.title())
                            .unwrap_or_default();
                        self.say(format!(
                            "{title} creada. Doble clic en su marca (o «Abrir vista») para verla."
                        ));
                    }
                    Err(e) => self.complain(format!("No se puede crear la sección: {e}.")),
                }
            }
        }
    }

    /// Makes the four elevations around the building.
    pub(super) fn create_elevations(&mut self) {
        match self.ed.add_elevations() {
            Ok(ids) if ids.is_empty() => {
                if self
                    .ed
                    .model()
                    .sections()
                    .any(|s| s.kind == SectionKind::Elevation)
                {
                    self.say("Los cuatro alzados ya existen.");
                } else {
                    self.complain("No hay nada que ver en alzado: dibuja algún elemento antes.");
                }
            }
            Ok(ids) => {
                self.say(format!(
                    "{} alzados creados, con su marca en planta. Ábrelos desde el navegador.",
                    ids.len()
                ));
            }
            Err(e) => self.complain(format!("No se pueden crear los alzados: {e}.")),
        }
    }

    /// The line being drawn, with an arrow to the side it will look at.
    pub(super) fn draw_section_preview(&self, painter: &egui::Painter, rect: Rect) {
        let (Tool::Section, Some(c), Some(a)) = (self.tool, self.cursor, self.section_tool.anchor)
        else {
            return;
        };
        let (pa, pb) = (
            self.view.to_screen(rect, a),
            self.view.to_screen(rect, c.point),
        );
        dashed(painter, pa, pb, ACCENT);
        if let Some(u) = (c.point - a).normalized() {
            let look = u.perp_left();
            let mid = a + (c.point - a) * 0.5;
            let m = self.view.to_screen(rect, mid);
            let tip = self
                .view
                .to_screen(rect, mid + look * self.view.to_metres(28.0));
            painter.arrow(m, tip - m, Stroke::new(2.0, ACCENT));
        }
        let d = c.point - a;
        self.draw_label(
            painter,
            rect,
            c.point,
            format!(
                "Sección {}   L {}",
                self.ed.model().next_section_name(),
                crate::units::fmt_len(d.length())
            ),
        );
    }

    // ---- The view --------------------------------------------------------

    /// Keeps the drawing of the section shown up to date. Working it out
    /// can take seconds in a big building: then it is done on another
    /// thread while the one before stays on screen.
    pub(super) fn refresh_section(&mut self, ctx: &egui::Context, id: SectionId) {
        let revision = self.ed.revision();
        let phase_view = self.phase_view;
        let up_to_date = |c: &SectionCache| {
            c.revision == revision && c.section == id && c.phase_view == phase_view
        };
        if self.section_cache.as_ref().is_some_and(up_to_date) {
            return;
        }
        // A section seen before, unchanged since: back to it as it was.
        if let Some(i) = self.section_stash.iter().position(up_to_date) {
            let back = self.section_stash.remove(i);
            if let Some(old) = self.section_cache.replace(back) {
                self.stash_section(old);
            }
            return;
        }
        let want: DrawingKey = (revision, id, phase_view);
        if let Some(p) = self.section_pending.as_ref().filter(|p| p.key == want) {
            if let Some(why) = p.failed() {
                // Failed aside: once more here, guarded (0.92.1).
                self.section_pending = None;
                self.section_failed = None;
                let model = self.shared_model();
                let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let sec = model.section(id).cloned()?;
                    let phased = archisim_plan::phases::phase_model(&model, phase_view);
                    Some(section_drawing(phased.as_ref().unwrap_or(&model), &sec))
                }));
                match made {
                    Ok(drawing) => self.install_section(want, drawing),
                    Err(e) => {
                        let again = super::background::panic_text(e.as_ref());
                        crate::crash::write(&format!("Sección aparte: {why}; al momento: {again}"));
                        self.section_failed = Some((want, again));
                    }
                }
                return;
            }
            match p.take() {
                Some(drawing) => {
                    self.section_pending = None;
                    self.install_section(want, drawing);
                }
                None => ctx.request_repaint_after(std::time::Duration::from_millis(30)),
            }
            return;
        }
        if self
            .section_failed
            .as_ref()
            .is_some_and(|(k, _)| *k == want)
        {
            return;
        }
        self.section_failed = None;
        let model = self.shared_model();
        if model.section(id).is_none() {
            return;
        }
        let took = self.section_took.clone();
        let model_for = model.clone();
        let work = move || {
            let model = model_for;
            let started = web_time::Instant::now();
            let sec = model.section(id).cloned();
            let phased = archisim_plan::phases::phase_model(&model, phase_view);
            let m = phased.as_ref().unwrap_or(&model);
            let drawing = sec.map(|sec| section_drawing(m, &sec));
            if let Ok(mut t) = took.lock() {
                *t = started.elapsed();
            }
            drawing
        };
        let last = self.section_took.lock().map(|t| *t).unwrap_or_default();
        if !super::picture::aside(last, self.at_once, &model) {
            self.section_pending = None;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
                Ok(drawing) => self.install_section(want, drawing),
                Err(e) => {
                    let why = super::background::panic_text(e.as_ref());
                    crate::crash::write(&format!("Sección: {why}"));
                    self.section_failed = Some((want, why));
                }
            }
        } else {
            self.section_pending = Some(super::background::Pending::start(want, work));
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }

    /// Puts the drawing of `key` on screen; the picture of the same
    /// section shown before stays until the new one is made.
    fn install_section(&mut self, key: DrawingKey, drawing: Option<SectionDrawing>) {
        let Some(drawing) = drawing else {
            return;
        };
        let (revision, section, phase_view) = key;
        let picture = match self.section_cache.take() {
            Some(c) if c.section == section => {
                let mut p = c.picture;
                p.outdated();
                p
            }
            Some(c) => {
                self.stash_section(c);
                super::picture::Picture::new("section")
            }
            None => super::picture::Picture::new("section"),
        };
        self.section_cache = Some(SectionCache {
            revision,
            section,
            phase_view,
            drawing: std::sync::Arc::new(drawing),
            picture,
        });
    }

    /// Keeps the drawing of a section no longer shown, to go back to it,
    /// with the few most recent ones (out of date ones are dropped).
    fn stash_section(&mut self, c: SectionCache) {
        let revision = self.ed.revision();
        self.section_stash
            .retain(|s| s.section != c.section && s.revision == revision);
        if c.revision == revision {
            self.section_stash.push(c);
        }
        if self.section_stash.len() > STASHED {
            self.section_stash.remove(0);
        }
    }

    pub(super) fn section_view(&mut self, ui: &mut Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let ctx = ui.ctx().clone();
        let painter = ui.painter_at(rect);
        self.canvas = rect;
        self.cursor = None;
        painter.rect_filled(rect, CornerRadius::ZERO, PAPER);
        let Some(id) = self.active_section() else {
            return;
        };
        self.refresh_section(&ctx, id);
        let Some(cache) = self.section_cache.as_ref().filter(|c| c.section == id) else {
            // A section seen for the first time, still being worked out (or
            // that could not be).
            let text = if let Some((_, e)) = &self.section_failed {
                format!(
                    "No se pudo dibujar la sección: {e}\n(queda anotado en errores.log; mándamelo)"
                )
            } else {
                let secs = self
                    .section_pending
                    .as_ref()
                    .map_or(0, |p| p.started.elapsed().as_secs());
                if secs >= 3 {
                    format!("Dibujando la sección… {secs} s")
                } else {
                    "Dibujando la sección…".to_string()
                }
            };
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                text,
                egui::FontId::proportional(14.0),
                Color32::from_gray(120),
            );
            return;
        };
        if self.fit_requested && rect.width() > 50.0 {
            self.fit_requested = false;
            let d = &cache.drawing;
            // Room for the level names on the right.
            let k = self.plan_scale / 1000.0;
            let hi = Point2::new(d.hi.x + 1.0 + 30.0 * k, d.hi.y);
            let area = self.fit_area(rect);
            self.view.fit(area, d.lo, hi, 40.0);
            self.view.shift_to(rect, area);
        }
        self.navigate(&ctx, &response, rect);
        self.draw_section(&ctx, &painter, rect);
        if response.hovered() {
            if let Some(pos) = response.hover_pos() {
                let p = self.view.to_model(rect, pos);
                self.section_hover = Some(p);
            }
        } else {
            self.section_hover = None;
        }
        if self.detail_pick.is_some_and(|(s, _)| s == id) {
            self.detail_rectangle(&ctx, &response, &painter, rect, id);
            return;
        }
        // Drawing lines and texts, or dimensioning, over the section.
        if matches!(self.tool, Tool::Cad | Tool::Dimension) {
            self.section_annotate(&ctx, &response, &painter, rect, id);
            return;
        }
        // The numbers of its materials and their legend, moved by hand.
        let src = super::legend_ui::LegendSource::of_section(id, self.plan_scale);
        if self.legend_drag(&ctx, &response, &painter, rect, src) {
            return;
        }
        // Selection, as in plan: click an element cut or seen (Shift adds
        // or takes it), click nothing to clear. Where several are on top of
        // each other, Tab (Shift+Tab back) or a second click in the same
        // place goes to the next, front to back.
        let here: Vec<Element> = {
            let mut v: Vec<Element> = Vec::new();
            // What was drawn on it first: it sits on top.
            if let Some(p) = self.section_hover {
                let reach = self.view.to_metres(crate::touch::reach(REACH));
                if let Some(e) = crate::pick::pick_in_section(self.ed.model(), id, p, reach) {
                    v.push(e);
                }
            }
            if let (Some(p), Some(c)) = (self.section_hover, self.section_cache.as_ref()) {
                for o in c.drawing.pick_all(p) {
                    let e = crate::pick::of_solid(o);
                    if !v.contains(&e) {
                        v.push(e);
                    }
                }
            }
            v
        };
        let pos = response.hover_pos();
        if let (Some((at, _)), Some(pos)) = (self.section_tab, pos) {
            if at.distance(pos) > 4.0 {
                self.section_tab = None;
            }
        }
        let n = here.len();
        if n > 1 && response.hovered() && ctx.memory(|m| m.focused().is_none()) {
            let back = ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab));
            if back || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                let i = self.section_tab.map_or(0, |(_, i)| i % n);
                let i = if back { (i + n - 1) % n } else { (i + 1) % n };
                if let Some(pos) = pos {
                    self.section_tab = Some((pos, i));
                }
            }
        }
        let index = self.section_tab.map_or(0, |(_, i)| i % n.max(1));
        let mut under = here.get(index).copied();
        if response.clicked_by(egui::PointerButton::Primary) {
            let shift = ctx.input(|i| i.modifiers.shift || i.modifiers.command);
            // A click again on what is already selected, with more under
            // it: the next one down.
            if !shift
                && n > 1
                && under
                    .is_some_and(|e| self.ed.selection.len() == 1 && self.ed.selection.contains(&e))
            {
                let i = (index + 1) % n;
                if let Some(pos) = pos {
                    self.section_tab = Some((pos, i));
                }
                under = here.get(i).copied();
            } else if let Some(pos) = pos {
                self.section_tab = Some((pos, index));
            }
            match (under, shift) {
                (Some(e), true) => {
                    if !self.ed.selection.remove(&e) {
                        self.ed.selection.insert(e);
                    }
                }
                (Some(e), false) => {
                    self.ed.selection = [e].into_iter().collect();
                }
                (None, false) => self.ed.selection.clear(),
                (None, true) => {}
            }
        }
        self.draw_section_selection(&painter, rect, under);
        self.draw_selection_in_section(&painter, rect);
        // What a click takes, by the cursor: its name and, with more there,
        // which of them.
        if let (Some(e), Some(p)) = (under, self.section_hover) {
            let name = context_bar::element_name(&e);
            let text = if n > 1 {
                format!("{name}  ({} de {n} · Tab)", index + 1)
            } else {
                name.to_string()
            };
            self.draw_label(&painter, rect, p, text);
        }
        if under.is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if self.section_opening_grips(&ctx, &response, &painter, rect, id) {
            return;
        }
        self.section_move(&ctx, &response, &painter, rect, id, under);
        if response.hovered() || ctx.memory(|m| m.focused().is_none()) {
            self.nudge_keys(&ctx, Some(id));
        }
    }

    /// The four sides of the door or window selected, when the section
    /// sees it square: (jamb at the wall's start, other jamb, sill, head)
    /// in the section's x and height.
    fn opening_sides_in_section(&self, id: SectionId) -> Option<(OpeningId, [f64; 4])> {
        let model = self.ed.model();
        let Some(Element::Opening(o)) = (self.ed.selection.len() == 1)
            .then(|| self.ed.selection.iter().next().copied())
            .flatten()
        else {
            return None;
        };
        let sec = model.section(id)?;
        let along = sec.along()?;
        let og = archisim_geom::opening_geometry(model, o)?;
        if og.u.dot(along).abs() < 0.98 {
            return None;
        }
        let x = |t: f64| (og.origin + og.u * t - sec.start).dot(along);
        let level = model
            .opening(o)
            .and_then(|op| model.wall(op.wall))
            .and_then(|w| model.level(w.level))
            .map_or(0.0, |l| l.elevation);
        Some((o, [x(og.t0), x(og.t1), level + og.sill, level + og.head]))
    }

    /// Arrows on the jambs, sill and head of the door or window selected
    /// in an elevation or section: dragged (with the snaps of the drawing:
    /// a corner of the wall, a line drawn on it), the jamb, sill or head
    /// goes there and the rest stays. Returns whether it took the mouse.
    fn section_opening_grips(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        id: SectionId,
    ) -> bool {
        let key = egui::Id::unique("section-opening-grip");
        let Some((opening, [a, b, sill, head])) = self.opening_sides_in_section(id) else {
            ctx.data_mut(|d| d.remove::<u8>(key));
            return false;
        };
        let (xm, zm) = ((a + b) / 2.0, (sill + head) / 2.0);
        let grips = [
            Point2::new(a, zm),
            Point2::new(b, zm),
            Point2::new(xm, sill),
            Point2::new(xm, head),
        ];
        let held: Option<u8> = ctx.data(|d| d.get_temp(key));
        let reach = self.view.to_metres(crate::touch::reach(REACH));
        // Picking one up.
        if held.is_none() && response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(origin) = ctx.input(|i| i.pointer.press_origin()) {
                let o = self.view.to_screen(rect, self.view.to_model(rect, origin));
                if let Some(i) = grips
                    .iter()
                    .position(|g| self.view.to_screen(rect, *g).distance(o) <= 9.0)
                {
                    ctx.data_mut(|d| d.insert_temp(key, i as u8));
                }
            }
        }
        let held: Option<u8> = ctx.data(|d| d.get_temp(key));
        let mut target: Option<Point2> = None;
        if let (Some(i), Some(pos)) = (
            held,
            response.hover_pos().or(response.interact_pointer_pos()),
        ) {
            let raw = self.view.to_model(rect, pos);
            let base = grips[i as usize];
            let mut s = self.section_snap(raw, reach, Some(base));
            // A jamb moves across, a sill or head up and down.
            s.point = if i < 2 {
                Point2::new(s.point.x, base.y)
            } else {
                Point2::new(base.x, s.point.y)
            };
            self.cursor = Some(s);
            target = Some(s.point);
        }
        // Drawn: the four arrows, and while dragging where it goes.
        for (i, g) in grips.iter().enumerate() {
            let p = self.view.to_screen(rect, *g);
            let on = held == Some(i as u8);
            let fill = if on { ACCENT } else { egui::Color32::WHITE };
            painter.circle_filled(p, 5.0, fill);
            painter.circle_stroke(p, 5.0, egui::Stroke::new(1.5, ACCENT));
        }
        if let (Some(i), Some(t)) = (held, target) {
            let q = self.view.to_screen(rect, t);
            let (from, to) = if i < 2 {
                (
                    self.view.to_screen(rect, Point2::new(t.x, sill)),
                    self.view.to_screen(rect, Point2::new(t.x, head)),
                )
            } else {
                (
                    self.view.to_screen(rect, Point2::new(a, t.y)),
                    self.view.to_screen(rect, Point2::new(b, t.y)),
                )
            };
            painter.line_segment([from, to], egui::Stroke::new(2.0, ACCENT));
            painter.circle_filled(q, 3.0, ACCENT);
            let value = if i < 2 {
                let other = if i == 0 { b } else { a };
                format!("Ancho {}", crate::units::fmt_len((t.x - other).abs()))
            } else {
                let other = if i == 2 { head } else { sill };
                format!("Alto {}", crate::units::fmt_len((t.y - other).abs()))
            };
            painter.text(
                q + Vec2::new(10.0, -10.0),
                egui::Align2::LEFT_BOTTOM,
                value,
                egui::FontId::proportional(12.0),
                ACCENT,
            );
            self.draw_cursor(painter, rect);
        }
        // Let go: the jamb, sill or head goes there.
        if let Some(i) = held {
            if !response.dragged_by(egui::PointerButton::Primary) {
                ctx.data_mut(|d| d.remove::<u8>(key));
                if let Some(t) = target {
                    let r = self.apply_opening_grip(id, opening, i, t);
                    if let Err(e) = r {
                        self.complain(format!("No se puede: {e}."));
                    }
                }
            }
            return true;
        }
        // Over a grip: a hand.
        if let Some(pos) = response.hover_pos() {
            if grips
                .iter()
                .any(|g| self.view.to_screen(rect, *g).distance(pos) <= 9.0)
            {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
        false
    }

    fn apply_opening_grip(
        &mut self,
        id: SectionId,
        opening: OpeningId,
        grip: u8,
        t: Point2,
    ) -> Result<(), String> {
        let model = self.ed.model();
        let sec = model.section(id).ok_or("la sección ya no está")?;
        let along = sec.along().ok_or("la sección no tiene largo")?;
        let start = sec.start;
        let level = model
            .opening(opening)
            .and_then(|o| model.wall(o.wall))
            .and_then(|w| model.level(w.level))
            .map_or(0.0, |l| l.elevation);
        let r = match grip {
            // The first arrow is the jamb at the wall's start.
            0 | 1 => {
                let at_start = grip == 0;
                let to = start + along * t.x;
                self.ed.transact("Estirar hueco", |m| {
                    crate::drag::stretch_opening(m, opening, at_start, to)
                })
            }
            _ => self.ed.transact("Estirar hueco", |m| {
                crate::drag::stretch_opening_height(m, opening, grip == 3, t.y - level)
            }),
        };
        r.map(|_| ())
    }

    /// Where the cursor snaps on a section: the lines drawn on it and the
    /// corners of what it cuts and sees.
    pub(super) fn section_snap(&self, raw: Point2, reach: f64, base: Option<Point2>) -> Snap {
        let Some(id) = self.active_section() else {
            return Snap::at(raw, SnapKind::Free);
        };
        let mut extra: Vec<Point2> = base.into_iter().collect();
        if let Some(c) = self.section_cache.as_ref().filter(|c| c.section == id) {
            extra.extend(
                c.drawing
                    .points_except(&[])
                    .into_iter()
                    .filter(|q| q.distance(raw) <= 2.0 * reach),
            );
        }
        crate::snap::snap_view(
            self.ed.model(),
            ViewRef::Section(id),
            raw,
            reach,
            &extra,
            self.snap_filter,
            base,
        )
    }

    /// The commands of the drawing (line, polyline, text…) and the
    /// dimension tool on a section or elevation: what they draw stays on it
    /// (and on the sheets it is placed on).
    fn section_annotate(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        id: SectionId,
    ) {
        let reach = self.view.to_metres(crate::touch::reach(REACH));
        match response.hover_pos() {
            Some(pos) => {
                let raw = self.view.to_model(rect, pos);
                if self.tool == Tool::Cad {
                    self.cad_cursor(ctx, raw, reach);
                } else {
                    let base = self.dim_tool.points().last().copied();
                    let mut s = self.section_snap(raw, reach, base);
                    if let Some(b) = base.filter(|_| ctx.input(|i| i.modifiers.shift)) {
                        s = crate::snap::constrain(b, s);
                    }
                    self.cursor = Some(s);
                }
            }
            None => self.cursor = None,
        }
        let keys = ctx.memory(|m| m.focused().is_none());
        if self.tool == Tool::Cad {
            if keys && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.cad_escape();
            }
            self.cad_clicks(ctx, response, rect);
        } else {
            // Only straight dimensions here: the dimension of a wall's
            // openings is a plan's.
            let settings = crate::dim_tool::DimSettings {
                mode: crate::dim_tool::DimMode::Linear,
                ..self.dim_settings
            };
            if keys
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                && !self.dim_tool.escape()
            {
                self.set_tool(Tool::Arrow);
            }
            if keys && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                self.dim_tool.enough();
            }
            if response.double_clicked_by(egui::PointerButton::Primary)
                || response.clicked_by(egui::PointerButton::Secondary)
            {
                self.dim_tool.enough();
            } else if response.clicked_by(egui::PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    let out =
                        self.dim_tool
                            .click(&self.ed, self.ed.level, settings, c.point, reach);
                    let out = match out {
                        crate::dim_tool::Outcome::Dimension(mut d) => {
                            d.section = Some(id);
                            crate::dim_tool::Outcome::Dimension(d)
                        }
                        other => other,
                    };
                    self.dim_outcome(out);
                }
            }
        }
        self.draw_selection_in_section(painter, rect);
        self.draw_dim_preview(painter, rect);
        self.draw_cad(painter, rect);
        self.draw_tracking(painter, rect);
        self.draw_cursor(painter, rect);
        if let Some(c) = self.cursor {
            let p = self.view.to_screen(rect, c.point);
            let s = egui::Stroke::new(1.0, ACCENT);
            painter.line_segment([p - Vec2::new(10.0, 0.0), p + Vec2::new(10.0, 0.0)], s);
            painter.line_segment([p - Vec2::new(0.0, 10.0), p + Vec2::new(0.0, 10.0)], s);
        }
        if response.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        }
    }

    /// What is selected of what was drawn on the section, outlined.
    fn draw_selection_in_section(&self, painter: &egui::Painter, rect: Rect) {
        let model = self.ed.model();
        for e in &self.ed.selection {
            let Some(poly) = crate::pick::outline(&self.ed, *e) else {
                continue;
            };
            let drawn_here = match e {
                Element::Draft(d) => model
                    .draft(*d)
                    .is_some_and(|d| matches!(d.view, ViewRef::Section(_))),
                Element::Dimension(d) => model.dimension(*d).is_some_and(|d| d.section.is_some()),
                _ => false,
            };
            if !drawn_here {
                continue;
            }
            let pts: Vec<egui::Pos2> = poly.iter().map(|q| self.view.to_screen(rect, *q)).collect();
            painter.add(egui::Shape::closed_line(
                pts,
                egui::Stroke::new(1.5, ACCENT),
            ));
        }
    }

    /// The rectangle of a detail (E17): two clicks give its corners and a
    /// view for drawing is made with that piece of the section under it,
    /// and opened; Esc leaves it.
    fn detail_rectangle(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        id: SectionId,
    ) {
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.detail_pick = None;
            return;
        }
        let first = self.detail_pick.and_then(|(_, a)| a);
        if let (Some(a), Some(b)) = (first, self.section_hover) {
            let quad = [a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)];
            painter.add(Shape::closed_line(
                self.polygon(rect, &quad),
                Stroke::new(1.5, ACCENT),
            ));
            ctx.request_repaint();
        }
        if !response.clicked_by(egui::PointerButton::Primary) {
            return;
        }
        let Some(p) = self.section_hover else {
            return;
        };
        let Some(a) = first else {
            self.detail_pick = Some((id, Some(p)));
            return;
        };
        if (p.x - a.x).abs() < 0.01 || (p.y - a.y).abs() < 0.01 {
            return;
        }
        self.detail_pick = None;
        let scale = if self.plan_scale > 20.0 {
            10.0
        } else {
            self.plan_scale.min(10.0)
        };
        let r = self.ed.transact("Vista de detalle", |m| {
            m.add_section_detail(id, a, p, scale)
        });
        match r {
            Ok(v) => {
                self.open_view(super::tabs::TabKind::Drafting(v));
            }
            Err(e) => self.complain(format!("No se puede: {e}.")),
        }
    }

    /// Moving objects, doors and windows in a section or elevation (E15):
    /// dragged along the section and up or down, a corner, the middle of a
    /// side or the centre of their box pulled to those of what is drawn
    /// and to the levels; on release, objects move and rise, doors and
    /// windows slide along their wall and change their sill.
    fn section_move(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        id: SectionId,
        under: Option<Element>,
    ) {
        let movable = |e: &Element| matches!(e, Element::Object(_) | Element::Opening(_));
        if response.drag_started_by(egui::PointerButton::Primary) {
            if let (Some(p), Some(e)) = (self.section_hover, under.filter(movable)) {
                if !self.ed.selection.contains(&e) {
                    self.ed.selection = [e].into_iter().collect();
                }
                let elements: Vec<Element> =
                    self.ed.selection.iter().copied().filter(movable).collect();
                if let Some(cache) = self.section_cache.as_ref() {
                    let owners: Vec<_> = elements
                        .iter()
                        .filter_map(|e| crate::pick::solid_of(*e))
                        .collect();
                    let mut lo = Point2::new(f64::MAX, f64::MAX);
                    let mut hi = Point2::new(f64::MIN, f64::MIN);
                    for o in &owners {
                        let (cut, faces) = cache.drawing.shape_of(*o);
                        for q in cut.iter().chain(&faces).flatten() {
                            lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
                            hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
                        }
                    }
                    if lo.x <= hi.x {
                        let c = (lo + hi) * 0.5;
                        let own = vec![
                            lo,
                            Point2::new(hi.x, lo.y),
                            hi,
                            Point2::new(lo.x, hi.y),
                            Point2::new(c.x, lo.y),
                            Point2::new(c.x, hi.y),
                            Point2::new(lo.x, c.y),
                            Point2::new(hi.x, c.y),
                            c,
                        ];
                        self.section_drag = Some(SectionDrag {
                            section: id,
                            start: p,
                            delta: Point2::new(0.0, 0.0),
                            elements,
                            own,
                            targets: cache.drawing.points_except(&owners),
                            levels: cache.drawing.level_heights(),
                            snapped: None,
                        });
                    }
                }
            }
        }
        let Some(mut drag) = self.section_drag.take() else {
            return;
        };
        if drag.section != id {
            return;
        }
        if response.dragged_by(egui::PointerButton::Primary) {
            if let Some(p) = self.section_hover {
                let raw = p - drag.start;
                let tol = 10.0 / self.view.zoom.max(1e-9);
                drag.delta = raw;
                drag.snapped = None;
                // The nearest pair of one of its points and a point drawn.
                let mut best: Option<(f64, Point2, Point2)> = None;
                for a in &drag.own {
                    let moved = *a + raw;
                    for b in &drag.targets {
                        let d = moved.distance(*b);
                        if d < tol && best.is_none_or(|(x, _, _)| d < x) {
                            best = Some((d, *b - *a, *b));
                        }
                    }
                }
                if let Some((_, d, at)) = best {
                    drag.delta = d;
                    drag.snapped = Some(at);
                } else {
                    // Or its top or bottom on a level.
                    for a in &drag.own[..4] {
                        for z in &drag.levels {
                            if (a.y + raw.y - z).abs() < tol {
                                drag.delta = Point2::new(raw.x, z - a.y);
                            }
                        }
                    }
                }
            }
            // Its outline where it would go.
            let [lo, _, hi, ..] = [drag.own[0], drag.own[1], drag.own[2]];
            let quad = [
                lo + drag.delta,
                Point2::new(hi.x, lo.y) + drag.delta,
                hi + drag.delta,
                Point2::new(lo.x, hi.y) + drag.delta,
            ];
            painter.add(Shape::closed_line(
                self.polygon(rect, &quad),
                Stroke::new(1.5, ACCENT),
            ));
            if let Some(at) = drag.snapped {
                let c = self.view.to_screen(rect, at);
                painter.circle_stroke(c, 5.0, Stroke::new(1.5, ACCENT));
            }
            ctx.request_repaint();
        }
        if response.drag_stopped() {
            let d = drag.delta;
            if d.length() > 1e-6 {
                let elements = drag.elements.clone();
                self.move_in_section(id, &elements, d);
            }
            return;
        }
        self.section_drag = Some(drag);
    }

    /// Moves objects, doors and windows in a section: `d.x` along it, `d.y`
    /// up (objects rise, doors and windows change their sill).
    pub(super) fn move_in_section(&mut self, id: SectionId, elements: &[Element], d: Point2) {
        let along = self.ed.model().section(id).and_then(|s| s.along());
        let elements = elements.to_vec();
        let r = self.ed.transact("Mover en la sección", |m| {
            let Some(u) = along else {
                return Ok(());
            };
            for e in &elements {
                match e {
                    Element::Object(o) => m.edit_object(*o, |x| {
                        x.position = x.position + u * d.x;
                        x.base_offset += d.y;
                    })?,
                    Element::Opening(o) => {
                        let Some(op) = m.opening(*o).cloned() else {
                            continue;
                        };
                        let w = m
                            .wall(op.wall)
                            .and_then(|w| (w.end - w.start).normalized())
                            .unwrap_or(u);
                        let k = w.dot(u);
                        let along = if k.abs() > 0.3 {
                            op.along + d.x * k
                        } else {
                            op.along
                        };
                        m.move_opening(*o, along, op.sill + d.y)?;
                    }
                    _ => {}
                }
            }
            Ok(())
        });
        self.report(r.map_err(|e| e.to_string()), "Movido.");
    }

    /// The selected elements over the section drawing, and the one under
    /// the cursor: their cut outlined, their faces seen tinted.
    fn draw_section_selection(&self, painter: &egui::Painter, rect: Rect, under: Option<Element>) {
        let Some(cache) = self.section_cache.as_ref() else {
            return;
        };
        let mut shown: Vec<(Element, bool)> =
            self.ed.selection.iter().map(|e| (*e, true)).collect();
        if let Some(e) = under.filter(|e| !self.ed.selection.contains(e)) {
            shown.push((e, false));
        }
        for (e, selected) in shown {
            let Some(owner) = crate::pick::solid_of(e) else {
                continue;
            };
            // Only its outline: what is selected in a thicker line, what a
            // click would take in a thinner one; the drawing shows through.
            let colour = if selected {
                ACCENT
            } else {
                Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 190)
            };
            let width = if selected { 2.5 } else { 1.5 };
            for [a, b] in cache.drawing.outline_of(owner) {
                let (a, b) = (self.view.to_screen(rect, a), self.view.to_screen(rect, b));
                painter.line_segment([a, b], Stroke::new(width, colour));
            }
        }
    }

    pub(super) fn draw_section(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        rect: Rect,
    ) {
        let ppp = ctx.pixels_per_point();
        let size = [
            (rect.width() * ppp).round().max(1.0) as usize,
            (rect.height() * ppp).round().max(1.0) as usize,
        ];
        let (lo, hi) = self.view.visible(rect);
        let key = SectionKey {
            lo,
            hi,
            size,
            scale: self.plan_scale,
            thin_lines: self.thin_lines,
            focus: self.screen_focus(),
            hidden: self.hidden_disciplines.clone(),
            style: self
                .active_section()
                .and_then(|id| self.ed.model().section(id))
                .map(|s| s.style.clone())
                .unwrap_or_default(),
        };
        let moving = self.view_moving(ctx);
        let at_once = self.at_once;
        let Some((drawing, mut picture)) = self.section_cache.as_mut().map(|c| {
            let blank = super::picture::Picture::new("section");
            (c.drawing.clone(), std::mem::replace(&mut c.picture, blank))
        }) else {
            return;
        };
        let shown = picture
            .update(ctx, &key, moving, at_once, || {
                let model = self.shared_model();
                let drawing = drawing.clone();
                Box::new(move |k: SectionKey| {
                    let svg = render_section(&model, &drawing, &section_options(&k));
                    crate::plan_image::rasterize_svg(&svg, k.size)
                })
            })
            .map(|(k, t)| (k.lo, k.hi, t.clone()));
        super::picture::note(painter, rect, "la sección", &picture);
        if let Some(c) = self.section_cache.as_mut() {
            c.picture = picture;
        }
        if let Some((lo, hi, tex)) = shown {
            self.paint_moved(painter, rect, &tex, lo, hi);
            // For the magnifier, as in the plan.
            let a = self
                .view
                .to_screen(rect, archisim_core::Point2::new(lo.x, hi.y));
            let b = self
                .view
                .to_screen(rect, archisim_core::Point2::new(hi.x, lo.y));
            self.loupe_source = Some((tex.id(), egui::Rect::from_min_max(a, b)));
        }
    }

    // ---- Properties ------------------------------------------------------

    pub(super) fn section_tool_properties(&mut self, ui: &mut Ui) {
        props::title(ui, "Herramienta Sección · lo que vas a crear");
        let next = self.ed.model().next_section_name();
        group(ui, "tool-section", "Sección", |ui| {
            text_row(
                ui,
                "Nombre",
                "La siguiente letra libre",
                &format!("Sección {next}"),
            );
            row(
                ui,
                "Profundidad",
                "Hasta dónde ve la sección más allá de su línea",
                |ui, w| {
                    let opts: Vec<(u32, String)> = DEPTHS
                        .iter()
                        .map(|d| ((*d * 1000.0) as u32, format!("{} m", d)))
                        .collect();
                    let opts: Vec<(u32, &str)> =
                        opts.iter().map(|(v, n)| (*v, n.as_str())).collect();
                    let current = (self.section_tool.depth * 1000.0) as u32;
                    let v = props::choice(ui, "tool-section-depth", w, current, &opts);
                    self.section_tool.depth = v as f64 / 1000.0;
                },
            );
        });
        ui.add_space(6.0);
        props::note(
            ui,
            "Dos clics: inicio y final de la línea. La sección mira hacia la izquierda del trazo (de inicio a fin); para que mire al otro lado, «Invertir» en sus propiedades. Los alzados se crean desde el navegador.",
        );
    }

    pub(super) fn section_properties(&mut self, ui: &mut Ui, id: SectionId) {
        let Some(s) = self.ed.model().section(id).cloned() else {
            return;
        };
        let what = match s.kind {
            SectionKind::Section => "Sección",
            SectionKind::Elevation => "Alzado",
        };
        props::title(ui, &format!("{what} · 1 seleccionado"));
        super::properties::view_card(
            ui,
            match s.kind {
                SectionKind::Section => Icon::Section,
                SectionKind::Elevation => Icon::Elevation,
            },
            &s.title(),
            "Vista (no se exporta al IFC)",
        );
        group(ui, "section-data", "Datos", |ui| {
            row(
                ui,
                "Nombre",
                "Único entre las secciones (o los alzados)",
                |ui, w| {
                    if let Some(v) =
                        text_edit_committed(ui, Id::unique(("section-name", id)), &s.name, w - 8.0)
                    {
                        let r = self.ed.rename_section(id, &v);
                        self.report(r, "Nombre cambiado.");
                    }
                },
            );
            row(
                ui,
                "Profundidad (mm)",
                "Hasta dónde ve más allá de su línea",
                |ui, w| {
                    if let Some(v) =
                        length_field(ui, Id::unique(("section-depth", id)), s.depth, w - 8.0)
                    {
                        let r = self
                            .ed
                            .edit_section("Profundidad de la sección", id, |s| s.depth = v);
                        self.report(r, "Profundidad cambiada.");
                    }
                },
            );
            text_row(
                ui,
                "Longitud",
                "",
                &crate::units::fmt_len(s.start.distance(s.end)),
            );
            row(
                ui,
                "Acotar alturas",
                "Alturas entre plantas a la izquierda y, en una sección, la altura libre de cada local cortado",
                |ui, _| {
                    let mut on = s.heights;
                    if ui.switch(&mut on, "").changed() {
                        let r = self
                            .ed
                            .edit_section("Acotar alturas de la sección", id, |s| s.heights = on);
                        self.report(r, "Sección cambiada.");
                    }
                },
            );
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .button("Abrir vista")
                .on_hover_text("La sección en una pestaña (también: doble clic en su marca)")
                .clicked()
            {
                self.open_view(TabKind::Section(id));
            }
            if ui
                .button("Invertir")
                .on_hover_text("Que mire hacia el otro lado")
                .clicked()
            {
                let r = self.ed.flip_section(id);
                self.report(r, "La sección mira ahora al otro lado.");
            }
        });
    }

    /// The style and discipline of a section's view, kept with the
    /// section, and the templates to give it.
    pub(super) fn section_look_group(&mut self, ui: &mut Ui, s: &archisim_core::SectionLine) {
        let mut style = s.style.clone();
        let templates: Vec<(archisim_core::ViewTemplateId, String)> = self
            .ed
            .model()
            .view_templates()
            .map(|t| (t.id, t.name.clone()))
            .collect();
        let styles: Vec<(Option<archisim_core::PresentationStyleId>, String)> =
            std::iter::once((None, "Técnica (sin estilo)".to_string()))
                .chain(
                    self.ed
                        .model()
                        .presentation_styles()
                        .map(|p| (Some(p.id), p.name.clone())),
                )
                .collect();
        let mut template = None;
        group(ui, "section-view-look", "Presentación", |ui| {
            row(
                ui,
                "Estilo",
                "Papel, paleta, muros macizados, grosores de línea, tamaño de los textos y color de acento de la vista",
                |ui, w| {
                    let refs: Vec<(Option<archisim_core::PresentationStyleId>, &str)> =
                        styles.iter().map(|(a, b)| (*a, b.as_str())).collect();
                    style.presentation =
                        props::choice(ui, ("section-look", s.id), w, style.presentation, &refs);
                },
            );
            row(
                ui,
                "Disciplina",
                "Para qué es la vista: Arquitectura deja fuera las instalaciones; Estructura e Instalaciones, la urbanización y lo demás en gris",
                |ui, w| {
                    let opts: Vec<(Option<archisim_core::ElementDiscipline>, &str)> =
                        std::iter::once((None, "Todas"))
                            .chain(archisim_core::ElementDiscipline::ALL.iter().map(|d| {
                                (Some(*d), super::presentation_ui::discipline_label(*d))
                            }))
                            .collect();
                    style.discipline =
                        props::choice(ui, ("section-discipline", s.id), w, style.discipline, &opts);
                },
            );
            if !templates.is_empty() {
                row(
                    ui,
                    "Plantilla",
                    "Darle a la vista el aspecto de una plantilla",
                    |ui, w| {
                        let mut opts: Vec<(Option<archisim_core::ViewTemplateId>, &str)> =
                            vec![(None, "Aplicar…")];
                        opts.extend(templates.iter().map(|(id, n)| (Some(*id), n.as_str())));
                        template = props::choice(ui, ("section-template", s.id), w, None, &opts);
                    },
                );
            }
        });
        if let Some(t) = template.and_then(|id| self.ed.model().view_template(id).cloned()) {
            style = t.style;
            style.focus = archisim_core::DisciplineFocus::None;
            style.hidden_disciplines.clear();
        }
        if style != s.style {
            let r = self
                .ed
                .edit_section("Gráficos de la vista", s.id, |x| x.style = style);
            self.report(r, "Vista cambiada.");
        }
    }

    pub(super) fn section_view_properties(&mut self, ui: &mut Ui) {
        let Some(s) = self
            .active_section()
            .and_then(|id| self.ed.model().section(id).cloned())
        else {
            return;
        };
        props::title(ui, &format!("Vista · {}", s.title()));
        super::properties::view_card(
            ui,
            match s.kind {
                SectionKind::Section => Icon::Section,
                SectionKind::Elevation => Icon::Elevation,
            },
            &s.title(),
            match s.kind {
                SectionKind::Section => "Sección: lo cortado con su trama, lo de detrás en vista",
                SectionKind::Elevation => "Alzado: el edificio visto desde fuera",
            },
        );
        group(ui, "section-view-graphics", "Gráficos", |ui| {
            row(
                ui,
                "Escala",
                "Grosores de línea, tramas y textos",
                |ui, w| {
                    let options: Vec<(u32, String)> = super::tabs::SCALES
                        .iter()
                        .map(|s| (*s as u32, format!("1:{s}")))
                        .collect();
                    let opts: Vec<(u32, &str)> =
                        options.iter().map(|(v, n)| (*v, n.as_str())).collect();
                    let v =
                        props::choice(ui, "section-view-scale", w, self.plan_scale as u32, &opts);
                    self.set_scale(v as f64);
                },
            );
            row(ui, "Profundidad (mm)", "Hasta dónde ve", |ui, w| {
                if let Some(v) = length_field(
                    ui,
                    Id::unique(("section-view-depth", s.id)),
                    s.depth,
                    w - 8.0,
                ) {
                    let r = self
                        .ed
                        .edit_section("Profundidad de la sección", s.id, |x| x.depth = v);
                    self.report(r, "Profundidad cambiada.");
                }
            });
        });
        self.section_look_group(ui, &s);
        group(ui, "section-view-detail", "Detalle", |ui| {
            let picking = self.detail_pick.is_some_and(|(x, _)| x == s.id);
            let label = if picking {
                "Marca dos esquinas… (Esc)"
            } else {
                "Vista de detalle de una zona"
            };
            if ui
                .add_sized([ui.available_width(), 24.0], egui::Button::new(label).selected(picking))
                .on_hover_text("Marca con dos clics un rectángulo de la sección: se hace una vista de dibujo a 1:10 con esa zona debajo, en gris, para dibujar el detalle encima")
                .clicked()
            {
                self.detail_pick = if picking { None } else { Some((s.id, None)) };
            }
        });
        self.legend_group(
            ui,
            super::legend_ui::LegendSource::of_section(s.id, self.plan_scale),
        );
        if let Some(p) = self.section_hover {
            group(ui, "section-view-cursor", "Cursor", |ui| {
                text_row(
                    ui,
                    "Altura",
                    "Del cursor, respecto al ±0,00",
                    &fmt_level(p.y),
                );
            });
        }
    }
}

/// A move in a section or elevation, while the mouse is held (E15).
#[derive(Debug, Clone)]
pub struct SectionDrag {
    pub(super) section: SectionId,
    start: Point2,
    delta: Point2,
    elements: Vec<Element>,
    /// The corners, middles of the sides and centre of the box of what
    /// moves, in the drawing.
    own: Vec<Point2>,
    /// The points drawn, to pull to.
    targets: Vec<Point2>,
    levels: Vec<f64>,
    snapped: Option<Point2>,
}

impl super::picture::Region for SectionKey {
    fn lo(&self) -> Point2 {
        self.lo
    }
    fn hi(&self) -> Point2 {
        self.hi
    }
    fn size(&self) -> [usize; 2] {
        self.size
    }
    fn with_view(&self, lo: Point2, hi: Point2, size: [usize; 2]) -> Self {
        SectionKey {
            lo,
            hi,
            size,
            ..self.clone()
        }
    }
}
