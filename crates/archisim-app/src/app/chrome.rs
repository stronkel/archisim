//! The bars around the drawing: the top bar (menus, project, quick
//! commands, theme) and the bottom bar (scale, zoom, snaps and display of
//! the active view, cursor position), plus what floats over the drawing:
//! the keys of the next step and the message of the last action.

use super::widgets::SwitchExt as _;
use eframe::egui::{self, FontId, Rect, Sense, Ui, Vec2};

use super::icons::{self, Icon};
use super::tabs::SCALES;
use super::theme::Palette;
use super::widgets::{self, chip, icon_button, strong_font};
use super::*;

/// How long a message stays over the drawing, in seconds (errors longer).
const MESSAGE_SECONDS: f64 = 4.5;
const ERROR_SECONDS: f64 = 9.0;
const FADE_SECONDS: f64 = 0.6;

/// Screen points per paper millimetre at 100 % zoom (96 points per inch).
const POINTS_PER_MM: f64 = 96.0 / 25.4;

impl ArchiSimApp {
    // ---- Top bar ------------------------------------------------------------

    pub(super) fn top_bar(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            // The mark of the application.
            // It opens the start screen: the projects open, the recent
            // ones, new ones.
            let (r, logo) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
            super::logo::paint(ui.painter(), r);
            let name = ui.add(
                egui::Label::new(
                    egui::RichText::new("ArchiSim")
                        .font(strong_font(14.0))
                        .color(p.text),
                )
                .sense(Sense::click()),
            );
            let home = logo | name;
            if home.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if home
                .on_hover_text("Inicio: los proyectos abiertos, los últimos y uno nuevo")
                .clicked()
            {
                self.start.open = true;
                self.start.section = super::start_ui::StartSection::Home;
            }
            ui.add_space(6.0);
            ui.scope(|ui| {
                // Menus as plain words, as in any desktop program.
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
                w.inactive.bg_stroke = egui::Stroke::NONE;
                w.hovered.bg_stroke = egui::Stroke::NONE;
                w.open.bg_stroke = egui::Stroke::NONE;
                ui.spacing_mut().button_padding = Vec2::new(7.0, 4.0);
                self.menus(ui);
            });
            ui.add_space(10.0);
            // Several projects open: one tab each (W9).
            if self.projects.len() > 1 {
                self.project_tabs(ui);
                ui.add_space(8.0);
                self.search_field(ui);
                self.top_bar_right(ui);
                return;
            }
            // Project and file, in the middle.
            let modified = self.ed.is_modified();
            ui.label(
                egui::RichText::new(&self.ed.model().project_name)
                    .font(strong_font(12.5))
                    .color(p.text),
            );
            let file = match &self.team {
                Some(t) => format!(
                    "en equipo · {}",
                    t.session.root.file_name().map_or_else(
                        || t.session.root.display().to_string(),
                        |n| n.to_string_lossy().into_owned()
                    )
                ),
                None => self.ed.display_name(),
            };
            ui.label(
                egui::RichText::new(format!(
                    "{}{}",
                    file,
                    if modified { " · sin guardar" } else { "" }
                ))
                .small()
                .color(if modified { p.accent } else { p.muted }),
            );
            ui.add_space(14.0);
            self.search_field(ui);
            self.top_bar_right(ui);
        });
    }

    /// The right of the top bar: undo, save, deliver, panels, theme and
    /// the switch between Técnica and Maqueta.
    fn top_bar_right(&mut self, ui: &mut Ui) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            self.workspace_switch(ui);
            ui.add_space(8.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            let dark = ui.ctx().global_style().visuals.dark_mode;
            if icon_button(
                ui,
                Icon::Theme,
                if dark { "Tema claro" } else { "Tema oscuro" },
                false,
            )
            .clicked()
            {
                self.dark = !dark;
                theme::apply(ui.ctx(), self.dark);
            }
            if icon_button(
                ui,
                Icon::SidebarRight,
                "Mostrar u ocultar el navegador",
                self.show_navigator,
            )
            .clicked()
            {
                self.show_navigator = !self.show_navigator;
            }
            if icon_button(
                ui,
                Icon::Sidebar,
                "Mostrar u ocultar las propiedades",
                self.show_properties,
            )
            .clicked()
            {
                self.show_properties = !self.show_properties;
            }
            if self.team.is_some() {
                ui.separator();
                self.team_top_bar(ui);
            }
            ui.separator();
            self.deliver_button(ui);
            if icon_button(ui, Icon::Save, "Guardar (Ctrl+S)", false).clicked() {
                self.save_quick();
            }
            let redo = match self.ed.redo_label() {
                Some(l) => format!("Rehacer «{l}» (Ctrl+Y)"),
                None => "Nada que rehacer".into(),
            };
            if widgets::icon_button_sized(
                ui,
                Icon::Redo,
                &redo,
                false,
                Vec2::new(28.0, 26.0),
                self.ed.redo_label().is_some(),
            )
            .clicked()
            {
                self.redo();
            }
            let undo = match self.ed.undo_label() {
                Some(l) => format!("Deshacer «{l}» (Ctrl+Z)"),
                None => "Nada que deshacer".into(),
            };
            if widgets::icon_button_sized(
                ui,
                Icon::Undo,
                &undo,
                false,
                Vec2::new(28.0, 26.0),
                self.ed.undo_label().is_some(),
            )
            .clicked()
            {
                self.undo();
            }
        });
    }

    /// Entregar: every output of the project in one menu (§12.3), the same
    /// orders as in Archivo.
    pub(super) fn deliver_button(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        let button = egui::Button::new(
            egui::RichText::new("      Entregar")
                .font(strong_font(12.0))
                .color(p.accent),
        )
        .stroke(egui::Stroke::new(1.0, p.accent))
        .fill(p.accent_soft);
        let r = ui.add(button).on_hover_text(
            "Todo lo que sale del proyecto: modelo IFC, planos y documentos, mediciones e imágenes",
        );
        super::missions_ui::mark(ui.ctx(), "bar:Entregar", r.rect);
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                r.rect.left_center() + Vec2::new(15.0, 0.0),
                Vec2::splat(14.0),
            ),
            Icon::Export,
            p.accent,
        );
        let on_sheet = matches!(self.mode, ViewMode::Sheet(_));
        let has_sheets = !self.ed.model().sheets().is_empty();
        egui::Popup::menu(&r)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_min_width(290.0);
                let head = |ui: &mut Ui, text: &str| {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(text).size(11.0).strong().color(p.muted));
                };
                head(ui, "Modelo");
                if ui.add(shortcut_button("IFC 4.3…", ".ifc")).clicked() {
                    self.export_ifc(archisim_ifc::Schema::Ifc4x3);
                }
                if ui
                    .add(shortcut_button("IFC4 (compatibilidad)…", ".ifc"))
                    .clicked()
                {
                    self.export_ifc(archisim_ifc::Schema::Ifc4);
                }
                if ui
                    .add(shortcut_button("Modelo analítico de la estructura…", ".ifc"))
                    .on_hover_text("Barras, nudos y apoyos del entramado y de los pilares y vigas, en IFC4 de análisis estructural, para empezar el cálculo en CYPE 3D u otro programa")
                    .clicked()
                {
                    self.export_analytical();
                }
                if ui
                    .add(shortcut_button("Modelo 3D para render…", ".glb"))
                    .clicked()
                {
                    self.export_glb();
                }
                head(ui, "Planos y documentos");
                if crate::platform::WEB {
                    // No dialog to choose the kind in the browser: one
                    // entry each.
                    for (label, ext) in [
                        ("Este plano en PDF…", "pdf"),
                        ("Este plano en DXF…", "dxf"),
                        ("Este plano en imagen…", "png"),
                    ] {
                        if ui
                            .add_enabled(on_sheet, shortcut_button(label, &ext.to_uppercase()))
                            .clicked()
                        {
                            self.export_sheets_as(false, ext);
                        }
                    }
                } else if ui
                    .add_enabled(on_sheet, shortcut_button("Este plano…", "PDF · DXF · SVG"))
                    .clicked()
                {
                    self.export_sheets(false);
                }
                if ui
                    .add_enabled(has_sheets, shortcut_button("Todos los planos…", "PDF"))
                    .clicked()
                {
                    self.export_sheets(true);
                }
                if ui
                    .add(shortcut_button("Plano de carpinterías…", "PDF"))
                    .clicked()
                {
                    self.export_document(crate::documents::Document::Carpentry);
                }
                if ui
                    .add(shortcut_button("Memoria de carpinterías…", "PDF"))
                    .clicked()
                {
                    self.export_document(crate::documents::Document::CarpentryReport);
                }
                if ui
                    .add(shortcut_button("Cuadro de superficies…", "PDF"))
                    .clicked()
                {
                    self.export_document(crate::documents::Document::Areas);
                }
                if ui
                    .add(shortcut_button("Despiece de armaduras…", "PDF"))
                    .clicked()
                {
                    self.export_document(crate::documents::Document::Bars);
                }
                if ui
                    .add(shortcut_button("Despiece de entramados…", "PDF"))
                    .clicked()
                {
                    self.export_document(crate::documents::Document::Framing);
                }
                if ui
                    .add(shortcut_button("Despiece de entramados…", "Excel"))
                    .clicked()
                {
                    self.export_framing_xlsx();
                }
                if ui
                    .add(shortcut_button("Ejes del entramado…", "DXF 3D"))
                    .clicked()
                {
                    self.export_framing_dxf();
                }
                if ui
                    .add(shortcut_button("Fichero de la perfiladora…", "CSV"))
                    .on_hover_text("Cada pieza de los muros con entramado y lo que le hace la máquina: tornillos, cortes de labio, muescas, embutidos, pasatubos y anclajes. Uno en el formato abierto y otro por cada máquina de la carpeta «Formatos de máquina» de la biblioteca")
                    .clicked()
                {
                    self.export_machine_files();
                }
                if ui
                    .add(shortcut_button("Planos de taller del entramado…", "PDF"))
                    .on_hover_text("Una hoja por panel de muro (alzado con las piezas numeradas, planta, cotas, tabla de piezas y vista 3D), una de montaje por planta y la lista de compra con los precios del presupuesto")
                    .clicked()
                {
                    self.export_frame_shop();
                }
                if ui
                    .add(shortcut_button("Anejo de cálculo de la estructura…", "PDF"))
                    .clicked()
                {
                    self.export_calc_report();
                }
                if ui
                    .add(shortcut_button("Planos de estructura…", "PDF"))
                    .clicked()
                {
                    self.export_structure_drawings();
                }
                if ui
                    .add(shortcut_button("Planos de taller de las cajas…", "PDF"))
                    .clicked()
                {
                    self.export_box_drawings();
                }
                if ui
                    .add(shortcut_button("Despiece a mano de las fachadas…", "PDF"))
                    .clicked()
                {
                    self.export_board_drawings();
                }
                if ui
                    .add(shortcut_button("Lista de compra de las cajas…", "CSV"))
                    .clicked()
                {
                    self.export_shopping_list();
                }
                if ui
                    .add(shortcut_button("Fábrica de las cajas…", "PDF, CSV"))
                    .clicked()
                {
                    self.export_factory();
                }
                if ui
                    .add(shortcut_button("Esquema unifilar…", "PDF"))
                    .clicked()
                {
                    self.export_single_line_pdf();
                }
                if ui
                    .add(shortcut_button("Esquemas de fontanería…", "PDF"))
                    .clicked()
                {
                    self.export_water_pdf();
                }
                if ui
                    .add(shortcut_button("Esquemas de saneamiento…", "PDF"))
                    .clicked()
                {
                    self.export_drain_pdf();
                }
                if ui
                    .add(shortcut_button("Esquemas de ventilación…", "PDF"))
                    .clicked()
                {
                    self.export_ventilation_pdf();
                }
                if ui
                    .add(shortcut_button("Memoria de instalaciones…", "PDF"))
                    .clicked()
                {
                    self.export_services_report();
                }
                if ui
                    .add(shortcut_button("Mediciones y presupuesto…", "BC3"))
                    .clicked()
                {
                    self.export_bc3();
                }
                head(ui, "Imágenes");
                if ui.add(shortcut_button("Render…", "PNG")).clicked() {
                    self.render.open = true;
                }
                if ui
                    .add_enabled(
                        self.mode == ViewMode::ThreeD,
                        shortcut_button("Imagen de la vista 3D…", "PNG"),
                    )
                    .clicked()
                {
                    self.export_3d_picture();
                }
            });
    }

    pub(super) fn menus(&mut self, ui: &mut Ui) {
        ui.menu_button("Archivo", |ui| {
            if ui.add(shortcut_button("Nuevo", "Ctrl+N")).clicked() {
                self.guarded(Pending::New);
            }
            if ui
                .button("Nuevo desde plantilla…")
                .on_hover_text("Un proyecto nuevo con las plantas, tipos, materiales, plantillas de vista y planos de una plantilla, o de otro proyecto sin lo dibujado")
                .clicked()
            {
                self.guarded(Pending::FromTemplate(None));
            }
            if ui
                .add(shortcut_button("Abrir…", "Ctrl+O"))
                .on_hover_text("Se abre en una pestaña nueva; el proyecto que ves sigue abierto")
                .clicked()
            {
                self.guarded(Pending::Open(None));
            }
            self.recent_menu(ui);
            if ui
                .button("Cerrar proyecto")
                .on_hover_text("Cierra el proyecto que ves (pregunta si tiene cambios); se ve el de al lado")
                .clicked()
            {
                self.close_project(self.project_here());
            }
            ui.separator();
            if ui.add(shortcut_button("Guardar", "Ctrl+S")).clicked() {
                self.save_quick();
            }
            if ui
                .add(shortcut_button("Guardar como…", "Ctrl+Mayús+S"))
                .clicked()
            {
                self.save(true);
            }
            if ui
                .button("Guardar como plantilla…")
                .on_hover_text("El proyecto sin nada dibujado: sus plantas, tipos, materiales, plantillas de vista, cajetines, planos y tablas, para empezar otros")
                .clicked()
            {
                self.save_as_template();
            }
            ui.separator();
            if ui.button("Importar IFC…").clicked() {
                self.guarded(Pending::Import(None));
            }
            if ui
                .button("Importar modelo 3D (OBJ, glTF, DAE)…")
                .on_hover_text("Un modelo 3D de otro programa o de un fabricante, como tipo de objeto: con sus materiales y texturas, y su contorno en planta")
                .clicked()
            {
                self.pick_mesh();
            }
            if ui
                .button("Traer volúmenes (SketchUp, OBJ, STL)…")
                .on_hover_text("Un modelo de volúmenes como volúmenes de Concepto editables: los prismas se empujan y se pasan a edificio")
                .clicked()
            {
                self.pick_concept_mesh();
            }
            if ui
                .button("Importar topografía (DXF, CSV)…")
                .on_hover_text("Puntos con cota y curvas de nivel de un levantamiento, en el terreno de la planta")
                .clicked()
            {
                self.pick_survey();
            }
            if ui
                .button("Traer el entorno (Catastro, OpenStreetMap, MDT)…")
                .on_hover_text("Edificios por plantas y parcelas del Catastro, calles y árboles de OpenStreetMap y el terreno del CNIG alrededor del proyecto, de ficheros descargados gratis de sus webs")
                .clicked()
            {
                self.pick_carto();
            }
            if ui
                .button("Descargar el entorno (Catastro, OpenStreetMap, IGN)…")
                .on_hover_text("Lo mismo, pedido directamente a sus servicios gratuitos alrededor de un lugar: una dirección, un municipio, una referencia catastral o el emplazamiento del proyecto")
                .clicked()
            {
                self.open_carto_download();
            }
            if ui.button("Exportar IFC 4.3…").clicked() {
                self.export_ifc(archisim_ifc::Schema::Ifc4x3);
            }
            if ui
                .button("Exportar IFC4 (compatibilidad)…")
                .on_hover_text("Para programas que aún no leen IFC 4.3: la vegetación y los vehículos van como elementos genéricos")
                .clicked()
            {
                self.export_ifc(archisim_ifc::Schema::Ifc4);
            }
            if ui
                .button("Exportar modelo analítico de la estructura (IFC)…")
                .on_hover_text("Barras, nudos y apoyos del entramado y de los pilares y vigas, en IFC4 de análisis estructural, para empezar el cálculo en CYPE 3D u otro programa")
                .clicked()
            {
                self.export_analytical();
            }
            if ui
                .button("Exportar modelo 3D (glTF) para programas de render…")
                .on_hover_text("El proyecto entero en un .glb: un objeto por elemento, y los materiales con su nombre, su color y su textura")
                .clicked()
            {
                self.export_glb();
            }
            let section = matches!(self.mode, ViewMode::Section);
            let what = if section {
                "Exportar sección o alzado (PDF, DXF, SVG)"
            } else {
                "Exportar planta (PDF, DXF, SVG)"
            };
            ui.menu_button(what, |ui| {
                for s in SCALES {
                    if ui.button(format!("A escala 1:{s}…")).clicked() {
                        if section {
                            self.export_section(s);
                        } else {
                            self.export_plan(s);
                        }
                    }
                }
            });
            let on_sheet = matches!(self.mode, ViewMode::Sheet(_));
            if ui
                .add_enabled(
                    on_sheet,
                    egui::Button::new("Exportar este plano (PDF, DXF, SVG)…"),
                )
                .clicked()
            {
                self.export_sheets(false);
            }
            if ui
                .add_enabled(
                    !self.ed.model().sheets().is_empty(),
                    egui::Button::new("Exportar todos los planos (PDF)…"),
                )
                .clicked()
            {
                self.export_sheets(true);
            }
            if ui
                .button("Plano de carpinterías (PDF)…")
                .on_hover_text("Cada tipo de puerta y ventana en alzado a 1:50, con sus medidas, su sección y sus datos, en hojas A3")
                .clicked()
            {
                self.export_document(crate::documents::Document::Carpentry);
            }
            if ui
                .button("Memoria de carpinterías (PDF)…")
                .on_hover_text("Cada tipo de puerta y ventana descrito con palabras: medidas, apertura, materiales, antepecho, unidades por planta y en qué locales está")
                .clicked()
            {
                self.export_document(crate::documents::Document::CarpentryReport);
            }
            if ui
                .button("Cuadro de superficies (PDF)…")
                .on_hover_text("Superficie útil de cada local por plantas, superficie construida de cada planta y superficie útil por usos")
                .clicked()
            {
                self.export_document(crate::documents::Document::Areas);
            }
            if ui
                .button("Despiece de armaduras (PDF)…")
                .on_hover_text("Cada barra del armado dibujada con sus medidas: marca, diámetro, número, longitudes y peso por elemento, y el acero por diámetros")
                .clicked()
            {
                self.export_document(crate::documents::Document::Bars);
            }
            if ui
                .button("Despiece de entramados (PDF)…")
                .on_hover_text("Lista de corte de los entramados ligeros (steel frame y madera) por perfil y longitud, barras y tableros que comprar, fijaciones y los paneles prefabricados de muro dibujados a 1:50")
                .clicked()
            {
                self.export_document(crate::documents::Document::Framing);
            }
            if ui
                .button("Despiece de entramados (Excel)…")
                .on_hover_text("El mismo despiece en un libro de Excel: lista de corte, totales y compra, paneles y cada pieza con sus coordenadas")
                .clicked()
            {
                self.export_framing_xlsx();
            }
            if ui
                .button("Anejo de cálculo de la estructura (PDF)…")
                .on_hover_text("Acciones, combinaciones, descenso de cargas, pórtico y comprobaciones de los entramados, en hojas A4")
                .clicked()
            {
                self.export_calc_report();
            }
            if ui
                .button("Memoria de instalaciones (PDF)…")
                .on_hover_text("Electricidad, fontanería, saneamiento, ventilación y envolvente con sus cargas, con las tablas del cálculo, en hojas A4")
                .clicked()
            {
                self.export_services_report();
            }
            if ui
                .button("Planos de estructura (PDF)…")
                .on_hover_text("Cuadro de características, cuadro de pilares, cimentación con replanteo y cuadro de zapatas, plantas de forjado con negativos y despiece de vigas, en hojas A3")
                .clicked()
            {
                self.export_structure_drawings();
            }
            if ui
                .button("Planos de taller de las cajas (PDF)…")
                .on_hover_text("Montaje y plan de grúa, y una hoja A3 por caja modular con su chasis en planta y alzados, despiece, materiales, peso e izado")
                .clicked()
            {
                self.export_box_drawings();
            }
            if ui
                .button("Despiece a mano de las fachadas (PDF)…")
                .on_hover_text("Una hoja A3 por cara compuesta a mano, vista desde fuera, con las marcas de las piezas, las juntas acotadas y la tabla de piezas")
                .clicked()
            {
                self.export_board_drawings();
            }
            if ui
                .button("Lista de compra de las cajas (CSV)…")
                .on_hover_text("Lo que hay que comprar por caja y en total: placas y tableros en su formato comercial, perfiles en barras, aislamiento, láminas, junta, uniones, chasis y tornillería; y al lado, las placas pieza a pieza")
                .clicked()
            {
                self.export_shopping_list();
            }
            if ui
                .button("Fábrica de las cajas (PDF y CSV)…")
                .on_hover_text("En una carpeta: los paneles de cada caja acotados, las etiquetas de todas las piezas con su código QR, un pedido por caja y el fichero de la perfiladora")
                .clicked()
            {
                self.export_factory();
            }
            if ui
                .button("Ejes del entramado (DXF 3D)…")
                .on_hover_text("Cada pieza del entramado como una línea 3D por su eje, en una capa por perfil y papel, para llevarla a un programa de cálculo de estructuras")
                .clicked()
            {
                self.export_framing_dxf();
            }
            if ui
                .button("Exportar mediciones (BC3)…")
                .on_hover_text("Muros, forjados, carpinterías y acabados de locales, por tipo, para los programas de presupuestos")
                .clicked()
            {
                self.export_bc3();
            }
            if ui
                .button("Importar DXF en la vista…")
                .on_hover_text(
                    "Líneas, textos, sombreados y bloques del DXF, como dibujo 2D en sus capas",
                )
                .clicked()
            {
                self.import_dxf();
            }
            if ui
                .add_enabled(
                    self.mode == ViewMode::ThreeD,
                    egui::Button::new("Guardar imagen 3D (PNG)…"),
                )
                .clicked()
            {
                self.export_3d_picture();
            }
            ui.separator();
            if ui.button("Salir").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edición", |ui| {
            let undo = match self.ed.undo_label() {
                Some(l) => format!("Deshacer «{l}»"),
                None => "Deshacer".into(),
            };
            if ui
                .add_enabled(
                    self.ed.undo_label().is_some(),
                    shortcut_button(&undo, "Ctrl+Z"),
                )
                .clicked()
            {
                self.undo();
            }
            let redo = match self.ed.redo_label() {
                Some(l) => format!("Rehacer «{l}»"),
                None => "Rehacer".into(),
            };
            if ui
                .add_enabled(
                    self.ed.redo_label().is_some(),
                    shortcut_button(&redo, "Ctrl+Y"),
                )
                .clicked()
            {
                self.redo();
            }
            ui.separator();
            if ui
                .add_enabled(
                    !self.ed.selection.is_empty(),
                    shortcut_button("Borrar", "Supr"),
                )
                .clicked()
            {
                self.delete();
            }
            if ui
                .add(shortcut_button("Seleccionar todo", "Ctrl+A"))
                .clicked()
            {
                self.set_tool(Tool::Arrow);
                self.select_all();
            }
            if ui.add(shortcut_button("Anular selección", "Esc")).clicked() {
                self.ed.selection.clear();
            }
        });
        ui.menu_button("Vista", |ui| {
            if ui.add(shortcut_button("Planta", "F2")).clicked() {
                self.set_mode(ViewMode::Plan);
            }
            if ui.add(shortcut_button("3D", "F3")).clicked() {
                self.set_mode(ViewMode::ThreeD);
            }
            if ui
                .add(shortcut_button("Ajustar a la ventana", "Inicio"))
                .clicked()
            {
                self.fit_active_view();
            }
            ui.separator();
            ui.switch(&mut self.show_reference_lines, "Líneas de referencia");
            ui.switch(&mut self.show_grid, "Rejilla");
            if ui
                .switch(&mut self.prefs.interface_classic, "Interfaz clásica")
                .on_hover_text("La ventana de antes: cinta, fichas de herramientas, navegador y propiedades a los lados. Apagado, la interfaz centrada en el dibujo")
                .changed()
            {
                self.prefs.save();
                self.dock.tray = None;
                self.fit_requested = true;
            }
            if self.prefs.interface_classic
                && ui
                .switch(&mut self.prefs.floating_panels, "Paneles flotantes")
                .on_hover_text("El dibujo ocupa toda la ventana y las barras y paletas flotan encima; apagado, van a los lados del dibujo")
                .changed()
            {
                self.prefs.save();
                self.fit_requested = true;
            }
            if ui
                .switch(&mut self.prefs.draw_aside, "Dibujar aparte")
                .on_hover_text("Plantas, secciones y alzados que tardan se dibujan en segundo plano, sin parar la ventana; apagado, se dibujan al momento, como antes de la 0.85")
                .changed()
            {
                self.prefs.save();
                self.plan.clear();
                self.section_pending = None;
                self.section_failed = None;
            }
            {
                let mut print = !self.thin_lines;
                if ui
                    .switch(&mut print, "Grosores de impresión")
                    .on_hover_text("Plantas, secciones, alzados y planos con el grosor real de cada línea a su escala, como salen al imprimir; apagado, todas a un píxel para trabajar")
                    .changed()
                {
                    self.thin_lines = !print;
                }
            }
            if ui.button("Representación… (VG)").clicked() {
                self.views.vg_open = true;
            }
            if ui
                .button("Normas gráficas…")
                .on_hover_text("Grosores de línea y textos por defecto del proyecto y su norma (Clásica, Hilo, Faro); cada vista puede llevar otra en su Estilo")
                .clicked()
            {
                self.show_graphics = true;
            }
            if ui
                .button("Cajetines…")
                .on_hover_text("Los cajetines del proyecto: el de por defecto y los propios, con logotipo, filas, sello y color")
                .clicked()
            {
                self.title_blocks_ui.open = true;
            }

            ui.switch(&mut self.show_underlay, "Calco de la planta inferior");
            ui.switch(&mut self.v3d.camera.perspective, "Perspectiva en 3D");
            ui.menu_button("Navegación 3D", |ui| self.navigation_controls(ui));
            ui.separator();
            ui.switch(&mut self.show_properties, "Propiedades");
            ui.switch(&mut self.show_navigator, "Navegador");
            if ui
                .switch(&mut self.attenuate, "Atenuar por disciplina")
                .on_hover_text("En Estructura, Instalaciones, Urbanismo o Concepto, lo que no es de la disciplina se ve en gris")
                .changed()
            {
                if self.attenuate {
                    self.apply_focus();
                } else {
                    self.view_style.focus = archisim_core::DisciplineFocus::None;
                }
            }
            ui.switch(&mut self.pin_command_line, "Línea de órdenes fija")
                .on_hover_text("Sin marcar, lo que escribes sale junto al cursor y el paso de la orden en marcha, en la barra bajo las pestañas");
            super::missions_ui::text_size_row(ui, &mut self.prefs.text_size);
            super::missions_ui::units_row(ui, &mut self.prefs.units);
            ui.horizontal(|ui| {
                ui.label("Teclas");
                let mut style = if self.keys_revit {
                    0
                } else if self.keys_autocad {
                    1
                } else {
                    2
                };
                ui.selectable_value(&mut style, 0, "Dos letras")
                    .on_hover_text("Dos letras y la herramienta empieza: WA muro, DR puerta, MV mover, MM reflejar, AL alinear, TR esquina… (KS: la lista)");
                ui.selectable_value(&mut style, 1, "Órdenes")
                    .on_hover_text("Se escribe la orden y se pulsa Intro (L, PL, REC…)");
                ui.selectable_value(&mut style, 2, "Una letra")
                    .on_hover_text("M, F, P, V, C y N cambian de herramienta al momento");
                self.keys_revit = style == 0;
                self.keys_autocad = style == 1 || (style == 0 && self.keys_autocad);
                if style == 2 {
                    self.keys_autocad = false;
                }
            });
            ui.separator();
            if ui.button("Plantas…").clicked() {
                self.show_levels = true;
            }
            if ui.button("Tipos y materiales…").clicked() {
                self.types.open = true;
            }
            if ui
                .button("Estilos de presentación…")
                .on_hover_text("Papel, paleta, muros macizados y grueso de líneas de las vistas de presentación")
                .clicked()
            {
                self.presentation.open = true;
            }
            if ui.button("Tipos de muro cortina…").clicked() {
                self.open_curtain_types(None, None);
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
            if ui
                .button("Parámetros del proyecto…")
                .on_hover_text(
                    "Datos propios de puertas, muros, locales…: resistencia al fuego, acabados, códigos de medición (y compartidos entre proyectos)",
                )
                .clicked()
            {
                self.params.open = true;
            }
        });
        self.coord_menu(ui);
        ui.menu_button("Ayuda", |ui| {
            if ui
                .button("Misiones de iniciación…")
                .on_hover_text("Tareas cortas que enseñan dónde está cada cosa")
                .clicked()
            {
                self.missions.window_open = true;
            }
            if ui.button("Atajos de teclado y ratón (KS)").clicked() {
                self.show_shortcuts = true;
            }
            if ui
                .button("Buscar actualizaciones…")
                .on_hover_text(
                    "Mira si hay una versión nueva de ArchiSim, qué cambia, y la instala",
                )
                .clicked()
            {
                self.update.open = true;
                self.check_for_updates(false);
                ui.close();
            }
            if ui.button("Acerca de ArchiSim").clicked() {
                self.show_about = true;
            }
        });
    }

    // ---- Bottom bar ------------------------------------------------------------

    /// Zoom as a percentage of the paper at its real size on the screen.
    pub(super) fn zoom_percent(&self) -> f64 {
        let real = 1000.0 / self.plan_scale * POINTS_PER_MM;
        self.view.zoom / real * 100.0
    }

    pub(super) fn set_scale(&mut self, scale: f64) {
        if (scale - self.plan_scale).abs() > 1e-9 && self.mode == ViewMode::Plan {
            if let Some(t) = self.followed_template().filter(|t| t.scale.is_some()) {
                self.say(format!(
                    "La escala la fija la plantilla «{}»: cámbiala en Representación… (VG) o deja de seguirla.",
                    t.name
                ));
                return;
            }
        }
        if (scale - self.plan_scale).abs() > 1e-9 {
            // The model stays the same size on the screen; lines, texts
            // and symbols change (and the zoom, measured on the paper).
            self.plan_scale = scale;
            self.say(format!(
                "Escala 1:{scale}: grosores, textos y símbolos de puertas y ventanas a esa escala."
            ));
        }
    }

    pub(super) fn fit_active_view(&mut self) {
        match self.mode {
            ViewMode::Plan | ViewMode::Section | ViewMode::Sheet(_) | ViewMode::Drafting(_) => {
                self.fit_requested = true
            }
            ViewMode::ThreeD => self.v3d.fit_requested = true,
            ViewMode::Schedule => {}
        }
    }

    pub(super) fn bottom_bar(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        // The same segments in the same order in every view (§12.3): Vista
        // · Anotar · Ayudas · coordinates. What does not apply to a view is
        // shown faint, not taken away.
        let mut body = |ui: &mut Ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(30.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                let caption = |ui: &mut Ui, text: &str| {
                    ui.label(egui::RichText::new(text).size(10.5).color(p.muted));
                };
                caption(ui, "Vista");
                self.view_controls(ui);
                let drawn = matches!(
                    self.mode,
                    ViewMode::Plan | ViewMode::Sheet(_) | ViewMode::Drafting(_)
                );
                ui.separator();
                let at = ui.cursor().min;
                caption(ui, "Anotar");
                super::missions_ui::mark(
                    ui.ctx(),
                    "bar:Anotar",
                    Rect::from_min_size(at, Vec2::new(40.0, 20.0)),
                );
                if drawn {
                    self.drawing_segments(ui);
                } else {
                    // Shown faint and short where nothing is drawn on the view.
                    ui.label(
                        egui::RichText::new("Línea · Relleno · Texto · Cota")
                            .small()
                            .color(p.faint),
                    )
                    .on_hover_text(
                        "Se dibuja y se anota en las plantas, los planos y las vistas de dibujo",
                    );
                }
                ui.separator();
                caption(ui, "Ayudas");
                ui.add_enabled_ui(drawn, |ui| {
                    if self.mode == ViewMode::Plan {
                        self.guide_segment(ui);
                    }
                    self.snap_toggles(ui);
                });
                // The coordinates, at the right (not when it slides sideways).
                if !crate::touch::large() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let level = self
                            .ed
                            .model()
                            .level(self.ed.level)
                            .map(|l| format!("{} {}", l.name, fmt_level(l.elevation)))
                            .unwrap_or_default();
                        if let ViewMode::Sheet(_) = self.mode {
                            if let Some(c) = self.cursor {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "X {:.1}   Y {:.1} mm",
                                        c.point.x * 1000.0,
                                        c.point.y * 1000.0
                                    ))
                                    .monospace()
                                    .color(p.text),
                                );
                                if c.kind != crate::snap::SnapKind::Free {
                                    ui.label(
                                        egui::RichText::new(c.kind.label()).small().color(p.accent),
                                    );
                                }
                            }
                        } else if self.mode == ViewMode::Plan {
                            ui.label(egui::RichText::new(level).small().color(p.muted));
                            if let Some(c) = self.cursor {
                                ui.separator();
                                let kind = c.kind.label();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "X {}   Y {}",
                                        fmt_m(c.point.x),
                                        fmt_m(c.point.y)
                                    ))
                                    .monospace()
                                    .color(p.text),
                                );
                                if c.kind != crate::snap::SnapKind::Free {
                                    ui.label(egui::RichText::new(kind).small().color(p.accent));
                                }
                            }
                        } else if !matches!(self.mode, ViewMode::Schedule | ViewMode::ThreeD) {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} elementos seleccionados",
                                    self.ed.selection.len()
                                ))
                                .small()
                                .color(p.muted),
                            );
                        }
                    });
                }
            });
        };
        // With the touch size it may not fit: it slides sideways.
        if crate::touch::large() {
            egui::ScrollArea::horizontal()
                .id_salt("bottom-bar")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, body);
        } else {
            body(ui);
        }
    }

    /// What the bottom bar's «Vista» shows for the active view: the
    /// scale, thin lines and, in 3D, projection, section box and the rest.
    /// The drawing-centred interface shows it under «Aspecto».
    pub(super) fn view_controls(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        self.finger_chip(ui);
        match self.mode {
            ViewMode::Plan | ViewMode::Section => {
                self.scale_and_zoom(ui);
                self.thin_lines_chip(ui);
                if self.mode == ViewMode::Plan && self.view_style.presentation.is_some() {
                    self.presented_chip(ui);
                }
            }
            ViewMode::Sheet(id) => {
                let paper = self
                    .ed
                    .model()
                    .sheet(id)
                    .map(|s| format!("Papel {} · 1:1", s.size_name()))
                    .unwrap_or_default();
                ui.label(egui::RichText::new(paper).small().color(p.muted));
            }
            ViewMode::Drafting(id) => {
                let scale = self
                    .ed
                    .model()
                    .draft_view(id)
                    .map(|v| format!("Vista de dibujo · 1:{}", v.scale))
                    .unwrap_or_default();
                ui.label(egui::RichText::new(scale).small().color(p.muted));
                self.thin_lines_chip(ui);
            }
            ViewMode::Schedule => {
                ui.label(
                    egui::RichText::new("Tabla · se rehace sola al cambiar el modelo")
                        .small()
                        .color(p.muted),
                );
            }
            ViewMode::ThreeD => {
                let cam = &mut self.v3d.camera;
                let mut persp = cam.perspective;
                ui.allocate_ui(Vec2::new(190.0, 26.0), |ui| {
                    widgets::segmented(
                        ui,
                        "bar-projection",
                        &mut persp,
                        &[
                            (true, "Perspectiva", ""),
                            (false, "Axonometría", "Proyección paralela"),
                        ],
                    );
                });
                cam.perspective = persp;
                if icon_button(ui, Icon::Fit, "Ajustar (Inicio)", false).clicked() {
                    self.v3d.fit_requested = true;
                }
                let mut on = self.v3d.section.is_some();
                chip(
                    ui,
                    &mut on,
                    "Caja de sección",
                    "Recorta el modelo con una caja: arrastra las flechas azules de sus caras para ver interiores o una sección en perspectiva. Medidas exactas en Propiedades",
                );
                if on != self.v3d.section.is_some() {
                    self.v3d.toggle_section();
                }
                // Light frames (steel frame, timber frame): their bare
                // studs, joists and rafters in place of their layers.
                if self.ed.model().framings().next().is_some() {
                    let mut bare = self.v3d.frames;
                    chip(
                        ui,
                        &mut bare,
                        "Entramado a la vista",
                        "Los muros, forjados y cubiertas de entramado ligero (steel frame o madera) se ven por su esqueleto: montantes, canales, dinteles, viguetas y cabios",
                    );
                    if bare != self.v3d.frames {
                        self.v3d.frames = bare;
                        self.v3d.reset_scene();
                    }
                }
                if ui
                    .small_button("Steel frame…")
                    .on_hover_text("Levanta en steel frame todo el edificio en un paso (celosía, cruces o tablero)")
                    .clicked()
                {
                    self.steel.open = true;
                }
                self.cutaway_combo(ui);
                self.navigation_button(ui);
            }
        }
    }

    /// «Grosores de impresión»: on, every line with its true weight at the
    /// scale of the view, as it prints; off (the default, to work), every
    /// line one pixel wide, as ArchiCAD's «Líneas finas». Plans, sections,
    /// elevations, sheets and drafting views; the 3D view's contours belong
    /// to its look.
    /// «El dedo dibuja» (`docs/IPAD.md` §2), once a touch has been seen:
    /// one finger draws as the Pencil, and two move the view.
    /// What a touch screen adds, in one menu of the bottom bar (once the
    /// screen has been touched): «El dedo dibuja», the touch size and the
    /// keypad.
    fn finger_chip(&mut self, ui: &mut Ui) {
        if !self.touch.seen {
            return;
        }
        ui.menu_button("Táctil ▾", |ui| {
            let mut on = self.finger_draws();
            if ui
                .switch(&mut on, "El dedo dibuja")
                .on_hover_text(
                    "Un dedo dibuja como el lápiz y dos mueven la vista; apagado, el lápiz dibuja y un dedo mueve la vista",
                )
                .changed()
            {
                self.prefs.finger_draws = Some(on);
                self.prefs.save();
            }
            let mut large = self.prefs.touch_size.unwrap_or(true);
            if ui
                .switch(&mut large, "Tamaño táctil")
                .on_hover_text(
                    "Botones y filas más grandes, y los tiradores y puntos se cogen desde más lejos con el dedo",
                )
                .changed()
            {
                self.prefs.touch_size = Some(large);
                self.prefs.save();
            }
            if ui
                .switch(&mut self.prefs.keypad, "Teclado numérico")
                .on_hover_text(
                    "Teclas junto al punto para escribir las cotas y las teclas de las herramientas sin teclado",
                )
                .changed()
            {
                self.prefs.save();
            }
        })
        .response
        .on_hover_text("El dedo, el tamaño táctil y el teclado numérico");
    }

    /// «Presentada» (W3): the plan in its presentation style; off, its
    /// technical drawing (F7).
    pub(super) fn presented_chip(&mut self, ui: &mut Ui) {
        let mut presented = !self.technical_look;
        chip(
            ui,
            &mut presented,
            "Presentada",
            "La planta con su estilo de presentación, como en una lámina; apagado, el dibujo técnico con sus capas y colores (F7)",
        );
        if presented == self.technical_look {
            self.toggle_technical_look();
        }
    }

    pub(super) fn thin_lines_chip(&mut self, ui: &mut Ui) {
        let mut print = !self.thin_lines;
        chip(
            ui,
            &mut print,
            "Grosores de impresión",
            "Cada línea con su grosor real a la escala de la vista, como sale en el plano; apagado, todas a un píxel para trabajar",
        );
        self.thin_lines = !print;
    }

    /// The scale of the view and the zoom, at the left of the bottom bar.
    fn scale_and_zoom(&mut self, ui: &mut Ui) {
        let p = Palette::current(ui.ctx());
        let mut scale = self.plan_scale as u32;
        egui::ComboBox::from_id_salt("bar-scale")
            .width(70.0)
            .selected_text(egui::RichText::new(format!("1:{scale}")).font(strong_font(12.0)))
            .show_ui(ui, |ui| {
                for s in SCALES {
                    ui.selectable_value(&mut scale, s as u32, format!("1:{s}"));
                }
            })
            .response
            .on_hover_text("Escala del dibujo: grosores de línea, textos y símbolos");
        self.set_scale(scale as f64);
        // The zoom: the wheel zooms; its figure stays to read (the buttons
        // made room for the segments, §12.3).
        ui.add_sized(
            [42.0, 20.0],
            egui::Label::new(
                egui::RichText::new(format!("{:.0} %", self.zoom_percent()))
                    .monospace()
                    .color(p.text),
            ),
        )
        .on_hover_text(
            "100 %: el papel a su tamaño real en la pantalla. Acercar y alejar: la rueda",
        );
        if icon_button(ui, Icon::Fit, "Ajustar a la ventana (Inicio)", false).clicked() {
            self.fit_requested = true;
        }
    }

    // ---- Over the drawing --------------------------------------------------------

    /// What the keys and the mouse do now, as "Clic: … · Esc: …".
    pub(super) fn hint_text(&self) -> &'static str {
        match self.piece_pick {
            Some(super::pieces_ui::PiecePick::Hide) => return "Ocultar piezas: clic en una raya, una plaza pintada, un alcorque, una señal o un bolardo de una calle · Esc: dejarlo",
            Some(super::pieces_ui::PiecePick::Detach) => return "Soltar piezas: clic en una cebra, una flecha o una señal de una calle · Esc: dejarlo",
            None => {}
        }
        if let Some(h) = self.context_fit.hint() {
            return h;
        }
        if self.blocks.picking {
            return "Parcelar: clic dentro de una manzana sin parcelas · Esc: dejarlo";
        }
        if self.blocks.brush {
            return "Pincel de zona: arrastra sobre las parcelas · Esc: dejarlo";
        }
        match &self.replace.picking {
            Some(super::replace_ui::AreaPick::Rect) => {
                return "Sustituir todos: clic en una esquina de la zona · Esc: dejarlo"
            }
            Some(super::replace_ui::AreaPick::RectFrom(_)) => {
                return "Sustituir todos: clic en la esquina opuesta · Esc: dejarlo"
            }
            Some(super::replace_ui::AreaPick::Free(_)) => {
                return "Sustituir todos: clic en cada esquina · clic en la primera o Intro: cerrar · Esc: dejarlo"
            }
            Some(super::replace_ui::AreaPick::Plot) => {
                return "Sustituir todos: clic dentro de una parcela o una manzana · Esc: dejarlo"
            }
            None => {}
        }
        match self.road_grade_pick {
            Some((_, None)) => {
                return "Pendiente uniforme: clic en la calle donde empieza · Esc: dejarlo"
            }
            Some((_, Some(_))) => {
                return "Pendiente uniforme: clic en la calle donde acaba · Esc: dejarlo"
            }
            None => {}
        }
        if self.mode == ViewMode::Section {
            return "Rueda: zoom · Rueda pulsada o botón derecho: desplazar · Inicio: ajustar · F2: planta · F3: 3D";
        }
        // A tool in the 3D view: its own hint (arrastrar still turns).
        if self.mode == ViewMode::ThreeD && !self.tool_in_3d() {
            if self.v3d.section.is_some() {
                return "Flechas azules: mover las caras de la caja de sección · Botón derecho mantenido: girar · Rueda pulsada: desplazar · Clic: seleccionar";
            }
            if self.maquette {
                return "Clic: seleccionar · Arrastrar: mover o ventana de selección · Botón derecho mantenido: girar · Rueda pulsada: desplazar · W A S D: moverse · Q E: bajar y subir · Clic derecho: menú";
            }
            return "Clic: seleccionar · Arrastrar: mover o ventana de selección · Botón derecho mantenido: girar · Rueda pulsada: desplazar · Clic derecho: menú";
        }
        if matches!(self.mode, ViewMode::Sheet(_)) && self.tool != Tool::Cad {
            return "Clic: seleccionar vista o dibujo · Arrastrar vista: colocarla · Doble clic: abrir su planta · L, TX…: dibujar en el plano · Supr: quitar";
        }
        if self.tool != Tool::Cad && self.tool != Tool::Arrow {
            use super::methods_ui::DrawMethod;
            match self.draw_method {
                DrawMethod::Spline if self.spline_points.is_empty() => {
                    return "Spline: clic en el primer punto de la curva · Esc: volver al método de antes"
                }
                DrawMethod::Spline => {
                    return "Clic: siguiente punto de la curva · L y ∠ arriba: punto exacto · Doble clic, Intro o clic derecho: terminar · Esc: quitar el último"
                }
                DrawMethod::PickLine => {
                    return "Clic en una línea, polilínea, arco o círculo del dibujo 2D (o de un DXF) · Esc: volver al método de antes"
                }
                DrawMethod::Normal => {}
            }
        }
        match self.tool {
            Tool::Arrow if self.drag.is_some() => "Soltar: terminar · Ctrl: copiar · Mayús: 45° · Distancia + Intro: exacto · Esc: cancelar",
            Tool::Arrow if self.temp_edit.is_some() => "Escribe la medida (mm, o 1,2m · 120cm) · Intro: aplicar · Esc: dejarla",
            Tool::Arrow if self.single_opening_selected() => "Clic en una cota azul: medida exacta · Espacio o flechas azules: girar · Arrastrar: deslizar por el muro · Supr: borrar",
            Tool::Arrow if self.single_curved_wall_selected() => "Círculo blanco: curvar · Espacio: invertir · Arrastrar: mover · Extremo: estirar · Propiedades: radio · Supr: borrar",
            Tool::Arrow if self.single_wall_selected() => "Clic en una cota azul: medida exacta · Espacio: invertir · Arrastrar: mover · Extremo: estirar · Supr: borrar",
            Tool::Arrow if !self.ed.selection.is_empty() => "Arrastrar: mover · Ctrl: copiar · Flecha azul: estirar hacia ese lado (Alt: por los dos) · Punto naranja: girar · Clic derecho: menú",
            Tool::Arrow => "Clic: seleccionar · Arrastrar: ventana de selección · Rueda: zoom · Rueda pulsada o botón derecho mantenido: desplazar · Clic derecho: menú",
            Tool::Wall => self.wall_hint(),
            Tool::Slab if !self.slab_tool.is_drawing() && self.slab_settings.wand => "Clic: dentro de un recinto de muros · Esc: flecha",
            Tool::Slab if !self.slab_tool.is_drawing() => "Clic: primera esquina · Espacio + clic: varita mágica · Esc: flecha",
            Tool::Slab if self.slab_tool.mode == SlabMode::Rectangle => "Clic: esquina opuesta · Ancho x fondo (6x4 en metros) + Intro: exacto · Esc: anular",
            Tool::Slab => "Clic: siguiente esquina · Clic en la primera o Intro: cerrar · Longitud + Intro: exacto · Esc: quitar la última",
            Tool::Door | Tool::Window => "Clic sobre un muro: colocar, centrada en el cursor, abriendo hacia ese lado · Espacio: cambiar la mano · Esc: flecha",
            Tool::Dimension => self.dim_hint(),
            Tool::Column => "Clic: centro del pilar · Espacio: girar 90° · Esc: flecha",
            Tool::Beam if self.beam_tool.is_drawing() => "Clic: final de la viga (y comienzo de la siguiente) · Mayús: 45° · Clic derecho o Esc: terminar",
            Tool::Beam => "Clic: inicio de la viga · Esc: flecha",
            Tool::Zone if self.zone_wand() => "Clic dentro de un recinto de muros: crear el local · Esc: flecha",
            Tool::Zone if !self.zone_tool.is_drawing() => "Clic: primera esquina del local · Esc: flecha",
            Tool::Zone => "Clic: siguiente esquina · Clic en la primera o Intro: cerrar · Esc: quitar la última",
            Tool::Section if self.section_tool.anchor.is_some() => "Clic: final de la sección (mira hacia la izquierda del trazo) · Mayús: 45° · Esc: anular",
            Tool::Section => "Clic: inicio de la sección · Esc: flecha",
            Tool::CurtainWall if self.curtain_anchor.is_some() => "Clic: final del muro cortina (exterior a la izquierda) · Mayús: 45° · Esc: anular",
            Tool::CurtainWall => "Clic: inicio del muro cortina · Esc: flecha",
            Tool::Grid | Tool::RefPlane | Tool::Footing => self.foundation_hint(),
            Tool::Mass | Tool::PushPull | Tool::DivideFace | Tool::Deform | Tool::MassOffset | Tool::Tape | Tool::Paint => self.concept_hint(),
            Tool::Plot | Tool::Road => self.urban_hint(),
            Tool::Roundabout => "Clic: centro de la glorieta (en un cruce, se centra en él) · Esc: flecha",
            Tool::Node => match &self.node_mode {
                super::node_ui::NodeMode::Link(None) => "Conectar carriles: clic en el final de un carril que entra (punto verde) · Intro: terminar · Esc: dejarlo",
                super::node_ui::NodeMode::Link(Some(_)) => "Conectar carriles: clic en el principio del carril por el que sale (punto blanco); otra vez la quita · Esc: otro carril",
                super::node_ui::NodeMode::Island(..) => "Isleta pintada: clic en cada esquina · Intro, doble clic o clic en la primera: cerrarla · Esc: quitar la última",
                super::node_ui::NodeMode::Pick => "Clic: el cruce, la T o la L que quieres cambiar · cámbialo en Propiedades · Esc: flecha",
            },
            Tool::ModularBox => "Clic: centro de la caja (junto a otra, se pega a ella con su junta) · Espacio: girar · Esc: flecha",
            Tool::World => "Clic: el centro de la fachada (junto a una calle, en su borde) · Espacio: girar · Esc: flecha",
            Tool::Marking => self.marking_hint(),
            Tool::Decal => self.decal_hint(),
            Tool::Pool => self.pool_hint(),
            Tool::Planting => self.planting_hint(),
            Tool::Brush => self.brush_hint(),
            Tool::TeamZone if self.team_ui.zone_start.is_some() => "Clic: esquina opuesta de la zona · Esc o botón derecho: anular",
            Tool::TeamZone => "Clic: primera esquina de la zona que reservas · Esc: flecha",
            Tool::Pipe | Tool::Duct | Tool::Device => self.services_hint(),
            Tool::Elevator => self.elevator_hint(),
            Tool::Module => "Clic: colocar una copia (su origen en el punto) · Espacio: girar 90° · Propiedades: simetría · Esc: flecha",
            Tool::Object => "Clic: colocar el objeto (lado de atrás en el punto) · Espacio: girar 90° · Esc: flecha",
            Tool::Railing if self.railing_points.is_empty() => "Clic: inicio de la barandilla · Esc: flecha",
            Tool::Railing => "Clic: siguiente punto · Intro, doble clic o clic derecho: terminar · Esc: quitar el último punto",
            Tool::Roof if self.roof_settings.dormer.is_some() => "Clic en un faldón: buhardilla por el centro de su frente · Esc: flecha",
            Tool::Roof if self.roof_wand() => "Clic dentro del edificio: cubierta por las caras exteriores de sus muros · Esc: flecha",
            Tool::Roof if !self.roof_tool.is_drawing() => "Clic: primera esquina de la cubierta · Esc: flecha",
            Tool::Roof => "Clic: siguiente esquina · Clic en la primera o Intro: cerrar · Esc: quitar la última",
            Tool::Terrain if self.terrain_settings.ramp && self.terrain_line.is_empty() => "Clic: arranque del eje de la rampa · Esc: flecha",
            Tool::Terrain if self.terrain_settings.ramp => "Clic: llegada del eje de la rampa · Esc: volver a empezar",
            Tool::Terrain if self.terrain_settings.pad && self.terrain_settings.pad_rect => "Clic: una esquina de la plataforma y luego la opuesta · Esc: quitar la primera",
            Tool::Terrain if self.terrain_settings.pad => "Clic: vértices de la plataforma · Clic en el primero, Intro o doble clic: cerrarla · Esc: quitar el último",
            Tool::Terrain if self.terrain_settings.line => "Escribe la cota en Propiedades y clic: vértices de la línea de nivel · Intro o doble clic: terminarla · Esc: quitar el último",
            Tool::Terrain => "Escribe la cota en Propiedades y clic: punto del terreno (sobre uno que ya existe: le pone la cota) · Intro o doble clic: crear · Esc: quitar el último",
            Tool::Stair if self.stair_tool.points.is_empty() => match self.stair_settings.preset {
                archisim_core::StairPreset::Free => "Clic: pie de la escalera (inicio de la línea de huella) · Esc: flecha",
                archisim_core::StairPreset::Spiral => "Clic: centro de la escalera de caracol · Esc: flecha",
                _ => "Clic: arranque de la escalera (el pie de su primer peldaño) · Esc: flecha",
            },
            Tool::Stair if self.stair_settings.preset == archisim_core::StairPreset::Spiral => "Clic: hacia donde arranca el primer peldaño · Espacio: girar al otro lado · Esc: quitar el centro",
            Tool::Stair if self.stair_settings.preset != archisim_core::StairPreset::Free => "Clic: hacia donde sube (mide lo que pide la altura) · Espacio: girar al otro lado · Esc: quitar el arranque",
            Tool::Stair => "Clic: final del tramo o giro (meseta) · Intro, doble clic o clic derecho: terminar · Esc: quitar el último punto",
            Tool::Cad => "Clic o coordenadas + Intro: punto · Intro, Espacio o botón derecho: aceptar · Esc: terminar · F8: orto",
        }
    }

    fn wall_hint(&self) -> &'static str {
        let t = &self.wall_tool;
        if !t.is_drawing() {
            return match t.mode {
                WallMode::Rectangle => "Clic: primera esquina del rectángulo · Esc: flecha",
                WallMode::Circle => "Clic: centro del círculo · Esc: flecha",
                WallMode::Arc => "Clic: inicio del arco · Esc: flecha",
                WallMode::Single | WallMode::Chain => "Clic: inicio del muro · Esc: flecha",
            };
        }
        match t.mode {
            WallMode::Rectangle => "Clic: esquina opuesta · Ancho x fondo (6x4 en metros) + Intro: exacto · Esc: anular",
            WallMode::Circle => "Clic: un punto de la línea de referencia · Radio + Intro: exacto · Esc: anular",
            WallMode::Arc if t.arc_end().is_some() => "Clic: punto por el que pasa el arco · Radio + Intro: exacto · Esc: otro final",
            WallMode::Arc => "Clic: final del arco · Cuerda + Intro: exacta · Mayús: 45° · Intro/Esc: terminar",
            WallMode::Single => "Clic: final del muro · Longitud + Intro: exacto · Mayús: 45° · Esc: anular",
            WallMode::Chain => "Clic: siguiente punto · Recto por defecto (sal más de 8° para inclinarlo) · Longitud + Intro: exacto · Mayús: 45° · Intro/Esc: terminar",
        }
    }

    fn single_opening_selected(&self) -> bool {
        self.ed.selection.len() == 1
            && matches!(self.ed.selection.iter().next(), Some(Element::Opening(_)))
    }

    fn single_curved_wall_selected(&self) -> bool {
        match (self.ed.selection.len(), self.ed.selection.iter().next()) {
            (1, Some(Element::Wall(w))) => self.ed.model().wall(*w).is_some_and(|w| w.is_curved()),
            _ => false,
        }
    }

    fn single_wall_selected(&self) -> bool {
        self.ed.selection.len() == 1
            && matches!(self.ed.selection.iter().next(), Some(Element::Wall(_)))
    }

    /// Records when the current message appeared.
    pub(super) fn age_message(&mut self, now: f64) {
        let serial = self.message_serial;
        if self.message_seen.0 != serial {
            self.message_seen = (serial, now);
        }
    }

    /// Nothing over the drawing any more: the keys are in the context bar
    /// and the right click's menu, and the messages at the bottom of the
    /// window ([`Self::toast_area`]).
    pub(super) fn draw_overlays(
        &self,
        _ctx: &egui::Context,
        _painter: &egui::Painter,
        _rect: Rect,
    ) {
    }

    /// The last message, always at the bottom in the middle of the window
    /// (concepto de interfaz del 24/10/2026), with «Deshacer» when it tells
    /// of a change that can be undone.
    pub(super) fn toast_area(&mut self, ctx: &egui::Context) {
        let p = Palette::current(ctx);
        let Some(m) = &self.message else {
            return;
        };
        let now = ctx.input(|i| i.time);
        let age = now - self.message_seen.1;
        let life = if m.error {
            ERROR_SECONDS
        } else {
            MESSAGE_SECONDS
        };
        let alpha = ((life - age) / FADE_SECONDS).clamp(0.0, 1.0) as f32;
        if alpha <= 0.0 {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        let undo = !m.error
            && self.message_undo == Some(self.ed.revision())
            && self.ed.undo_label().is_some();
        let screen = ctx.content_rect();
        // Over the bar of tools in the interface centred on the drawing.
        let lift = if self.maquette {
            230.0
        } else if !self.prefs.interface_classic {
            self.dock.dock_h + 18.0
        } else {
            62.0
        };
        let text = m.text.clone();
        let error = m.error;
        let mut undo_now = false;
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::CENTER_BOTTOM)
            .fixed_pos(egui::pos2(screen.center().x, screen.bottom() - lift))
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_opacity(alpha);
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(egui::Stroke::new(1.0, p.line))
                    .corner_radius(egui::CornerRadius::same(12))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 20,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(36),
                    })
                    .inner_margin(egui::Margin::symmetric(14, 9))
                    .show(ui, |ui| {
                        ui.set_max_width(560.0);
                        ui.horizontal(|ui| {
                            let (dot, _) =
                                ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot.center(),
                                4.0,
                                if error { p.bad } else { p.good },
                            );
                            ui.add(
                                egui::Label::new(egui::RichText::new(&text).color(p.text)).wrap(),
                            );
                            if undo {
                                ui.add_space(6.0);
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("Deshacer")
                                                .strong()
                                                .color(p.accent),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    undo_now = true;
                                }
                            }
                        });
                    });
            });
        if undo_now {
            self.undo();
        }
    }

    /// A small label beside the cursor (lengths, angles, areas), flipped
    /// near the view's edges.
    pub(super) fn draw_label(&self, painter: &egui::Painter, rect: Rect, at: Point2, text: String) {
        let cursor = self.view.to_screen(rect, at);
        let light = egui::Color32::from_rgb(240, 242, 245);
        let galley = painter.layout_no_wrap(text, FontId::monospace(12.0), light);
        let mut pos = cursor + Vec2::new(18.0, 20.0);
        if pos.x + galley.size().x + 10.0 > rect.right() {
            pos.x = cursor.x - 18.0 - galley.size().x;
        }
        // Clear of the bottom of the view.
        if pos.y + galley.size().y + 10.0 > rect.bottom() - 16.0 {
            pos.y = cursor.y - 20.0 - galley.size().y;
        }
        let bg = Rect::from_min_size(pos, galley.size()).expand2(Vec2::new(7.0, 4.0));
        painter.rect_filled(
            bg,
            egui::CornerRadius::same(6),
            egui::Color32::from_rgba_unmultiplied(24, 27, 32, 232),
        );
        painter.galley(pos, galley, light);
    }
}
