//! The inspector and the panels of the rail, in the drawing-centred
//! interface (`docs/INTERFAZ_DIBUJO.md`, ID3 and ID4).
//!
//! - The rail keeps, under the disciplines, Vistas, Recursos and Capas:
//!   each opens as a panel against the rail (one at a time), and the
//!   drawing is framed in what is left.
//! - The inspector shows the data of what is chosen (or of the tool in
//!   hand). Loose, it comes up beside what is chosen and goes when nothing
//!   is; pinned, it takes the right side from top to bottom, and with
//!   nothing chosen shows the view.

use std::hash::{Hash, Hasher};

use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use super::icons::{self, Icon};
use super::theme::Palette;
use super::toolbox::Hue;
use super::widgets::strong_font;
use super::{ArchiSimApp, Tool, ViewMode, RAIL_WIDTH};

/// A panel of the rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailPanel {
    /// Levels, views, sections, sheets and tables.
    Views,
    /// What the project is made of: types, families, modules, the library.
    Resources,
    /// The layers of the 2D drawing.
    Layers,
}

impl RailPanel {
    fn title(self) -> &'static str {
        match self {
            RailPanel::Views => "Vistas",
            RailPanel::Resources => "Recursos",
            RailPanel::Layers => "Capas",
        }
    }
}

/// How far the loose inspector stays from what is chosen.
const BESIDE: f32 = 24.0;
/// The smallest height of the loose inspector.
const LOOSE_MIN_H: f32 = 260.0;

impl ArchiSimApp {
    /// Under the disciplines: Vistas, Recursos and Capas.
    pub(super) fn rail_buttons(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        ui.add_space(6.0);
        let (line, _) = ui.allocate_exact_size(Vec2::new(RAIL_WIDTH, 9.0), Sense::hover());
        ui.painter()
            .hline(line.x_range(), line.center().y, Stroke::new(1.0, p.line));
        let blue = Hue {
            main: p.accent,
            soft: p.accent_soft,
            ink: p.accent,
        };
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for (panel, icon, hint) in [
                (
                    RailPanel::Views,
                    Icon::Plan,
                    "Vistas: plantas, secciones, alzados, 3D, planos y tablas",
                ),
                (
                    RailPanel::Resources,
                    Icon::Folder,
                    "Recursos: lo construido por tipos, tipos y materiales, módulos y la biblioteca",
                ),
                (
                    RailPanel::Layers,
                    Icon::Layers,
                    "Capas del dibujo 2D: la actual, mostrar y bloquear",
                ),
            ] {
                let on = self.dock.rail_panel == Some(panel);
                let r = super::toolbox::rail_button(ui, on, blue, p.text, |pa, r, c| {
                    icons::paint(pa, r, icon, c)
                });
                super::missions_ui::mark(ui.ctx(), format!("rail:{}", panel.title()), r.rect);
                if r.on_hover_text(hint).clicked() {
                    self.toggle_rail_panel(panel);
                }
            }
        });
    }

    /// Opens a panel of the rail, or closes it if it is the one open.
    pub(super) fn toggle_rail_panel(&mut self, panel: RailPanel) {
        self.dock.rail_panel = if self.dock.rail_panel == Some(panel) {
            None
        } else {
            Some(panel)
        };
        self.fit_requested = true;
    }

    /// A panel of the rail: its title and what it holds.
    pub(super) fn rail_panel_ui(&mut self, ui: &mut Ui, panel: RailPanel) {
        let p = Palette::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(panel.title())
                    .font(strong_font(14.0))
                    .color(p.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if super::widgets::icon_button(ui, Icon::Close, "Cerrar el panel", false).clicked()
                {
                    self.dock.rail_panel = None;
                    self.fit_requested = true;
                }
            });
        });
        ui.add_space(4.0);
        if panel == RailPanel::Resources {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                if ui
                    .button("Tipos y materiales…")
                    .on_hover_text(
                        "Muros, forjados, puertas, ventanas, objetos y materiales del proyecto",
                    )
                    .clicked()
                {
                    self.types.open = true;
                }
                if ui
                    .button("Biblioteca…")
                    .on_hover_text(
                        "Cargar tipos de la biblioteca, actualizar familias, purgar tipos sin usar",
                    )
                    .clicked()
                {
                    self.library.open = true;
                }
                if ui.button("Muros cortina…").clicked() {
                    self.open_curtain_types(None, None);
                }
            });
            ui.add_space(4.0);
        }
        egui::ScrollArea::vertical()
            .id_salt(("rail-panel", panel.title()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                match panel {
                    RailPanel::Views => {
                        crate::profile::time("vistas", || self.nav_views(ui));
                        crate::profile::time("planos", || self.nav_sheets(ui));
                        super::navigator::nav_section(ui, "nav-tables", "TABLAS", |ui| {
                            crate::profile::time("tablas", || self.nav_table_rows(ui))
                        });
                    }
                    RailPanel::Resources => {
                        super::navigator::nav_section(ui, "nav-disciplines", "DISCIPLINAS", |ui| {
                            self.nav_disciplines(ui)
                        });
                        crate::profile::time("modelo", || self.nav_model(ui));
                        crate::profile::time("módulos", || self.nav_modules(ui));
                    }
                    RailPanel::Layers => self.layers_list(ui),
                }
                ui.add_space(8.0);
            });
    }

    /// Whether the inspector is shown: pinned, or with something chosen or
    /// a tool in hand (unless closed for this selection).
    pub(super) fn inspector_shown(&self) -> bool {
        if self.prefs.inspector_pinned {
            return true;
        }
        let something = !self.ed.selection.is_empty()
            || self.tool != Tool::Arrow
            || (matches!(self.mode, ViewMode::Sheet(_)) && self.sheet_sel.is_some());
        something
            && !matches!(self.mode, ViewMode::Schedule)
            && self.dock.inspector_closed != Some(self.inspector_key())
    }

    /// What the inspector is about: the selection and the tool.
    pub(super) fn inspector_key(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for e in &self.ed.selection {
            format!("{e:?}").hash(&mut h);
        }
        format!("{:?}", self.tool).hash(&mut h);
        format!("{:?}", self.sheet_sel).hash(&mut h);
        h.finish()
    }

    /// The inspector. `area`: the room between the rail (and its panel)
    /// and the right edge, from the top bar to the tool bar.
    pub(super) fn inspector(
        &mut self,
        ctx: &egui::Context,
        frame: egui::Frame,
        area: Rect,
        side: f32,
    ) {
        if !self.inspector_shown() {
            self.dock.inspector_at = None;
            return;
        }
        let pinned = self.prefs.inspector_pinned;
        let key = self.inspector_key();
        let (pos, height, id) = if pinned {
            (
                Pos2::new(area.right() - side, area.top()),
                area.height(),
                Id::unique("d-inspector"),
            )
        } else {
            let pos = match self.dock.inspector_at {
                Some((k, pos)) if k == key => pos,
                _ => {
                    let pos = self.loose_inspector_spot(area, side);
                    self.dock.inspector_at = Some((key, pos));
                    pos
                }
            };
            let height = (area.bottom() - pos.y)
                .max(LOOSE_MIN_H)
                .min(area.height() * 0.85);
            (pos, height, Id::unique(("d-inspector", key)))
        };
        let p = Palette::current(ctx);
        let shown = egui::Area::new(id)
            .order(egui::Order::Middle)
            .constrain(false)
            .movable(!pinned)
            .current_pos(pos)
            .pivot(Align2::LEFT_TOP)
            .show(ctx, |ui| {
                let frame = if pinned {
                    frame
                } else {
                    frame.shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 26,
                        spread: 0,
                        color: Color32::from_black_alpha(38),
                    })
                };
                frame.show(ui, |ui| {
                    let w = side - 16.0;
                    ui.set_width(w);
                    if pinned {
                        ui.set_min_height(height - 12.0);
                    }
                    ui.set_max_height(height - 12.0);
                    self.inspector_header(ui, &p, pinned, key);
                    egui::ScrollArea::vertical()
                        .id_salt(("inspector", pinned))
                        .auto_shrink([false, !pinned])
                        .show(ui, |ui| {
                            ui.set_width(w - 4.0);
                            crate::profile::time("propiedades", || self.properties(ui));
                            ui.add_space(10.0);
                        });
                });
            });
        super::missions_ui::mark(ctx, "inspector", shown.response.rect);
        // Dragged by hand, it stays where it was left.
        if !pinned && shown.response.rect.min != pos {
            self.dock.inspector_at = Some((key, shown.response.rect.min));
        }
    }

    /// The head of the inspector: pin and close.
    fn inspector_header(&mut self, ui: &mut Ui, p: &Palette, pinned: bool, key: u64) {
        ui.horizontal(|ui| {
            let title = if self.ed.selection.is_empty() && self.tool == Tool::Arrow {
                "Vista"
            } else {
                "Propiedades"
            };
            ui.label(egui::RichText::new(title).size(11.0).color(p.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !pinned
                    && super::widgets::icon_button(
                        ui,
                        Icon::Close,
                        "Cerrar hasta que elijas otra cosa (Esc suelta la selección)",
                        false,
                    )
                    .clicked()
                {
                    self.dock.inspector_closed = Some(key);
                }
                let hint = if pinned {
                    "Soltar: el inspector sale junto a lo que eliges y se va al soltarlo"
                } else {
                    "Fijar a la derecha, de arriba abajo; con nada elegido enseña la vista"
                };
                let r = pin_button(ui, pinned, p).on_hover_text(hint);
                super::missions_ui::mark(ui.ctx(), "inspector:pin", r.rect);
                if r.clicked() {
                    self.set_inspector_pinned(!pinned);
                }
            });
        });
        ui.add_space(2.0);
    }

    /// Pins or loosens the inspector, and remembers it on this computer.
    pub(super) fn set_inspector_pinned(&mut self, pinned: bool) {
        self.prefs.inspector_pinned = pinned;
        self.prefs.save();
        self.dock.inspector_at = None;
        self.dock.inspector_closed = None;
        self.fit_requested = true;
    }

    /// Where the loose inspector comes up: beside what is chosen in the
    /// plan (to its right if there is room, if not to its left), or on the
    /// right of the drawing.
    fn loose_inspector_spot(&self, area: Rect, side: f32) -> Pos2 {
        let at_right = Pos2::new(area.right() - side, area.top());
        if self.mode != ViewMode::Plan || self.ed.selection.is_empty() {
            return at_right;
        }
        let Some(b) = self.selection_on_screen() else {
            return at_right;
        };
        let y = b
            .top()
            .clamp(area.top(), (area.bottom() - LOOSE_MIN_H).max(area.top()));
        let right = b.right() + BESIDE;
        if right + side <= area.right() {
            return Pos2::new(right, y);
        }
        let left = b.left() - BESIDE - side;
        if left >= area.left() {
            return Pos2::new(left, y);
        }
        at_right
    }

    /// The box of what is chosen on the screen, in the plan.
    pub(super) fn selection_on_screen(&self) -> Option<Rect> {
        let mut b: Option<Rect> = None;
        for e in self.ed.selection.iter().take(200) {
            let Some(pts) = crate::pick::outline(&self.ed, *e) else {
                continue;
            };
            for q in pts {
                let s = self.view.to_screen(self.canvas, q);
                b = Some(match b {
                    Some(r) => r.union(Rect::from_min_max(s, s)),
                    None => Rect::from_min_max(s, s),
                });
            }
        }
        b.filter(|r| r.is_finite())
    }
}

/// The pin of the inspector: a small drawing of a pin, filled when pinned.
fn pin_button(ui: &mut Ui, pinned: bool, p: &Palette) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
    if resp.hovered() || pinned {
        ui.painter().rect_filled(
            r,
            CornerRadius::same(6),
            if pinned { p.accent_soft } else { p.raised },
        );
    }
    let c = r.center();
    let ink = if pinned { p.accent } else { p.muted };
    let head = Rect::from_center_size(c + Vec2::new(0.0, -3.0), Vec2::new(8.0, 7.0));
    if pinned {
        ui.painter().rect_filled(head, CornerRadius::same(2), ink);
    } else {
        ui.painter().rect_stroke(
            head,
            CornerRadius::same(2),
            Stroke::new(1.3, ink),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().hline(
        (c.x - 6.0)..=(c.x + 6.0),
        head.bottom() + 1.0,
        Stroke::new(1.3, ink),
    );
    ui.painter().vline(
        c.x,
        (head.bottom() + 1.0)..=(c.y + 8.0),
        Stroke::new(1.3, ink),
    );
    resp
}
