//! The navigator (ArchiCAD's) or project browser (Revit's): the views of
//! the project, its sheets, and what the model is made of — each type
//! with how many elements use it, the unit of measurement.
//!
//! Clic on a view opens it in a tab. Clic on a type selects its elements
//! on the current level; double clic (or the context menu) edits it.

use archisim_core::LevelId;
use eframe::egui::{self, collapsing_header::CollapsingState, Align2, Pos2, Rect, Sense, Ui, Vec2};

use super::icons::{self, Icon};
use super::tabs::TabKind;
use super::theme::Palette;
use super::widgets::{list_row, strong_font};
use super::*;

/// What the context menu of a view or sheet in the navigator asked for.
pub(super) enum RowAct {
    Rename(String),
    Delete,
}

/// The context menu of a row of the navigator: a name to edit with
/// «Renombrar», and «Borrar …» (`what`: "vista", "plano"…).
pub(super) fn row_menu(
    ui: &mut Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    delete: &str,
) -> Option<RowAct> {
    let mut act = None;
    let edit_id = egui::Id::unique(("nav-rename", key));
    let mut text: String = ui
        .ctx()
        .data(|d| d.get_temp(edit_id))
        .unwrap_or_else(|| name.to_string());
    ui.label("Nombre:");
    let resp = ui.text_edit_singleline(&mut text);
    ui.ctx().data_mut(|d| d.insert_temp(edit_id, text.clone()));
    if (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
        || ui.button("Renombrar").clicked()
    {
        act = Some(RowAct::Rename(text.trim().to_string()));
        ui.ctx().data_mut(|d| d.remove_temp::<String>(edit_id));
        ui.close();
    }
    ui.separator();
    if ui.button(delete).clicked() {
        act = Some(RowAct::Delete);
        ui.ctx().data_mut(|d| d.remove_temp::<String>(edit_id));
        ui.close();
    }
    act
}

/// A type row of the model tree.
/// The navigator's categories, each with its rows of types.
pub(super) type TypeRows = Vec<(&'static str, Icon, Vec<TypeRow>)>;

pub(super) struct TypeRow {
    /// Doors, windows and objects: the type, to save it in the library.
    family_type: Option<archisim_core::FamilyTypeRef>,
    /// Walls and slabs: the type, to save it in the library.
    layered: Option<archisim_core::LayeredRef>,
    /// Doors, windows and objects: their family, to group them by it.
    group: Option<String>,
    /// Where the type is edited (columns and beams: in Propiedades).
    tab: Option<TypesTab>,
    id: u64,
    badge: Option<String>,
    name: String,
    /// Elements of this type in the whole project and on the level.
    count: usize,
    here: Vec<Element>,
    /// The same in the whole project (every level), when it is not `here`.
    all: Vec<Element>,
    /// Shown instead of the count (the area of a room).
    value: Option<String>,
}

/// Rows grouped by family (stable: within a family, as they came).
trait SortedByFamily {
    fn by_family(self) -> Self;
}

impl SortedByFamily for Vec<TypeRow> {
    fn by_family(mut self) -> Self {
        self.sort_by(|a, b| a.group.cmp(&b.group));
        self
    }
}

impl ArchiSimApp {
    pub(super) fn navigator(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        // Two tabs of text, as Synaps: the model (what is built) and the
        // project (its views, sheets and tables); the fold on the right.
        let mut tab = self.nav_tab;
        ui.horizontal(|ui| {
            let w = ui.available_width() - 28.0;
            super::widgets::text_tabs(
                ui,
                "navigator-tab",
                &mut tab,
                &[
                    (
                        NavTab::Model,
                        "Modelo",
                        "Lo construido, por tipos, con el número de elementos",
                    ),
                    (
                        NavTab::Project,
                        "Proyecto",
                        "Plantas, vistas, secciones, alzados, planos y tablas",
                    ),
                ],
                w,
            );
            if super::fold_button(ui, super::icons::Icon::ChevronRight, "Plegar el navegador") {
                self.show_navigator = false;
            }
        });
        self.nav_tab = tab;
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("navigator")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                match self.nav_tab {
                    NavTab::Project => {
                        crate::profile::time("navegador: vistas", || self.nav_views(ui));
                        crate::profile::time("navegador: planos", || self.nav_sheets(ui));
                        nav_section(ui, "nav-tables", "TABLAS", |ui| {
                            crate::profile::time("navegador: tablas", || self.nav_table_rows(ui))
                        });
                        crate::profile::time("navegador: módulos", || self.nav_modules(ui));
                    }
                    NavTab::Model => {
                        nav_section(ui, "nav-disciplines", "DISCIPLINAS", |ui| {
                            crate::profile::time("navegador: disciplinas", || {
                                self.nav_disciplines(ui)
                            })
                        });
                        crate::profile::time("navegador: modelo", || self.nav_model(ui));
                    }
                }
                ui.add_space(6.0);
            });
    }

    pub(super) fn nav_views(&mut self, ui: &mut Ui) {
        /// A saved view of a level: id, name and whether it is a ceiling plan.
        type SavedRow = (archisim_core::PlanViewId, String, bool);
        let levels: Vec<(LevelId, String, f64)> = self
            .ed
            .model()
            .levels()
            .iter()
            .rev()
            .map(|l| (l.id, l.name.clone(), l.elevation))
            .collect();
        let active = self.tabs.get(self.active_tab).map(|t| t.kind);
        let active_saved = self.active_saved();
        let saved_views: Vec<(LevelId, Vec<SavedRow>)> = levels
            .iter()
            .map(|(l, _, _)| {
                (
                    *l,
                    self.ed
                        .model()
                        .plan_views_of(*l)
                        .into_iter()
                        .map(|v| {
                            (
                                v.id,
                                v.name.clone(),
                                v.kind == archisim_core::PlanKind::Ceiling,
                            )
                        })
                        .collect(),
                )
            })
            .collect();
        let mut open_saved = None;
        let mut duplicate: Option<(LevelId, archisim_core::PlanKind)> = None;
        let mut delete_view = None;
        let mut rename_view: Option<(archisim_core::PlanViewId, String)> = None;
        let mut open = None;
        let mut beside: Option<TabKind> = None;
        let mut levels_dialog = false;
        let mut new_level_at: Option<egui::Rect> = None;
        let mut make_elevations = false;
        let mut sections: Vec<(archisim_core::SectionId, String, bool, String)> = self
            .ed
            .model()
            .sections()
            .map(|s| {
                (
                    s.id,
                    s.title(),
                    s.kind == archisim_core::SectionKind::Elevation,
                    s.name.clone(),
                )
            })
            .collect();
        // Sections first, then elevations, each by name.
        sections.sort_by(|a, b| a.2.cmp(&b.2).then(a.1.cmp(&b.1)));
        let mut section_act: Option<(archisim_core::SectionId, RowAct)> = None;
        nav_section(ui, "nav-views", "VISTAS", |ui| {
            sub_header(ui, "Plantas", Some(("Plantas…", &mut levels_dialog)));
            for (i, (id, name, elevation)) in levels.iter().enumerate() {
                let kind = TabKind::Plan(*id);
                let r = super::widgets::list_row_draggable(
                    ui,
                    Some(Icon::Plan),
                    None,
                    name,
                    &fmt_level(*elevation),
                    active == Some(kind) && active_saved.is_none(),
                    10.0,
                )
                .on_hover_text("Abrir la planta; arrástrala a un plano para colocarla a su escala. Clic derecho: guardar una vista de ella");
                // The missions point at the lowest level, and at the top
                // one for «abre la planta nueva».
                if i + 1 == levels.len() {
                    super::missions_ui::mark(ui.ctx(), "nav:planta", r.rect);
                }
                if i == 0 && levels.len() > 1 {
                    super::missions_ui::mark(ui.ctx(), "nav:planta-alta", r.rect);
                }
                if r.clicked() {
                    if ui.input(|i| i.modifiers.command) {
                        beside = Some(kind);
                    } else {
                        open = Some(kind);
                    }
                }
                super::sheet_drop::drag_source(ui, &r, super::sheet_drop::Drop::Level(*id), name);
                r.context_menu(|ui| {
                    if ui
                        .button("Abrir al lado")
                        .on_hover_text("Junto a la vista en la que trabajas (también Ctrl + clic)")
                        .clicked()
                    {
                        beside = Some(kind);
                        ui.close();
                    }
                    if ui.button("Guardar una vista de esta planta").clicked() {
                        duplicate = Some((*id, archisim_core::PlanKind::Floor));
                        ui.close();
                    }
                    if ui.button("Planta de techos").clicked() {
                        duplicate = Some((*id, archisim_core::PlanKind::Ceiling));
                        ui.close();
                    }
                });
                // Its saved views, under it.
                let views = saved_views
                    .iter()
                    .find(|(l, _)| l == id)
                    .map(|(_, v)| v.as_slice())
                    .unwrap_or(&[]);
                for (vid, vname, ceiling) in views {
                    let r = super::widgets::list_row_draggable(
                        ui,
                        Some(Icon::Plan),
                        None,
                        vname,
                        if *ceiling { "techos" } else { "" },
                        active_saved == Some(*vid),
                        26.0,
                    )
                    .on_hover_text("Vista guardada: su escala, plano de corte y gráficos. Clic derecho: renombrar o borrar");
                    super::missions_ui::mark(ui.ctx(), format!("nav:view:{vname}"), r.rect);
                    if r.clicked() {
                        open_saved = Some(*vid);
                    }
                    super::sheet_drop::drag_source(
                        ui,
                        &r,
                        super::sheet_drop::Drop::View(*vid),
                        vname,
                    );
                    r.context_menu(|ui| {
                        match row_menu(ui, ("view", vid.0), vname, "Borrar vista") {
                            Some(RowAct::Rename(n)) => rename_view = Some((*vid, n)),
                            Some(RowAct::Delete) => delete_view = Some(*vid),
                            None => {}
                        }
                    });
                }
            }
            // A new level, in a bubble beside this button.
            let r = ui.add(
                egui::Button::new(
                    egui::RichText::new("+ Añadir planta")
                        .color(super::theme::Palette::current(ui.ctx()).accent),
                )
                .frame(false),
            );
            super::missions_ui::mark(ui.ctx(), "button:Añadir planta", r.rect);
            if r.clicked() {
                new_level_at = Some(r.rect);
            }
            sub_header(ui, "3D", None);
            let r = super::widgets::list_row_draggable(
                ui,
                Some(Icon::ThreeD),
                None,
                "Vista 3D",
                "F3",
                active == Some(TabKind::ThreeD),
                10.0,
            )
            .on_hover_text("Abrir la vista 3D; arrástrala a un plano para colocar una axonometría desde donde la miras");
            super::missions_ui::mark(ui.ctx(), "nav:Vista 3D", r.rect);
            if r.clicked() {
                open = Some(TabKind::ThreeD);
            }
            super::sheet_drop::drag_source(ui, &r, super::sheet_drop::Drop::ThreeD, "La vista 3D");
            // The saved cameras (Presentación › Cámara).
            if self.ed.model().cameras().next().is_some() {
                sub_header(ui, "Cámaras", None);
                self.cameras_rows(ui);
            }
            sub_header(
                ui,
                "Secciones y alzados",
                Some(("Crear alzados", &mut make_elevations)),
            );
            if sections.is_empty() {
                later_row(
                    ui,
                    Icon::Section,
                    "Herramienta Sección (S) o «Crear alzados»",
                );
            }
            for (id, title, elevation, raw) in &sections {
                let kind = TabKind::Section(*id);
                let r = super::widgets::list_row_draggable(
                    ui,
                    Some(if *elevation {
                        Icon::Elevation
                    } else {
                        Icon::Section
                    }),
                    None,
                    title,
                    "",
                    active == Some(kind),
                    10.0,
                )
                .on_hover_text("Abrir la vista; arrástrala a un plano para colocarla a su escala. Clic derecho: renombrar o borrar");
                if r.clicked() {
                    if ui.input(|i| i.modifiers.command) {
                        beside = Some(kind);
                    } else {
                        open = Some(kind);
                    }
                }
                super::sheet_drop::drag_source(
                    ui,
                    &r,
                    super::sheet_drop::Drop::Section(*id),
                    title,
                );
                let delete = if *elevation {
                    "Borrar alzado"
                } else {
                    "Borrar sección"
                };
                r.context_menu(|ui| {
                    if ui
                        .button("Abrir al lado")
                        .on_hover_text("Junto a la vista en la que trabajas (también Ctrl + clic)")
                        .clicked()
                    {
                        beside = Some(kind);
                        ui.close();
                    }
                    ui.separator();
                    if let Some(a) = row_menu(ui, ("section", id.0), raw, delete) {
                        section_act = Some((*id, a));
                    }
                });
            }
        });
        if levels_dialog {
            self.show_levels = true;
        }
        if let Some(at) = new_level_at {
            self.open_new_level(at);
        }
        if let Some(id) = open_saved {
            self.open_saved_view(id);
        }
        if let Some((level, kind)) = duplicate {
            self.open_view(TabKind::Plan(level));
            self.duplicate_view(kind);
        }
        if let Some((id, name)) = rename_view {
            self.rename_view(id, &name);
        }
        if let Some(id) = delete_view {
            self.delete_view(id);
        }
        if make_elevations {
            self.create_elevations();
        }
        match section_act {
            Some((id, RowAct::Rename(n))) => {
                let r = self.ed.rename_section(id, &n);
                self.report(r, "Vista renombrada.");
            }
            Some((id, RowAct::Delete)) => {
                let r = self.ed.remove_section(id);
                self.report(r, "Vista borrada, también de los planos donde estaba.");
            }
            None => {}
        }
        if let Some(kind) = beside {
            self.open_beside(kind);
        }
        if let Some(kind) = open {
            self.open_view(kind);
        }
    }

    pub(super) fn nav_sheets(&mut self, ui: &mut Ui) {
        let active = self.tabs.get(self.active_tab).map(|t| t.kind);
        let mut new = false;
        let mut new_drafting = false;
        let mut presentation = false;
        let mut open = None;
        let mut drafting_act: Option<(archisim_core::DraftViewId, RowAct)> = None;
        let mut carpentry = false;
        nav_section(ui, "nav-sheets", "PLANOS", |ui| {
            sub_header(ui, "Planos", Some(("+ Nuevo plano", &mut new)));
            open = self.nav_sheet_rows(ui, active);
            // Views only for drawing (E7): details, diagrams.
            sub_header(
                ui,
                "Vistas de dibujo",
                Some(("+ Nueva vista de dibujo", &mut new_drafting)),
            );
            let views: Vec<(archisim_core::DraftViewId, String, f64)> = self
                .ed
                .model()
                .draft_views()
                .iter()
                .map(|v| (v.id, v.name.clone(), v.scale))
                .collect();
            if views.is_empty() {
                later_row(ui, Icon::Sheet, "Detalles y esquemas, o un DXF de calco");
            }
            for (id, name, scale) in &views {
                let kind = TabKind::Drafting(*id);
                let r = super::widgets::list_row_draggable(
                    ui,
                    Some(Icon::Sheet),
                    None,
                    name,
                    &format!("1:{scale}"),
                    active == Some(kind),
                    10.0,
                )
                .on_hover_text(
                    "Abrir la vista de dibujo; arrástrala a un plano para colocarla a su escala. Clic derecho: renombrar o borrar",
                );
                if r.clicked() {
                    open = Some(kind);
                }
                super::sheet_drop::drag_source(
                    ui,
                    &r,
                    super::sheet_drop::Drop::Drafting(*id),
                    name,
                );
                r.context_menu(|ui| {
                    if let Some(a) =
                        row_menu(ui, ("drafting", id.0), name, "Borrar vista de dibujo")
                    {
                        drafting_act = Some((*id, a));
                    }
                });
            }
            if ui
                .small_button("+ Plano de carpinterías")
                .on_hover_text("Planos A3 con cada tipo de puerta y ventana del proyecto: su alzado desde fuera con medidas, su sección y sus datos (apertura, carpintería, antepecho, unidades y situación), que siguen al modelo")
                .clicked()
            {
                carpentry = true;
            }
            if ui
                .small_button("+ Plano de presentación")
                .on_hover_text("Lámina A3 de la planta activa: título, planta, 3D, sección, superficies y recorrido solar, en el estilo de la vista")
                .clicked()
            {
                presentation = true;
            }
        });
        if new {
            self.new_sheet();
        }
        if new_drafting {
            self.new_drafting_view();
        }
        if presentation {
            self.new_presentation_sheet();
        }
        if carpentry {
            match self.ed.transact("Plano de carpinterías", |m| {
                archisim_plan::carpentry::add_carpentry_sheets(m)
            }) {
                Ok(sheets) if sheets.is_empty() => {
                    self.say("El proyecto no tiene tipos de puerta ni de ventana.")
                }
                Ok(sheets) => {
                    let n = sheets.len();
                    self.say(format!(
                        "{n} {} de carpinterías: cada tipo con su alzado, su sección y sus datos.",
                        if n == 1 { "plano" } else { "planos" }
                    ));
                    if let Some(s) = sheets.first() {
                        self.open_view(TabKind::Sheet(*s));
                    }
                }
                Err(e) => self.complain(format!("No se pudo hacer el plano: {e}.")),
            }
        }
        match drafting_act {
            Some((id, RowAct::Rename(n))) => {
                let r = match self.ed.model().draft_view(id).cloned() {
                    Some(mut v) if !n.is_empty() => {
                        v.name = n;
                        self.ed
                            .transact("Renombrar vista de dibujo", |m| m.set_drafting_view(v))
                    }
                    _ => Err("la vista necesita un nombre".into()),
                };
                self.report(r, "Vista renombrada.");
            }
            Some((id, RowAct::Delete)) => {
                let r = self.ed.transact("Borrar vista de dibujo", |m| {
                    m.remove_draft_view(id).map(drop)
                });
                self.report(
                    r,
                    "Vista de dibujo borrada, también de los planos donde estaba.",
                );
            }
            None => {}
        }
        if let Some(kind) = open {
            self.open_view(kind);
        }
    }

    fn type_rows(&self) -> TypeRows {
        let m = self.ed.model();
        let on_level = crate::pick::elements_on_level(m, self.ed.level);
        let walls = m
            .wall_types()
            .map(|t| {
                let here: Vec<Element> = on_level
                    .iter()
                    .copied()
                    .filter(|e| matches!(e, Element::Wall(w) if m.wall(*w).is_some_and(|w| w.wall_type == t.id)))
                    .collect();
                TypeRow {
                    tab: Some(TypesTab::Walls),
                    id: t.id.0,
                    badge: None,
                    name: t.name.clone(),
                    count: m.walls().filter(|w| w.wall_type == t.id).count(),
                    here,
                    all: m.walls().filter(|w| w.wall_type == t.id).map(|w| Element::Wall(w.id)).collect(),
                    value: None,
                    family_type: None,
                    layered: Some(archisim_core::LayeredRef::Wall(t.id)),
                    group: None,
                }
            })
            .collect();
        let slabs = m
            .slab_types()
            .map(|t| {
                let here: Vec<Element> = on_level
                    .iter()
                    .copied()
                    .filter(|e| matches!(e, Element::Slab(s) if m.slab(*s).is_some_and(|s| s.slab_type == t.id)))
                    .collect();
                TypeRow {
                    tab: Some(TypesTab::Slabs),
                    id: t.id.0,
                    badge: None,
                    name: t.name.clone(),
                    count: m.slabs().filter(|s| s.slab_type == t.id).count(),
                    here,
                    all: m.slabs().filter(|s| s.slab_type == t.id).map(|s| Element::Slab(s.id)).collect(),
                    value: None,
                    family_type: None,
                    layered: Some(archisim_core::LayeredRef::Slab(t.id)),
                    group: None,
                }
            })
            .collect();
        let openings = |door: bool| -> Vec<TypeRow> {
            m.opening_types()
                .filter(|t| t.is_door() == door)
                .map(|t| {
                    let here: Vec<Element> = on_level
                        .iter()
                        .copied()
                        .filter(|e| matches!(e, Element::Opening(o) if m.opening(*o).is_some_and(|o| o.opening_type == t.id)))
                        .collect();
                    TypeRow {
                        tab: Some(if door {
                            TypesTab::Doors
                        } else {
                            TypesTab::Windows
                        }),
                        id: t.id.0,
                        badge: (!t.mark.is_empty()).then(|| t.mark.clone()),
                        name: t.name.clone(),
                        count: m.openings().filter(|o| o.opening_type == t.id).count(),
                        here,
                        all: m.openings().filter(|o| o.opening_type == t.id).map(|o| Element::Opening(o.id)).collect(),
                        value: None,
                        family_type: Some(archisim_core::FamilyTypeRef::Opening(t.id)),
                        layered: None,
                        group: m.family(t.family).map(|f| f.name().to_string()),
                    }
                })
                .collect::<Vec<TypeRow>>()
                .by_family()
        };
        let members = |usage: archisim_core::MemberUsage| -> Vec<TypeRow> {
            m.member_types()
                .filter(|t| t.usage == usage)
                .map(|t| {
                    let here: Vec<Element> = on_level
                        .iter()
                        .copied()
                        .filter(|e| {
                            crate::pick::type_of(m, *e) == Some(crate::pick::TypeOf::Member(t.id))
                        })
                        .collect();
                    TypeRow {
                        tab: None,
                        id: t.id.0,
                        badge: None,
                        name: t.name.clone(),
                        count: m.member_type_users(t.id),
                        here,
                        all: m
                            .levels()
                            .iter()
                            .flat_map(|l| {
                                crate::pick::of_type_on_level(
                                    m,
                                    l.id,
                                    crate::pick::TypeOf::Member(t.id),
                                )
                            })
                            .collect(),
                        value: None,
                        family_type: None,
                        layered: None,
                        group: None,
                    }
                })
                .collect()
        };
        // Stairs, each with its steps.
        let stairs = m
            .stairs()
            .map(|s| {
                let l = s.layout();
                TypeRow {
                    tab: None,
                    id: s.id.0,
                    badge: None,
                    name: format!("Escalera {}", s.id.0),
                    count: 1,
                    here: if s.level == self.ed.level {
                        vec![Element::Stair(s.id)]
                    } else {
                        Vec::new()
                    },
                    all: Vec::new(),
                    value: Some(format!("{} tabicas", l.risers())),
                    family_type: None,
                    layered: None,
                    group: None,
                }
            })
            .collect();
        // Curtain walls and railings, one row each with their length.
        let curtains = m
            .curtain_walls()
            .map(|c| TypeRow {
                tab: None,
                id: c.id.0,
                badge: None,
                name: format!("Muro cortina {}", c.id.0),
                count: 1,
                here: if c.level == self.ed.level {
                    vec![Element::CurtainWall(c.id)]
                } else {
                    Vec::new()
                },
                all: Vec::new(),
                value: Some(format!("{} m", fmt_m(c.length()))),
                family_type: None,
                layered: None,
                group: None,
            })
            .collect();
        let railings = m
            .railings()
            .map(|r| TypeRow {
                tab: None,
                id: r.id.0,
                badge: None,
                name: format!("Barandilla {}", r.id.0),
                count: 1,
                here: if r.level == self.ed.level {
                    vec![Element::Railing(r.id)]
                } else {
                    Vec::new()
                },
                all: Vec::new(),
                value: Some(format!("{} m", fmt_m(r.length()))),
                family_type: None,
                layered: None,
                group: None,
            })
            .collect();
        // Objects, by type.
        let objects = m
            .object_types()
            .filter(|t| m.object_type_users(t.id) > 0 && !m.is_railing_type(t.id))
            .map(|t| TypeRow {
                tab: None,
                id: t.id.0,
                badge: None,
                name: t.name.clone(),
                count: m.object_type_users(t.id),
                here: m
                    .objects_on_level(self.ed.level)
                    .filter(|o| o.object_type == t.id)
                    .map(|o| Element::Object(o.id))
                    .collect(),
                all: m
                    .objects()
                    .filter(|o| o.object_type == t.id)
                    .map(|o| Element::Object(o.id))
                    .collect(),
                value: None,
                family_type: Some(archisim_core::FamilyTypeRef::Object(t.id)),
                layered: None,
                group: m.family(t.family).map(|f| f.name().to_string()),
            })
            .collect::<Vec<TypeRow>>()
            .by_family();
        // Roofs, by type.
        let roofs = m
            .slab_types()
            .filter(|t| m.roofs().any(|r| r.roof_type == t.id))
            .map(|t| TypeRow {
                tab: Some(TypesTab::Slabs),
                id: t.id.0,
                badge: None,
                name: t.name.clone(),
                count: m.roofs().filter(|r| r.roof_type == t.id).count(),
                here: m
                    .roofs_on_level(self.ed.level)
                    .filter(|r| r.roof_type == t.id)
                    .map(|r| Element::Roof(r.id))
                    .collect(),
                all: m
                    .roofs()
                    .filter(|r| r.roof_type == t.id)
                    .map(|r| Element::Roof(r.id))
                    .collect(),
                value: None,
                family_type: None,
                layered: None,
                group: None,
            })
            .collect();
        // Rooms of the active level, by number, with their usable area.
        let mut rooms: Vec<&archisim_core::Room> = m.rooms_on_level(self.ed.level).collect();
        rooms.sort_by(|a, b| a.number.cmp(&b.number).then(a.name.cmp(&b.name)));
        let rooms = rooms
            .into_iter()
            .map(|s| TypeRow {
                tab: None,
                id: s.id.0,
                badge: (!s.number.is_empty()).then(|| s.number.clone()),
                name: s.name.clone(),
                count: 1,
                here: vec![Element::Room(s.id)],
                all: Vec::new(),
                value: Some(fmt_area(s.area())),
                family_type: None,
                layered: None,
                group: None,
            })
            .collect();
        vec![
            ("Locales (planta)", Icon::Room, rooms),
            ("Muros", Icon::Wall, walls),
            (
                "Pilares",
                Icon::Column,
                members(archisim_core::MemberUsage::Column),
            ),
            (
                "Vigas",
                Icon::Beam,
                members(archisim_core::MemberUsage::Beam),
            ),
            ("Forjados", Icon::Slab, slabs),
            ("Cubiertas", Icon::Roof, roofs),
            ("Escaleras", Icon::Stair, stairs),
            ("Muros cortina", Icon::CurtainWall, curtains),
            ("Barandillas", Icon::Railing, railings),
            ("Objetos", Icon::Object, objects),
            ("Puertas", Icon::Door, openings(true)),
            ("Ventanas", Icon::Window, openings(false)),
        ]
    }

    pub(super) fn nav_model(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        // Counted once per change of the model or the level: counting the
        // elements of every type at every frame took most of a big
        // project's frame.
        let key = (self.ed.revision(), self.ed.level);
        let categories = match &self.nav_rows {
            Some((k, rows)) if *k == key => rows.clone(),
            _ => {
                let rows = std::rc::Rc::new(crate::profile::time("navegador: tipos", || {
                    self.type_rows()
                }));
                self.nav_rows = Some((key, rows.clone()));
                rows
            }
        };
        let materials = self.ed.model().materials().count();
        let mut select: Option<(Vec<Element>, String)> = None;
        let mut select_all: Option<(Vec<Element>, String)> = None;
        let mut edit: Option<(Option<TypesTab>, u64, Vec<Element>)> = None;
        let mut show_types = None;
        let mut to_library = None;
        let mut layered_to_library = None;
        let mut open_library = false;
        nav_section(ui, "nav-model", "MODELO", |ui| {
            for (name, icon, rows) in categories.iter() {
                let total: usize = rows.iter().map(|r| r.count).sum();
                let id = ui.make_persistent_id(("nav-cat", *name));
                let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
                let open = state.is_open();
                let header = category_row(ui, *icon, name, total, open);
                if header.clicked() {
                    state.toggle(ui);
                }
                state.show_body_unindented(ui, |ui| {
                    let mut last_group: Option<&str> = None;
                    for r in rows {
                        if let Some(g) = r.group.as_deref() {
                            if last_group != Some(g) {
                                ui.horizontal(|ui| {
                                    ui.add_space(22.0);
                                    ui.label(
                                        egui::RichText::new(g)
                                            .size(11.0)
                                            .color(p.muted),
                                    );
                                });
                                last_group = Some(g);
                            }
                        }
                        let resp = list_row(
                            ui,
                            None,
                            r.badge.as_deref(),
                            &r.name,
                            &r.value.clone().unwrap_or_else(|| r.count.to_string()),
                            false,
                            26.0,
                        );
                        let resp = resp.on_hover_text(format!(
                            "{} en el proyecto · {} en esta planta\nClic: seleccionarlos en la planta · doble clic: editar el tipo",
                            r.count,
                            r.here.len()
                        ));
                        if resp.double_clicked() {
                            edit = Some((r.tab, r.id, r.here.clone()));
                        } else if resp.clicked() {
                            select = Some((r.here.clone(), r.name.clone()));
                        }
                        resp.context_menu(|ui| {
                            if ui
                                .button(format!("Seleccionar los {} de esta planta", r.here.len()))
                                .clicked()
                            {
                                select = Some((r.here.clone(), r.name.clone()));
                                ui.close();
                            }
                            if r.all.len() > r.here.len()
                                && ui
                                    .button(format!("Seleccionar los {} de todo el proyecto", r.all.len()))
                                    .on_hover_text("En todas las plantas: Propiedades los cambia todos a la vez")
                                    .clicked()
                            {
                                select_all = Some((r.all.clone(), r.name.clone()));
                                ui.close();
                            }
                            if ui.button("✎ Editar tipo…").clicked() {
                                edit = Some((r.tab, r.id, r.here.clone()));
                                ui.close();
                            }
                            if let Some(t) = r.layered {
                                if ui
                                    .button("Guardar en la biblioteca")
                                    .on_hover_text("Llevar el tipo, con sus capas y sus materiales, a la carpeta de la biblioteca (Muros.astipos o Forjados.astipos) para usarlo en otros proyectos")
                                    .clicked()
                                {
                                    layered_to_library = Some(t);
                                    ui.close();
                                }
                            }
                            if let Some(t) = r.family_type {
                                if ui
                                    .button("Guardar en la biblioteca")
                                    .on_hover_text("Llevar el tipo, con su familia y sus materiales, a la carpeta de la biblioteca para usarlo en otros proyectos")
                                    .clicked()
                                {
                                    to_library = Some(t);
                                    ui.close();
                                }
                            }
                        });
                    }
                });
            }
            let r = list_row(
                ui,
                Some(Icon::Hatch),
                None,
                "Materiales",
                &materials.to_string(),
                false,
                0.0,
            )
            .on_hover_text("Abrir los materiales de construcción");
            if r.clicked() {
                show_types = Some(TypesTab::Materials);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                if ui
                    .button("Tipos y materiales…")
                    .on_hover_text("Multicapas, tipos de puerta y ventana, materiales")
                    .clicked()
                {
                    show_types = Some(TypesTab::Walls);
                }
                if ui
                    .button("Biblioteca…")
                    .on_hover_text("Cargar tipos de otros proyectos, actualizar familias, purgar tipos sin usar")
                    .clicked()
                {
                    open_library = true;
                }
            });
        });
        if let Some((found, name)) = select {
            let n = found.len();
            self.set_tool(Tool::Arrow);
            self.show_plan();
            self.ed.selection = found.into_iter().collect();
            if n == 0 {
                self.say(format!("No hay elementos «{name}» en esta planta."));
            } else {
                self.say(format!(
                    "Seleccionados {n} elementos «{name}» en la planta."
                ));
            }
        }
        if let Some((found, name)) = select_all {
            let n = found.len();
            let on_level = crate::pick::elements_on_level(self.ed.model(), self.ed.level);
            let here = found.iter().filter(|e| on_level.contains(e)).count();
            self.set_tool(Tool::Arrow);
            self.show_plan();
            self.ed.selection = found.into_iter().collect();
            self.say(format!(
                "Seleccionados {n} elementos «{name}» en todo el proyecto ({here} en esta planta): lo que cambies en Propiedades se aplica a todos."
            ));
        }
        match edit {
            Some((Some(tab), id, _)) => self.edit_type(tab, id),
            Some((None, _, here)) => {
                // Columns and beams: their type is edited in Propiedades.
                self.set_tool(Tool::Arrow);
                self.show_plan();
                let n = here.len();
                self.ed.selection = here.into_iter().collect();
                self.say(if n == 0 {
                    "No hay elementos de este tipo en esta planta: elige la herramienta Pilar o Viga para editar el tipo en Propiedades.".to_string()
                } else {
                    format!("{n} seleccionados: la sección y el material del tipo están en Propiedades → Tipo.")
                });
            }
            None => {}
        }
        if let Some(t) = to_library {
            self.save_type_to_library(t);
        }
        if let Some(t) = layered_to_library {
            self.save_layered_to_library(t);
        }
        if open_library {
            self.library.open = true;
        }
        if let Some(tab) = show_types {
            self.types.tab = tab;
            self.types.open = true;
        }
    }
}

/// A top-level section of the navigator (VISTAS, PLANOS, MODELO).
pub(super) fn nav_section_pub(ui: &mut Ui, id: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    nav_section(ui, id, title, add)
}

pub(super) fn nav_section(ui: &mut Ui, id: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    let p = Palette::current(ui.ctx());
    let id = ui.make_persistent_id(id);
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, true);
    ui.add_space(6.0);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
    let chevron = if state.is_open() {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let fg = if resp.hovered() { p.text } else { p.muted };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 8.0, rect.center().y),
            Vec2::splat(11.0),
        ),
        chevron,
        fg,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        strong_font(10.5),
        fg,
    );
    if resp.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, add);
}

/// A small heading inside a section ("Plantas"), with an optional button.
fn sub_header(ui: &mut Ui, title: &str, button: Option<(&str, &mut bool)>) {
    let p = Palette::current(ui.ctx());
    let hint = if title == "Plantas" {
        "Añadir, renombrar, cambiar la cota o borrar plantas"
    } else if title == "Planos" {
        "Crear un plano (A1 apaisado) y abrirlo"
    } else if title == "Vistas de dibujo" {
        "Una vista solo de dibujo (un detalle, un esquema) a 1:20; se coloca en los planos"
    } else if title == "Cámaras" {
        "Los puntos de vista guardados del 3D (Presentación › Cámara)"
    } else {
        "Los cuatro alzados alrededor del edificio (los que falten)"
    };
    ui.horizontal(|ui| {
        ui.set_min_height(22.0);
        ui.add_space(10.0);
        ui.label(egui::RichText::new(title).small().color(p.muted));
        if let Some((text, clicked)) = button {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.small_button(text).on_hover_text(hint);
                super::missions_ui::mark(ui.ctx(), format!("button:{text}"), r.rect);
                if r.clicked() {
                    *clicked = true;
                }
            });
        }
    });
}

/// A faint row for what is still to come.
fn later_row(ui: &mut Ui, icon: Icon, text: &str) {
    let p = Palette::current(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 25.0, rect.center().y),
            Vec2::splat(14.0),
        ),
        icon,
        p.faint,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(11.5),
        p.faint,
    );
}

/// A category of the model tree (Muros, Forjados…) that folds its types.
fn category_row(ui: &mut Ui, icon: Icon, name: &str, count: usize, open: bool) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(6), p.raised);
    }
    let cy = rect.center().y;
    icons::paint(
        ui.painter(),
        Rect::from_center_size(Pos2::new(rect.left() + 8.0, cy), Vec2::splat(10.0)),
        if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        },
        p.muted,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(Pos2::new(rect.left() + 25.0, cy), Vec2::splat(15.0)),
        icon,
        p.text,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 40.0, cy),
        Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(12.5),
        p.text,
    );
    ui.painter().text(
        Pos2::new(rect.right() - 8.0, cy),
        Align2::RIGHT_CENTER,
        count.to_string(),
        egui::FontId::monospace(11.0),
        p.muted,
    );
    resp
}

/// The tabs of the navigator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavTab {
    Model,
    #[default]
    Project,
}
