//! Schedules in the window: listed in the navigator, shown as a table
//! that can be written as CSV or placed on the sheet shown.

use archisim_core::{LevelId, ScheduleKind};
use eframe::egui::{self, Ui};

use super::icons::Icon;
use super::tabs::{SchedTab, TabKind};
use super::widgets::list_row;
use super::*;

impl ArchiSimApp {
    /// The schedules in the navigator: each opens in a tab; dragged onto a
    /// sheet, it is placed there.
    pub(super) fn nav_table_rows(&mut self, ui: &mut Ui) {
        let active = self.tabs.get(self.active_tab).map(|t| t.kind);
        let r = list_row(
            ui,
            Some(Icon::Measure),
            None,
            "Mediciones",
            "todo",
            active == Some(TabKind::Schedule(SchedTab::Takeoff)),
            10.0,
        )
        .on_hover_text("Las mediciones de todo el proyecto por tipos, con el BC3");
        if r.clicked() {
            self.open_view(TabKind::Schedule(SchedTab::Takeoff));
        }
        // How many rows each table has, counted once per change: making
        // every table at every frame took most of a big project's frame.
        let revision = self.ed.revision();
        if self.table_rows.as_ref().is_none_or(|(r, _)| *r != revision) {
            let shown = self.ed.shown();
            let counts = ScheduleKind::ALL
                .iter()
                .map(|k| archisim_plan::schedules::table(&shown, *k, None).rows.len())
                .collect();
            self.table_rows = Some((revision, counts));
        }
        let counts = self
            .table_rows
            .as_ref()
            .map(|(_, c)| c.clone())
            .unwrap_or_default();
        for (i, kind) in ScheduleKind::ALL.into_iter().enumerate() {
            let rows = counts.get(i).copied().unwrap_or(0);
            let open = active == Some(TabKind::Schedule(SchedTab::Kind(kind)));
            let r = super::widgets::list_row_draggable(
                ui,
                Some(Icon::Measure),
                None,
                kind.label(),
                &format!("{rows} filas"),
                open,
                10.0,
            )
            .on_hover_text("Abrir la tabla en una pestaña; arrástrala a un plano para colocarla");
            if r.clicked() {
                self.open_view(TabKind::Schedule(SchedTab::Kind(kind)));
            }
            super::sheet_drop::drag_source(
                ui,
                &r,
                super::sheet_drop::Drop::Table(kind),
                kind.label(),
            );
        }
    }

    /// A schedule (or all the measurements) in its tab: what it lists,
    /// for which level, and its export.
    pub(super) fn schedule_view(&mut self, ui: &mut Ui, which: SchedTab) {
        let p = super::theme::Palette::current(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        self.canvas = rect;
        ui.painter().rect_filled(rect, 0.0, p.panel);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(18.0, 12.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let ui = &mut child;
        let shown = self.ed.shown();
        let model: &archisim_core::Model = &shown;
        let levels: Vec<(Option<LevelId>, String)> =
            std::iter::once((None, "Todo el edificio".to_string()))
                .chain(model.levels().iter().map(|l| (Some(l.id), l.name.clone())))
                .collect();
        let mut level = self.schedule_level;
        let mut export_csv = false;
        let mut export_bc3 = false;
        let mut kind_change = None;
        ui.horizontal(|ui| {
            let title = match which {
                SchedTab::Takeoff => "Mediciones".to_string(),
                SchedTab::Kind(k) => k.label().to_string(),
            };
            ui.label(
                egui::RichText::new(title)
                    .font(super::widgets::strong_font(16.0))
                    .color(p.text),
            );
            ui.add_space(12.0);
            if let SchedTab::Kind(k) = which {
                egui::ComboBox::from_id_salt("schedule-kind")
                    .selected_text("Otra tabla")
                    .show_ui(ui, |ui| {
                        for other in ScheduleKind::ALL {
                            if ui.selectable_label(other == k, other.label()).clicked() {
                                kind_change = Some(other);
                            }
                        }
                    });
            }
            let shown = levels
                .iter()
                .find(|l| l.0 == level)
                .map_or("", |l| l.1.as_str());
            egui::ComboBox::from_id_salt("schedule-level")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (l, name) in &levels {
                        ui.selectable_value(&mut level, *l, name);
                    }
                });
            if ui.button("Exportar CSV…").clicked() {
                export_csv = true;
            }
            if ui
                .button("Exportar BC3…")
                .on_hover_text(
                    "Presupuesto FIEBDC-3 de todo el proyecto, con las partidas y precios asignados",
                )
                .clicked()
            {
                export_bc3 = true;
            }
        });
        ui.label(
            egui::RichText::new(
                "Se rehace sola al cambiar el modelo. Para ponerla en un plano, arrástrala desde el navegador hasta el plano.",
            )
            .small()
            .color(p.muted),
        );
        ui.add_space(8.0);
        let kinds: Vec<ScheduleKind> = match which {
            SchedTab::Kind(k) => vec![k],
            SchedTab::Takeoff => ScheduleKind::ALL.to_vec(),
        };
        // Made once per change of the model, not at every frame.
        let key = (self.ed.revision(), which, level);
        let tables = match &self.tables_cache {
            Some((k, t)) if *k == key => t.clone(),
            _ => {
                let t: std::rc::Rc<Vec<(ScheduleKind, archisim_plan::schedules::Table)>> =
                    std::rc::Rc::new(
                        kinds
                            .iter()
                            .map(|k| (*k, archisim_plan::schedules::table(model, *k, level)))
                            .collect(),
                    );
                self.tables_cache = Some((key, t.clone()));
                t
            }
        };
        drop(shown);
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if which == SchedTab::Takeoff {
                    self.budget_section(ui);
                    ui.add_space(14.0);
                }
                for (k, table) in tables.iter() {
                    if which == SchedTab::Takeoff {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(k.label())
                                .font(super::widgets::strong_font(13.0))
                                .color(p.text),
                        );
                        ui.add_space(2.0);
                    }
                    table_grid(ui, *k, table);
                    if table.rows.is_empty() {
                        ui.label(
                            egui::RichText::new("Nada que listar todavía.")
                                .small()
                                .color(p.muted),
                        );
                    }
                    ui.add_space(10.0);
                }
            });
        self.schedule_level = level;
        if let Some(k) = kind_change {
            self.replace_active_tab(TabKind::Schedule(SchedTab::Kind(k)));
        }
        if export_csv {
            let name = match which {
                SchedTab::Takeoff => "Mediciones".to_string(),
                SchedTab::Kind(k) => k.label().to_string(),
            };
            let csv: String = tables
                .iter()
                .map(|(k, t)| {
                    if which == SchedTab::Takeoff {
                        format!("{}\n{}\n", k.label(), t.csv())
                    } else {
                        t.csv()
                    }
                })
                .collect();
            let mut d = crate::file_dialog::FileDialog::new()
                .set_title("Exportar tabla (CSV)")
                .add_filter("CSV (hoja de cálculo)", &["csv"])
                .set_file_name(format!("{} - {name}.csv", self.file_name_stem()));
            if let Some(dir) = self.start_dir() {
                d = d.set_directory(dir);
            }
            if let Some(path) = d.save_file() {
                match crate::files::write(&path, csv) {
                    Ok(()) => self.say(format!("Tabla exportada en {}.", path.display())),
                    Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
                }
            }
        }
        if export_bc3 {
            self.export_bc3();
        }
    }

    /// Exports the measurements as a BC3 budget.
    pub(super) fn export_bc3(&mut self) {
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title("Exportar mediciones (BC3)")
            .add_filter("BC3 (FIEBDC-3)", &["bc3"])
            .set_file_name(format!("{}.bc3", self.file_name_stem()));
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        if let Some(path) = d.save_file() {
            match self.ed.export_bc3(&path) {
                Ok(()) => self.say(format!(
                    "Presupuesto exportado en {} (mediciones de todo el proyecto, con las partidas y precios asignados).",
                    path.display()
                )),
                Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
            }
        }
    }

    /// The breakdown of the light frames as an Excel workbook: the cut
    /// list, the totals with what to buy, the panels and every piece.
    pub(super) fn export_framing_xlsx(&mut self) {
        let model = self.ed.shown();
        let Some(book) = archisim_export::xlsx::framing_workbook(&model) else {
            self.complain("El proyecto no tiene tipos de muro, forjado o cubierta con entramado: actívalo en Tipos y materiales → Entramado ligero.".to_string());
            return;
        };
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title("Despiece de entramados (Excel)")
            .add_filter("Excel", &["xlsx"])
            .set_file_name(format!(
                "{}-despiece-entramados.xlsx",
                self.file_name_stem()
            ));
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        let Some(path) = d.save_file() else {
            return;
        };
        match crate::files::write(&path, book) {
            Ok(()) => self.say(format!("Despiece de entramados en {}.", path.display())),
            Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
        }
    }

    /// The shop drawings of the light frames (a sheet per panel, the
    /// assembly per level and the purchase list) as PDF, and the purchase
    /// list as CSV beside it.
    pub(super) fn export_frame_shop(&mut self) {
        let model = self.ed.shown();
        let sheets = archisim_plan::frame_shop::shop_pages(&model);
        if sheets.is_empty() {
            self.complain("El proyecto no tiene muros con entramado.".to_string());
            return;
        }
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title("Planos de taller del entramado (PDF)")
            .add_filter("PDF", &["pdf"])
            .set_file_name(format!("{}-taller-entramado.pdf", self.file_name_stem()));
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        let Some(path) = d.save_file() else {
            return;
        };
        let pages: Vec<(String, String)> = sheets.into_iter().map(|(c, s)| (s, c)).collect();
        let csv = path.with_extension("csv");
        let r = crate::documents::pdf_of(&pages, "Planos de taller del entramado")
            .and_then(|bytes| crate::files::write(&path, bytes).map_err(|e| e.to_string()))
            .and_then(|()| {
                crate::files::write(
                    &csv,
                    archisim_plan::frame_shop::purchase_csv(&model).into_bytes(),
                )
                .map_err(|e| e.to_string())
            });
        match r {
            Ok(()) => self.say(format!(
                "Planos de taller: {} hojas A3 en {}; la lista de compra en {}.",
                pages.len(),
                path.display(),
                csv.display()
            )),
            Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
        }
    }

    /// The file for the roll former of every framed wall: one in the open
    /// format and one for each machine of the library folder «Formatos de
    /// máquina» (`.asmaq`).
    pub(super) fn export_machine_files(&mut self) {
        let model = self.ed.shown();
        let mut formats = vec![archisim_geom::factory::MachineFormat::open()];
        let mut bad = Vec::new();
        let folder = crate::editor::library::library_dir().join(MACHINE_FOLDER);
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("asmaq"))
            })
            .collect();
        files.sort();
        for f in files {
            match std::fs::read_to_string(&f)
                .map_err(|e| e.to_string())
                .and_then(|t| archisim_geom::factory::MachineFormat::parse(&t))
            {
                Ok(m) => formats.push(m),
                Err(e) => bad.push(format!(
                    "{}: {e}",
                    f.file_name()
                        .map_or(String::new(), |n| n.to_string_lossy().to_string())
                )),
            }
        }
        let first = archisim_geom::factory::wall_pieces(&model, &formats[0]);
        if first.is_empty() {
            self.complain("El proyecto no tiene muros con entramado: actívalo en Tipos y materiales → Entramado ligero.".to_string());
            return;
        }
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title("Carpeta para los ficheros de la perfiladora");
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        let Some(dir) = crate::file_dialog::pick_export_folder(d) else {
            return;
        };
        let stem = self.file_name_stem();
        let mut said = Vec::new();
        for f in &formats {
            let pieces = archisim_geom::factory::wall_pieces(&model, f);
            let slug: String = f
                .name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                .collect();
            let ext = if f.separator == "," || f.separator == ";" {
                "csv"
            } else {
                "txt"
            };
            let path = dir.join(format!("{stem}-{slug}.{ext}"));
            if let Err(e) = crate::files::write(&path, f.write(&pieces)) {
                self.complain(format!("No se pudo exportar: {e}."));
                return;
            }
            let missing = f.missing_tools(&pieces);
            if missing.is_empty() {
                said.push(format!("{} ({} piezas)", f.name, pieces.len()));
            } else {
                let what: Vec<String> = missing
                    .iter()
                    .map(|(d, n)| format!("{n} de Ø{:.0}", d * 1000.0))
                    .collect();
                said.push(format!(
                    "{} ({} piezas; sin punzón para {})",
                    f.name,
                    pieces.len(),
                    what.join(", ")
                ));
            }
        }
        let mut text = format!("Perfiladora: {} en {}.", said.join("; "), dir.display());
        if !bad.is_empty() {
            text.push_str(&format!(" No se pudo leer: {}.", bad.join("; ")));
        }
        self.say(text);
    }

    /// The axes of every framing member as 3D lines in a DXF, one layer by
    /// section and role, for a structural program to read.
    pub(super) fn export_framing_dxf(&mut self) {
        let model = self.ed.shown();
        let Some(text) = archisim_export::framing_dxf::framing_dxf(&model) else {
            self.complain("El proyecto no tiene tipos de muro, forjado o cubierta con entramado: actívalo en Tipos y materiales → Entramado ligero.".to_string());
            return;
        };
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title("Ejes del entramado (DXF 3D)")
            .add_filter("DXF", &["dxf"])
            .set_file_name(format!("{}-ejes-entramado.dxf", self.file_name_stem()));
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        let Some(path) = d.save_file() else {
            return;
        };
        match crate::files::write(&path, text) {
            Ok(()) => self.say(format!("Ejes del entramado en {}.", path.display())),
            Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
        }
    }

    /// A document of A3 sheets (the carpentry sheets, the carpentry
    /// report or the table of areas) as a PDF.
    pub(super) fn export_document(&mut self, doc: crate::documents::Document) {
        let mut d = crate::file_dialog::FileDialog::new()
            .set_title(format!("{} (PDF)", doc.title()))
            .add_filter("PDF", &["pdf"])
            .set_file_name(format!("{}-{}.pdf", self.file_name_stem(), doc.file()));
        if let Some(dir) = self.start_dir() {
            d = d.set_directory(dir);
        }
        let Some(path) = d.save_file() else {
            return;
        };
        let model = self.ed.shown();
        let sheets = doc.sheets(&model);
        let r = crate::documents::pdf_of(&sheets, doc.title())
            .and_then(|bytes| crate::files::write(&path, bytes).map_err(|e| e.to_string()));
        match r {
            Ok(()) => self.say(format!(
                "{}: {} hoja(s) A3 en {}.",
                doc.title(),
                sheets.len(),
                path.display()
            )),
            Err(e) => self.complain(format!("No se pudo exportar: {e}.")),
        }
    }
}

/// The rows of a schedule, totals in bold, numbers to the right.
fn table_grid(ui: &mut Ui, kind: ScheduleKind, table: &archisim_plan::schedules::Table) {
    egui::Grid::new(("schedule-grid", kind))
        .striped(true)
        .min_col_width(40.0)
        .spacing([18.0, 4.0])
        .show(ui, |ui| {
            for c in &table.columns {
                ui.label(egui::RichText::new(c.name.as_ref()).strong());
            }
            ui.end_row();
            let cell = |ui: &mut Ui, i: usize, text: egui::RichText| {
                if table.columns.get(i).is_some_and(|c| c.numeric) {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text)
                    });
                } else {
                    ui.label(text);
                }
            };
            for row in table.rows.iter() {
                for (i, v) in row.iter().enumerate() {
                    cell(ui, i, egui::RichText::new(v));
                }
                ui.end_row();
            }
            if let Some(t) = &table.totals {
                for (i, v) in t.iter().enumerate() {
                    cell(ui, i, egui::RichText::new(v).strong());
                }
                ui.end_row();
            }
        });
}

/// The library folder with the machine formats (`.asmaq`).
pub const MACHINE_FOLDER: &str = "Formatos de máquina";
