//! Two views side by side in the drawing-centred interface
//! (`docs/INTERFAZ_DIBUJO.md`, ID5): a plan and a section, two plans, two
//! sections. The view being worked in is the active tab, as always; the
//! other is another tab shown beside it, alive (it is drawn again when the
//! model changes) and with its own pan and zoom. A click in it makes it the
//! one being worked in, and the first one goes beside.

use archisim_core::Point2;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2,
};

use super::picture::Picture;
use super::section_ui::SectionCache;
use super::tabs::TabKind;
use super::theme::Palette;
use super::{ArchiSimApp, ViewMode};
use crate::plan_image::PlanKey;

/// The view beside the one being worked in.
pub struct Split {
    /// Its tab.
    pub tab: usize,
    /// How much of the room the view being worked in takes (0–1).
    pub share: f32,
    /// The view being worked in is on the left.
    pub active_left: bool,
    /// Its pictures, kept while it is beside (the plan's or the section's).
    plan: Picture<PlanKey>,
    section: Option<SectionCache>,
}

/// The narrowest a side gets.
const MIN_SIDE: f32 = 220.0;
/// The bar that parts them.
const DIVIDER: f32 = 8.0;

/// Whether a tab can be shown beside: plans, sections and elevations.
pub(super) fn can_go_beside(kind: TabKind) -> bool {
    matches!(kind, TabKind::Plan(_) | TabKind::Section(_))
}

impl ArchiSimApp {
    /// Shows tab `i` beside the view being worked in (or the view of `kind`,
    /// opening its tab if it has none).
    pub(super) fn open_beside(&mut self, kind: TabKind) {
        if !can_go_beside(kind) {
            self.complain("Al lado solo se abren plantas, secciones y alzados.");
            return;
        }
        let active = self.tabs.get(self.active_tab).map(|t| t.kind);
        if !active.is_some_and(can_go_beside) {
            // From a sheet or the 3D: the plan in use goes to work in.
            let back = self.last_plan_tab.min(self.tabs.len().saturating_sub(1));
            self.activate_tab(back);
        }
        let i = match self
            .tabs
            .iter()
            .position(|t| t.kind == kind && t.saved.is_none())
        {
            Some(i) => i,
            None => {
                let i = self.active_tab;
                self.open_view(kind);
                let new = self.active_tab;
                self.activate_tab(i);
                new
            }
        };
        if i == self.active_tab {
            self.complain("Esa vista ya es la que tienes delante.");
            return;
        }
        self.split = Some(Split {
            tab: i,
            share: 0.5,
            active_left: true,
            plan: Picture::new("plan al lado"),
            section: None,
        });
        self.fit_requested = true;
    }

    /// Closes the view beside.
    pub(super) fn close_beside(&mut self) {
        self.split = None;
        self.fit_requested = true;
    }

    /// Keeps the split sound: its tab still there, not the active one, a
    /// view that can go beside, and the active one too.
    fn check_split(&mut self) {
        let Some(s) = &self.split else {
            return;
        };
        let ok = s.tab < self.tabs.len()
            && s.tab != self.active_tab
            && can_go_beside(self.tabs[s.tab].kind)
            && self
                .tabs
                .get(self.active_tab)
                .is_some_and(|t| can_go_beside(t.kind));
        if !ok {
            self.split = None;
        }
    }

    /// The two rooms of a split `room`: the active view's and the other's,
    /// and the divider between them. `None` without a split.
    pub(super) fn split_rooms(&mut self, room: Rect) -> Option<(Rect, Rect, Rect)> {
        self.check_split();
        let s = self.split.as_ref()?;
        let w = room.width();
        if w < 2.0 * MIN_SIDE + DIVIDER {
            return None;
        }
        let first = (w * s.share).clamp(MIN_SIDE, w - MIN_SIDE - DIVIDER);
        let left = Rect::from_min_max(room.min, Pos2::new(room.left() + first, room.bottom()));
        let divider = Rect::from_min_max(
            Pos2::new(left.right(), room.top()),
            Pos2::new(left.right() + DIVIDER, room.bottom()),
        );
        let right = Rect::from_min_max(Pos2::new(divider.right(), room.top()), room.max);
        Some(if s.active_left {
            (left, right, divider)
        } else {
            (right, left, divider)
        })
    }

    /// The divider: dragged, it moves; it carries the buttons to swap the
    /// sides and close the one beside.
    pub(super) fn split_divider(&mut self, ui: &mut Ui, room: Rect, divider: Rect) {
        let p = Palette::current(ui.ctx());
        let resp = ui.interact(divider, Id::unique("split-divider"), Sense::drag());
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        ui.painter()
            .rect_filled(divider, CornerRadius::ZERO, p.ground);
        ui.painter().vline(
            divider.center().x,
            divider.y_range(),
            Stroke::new(1.0, if resp.hovered() { p.accent } else { p.line }),
        );
        if let (Some(pos), true) = (resp.interact_pointer_pos(), resp.dragged()) {
            if let Some(s) = &mut self.split {
                let share = ((pos.x - room.left()) / room.width()).clamp(0.1, 0.9);
                s.share = if s.active_left { share } else { 1.0 - share };
            }
        }
    }

    /// The view beside, drawn in `rect`: its picture, its own pan and zoom,
    /// and a click to work in it.
    pub(super) fn beside_view(&mut self, ui: &mut Ui, rect: Rect) {
        let Some(i) = self.split.as_ref().map(|s| s.tab) else {
            return;
        };
        let ctx = ui.ctx().clone();
        let p = Palette::current(&ctx);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        let resp = ui.interact(rect, Id::unique("split-beside"), Sense::click_and_drag());
        let tab = self.tabs[i].clone();
        // Its state in place of the active view's, only to draw it.
        let kept = (
            self.active_tab,
            self.view,
            self.plan_scale,
            self.cut_plane,
            self.view_style.clone(),
            self.ed.level,
            self.mode,
            self.loupe_source,
        );
        self.active_tab = i;
        self.view = tab.view;
        self.plan_scale = tab.scale;
        self.cut_plane = tab.cut_plane;
        self.view_style = tab.style.clone();
        self.mode = match tab.kind {
            TabKind::Section(_) => ViewMode::Section,
            _ => ViewMode::Plan,
        };
        // Pan with any button, zoom with the wheel, as in any view.
        if resp.dragged() {
            self.view.pan(resp.drag_delta());
        }
        if resp.hovered() {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.0 {
                if let Some(pos) = resp.hover_pos() {
                    self.view.zoom_at(rect, pos, (scroll as f64 * 0.003).exp());
                }
            }
        }
        let mut fitted = tab.fitted;
        // Framed in what the pieces leave free of it.
        let area = self.fit_area(rect);
        match tab.kind {
            TabKind::Plan(level) => {
                self.ed.level = level;
                if !fitted {
                    match self.ed.level_bounds() {
                        Some((lo, hi)) => self.view.fit(area, lo, hi, 30.0),
                        None => self.view.fit(
                            area,
                            Point2::new(-2.0, -2.0),
                            Point2::new(18.0, 12.0),
                            20.0,
                        ),
                    }
                    self.view.shift_to(rect, area);
                    fitted = true;
                }
                if let Some(s) = &mut self.split {
                    std::mem::swap(&mut self.plan, &mut s.plan);
                }
                self.draw_plan(&ctx, &painter, rect);
                if let Some(s) = &mut self.split {
                    std::mem::swap(&mut self.plan, &mut s.plan);
                }
            }
            TabKind::Section(id) => {
                if let Some(s) = &mut self.split {
                    std::mem::swap(&mut self.section_cache, &mut s.section);
                }
                self.refresh_section(&ctx, id);
                if let Some(d) = self.section_bounds().filter(|_| !fitted) {
                    let k = self.plan_scale / 1000.0;
                    self.view
                        .fit(area, d.0, Point2::new(d.1.x + 1.0 + 30.0 * k, d.1.y), 30.0);
                    self.view.shift_to(rect, area);
                    fitted = true;
                }
                self.draw_section(&ctx, &painter, rect);
                if let Some(s) = &mut self.split {
                    std::mem::swap(&mut self.section_cache, &mut s.section);
                }
            }
            _ => {}
        }
        // Its state back to its tab, the active view's back in place.
        if let Some(t) = self.tabs.get_mut(i) {
            t.view = self.view;
            t.fitted = fitted;
        }
        (
            self.active_tab,
            self.view,
            self.plan_scale,
            self.cut_plane,
            self.view_style,
            self.ed.level,
            self.mode,
            self.loupe_source,
        ) = kept;
        // Its name, and how to work in it.
        let name = self.tab_title(self.tabs[i].kind);
        let label = format!("{name}  ·  clic para trabajar aquí");
        let galley = painter.layout_no_wrap(label, FontId::proportional(11.5), p.muted);
        let tag = Rect::from_min_size(
            area.left_top() + Vec2::new(10.0, 4.0),
            galley.size() + Vec2::new(16.0, 8.0),
        );
        painter.rect(
            tag,
            CornerRadius::same(7),
            p.panel,
            Stroke::new(1.0, p.line),
            egui::StrokeKind::Inside,
        );
        painter.galley(tag.min + Vec2::new(8.0, 4.0), galley, p.muted);
        super::missions_ui::mark(&ctx, "split:beside", rect);
        let close = Rect::from_center_size(
            Pos2::new(area.right() - 22.0, area.top() + 16.0),
            Vec2::splat(24.0),
        );
        let close_resp = ui.interact(close, Id::unique("split-close"), Sense::click());
        painter.rect_filled(
            close,
            CornerRadius::same(7),
            if close_resp.hovered() {
                p.raised
            } else {
                p.panel
            },
        );
        painter.text(
            close.center(),
            Align2::CENTER_CENTER,
            "×",
            FontId::proportional(16.0),
            p.text,
        );
        if close_resp
            .on_hover_text("Cerrar la vista de al lado")
            .clicked()
        {
            self.close_beside();
            return;
        }
        if resp.clicked() {
            self.work_beside();
        }
    }

    /// The view beside becomes the one worked in, and the other goes
    /// beside, each with its pictures.
    pub(super) fn work_beside(&mut self) {
        let Some(mut s) = self.split.take() else {
            return;
        };
        let was = self.active_tab;
        // The pictures go with their views: the active view's are the
        // app's, the one beside keeps its own in the split.
        std::mem::swap(&mut self.section_cache, &mut s.section);
        std::mem::swap(&mut self.plan, &mut s.plan);
        let target = s.tab;
        self.activate_tab(target);
        s.tab = was;
        s.active_left = !s.active_left;
        s.share = 1.0 - s.share;
        self.split = Some(s);
    }

    /// The lowest and highest point of the section being drawn, once it is.
    fn section_bounds(&self) -> Option<(Point2, Point2)> {
        self.section_cache.as_ref().map(|c| c.bounds())
    }
}
