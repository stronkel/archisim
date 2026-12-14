//! «Aspecto»: everything about how a view looks, in one panel
//! (`docs/INTERFAZ_DIBUJO.md`, ID6). Four blocks — Estilo, Qué se ve,
//! Escala y corte, Luz — and, at the foot, where a change goes: to the
//! template the view follows (and so to every view that follows it) or to
//! this view alone. Pens and hatches stay in «Editar a fondo» (the
//! window Representación and the presentation styles).
//!
//! It edits `view_style`, `plan_scale` and `cut_plane` as the view's
//! properties do; `views_ui::sync_views` takes the change to the model and,
//! when the view follows a template, to the template.

use archisim_core::{Category, Detail, DisciplineFocus, ElementDiscipline, ViewTemplateId};
use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Stroke, Ui, Vec2};

use super::props::{choice, row};
use super::tabs::SCALES;
use super::theme::Palette;
use super::widgets::{segmented, strong_font};
use super::{length_field, ArchiSimApp, ViewMode};

/// How a category or discipline shows in the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Visible,
    Dimmed,
    Hidden,
}

const SHOWN: [(Shown, &str, &str); 3] = [
    (Shown::Visible, "Visible", "Se dibuja como siempre"),
    (
        Shown::Dimmed,
        "Atenuado",
        "Se dibuja a medio tono, de referencia",
    ),
    (Shown::Hidden, "Oculto", "No se dibuja en esta vista"),
];

/// The width of the panel.
const WIDTH: f32 = 380.0;

impl ArchiSimApp {
    /// How a category shows in the view in hand.
    pub(super) fn category_shown(&self, c: Category) -> Shown {
        if self.view_style.hidden.contains(&c) {
            Shown::Hidden
        } else if self
            .view_style
            .overrides
            .get(&c)
            .is_some_and(|o| o.halftone)
        {
            Shown::Dimmed
        } else {
            Shown::Visible
        }
    }

    /// Shows a category visible, dimmed or hidden in the view in hand.
    pub(super) fn set_category_shown(&mut self, c: Category, how: Shown) {
        let style = &mut self.view_style;
        match how {
            Shown::Hidden => {
                style.hidden.insert(c);
            }
            Shown::Visible | Shown::Dimmed => {
                style.hidden.remove(&c);
            }
        }
        let dim = how == Shown::Dimmed;
        let o = style.overrides.entry(c).or_default();
        o.halftone = dim;
        if *o == archisim_core::GraphicOverride::default() {
            style.overrides.remove(&c);
        }
    }

    /// The panel, under its button in the top bar, when open.
    pub(super) fn aspect_panel(&mut self, ctx: &egui::Context) {
        let Some(at) = self.dock.aspect_at else {
            return;
        };
        let p = Palette::current(ctx);
        let screen = ctx.content_rect();
        let left =
            at.x.clamp(screen.left() + 10.0, screen.right() - WIDTH - 10.0);
        // Above the bar of tools and the notices over it (a fixed
        // margin: the bar's height changes with what is in hand, and the
        // panel should not move under the pointer).
        let max_h = (screen.bottom() - 190.0 - at.y).max(240.0);
        let area = egui::Area::new(Id::unique("aspect-panel"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(left, at.y))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12))
                    .shadow(egui::Shadow {
                        offset: [0, 8],
                        blur: 26,
                        spread: 0,
                        color: Color32::from_black_alpha(38),
                    })
                    .show(ui, |ui| {
                        ui.set_width(WIDTH - 24.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Aspecto de la vista")
                                    .font(strong_font(14.0))
                                    .color(p.text),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if super::widgets::icon_button(
                                        ui,
                                        super::icons::Icon::Close,
                                        "Cerrar (Esc)",
                                        false,
                                    )
                                    .clicked()
                                    {
                                        self.dock.aspect_at = None;
                                    }
                                },
                            );
                        });
                        egui::ScrollArea::vertical()
                            .max_height(max_h - 110.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.set_width(WIDTH - 30.0);
                                self.aspect_blocks(ui);
                            });
                        ui.separator();
                        self.aspect_foot(ui);
                    });
            });
        // Over the notices at the foot of the window: its own foot is there.
        ctx.move_to_top(area.response.layer_id);
        super::missions_ui::mark(ctx, "aspect:panel", area.response.rect);
        if area.response.clicked_elsewhere()
            && ctx.input(|i| i.pointer.any_pressed())
            && !ctx
                .pointer_interact_pos()
                .is_some_and(|pos| self.dock.aspect_button.is_some_and(|b| b.contains(pos)))
            && !egui::Popup::is_any_open(ctx)
        {
            self.dock.aspect_at = None;
        }
    }

    fn aspect_blocks(&mut self, ui: &mut Ui) {
        let plan = self.mode == ViewMode::Plan;
        let w = WIDTH - 30.0;
        // Estilo.
        if matches!(
            self.mode,
            ViewMode::Plan | ViewMode::Sheet(_) | ViewMode::Section
        ) {
            block(ui, "Estilo");
        }
        if plan {
            let templates: Vec<(Option<ViewTemplateId>, String)> =
                std::iter::once((None, "Aspecto propio".to_string()))
                    .chain(
                        self.ed
                            .model()
                            .view_templates()
                            .map(|t| (Some(t.id), t.name.clone())),
                    )
                    .collect();
            let opts: Vec<(Option<ViewTemplateId>, &str)> =
                templates.iter().map(|(i, n)| (*i, n.as_str())).collect();
            let now = self.view_style.template;
            let picked = row(
                ui,
                "Plantilla",
                "Lo que siguen varias vistas a la vez: qué se ve, estilo, escala y corte",
                |ui, w| choice(ui, "aspect-template", w, now, &opts),
            );
            if picked != now {
                self.apply_template(picked);
            }
        }
        if matches!(self.mode, ViewMode::Plan | ViewMode::Sheet(_)) {
            let styles: Vec<(Option<archisim_core::PresentationStyleId>, String)> =
                std::iter::once((None, "Técnica (sin presentación)".to_string()))
                    .chain(
                        self.ed
                            .model()
                            .presentation_styles()
                            .map(|s| (Some(s.id), s.name.clone())),
                    )
                    .collect();
            let opts: Vec<(Option<archisim_core::PresentationStyleId>, &str)> =
                styles.iter().map(|(i, n)| (*i, n.as_str())).collect();
            let now = self.view_style.presentation;
            let picked = row(
                ui,
                "Presentación",
                "Colores, muros macizos, grosores y tramas de presentación",
                |ui, w| choice(ui, "aspect-presentation", w, now, &opts),
            );
            self.view_style.presentation = picked;
            // The walls of that style: filled, or with their layers.
            if let Some(style) =
                picked.and_then(|id| self.ed.model().presentation_style(id).cloned())
            {
                let now = style.poche.is_some();
                let opts = [(true, "Macizos"), (false, "Con sus capas")];
                let want = row(
                    ui,
                    "Muros",
                    "Muros y pilares cortados de un color, o con las capas y tramas de su tipo (cambia el estilo, en todas las vistas que lo usan)",
                    |ui, w| choice(ui, "aspect-poche", w, now, &opts),
                );
                if want != now {
                    let mut s = style;
                    s.poche = want.then_some([28, 28, 28]);
                    if let Err(e) = self.ed.set_presentation_style(s) {
                        self.complain(format!("No se puede: {e}."));
                    }
                }
            }
        }
        if plan {
            let opts: Vec<(Option<ElementDiscipline>, &str)> = std::iter::once((None, "Todas"))
                .chain(ElementDiscipline::ALL.iter().map(|d| (Some(*d), d.name())))
                .collect();
            let now = self.view_style.discipline;
            self.view_style.discipline = row(
                ui,
                "Disciplina",
                "Para qué es la vista: Arquitectura deja fuera las instalaciones; las demás pasan lo ajeno a gris",
                |ui, w| choice(ui, "aspect-discipline", w, now, &opts),
            );
        }
        if self.mode == ViewMode::Section {
            if let Some(s) = self
                .active_section()
                .and_then(|id| self.ed.model().section(id).cloned())
            {
                self.section_look_group(ui, &s);
            }
        }
        // Qué se ve.
        if plan {
            block(ui, "Qué se ve");
            ui.label(
                egui::RichText::new("Disciplinas")
                    .size(10.5)
                    .color(Palette::current(ui.ctx()).muted),
            );
            for d in ElementDiscipline::ALL {
                let mut on = !self.view_style.hidden_disciplines.contains(&d);
                row(ui, d.name(), "", |ui, _| {
                    if ui.add(egui::Checkbox::without_text(&mut on)).changed() {
                        if on {
                            self.view_style.hidden_disciplines.remove(&d);
                        } else {
                            self.view_style.hidden_disciplines.insert(d);
                        }
                    }
                });
            }
            let opts: Vec<(DisciplineFocus, &str)> = DisciplineFocus::ALL
                .iter()
                .map(|f| (*f, f.label()))
                .collect();
            let now = self.view_style.focus;
            self.view_style.focus = row(
                ui,
                "Atenuar",
                "Pasar a gris lo que no es de la disciplina en la que trabajas",
                |ui, w| choice(ui, "aspect-focus", w, now, &opts),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Categorías")
                    .size(10.5)
                    .color(Palette::current(ui.ctx()).muted),
            );
            for c in Category::ALL {
                let mut how = self.category_shown(c);
                let before = how;
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(w * 0.42, 22.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(w * 0.42);
                            ui.add(
                                egui::Label::new(egui::RichText::new(c.label()).size(12.0))
                                    .truncate(),
                            );
                        },
                    );
                    segmented(ui, ("aspect-cat", c.label()), &mut how, &SHOWN);
                });
                if how != before {
                    self.set_category_shown(c, how);
                }
            }
        }
        // Escala y corte.
        if matches!(self.mode, ViewMode::Plan | ViewMode::Section) {
            block(ui, "Escala y corte");
            let framing = if plan { self.followed_template() } else { None };
            let options: Vec<(u32, String)> = SCALES
                .iter()
                .map(|s| (*s as u32, format!("1:{s}")))
                .collect();
            let opts: Vec<(u32, &str)> = options.iter().map(|(v, n)| (*v, n.as_str())).collect();
            let fixed_scale = framing.as_ref().filter(|t| t.scale.is_some());
            row(
                ui,
                "Escala",
                "Grosores, tramas, textos y símbolos",
                |ui, w| {
                    if let Some(t) = fixed_scale {
                        ui.label(format!("1:{}  (la fija «{}»)", self.plan_scale, t.name));
                    } else {
                        let v = choice(ui, "aspect-scale", w, self.plan_scale as u32, &opts);
                        self.set_scale(v as f64);
                    }
                },
            );
            if plan {
                let fixed_cut = framing.as_ref().filter(|t| t.cut_plane.is_some());
                row(
                    ui,
                    "Plano de corte (mm)",
                    "Altura a la que se corta: lo de debajo se ve, lo de encima va discontinuo",
                    |ui, w| {
                        if let Some(t) = fixed_cut {
                            ui.label(format!(
                                "{:.0}  (lo fija «{}»)",
                                self.cut_plane * 1000.0,
                                t.name
                            ));
                        } else if let Some(v) =
                            length_field(ui, Id::unique("aspect-cut"), self.cut_plane, w - 8.0)
                        {
                            if v > 0.0 {
                                self.cut_plane = v;
                            }
                        }
                    },
                );
                let opts: Vec<(Detail, &str)> =
                    Detail::ALL.iter().map(|d| (*d, d.label())).collect();
                let now = self.view_style.detail;
                self.view_style.detail = row(
                    ui,
                    "Detalle",
                    "Cuánto se dibuja: muros en una banda, capas, o todo con tramas",
                    |ui, w| choice(ui, "aspect-detail", w, now, &opts),
                );
            }
        }
        // La vista: líneas, y en 3D proyección, caja de sección y aspecto.
        block(
            ui,
            if self.mode == ViewMode::ThreeD {
                "Vista 3D"
            } else {
                "Líneas"
            },
        );
        ui.horizontal_wrapped(|ui| {
            if matches!(self.mode, ViewMode::Plan | ViewMode::Section) {
                // The scale is above; here, only how the lines are drawn.
                self.thin_lines_chip(ui);
                if self.mode == ViewMode::Plan && self.view_style.presentation.is_some() {
                    self.presented_chip(ui);
                }
            } else {
                self.view_controls(ui);
            }
        });
        // Luz.
        block(ui, "Luz");
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Sol y sombras…")
                .on_hover_text("Lugar, fecha y hora: sombras en planta, en axonometría y en 3D")
                .clicked()
            {
                self.presentation.sun_open = true;
            }
            let dark = ui.ctx().global_style().visuals.dark_mode;
            if ui
                .button(if dark { "Tema claro" } else { "Tema oscuro" })
                .on_hover_text("Las piezas de la ventana; el papel sigue blanco")
                .clicked()
            {
                self.dark = !dark;
                super::theme::apply(ui.ctx(), self.dark);
            }
        });
    }

    /// Where a change goes, and «Editar a fondo».
    fn aspect_foot(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        let template = if self.mode == ViewMode::Plan {
            self.view_style
                .template
                .and_then(|id| self.ed.model().view_template(id).cloned())
        } else {
            None
        };
        match template {
            Some(t) => {
                let n = self.ed.model().template_followers(t.id);
                ui.label(
                    egui::RichText::new(format!(
                        "Va a la plantilla «{}»: cambia {} vista{}.",
                        t.name,
                        n,
                        if n == 1 { "" } else { "s" }
                    ))
                    .size(12.0)
                    .color(p.text),
                );
                ui.horizontal(|ui| {
                    let only = ui.button("Solo esta vista");
                    super::missions_ui::mark(ui.ctx(), "aspect:only-here", only.rect);
                    if only
                        .on_hover_text("Deja de seguir la plantilla y guarda su aspecto aquí")
                        .clicked()
                    {
                        self.view_style.template = None;
                        self.say(format!(
                            "La vista deja de seguir «{}»: su aspecto es suyo.",
                            t.name
                        ));
                    }
                    self.deep_edit_button(ui);
                });
            }
            None => {
                ui.label(
                    egui::RichText::new("Cambia solo esta vista.")
                        .size(12.0)
                        .color(p.text),
                );
                if matches!(self.mode, ViewMode::Plan | ViewMode::Sheet(_)) {
                    ui.horizontal(|ui| self.deep_edit_button(ui));
                }
            }
        }
    }

    fn deep_edit_button(&mut self, ui: &mut Ui) {
        if ui
            .button("Editar a fondo…")
            .on_hover_text("Plumillas, colores, tramas y transparencias por categoría, capas y estilos de presentación")
            .clicked()
        {
            self.views.vg_open = true;
            self.dock.aspect_at = None;
        }
        if self.mode == ViewMode::Plan
            && ui
                .button("Propiedades…")
                .on_hover_text("Fija el inspector a la derecha: con nada elegido enseña la vista (su planta, cota y acciones)")
                .clicked()
        {
            self.ed.selection.clear();
            self.set_inspector_pinned(true);
            self.dock.aspect_at = None;
        }
    }

    /// The button of the top bar: opens or closes the panel under it.
    pub(super) fn aspect_button(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        let open = self.dock.aspect_at.is_some();
        let r = ui.add(
            egui::Button::new(egui::RichText::new("Aspecto").size(12.0).color(if open {
                p.accent
            } else {
                p.text
            }))
            .fill(if open {
                p.accent_soft
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::new(1.0, if open { p.accent } else { p.line })),
        );
        super::missions_ui::mark(ui.ctx(), "bar:Aspecto", r.rect);
        self.dock.aspect_button = Some(r.rect);
        if r.on_hover_text(
            "Todo lo de cómo se ve esta vista: estilo, qué se ve, escala y corte, luz",
        )
        .clicked()
        {
            self.toggle_aspect(ui.min_rect());
        }
    }

    /// Opens or closes the panel.
    pub(super) fn toggle_aspect(&mut self, under: Rect) {
        self.dock.aspect_at = match self.dock.aspect_at {
            Some(_) => None,
            None => {
                let b = self.dock.aspect_button.unwrap_or(under);
                Some(Pos2::new(b.left() - 12.0, b.bottom() + 14.0))
            }
        };
    }
}

/// The title of a block of the panel.
fn block(ui: &mut Ui, title: &str) {
    let p = Palette::current(ui.ctx());
    ui.add_space(8.0);
    let (r, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), egui::Sense::hover());
    ui.painter().text(
        r.left_center(),
        Align2::LEFT_CENTER,
        title.to_uppercase(),
        strong_font(10.5),
        p.muted,
    );
    ui.painter().hline(
        (r.left() + 6.0 + title.len() as f32 * 7.5)..=r.right(),
        r.center().y,
        Stroke::new(1.0, p.line),
    );
}
