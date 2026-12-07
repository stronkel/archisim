//! The plan view: navigation, snapping, clicks of each tool and what is
//! drawn over the plan picture (selection, handles, previews, cursor).

use super::*;

/// How long the plan or a section waits, after it stops moving, to be
/// drawn again in full.
const SETTLE: std::time::Duration = std::time::Duration::from_millis(150);

impl ArchiSimApp {
    pub(super) fn plan_view(&mut self, ui: &mut Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let ctx = ui.ctx().clone();
        let painter = ui.painter_at(rect);
        self.canvas = rect;

        if self.fit_requested && rect.width() > 50.0 {
            self.fit_requested = false;
            let area = self.fit_area(rect);
            match self.ed.level_bounds() {
                Some((lo, hi)) => self.view.fit(area, lo, hi, 40.0),
                None => self
                    .view
                    .fit(area, Point2::new(-2.0, -2.0), Point2::new(18.0, 12.0), 20.0),
            }
            self.view.shift_to(rect, area);
        }

        crate::profile::time("planta: navigate", || self.navigate(&ctx, &response, rect));
        let reference = self.reference_level();
        let walls_key = (
            self.ed.revision(),
            self.ed.level,
            self.cut_plane.to_bits(),
            reference,
        );
        if self.other_walls_key != Some(walls_key) {
            self.other_walls = archisim_plan::other_level_walls(
                self.ed.model(),
                self.ed.level,
                self.cut_plane,
                reference,
            )
            .ids();
            self.other_walls_key = Some(walls_key);
        }
        crate::profile::time("planta: track_cursor", || {
            self.track_cursor(&ctx, &response, rect)
        });
        crate::profile::time("planta: sculpt_follow", || self.sculpt_follow(&ctx));
        // Keys go to the plan unless a field is being typed in (a temporary
        // dimension's too: egui lets go of the focus on Esc before the plan
        // sees it).
        if !crate::app::typing_in_text(&ctx) && self.temp_edit.is_none() {
            self.keyboard_in_view(&ctx);
        }
        crate::profile::time("planta: clicks", || self.clicks(&ctx, &response, rect));

        // Paper, grid, the plan itself, then what is being done on top.
        painter.rect_filled(rect, CornerRadius::ZERO, PAPER);
        if self.show_grid {
            self.draw_grid(&painter, rect);
        }
        crate::profile::time("planta: draw_plan", || self.draw_plan(&ctx, &painter, rect));
        // In a sketch, the rest of the plan behind a veil (before what is
        // drawn over the plan: selection, previews, the order running).
        crate::profile::time("planta: draw_sketch", || self.draw_sketch(&painter, rect));
        crate::profile::time("planta: draw_sketch_candidate", || {
            self.draw_sketch_candidate(&ctx, &painter, rect)
        });
        crate::profile::time("planta: draw_plan_ghost", || {
            self.draw_plan_ghost(&ctx, &painter, rect)
        });
        crate::profile::time("planta: draw_links_in_plan", || {
            self.draw_links_in_plan(&painter, rect)
        });
        crate::profile::time("planta: draw_team", || self.draw_team(&painter, rect));
        crate::profile::time("planta: draw_origin", || self.draw_origin(&painter, rect));
        crate::profile::time("planta: draw_selection", || {
            self.draw_selection(&painter, rect)
        });
        crate::profile::time("planta: draw_underlay_pick", || {
            self.draw_underlay_pick(&painter, rect)
        });
        crate::profile::time("planta: draw_cte_route", || {
            self.draw_cte_route(&painter, rect)
        });
        crate::profile::time("planta: draw_temp_dims", || {
            self.draw_temp_dims(&painter, rect)
        });
        crate::profile::time("planta: draw_anchor_drag", || {
            self.draw_anchor_drag(&painter, rect)
        });
        crate::profile::time("planta: draw_flip_controls", || {
            self.draw_flip_controls(&painter, rect);
            self.draw_join_controls(&painter, rect)
        });
        crate::profile::time("planta: draw_hotspots", || {
            self.draw_hotspots(&painter, rect)
        });
        crate::profile::time("planta: draw_wall_preview", || {
            self.draw_wall_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_concept_drop", || {
            self.draw_concept_drop(&painter, rect)
        });
        crate::profile::time("planta: draw_slab_preview", || {
            self.draw_slab_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_opening_preview", || {
            self.draw_opening_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_member_preview", || {
            self.draw_member_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_foundation_preview", || {
            self.draw_foundation_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_module_preview", || {
            self.draw_module_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_concept_preview", || {
            self.draw_concept_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_urban_preview", || {
            self.draw_urban_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_marking_preview", || {
            self.draw_marking_preview(&painter, rect)
        });
        self.draw_node_pick(&painter, rect);
        self.draw_replace_area(&painter, rect);
        self.draw_zone_brush(&painter, rect);
        self.draw_carto_outline(&painter, rect);
        crate::profile::time("planta: draw_pool_preview", || {
            self.draw_pool_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_planting_preview", || {
            self.draw_planting_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_services_preview", || {
            self.draw_services_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_method_preview", || {
            self.draw_method_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_space_preview", || {
            self.draw_space_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_section_preview", || {
            self.draw_section_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_roof_preview", || {
            self.draw_roof_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_stair_preview", || {
            self.draw_stair_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_terrain_preview", || {
            self.draw_terrain_preview(&painter, rect)
        });
        self.draw_context_fit_preview(&painter, rect);
        self.draw_hidden_pieces(&painter, rect);
        self.draw_street_readout(&painter, rect);
        self.draw_grade_pick(&painter, rect);
        crate::profile::time("planta: draw_brush_plan", || {
            self.draw_brush_plan(&painter, rect)
        });
        crate::profile::time("planta: draw_curtain_preview", || {
            self.draw_curtain_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_railing_preview", || {
            self.draw_railing_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_object_preview", || {
            self.draw_object_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_wand_preview", || {
            self.draw_wand_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_dim_preview", || {
            self.draw_dim_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_drag_preview", || {
            self.draw_drag_preview(&painter, rect)
        });
        crate::profile::time("planta: draw_cad", || self.draw_cad(&painter, rect));
        crate::profile::time("planta: draw_tracking", || {
            self.draw_tracking(&painter, rect)
        });
        crate::profile::time("planta: draw_cursor", || self.draw_cursor(&painter, rect));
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

        crate::profile::time("planta: draw_overlays", || {
            self.draw_overlays(&ctx, &painter, rect)
        });
        crate::profile::time("planta: template_pill", || {
            self.template_pill(ui, self.fit_area(rect))
        });
        crate::profile::time("planta: temp_edit_ui", || self.temp_edit_ui(&ctx));
        crate::profile::time("planta: terrain_z_editor", || {
            self.terrain_z_editor(&ctx, rect)
        });

        let icon = match self.tool {
            Tool::Wall
            | Tool::Slab
            | Tool::Door
            | Tool::Window
            | Tool::Dimension
            | Tool::Column
            | Tool::Beam
            | Tool::Zone
            | Tool::Section
            | Tool::Roof
            | Tool::Stair
            | Tool::Terrain
            | Tool::CurtainWall
            | Tool::Railing
            | Tool::Object
            | Tool::Grid
            | Tool::RefPlane
            | Tool::Footing
            | Tool::Module
            | Tool::Mass
            | Tool::PushPull
            | Tool::DivideFace
            | Tool::Deform
            | Tool::MassOffset
            | Tool::Tape
            | Tool::Plot
            | Tool::Pool
            | Tool::Brush
            | Tool::Road
            | Tool::Roundabout
            | Tool::Node
            | Tool::ModularBox
            | Tool::World
            | Tool::Decal
            | Tool::Marking
            | Tool::Planting
            | Tool::Pipe
            | Tool::Duct
            | Tool::Device
            | Tool::Elevator
            | Tool::TeamZone => CursorIcon::Crosshair,
            Tool::Paint => CursorIcon::PointingHand,
            Tool::Cad => match self.cad_want() {
                Some(crate::cad::Want::Pick) => CursorIcon::Cell,
                Some(crate::cad::Want::Select) if self.hover.is_some() => CursorIcon::PointingHand,
                Some(crate::cad::Want::Select) => CursorIcon::Default,
                _ => CursorIcon::Crosshair,
            },
            Tool::Arrow if self.drag.is_some() => CursorIcon::Grabbing,
            Tool::Arrow if matches!(self.hover_grip, Some(Grip::Body)) => CursorIcon::Move,
            Tool::Arrow if self.hover_grip.is_some() => CursorIcon::Grab,
            Tool::Arrow if self.hover.is_some() => CursorIcon::PointingHand,
            Tool::Arrow => CursorIcon::Default,
        };
        let icon = match response.hover_pos() {
            Some(pos) if self.drag.is_none() && self.over_temp_controls(rect, pos) => {
                CursorIcon::PointingHand
            }
            _ => icon,
        };
        if response.hovered() {
            ctx.set_cursor_icon(icon);
        }
    }

    /// Whether the plan or section view is being moved: since it last
    /// moved, less than [`SETTLE`] has gone by or the button that moves
    /// it is still held. Until it stops, the picture drawn before is moved
    /// with the view (drawing it again at every step is what made moving
    /// around slow); once it stops, it is drawn once, in full.
    pub(super) fn view_moving(&self, ctx: &egui::Context) -> bool {
        let Some(at) = self.view_moved_at else {
            return false;
        };
        let held = ctx.input(|i| {
            i.pointer.button_down(PointerButton::Secondary)
                || i.pointer.button_down(PointerButton::Middle)
        });
        let left = SETTLE.saturating_sub(at.elapsed());
        if left.is_zero() && !held {
            return false;
        }
        ctx.request_repaint_after(left.max(std::time::Duration::from_millis(16)));
        true
    }

    /// Paints a picture drawn for the region `lo`–`hi` where that region
    /// is now on screen.
    pub(super) fn paint_moved(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        tex: &egui::TextureHandle,
        lo: Point2,
        hi: Point2,
    ) {
        let a = self.view.to_screen(rect, Point2::new(lo.x, hi.y));
        let b = self.view.to_screen(rect, Point2::new(hi.x, lo.y));
        painter.image(
            tex.id(),
            Rect::from_min_max(a, b),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    pub(super) fn navigate(&mut self, ctx: &egui::Context, response: &egui::Response, rect: Rect) {
        self.touch_area = Some(crate::touch::Area {
            rect,
            three_d: false,
        });
        let before = self.view;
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
    }

    /// The level drawn underneath the active plan, when the reference is on.
    pub(super) fn reference_level(&self) -> Option<LevelId> {
        if self.show_underlay {
            archisim_plan::level_below(self.ed.model(), self.ed.level)
        } else {
            None
        }
    }

    /// The snapped point near `raw`, with the snaps of the bottom bar.
    fn snap_at(&self, raw: Point2, reach: f64, extra: &[Point2], skip: &BTreeSet<Element>) -> Snap {
        let now = snap_filtered(
            &self.ed,
            self.ed.level,
            raw,
            reach,
            extra,
            skip,
            self.snap_filter,
            &self.other_walls,
        );
        // The point taken before stays while the cursor is near it, in the
        // same model, level and tool.
        let key = (self.ed.revision(), self.ed.level, self.tool);
        // … and only if it is still on offer (not switched off in the
        // bottom bar, not part of what is being dragged).
        let before = self
            .held_snap
            .get()
            .filter(|(r, l, t, _)| (*r, *l, *t) == key)
            .map(|h| h.3)
            .filter(|b| {
                let again = snap_filtered(
                    &self.ed,
                    self.ed.level,
                    b.point,
                    reach * 0.02,
                    extra,
                    skip,
                    self.snap_filter,
                    &self.other_walls,
                );
                again.kind.is_point() && again.point.approx_eq(b.point)
            });
        let s = crate::snap::hold(before, now, raw, reach);
        self.held_snap.set(Some((key.0, key.1, key.2, s)));
        s
    }

    /// Polar tracking from `from`, if it is on.
    fn track_at(&self, from: Point2, s: Snap) -> Snap {
        if self.snap_filter.tracking {
            track(from, s, self.view.to_metres(TRACK_REACH))
        } else {
            s
        }
    }

    pub(super) fn track_cursor(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        rect: Rect,
    ) {
        let Some(pos) = response.hover_pos() else {
            // On a touch screen the pointer goes where the finger taps
            // (the keypad, a button): the point stays where it was drawn,
            // so a typed length keeps its direction.
            if !self.touch.seen {
                self.cursor = None;
            }
            self.hover = None;
            return;
        };
        self.space_held = ctx.input(|i| i.key_down(Key::Space));
        let raw = self.view.to_model(rect, pos);
        let reach = self.view.to_metres(crate::touch::reach(SNAP_REACH));
        // Picking with the arrow keeps its own, narrower reach.
        let pick_reach = self.view.to_metres(crate::touch::reach(REACH));
        if self.underlay_pick.is_some() {
            self.underlay_cursor(ctx, raw, reach);
            return;
        }
        let model = self.ed.model();
        match self.tool {
            Tool::Cad => self.cad_cursor(ctx, raw, reach),
            Tool::Wall => {
                let chain = self.wall_tool.chain();
                let mut s = self.snap_at(raw, reach, &chain, &BTreeSet::new());
                // Back by the first point of a chain of walls: it closes.
                if let Some(first) = self.wall_closing_point(raw, reach) {
                    s = Snap::at(first, SnapKind::Endpoint);
                    self.held_snap
                        .set(Some((self.ed.revision(), self.ed.level, self.tool, s)));
                }
                let closing = self.wall_closing_point(raw, reach).is_some();
                if let (false, Some(a)) = (closing, self.wall_tool.tracking_from()) {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Slab if self.wand_active(ctx) => {
                let p = crate::snap::round_point(raw);
                self.cursor = Some(Snap::at(p, SnapKind::Free));
                self.hover = None;
                let contour = self.slab_settings.contour;
                let key = (self.ed.revision(), p, contour);
                let fresh = self
                    .wand_preview
                    .as_ref()
                    .is_some_and(|w| (w.0, w.1, w.2) == key);
                if !fresh {
                    let found = room_outline(model, self.ed.level, p, contour)
                        .map_err(|e| explain_room(&e));
                    self.wand_preview = Some((key.0, key.1, key.2, found));
                }
            }
            Tool::Slab => {
                let mut s = self.snap_at(raw, reach, self.slab_tool.corners(), &BTreeSet::new());
                if let Some(a) = self.slab_tool.anchor() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Dimension => {
                let mut s = self.snap_at(raw, reach, self.dim_tool.points(), &BTreeSet::new());
                if let (false, Some(a)) =
                    (self.dim_tool.is_placing(), self.dim_tool.points().last())
                {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(*a, s);
                    } else {
                        s = self.track_at(*a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Zone if self.zone_wand() => {
                let p = crate::snap::round_point(raw);
                self.cursor = Some(Snap::at(p, SnapKind::Free));
                self.hover = None;
                let contour = self.room_settings.contour;
                let key = (self.ed.revision(), p, contour);
                let fresh = self
                    .wand_preview
                    .as_ref()
                    .is_some_and(|w| (w.0, w.1, w.2) == key);
                if !fresh {
                    let found = room_outline(model, self.ed.level, p, contour)
                        .map_err(|e| explain_room(&e));
                    self.wand_preview = Some((key.0, key.1, key.2, found));
                }
            }
            Tool::Roof if self.roof_wand() => {
                let p = crate::snap::round_point(raw);
                self.cursor = Some(Snap::at(p, SnapKind::Free));
                self.hover = None;
                let contour = Contour::ExteriorFace;
                let key = (self.ed.revision(), p, contour);
                let fresh = self
                    .wand_preview
                    .as_ref()
                    .is_some_and(|w| (w.0, w.1, w.2) == key);
                if !fresh {
                    let found = room_outline(model, self.ed.level, p, contour)
                        .map_err(|e| explain_room(&e));
                    self.wand_preview = Some((key.0, key.1, key.2, found));
                }
            }
            Tool::Roof => {
                let mut s = self.snap_at(raw, reach, self.roof_tool.corners(), &BTreeSet::new());
                if let Some(a) = self.roof_tool.anchor() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Zone => {
                let mut s = self.snap_at(raw, reach, self.zone_tool.corners(), &BTreeSet::new());
                if let Some(a) = self.zone_tool.anchor() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Terrain => {
                let s = self.snap_at(raw, reach, &[], &BTreeSet::new());
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Stair => {
                let mut s = self.snap_at(raw, reach, &self.stair_tool.points, &BTreeSet::new());
                if let Some(a) = self.stair_tool.points.last().copied() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Object => {
                let s = self.snap_at(raw, reach, &[], &BTreeSet::new());
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Railing => {
                let mut s = self.snap_at(raw, reach, &self.railing_points, &BTreeSet::new());
                if let Some(a) = self.railing_points.last().copied() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::CurtainWall => {
                let mut s = self.snap_at(raw, reach, &[], &BTreeSet::new());
                if let Some(a) = self.curtain_anchor {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Section => {
                let mut s = self.snap_at(raw, reach, &[], &BTreeSet::new());
                if let Some(a) = self.section_tool.anchor {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Column
            | Tool::Beam
            | Tool::Grid
            | Tool::RefPlane
            | Tool::Footing
            | Tool::Module
            | Tool::Mass
            | Tool::PushPull
            | Tool::DivideFace
            | Tool::Deform
            | Tool::MassOffset
            | Tool::Tape
            | Tool::Paint
            | Tool::Plot
            | Tool::Pool
            | Tool::Road
            | Tool::Roundabout
            | Tool::Node
            | Tool::ModularBox
            | Tool::World
            | Tool::Decal
            | Tool::Marking
            | Tool::Planting
            | Tool::Pipe
            | Tool::Duct
            | Tool::Device
            | Tool::Elevator
            | Tool::TeamZone => {
                let points = match self.tool {
                    Tool::Plot => self.plot_tool.corners().to_vec(),
                    Tool::Pool => self.pool_tool.corners().to_vec(),
                    Tool::Road => self.road_points.clone(),
                    Tool::Planting => self.planting_points.clone(),
                    Tool::Pipe | Tool::Duct => self.run_points.clone(),
                    Tool::Device
                    | Tool::Elevator
                    | Tool::Roundabout
                    | Tool::Node
                    | Tool::ModularBox
                    | Tool::Decal => Vec::new(),
                    Tool::World => self.world_settings.first.into_iter().collect(),
                    Tool::Marking => self.marking_points.clone(),
                    Tool::TeamZone => self.team_ui.zone_start.into_iter().collect(),
                    _ => self.concept_points(),
                };
                // Pushing, offsetting or deforming a volume measures from
                // its own face: the volumes' outlines are not taken then.
                let skip: BTreeSet<Element> =
                    if matches!(self.tool, Tool::PushPull | Tool::Deform | Tool::MassOffset) {
                        self.ed
                            .model()
                            .masses_on_level(self.ed.level)
                            .map(|m| Element::Mass(m.id))
                            .collect()
                    } else {
                        BTreeSet::new()
                    };
                let mut s = self.snap_at(raw, reach, &points, &skip);
                let anchor = match self.tool {
                    Tool::Beam => self.beam_tool.anchor,
                    Tool::Grid | Tool::RefPlane | Tool::Footing => self.foundation_anchor(),
                    Tool::Plot => self.plot_tool.anchor(),
                    Tool::Pool => self.pool_tool.anchor(),
                    Tool::Road => self.road_points.last().copied(),
                    Tool::Planting => self.planting_points.last().copied(),
                    Tool::Pipe | Tool::Duct => self.run_points.last().copied(),
                    Tool::Device
                    | Tool::Elevator
                    | Tool::TeamZone
                    | Tool::Roundabout
                    | Tool::Node
                    | Tool::ModularBox
                    | Tool::Decal => None,
                    Tool::World => self.world_settings.first,
                    Tool::Marking => self.marking_points.last().copied(),
                    _ => self.concept_anchor(),
                };
                if let Some(a) = anchor {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
            }
            Tool::Brush => {
                self.cursor = Some(Snap::at(raw, SnapKind::Free));
                self.hover = None;
            }
            Tool::Door | Tool::Window => {
                let settings = if self.tool == Tool::Door {
                    self.door_settings
                } else {
                    self.window_settings
                };
                self.placement = placement(&self.ed, self.ed.level, raw, reach, &settings);
                self.cursor = Some(Snap::at(crate::snap::round_point(raw), SnapKind::Free));
                self.hover = None;
            }
            Tool::Arrow if self.anchor_drag.is_some() => {
                // A witness end of a temporary dimension: anywhere it snaps.
                let s = self.snap_at(raw, reach, &[], &BTreeSet::new());
                self.cursor = Some(s);
                self.hover = None;
                self.hover_grip = None;
            }
            Tool::Arrow if self.drag.is_some() => {
                let Some(d) = &self.drag else {
                    return;
                };
                // The point it was grabbed by is not kept: it cannot be
                // dropped where it is.
                if self
                    .held_snap
                    .get()
                    .is_some_and(|h| h.3.point.approx_eq(d.from))
                {
                    self.held_snap.set(None);
                }
                let mut s = self.snap_at(raw, reach, &[], &d.skip);
                if ctx.input(|i| i.modifiers.shift) {
                    s = constrain(d.from, s);
                } else {
                    s = self.track_at(d.from, s);
                }
                // Its corners, middles and centre line up with those of
                // what is around (moving), or the side pulled does
                // (stretching), unless snapped to a point or Shift held.
                self.object_guides.clear();
                let lining = matches!(d.grip, Grip::Body | Grip::ObjectSize { .. })
                    && d.typed.is_empty()
                    && !ctx.input(|i| i.modifiers.shift)
                    && matches!(
                        s.kind,
                        SnapKind::Free | SnapKind::OnEdge | SnapKind::Aligned
                    );
                if lining {
                    let moving: Vec<Point2> = if d.grip == Grip::Body {
                        self.ed
                            .selection
                            .iter()
                            .filter_map(|e| crate::pick::outline(&self.ed, *e))
                            .flat_map(|o| super::nudge::key_points(&o))
                            .collect()
                    } else {
                        vec![d.from]
                    };
                    if !moving.is_empty() && moving.len() < 400 {
                        let around = self.points_around(s.point, 12.0);
                        let (fix, guides) = super::nudge::align_points(
                            &moving,
                            &around,
                            s.point - d.from,
                            self.view.to_metres(TRACK_REACH),
                        );
                        s = Snap::at(s.point + fix, s.kind);
                        self.object_guides = guides;
                    }
                }
                let Some(d) = &self.drag else {
                    return;
                };
                self.cursor = Some(s);
                self.hover = None;
                self.hover_grip = None;
                let variant = drag_variant(ctx, d.grip);
                let to = self.join_snap(d, d.target(s.point));
                let fresh = self
                    .drag_preview
                    .as_ref()
                    .is_some_and(|p| p.0 == to && p.1 == variant);
                if !fresh {
                    let drag = Drag {
                        grip: d.grip,
                        from: d.from,
                        to,
                        variant,
                    };
                    let ghost = crate::drag::preview(&self.ed, &self.ed.selection, &drag)
                        .map_err(|e| crate::units::explain(&e));
                    self.drag_preview = Some((to, variant, ghost));
                }
            }
            // Fitting the surroundings: its points are taken like those of
            // a drawing tool (corners, edges, middles of the surroundings
            // and of the project), with tracking from the last one.
            Tool::Arrow if self.context_fit.picking() => {
                let picks = self.context_fit.picks.clone();
                let mut s = self.snap_at(raw, reach, &picks, &BTreeSet::new());
                if let Some(a) = picks.last().copied() {
                    if ctx.input(|i| i.modifiers.shift) {
                        s = constrain(a, s);
                    } else {
                        s = self.track_at(a, s);
                    }
                }
                self.cursor = Some(s);
                self.hover = None;
                self.hover_grip = None;
                self.under_cursor.clear();
            }
            Tool::Arrow => {
                self.cursor = Some(Snap::at(crate::snap::round_point(raw), SnapKind::Free));
                self.hover_road = if self.window_start.is_some() || self.drag.is_some() {
                    self.hover_road.filter(|_| self.drag.is_some())
                } else {
                    self.street_under(raw, pick_reach)
                };
                self.hover_grip = if self.window_start.is_some() {
                    None
                } else {
                    let grip_reach = self.view.to_metres(crate::touch::reach(GRIP_REACH));
                    self.grip_here(raw, grip_reach).map(|g| g.0)
                };
                self.under_cursor = if self.window_start.is_some() {
                    Vec::new()
                } else {
                    {
                        let style = self.view_style.effective();
                        let model = self.ed.model();
                        let ceiling_plan = self.active_ceiling();
                        crate::pick::pick_all(&self.ed, self.ed.level, raw, pick_reach)
                            .into_iter()
                            .filter(|e| crate::pick::in_view(*e, ceiling_plan))
                            .filter(|e| !self.ed.hidden().contains(e))
                            .filter(|e| crate::pick::pickable(model, &style, *e))
                            .collect()
                    }
                };
                // Tab goes on to the next element under the cursor while it
                // stays where Tab was pressed.
                let n = self.under_cursor.len();
                let i = match self.tab_pick {
                    Some((at, i)) if n > 1 && at.distance(raw) <= pick_reach => i % n,
                    _ => {
                        self.tab_pick = None;
                        0
                    }
                };
                self.hover = self.under_cursor.get(i).copied();
            }
        }
        self.align_cursor(ctx.input(|i| i.modifiers.shift));
    }

    pub(super) fn keyboard_in_view(&mut self, ctx: &egui::Context) {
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
        if self.drag.is_some() {
            self.keyboard_while_dragging(ctx, &events, enter, escape, backspace);
            return;
        }
        if self.underlay_keys(ctx) || self.nudge_keys(ctx, None) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F8)) {
            self.toggle_ortho();
        }
        // Esc leaves «Elegir línea» of a sketch first.
        if escape && self.sketch_picking() {
            self.toggle_sketch_pick();
            return;
        }
        if space && self.flip_stair_turn() {
            return;
        }
        if self.road_height_keys(ctx) {
            return;
        }
        if self.tool == Tool::Pipe {
            let (up, down) =
                ctx.input(|i| (i.key_pressed(Key::PageUp), i.key_pressed(Key::PageDown)));
            if up || down {
                self.run_change_level(up);
                return;
            }
        }
        if space && self.tool == Tool::Wall {
            self.flip_wall_tool();
            return;
        }
        if space && self.tool == Tool::World {
            self.world_turn();
            return;
        }
        if space && self.tool == Tool::ModularBox {
            self.box_turn();
            return;
        }
        if enter && self.tool == Tool::Node && self.node_finish() {
            return;
        }
        if enter && self.replace_area_finish() {
            return;
        }
        if enter && self.carto_outline_finish() {
            return;
        }
        if self.command_keys(&events, enter, escape, backspace, space) {
            return;
        }
        if self.tool == Tool::Cad {
            return;
        }
        let drawing = self.drawing_bim();
        let mut used_text = false;
        for e in &events {
            if let egui::Event::Text(t) = e {
                for c in t.chars() {
                    used_text |= match self.tool {
                        Tool::Mass
                            if self.mass_settings.mode != crate::editor::MassMode::Circle
                                && !self.mass_line() =>
                        {
                            self.mass_tool.type_char(c)
                        }
                        Tool::PushPull | Tool::Deform | Tool::MassOffset => self.concept_type(c),
                        Tool::Plot => self.plot_tool.type_char(c),
                        Tool::Pool => self.pool_tool.type_char(c),
                        Tool::Wall => self.wall_tool.type_char(c),
                        Tool::Slab => self.slab_tool.type_char(c),
                        Tool::Zone => self.zone_tool.type_char(c),
                        Tool::Roof => self.roof_tool.type_char(c),
                        _ => false,
                    };
                }
            }
        }
        if !used_text && !drawing {
            // Tool keys: M muro, F forjado, P puerta, V ventana.
            for e in &events {
                if let egui::Event::Text(t) = e {
                    self.tool_key(t);
                }
            }
        }
        let edited_length = backspace
            && match self.tool {
                Tool::Wall => self.wall_tool.backspace(),
                Tool::Slab => self.slab_tool.backspace(),
                Tool::Zone => self.zone_tool.backspace(),
                Tool::Roof => self.roof_tool.backspace(),
                Tool::Stair => self.stair_tool.points.pop().is_some(),
                Tool::Railing => self.railing_points.pop().is_some(),
                Tool::Terrain => self.terrain_back(),
                Tool::Mass => self.mass_tool.backspace(),
                Tool::PushPull | Tool::Deform | Tool::MassOffset => self.concept_backspace(),
                Tool::Plot => self.plot_tool.backspace(),
                Tool::Pool => self.pool_tool.backspace(),
                Tool::Road => self.road_points.pop().is_some(),
                Tool::Marking => self.marking_points.pop().is_some(),
                Tool::Planting => self.planting_points.pop().is_some(),
                Tool::Pipe | Tool::Duct => self.run_points.pop().is_some(),
                _ => false,
            };
        if !edited_length && (delete || backspace) && !drawing {
            self.delete();
        }
        // Space turns the selected door or window (or flips the selected
        // walls); with the door or window tool, the one being placed.
        if space && !drawing {
            match self.tool {
                Tool::Door | Tool::Window => {
                    let s = if self.tool == Tool::Door {
                        &mut self.door_settings
                    } else {
                        &mut self.window_settings
                    };
                    s.hand = match s.hand {
                        Hand::Left => Hand::Right,
                        Hand::Right => Hand::Left,
                    };
                    let hand = s.hand;
                    self.say(match hand {
                        Hand::Left => "Mano izquierda (Espacio para cambiarla).",
                        Hand::Right => "Mano derecha (Espacio para cambiarla).",
                    });
                }
                Tool::Arrow => {
                    let sel: Vec<Element> = self.ed.selection.iter().copied().collect();
                    match self.ed.turn_members(&sel) {
                        Ok(0) => {
                            self.flip_selected(None);
                        }
                        Ok(_) => self.say("Pilares girados 90° / vigas invertidas."),
                        Err(e) => self.complain(format!("No se puede girar: {e}.")),
                    }
                }
                Tool::Module => self.turn_module_tool(),
                Tool::Elevator => {
                    self.elevator_turn();
                    self.say("Ascensor girado 90° (Espacio para seguir girando).");
                }
                Tool::Device => {
                    let r = &mut self.service_settings.device_rotation;
                    *r = crate::editor::normal_angle(*r + std::f64::consts::FRAC_PI_2);
                    self.say("Aparato girado 90° (Espacio para seguir girando).");
                }
                Tool::Object => {
                    // Mayús+Espacio: 15°, to set it at any angle.
                    let fine = ctx.input(|i| i.modifiers.shift);
                    let step = if fine { 15.0_f64 } else { 90.0 };
                    let r = &mut self.object_settings.rotation;
                    *r = crate::editor::normal_angle(*r + step.to_radians());
                    let deg = r.to_degrees().round();
                    self.say(format!(
                        "Objeto a {deg}° (Espacio: +90°; Mayús+Espacio: +15°)."
                    ));
                }
                Tool::Column => {
                    let r = &mut self.column_settings.rotation;
                    *r = crate::editor::normal_angle(*r + std::f64::consts::FRAC_PI_2);
                    let deg = r.to_degrees().round();
                    self.say(format!("Giro del pilar: {deg}° (Espacio: +90°)."));
                }
                _ => {}
            }
        }
        if enter
            && self.draw_method == super::methods_ui::DrawMethod::Spline
            && !self.spline_points.is_empty()
        {
            self.finish_spline();
        } else if enter {
            let towards = self.cursor.map(|c| c.point).unwrap_or_default();
            match self.tool {
                Tool::Wall => {
                    if let Outcome::Build(pieces) = self.wall_tool.enter(towards) {
                        self.build_walls(pieces);
                    }
                }
                Tool::Slab => match self.slab_tool.enter(towards) {
                    SlabOutcome::Build(outline) => self.build_slab(outline),
                    SlabOutcome::Invalid => self.complain(
                        "El contorno necesita al menos tres esquinas y no puede cruzarse.",
                    ),
                    SlabOutcome::Nothing => {}
                },
                Tool::Terrain => self.finish_terrain(),
                Tool::Mass | Tool::PushPull | Tool::Deform | Tool::MassOffset => {
                    self.concept_enter()
                }
                Tool::Pool => match self.pool_tool.enter(towards) {
                    SlabOutcome::Build(outline) => self.build_pool(outline),
                    SlabOutcome::Invalid => self.complain(
                        "El contorno de la piscina necesita al menos tres esquinas y no puede cruzarse.",
                    ),
                    SlabOutcome::Nothing => {}
                },
                Tool::Plot => match self.plot_tool.enter(towards) {
                    SlabOutcome::Build(outline) => self.build_plot(outline),
                    SlabOutcome::Invalid => self
                        .complain("La linde necesita al menos tres esquinas y no puede cruzarse."),
                    SlabOutcome::Nothing => {}
                },
                Tool::Road => self.finish_road(),
                Tool::Marking => self.finish_marking(),
                Tool::Planting => self.finish_planting(false),
                Tool::Pipe | Tool::Duct => self.finish_run(),
                Tool::Railing => {
                    if let Some(c) = self.cursor {
                        if self.railing_points.len() == 1 {
                            self.railing_click(c.point);
                        }
                    }
                    self.finish_railing();
                }
                Tool::Stair => {
                    if let Some(c) = self.cursor {
                        if self.stair_tool.points.len() == 1 {
                            self.stair_click(c.point);
                        }
                    }
                    self.finish_stair();
                }
                Tool::Roof => match self.roof_tool.enter(towards) {
                    SlabOutcome::Build(outline) => self.build_roof(outline),
                    SlabOutcome::Invalid => self.complain(
                        "El contorno necesita al menos tres esquinas y no puede cruzarse.",
                    ),
                    SlabOutcome::Nothing => {}
                },
                Tool::Zone => match self.zone_tool.enter(towards) {
                    SlabOutcome::Build(outline) => self.build_space(outline),
                    SlabOutcome::Invalid => self.complain(
                        "El contorno necesita al menos tres esquinas y no puede cruzarse.",
                    ),
                    SlabOutcome::Nothing => {}
                },
                Tool::Dimension if !self.dim_tool.enough() => {
                    self.complain("Marca al menos dos puntos para acotar.");
                }
                _ => {}
            }
        }
        if escape && self.concept_drop.is_some() {
            // The volumes stay where they came.
            self.concept_drop = None;
        } else if escape && self.tool != Tool::Cad && self.method_escape() {
            // The spline or the line picking took it.
        } else if escape {
            match self.tool {
                Tool::Wall => {
                    if self.wall_tool.escape() == Escape::Idle {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Slab => {
                    if !self.slab_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Door | Tool::Window | Tool::Column | Tool::Object | Tool::Module => {
                    self.set_tool(Tool::Arrow)
                }
                Tool::Grid | Tool::RefPlane | Tool::Footing => {
                    if !self.foundation_finish() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Mass
                | Tool::PushPull
                | Tool::DivideFace
                | Tool::Deform
                | Tool::MassOffset
                | Tool::Tape
                | Tool::Paint => self.concept_escape(),
                Tool::Plot => {
                    if !self.plot_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Pool => {
                    if !self.pool_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Road => {
                    if self.road_points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Node => {
                    if !self.node_escape() {
                        self.set_tool(Tool::Arrow)
                    }
                }
                Tool::Roundabout | Tool::ModularBox | Tool::Decal => self.set_tool(Tool::Arrow),
                Tool::World => self.world_escape(),
                Tool::Marking => {
                    if self.marking_points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Planting => {
                    if self.planting_points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Brush => {
                    self.end_brush_stroke();
                    self.set_tool(Tool::Arrow);
                }
                Tool::Pipe | Tool::Duct => {
                    if self.run_points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Device | Tool::Elevator => self.set_tool(Tool::Arrow),
                Tool::TeamZone => {
                    if self.team_ui.zone_start.take().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Zone => {
                    if !self.zone_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Roof => {
                    if !self.roof_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Stair => {
                    if self.stair_tool.points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Terrain => {
                    if !self.terrain_back() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Section => {
                    if self.section_tool.anchor.take().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Railing => {
                    if self.railing_points.pop().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::CurtainWall => {
                    if self.curtain_anchor.take().is_none() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Beam => {
                    if self.beam_tool.is_drawing() {
                        self.beam_tool.finish();
                    } else {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Cad => self.cad_escape(),
                Tool::Dimension => {
                    if !self.dim_tool.escape() {
                        self.set_tool(Tool::Arrow);
                    }
                }
                Tool::Arrow => {
                    self.window_start = None;
                    self.ed.selection.clear();
                    self.rebar_pick = false;
                    self.road_grade_pick = None;
                    self.replace.picking = None;
                    self.piece_pick = None;
                    self.blocks.picking = false;
                    self.blocks.brush = false;
                    self.blocks.stroke.clear();
                    self.carto_outline_pick = None;
                    self.context_fit.stop();
                }
            }
        }
    }

    /// While dragging: a typed distance and Enter drop the selection that
    /// far towards the cursor; Esc cancels.
    pub(super) fn keyboard_while_dragging(
        &mut self,
        ctx: &egui::Context,
        events: &[egui::Event],
        enter: bool,
        escape: bool,
        backspace: bool,
    ) {
        if escape {
            self.drag = None;
            self.drag_preview = None;
            self.say("Cancelado.");
            return;
        }
        if let Some(d) = &mut self.drag {
            for e in events {
                if let egui::Event::Text(t) = e {
                    for c in t.chars() {
                        if c.is_ascii_digit() || matches!(c, ',' | '.' | 'm' | 'c' | 'M' | 'C') {
                            d.typed.push(c);
                        }
                    }
                }
            }
            if backspace {
                d.typed.pop();
            }
        }
        if enter {
            if let Some(c) = self.cursor {
                let variant = ctx.input(|i| i.modifiers.command);
                self.finish_drag(c.point, variant);
            }
        }
    }

    /// Whether a click with the slab tool uses the magic wand: the wand is
    /// chosen, or Space is held, and no outline is being drawn.
    fn wand_active(&self, ctx: &egui::Context) -> bool {
        !self.slab_tool.is_drawing()
            && (self.slab_settings.wand || ctx.input(|i| i.key_down(Key::Space)))
    }

    pub(super) fn clicks(&mut self, ctx: &egui::Context, response: &egui::Response, rect: Rect) {
        if self.underlay_pick.is_some() {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.underlay_click(c.point);
                }
            }
            return;
        }
        let shift = ctx.input(|i| i.modifiers.shift || i.modifiers.command);
        // The values of the temporary dimensions and the flip arrows come
        // before the tool, as in Revit.
        if response.clicked_by(PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                if self.click_temp_controls(rect, pos) {
                    return;
                }
            }
        }
        // Spline and Elegir línea take the clicks of any tool that offers
        // them.
        if self.draw_method != super::methods_ui::DrawMethod::Normal && self.tool != Tool::Cad {
            if self.draw_method == super::methods_ui::DrawMethod::Spline
                && (response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary))
            {
                self.finish_spline();
                return;
            }
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    if self.method_click(c.point) {
                        return;
                    }
                }
            }
        }
        // A slab or a ceiling composed by hand in plan: a click (or a
        // drag) marks pieces.
        if self.sketch_marking() {
            if let Some(pos) = response.interact_pointer_pos() {
                let p = self.view.to_model(rect, pos);
                if response.clicked_by(PointerButton::Primary) {
                    self.sketch_mark_at(p);
                } else if response.dragged_by(PointerButton::Primary) {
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
        // «Elegir línea» of a sketch.
        if self.sketch_picking() {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    let p = self.view.to_model(rect, pos);
                    self.sketch_pick_at(p);
                }
            }
            return;
        }
        // Volumes just brought in, waiting to be placed.
        if self.concept_drop.is_some() {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.concept_drop_click(c.point);
                }
            }
            return;
        }
        if self.piece_pick.is_some() && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.piece_click(c.point);
                }
            }
            // A window over several pieces hides them all.
            if self.piece_pick == Some(super::pieces_ui::PiecePick::Hide) {
                if response.drag_started_by(PointerButton::Primary) {
                    self.window_start = ctx
                        .input(|i| i.pointer.press_origin())
                        .map(|o| self.view.to_model(rect, o));
                }
                if response.drag_stopped() {
                    if let (Some(a), Some(c)) = (self.window_start.take(), self.cursor) {
                        self.hide_pieces_in(a, c.point);
                    }
                }
            }
            return;
        }
        if self.context_fit.picking() && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.context_fit_click(c.point);
                }
            }
            return;
        }
        if self.carto_outline_pick.is_some() && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.carto_outline_click(c.point);
                }
            }
            return;
        }
        if self.blocks.brush && self.tool == Tool::Arrow {
            let painting = response.dragged_by(PointerButton::Primary)
                || response.clicked_by(PointerButton::Primary);
            if painting {
                if let Some(c) = self.cursor {
                    self.zone_brush_at(c.point);
                }
            }
            if response.drag_stopped() || response.clicked_by(PointerButton::Primary) {
                self.zone_brush_done();
            }
            return;
        }
        if self.blocks.picking && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.blocks_click(c.point);
                }
            }
            return;
        }
        if self.replace.picking.is_some() && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.replace_area_click(c.point);
                }
            }
            return;
        }
        if self.road_grade_pick.is_some() && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                if let Some(c) = self.cursor {
                    self.road_grade_click(ctx, c.point);
                }
            }
            return;
        }
        if self.rebar_pick && self.tool == Tool::Arrow {
            if response.clicked_by(PointerButton::Primary) {
                let e = self.hover;
                self.rebar_click(e);
            }
            return;
        }
        match self.tool {
            Tool::Cad => self.cad_clicks(ctx, response, rect),
            Tool::Wall => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        if let Outcome::Build(pieces) = self.wall_tool.click(c.point) {
                            self.build_walls(pieces);
                        }
                    }
                }
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.wall_tool.finish();
                }
            }
            Tool::Slab if self.wand_active(ctx) => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.build_slab_in_room(c.point);
                    }
                }
            }
            Tool::Slab => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        match self.slab_tool.click(c.point) {
                            SlabOutcome::Build(outline) => self.build_slab(outline),
                            SlabOutcome::Invalid => self.complain(
                                "El contorno no puede cruzarse: corrige la última esquina.",
                            ),
                            SlabOutcome::Nothing => {}
                        }
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.slab_tool.finish();
                }
            }
            Tool::Door | Tool::Window => {
                if response.clicked_by(PointerButton::Primary) {
                    self.place_opening();
                }
            }
            Tool::Terrain => {
                // A rectangle and a ramp take two clicks: a quick second
                // one is a click, not the end.
                let two_clicks = self.terrain_settings.ramp
                    || (self.terrain_settings.pad && self.terrain_settings.pad_rect);
                if response.double_clicked_by(PointerButton::Primary) && !two_clicks {
                    self.finish_terrain();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.terrain_click(c.point);
                    }
                }
            }
            Tool::Stair => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_stair();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.stair_click(c.point);
                    }
                }
            }
            Tool::Roof => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.roof_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.roof_tool.finish();
                }
            }
            Tool::Zone => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.space_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.zone_tool.finish();
                }
            }
            Tool::Column | Tool::Beam => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.member_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary)
                    || response.double_clicked_by(PointerButton::Primary)
                {
                    self.beam_tool.finish();
                }
            }
            Tool::Dimension => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.dim_tool.enough();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        let reach = self.view.to_metres(crate::touch::reach(REACH));
                        let out = self.dim_tool.click(
                            &self.ed,
                            self.ed.level,
                            self.dim_settings,
                            c.point,
                            reach,
                        );
                        self.dim_outcome(out);
                    }
                }
            }
            Tool::Object => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.object_click(c.point);
                    }
                }
            }
            Tool::Module => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.module_click(c.point);
                    }
                }
            }
            Tool::Pool => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.pool_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.pool_tool.finish();
                }
            }
            Tool::Plot => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.plot_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.plot_tool.finish();
                }
            }
            Tool::Pipe | Tool::Duct => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_run();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.run_click(c.point);
                    }
                }
            }
            Tool::Device => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.device_click(c.point);
                    }
                }
            }
            Tool::Elevator => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.elevator_click(c.point);
                    }
                }
            }
            Tool::TeamZone => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.team_zone_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.team_ui.zone_start = None;
                    self.set_tool(Tool::Arrow);
                }
            }
            Tool::Brush => self.brush_clicks(ctx, response),
            Tool::Planting => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_planting(false);
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.planting_click(c.point);
                    }
                }
            }
            Tool::Marking => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_marking();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.marking_click(c.point);
                    }
                }
            }
            Tool::Roundabout => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.roundabout_click(c.point);
                    }
                }
            }
            Tool::Node => {
                self.node_drag(ctx, rect, response);
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.node_finish();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.node_click(c.point);
                    }
                }
            }
            Tool::ModularBox => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.box_click(c.point);
                    }
                }
            }
            Tool::World => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.world_click(c.point);
                    }
                }
            }
            Tool::Decal => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.decal_click(c.point);
                    }
                }
            }
            Tool::Road => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_road();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.road_click(c.point);
                    }
                }
            }
            Tool::Mass
            | Tool::PushPull
            | Tool::DivideFace
            | Tool::Deform
            | Tool::MassOffset
            | Tool::Tape
            | Tool::Paint => {
                let path = self.mass_line();
                if path
                    && (response.double_clicked_by(PointerButton::Primary)
                        || response.clicked_by(PointerButton::Secondary))
                {
                    self.finish_path();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.concept_click(c.point);
                    }
                } else if response.clicked_by(PointerButton::Secondary) {
                    self.concept_escape();
                }
            }
            Tool::Grid | Tool::RefPlane | Tool::Footing => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.foundation_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary)
                    || response.double_clicked_by(PointerButton::Primary)
                {
                    self.foundation_finish();
                }
            }
            Tool::Railing => {
                if response.double_clicked_by(PointerButton::Primary)
                    || response.clicked_by(PointerButton::Secondary)
                {
                    self.finish_railing();
                } else if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.railing_click(c.point);
                    }
                }
            }
            Tool::CurtainWall => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.curtain_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.curtain_anchor = None;
                }
            }
            Tool::Section => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(c) = self.cursor {
                        self.section_click(c.point);
                    }
                }
                if response.clicked_by(PointerButton::Secondary) {
                    self.section_tool.anchor = None;
                }
            }
            Tool::Arrow => {
                // A right click (not held: that moves the view) opens the
                // menu of what is under the cursor.
                if response.clicked_by(PointerButton::Secondary) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let at = self.view.to_model(rect, pos);
                        let frame = ctx.cumulative_frame_nr();
                        self.open_context_menu(pos, self.hover, Some(at), frame);
                    }
                    return;
                }
                // Double click on a section or elevation mark: its view;
                // on an edge of a selected line, fill or slab: a vertex.
                if response.double_clicked_by(PointerButton::Primary) {
                    if let Some(Element::Section(id)) = self.hover {
                        self.open_view(TabKind::Section(id));
                        return;
                    }
                    let at = response
                        .interact_pointer_pos()
                        .map(|p| self.view.to_model(rect, p));
                    if at.is_some_and(|a| self.vertex_double_click(a)) {
                        return;
                    }
                }
                // A click on a vertex of the selection picks it (Supr
                // takes it away) and keeps the selection.
                if response.clicked_by(PointerButton::Primary) && !shift && self.vertex_click() {
                    return;
                }
                let on_terrain = response.clicked_by(PointerButton::Primary)
                    && response
                        .interact_pointer_pos()
                        .is_some_and(|p| self.pick_terrain_points(rect, p, shift));
                if response.clicked_by(PointerButton::Primary) && !on_terrain {
                    let hit = self.hover;
                    match (hit, shift) {
                        (Some(e), true) => {
                            if !self.ed.selection.remove(&e) {
                                self.ed.selection.insert(e);
                            }
                        }
                        (Some(e), false) => {
                            self.ed.selection.clear();
                            self.ed.selection.insert(e);
                        }
                        (None, false) => self.ed.selection.clear(),
                        (None, true) => {}
                    }
                }
                // Handles of the selection (wall ends, slab corners) win
                // over the witness ends of the temporary dimensions.
                let anchor = response
                    .drag_started_by(PointerButton::Primary)
                    .then(|| ctx.input(|i| i.pointer.press_origin()))
                    .flatten()
                    .filter(|p| {
                        let at = self.view.to_model(rect, *p);
                        // Only a handle right under the press: a little
                        // farther, the witness end is meant.
                        let reach = self.view.to_metres(crate::touch::reach(REACH));
                        !matches!(
                            self.grip_here(at, reach),
                            Some((g, _)) if g != Grip::Body
                        )
                    })
                    .and_then(|p| self.anchor_at(rect, p));
                if let Some(a) = anchor {
                    self.anchor_drag = Some(a);
                } else if response.drag_started_by(PointerButton::Primary) {
                    let origin = ctx
                        .input(|i| i.pointer.press_origin())
                        .map(|p| self.view.to_model(rect, p));
                    let reach = self.view.to_metres(crate::touch::reach(GRIP_REACH));
                    let grip = origin.and_then(|o| self.grip_here(o, reach));
                    // A handle of the street under the cursor selects it.
                    if let Some((g, _)) = grip {
                        if let Some(r) = crate::drag::road_of(g) {
                            if !self.ed.selection.contains(&Element::Road(r)) {
                                self.ed.selection = [Element::Road(r)].into_iter().collect();
                            }
                        }
                    }
                    match grip {
                        Some((grip, from)) => {
                            // The selection is grabbed by the nearest
                            // special point, so it can be dropped exactly on
                            // another one.
                            let from = if grip == Grip::Body {
                                snap(&self.ed, self.ed.level, from, reach, &[]).point
                            } else {
                                from
                            };
                            let skip =
                                crate::drag::moving(self.ed.model(), &self.ed.selection, grip);
                            self.drag = Some(DragState {
                                grip,
                                from,
                                typed: String::new(),
                                skip,
                            });
                            self.drag_preview = None;
                        }
                        None => self.window_start = origin,
                    }
                }
                if response.drag_stopped() && self.anchor_drag.is_some() {
                    self.drop_anchor();
                }
                if response.drag_stopped() && self.drag.is_some() {
                    match self.cursor {
                        Some(c) => {
                            let variant = drag_variant(ctx, grip_of(&self.drag));
                            self.finish_drag(c.point, variant);
                        }
                        None => self.say("Cancelado: se ha soltado fuera de la planta."),
                    }
                    self.drag = None;
                }
                if response.drag_stopped() {
                    if let (Some(a), Some(c)) = (self.window_start.take(), self.cursor) {
                        let mut found = in_window(&self.ed, self.ed.level, a, c.point);
                        found.retain(|e| !self.ed.hidden().contains(e));
                        let ceiling_plan = self.active_ceiling();
                        found.retain(|e| crate::pick::in_view(*e, ceiling_plan));
                        let style = self.view_style.effective();
                        found.retain(|e| crate::pick::pickable(self.ed.model(), &style, *e));
                        if !shift {
                            self.ed.selection.clear();
                        }
                        self.ed.selection.extend(found);
                    }
                }
            }
        }
    }

    pub(super) fn draw_grid(&self, painter: &egui::Painter, rect: Rect) {
        let (lo, hi) = self.view.visible(rect);
        for (step, color) in [(1.0, GRID_MINOR), (5.0, GRID_MAJOR)] {
            if step * self.view.zoom < 8.0 {
                continue;
            }
            let mut x = (lo.x / step).ceil() * step;
            while x <= hi.x {
                let sx = self.view.to_screen(rect, Point2::new(x, 0.0)).x;
                painter.line_segment(
                    [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                    Stroke::new(1.0, color),
                );
                x += step;
            }
            let mut y = (lo.y / step).ceil() * step;
            while y <= hi.y {
                let sy = self.view.to_screen(rect, Point2::new(0.0, y)).y;
                painter.line_segment(
                    [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                    Stroke::new(1.0, color),
                );
                y += step;
            }
        }
    }

    /// The sun's shadows on the active level, when the view's style casts
    /// them; kept while the model and the level stay the same.
    fn plan_shadows(&mut self) -> Option<std::sync::Arc<Vec<archisim_geom::junctions::Shape>>> {
        let model = self.ed.shown();
        let casts = archisim_plan::presentation::style_of(&model, &self.view_style)
            .is_some_and(|p| p.shadows);
        if !casts {
            return None;
        }
        let (rev, level) = (self.ed.revision(), self.ed.level);
        if let Some((r, l, sh)) = &self.shadow_cache {
            if *r == rev && *l == level {
                return Some(sh.clone());
            }
        }
        let sh = std::sync::Arc::new(
            model
                .sun_direction()
                .map(|sun| archisim_geom::shadow::shadows(&model, level, sun))
                .unwrap_or_default(),
        );
        self.shadow_cache = Some((rev, level, sh.clone()));
        Some(sh)
    }

    /// How the plan on screen draws the region `lo`–`hi` (without the
    /// sun's shadows).
    pub(super) fn screen_plan_options(&self, lo: Point2, hi: Point2) -> archisim_plan::PlanOptions {
        archisim_plan::PlanOptions {
            viewport: Some((lo, hi)),
            show_reference_lines: self.show_reference_lines,
            scale: self.plan_scale,
            cut_plane: self.cut_plane,
            reference_level: self.reference_level(),
            thin_lines: self.thin_lines,
            phase_view: self.phase_view,
            style: self.screen_style(),
            ceiling: self.active_ceiling(),
            ..archisim_plan::PlanOptions::default()
        }
    }

    pub(super) fn draw_plan(&mut self, ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
        let ppp = ctx.pixels_per_point();
        let size = [
            (rect.width() * ppp).round().max(1.0) as usize,
            (rect.height() * ppp).round().max(1.0) as usize,
        ];
        let (lo, hi) = self.view.visible(rect);
        let key = PlanKey {
            revision: self.ed.revision(),
            level: self.ed.level,
            lo,
            hi,
            size,
            show_reference_lines: self.show_reference_lines,
            scale: self.plan_scale,
            cut_plane: self.cut_plane,
            reference_level: self.reference_level(),
            thin_lines: self.thin_lines,
            phase_view: self.phase_view,
            style: self.screen_style(),
            ceiling: self.active_ceiling(),
        };
        let moving = self.view_moving(ctx);
        let mut picture = std::mem::replace(&mut self.plan, super::picture::Picture::new("plan"));
        let shown = picture.update(ctx, &key, moving, self.at_once, || {
            let model = self.shared_model();
            let shadows = self.plan_shadows();
            let mut options = self.screen_plan_options(lo, hi);
            options.shadows = shadows;
            Box::new(move |k: PlanKey| {
                let mut options = options.clone();
                options.viewport = Some((k.lo, k.hi));
                rasterize_with(&model, k.level, k.size, &options)
            })
        });
        if let Some((k, tex)) = shown {
            self.paint_moved(painter, rect, tex, k.lo, k.hi);
            let a = self.view.to_screen(rect, Point2::new(k.lo.x, k.hi.y));
            let b = self.view.to_screen(rect, Point2::new(k.hi.x, k.lo.y));
            self.loupe_source = Some((tex.id(), Rect::from_min_max(a, b)));
        }
        super::picture::note(painter, rect, "la planta", &picture);
        self.last_plan_ms = picture.last().as_secs_f64() * 1000.0;
        self.plan = picture;
    }

    /// The project origin (0, 0, ±0,00), as the survey mark of a hotspot:
    /// a circle with two filled quarters. It is a snap point of its own.
    fn draw_origin(&self, painter: &egui::Painter, rect: Rect) {
        let o = self.view.to_screen(rect, Point2::new(0.0, 0.0));
        let ink = Color32::from_rgb(70, 72, 84);
        let s = Stroke::new(1.2, ink);
        let r = 6.0;
        for (a0, a1) in [(0.0f32, 90.0f32), (180.0, 270.0)] {
            let mut pts = vec![o];
            for k in 0..=8 {
                let a = (a0 + (a1 - a0) * k as f32 / 8.0).to_radians();
                // Screen y grows downwards: quarters NE and SW.
                pts.push(o + Vec2::new(r * a.cos(), -r * a.sin()));
            }
            painter.add(Shape::convex_polygon(pts, ink, Stroke::NONE));
        }
        painter.circle_stroke(o, r, s);
        painter.line_segment(
            [o - Vec2::new(r + 5.0, 0.0), o + Vec2::new(r + 5.0, 0.0)],
            s,
        );
        painter.line_segment(
            [o - Vec2::new(0.0, r + 5.0), o + Vec2::new(0.0, r + 5.0)],
            s,
        );
    }

    pub(super) fn polygon(&self, rect: Rect, poly: &[Point2]) -> Vec<Pos2> {
        poly.iter().map(|p| self.view.to_screen(rect, *p)).collect()
    }

    pub(super) fn draw_selection(&self, painter: &egui::Painter, rect: Rect) {
        let model = self.ed.model();
        if let Some(h) = self.hover {
            if !self.ed.selection.contains(&h) {
                if let Some(poly) = outline(&self.ed, h) {
                    painter.add(Shape::closed_line(
                        self.polygon(rect, &poly),
                        Stroke::new(2.0, ACCENT.gamma_multiply(0.5)),
                    ));
                }
            }
            // What a click takes, by the cursor, and with more there, which
            // of them (Tab goes on).
            // As Revit: once the cursor rests a moment (or there is more
            // than one there).
            let rest = painter
                .ctx()
                .input(|i| i.pointer.time_since_last_movement())
                >= 0.35;
            if !rest {
                painter
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(360));
            }
            let still = self.drag.is_none()
                && self.window_start.is_none()
                && (rest || self.under_cursor.len() > 1);
            if let (Tool::Arrow, true, Some(c)) = (self.tool, still, self.cursor) {
                let n = self.under_cursor.len();
                let name = super::context_bar::element_name(&h);
                let text = match self.under_cursor.iter().position(|e| *e == h) {
                    Some(i) if n > 1 => format!("{name}  ({} de {n} · Tab)", i + 1),
                    _ => name.to_string(),
                };
                self.draw_label(painter, rect, c.point, text);
            }
        }
        for e in &self.ed.selection {
            let Some(poly) = outline(&self.ed, *e) else {
                continue;
            };
            let pts = self.polygon(rect, &poly);
            painter.add(Shape::closed_line(pts.clone(), Stroke::new(2.0, ACCENT)));
            // A door or window is dragged by its body; mark its middle.
            let spots: Vec<Point2> = match e {
                Element::Opening(id) => opening_geometry(model, *id)
                    .map(|g| vec![g.point((g.t0 + g.t1) / 2.0, g.exterior_offset)])
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            for p in spots {
                let c = self.view.to_screen(rect, p);
                painter.rect_filled(
                    Rect::from_center_size(c, Vec2::splat(7.0)),
                    CornerRadius::ZERO,
                    Color32::BLACK,
                );
                painter.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(7.0)),
                    CornerRadius::ZERO,
                    Stroke::new(1.0, Color32::WHITE),
                    StrokeKind::Inside,
                );
            }
            if let Element::Wall(id) = e {
                if let Some(w) = model.wall(*id) {
                    match w.arc() {
                        Some(arc) => {
                            let pts = self.polygon(rect, &arc.polyline(0.0, 0.01));
                            dashed_path(painter, &pts, REF_LINE);
                        }
                        None => dashed(
                            painter,
                            self.view.to_screen(rect, w.start),
                            self.view.to_screen(rect, w.end),
                            REF_LINE,
                        ),
                    }
                }
            }
        }
    }

    /// Handles of the selection: wall ends and slab corners (black
    /// squares, to stretch) and slab edges (white diamonds, to move the
    /// edge); the one under the cursor is highlighted.
    pub(super) fn draw_hotspots(&self, painter: &egui::Painter, rect: Rect) {
        for h in hotspots(self.ed.model(), &self.grip_elements()) {
            let c = self.view.to_screen(rect, h.point);
            let picked = self.picked_vertex() == Some(h.grip);
            let hot = picked
                || self.hover_grip == Some(h.grip)
                || self.drag.as_ref().is_some_and(|d| d.grip == h.grip);
            if picked {
                painter.circle_stroke(c, 9.0, Stroke::new(1.5, ACCENT));
            }
            let fill = if hot { ACCENT } else { Color32::BLACK };
            match h.grip {
                Grip::SlabEdge { .. } => {
                    let r = if hot { 7.5 } else { 6.0 };
                    let pts = vec![
                        c + Vec2::new(0.0, -r),
                        c + Vec2::new(r, 0.0),
                        c + Vec2::new(0.0, r),
                        c + Vec2::new(-r, 0.0),
                    ];
                    let inside = if hot { ACCENT } else { Color32::WHITE };
                    painter.add(Shape::convex_polygon(
                        pts,
                        inside,
                        Stroke::new(1.0, Color32::BLACK),
                    ));
                }
                Grip::ObjectSize { object, side } => {
                    let model = self.ed.model();
                    let dir = model.object(object).map_or(Vec2::X, |o| {
                        let (dx, dy) = side.dir();
                        let (cs, sn) = (o.rotation.cos(), o.rotation.sin());
                        let far = Point2::new(
                            h.point.x + (dx * cs - dy * sn) * 0.1,
                            h.point.y + (dx * sn + dy * cs) * 0.1,
                        );
                        self.view.to_screen(rect, far) - c
                    });
                    super::handles::arrow(painter, c, dir, ACCENT, hot);
                    let both = painter.ctx().input(|i| i.modifiers.alt);
                    if hot
                        && !both
                        && !model
                            .object(object)
                            .is_some_and(|o| model.type_grows(o.object_type))
                    {
                        if let Some(f) = crate::drag::fixed_side(model, object, side) {
                            super::handles::pin(painter, self.view.to_screen(rect, f));
                        }
                    }
                }
                Grip::ObjectTurn { object } => {
                    if let Some(m) = crate::drag::object_middle(self.ed.model(), object) {
                        super::handles::turn(painter, self.view.to_screen(rect, m), c, hot);
                    }
                }
                Grip::RoadWidth { road, mm, .. } => {
                    // An arrow out from the kerb: pull it to widen.
                    let model = self.ed.model();
                    let dir = model.road(road).map_or(Vec2::X, |r| {
                        let s = mm as f64 / 1000.0;
                        let axis = r.axis_at(s).0;
                        let out = (h.point - axis)
                            .normalized()
                            .unwrap_or(Point2::new(1.0, 0.0));
                        self.view.to_screen(rect, h.point + out * 0.1) - c
                    });
                    super::handles::arrow(painter, c, dir, ACCENT, hot);
                }
                Grip::FillStart { room } | Grip::FillTurn { room } | Grip::FillScale { room } => {
                    self.draw_fill_handle(painter, rect, room, h.grip, c, hot);
                }
                Grip::WallBend { .. } | Grip::RoadBend { .. } => {
                    let r = if hot { 7.5 } else { 6.0 };
                    let inside = if hot { ACCENT } else { Color32::WHITE };
                    painter.circle(c, r, inside, Stroke::new(1.2, Color32::BLACK));
                }
                _ => {
                    let size = Vec2::splat(if hot { 12.0 } else { 9.0 });
                    painter.rect_filled(Rect::from_center_size(c, size), CornerRadius::ZERO, fill);
                    painter.rect_stroke(
                        Rect::from_center_size(c, size),
                        CornerRadius::ZERO,
                        Stroke::new(1.0, Color32::WHITE),
                        StrokeKind::Inside,
                    );
                }
            }
        }
    }

    /// A handle of a room's floor pattern (W3): its start, a white circle
    /// with a cross; the orange dot on its ring to turn it; a blue arrow
    /// on its arm to make it bigger or smaller. While one is dragged, the
    /// pattern's turn or size beside it.
    fn draw_fill_handle(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        room: archisim_core::RoomId,
        grip: Grip,
        c: egui::Pos2,
        hot: bool,
    ) {
        let model = self.ed.model();
        let Some(r) = model.room(room) else { return };
        let Some(h) = crate::drag::fill_handles(r) else {
            return;
        };
        let start = self.view.to_screen(rect, h.start);
        match grip {
            Grip::FillStart { .. } => {
                let k = if hot { 9.0 } else { 7.5 };
                painter.circle(c, k, Color32::WHITE, Stroke::new(1.8, ACCENT));
                let s = Stroke::new(1.6, ACCENT);
                painter.line_segment(
                    [c - Vec2::new(k - 2.5, 0.0), c + Vec2::new(k - 2.5, 0.0)],
                    s,
                );
                painter.line_segment(
                    [c - Vec2::new(0.0, k - 2.5), c + Vec2::new(0.0, k - 2.5)],
                    s,
                );
            }
            Grip::FillTurn { .. } => super::handles::turn(painter, start, c, hot),
            _ => {
                painter.line_segment(
                    [start, c],
                    Stroke::new(1.2, Color32::from_rgba_unmultiplied(40, 110, 220, 150)),
                );
                super::handles::arrow(painter, c, c - start, ACCENT, hot);
            }
        }
        let Some(d) = self.drag.as_ref().filter(|d| d.grip == grip) else {
            return;
        };
        let (Some(f), Some(cur)) = (r.floor_fill, self.cursor) else {
            return;
        };
        let to = d.target(cur.point);
        let after = crate::drag::dragged_fill(r, f, &h, grip, d.from, to);
        let text = match grip {
            Grip::FillTurn { .. } => format!("{:.0}°", after.angle.to_degrees()),
            Grip::FillScale { .. } => format!("× {:.2}", after.scale),
            _ => return,
        };
        super::handles::tag(painter, self.view.to_screen(rect, to), text, ACCENT);
    }

    /// The selection being dragged: the outlines it would have, the line
    /// from where it was grabbed to the cursor, and the distance.
    pub(super) fn draw_drag_preview(&self, painter: &egui::Painter, rect: Rect) {
        let (Some(d), Some(c)) = (&self.drag, self.cursor) else {
            return;
        };
        let to = d.target(c.point);
        let (a, b) = (
            self.view.to_screen(rect, d.from),
            self.view.to_screen(rect, to),
        );
        dashed(painter, a, b, Color32::from_gray(60));
        let variant = self.drag_preview.as_ref().is_some_and(|p| p.1);
        let mut problem = None;
        // The wall the end will join when let go (it reaches its axis).
        if let Grip::WallEnd { wall, start } = d.grip {
            let model = self.ed.model();
            if let Some((p, other)) = crate::drag::join_target(model, wall, start, to) {
                if let Some(poly) = crate::pick::outline(&self.ed, Element::Wall(other)) {
                    let pts = self.polygon(rect, &poly);
                    painter.add(Shape::closed_line(
                        pts,
                        Stroke::new(2.0, Color32::from_rgb(40, 150, 90)),
                    ));
                }
                let c = self.view.to_screen(rect, p);
                painter.circle_stroke(c, 6.0, Stroke::new(2.0, Color32::from_rgb(40, 150, 90)));
            }
        }
        if let Some((_, _, ghost)) = &self.drag_preview {
            match ghost {
                Ok(polys) => {
                    for poly in polys {
                        let pts = self.polygon(rect, poly);
                        painter.add(Shape::line(pts, Stroke::new(1.5, ACCENT)));
                    }
                }
                Err(e) => problem = Some(e.clone()),
            }
        }
        let action = match (d.grip, variant) {
            (Grip::Body, true) => "Copiar",
            (Grip::Body, false) => "Mover",
            (Grip::WallEnd { .. }, false) => "Estirar este muro",
            (Grip::WallEnd { .. }, true) => "Mover la esquina",
            (Grip::SlabCorner { .. }, _) => "Esquina",
            (Grip::SlabEdge { .. }, false) => "Arista",
            (Grip::SlabEdge { .. }, true) => "Nueva esquina",
            (Grip::WallBend { .. }, _) => "Curvar",
            (Grip::BeamEnd { .. }, _) => "Estirar viga",
            (Grip::RoomLabel { .. }, _) => "Rótulo",
            (Grip::FillStart { .. }, _) => "Mover la trama",
            (Grip::FillTurn { .. }, _) => "Girar la trama",
            (Grip::FillScale { .. }, _) => "Escalar la trama",
            (Grip::SectionEnd { .. }, _) => "Estirar sección",
            (Grip::SlopeEnd { .. }, _) => "Pendiente",
            (Grip::RoofCorner { .. }, _) => "Esquina",
            (Grip::RoofNode { .. }, _) => "Encuentro de faldones",
            (Grip::StairPoint { .. }, _) => "Línea de huella",
            (Grip::CurtainEnd { .. }, _) => "Estirar muro cortina",
            (Grip::RailingPoint { .. }, _) => "Barandilla",
            (Grip::RoadPoint { .. }, _) => "Eje del vial",
            (Grip::RoadNode { .. }, _) => "Mover nudo de calles",
            (Grip::RoadBend { .. }, _) => "Curvar calle",
            (Grip::RoadWidth { .. }, _) => "Ensanchar tramo de calle",
            (Grip::RoadSkinEnd { .. }, _) => "Extremo del tramo",
            (Grip::PoolCorner { .. }, _) => "Esquina de la piscina",
            (Grip::OutlineCorner { .. }, _) => "Esquina",
            (Grip::RefPlaneEnd { .. }, _) => "Plano de referencia",
            (Grip::DimPoint { .. }, _) => "Punto de cota",
            (Grip::ObjectSize { side, .. }, _) => side.label(),
            (Grip::ObjectTurn { .. }, _) => "Girar",
            (Grip::OpeningJamb { .. }, _) => "Ancho del hueco",
            (Grip::TerrainPoint { .. }, _) => "Punto",
            (Grip::PadCorner { .. }, _) => "Esquina de la explanación",
            (Grip::DraftPoint { .. }, _) => "Estirar",
        };
        let delta = to - d.from;
        let mut text = if d.typed.is_empty() {
            format!(
                "{action}  {}   {}",
                crate::units::fmt_len(delta.length()),
                fmt_angle(delta.y.atan2(delta.x))
            )
        } else {
            format!(
                "{action}  {}▏   {}",
                d.typed,
                fmt_angle(delta.y.atan2(delta.x))
            )
        };
        // Stretching an object: its size as it will be.
        if let (Grip::ObjectSize { .. }, Some((_, _, Ok(polys)))) = (d.grip, &self.drag_preview) {
            if let Some(o) = polys.first().filter(|o| o.len() >= 4) {
                text = format!(
                    "{action}  {} × {}",
                    crate::units::fmt_len(o[0].distance(o[1])),
                    crate::units::fmt_len(o[1].distance(o[2]))
                );
            }
        }
        if let Some(p) = problem {
            text.push_str(&format!("\nNo se puede: {p}"));
        }
        self.draw_label(painter, rect, c.point, text);
    }

    /// The room the magic wand would turn into a slab.
    fn draw_wand_preview(&self, painter: &egui::Painter, rect: Rect) {
        let (Tool::Slab | Tool::Zone | Tool::Roof, Some(c), Some((_, _, _, found))) =
            (self.tool, self.cursor, &self.wand_preview)
        else {
            return;
        };
        let off = match self.tool {
            Tool::Zone => !self.zone_wand(),
            Tool::Roof => !self.roof_wand(),
            _ => self.slab_tool.is_drawing() || !(self.slab_settings.wand || self.space_held),
        };
        if off {
            return;
        }
        match found {
            Ok(poly) => {
                let pts = self.polygon(rect, poly);
                painter.add(Shape::closed_line(pts, Stroke::new(2.0, ACCENT)));
                self.draw_label(
                    painter,
                    rect,
                    c.point,
                    format!(
                        "Varita mágica   S {}",
                        fmt_area(archisim_core::signed_area(poly).abs())
                    ),
                );
            }
            Err(e) => self.draw_label(painter, rect, c.point, format!("Varita mágica: {e}")),
        }
    }

    /// The walls about to be built, with their layers, their drawn lines
    /// and a mark on the exterior side.
    fn draw_wall_preview(&self, painter: &egui::Painter, rect: Rect) {
        let (Tool::Wall, Some(a), Some(c)) = (self.tool, self.wall_tool.anchor(), self.cursor)
        else {
            return;
        };
        let model = self.ed.model();
        let Some(wtype) = model.wall_type(self.wall_settings.wall_type) else {
            return;
        };
        let pieces = self.wall_tool.preview(c.point);
        let mode = self.wall_tool.mode;
        // Placed points: the centre of a circle, the ends of an arc.
        let marks: Vec<Point2> = self.wall_tool.chain();
        for p in marks.iter().skip(marks.len().saturating_sub(2)) {
            let q = self.view.to_screen(rect, *p);
            painter.circle_stroke(q, 4.0, Stroke::new(1.5, ACCENT));
        }
        if mode == WallMode::Circle {
            dashed(
                painter,
                self.view.to_screen(rect, a),
                self.view.to_screen(rect, c.point),
                ACCENT,
            );
        }
        if pieces.is_empty() {
            return;
        }
        for w in &pieces {
            // As it will be built: the other way round after Space.
            let (start, end, bulge) = self.wall_settings.oriented(w);
            let probe = archisim_core::Wall {
                id: archisim_core::WallId(0),
                guid: archisim_core::GlobalId::new(),
                wall_type: wtype.id,
                level: self.ed.level,
                start,
                end,
                bulge,
                reference: self.wall_settings.reference,
                height: self.wall_settings.height,
                base_offset: self.wall_settings.base_offset,
                top: archisim_core::WallTop::Unconnected,
                allow_join: [true, true],
                through: [false, false],
                profile: None,
                section: None,
            };
            let (ext, int) = probe.face_offsets(wtype.thickness());
            // The curve (or line) of the wall cut into short straight
            // pieces, each drawn as convex quads per layer.
            let steps = probe
                .arc()
                .map_or(1, |arc| arc.segments(ext.max(int), 0.01).min(96));
            let at = |f: f64, off: f64| self.view.to_screen(rect, probe.point_at(f, off));
            let mut high = ext;
            for layer in &wtype.layers {
                let low = high - layer.thickness;
                let [r, g, bl] = model
                    .material(layer.material)
                    .map_or([200, 200, 200], |m| m.cut_color);
                let fill = Color32::from_rgba_unmultiplied(r, g, bl, 170);
                for i in 0..steps {
                    let (f0, f1) = (i as f64 / steps as f64, (i + 1) as f64 / steps as f64);
                    painter.add(Shape::convex_polygon(
                        vec![at(f0, high), at(f1, high), at(f1, low), at(f0, low)],
                        fill,
                        Stroke::NONE,
                    ));
                }
                high = low;
            }
            let face = |off: f64| -> Vec<Pos2> {
                (0..=steps)
                    .map(|i| at(i as f64 / steps as f64, off))
                    .collect()
            };
            let ink = Stroke::new(1.5, Color32::from_gray(30));
            painter.add(Shape::line(face(ext), ink));
            painter.add(Shape::line(face(int), ink));
            painter.line_segment([at(0.0, ext), at(0.0, int)], ink);
            painter.line_segment([at(1.0, ext), at(1.0, int)], ink);
            dashed_path(painter, &face(0.0), REF_LINE);
            // "ext." on the exterior side of façade walls, by the middle.
            if wtype.function == WallFunction::Exterior {
                let mid = probe.point_at(0.5, 0.0);
                let out_pt = probe.point_at(0.5, 1.0);
                let out = (self.view.to_screen(rect, out_pt) - self.view.to_screen(rect, mid))
                    .normalized();
                let label_pos = self.view.to_screen(rect, probe.point_at(0.5, ext)) + out * 14.0;
                painter.text(
                    label_pos,
                    Align2::CENTER_CENTER,
                    "ext.",
                    FontId::proportional(11.0),
                    Color32::from_gray(90),
                );
            }
        }

        // Sizes by the cursor.
        let typed = &self.wall_tool.typed;
        let w = pieces[0];
        let text = match (mode, w.arc()) {
            (WallMode::Rectangle, _) => {
                let (x, y) = (pieces[0].length(), pieces[1].length());
                if typed.is_empty() {
                    format!(
                        "{} × {}   S {}",
                        fmt_mm(x),
                        crate::units::fmt_len(y),
                        fmt_area(x * y)
                    )
                } else {
                    format!("{typed}▏ (ancho x fondo)")
                }
            }
            (WallMode::Circle, Some(arc)) if typed.is_empty() => {
                format!("R {}", crate::units::fmt_len(arc.radius))
            }
            (WallMode::Circle, _) => format!("R: {typed}▏"),
            (WallMode::Arc, Some(arc)) if self.wall_tool.arc_end().is_some() => {
                if typed.is_empty() {
                    format!(
                        "R {}   L {}",
                        crate::units::fmt_len(arc.radius),
                        crate::units::fmt_len(arc.length())
                    )
                } else {
                    format!("R: {typed}▏")
                }
            }
            (WallMode::Arc, None) if self.wall_tool.arc_end().is_some() => {
                if typed.is_empty() {
                    "Recto (punto alineado)".to_string()
                } else {
                    format!("R: {typed}▏")
                }
            }
            _ => {
                let angle = (w.end - w.start).y.atan2((w.end - w.start).x);
                if typed.is_empty() {
                    format!(
                        "L {}   {}",
                        crate::units::fmt_len(w.length()),
                        fmt_angle(angle)
                    )
                } else {
                    format!("L: {typed}▏   {}", fmt_angle(angle))
                }
            }
        };
        self.draw_label(painter, rect, c.point, text);
    }

    /// The slab outline being drawn: placed corners, the edge to the cursor
    /// and, dashed, the edge that will close it.
    fn draw_slab_preview(&self, painter: &egui::Painter, rect: Rect) {
        let (Tool::Slab, Some(c)) = (self.tool, self.cursor) else {
            return;
        };
        let corners = self.slab_tool.corners();
        let Some(&last) = corners.last() else {
            return;
        };
        if self.slab_tool.mode == SlabMode::Rectangle {
            if let Some(outline) = self.slab_tool.rectangle_to(c.point) {
                let screen = self.polygon(rect, &outline);
                painter.add(Shape::closed_line(screen, Stroke::new(1.5, ACCENT)));
                let (x, y) = (
                    outline[0].distance(outline[1]),
                    outline[1].distance(outline[2]),
                );
                let text = if self.slab_tool.typed.is_empty() {
                    format!(
                        "{} × {}   S {}",
                        fmt_mm(x),
                        crate::units::fmt_len(y),
                        fmt_area(x * y)
                    )
                } else {
                    format!("{}▏ (ancho x fondo)", self.slab_tool.typed)
                };
                self.draw_label(painter, rect, c.point, text);
            }
            return;
        }
        let next = self.slab_tool.typed_end(c.point).unwrap_or(c.point);
        let mut pts: Vec<Point2> = corners.to_vec();
        pts.push(next);
        let screen = self.polygon(rect, &pts);
        let ink = Stroke::new(1.5, ACCENT);
        painter.add(Shape::line(screen.clone(), ink));
        if pts.len() >= 3 {
            dashed(painter, screen[screen.len() - 1], screen[0], ACCENT);
        }
        for p in &screen[..screen.len() - 1] {
            painter.rect_filled(
                Rect::from_center_size(*p, Vec2::splat(6.0)),
                CornerRadius::ZERO,
                ACCENT,
            );
        }
        let len = last.distance(next);
        let angle = (next - last).y.atan2((next - last).x);
        let mut text = if self.slab_tool.typed.is_empty() {
            format!("L {}   {}", crate::units::fmt_len(len), fmt_angle(angle))
        } else {
            format!("L: {}▏   {}", self.slab_tool.typed, fmt_angle(angle))
        };
        if pts.len() >= 3 {
            text.push_str(&format!(
                "   S {}",
                fmt_area(archisim_core::signed_area(&pts).abs())
            ));
        }
        self.draw_label(painter, rect, c.point, text);
    }

    /// Where the door or window would go: its rough opening across the
    /// wall, the frame, and for doors the leaf and its swing.
    fn draw_opening_preview(&self, painter: &egui::Painter, rect: Rect) {
        if !matches!(self.tool, Tool::Door | Tool::Window) {
            return;
        }
        let (Some(pl), Some(c)) = (&self.placement, self.cursor) else {
            return;
        };
        let color = if pl.problem.is_some() {
            Color32::from_rgb(210, 40, 40)
        } else {
            ACCENT
        };
        // Every one a click would place (several, spread out).
        for g in pl.geometries() {
            let to = |t: f64, off: f64| self.view.to_screen(rect, g.point(t, off));
            let foot = self.polygon(rect, &g.footprint());
            painter.add(Shape::convex_polygon(
                foot,
                color.gamma_multiply(0.18),
                Stroke::new(1.5, color),
            ));
            // Frame faces.
            let stroke = Stroke::new(1.0, color);
            for off in [g.frame_exterior, g.frame_interior] {
                painter.line_segment([to(g.t0, off), to(g.t1, off)], stroke);
            }
            match g.kind {
                OpeningKind::Void => {}
                OpeningKind::Door(op) => {
                    use archisim_core::DoorOperation as D;
                    let face = g.swing_frame_face();
                    let out = g.swing_dir();
                    let mut leaves: Vec<(f64, f64)> = Vec::new(); // (hinge t, free t)
                    match op {
                        D::SingleSwing => {
                            if g.hinge_at_start() {
                                leaves.push((g.t0, g.t1));
                            } else {
                                leaves.push((g.t1, g.t0));
                            }
                        }
                        D::DoubleSwing => {
                            let mid = (g.t0 + g.t1) / 2.0;
                            leaves.push((g.t0, mid));
                            leaves.push((g.t1, mid));
                        }
                        D::Sliding | D::Folding | D::Pivot | D::Overhead | D::Rolling => {}
                    }
                    for (hinge, free) in leaves {
                        let r = (free - hinge).abs();
                        let h = g.point(hinge, face);
                        let along = g.u * (free - hinge).signum();
                        // Leaf open at 90°, and the arc its edge sweeps.
                        painter.line_segment(
                            [
                                self.view.to_screen(rect, h),
                                self.view.to_screen(rect, h + out * r),
                            ],
                            Stroke::new(2.0, color),
                        );
                        let arc: Vec<Pos2> = (0..=24)
                            .map(|i| {
                                let a = i as f64 / 24.0 * std::f64::consts::FRAC_PI_2;
                                self.view.to_screen(
                                    rect,
                                    h + along * (r * a.cos()) + out * (r * a.sin()),
                                )
                            })
                            .collect();
                        painter.add(Shape::line(arc, Stroke::new(1.0, color)));
                    }
                }
                OpeningKind::Window(_) => {
                    let mid = (g.frame_exterior + g.frame_interior) / 2.0;
                    painter.line_segment([to(g.t0, mid), to(g.t1, mid)], Stroke::new(2.0, color));
                }
            }
        }
        let g = &pl.geometry;
        let side = match g.opens_to {
            WallSide::Interior => "abre al interior",
            WallSide::Exterior => "abre al exterior",
        };
        let text = match &pl.problem {
            Some(p) => format!("No cabe: {p}"),
            None if !pl.more.is_empty() => format!(
                "{} repartidas · machón {}   {side}",
                pl.more.len() + 1,
                crate::units::fmt_len(pl.more[0].1.t0 - pl.geometry.t1)
            ),
            None => format!(
                "{} ◂ ▸ {}   {side}",
                crate::units::fmt_len(pl.before),
                crate::units::fmt_len(pl.after)
            ),
        };
        self.draw_label(painter, rect, c.point, text);
    }

    /// The point the line being drawn starts from: the last point of the
    /// wall chain, slab outline or dimension, or where a drag started.
    pub(super) fn track_anchor(&self) -> Option<Point2> {
        if let Some(d) = &self.drag {
            return Some(d.from);
        }
        if self.draw_method == super::methods_ui::DrawMethod::Spline {
            return self.spline_points.last().copied();
        }
        match self.tool {
            Tool::Wall => self.wall_tool.anchor(),
            Tool::Slab => self.slab_tool.anchor(),
            Tool::Beam => self.beam_tool.anchor,
            Tool::Grid | Tool::RefPlane | Tool::Footing => self.foundation_anchor(),
            Tool::Mass | Tool::Tape => self.concept_anchor(),
            Tool::Plot => self.plot_tool.anchor(),
            Tool::Pool => self.pool_tool.anchor(),
            Tool::Road => self.road_points.last().copied(),
            Tool::Planting => self.planting_points.last().copied(),
            Tool::Pipe | Tool::Duct => self.run_points.last().copied(),
            Tool::Section => self.section_tool.anchor,
            Tool::CurtainWall => self.curtain_anchor,
            Tool::Railing => self.railing_points.last().copied(),
            Tool::Zone => self.zone_tool.anchor(),
            Tool::Roof => self.roof_tool.anchor(),
            Tool::Stair => self.stair_tool.points.last().copied(),
            Tool::Dimension if !self.dim_tool.is_placing() => {
                self.dim_tool.points().last().copied()
            }
            Tool::Cad => self.cad.as_ref().and_then(|c| c.base()),
            _ => None,
        }
    }

    /// The points of what is being drawn (the chain of walls, the corners
    /// of a slab or room…), for the alignment guides.
    pub(super) fn drawing_points(&self) -> Vec<Point2> {
        match self.tool {
            Tool::Wall => self.wall_tool.chain(),
            Tool::Slab => self.slab_tool.corners().to_vec(),
            Tool::Zone => self.zone_tool.corners().to_vec(),
            Tool::Roof => self.roof_tool.corners().to_vec(),
            Tool::Stair => self.stair_tool.points.clone(),
            Tool::Railing => self.railing_points.clone(),
            Tool::Terrain => self.terrain_points.iter().map(|p| p.at).collect(),
            Tool::Dimension => self.dim_tool.points().to_vec(),
            Tool::Section => self.section_tool.anchor.into_iter().collect(),
            Tool::CurtainWall => self.curtain_anchor.into_iter().collect(),
            Tool::Beam => self.beam_tool.anchor.into_iter().collect(),
            Tool::Grid | Tool::RefPlane | Tool::Footing => {
                self.foundation_anchor().into_iter().collect()
            }
            Tool::Mass | Tool::Tape => self.concept_points(),
            Tool::Plot => self.plot_tool.corners().to_vec(),
            Tool::Pool => self.pool_tool.corners().to_vec(),
            Tool::Road => self.road_points.clone(),
            Tool::Planting => self.planting_points.clone(),
            Tool::Pipe | Tool::Duct => self.run_points.clone(),
            _ => Vec::new(),
        }
    }

    /// Alignment guides (after the snaps and the tracking line): points
    /// the cursor touched and points of what is being drawn lend their
    /// horizontal and vertical lines. Off with tracking, or with Shift.
    fn align_cursor(&mut self, shift: bool) {
        self.guides.clear();
        let Some(c) = self.cursor else {
            return;
        };
        // Not for the magic wand: it clicks inside, not on points.
        let draws = self.tool.draws_points()
            && !(self.tool == Tool::Slab && self.slab_settings.wand)
            && !(self.tool == Tool::Zone && self.zone_wand())
            && !(self.tool == Tool::Roof && self.roof_wand());
        if !(draws || self.drag.is_some()) {
            return;
        }
        // Remember the object points the cursor rests on.
        if matches!(
            c.kind,
            SnapKind::Endpoint
                | SnapKind::Corner
                | SnapKind::Midpoint
                | SnapKind::Origin
                | SnapKind::Centre
        ) && !self.acquired.iter().any(|p| p.approx_eq(c.point))
        {
            self.acquired.push(c.point);
            if self.acquired.len() > crate::snap::ALIGN_MEMORY {
                self.acquired.remove(0);
            }
        }
        if shift || !self.snap_filter.tracking {
            return;
        }
        let mut refs = self.drawing_points();
        // Touched points only while point snaps are on.
        if self.snap_filter.points {
            refs.extend(self.acquired.iter().copied());
        }
        let reach = self.view.to_metres(TRACK_REACH);
        let (s, guides) = crate::snap::align(self.track_anchor(), c, &refs, reach);
        self.cursor = Some(s);
        self.guides = guides;
    }

    /// The tracking line: when the line being drawn runs exactly
    /// horizontal, vertical or at 45°, a blue line across the view through
    /// its start says so (Revit's and ArchiCAD's tracking line).
    pub(super) fn draw_tracking(&self, painter: &egui::Painter, rect: Rect) {
        // Alignment guides: from the point they come from, past the cursor;
        // and while moving or stretching, those of its corners.
        let object_guides: &[(Point2, Point2)] = if self.drag.is_some() {
            &self.object_guides
        } else {
            &[]
        };
        for (from, to) in self.guides.iter().chain(object_guides) {
            let Some(dir) = (*to - *from).normalized() else {
                continue;
            };
            let past = *to + dir * self.view.to_metres(40.0);
            painter.extend(Shape::dashed_line(
                &[
                    self.view.to_screen(rect, *from),
                    self.view.to_screen(rect, past),
                ],
                Stroke::new(1.0, TRACK_LINE),
                4.0,
                3.0,
            ));
            painter.circle_stroke(
                self.view.to_screen(rect, *from),
                4.0,
                Stroke::new(1.0, TRACK_LINE),
            );
        }
        let (Some(a), Some(c)) = (self.track_anchor(), self.cursor) else {
            return;
        };
        if !is_tracking_line(a, c.point) {
            return;
        }
        let Some(dir) = (c.point - a).normalized() else {
            return;
        };
        // Long enough to cross the whole view in both directions.
        let span = self.view.to_metres(rect.width() + rect.height());
        let (p, q) = (
            self.view.to_screen(rect, a - dir * span),
            self.view.to_screen(rect, a + dir * span),
        );
        painter.extend(Shape::dashed_line(
            &[p, q],
            Stroke::new(1.0, TRACK_LINE),
            6.0,
            4.0,
        ));
    }

    pub(super) fn draw_cursor(&self, painter: &egui::Painter, rect: Rect) {
        let cad_points = self.tool == Tool::Cad
            && matches!(
                self.cad_want(),
                Some(crate::cad::Want::Point) | Some(crate::cad::Want::Value)
            );
        let points = cad_points
            || self.tool.draws_points()
                && !(self.tool == Tool::Slab && self.slab_settings.wand)
                && !(self.tool == Tool::Zone && self.zone_wand())
                && !(self.tool == Tool::Roof && self.roof_wand());
        let stepping =
            self.sketch.as_ref().and_then(|s| s.piece) == Some(super::sketch_ui::PieceMode::Step);
        let (true, Some(c)) = (points || stepping || self.drag.is_some(), self.cursor) else {
            return;
        };
        let p = self.view.to_screen(rect, c.point);
        let stroke = Stroke::new(1.5, Color32::from_rgb(0, 150, 60));
        match c.kind {
            SnapKind::Endpoint | SnapKind::Corner => {
                painter.rect_stroke(
                    Rect::from_center_size(p, Vec2::splat(11.0)),
                    CornerRadius::ZERO,
                    stroke,
                    StrokeKind::Middle,
                );
            }
            SnapKind::Midpoint => {
                let pts = vec![
                    p + Vec2::new(0.0, -7.0),
                    p + Vec2::new(6.5, 5.0),
                    p + Vec2::new(-6.5, 5.0),
                ];
                painter.add(Shape::closed_line(pts, stroke));
            }
            SnapKind::Centre => {
                painter.circle_stroke(p, 6.0, stroke);
                painter.circle_filled(p, 1.8, stroke.color);
            }
            SnapKind::Origin => {
                painter.circle_stroke(p, 10.0, Stroke::new(2.0, stroke.color));
                painter.rect_stroke(
                    Rect::from_center_size(p, Vec2::splat(13.0)),
                    CornerRadius::ZERO,
                    stroke,
                    StrokeKind::Middle,
                );
            }
            SnapKind::OnEdge => {
                painter.line_segment([p + Vec2::new(-5.0, -5.0), p + Vec2::new(5.0, 5.0)], stroke);
                painter.line_segment([p + Vec2::new(-5.0, 5.0), p + Vec2::new(5.0, -5.0)], stroke);
            }
            SnapKind::Aligned => {
                painter.circle_stroke(p, 5.0, Stroke::new(1.5, TRACK_LINE));
            }
            SnapKind::Quadrant => {
                let pts = vec![
                    p + Vec2::new(0.0, -7.0),
                    p + Vec2::new(7.0, 0.0),
                    p + Vec2::new(0.0, 7.0),
                    p + Vec2::new(-7.0, 0.0),
                ];
                painter.add(Shape::closed_line(pts, stroke));
            }
            SnapKind::Node => {
                painter.circle_stroke(p, 5.0, stroke);
                painter.line_segment([p + Vec2::new(-5.0, -5.0), p + Vec2::new(5.0, 5.0)], stroke);
                painter.line_segment([p + Vec2::new(-5.0, 5.0), p + Vec2::new(5.0, -5.0)], stroke);
            }
            SnapKind::Intersection => {
                let bold = Stroke::new(2.5, stroke.color);
                painter.line_segment([p + Vec2::new(-6.0, -6.0), p + Vec2::new(6.0, 6.0)], bold);
                painter.line_segment([p + Vec2::new(-6.0, 6.0), p + Vec2::new(6.0, -6.0)], bold);
            }
            SnapKind::Perpendicular => {
                painter.line_segment([p + Vec2::new(-7.0, 6.0), p + Vec2::new(7.0, 6.0)], stroke);
                painter.line_segment(
                    [p + Vec2::new(-7.0, 6.0), p + Vec2::new(-7.0, -7.0)],
                    stroke,
                );
                painter.line_segment([p + Vec2::new(-7.0, 0.0), p + Vec2::new(0.0, 0.0)], stroke);
                painter.line_segment([p + Vec2::new(0.0, 0.0), p + Vec2::new(0.0, 6.0)], stroke);
            }
            SnapKind::Tangent => {
                painter.circle_stroke(p + Vec2::new(0.0, 2.0), 5.0, stroke);
                painter.line_segment(
                    [p + Vec2::new(-7.0, -3.0), p + Vec2::new(7.0, -3.0)],
                    stroke,
                );
            }
            SnapKind::Constrained | SnapKind::Tracked | SnapKind::Free => {}
        }
        let ink = Stroke::new(1.0, Color32::from_gray(40));
        painter.line_segment([p - Vec2::new(12.0, 0.0), p + Vec2::new(12.0, 0.0)], ink);
        painter.line_segment([p - Vec2::new(0.0, 12.0), p + Vec2::new(0.0, 12.0)], ink);
        // What is about to be taken, by the cursor (over it, clear of the
        // sizes, which go under it).
        if let Some(text) = self.snap_caption(c) {
            let galley = painter.layout_no_wrap(text, FontId::proportional(11.5), stroke.color);
            let mut at = p + Vec2::new(14.0, -14.0 - galley.size().y);
            if at.x + galley.size().x + 6.0 > rect.right() {
                at.x = p.x - 14.0 - galley.size().x;
            }
            if at.y < rect.top() + 4.0 {
                at.y = p.y + 14.0;
            }
            let bg = Rect::from_min_size(at, galley.size()).expand2(Vec2::new(4.0, 2.0));
            painter.rect_filled(
                bg,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(255, 255, 255, 225),
            );
            painter.galley(at, galley, stroke.color);
        }
    }

    /// The first point of the chain of walls being drawn, if the cursor is
    /// back by it with at least two walls drawn: a click there closes it.
    pub(super) fn wall_closing_point(&self, raw: Point2, reach: f64) -> Option<Point2> {
        let chain = self.wall_tool.chain();
        let first = *chain.first()?;
        (self.tool == Tool::Wall
            && chain.len() >= 3
            && raw.distance(first) <= reach * crate::snap::HOLD)
            .then_some(first)
    }

    /// The words by the cursor for the point about to be taken: what it is
    /// and, drawing walls, what the wall will do there.
    pub(super) fn snap_caption(&self, c: Snap) -> Option<String> {
        let kind = c.kind;
        if !(kind.is_point() || kind == SnapKind::OnEdge) {
            return None;
        }
        if self.tool != Tool::Wall {
            return Some(kind.label().to_string());
        }
        let chain = self.wall_tool.chain();
        if chain.len() >= 3 && chain[0].approx_eq(c.point) {
            return Some("Cerrar".to_string());
        }
        let model = self.ed.model();
        let wall_end = model
            .walls_on_level(self.ed.level)
            .any(|w| w.start.approx_eq(c.point) || w.end.approx_eq(c.point));
        Some(match kind {
            SnapKind::Endpoint if wall_end => "Extremo · continúa el muro".to_string(),
            SnapKind::OnEdge | SnapKind::Midpoint => format!("{} · encuentro en T", kind.label()),
            _ => kind.label().to_string(),
        })
    }
}

/// The variant of a drag: Ctrl (copy, leave the corner…); for the size
/// handles of an object, Alt (grow on both sides) or Ctrl (a plant: its
/// height too).
fn drag_variant(ctx: &egui::Context, grip: Grip) -> bool {
    ctx.input(|i| {
        i.modifiers.command || (matches!(grip, Grip::ObjectSize { .. }) && i.modifiers.alt)
    })
}

fn grip_of(drag: &Option<DragState>) -> Grip {
    drag.as_ref().map_or(Grip::Body, |d| d.grip)
}

impl ArchiSimApp {
    /// What has handles in the plan: the selection, and the street under
    /// the cursor.
    pub(super) fn grip_elements(&self) -> BTreeSet<Element> {
        let mut s = self.ed.selection.clone();
        if let Some(r) = self.hover_road.filter(|_| self.tool == Tool::Arrow) {
            s.insert(Element::Road(r));
        }
        s
    }

    /// The handle at `at`: of the selection, or of the street under the
    /// cursor (not its body: that is not moved without selecting it).
    pub(super) fn grip_here(&self, at: Point2, reach: f64) -> Option<(Grip, Point2)> {
        let own = grip_at(&self.ed, &self.ed.selection, at, reach);
        if own.is_some_and(|(g, _)| g != Grip::Body) {
            return own;
        }
        let road = self
            .hover_road
            .or_else(|| self.street_under(at, reach))
            .filter(|_| self.tool == Tool::Arrow);
        if let Some(r) = road {
            let only: BTreeSet<Element> = [Element::Road(r)].into_iter().collect();
            if let Some(g) = grip_at(&self.ed, &only, at, reach).filter(|(g, _)| *g != Grip::Body) {
                return Some(g);
            }
        }
        own
    }

    /// The street under the cursor that is not selected (a street
    /// selected shows its handles anyway); the last one, while the cursor
    /// is on one of its handles past its edge.
    fn street_under(&self, at: Point2, reach: f64) -> Option<archisim_core::RoadId> {
        let model = self.ed.model();
        let free = |r: archisim_core::RoadId| !self.ed.selection.contains(&Element::Road(r));
        if let Some(Element::Road(r)) = crate::pick::pick(&self.ed, self.ed.level, at, reach) {
            return free(r).then_some(r);
        }
        let r = self.hover_road.filter(|r| free(*r))?;
        let only: BTreeSet<Element> = [Element::Road(r)].into_iter().collect();
        hotspots(model, &only)
            .iter()
            .any(|h| h.point.distance(at) <= reach * 1.5)
            .then_some(r)
    }
}
