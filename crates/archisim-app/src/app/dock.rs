//! The tool bar at the bottom of the drawing-centred interface
//! (`docs/INTERFAZ_DIBUJO.md`, ID2): Elegir and Modificar, the tools of the
//! discipline, and Pintar, Cota and Más; over them, when there is something
//! in hand, a tier with its options.
//!
//! The rules it keeps:
//! - The bar never jumps: choosing something adds the tier and lights the
//!   count over Modificar, but no tool moves or goes.
//! - Groups (Modificar, a tile with variants, Más) open a tray over the bar;
//!   Esc closes it before anything else.
//! - The last order taken from Modificar takes the group's place: a click
//!   runs it again, the small arrow (or the right button) opens the tray.
//! - The snaps are in the tier with any order that asks for points.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2,
};

use super::context_bar::{paint_mark, Act, OPTIONS_BAR_HEIGHT};
use super::glyphs::{self, Glyph};
use super::icons::Icon;
use super::ribbon::{self, Item};
use super::theme::Palette;
use super::toolbox::{Hue, Mark, Pick, Tile};
use super::widgets::strong_font;
use super::{ArchiSimApp, Tool, ViewMode};

/// What is open over the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tray {
    /// Every order of Modificar (and the fixed groups of the old ribbon).
    Modify,
    /// The variants of a tile, by its name.
    Group(&'static str),
    /// Línea, Relleno, Texto and Cota of the 2D drawing, and the search.
    More,
    /// The views to put on the sheet in hand (ID5).
    Views,
}

/// The state of the bar, kept between frames.
#[derive(Debug, Clone, Default)]
pub struct DockState {
    pub tray: Option<Tray>,
    /// Where the button that opened the tray is (its centre, x).
    pub tray_at: f32,
    /// The last order taken from Modificar: it takes the group's place.
    pub(super) last: Option<(String, Mark, Act)>,
    /// The history of Deshacer is open (in the top bar).
    pub history: bool,
    /// The press on Deshacer already opened the history (its click does
    /// not undo).
    pub held: bool,
    /// Measured in the last frame: the heights of the top bar and of this
    /// bar, to fit the drawing between them.
    pub top_h: f32,
    pub dock_h: f32,
    /// The width of the row of buttons in the last frame: the tier takes
    /// it, so the bar does not grow with what is in hand.
    pub row_w: f32,
    /// The width of the Modificar tray in the last frame.
    pub tray_w: f32,
    /// The panel of the rail that is open (Vistas, Recursos, Capas).
    pub rail_panel: Option<super::inspector::RailPanel>,
    /// Where the loose inspector is, for what it is about.
    pub inspector_at: Option<(u64, Pos2)>,
    /// The loose inspector was closed for this selection.
    pub inspector_closed: Option<u64>,
    /// Where Deshacer is, for its history.
    pub undo_rect: Option<Rect>,
    /// The panel Aspecto is open, with its top left corner here.
    pub aspect_at: Option<Pos2>,
    /// Where its button is (a click on it toggles; elsewhere closes).
    pub aspect_button: Option<Rect>,
}

/// Below this width of the window the bar shows only drawings.
pub const COMPACT_BELOW: f32 = 1400.0;

/// A button of the bar: its drawing and, unless compact, its name under
/// it. `caret`: a group (a small triangle in its corner); `badge`: a number
/// in blue.
#[allow(clippy::too_many_arguments)]
fn bar_button(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    mark: Mark,
    name: &str,
    on: bool,
    enabled: bool,
    hue: Hue,
    caret: bool,
    badge: Option<usize>,
    compact: bool,
) -> egui::Response {
    let p = Palette::current(ui.ctx());
    // As wide as its name needs, never narrower than the rest.
    let size = if compact {
        Vec2::new(40.0, 40.0)
    } else {
        let w = ui
            .painter()
            .layout_no_wrap(name.to_string(), FontId::proportional(10.5), p.muted)
            .size()
            .x;
        Vec2::new((w + 12.0).max(64.0), 52.0)
    };
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, ui.scope_id().with(("dock", id)), sense);
    let fill = if on {
        hue.soft
    } else if resp.hovered() && enabled {
        p.raised
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    let ink = if !enabled {
        p.faint
    } else if on {
        hue.ink
    } else {
        p.text
    };
    let icon_c = if compact {
        rect.center()
    } else {
        rect.center() - Vec2::new(0.0, 8.0)
    };
    paint_mark(
        ui.painter(),
        Rect::from_center_size(icon_c, Vec2::splat(20.0)),
        mark,
        ink,
    );
    if !compact {
        let label = ui.painter().layout(
            name.to_string(),
            FontId::proportional(10.5),
            if on { hue.ink } else { p.muted },
            size.x - 4.0,
        );
        let at = Pos2::new(
            rect.center().x - label.size().x.min(size.x - 4.0) / 2.0,
            rect.bottom() - 17.0,
        );
        ui.painter().with_clip_rect(rect).galley(at, label, p.muted);
    }
    if caret {
        let c = Pos2::new(rect.right() - 7.0, rect.top() + 7.0);
        ui.painter().add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(-3.0, 2.0),
                c + Vec2::new(3.0, 2.0),
                c + Vec2::new(0.0, -2.0),
            ],
            if on { hue.ink } else { p.muted },
            Stroke::NONE,
        ));
    }
    if let Some(n) = badge.filter(|n| *n > 0) {
        let c = Pos2::new(
            rect.right() - 8.0,
            if compact {
                rect.bottom() - 8.0
            } else {
                rect.bottom() - 24.0
            },
        );
        ui.painter().circle_filled(c, 8.0, p.accent);
        ui.painter().text(
            c,
            Align2::CENTER_CENTER,
            n.to_string(),
            strong_font(9.5),
            Color32::WHITE,
        );
    }
    resp
}

fn separator(ui: &mut Ui, compact: bool) {
    let p = Palette::current(ui.ctx());
    let (r, _) = ui.allocate_exact_size(
        Vec2::new(9.0, if compact { 30.0 } else { 38.0 }),
        Sense::hover(),
    );
    ui.painter()
        .vline(r.center().x, r.y_range(), Stroke::new(1.0, p.line));
}

impl ArchiSimApp {
    /// Whether the order or tool in hand asks for points: then the snaps
    /// are in the tier.
    pub(super) fn asks_for_points(&self) -> bool {
        let drawn = matches!(
            self.mode,
            ViewMode::Plan | ViewMode::Sheet(_) | ViewMode::Drafting(_) | ViewMode::Section
        );
        drawn && (self.tool != Tool::Arrow || self.sketch.is_some())
    }

    /// Whether the tier over the bar is shown: something in hand or
    /// chosen.
    pub(super) fn dock_has_tier(&self) -> bool {
        self.mode != ViewMode::Schedule
            && (self.tool != Tool::Arrow || !self.ed.selection.is_empty() || self.sketch.is_some())
    }

    /// How many orders of Modificar are for what is chosen (none chosen:
    /// no count).
    pub(super) fn valid_orders(&self) -> usize {
        if self.ed.selection.is_empty() {
            return 0;
        }
        self.ribbon_panels()
            .iter()
            .filter(|p| p.title == "Modificar")
            .flat_map(|p| p.items.iter())
            .filter(|it| it.enabled)
            .count()
    }

    /// The panels of the Modificar tray: the fixed groups of the ribbon,
    /// with the orders that pick their elements themselves enabled with
    /// nothing chosen (the order first, then the elements).
    pub(super) fn modify_tray_panels(&self) -> Vec<ribbon::Panel<Act>> {
        let empty = self.ed.selection.is_empty();
        let mut panels: Vec<_> = self
            .ribbon_panels()
            .into_iter()
            .filter(|p| !p.contextual)
            .collect();
        if empty {
            for panel in &mut panels {
                for it in &mut panel.items {
                    if let Act::Order(c) = it.act {
                        if !it.enabled {
                            it.enabled = true;
                            it.hint = order_first_hint(c, &it.hint);
                        }
                    }
                }
            }
        }
        panels
    }

    /// The row of the bar, always the same buttons in the same places.
    pub(super) fn dock_row_ui(&mut self, ui: &mut Ui, compact: bool) {
        let hue = self.discipline.hue(ui.visuals().dark_mode);
        let row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            self.dock_row(ui, hue, compact);
        });
        let w = row.response.rect.width();
        if (w - self.dock.row_w).abs() > 0.5 {
            self.dock.row_w = w;
            ui.ctx().request_repaint();
        }
    }

    /// The tier over the row, as wide as the row.
    pub(super) fn dock_tier_ui(&mut self, ui: &mut Ui) {
        let hue = self.discipline.hue(ui.visuals().dark_mode);
        let w = self.dock.row_w.max(560.0);
        ui.set_width(w);
        ui.spacing_mut().item_spacing = Vec2::new(1.0, 2.0);
        self.dock_tier(ui, hue);
    }

    /// The row: Elegir · Modificar | the discipline's tools | Pintar ·
    /// Cota · Más. Always the same buttons in the same places.
    fn dock_row(&mut self, ui: &mut Ui, hue: Hue, compact: bool) {
        let p = Palette::current(ui.ctx());
        let blue = Hue {
            main: p.accent,
            soft: p.accent_soft,
            ink: p.accent,
        };
        // Elegir.
        let arrow = self.tool == Tool::Arrow && self.sketch.is_none();
        let r = bar_button(
            ui,
            "arrow",
            Mark::Icon(Icon::Arrow),
            "Elegir",
            arrow,
            true,
            blue,
            false,
            None,
            compact,
        );
        super::missions_ui::mark(ui.ctx(), "dock:Elegir", r.rect);
        if r.on_hover_text("Elegir (Esc): seleccionar, mover, copiar y estirar")
            .clicked()
        {
            self.dock.tray = None;
            self.set_tool(Tool::Arrow);
        }
        // Modificar, or the last order taken from it.
        let running = self.running();
        let (mark, name, act) = match &self.dock.last {
            Some((n, m, a)) => (*m, n.clone(), Some(*a)),
            None => (Mark::Icon(Icon::Move), "Modificar".to_string(), None),
        };
        let on = self.dock.tray == Some(Tray::Modify)
            || matches!(act, Some(Act::Order(c)) if running == Some(c));
        let badge = self.valid_orders();
        let r = bar_button(
            ui,
            "modify",
            mark,
            &name,
            on,
            true,
            blue,
            true,
            Some(badge),
            compact,
        );
        super::missions_ui::mark(ui.ctx(), "dock:Modificar", r.rect);
        let on_caret = r
            .interact_pointer_pos()
            .is_some_and(|pos| pos.x > r.rect.right() - 16.0 && pos.y < r.rect.top() + 16.0);
        let hint = match &self.dock.last {
            Some((n, _, _)) => format!(
                "{n}: clic para volver a usarla (o Intro). La flecha, o el botón derecho: todas las órdenes de Modificar"
            ),
            None => "Modificar: mover, copiar, girar, reflejar, recortar, alargar, esquina… Elige la orden y luego los elementos, o al revés".into(),
        };
        let r = r.on_hover_text(hint);
        if r.clicked() {
            match act {
                Some(a) if !on_caret => {
                    self.dock.tray = None;
                    self.ribbon_act(a);
                }
                _ => self.toggle_tray(Tray::Modify, r.rect.center().x),
            }
        } else if r.secondary_clicked() {
            self.toggle_tray(Tray::Modify, r.rect.center().x);
        }
        separator(ui, compact);
        // On a sheet, first the views to put on it.
        if matches!(self.mode, ViewMode::Sheet(_)) {
            let r = bar_button(
                ui,
                "views",
                Mark::Icon(Icon::Plan),
                "Vista",
                self.dock.tray == Some(Tray::Views),
                true,
                hue,
                true,
                None,
                compact,
            );
            super::missions_ui::mark(ui.ctx(), "dock:Vista", r.rect);
            let at = r.rect.center().x;
            if r.on_hover_text("Colocar en el plano una planta, sección, alzado, vista guardada, vista de dibujo o la vista 3D, a su escala")
                .clicked()
            {
                self.toggle_tray(Tray::Views, at);
            }
            separator(ui, compact);
        }
        // The tools of the discipline.
        for t in self.discipline.tiles() {
            self.dock_tile(ui, t, hue, compact);
        }
        separator(ui, compact);
        // Pintar · Cota · Más.
        let paint = self.tool == Tool::Paint && !self.divide_face_pick;
        let r = bar_button(
            ui,
            "paint",
            Mark::Glyph(Glyph::Paint),
            "Pintar",
            paint,
            true,
            hue,
            false,
            None,
            compact,
        );
        if r.on_hover_text("Pintar (PT): un material en la cara que pinches")
            .clicked()
        {
            self.dock.tray = None;
            self.ribbon_act(Act::Paint);
        }
        let dim = self.picked(Pick::Tool(Tool::Dimension));
        let r = bar_button(
            ui,
            "dim",
            Mark::Icon(Icon::Dimension),
            "Cota",
            dim == Some(true),
            dim.is_some(),
            hue,
            false,
            None,
            compact,
        );
        if r.on_hover_text("Cota (DI): cotas lineales, alineadas y en cadena")
            .clicked()
        {
            self.dock.tray = None;
            self.pick(Pick::Tool(Tool::Dimension));
        }
        let r = bar_button(
            ui,
            "more",
            Mark::Icon(Icon::Plus),
            "Más",
            self.dock.tray == Some(Tray::More),
            true,
            hue,
            true,
            None,
            compact,
        );
        let at = r.rect.center().x;
        if r.on_hover_text(
            "Más: línea, relleno, texto y cotas del dibujo 2D, y buscar cualquier orden (Ctrl K)",
        )
        .clicked()
        {
            self.toggle_tray(Tray::More, at);
        }
    }

    fn toggle_tray(&mut self, tray: Tray, at: f32) {
        if self.dock.tray == Some(tray) {
            self.dock.tray = None;
        } else {
            self.dock.tray = Some(tray);
            self.dock.tray_at = at;
        }
    }

    /// A tile of the discipline as a button of the bar; with variants it
    /// opens its tray.
    fn dock_tile(&mut self, ui: &mut Ui, t: &'static Tile, hue: Hue, compact: bool) {
        let active = self.tile_picked(t);
        let group = !t.variants.is_empty();
        let open = self.dock.tray == Some(Tray::Group(t.name));
        // The variant in use gives the drawing.
        let shown = t
            .variants
            .iter()
            .find(|v| self.picked(v.pick) == Some(true))
            .map_or(t.glyph, |v| v.glyph);
        let r = bar_button(
            ui,
            ("tile", t.name),
            Mark::Glyph(shown),
            t.name,
            active == Some(true) || open,
            active.is_some(),
            hue,
            group,
            None,
            compact,
        );
        super::missions_ui::mark(ui.ctx(), format!("tile:{}", t.name), r.rect);
        let hint = match t.pick {
            Pick::Later(what) => format!("{} — {} (llegará con {what})", t.name, t.hint),
            _ if group => format!(
                "{} — {}. Variantes: {}",
                t.name,
                t.hint,
                t.variants
                    .iter()
                    .map(|v| v.name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            _ if t.key.is_empty() => format!("{} — {}", t.name, t.hint),
            _ => format!("{} ({}) — {}", t.name, t.key, t.hint),
        };
        let at = r.rect.center().x;
        if r.on_hover_text(hint).clicked() {
            if group {
                if active != Some(true) {
                    self.pick(t.pick);
                }
                self.toggle_tray(Tray::Group(t.name), at);
            } else {
                self.dock.tray = None;
                self.pick(t.pick);
            }
        }
    }

    /// Over the bar, with something in hand: the buttons of what is in
    /// hand (its ways of drawing, its own orders), the snaps when it asks
    /// for points, and its options.
    fn dock_tier(&mut self, ui: &mut Ui, hue: Hue) {
        let p = Palette::current(ui.ctx());
        let panels: Vec<_> = self
            .ribbon_panels()
            .into_iter()
            .filter(|p| p.contextual)
            .collect();
        let points = self.asks_for_points();
        if !panels.is_empty() || points {
            let mut chosen = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);
                for (i, panel) in panels.iter().enumerate() {
                    if i > 0 {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 22.0), Sense::hover());
                        ui.painter()
                            .vline(r.center().x, r.y_range(), Stroke::new(1.0, p.line));
                    }
                    ui.label(egui::RichText::new(&panel.title).size(10.5).color(p.muted));
                    for it in &panel.items {
                        if tier_chip(ui, it, hue).clicked() {
                            chosen = Some(it.act);
                        }
                    }
                }
                if points {
                    if !panels.is_empty() {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(9.0, 22.0), Sense::hover());
                        ui.painter()
                            .vline(r.center().x, r.y_range(), Stroke::new(1.0, p.line));
                    }
                    ui.label(egui::RichText::new("Forzados").size(10.5).color(p.muted));
                    if self.mode == ViewMode::Plan {
                        self.guide_segment(ui);
                    }
                    self.snap_toggles(ui);
                }
            });
            if let Some(a) = chosen {
                self.dock.tray = None;
                self.ribbon_act(a);
            }
        }
        let w = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(w, OPTIONS_BAR_HEIGHT),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_size(Vec2::new(w, OPTIONS_BAR_HEIGHT));
                crate::profile::time("barra de opciones", || self.options_bar(ui));
            },
        );
    }

    /// The tray over the bar, when one is open. `bar`: where the bar is.
    pub(super) fn dock_tray(&mut self, ctx: &egui::Context, bar: Rect) {
        let Some(tray) = self.dock.tray else {
            return;
        };
        let p = Palette::current(ctx);
        let hue = self.discipline.hue(ctx.global_style().visuals.dark_mode);
        let screen = ctx.content_rect();
        let width = match tray {
            Tray::Modify => self.dock.tray_w.max(300.0),
            Tray::Group(_) => 240.0,
            Tray::More => 560.0,
            Tray::Views => 300.0,
        };
        let lo = screen.left() + 10.0;
        let left =
            (self.dock.tray_at - width / 2.0).clamp(lo, (screen.right() - width - 10.0).max(lo));
        let mut picked_act: Option<(Act, Option<(String, Mark)>)> = None;
        let mut picked: Option<Pick> = None;
        let mut placed: Option<(super::sheet_drop::Drop, String)> = None;
        let area = egui::Area::new(Id::unique("dock-tray"))
            .order(egui::Order::Foreground)
            .pivot(Align2::LEFT_BOTTOM)
            .fixed_pos(Pos2::new(left, bar.top() - 8.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(8))
                    .shadow(egui::Shadow {
                        offset: [0, 6],
                        blur: 22,
                        spread: 0,
                        color: Color32::from_black_alpha(34),
                    })
                    .show(ui, |ui| {
                        if tray != Tray::Modify {
                            ui.set_width(width - 16.0);
                        }
                        match tray {
                            Tray::Modify => {
                                let panels = self.modify_tray_panels();
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    for (i, panel) in panels.iter().enumerate() {
                                        if i > 0 {
                                            let (r, _) = ui.allocate_exact_size(
                                                Vec2::new(1.0, 6.0 * 26.0 + 18.0),
                                                Sense::hover(),
                                            );
                                            ui.painter().vline(
                                                r.center().x,
                                                r.y_range(),
                                                Stroke::new(1.0, p.line),
                                            );
                                        }
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(&panel.title)
                                                    .size(10.5)
                                                    .color(p.muted),
                                            );
                                            ui.horizontal_top(|ui| {
                                                ui.spacing_mut().item_spacing.x = 2.0;
                                                for column in panel.items.chunks(6) {
                                                    ui.vertical(|ui| {
                                                        ui.spacing_mut().item_spacing.y = 2.0;
                                                        for it in column {
                                                            if tray_row(ui, it, hue).clicked() {
                                                                let keep = (panel.title == "Modificar")
                                                                    .then(|| (it.name.clone(), it.mark));
                                                                picked_act = Some((it.act, keep));
                                                            }
                                                        }
                                                    });
                                                }
                                            });
                                        });
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(
                                        "La orden primero o los elementos primero: las dos valen. Intro repite la última; Esc termina.",
                                    )
                                    .size(10.5)
                                    .color(p.muted),
                                );
                            }
                            Tray::Group(name) => {
                                let tile = self
                                    .discipline
                                    .tiles()
                                    .iter()
                                    .find(|t| t.name == name);
                                if let Some(t) = tile {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    for v in t.variants {
                                        let on = self.picked(v.pick) == Some(true);
                                        if variant_row(ui, v, on, hue).clicked() {
                                            picked = Some(v.pick);
                                        }
                                    }
                                }
                            }
                            Tray::Views => {
                                if let Some(d) = self.views_tray(ui) {
                                    placed = Some(d);
                                }
                            }
                            Tray::More => {
                                ui.label(
                                    egui::RichText::new("Dibujo 2D y anotación")
                                        .size(10.5)
                                        .color(p.muted),
                                );
                                ui.horizontal(|ui| self.drawing_segments(ui));
                                ui.add_space(6.0);
                                if ui
                                    .button("Buscar cualquier orden…   Ctrl K")
                                    .clicked()
                                {
                                    self.dock.tray = None;
                                    self.open_command_search();
                                }
                            }
                        }
                    });
            });
        if tray == Tray::Modify {
            let w = area.response.rect.width();
            if (w - self.dock.tray_w).abs() > 0.5 {
                self.dock.tray_w = w;
                ctx.request_repaint();
            }
        }
        if let Some((a, keep)) = picked_act {
            if let Some((n, m)) = keep {
                self.dock.last = Some((n, m, a));
            }
            self.dock.tray = None;
            self.ribbon_act(a);
        } else if let Some(pk) = picked {
            self.dock.tray = None;
            self.pick(pk);
        } else if let Some((what, label)) = placed {
            self.dock.tray = None;
            self.place_on_sheet_centre(what, &label);
        } else if area.response.clicked_elsewhere()
            && ctx.input(|i| i.pointer.any_click())
            && !ctx
                .pointer_interact_pos()
                .is_some_and(|pos| bar.contains(pos))
        {
            self.dock.tray = None;
        }
    }
}

impl ArchiSimApp {
    /// The views that can go on a sheet, by group; a click places one.
    fn views_tray(&mut self, ui: &mut Ui) -> Option<(super::sheet_drop::Drop, String)> {
        use super::sheet_drop::Drop;
        let p = Palette::current(ui.ctx());
        let model = self.ed.model();
        let mut groups: Vec<(&str, Vec<(Drop, String)>)> = Vec::new();
        let mut levels: Vec<_> = model
            .levels()
            .iter()
            .map(|l| (l.elevation, l.id, l.name.clone()))
            .collect();
        levels.sort_by(|a, b| b.0.total_cmp(&a.0));
        groups.push((
            "Plantas",
            levels
                .into_iter()
                .map(|(_, id, n)| (Drop::Level(id), n))
                .collect(),
        ));
        let saved: Vec<_> = model
            .plan_views()
            .map(|v| (Drop::View(v.id), v.name.clone()))
            .collect();
        if !saved.is_empty() {
            groups.push(("Vistas guardadas", saved));
        }
        let sections: Vec<_> = model
            .sections()
            .map(|s| (Drop::Section(s.id), s.title()))
            .collect();
        if !sections.is_empty() {
            groups.push(("Secciones y alzados", sections));
        }
        let drafts: Vec<_> = model
            .draft_views()
            .iter()
            .map(|d| (Drop::Drafting(d.id), d.name.clone()))
            .collect();
        if !drafts.is_empty() {
            groups.push(("Vistas de dibujo", drafts));
        }
        groups.push((
            "3D",
            vec![(Drop::ThreeD, "Vista 3D (axonometría)".to_string())],
        ));
        let mut chosen = None;
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            for (title, items) in &groups {
                ui.label(egui::RichText::new(*title).size(10.5).color(p.muted));
                for (what, name) in items {
                    let r = ui.add(
                        egui::Button::new(egui::RichText::new(name).size(12.5))
                            .fill(Color32::TRANSPARENT)
                            .min_size(Vec2::new(270.0, 26.0)),
                    );
                    if r.on_hover_text("Clic: se coloca en el centro del plano a su escala; luego arrástrala. También puedes arrastrarla desde Vistas").clicked() {
                        chosen = Some((*what, name.clone()));
                    }
                }
                ui.add_space(4.0);
            }
        });
        chosen
    }

    /// Places a view in the middle of the sheet in hand.
    pub(super) fn place_on_sheet_centre(&mut self, what: super::sheet_drop::Drop, label: &str) {
        let ViewMode::Sheet(id) = self.mode else {
            return;
        };
        let Some(sheet) = self.ed.model().sheet(id).cloned() else {
            return;
        };
        let mm = 0.001;
        let centre = archisim_core::Point2::new(
            (sheet.width - archisim_plan::sheet::TITLE_W / 2.0) * mm / 2.0 + 0.01,
            sheet.height * mm / 2.0 + 0.02,
        );
        self.place_dropped(what, label, centre);
    }
}

/// The hint of an order taken with nothing chosen: its key, and that the
/// elements are picked after it.
fn order_first_hint(_command: &str, hint: &str) -> String {
    let key = hint.split(')').next().unwrap_or("").trim_start_matches('(');
    if key.is_empty() || key.len() > 8 {
        "Pincha después los elementos e Intro".into()
    } else {
        format!("({key}) Pincha después los elementos e Intro")
    }
}

/// A button of the tier: drawing and name, soft.
fn tier_chip(ui: &mut Ui, it: &Item<Act>, hue: Hue) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let font = FontId::proportional(12.0);
    let named = it.size != ribbon::Size::Small;
    let tw = if named {
        ui.painter()
            .layout_no_wrap(it.name.clone(), font.clone(), p.text)
            .size()
            .x
            + 6.0
    } else {
        0.0
    };
    let size = Vec2::new(28.0 + tw, 26.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let sense = if it.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, ui.scope_id().with(("tier", &it.name)), sense);
    let fill = if it.on {
        hue.soft
    } else if resp.hovered() && it.enabled {
        p.raised
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        fill,
        Stroke::new(1.0, if it.on { hue.main } else { p.line }),
        egui::StrokeKind::Inside,
    );
    let ink = if !it.enabled {
        p.faint
    } else if it.on {
        hue.ink
    } else {
        it.tint.unwrap_or(p.text)
    };
    paint_mark(
        ui.painter(),
        Rect::from_center_size(rect.left_center() + Vec2::new(14.0, 0.0), Vec2::splat(16.0)),
        it.mark,
        ink,
    );
    if named {
        ui.painter().text(
            rect.left_center() + Vec2::new(27.0, 0.0),
            Align2::LEFT_CENTER,
            &it.name,
            font,
            if it.enabled { p.text } else { p.faint },
        );
    }
    if let Some(m) = &it.mission {
        super::missions_ui::mark(ui.ctx(), m.clone(), rect);
    }
    let hint = if it.hint.is_empty() {
        it.name.clone()
    } else {
        format!("{} — {}", it.name, it.hint)
    };
    resp.on_hover_text(hint)
}

/// An order in the Modificar tray: drawing and name.
fn tray_row(ui: &mut Ui, it: &Item<Act>, hue: Hue) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let font = FontId::proportional(12.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(140.0, 24.0), Sense::hover());
    let sense = if it.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(r, ui.scope_id().with(("tray", &it.name)), sense);
    let fill = if it.on {
        hue.soft
    } else if resp.hovered() && it.enabled {
        p.raised
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, CornerRadius::same(6), fill);
    let ink = if !it.enabled {
        p.faint
    } else {
        it.tint.unwrap_or(p.text)
    };
    paint_mark(
        ui.painter(),
        Rect::from_center_size(r.left_center() + Vec2::new(13.0, 0.0), Vec2::splat(16.0)),
        it.mark,
        ink,
    );
    ui.painter().with_clip_rect(r).text(
        r.left_center() + Vec2::new(27.0, 0.0),
        Align2::LEFT_CENTER,
        &it.name,
        font,
        if it.enabled { p.text } else { p.faint },
    );
    if let Some(m) = &it.mission {
        super::missions_ui::mark(ui.ctx(), m.clone(), r);
    }
    let hint = if it.hint.is_empty() {
        it.name.clone()
    } else {
        it.hint.clone()
    };
    resp.on_hover_text(hint)
}

/// A variant of a group in its tray: drawing, name and key.
fn variant_row(ui: &mut Ui, v: &Tile, on: bool, hue: Hue) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let fill = if on {
        hue.soft
    } else if resp.hovered() {
        p.raised
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, CornerRadius::same(7), fill);
    glyphs::paint(
        ui.painter(),
        Rect::from_center_size(Pos2::new(r.left() + 16.0, r.center().y), Vec2::splat(18.0)),
        v.glyph,
        hue.ink,
    );
    ui.painter().text(
        Pos2::new(r.left() + 32.0, r.center().y),
        Align2::LEFT_CENTER,
        v.name,
        if on {
            strong_font(12.0)
        } else {
            FontId::proportional(12.0)
        },
        if on { hue.ink } else { p.text },
    );
    if !v.key.is_empty() {
        ui.painter().text(
            Pos2::new(r.right() - 8.0, r.center().y),
            Align2::RIGHT_CENTER,
            v.key,
            FontId::monospace(10.5),
            p.muted,
        );
    }
    resp.on_hover_text(v.hint)
}
