//! Views only for drawing (E7) in the window: a white sheet of real size
//! at the view's scale where the 2D drafting and the AutoCAD commands work
//! as in a plan, its underlays drawn under it; its properties (name,
//! scale, underlays) and the underlays of a level's plan.

use archisim_core::{DraftViewId, LevelId, Underlay, UnderlaySource, ViewRef};
use archisim_plan::drafting_views::{drafting_region, render_drafting_view};
use eframe::egui::{self, Ui};

use super::props::{self, group, row};
use super::widgets::SwitchExt as _;
use super::*;

/// What the picture of a view for drawing was drawn for.
#[derive(Debug, Clone, PartialEq)]
pub struct DraftingKey {
    revision: u64,
    view: DraftViewId,
    lo: Point2,
    hi: Point2,
    size: [usize; 2],
    thin: bool,
}

impl super::picture::Region for DraftingKey {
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
        DraftingKey {
            lo,
            hi,
            size,
            ..*self
        }
    }
}

impl ArchiSimApp {
    /// The tab of a view for drawing.
    pub(super) fn drafting_view(&mut self, ui: &mut Ui, id: DraftViewId) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let ctx = ui.ctx().clone();
        let painter = ui.painter_at(rect);
        self.canvas = rect;
        let Some(dv) = self.ed.model().draft_view(id).cloned() else {
            return;
        };
        if self.fit_requested && rect.width() > 50.0 {
            self.fit_requested = false;
            let (lo, hi) = drafting_region(
                self.ed.model(),
                id,
                &archisim_plan::PlanOptions {
                    scale: dv.scale,
                    ..Default::default()
                },
            );
            let area = self.fit_area(rect);
            self.view.fit_exact(area, lo, hi, 30.0);
            self.view.shift_to(rect, area);
        }
        let before = self.view;
        self.touch_area = Some(crate::touch::Area {
            rect,
            three_d: false,
        });
        if response.dragged_by(PointerButton::Middle)
            || response.dragged_by(PointerButton::Secondary)
        {
            self.view.pan(response.drag_delta());
        }
        if response.double_clicked_by(PointerButton::Middle) {
            self.fit_requested = true;
        }
        if let Some(pos) = response.hover_pos() {
            let (scroll, zoom) = ctx.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
            let factor = zoom as f64 * (scroll.y as f64 / 300.0).exp();
            if (factor - 1.0).abs() > 1e-6 {
                self.view.zoom_at(rect, pos, factor);
            }
        }
        if self.view != before {
            self.view_moved_at = Some(web_time::Instant::now());
        }
        // The cursor, keys and clicks.
        let view = ViewRef::Drafting(id);
        match response.hover_pos() {
            Some(pos) => {
                let raw = self.view.to_model(rect, pos);
                let reach = self.view.to_metres(crate::touch::reach(REACH));
                if self.underlay_pick.is_some() {
                    self.underlay_cursor(&ctx, raw, reach);
                } else if self.tool == Tool::Cad {
                    self.cad_cursor(&ctx, raw, reach);
                } else if let Some(d) = self.drag.clone() {
                    // Moving or copying what is selected: it snaps to the
                    // lines of the view, with the tracking lines, and the
                    // moved lines follow the cursor.
                    let mut s = self.drafting_snap(&ctx, id, raw, reach, Some(d.from), &d.skip);
                    let variant = ctx.input(|i| i.modifiers.command);
                    // An end of a straight line keeps the line's direction
                    // (shortening a joint), unless Ctrl.
                    if !variant {
                        s.point = self.along_dragged_line(&d, s.point);
                    }
                    self.cursor = Some(s);
                    self.hover = None;
                    let to = d.target(s.point);
                    let fresh = self
                        .drag_preview
                        .as_ref()
                        .is_some_and(|p| p.0 == to && p.1 == variant);
                    if !fresh {
                        let drag = crate::drag::Drag {
                            grip: d.grip,
                            from: d.from,
                            to,
                            variant,
                        };
                        let ghost = crate::drag::preview(&self.ed, &self.ed.selection, &drag)
                            .map_err(|e| crate::units::explain(&e));
                        self.drag_preview = Some((to, variant, ghost));
                    }
                } else if self.sketch.as_ref().and_then(|s| s.piece)
                    == Some(super::sketch_ui::PieceMode::Step)
                {
                    // «Juntas cada…» starts at a jamb, an edge or a joint.
                    self.cursor =
                        Some(self.drafting_snap(&ctx, id, raw, reach, None, &BTreeSet::new()));
                    self.hover = None;
                } else {
                    self.cursor = Some(Snap::at(raw, SnapKind::Free));
                    self.hover = crate::pick::pick_drafts(self.ed.model(), view, raw, reach);
                    self.hover_grip =
                        crate::drag::grip_at(&self.ed, &self.ed.selection, raw, reach)
                            .map(|(g, _)| g)
                            .filter(|g| *g != crate::drag::Grip::Body);
                }
            }
            None => {
                // On a touch screen, where the finger last drew (see
                // `track_cursor`).
                if !self.touch.seen {
                    self.cursor = None;
                }
                self.hover = None;
            }
        }
        if ctx.memory(|m| m.focused().is_none()) {
            self.drafting_keys(&ctx);
        }
        // The numbers and legend of the section under it, moved by hand.
        let legend = super::legend_ui::LegendSource::of_detail(self.ed.model(), id);
        let over = ctx
            .layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique(("legend-drag", id.0)),
            ))
            .with_clip_rect(rect);
        let moving = legend.is_some_and(|src| self.legend_drag(&ctx, &response, &over, rect, src));
        if !moving {
            crate::profile::time("dibujo: drafting_clicks", || {
                self.drafting_clicks(&ctx, &response, rect, id)
            });
        }

        painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        crate::profile::time("dibujo: draw_drafting_image", || {
            self.draw_drafting_image(&ctx, &painter, rect, id, dv.scale)
        });
        // A wall's sketch in elevation is drawn here, the rest behind a veil.
        crate::profile::time("dibujo: draw_sketch", || self.draw_sketch(&painter, rect));
        crate::profile::time("dibujo: draw_sketch_candidate", || {
            self.draw_sketch_candidate(&ctx, &painter, rect)
        });
        crate::profile::time("dibujo: draw_selection", || {
            self.draw_selection(&painter, rect)
        });
        // The ends of the selected lines, to stretch them (a joint that
        // should stop short of the top).
        if self.tool != Tool::Cad && self.drag.is_none() {
            self.draw_hotspots(&painter, rect);
        }
        crate::profile::time("dibujo: draw_temp_dims", || {
            self.draw_temp_dims(&painter, rect)
        });
        crate::profile::time("dibujo: draw_underlay_pick", || {
            self.draw_underlay_pick(&painter, rect)
        });
        crate::profile::time("dibujo: draw_cad", || self.draw_cad(&painter, rect));
        crate::profile::time("dibujo: draw_drag_preview", || {
            self.draw_drag_preview(&painter, rect)
        });
        crate::profile::time("dibujo: draw_tracking", || {
            self.draw_tracking(&painter, rect)
        });
        crate::profile::time("dibujo: draw_cursor", || self.draw_cursor(&painter, rect));
        if let (Some(a), Some(c)) = (self.window_start, self.cursor) {
            let r = Rect::from_two_pos(
                self.view.to_screen(rect, a),
                self.view.to_screen(rect, c.point),
            );
            painter.rect_filled(r, CornerRadius::ZERO, ACCENT.gamma_multiply(0.08));
            painter.rect_stroke(
                r,
                CornerRadius::ZERO,
                Stroke::new(1.0, ACCENT),
                StrokeKind::Inside,
            );
        }
        crate::profile::time("dibujo: temp_edit_ui", || self.temp_edit_ui(&ctx));
        if let (true, Some(c)) = (self.tool == Tool::Cad, self.cursor) {
            let p = self.view.to_screen(rect, c.point);
            let s = Stroke::new(1.0, ACCENT);
            painter.line_segment([p - Vec2::new(10.0, 0.0), p + Vec2::new(10.0, 0.0)], s);
            painter.line_segment([p - Vec2::new(0.0, 10.0), p + Vec2::new(0.0, 10.0)], s);
        }
        crate::profile::time("dibujo: draw_overlays", || {
            self.draw_overlays(&ctx, &painter, rect)
        });
        if response.hovered() {
            ctx.set_cursor_icon(if self.tool == Tool::Cad {
                CursorIcon::Crosshair
            } else {
                CursorIcon::Default
            });
        }
    }

    /// Where the dragged end of a straight line goes for `p`: on the line,
    /// so it keeps its direction.
    fn along_dragged_line(&self, d: &DragState, p: Point2) -> Point2 {
        let crate::drag::Grip::DraftPoint { draft, index } = d.grip else {
            return p;
        };
        let Some(archisim_core::Shape::Line { a, b }) =
            self.ed.model().draft(draft).map(|d| d.shape.clone())
        else {
            return p;
        };
        if index > 1 {
            return p;
        }
        let Some(u) = (b - a).normalized() else {
            return p;
        };
        a + u * (p - a).dot(u)
    }

    fn drafting_keys(&mut self, ctx: &egui::Context) {
        let (events, enter, escape, backspace, delete, space) = ctx.input(|i| {
            (
                i.events.clone(),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::Backspace),
                i.key_pressed(Key::Delete),
                i.key_pressed(Key::Space),
            )
        });
        if self.tool == Tool::Cad
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F8))
        {
            self.toggle_ortho();
        }
        if self.underlay_keys(ctx) || self.nudge_keys(ctx, None) {
            return;
        }
        if self.drag.is_some() && self.tool != Tool::Cad {
            // A distance typed while dragging, and Enter or Esc.
            self.keyboard_while_dragging(ctx, &events, enter, escape, backspace);
            return;
        }
        if self.command_keys(&events, enter, escape, backspace, space) {
            return;
        }
        if self.tool == Tool::Cad {
            return;
        }
        if escape {
            self.ed.selection.clear();
            self.window_start = None;
        }
        if (delete || backspace) && !self.ed.selection.is_empty() {
            self.delete();
        }
    }

    fn drafting_clicks(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        rect: Rect,
        id: DraftViewId,
    ) {
        if self.underlay_pick.is_some() {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.underlay_click(c.point);
                }
            }
            return;
        }
        if self.tool == Tool::Cad {
            self.cad_clicks(ctx, response, rect);
            return;
        }
        // The value of a blue dimension, before anything else.
        if response.clicked_by(PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                if self.click_temp_controls(rect, pos) {
                    return;
                }
            }
        }
        // A face composed by hand: a click marks a piece. But on a joint
        // line it takes the line, and from the end of a line taken it
        // stretches it (Revit: lines are picked in a sketch too).
        let press = ctx
            .input(|i| i.pointer.press_origin())
            .map(|p| self.view.to_model(rect, p));
        let reach = self.view.to_metres(crate::touch::reach(REACH)) * 0.6;
        let on_grip = press.is_some_and(|o| {
            crate::drag::grip_at(&self.ed, &self.ed.selection, o, reach)
                .is_some_and(|(g, _)| g != crate::drag::Grip::Body)
        });
        let on_line = response
            .interact_pointer_pos()
            .map(|p| self.view.to_model(rect, p))
            .or(press)
            .and_then(|o| {
                crate::pick::pick_drafts(self.ed.model(), ViewRef::Drafting(id), o, reach)
            });
        let stepping =
            self.sketch.as_ref().and_then(|s| s.piece) == Some(super::sketch_ui::PieceMode::Step);
        let marking = self.sketch_marking() && !stepping;
        if marking && response.clicked_by(PointerButton::Primary) {
            if let Some(e) = on_line {
                if ctx.input(|i| i.modifiers.shift) {
                    self.ed.selection.insert(e);
                } else {
                    self.ed.selection.clear();
                    self.ed.selection.insert(e);
                }
                return;
            }
        }
        let stretching =
            self.drag.is_some() || on_grip && response.drag_started_by(PointerButton::Primary);
        if self.sketch_marking() && !stretching {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let stepping = self.sketch.as_ref().and_then(|s| s.piece)
                        == Some(super::sketch_ui::PieceMode::Step);
                    let p = match (stepping, self.cursor) {
                        (true, Some(c)) => c.point,
                        _ => self.view.to_model(rect, pos),
                    };
                    self.sketch_mark_at(p);
                }
            } else if response.dragged_by(PointerButton::Primary) {
                // Painting as the mouse goes over the pieces.
                if let Some(pos) = response.interact_pointer_pos() {
                    let p = self.view.to_model(rect, pos);
                    self.sketch_mark(p, true);
                }
            }
            if response.drag_stopped() {
                if let Some(st) = self.sketch.as_mut() {
                    st.stroke.clear();
                }
            }
            return;
        }
        // «Elegir línea» of a sketch in elevation: the face's references.
        if self.sketch_picking() {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let p = self.view.to_model(rect, pos);
                    self.sketch_pick_at(p);
                }
            }
            return;
        }
        let shift = ctx.input(|i| i.modifiers.shift || i.modifiers.command);
        if response.clicked_by(PointerButton::Primary) {
            match self.hover {
                Some(e) => {
                    if shift {
                        if !self.ed.selection.remove(&e) {
                            self.ed.selection.insert(e);
                        }
                    } else {
                        self.ed.selection.clear();
                        self.ed.selection.insert(e);
                    }
                }
                None if !shift => self.ed.selection.clear(),
                None => {}
            }
        }
        if response.drag_started_by(PointerButton::Primary) {
            let origin = ctx
                .input(|i| i.pointer.press_origin())
                .map(|p| self.view.to_model(rect, p));
            if let Some(o) = origin {
                let reach = self.view.to_metres(crate::touch::reach(REACH));
                // An end of a selected line: stretched from there.
                let grip = crate::drag::grip_at(&self.ed, &self.ed.selection, o, reach)
                    .filter(|(g, _)| *g != crate::drag::Grip::Body);
                let on = crate::pick::pick_drafts(self.ed.model(), ViewRef::Drafting(id), o, reach);
                if let Some((grip, point)) = grip {
                    self.drag = Some(DragState {
                        grip,
                        from: point,
                        typed: String::new(),
                        skip: self.ed.selection.clone(),
                    });
                    self.drag_preview = None;
                } else {
                    match on {
                        Some(e) if self.ed.selection.contains(&e) => {
                            // Grabbed by the nearest point of the line, snapped
                            // to its ends or middle, so it lands exactly.
                            let reach = self.view.to_metres(crate::touch::reach(REACH));
                            let from = crate::snap::snap_view(
                                self.ed.model(),
                                ViewRef::Drafting(id),
                                o,
                                reach,
                                &[],
                                self.snap_filter,
                                None,
                            )
                            .point;
                            self.drag = Some(DragState {
                                grip: crate::drag::Grip::Body,
                                from,
                                typed: String::new(),
                                skip: self.ed.selection.clone(),
                            });
                            self.drag_preview = None;
                        }
                        _ => self.window_start = Some(o),
                    }
                }
            }
        }
        if response.drag_stopped() {
            if let (Some(_), Some(c)) = (&self.drag, self.cursor) {
                let copy = ctx.input(|i| i.modifiers.command);
                self.finish_drag(c.point, copy);
            }
            if let (Some(a), Some(c)) = (self.window_start.take(), self.cursor) {
                let found = crate::pick::in_window_drafts(
                    self.ed.model(),
                    ViewRef::Drafting(id),
                    a,
                    c.point,
                );
                if !shift {
                    self.ed.selection.clear();
                }
                self.ed.selection.extend(found);
            }
        }
    }

    /// The drawing of the view for the part on screen, made again when the
    /// model, the view or the window change.
    fn draw_drafting_image(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        rect: Rect,
        id: DraftViewId,
        scale: f64,
    ) {
        let ppp = ctx.pixels_per_point();
        let size = [
            (rect.width() * ppp).round().max(1.0) as usize,
            (rect.height() * ppp).round().max(1.0) as usize,
        ];
        let (lo, hi) = self.view.visible(rect);
        let key = DraftingKey {
            revision: self.ed.revision(),
            view: id,
            lo,
            hi,
            size,
            thin: self.thin_lines,
        };
        // As the plan (0.85): with a margin, and on another thread when
        // it takes long, the one before moved and scaled meanwhile.
        let moving = self.view_moving(ctx);
        let mut picture = std::mem::replace(
            &mut self.drafting_image,
            super::picture::Picture::new("drafting"),
        );
        let shown = picture.update(ctx, &key, moving, self.at_once, || {
            let model = self.shared_model();
            let thin = self.thin_lines;
            Box::new(move |k: DraftingKey| {
                let px_per_m = k.size[0] as f64 / (k.hi.x - k.lo.x).max(1e-9);
                let svg = render_drafting_view(
                    &model,
                    k.view,
                    &archisim_plan::PlanOptions {
                        scale,
                        viewport: Some((k.lo, k.hi)),
                        px_per_mm: Some(px_per_m * scale / 1000.0),
                        title: false,
                        thin_lines: thin,
                        ..Default::default()
                    },
                );
                crate::plan_image::rasterize_svg(&svg, k.size)
            })
        });
        if let Some((k, tex)) = shown {
            self.paint_moved(painter, rect, tex, k.lo, k.hi);
        }
        super::picture::note(painter, rect, "el dibujo", &picture);
        self.drafting_image = picture;
    }

    /// A new view for drawing, opened in its tab.
    pub(super) fn new_drafting_view(&mut self) {
        let n = self.ed.model().draft_views().len() + 1;
        let name = format!("Detalle {n}");
        let r = self
            .ed
            .transact("Nueva vista de dibujo", |m| m.add_draft_view(name, 20.0));
        match r {
            Ok(id) => {
                self.open_view(super::tabs::TabKind::Drafting(id));
            }
            Err(e) => self.complain(format!("No se puede: {e}.")),
        }
    }

    /// The properties of a view for drawing: name, scale and underlays.
    pub(super) fn drafting_properties(&mut self, ui: &mut Ui, id: DraftViewId) {
        let Some(dv) = self.ed.model().draft_view(id).cloned() else {
            return;
        };
        props::title(ui, "Vista de dibujo");
        let mut changed = dv.clone();
        group(ui, "drafting-view", "Vista de dibujo", |ui| {
            row(ui, "Nombre", "", |ui, w| {
                if let Some(t) =
                    super::text_edit_committed(ui, Id::unique(("dv-name", id.0)), &dv.name, w - 8.0)
                {
                    if !t.trim().is_empty() {
                        changed.name = t.trim().to_string();
                    }
                }
            });
            row(
                ui,
                "Escala 1:",
                "A la que se dibuja y se coloca en los planos",
                |ui, w| {
                    let mut s = dv.scale;
                    let r = ui.add_sized(
                        [w - 8.0, 20.0],
                        egui::DragValue::new(&mut s).range(1.0..=1000.0).speed(1.0),
                    );
                    if r.changed() && s >= 1.0 {
                        changed.scale = s.round();
                    }
                },
            );
        });
        let mut underlays = dv.underlays.clone();
        if self.underlays_group(
            ui,
            ("dv", id.0),
            &mut underlays,
            UnderlaySource::Drafting(id),
        ) {
            changed.underlays = underlays;
        }
        if changed != dv {
            let r = self
                .ed
                .transact("Vista de dibujo", |m| m.set_drafting_view(changed));
            self.report(r, "Vista de dibujo cambiada.");
        }
        if let Some(src) = super::legend_ui::LegendSource::of_detail(self.ed.model(), id) {
            self.legend_group(ui, src);
        }
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            if ui.button("Borrar la vista de dibujo").clicked() {
                let r = self.ed.transact("Borrar vista de dibujo", |m| {
                    m.remove_draft_view(id).map(|_| ())
                });
                self.report(r, "Vista de dibujo borrada.");
            }
        });
    }

    /// The underlays of a level's plan, in the plan's properties.
    pub(super) fn level_underlays_group(&mut self, ui: &mut Ui, level: LevelId) {
        let mut list = self.ed.model().level_underlays(level).to_vec();
        if self.underlays_group(ui, ("lv", level.0), &mut list, UnderlaySource::Level(level)) {
            let r = self.ed.transact("Calcos de la planta", |m| {
                m.set_level_underlays(level, list)
            });
            self.report(r, "Calcos cambiados.");
        }
    }

    /// A list of underlays to edit: what each shows, its colour, how
    /// see-through, moved and turned; one more. `own`: the view they are
    /// under (not offered). Whether something changed.
    fn underlays_group(
        &mut self,
        ui: &mut Ui,
        salt: (&str, u64),
        list: &mut Vec<Underlay>,
        own: UnderlaySource,
    ) -> bool {
        let sources: Vec<(UnderlaySource, String)> = {
            let m = self.ed.model();
            let mut v: Vec<(UnderlaySource, String)> = m
                .levels()
                .iter()
                .map(|l| (UnderlaySource::Level(l.id), format!("Planta · {}", l.name)))
                .collect();
            v.extend(m.sections().map(|s| {
                (
                    UnderlaySource::Section(s.id),
                    format!("Sección · {}", s.title()),
                )
            }));
            v.extend(m.draft_views().iter().map(|d| {
                (
                    UnderlaySource::Drafting(d.id),
                    format!("Dibujo · {}", d.name),
                )
            }));
            v.retain(|(s, _)| *s != own);
            v
        };
        let name_of = |s: UnderlaySource| {
            sources
                .iter()
                .find(|(x, _)| *x == s)
                .map_or_else(|| "—".to_string(), |(_, n)| n.clone())
        };
        let mut changed = false;
        let mut act: Option<(usize, super::underlay_ui::UnderlayMode)> = None;
        group(
            ui,
            &format!("underlays-{}-{}", salt.0, salt.1),
            "Calcos",
            |ui| {
                if list.is_empty() {
                    props::note(
                    ui,
                    "Una planta, sección o vista de dibujo debajo, como referencia para dibujar encima: de un color, transparente, movida y girada.",
                );
                }
                let mut remove = None;
                for (i, u) in list.iter_mut().enumerate() {
                    ui.label(egui::RichText::new(name_of(u.source)).strong());
                    row(
                        ui,
                        "Visible",
                        "Apagado no se ve, pero no pierde dónde va",
                        |ui, _| {
                            let mut on = !u.hidden;
                            if ui.switch(&mut on, "").changed() {
                                u.hidden = !on;
                                changed = true;
                            }
                        },
                    );
                    row(
                        ui,
                        "Bloqueado",
                        "Con el candado no se mueve, gira ni escala",
                        |ui, _| {
                            if ui.switch(&mut u.locked, "").changed() {
                                changed = true;
                            }
                        },
                    );
                    // With the mouse: moved, fitted by two points or scaled
                    // by a length it should have.
                    use super::underlay_ui::UnderlayMode as M;
                    ui.add_enabled_ui(!u.locked, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button("Mover…")
                                .on_hover_text("Punto base y destino, con enganches al calco y al modelo")
                                .clicked()
                            {
                                act = Some((i, M::Move));
                            }
                            if ui
                                .button("Encajar…")
                                .on_hover_text("Dos puntos del calco y dónde van: lo mueve y lo gira")
                                .clicked()
                            {
                                act = Some((i, M::Fit { scale: false }));
                            }
                            if ui
                                .button("Encajar y escalar…")
                                .on_hover_text("Igual, y además lo escala para que el segundo punto caiga en su sitio")
                                .clicked()
                            {
                                act = Some((i, M::Fit { scale: true }));
                            }
                            if ui
                                .button("Escalar por medida…")
                                .on_hover_text("Dos puntos del calco y cuánto mide eso de verdad")
                                .clicked()
                            {
                                act = Some((i, M::Measure));
                            }
                        });
                    });
                    row(
                        ui,
                        "Color",
                        "Todo de este color (apagado: sus colores)",
                        |ui, _| {
                            let mut on = u.color.is_some();
                            let mut rgb = u.color.unwrap_or([120, 140, 170]);
                            let a = ui.switch(&mut on, "").changed();
                            let b = on && ui.color_edit_button_srgb(&mut rgb).changed();
                            if a || b {
                                u.color = on.then_some(rgb);
                                changed = true;
                            }
                        },
                    );
                    row(ui, "Opacidad (%)", "", |ui, w| {
                        let mut o = u.opacity * 100.0;
                        if ui
                            .add_sized(
                                [w - 8.0, 20.0],
                                egui::DragValue::new(&mut o).range(0.0..=100.0),
                            )
                            .changed()
                        {
                            u.opacity = (o / 100.0).clamp(0.0, 1.0);
                            changed = true;
                        }
                    });
                    let free = !u.locked;
                    row(ui, "Escala", "Tamaño del calco (1 = el suyo)", |ui, w| {
                        let mut k = u.scale;
                        if ui
                            .add_enabled(
                                free,
                                egui::DragValue::new(&mut k)
                                    .speed(0.001)
                                    .range(0.001..=1000.0)
                                    .max_decimals(4),
                            )
                            .changed()
                            && k > 0.0
                        {
                            u.scale = k;
                            changed = true;
                        }
                        let _ = w;
                    });
                    for (label, axis) in [("Mover X (m)", 0), ("Mover Y (m)", 1)] {
                        if !free {
                            continue;
                        }
                        row(ui, label, "", |ui, w| {
                            let mut v = if axis == 0 { u.offset.x } else { u.offset.y };
                            if ui
                                .add_sized(
                                    [w - 8.0, 20.0],
                                    egui::DragValue::new(&mut v).speed(0.05).max_decimals(3),
                                )
                                .changed()
                            {
                                if axis == 0 {
                                    u.offset.x = v;
                                } else {
                                    u.offset.y = v;
                                }
                                changed = true;
                            }
                        });
                    }
                    row(
                        ui,
                        "Girar (°)",
                        "Sobre su origen, antes de moverlo",
                        |ui, w| {
                            if !free {
                                ui.label(format!("{:.2}", u.rotation.to_degrees()));
                                return;
                            }
                            let mut deg = u.rotation.to_degrees();
                            if ui
                                .add_sized(
                                    [w - 8.0, 20.0],
                                    egui::DragValue::new(&mut deg).speed(0.5),
                                )
                                .changed()
                            {
                                u.rotation = deg.to_radians();
                                changed = true;
                            }
                        },
                    );
                    if ui.small_button("Quitar este calco").clicked() {
                        remove = Some(i);
                    }
                    ui.separator();
                }
                if let Some(i) = remove {
                    list.remove(i);
                    changed = true;
                }
                ui.menu_button("Añadir calco…", |ui| {
                    for (s, n) in &sources {
                        if ui.button(n).clicked() {
                            list.push(Underlay::of(*s));
                            changed = true;
                            ui.close();
                        }
                    }
                });
            },
        );
        if let Some((i, mode)) = act {
            let host = match own {
                UnderlaySource::Level(l) => Some(super::underlay_ui::UnderlayHost::Level(l)),
                UnderlaySource::Drafting(d) => Some(super::underlay_ui::UnderlayHost::Drafting(d)),
                UnderlaySource::Section(_) => None,
            };
            if let Some(host) = host {
                self.start_underlay_pick(host, i, mode);
            }
        }
        changed
    }

    /// Where the cursor snaps in a drafting view (the elevation of a sketch
    /// too), from `base` if something is being placed or moved: the ends,
    /// middles and crossings of its lines, square to them, and the
    /// tracking lines; Shift keeps to 45°, and orthogonal mode (F8) to the
    /// horizontal or the vertical.
    pub(super) fn drafting_snap(
        &self,
        ctx: &egui::Context,
        id: DraftViewId,
        raw: Point2,
        reach: f64,
        base: Option<Point2>,
        skip: &BTreeSet<Element>,
    ) -> Snap {
        let extra: Vec<Point2> = base.into_iter().collect();
        let mut s = crate::snap::snap_view_except(
            self.ed.model(),
            ViewRef::Drafting(id),
            raw,
            reach,
            &extra,
            self.snap_filter,
            base,
            skip,
        );
        if let Some(b) = base {
            if self.cad_settings.ortho && matches!(s.kind, SnapKind::Free | SnapKind::OnEdge) {
                s = Snap::at(crate::cad::ortho(b, s.point), SnapKind::Constrained);
            } else if ctx.input(|i| i.modifiers.shift) {
                s = crate::snap::constrain(b, s);
            } else if self.snap_filter.tracking {
                s = crate::snap::track(b, s, self.view.to_metres(TRACK_REACH));
            }
        }
        s
    }
}
