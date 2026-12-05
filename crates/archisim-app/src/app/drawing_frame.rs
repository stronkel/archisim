//! The drawing-centred interface (`docs/INTERFAZ_DIBUJO.md`, ID1 and ID2):
//! the drawing over the whole window and three pieces around it — a thin
//! bar at the top (the project, Deshacer, the level, the scale, Aspecto,
//! the views open, the search, the mode and Entregar), the rail of the
//! disciplines on the left and the tool bar at the bottom ([`super::dock`]).
//! Until ID3 and ID4, the navigator and Properties are cards that come and
//! go from the rail.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke, Ui,
    Vec2,
};

use super::icons::{self, Icon};
use super::tabs::TabKind;
use super::theme::{self, Palette};
use super::widgets::strong_font;
use super::{ArchiSimApp, Tool, ViewMode, RAIL_WIDTH};

/// Air between the pieces and the edge of the window.
const EDGE: f32 = 10.0;
/// Air between two pieces.
const GAP: f32 = 8.0;
/// The width of the Properties and navigator cards.
const SIDE: f32 = 300.0;

/// The ids of the pieces, to keep the dialogs over them.
const PIECES: [&str; 7] = [
    "d-top",
    "d-tier",
    "d-rail",
    "d-nav",
    "d-props",
    "d-dock",
    "d-command",
];

fn piece_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.panel)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0, p.line))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(22),
        })
        .inner_margin(egui::Margin::symmetric(8, 5))
}

fn show_piece(
    ctx: &egui::Context,
    id: &str,
    at: Pos2,
    pivot: Align2,
    frame: egui::Frame,
    add: impl FnOnce(&mut Ui),
) -> Rect {
    egui::Area::new(Id::unique(id))
        .fixed_pos(at)
        .pivot(pivot)
        .order(egui::Order::Middle)
        .constrain(false)
        .show(ctx, |ui| {
            frame.show(ui, add);
        })
        .response
        .rect
}

impl ArchiSimApp {
    /// Keys of the new interface, before anything else sees them: Esc
    /// closes what is open over the bar first; RePág and AvPág change the
    /// level of the plan; Ctrl K opens the search.
    pub(super) fn drawing_keys(&mut self, ctx: &egui::Context) {
        if self.prefs.interface_classic || self.maquette {
            return;
        }
        if (self.dock.tray.is_some() || self.dock.history)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.dock.tray = None;
            self.dock.history = false;
            return;
        }
        let typing = crate::app::typing_in_text(ctx);
        if typing {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            self.open_command_search();
        }
        let free_keys = self.mode == ViewMode::Plan
            && !matches!(self.tool, Tool::Pipe | Tool::Road)
            && self.drag.is_none();
        if free_keys {
            let (up, down) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::PageUp),
                    i.consume_key(Modifiers::NONE, Key::PageDown),
                )
            });
            if up {
                self.step_level(1);
            } else if down {
                self.step_level(-1);
            }
        }
    }

    /// The level above (`1`) or below (`-1`), in the same tab.
    pub(super) fn step_level(&mut self, step: i32) {
        let mut levels: Vec<(f64, archisim_core::LevelId)> = self
            .ed
            .model()
            .levels()
            .iter()
            .map(|l| (l.elevation, l.id))
            .collect();
        levels.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(i) = levels.iter().position(|(_, id)| *id == self.ed.level) else {
            return;
        };
        let j = i as i32 + step;
        if j < 0 || j as usize >= levels.len() {
            return;
        }
        self.show_level_here(levels[j as usize].1);
    }

    /// Shows `level` in the plan tab in view (its own tab if it has one).
    pub(super) fn show_level_here(&mut self, level: archisim_core::LevelId) {
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.kind == TabKind::Plan(level) && t.saved.is_none())
        {
            self.activate_tab(i);
            return;
        }
        let style = self.ed.model().level_style(level);
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            if matches!(tab.kind, TabKind::Plan(_)) {
                tab.kind = TabKind::Plan(level);
                self.view_style = style;
                self.switch_level(level);
                return;
            }
        }
        self.open_view(TabKind::Plan(level));
    }

    /// The window of the new interface.
    pub(super) fn drawing_frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let p = Palette::current(&ctx);
        let full = ui.max_rect();
        let compact = full.width() < super::dock::COMPACT_BELOW;
        let top_h = if self.dock.top_h > 0.0 {
            self.dock.top_h
        } else {
            40.0
        };
        let dock_h = if self.dock.dock_h > 0.0 {
            self.dock.dock_h
        } else {
            70.0
        };
        let left0 = full.left() + EDGE;
        let right0 = full.right() - EDGE;
        let body_top = full.top() + EDGE + top_h + GAP;
        let body_bottom = full.bottom() - EDGE - dock_h - GAP;
        let rail_w = RAIL_WIDTH + 12.0;
        let nav_x = left0 + rail_w + GAP;
        let mut left_edge = nav_x;
        if self.show_navigator {
            left_edge += SIDE + GAP;
        }
        let right_edge = if self.show_properties {
            right0 - SIDE - GAP
        } else {
            right0
        };
        let free = Rect::from_min_max(
            Pos2::new(left_edge, body_top),
            Pos2::new(
                right_edge.max(left_edge + 1.0),
                body_bottom.max(body_top + 1.0),
            ),
        );
        self.free_area = Some(free);
        // The drawing first, under everything: the whole window, except
        // the tables, which are read and go where nothing covers them.
        let view_rect = if self.mode == ViewMode::Schedule {
            free
        } else {
            full
        };
        ui.painter().rect_filled(full, CornerRadius::ZERO, p.ground);
        ui.scope_builder(egui::UiBuilder::new().max_rect(view_rect), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.active_view_ui(ui);
        });
        let frame = piece_frame(&p);
        // The top bar.
        let w = right0 - left0;
        let top = show_piece(
            &ctx,
            "d-top",
            Pos2::new(left0, full.top() + EDGE),
            Align2::LEFT_TOP,
            frame,
            |ui| {
                ui.set_width(w - 16.0);
                crate::profile::time("barra superior", || self.drawing_top_bar(ui));
            },
        );
        // The rail.
        show_piece(
            &ctx,
            "d-rail",
            Pos2::new(left0, body_top),
            Align2::LEFT_TOP,
            frame.inner_margin(egui::Margin::symmetric(4, 6)),
            |ui| {
                ui.set_width(RAIL_WIDTH + 4.0);
                crate::profile::time("disciplinas", || self.discipline_rail(ui));
                self.rail_panels(ui);
            },
        );
        let body_h = (body_bottom - body_top).max(80.0);
        if self.show_navigator {
            show_piece(
                &ctx,
                "d-nav",
                Pos2::new(nav_x, body_top),
                Align2::LEFT_TOP,
                frame,
                |ui| {
                    let size = Vec2::new(SIDE - 16.0, body_h - 12.0);
                    ui.set_min_size(size);
                    ui.set_max_size(size);
                    crate::profile::time("navegador", || self.navigator(ui));
                },
            );
        }
        if self.show_properties {
            show_piece(
                &ctx,
                "d-props",
                Pos2::new(right0 - SIDE, body_top),
                Align2::LEFT_TOP,
                frame,
                |ui| {
                    let size = Vec2::new(SIDE - 16.0, body_h - 12.0);
                    ui.set_min_size(size);
                    ui.set_max_size(size);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if super::widgets::icon_button(
                                ui,
                                Icon::Close,
                                "Cerrar las propiedades",
                                false,
                            )
                            .clicked()
                            {
                                self.show_properties = false;
                            }
                        });
                    });
                    crate::profile::time("propiedades", || self.properties_panel(ui, SIDE - 16.0));
                },
            );
        }
        // The tool bar, centred on the free room.
        // The tool bar, centred on the drawing but never past the
        // window's edges; its row has always the same height, so it does
        // not move when the tier over it comes and goes.
        let half = (self.dock.row_w.max(560.0) + 12.0) / 2.0;
        let cx = if right0 - left0 > 2.0 * half {
            free.center().x.clamp(left0 + half, right0 - half)
        } else {
            full.center().x
        };
        let dock = if self.mode == ViewMode::Schedule {
            Rect::from_min_size(Pos2::new(cx, full.bottom() - EDGE), Vec2::ZERO)
        } else {
            let row = show_piece(
                &ctx,
                "d-dock",
                Pos2::new(cx, full.bottom() - EDGE),
                Align2::CENTER_BOTTOM,
                frame.inner_margin(egui::Margin::symmetric(6, 5)),
                |ui| {
                    crate::profile::time("barra de herramientas", || self.dock_row_ui(ui, compact));
                },
            );
            if self.dock_has_tier() {
                let tier = show_piece(
                    &ctx,
                    "d-tier",
                    Pos2::new(cx, row.top() - 4.0),
                    Align2::CENTER_BOTTOM,
                    frame.inner_margin(egui::Margin::symmetric(6, 4)),
                    |ui| {
                        crate::profile::time("piso de la barra", || self.dock_tier_ui(ui));
                    },
                );
                row.union(tier)
            } else {
                row
            }
        };
        // The command line, when it is pinned, over the bar.
        if !matches!(self.mode, ViewMode::ThreeD | ViewMode::Schedule) && self.command_line_shown()
        {
            let h = super::COMMAND_LINE_HEIGHT;
            show_piece(
                &ctx,
                "d-command",
                Pos2::new(free.center().x, dock.top() - GAP),
                Align2::CENTER_BOTTOM,
                frame.inner_margin(egui::Margin::symmetric(10, 3)),
                |ui| {
                    ui.set_width(free.width().min(900.0) - 20.0);
                    ui.set_height(h - 6.0);
                    self.command_line(ui);
                },
            );
        }
        self.dock_tray(&ctx, dock);
        self.undo_history(&ctx);
        let (t, d) = (top.height(), dock.height().max(1.0));
        if (t - self.dock.top_h).abs() > 0.5 || (d - self.dock.dock_h).abs() > 0.5 {
            self.dock.top_h = t;
            self.dock.dock_h = d;
            ctx.request_repaint();
        }
        keep_dialogs_above(&ctx);
        if matches!(self.mode, ViewMode::Plan | ViewMode::ThreeD) {
            self.street_bar(&ctx, free);
        }
    }

    /// Under the disciplines: the navigator and Properties, which come and
    /// go (until ID3 and ID4 give them their places).
    fn rail_panels(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        ui.add_space(6.0);
        let (line, _) = ui.allocate_exact_size(Vec2::new(RAIL_WIDTH, 9.0), Sense::hover());
        ui.painter()
            .hline(line.x_range(), line.center().y, Stroke::new(1.0, p.line));
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let blue = super::toolbox::Hue {
                main: p.accent,
                soft: p.accent_soft,
                ink: p.accent,
            };
            let r =
                super::toolbox::rail_button(ui, self.show_navigator, blue, p.text, |pa, r, c| {
                    icons::paint(pa, r, Icon::Folder, c)
                });
            super::missions_ui::mark(ui.ctx(), "rail:Vistas", r.rect);
            if r.on_hover_text("Vistas, planos, tipos y módulos: el navegador del proyecto")
                .clicked()
            {
                self.show_navigator = !self.show_navigator;
            }
            let r =
                super::toolbox::rail_button(ui, self.show_properties, blue, p.text, |pa, r, c| {
                    icons::paint(pa, r, Icon::SidebarRight, c)
                });
            if r.on_hover_text("Propiedades de lo elegido (o de la vista) y capas del dibujo")
                .clicked()
            {
                self.show_properties = !self.show_properties;
            }
        });
    }

    /// The top bar: menu, project, Deshacer, the level and the scale,
    /// Aspecto, the views open, the search, the mode and Entregar.
    pub(super) fn drawing_top_bar(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            // The mark: it opens Archivo and the other menus.
            let (r, logo) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
            super::logo::paint(ui.painter(), r);
            super::missions_ui::mark(ui.ctx(), "bar:Archivo", r);
            if logo.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let logo = logo.on_hover_text("Archivo, Edición, Vista, Colaboración y Ayuda");
            egui::Popup::menu(&logo).show(|ui| {
                ui.set_min_width(220.0);
                if ui.button("Inicio: proyectos abiertos y recientes").clicked() {
                    self.start.open = true;
                    self.start.section = super::start_ui::StartSection::Home;
                    ui.close();
                }
                ui.separator();
                self.menus(ui);
            });
            // The project, or its tabs when several are open.
            if self.projects.len() > 1 {
                self.project_tabs(ui);
            } else {
                let modified = self.ed.is_modified();
                let name = ui
                    .add(
                        egui::Label::new(
                            egui::RichText::new(&self.ed.model().project_name)
                                .font(strong_font(12.5))
                                .color(p.text),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(format!(
                        "{}{}",
                        self.ed.display_name(),
                        if modified {
                            " · sin guardar (Ctrl S)"
                        } else {
                            ""
                        }
                    ));
                if modified {
                    let c = name.rect.right_center() + Vec2::new(6.0, 0.0);
                    ui.painter().circle_filled(c, 3.0, p.accent);
                    ui.add_space(8.0);
                }
                if name.clicked() {
                    self.start.open = true;
                    self.start.section = super::start_ui::StartSection::Home;
                }
            }
            self.undo_buttons(ui);
            thin_rule(ui);
            // Where am I: the level and the scale.
            self.level_switch(ui);
            if matches!(self.mode, ViewMode::Plan | ViewMode::Section) {
                let scale = ui.add(
                    egui::Button::new(
                        egui::RichText::new(format!("1:{}", self.plan_scale))
                            .font(FontId::monospace(12.0))
                            .color(p.text),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE),
                );
                egui::Popup::menu(&scale).show(|ui| {
                    ui.horizontal(|ui| self.view_controls(ui));
                });
            }
            let aspect = ui.add(
                egui::Button::new(egui::RichText::new("Aspecto").size(12.0).color(p.text))
                    .stroke(Stroke::new(1.0, p.line)),
            );
            super::missions_ui::mark(ui.ctx(), "bar:Aspecto", aspect.rect);
            let aspect = aspect.on_hover_text("Cómo se ve esta vista: escala, líneas, estilo y, en 3D, proyección, caja de sección y entramado");
            egui::Popup::menu(&aspect)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_min_width(360.0);
                    ui.label(egui::RichText::new("Esta vista").size(10.5).color(p.muted));
                    ui.horizontal_wrapped(|ui| self.view_controls(ui));
                    ui.separator();
                    if ui.button("Estilos de presentación…").clicked() {
                        self.pick(super::toolbox::Pick::Action(super::toolbox::Action::Styles));
                        ui.close();
                    }
                    let dark = ui.ctx().global_style().visuals.dark_mode;
                    if ui
                        .button(if dark { "Tema claro" } else { "Tema oscuro" })
                        .clicked()
                    {
                        self.dark = !dark;
                        theme::apply(ui.ctx(), self.dark);
                    }
                });
            thin_rule(ui);
            // The views open, in what is left before the right side.
            let right_w = if self.team.is_some() { 520.0 } else { 360.0 };
            let tabs_w = (ui.available_width() - right_w).max(120.0);
            ui.allocate_ui_with_layout(
                Vec2::new(tabs_w, 30.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                    crate::profile::time("pestañas de vistas", || {
                        self.tab_strip_styled(ui, true)
                    });
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                self.deliver_button(ui);
                self.workspace_switch(ui);
                ui.spacing_mut().item_spacing.x = 6.0;
                if self.team.is_some() {
                    self.team_top_bar(ui);
                }
                self.search_chip(ui);
            });
        });
    }

    /// The search as a short field: it opens the search (Ctrl K).
    fn search_chip(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(150.0, 28.0), Sense::click());
        ui.painter().rect(
            rect,
            CornerRadius::same(8),
            if resp.hovered() { p.raised } else { p.panel },
            Stroke::new(1.0, p.line),
            egui::StrokeKind::Inside,
        );
        super::glyphs::paint(
            ui.painter(),
            Rect::from_center_size(rect.left_center() + Vec2::new(14.0, 0.0), Vec2::splat(14.0)),
            super::glyphs::Glyph::Search,
            p.muted,
        );
        ui.painter().text(
            rect.left_center() + Vec2::new(27.0, 0.0),
            Align2::LEFT_CENTER,
            "Buscar…",
            FontId::proportional(12.0),
            p.muted,
        );
        ui.painter().text(
            rect.right_center() - Vec2::new(8.0, 0.0),
            Align2::RIGHT_CENTER,
            "Ctrl K",
            FontId::monospace(9.5),
            p.faint,
        );
        super::missions_ui::mark(ui.ctx(), "bar:Buscar", rect);
        if resp
            .on_hover_text("Cualquier herramienta, orden o vista por su nombre o su tecla (Ctrl K)")
            .clicked()
        {
            self.open_command_search();
        }
    }

    /// Deshacer and Rehacer, by the project's name. Held (or with the right
    /// button), Deshacer shows the history.
    fn undo_buttons(&mut self, ui: &mut Ui) {
        let undo_hint = match self.ed.undo_label() {
            Some(l) => format!("Deshacer «{l}» (Ctrl Z) · mantén pulsado: historial"),
            None => "Nada que deshacer".into(),
        };
        let r = super::widgets::icon_button_sized(
            ui,
            Icon::Undo,
            &undo_hint,
            false,
            Vec2::new(28.0, 26.0),
            self.ed.undo_label().is_some(),
        );
        self.dock.undo_rect = Some(r.rect);
        let held = r.is_pointer_button_down_on()
            && ui.input(|i| {
                i.pointer
                    .press_start_time()
                    .is_some_and(|t| i.time - t > 0.45)
            });
        if held && !self.dock.history {
            self.dock.history = true;
            self.dock.held = true;
        }
        if r.secondary_clicked() {
            self.dock.history = !self.dock.history;
        } else if r.clicked() {
            if self.dock.held {
                self.dock.held = false;
            } else {
                self.undo();
            }
        }
        if held {
            ui.ctx().request_repaint();
        }
        let redo_hint = match self.ed.redo_label() {
            Some(l) => format!("Rehacer «{l}» (Ctrl Y)"),
            None => "Nada que rehacer".into(),
        };
        if super::widgets::icon_button_sized(
            ui,
            Icon::Redo,
            &redo_hint,
            false,
            Vec2::new(28.0, 26.0),
            self.ed.redo_label().is_some(),
        )
        .clicked()
        {
            self.redo();
        }
    }

    /// The history of Deshacer under its button: a click undoes down to
    /// that step.
    fn undo_history(&mut self, ctx: &egui::Context) {
        if !self.dock.history {
            return;
        }
        let p = Palette::current(ctx);
        let steps: Vec<String> = self
            .ed
            .undo_history()
            .into_iter()
            .take(30)
            .map(str::to_string)
            .collect();
        let Some(undo_rect) = self.dock.undo_rect else {
            return;
        };
        let at = undo_rect.left_bottom() + Vec2::new(0.0, 6.0);
        let mut back = None;
        let area = egui::Area::new(Id::unique("undo-history"))
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(240.0);
                    ui.label(
                        egui::RichText::new("Deshacer hasta…")
                            .size(10.5)
                            .color(p.muted),
                    );
                    if steps.is_empty() {
                        ui.label(egui::RichText::new("Nada que deshacer").color(p.muted));
                    }
                    for (i, s) in steps.iter().enumerate() {
                        if ui
                            .add(
                                egui::Button::new(s)
                                    .fill(Color32::TRANSPARENT)
                                    .min_size(Vec2::new(230.0, 22.0)),
                            )
                            .clicked()
                        {
                            back = Some(i + 1);
                        }
                    }
                });
            });
        if let Some(n) = back {
            for _ in 0..n {
                self.undo();
            }
            self.dock.history = false;
        } else if area.response.clicked_elsewhere()
            && ctx.input(|i| i.pointer.any_released())
            && !self.dock.held
            && !ctx
                .pointer_interact_pos()
                .is_some_and(|pos| undo_rect.contains(pos))
        {
            self.dock.history = false;
        }
        if ctx.input(|i| i.pointer.any_released()) {
            // The press that opened it ends here.
            if self.dock.held {
                self.dock.held = false;
            }
        }
    }

    /// The level of the plan with its arrows (RePág, AvPág), or the name
    /// of the view.
    fn level_switch(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        if self.mode != ViewMode::Plan {
            return;
        }
        let Some(level) = self.ed.model().level(self.ed.level) else {
            return;
        };
        let text = format!("{}  {}", level.name, super::fmt_level(level.elevation));
        if small_arrow(ui, Icon::ChevronLeft, "Planta de abajo (AvPág)").clicked() {
            self.step_level(-1);
        }
        let r = ui.add(
            egui::Button::new(egui::RichText::new(text).size(12.5).color(p.text))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE),
        );
        super::missions_ui::mark(ui.ctx(), "bar:Planta", r.rect);
        let mut levels: Vec<(f64, archisim_core::LevelId, String)> = self
            .ed
            .model()
            .levels()
            .iter()
            .map(|l| {
                (
                    l.elevation,
                    l.id,
                    format!("{}  {}", l.name, super::fmt_level(l.elevation)),
                )
            })
            .collect();
        levels.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut go = None;
        egui::Popup::menu(&r).show(|ui| {
            for (_, id, name) in &levels {
                if ui.selectable_label(*id == self.ed.level, name).clicked() {
                    go = Some(*id);
                }
            }
        });
        if let Some(id) = go {
            self.show_level_here(id);
        }
        if small_arrow(ui, Icon::ChevronRight, "Planta de arriba (RePág)").clicked() {
            self.step_level(1);
        }
    }
}

fn small_arrow(ui: &mut Ui, icon: Icon, hint: &str) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(Vec2::new(18.0, 24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(5), p.raised);
    }
    icons::paint(ui.painter(), r.shrink2(Vec2::new(2.0, 6.0)), icon, p.muted);
    resp.on_hover_text(hint)
}

fn thin_rule(ui: &mut Ui) {
    let p = Palette::current(ui.ctx());
    let (r, _) = ui.allocate_exact_size(Vec2::new(9.0, 22.0), Sense::hover());
    ui.painter()
        .vline(r.center().x, r.y_range(), Stroke::new(1.0, p.line));
}

/// The pieces are areas like the dialogs: a click on one brings it over
/// them; then the dialogs are brought back on top.
fn keep_dialogs_above(ctx: &egui::Context) {
    if !ctx.input(|i| i.pointer.any_pressed()) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) else {
        return;
    };
    let ours = |l: &egui::LayerId| PIECES.iter().any(|c| l.id == Id::unique(*c));
    if !ctx.layer_id_at(pos).is_some_and(|l| ours(&l)) {
        return;
    }
    let others: Vec<egui::LayerId> = ctx.memory(|m| {
        m.layer_ids()
            .filter(|l| l.order == egui::Order::Middle && !ours(l) && m.areas().is_visible(l))
            .collect()
    });
    ctx.memory_mut(|m| {
        for l in others {
            m.areas_mut().move_to_top(l);
        }
    });
}
