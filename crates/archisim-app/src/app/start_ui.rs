//! The start screen (bloque 3 de la revisión del 22/10/2026): the welcome
//! when the program opens without a file, with the projects opened lately
//! as cards with a small plan of each, and the ways to begin — a new
//! project, open, import an IFC, a shared project, the first-steps
//! missions. The list of recent files lives in the preferences; the small
//! plans in the settings folder (`miniaturas/`), drawn when a project is
//! saved or opened.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::app::widgets::SwitchExt;
use archisim_core::Model;
use eframe::egui::{self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, Vec2};

use super::*;
use crate::app::theme::Palette;
use crate::app::widgets::strong_font;

/// How many files the list keeps.
pub const RECENT_MAX: usize = 12;

/// Size of the small plans, in pixels.
const THUMB: [usize; 2] = [320, 200];

/// The sections of the start screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartSection {
    #[default]
    Home,
    Templates,
    Learn,
    Families,
    Questions,
    News,
}

impl StartSection {
    const ALL: [(StartSection, &'static str); 6] = [
        (StartSection::Home, "Inicio"),
        (StartSection::Templates, "Plantillas"),
        (StartSection::Learn, "Aprender"),
        (StartSection::Families, "Familias"),
        (StartSection::Questions, "Preguntas frecuentes"),
        (StartSection::News, "Novedades"),
    ];
}

/// What each version brought, as written for the updates.
const NOVEDADES: &str = include_str!("../../../../docs/NOVEDADES.md");

#[derive(Default)]
pub struct StartScreen {
    pub open: bool,
    pub section: StartSection,
    /// Small plans loaded, by file (`None`: there is none).
    pub(super) thumbs: HashMap<PathBuf, Option<egui::TextureHandle>>,
}

/// Puts `path` first in the list of recent files.
pub fn remember(recent: &mut Vec<String>, path: &Path) {
    let p = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string();
    recent.retain(|r| *r != p);
    recent.insert(0, p);
    recent.truncate(RECENT_MAX);
}

/// Where the small plan of a file is kept.
fn thumb_file(path: &Path) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    crate::prefs::settings_dir().map(|d| {
        d.join("miniaturas")
            .join(format!("{:016x}.png", h.finish()))
    })
}

/// The level a small plan shows: the one with most walls (the ground
/// floor of a house, not its empty roof).
fn thumb_level(model: &Model) -> Option<archisim_core::LevelId> {
    model
        .levels()
        .iter()
        .max_by_key(|l| model.walls().filter(|w| w.level == l.id).count())
        .map(|l| l.id)
}

/// Draws the small plan of a project: its fullest level, fitted with a
/// margin, at 1:200 with thin lines.
pub fn thumbnail(model: &Model) -> Option<egui::ColorImage> {
    let level = thumb_level(model)?;
    let geo = crate::geo::Indexed::new(model);
    let pts: Vec<archisim_core::Point2> = crate::pick::elements_on_level(model, level)
        .into_iter()
        .filter_map(|e| crate::pick::outline(&geo, e))
        .flatten()
        .collect();
    let first = *pts.first()?;
    let (mut lo, mut hi) = pts.iter().fold((first, first), |(lo, hi), p| {
        (
            archisim_core::Point2::new(lo.x.min(p.x), lo.y.min(p.y)),
            archisim_core::Point2::new(hi.x.max(p.x), hi.y.max(p.y)),
        )
    });
    // Fitted to the picture's proportions, with a margin.
    let (w, h) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
    let aspect = THUMB[0] as f64 / THUMB[1] as f64;
    let (w2, h2) = if w / h > aspect {
        (w, w / aspect)
    } else {
        (h * aspect, h)
    };
    let c = (lo + hi) * 0.5;
    let half = archisim_core::Point2::new(w2 * 0.56, h2 * 0.56);
    lo = c - half;
    hi = c + half;
    let options = archisim_plan::PlanOptions {
        viewport: Some((lo, hi)),
        scale: 200.0,
        thin_lines: true,
        ..archisim_plan::PlanOptions::default()
    };
    let image = crate::plan_image::rasterize_with(model, level, THUMB, &options);
    // On white paper, as in the plan.
    let mut out = egui::ColorImage::new(THUMB, vec![Color32::WHITE; THUMB[0] * THUMB[1]]);
    for (o, p) in out.pixels.iter_mut().zip(&image.pixels) {
        let a = p.a() as u32;
        let mix = |c: u8| (c as u32 + (255 - a)).min(255) as u8;
        *o = Color32::from_rgb(mix(p.r()), mix(p.g()), mix(p.b()));
    }
    Some(out)
}

/// Keeps the small plan of `path` in the settings folder.
pub fn save_thumbnail(path: &Path, model: &Model) {
    if cfg!(test) {
        return;
    }
    let (Some(file), Some(image)) = (thumb_file(&canonical(path)), thumbnail(model)) else {
        return;
    };
    let rgb: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|p| [p.r(), p.g(), p.b()])
        .collect();
    let png = archisim_export::png::encode_rgb(THUMB[0] as u32, THUMB[1] as u32, &rgb, 96.0);
    if let Some(dir) = file.parent() {
        let _ = crate::files::create_dir_all(dir);
    }
    let _ = crate::files::write(file, png);
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Reads a small plan back.
fn load_thumbnail(path: &Path) -> Option<egui::ColorImage> {
    let file = std::fs::File::open(thumb_file(path)?).ok()?;
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        _ => return None,
    };
    let pixels = buf[..w * h * channels]
        .chunks(channels)
        .map(|c| Color32::from_rgb(c[0], c[1], c[2]))
        .collect();
    Some(egui::ColorImage::new([w, h], pixels))
}

/// When a file was last changed, as people say it.
fn when(path: &Path) -> Option<String> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let ago = std::time::SystemTime::now()
        .duration_since(modified)
        .ok()?
        .as_secs();
    Some(match ago {
        0..=59 => "hace un momento".to_string(),
        60..=3599 => format!("hace {} min", ago / 60),
        3600..=86_399 => format!("hace {} h", ago / 3600),
        86_400..=172_799 => "ayer".to_string(),
        172_800..=604_799 => format!("hace {} días", ago / 86_400),
        _ => {
            let secs = modified
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_secs() as i64;
            let (y, m, d) = civil(secs.div_euclid(86_400));
            format!("{d}/{m}/{y}")
        }
    })
}

/// Year, month and day of a count of days since 1970-01-01.
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

/// What the start screen asked for.
enum Choice {
    New,
    FromTemplate,
    Template(PathBuf),
    Library,
    Updates,
    UpdateWindow,
    Open,
    Import,
    Team,
    Recent(PathBuf),
    Forget(String),
    Missions,
    /// One of the projects open (its tab).
    Project(usize),
    Close,
}

impl ArchiSimApp {
    /// Opens a file of the recent list, by its kind.
    pub(super) fn open_recent(&mut self, path: &Path) {
        // Already open: it is shown, not opened twice.
        let same = |q: &Path| {
            q == path || matches!((q.canonicalize(), path.canonicalize()), (Ok(a), Ok(b)) if a == b)
        };
        if let Some(i) = self
            .open_projects()
            .iter()
            .position(|o| o.path.as_deref().is_some_and(same))
        {
            self.start.open = false;
            self.switch_project(i);
            return;
        }
        if !path.exists() {
            self.complain(format!("No se encuentra {}.", path.display()));
            return;
        }
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if ext == archisim_team::EXTENSION {
            self.open_team(path);
        } else if ext == "ifc" {
            self.guarded(Pending::Import(Some(path.to_path_buf())));
        } else {
            self.guarded(Pending::Open(Some(path.to_path_buf())));
        }
    }

    /// Notes a file opened or saved: first in the recent list, with its
    /// small plan.
    pub(super) fn note_recent(&mut self, path: &Path) {
        remember(&mut self.prefs.recent, path);
        save_thumbnail(path, &self.ed.shown());
        self.start.thumbs.remove(&canonical(path));
    }

    /// The «Abrir reciente» menu.
    pub(super) fn recent_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Abrir reciente", |ui| {
            if self.prefs.recent.is_empty() {
                ui.label("Todavía no hay ninguno.");
            }
            let mut open = None;
            for r in &self.prefs.recent {
                let p = PathBuf::from(r);
                let name = p
                    .file_name()
                    .map_or_else(|| r.clone(), |n| n.to_string_lossy().into_owned());
                if ui.button(name).on_hover_text(r).clicked() {
                    open = Some(p);
                    ui.close();
                }
            }
            if let Some(p) = open {
                self.open_recent(&p);
            }
        });
        if ui.button("Pantalla de inicio").clicked() {
            self.start.open = true;
            ui.close();
        }
    }

    /// The start screen, while it is open: a window of its own (W6), not
    /// a box over the program. On the left, the mark and the sections; on
    /// the right, the section chosen.
    pub(super) fn start_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = Palette::current(&ctx);
        // It offers the missions: the welcome card is not needed.
        self.prefs.welcomed = true;
        let full = ui.max_rect();
        ui.painter().rect_filled(full, CornerRadius::ZERO, p.ground);
        let mut choice = None;
        let side = 250.0;
        let left = Rect::from_min_size(full.min, Vec2::new(side, full.height()));
        let right = Rect::from_min_max(egui::pos2(full.min.x + side, full.min.y), full.max);
        ui.painter().rect_filled(left, CornerRadius::ZERO, p.panel);
        ui.painter()
            .vline(left.right(), left.y_range(), Stroke::new(1.0, p.line));
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(left.shrink2(Vec2::new(18.0, 22.0))),
            |ui| {
                self.start_side(ui, &p, &mut choice);
            },
        );
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(right.shrink2(Vec2::new(36.0, 28.0))),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("start-page")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.start.section {
                        StartSection::Home => self.start_home(ui, &p, &mut choice),
                        StartSection::Templates => self.start_templates(ui, &p, &mut choice),
                        StartSection::Learn => self.start_learn(ui, &p, &mut choice),
                        StartSection::Families => self.start_families(ui, &p, &mut choice),
                        StartSection::Questions => start_questions(ui, &p),
                        StartSection::News => self.start_news(ui, &p, &mut choice),
                    });
            },
        );
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            choice = Some(Choice::Close);
        }
        self.start_choice(choice);
    }

    fn start_choice(&mut self, choice: Option<Choice>) {
        match choice {
            Some(Choice::New) => {
                self.start.open = false;
                self.guarded(Pending::New);
            }
            Some(Choice::FromTemplate) => {
                self.start.open = false;
                self.guarded(Pending::FromTemplate(None));
            }
            Some(Choice::Template(path)) => {
                self.start.open = false;
                self.guarded(Pending::FromTemplate(Some(path)));
            }
            Some(Choice::Open) => self.guarded(Pending::Open(None)),
            Some(Choice::Import) => self.guarded(Pending::Import(None)),
            Some(Choice::Team) => self.pick_team_folder(),
            Some(Choice::Recent(path)) => self.open_recent(&path),
            Some(Choice::Forget(r)) => self.prefs.recent.retain(|x| *x != r),
            Some(Choice::Missions) => {
                self.start.open = false;
                self.missions.window_open = true;
                self.prefs.welcomed = true;
            }
            Some(Choice::Library) => {
                self.start.open = false;
                self.library.open = true;
            }
            Some(Choice::Updates) => self.check_for_updates(false),
            Some(Choice::UpdateWindow) => self.update.open = true,
            Some(Choice::Project(i)) => {
                self.start.open = false;
                self.switch_project(i);
            }
            Some(Choice::Close) => self.start.open = false,
            None => {}
        }
    }

    /// The mark, the sections and the ways out.
    fn start_side(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
            super::logo::paint(ui.painter(), r);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("ArchiSim")
                        .font(strong_font(20.0))
                        .color(p.text),
                );
                ui.label(
                    egui::RichText::new(format!("versión {}", env!("CARGO_PKG_VERSION")))
                        .small()
                        .color(p.muted),
                );
            });
        });
        ui.add_space(26.0);
        for (s, name) in StartSection::ALL {
            let on = self.start.section == s;
            let (r, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
            if on {
                ui.painter()
                    .rect_filled(r, CornerRadius::same(8), p.accent_soft);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(8), p.raised);
            }
            ui.painter().text(
                r.left_center() + Vec2::new(12.0, 0.0),
                Align2::LEFT_CENTER,
                name,
                if on {
                    strong_font(13.5)
                } else {
                    egui::FontId::proportional(13.5)
                },
                if on { p.accent } else { p.text },
            );
            if resp.clicked() {
                self.start.section = s;
            }
            ui.add_space(2.0);
        }
        // A new version, here in front, where it is seen.
        let newer = self
            .update
            .found
            .as_ref()
            .filter(|r| crate::updates::is_newer(&r.version, crate::updates::CURRENT))
            .map(|r| r.version.clone());
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            let back = if self.open_projects().is_empty() {
                "Seguir sin abrir nada (Esc)"
            } else {
                "Volver al proyecto (Esc)"
            };
            if ui.link(back).clicked() {
                *choice = Some(Choice::Close);
            }
            ui.add_space(10.0);
            if let Some(v) = newer {
                egui::Frame::new()
                    .fill(p.accent_soft)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("Hay una versión nueva: la {v}"))
                                .font(strong_font(12.5))
                                .color(p.text),
                        );
                        if ui.button("Ver novedades y actualizar").clicked() {
                            *choice = Some(Choice::UpdateWindow);
                        }
                    });
            }
        });
    }

    fn start_heading(ui: &mut egui::Ui, p: &Palette, title: &str, sub: &str) {
        ui.label(
            egui::RichText::new(title)
                .font(strong_font(24.0))
                .color(p.text),
        );
        ui.add_space(4.0);
        ui.label(egui::RichText::new(sub).color(p.muted));
        ui.add_space(18.0);
    }

    /// Begin: the ways to start and the recent projects.
    fn start_home(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        Self::start_heading(
            ui,
            p,
            "Bienvenido",
            "Empieza un proyecto o sigue con uno de los últimos.",
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            let ways: [(&str, &str, Choice, bool); 5] = [
                (
                    "Proyecto nuevo",
                    "Con la plantilla de ArchiSim",
                    Choice::New,
                    true,
                ),
                (
                    "Desde plantilla",
                    "Con las plantas, tipos y planos de otra",
                    Choice::FromTemplate,
                    false,
                ),
                ("Abrir", "Un proyecto .archisim", Choice::Open, false),
                (
                    "Importar IFC",
                    "De ArchiCAD, Revit u otro",
                    Choice::Import,
                    false,
                ),
                ("En equipo", "Una carpeta compartida", Choice::Team, false),
            ];
            for (title, sub, c, accent) in ways {
                if way_card(ui, p, title, sub, accent) {
                    *choice = Some(c);
                }
            }
        });
        ui.add_space(26.0);
        if let Some(c) = self.start_open_projects(ui, p) {
            *choice = Some(c);
        }
        let size = Vec2::new(ui.available_width(), 10_000.0);
        if let Some(c) = self.start_recent(ui, p, size) {
            *choice = Some(c);
        }
    }

    /// The projects open now, to go back to one of them.
    fn start_open_projects(&self, ui: &mut egui::Ui, p: &Palette) -> Option<Choice> {
        let open = self.open_projects();
        if open.is_empty() {
            return None;
        }
        ui.label(
            egui::RichText::new("Abiertos")
                .font(strong_font(13.0))
                .color(p.text),
        );
        ui.add_space(6.0);
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            for (i, o) in open.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(240.0, 54.0), Sense::click());
                let fill = if resp.hovered() {
                    p.accent_soft
                } else {
                    p.panel
                };
                ui.painter().rect_filled(r, CornerRadius::same(10), fill);
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(10),
                    Stroke::new(1.0, if o.here { p.accent } else { p.line }),
                    egui::StrokeKind::Inside,
                );
                let name = format!("{}{}", if o.modified { "● " } else { "" }, o.name);
                let clip = r.shrink(8.0);
                ui.painter().with_clip_rect(clip).text(
                    r.left_top() + Vec2::new(12.0, 10.0),
                    Align2::LEFT_TOP,
                    name,
                    strong_font(13.0),
                    p.text,
                );
                let below = match (&o.path, o.here) {
                    (_, true) => "En la ventana".to_string(),
                    (Some(path), false) => path
                        .file_name()
                        .map(|f| f.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    (None, false) => "Sin guardar".to_string(),
                };
                ui.painter().with_clip_rect(clip).text(
                    r.left_bottom() + Vec2::new(12.0, -10.0),
                    Align2::LEFT_BOTTOM,
                    below,
                    egui::FontId::proportional(11.5),
                    p.muted,
                );
                if resp
                    .on_hover_text(
                        o.path
                            .as_ref()
                            .map_or(String::new(), |q| q.display().to_string()),
                    )
                    .clicked()
                {
                    chosen = Some(if o.here {
                        Choice::Close
                    } else {
                        Choice::Project(i)
                    });
                }
            }
        });
        ui.add_space(22.0);
        chosen
    }

    /// Templates: ArchiSim's, those of the library's «Plantillas» folder
    /// and any other project as a template.
    fn start_templates(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        Self::start_heading(
            ui,
            p,
            "Plantillas",
            "Un proyecto nuevo con las plantas, tipos, materiales, plantillas de vista y planos de otro, sin lo dibujado.",
        );
        let folder = crate::editor::library::library_dir().join("Plantillas");
        let mut found: Vec<PathBuf> = std::fs::read_dir(&folder)
            .map(|d| {
                d.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case(archisim_file::EXTENSION))
                    })
                    .collect()
            })
            .unwrap_or_default();
        found.sort();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            if way_card(
                ui,
                p,
                "Plantilla de ArchiSim",
                "Materiales, tipos, estilos y planos de partida",
                true,
            ) {
                *choice = Some(Choice::New);
            }
            for f in &found {
                let name = f
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if way_card(
                    ui,
                    p,
                    &name,
                    "De la carpeta Plantillas de tu biblioteca",
                    false,
                ) {
                    *choice = Some(Choice::Template(f.clone()));
                }
            }
            if way_card(
                ui,
                p,
                "Otra plantilla…",
                "Cualquier proyecto sirve de plantilla",
                false,
            ) {
                *choice = Some(Choice::FromTemplate);
            }
        });
        ui.add_space(14.0);
        ui.label(
            egui::RichText::new(format!(
                "Guarda las tuyas con Archivo → «Guardar como plantilla…» en {}: saldrán aquí.",
                folder.display()
            ))
            .small()
            .color(p.muted),
        );
    }

    /// Learn: the first-steps missions and each tool with its animation.
    fn start_learn(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        Self::start_heading(
            ui,
            p,
            "Aprender",
            "Cada herramienta, qué hace y qué sale de ella. Las misiones te llevan de la mano dentro del programa.",
        );
        if way_card(
            ui,
            p,
            &format!(
                "Primeros pasos: {} misiones",
                crate::missions::MISSIONS.len()
            ),
            "Te enseñan dónde está cada cosa, paso a paso",
            true,
        ) {
            *choice = Some(Choice::Missions);
        }
        ui.add_space(18.0);
        let card_w = 260.0;
        let cols = ((ui.available_width() + 16.0) / (card_w + 16.0))
            .floor()
            .max(1.0) as usize;
        egui::Grid::new("start-guides")
            .spacing(Vec2::new(16.0, 18.0))
            .show(ui, |ui| {
                for (i, g) in super::guides::GUIDES.iter().enumerate() {
                    egui::Frame::new()
                        .fill(p.panel)
                        .stroke(Stroke::new(1.0, p.line))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 20.0);
                            ui.set_min_height(250.0);
                            super::guides::card(ui, g, card_w - 20.0);
                        });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    /// Families: what they are and where to make and bring them.
    fn start_families(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        Self::start_heading(
            ui,
            p,
            "Familias",
            "Puertas, ventanas y objetos salen de recetas de texto (.asfam): sus medidas, sus piezas y cómo se dibujan a cada escala.",
        );
        for (title, text) in [
            (
                "Un tipo de una familia",
                "En «Tipos y materiales», elige una familia y crea un tipo: cambia sus medidas, sus materiales y su dibujo en planta; las vistas previas en planta, alzado, sección y 3D cambian a la vez.",
            ),
            (
                "Familias de tu estudio",
                "En la carpeta de tu biblioteca, cada .asfam es una familia y su catálogo de tipos. La Biblioteca las carga, las actualiza en tus proyectos y quita los tipos que no se usan.",
            ),
            (
                "Escribir una receta",
                "Una receta dice sus parámetros, su cuerpo en 3D, su dibujo a 1:50, 1:100 y de presentación, y lo que exporta al IFC. Cómo se escriben, en docs/FAMILIAS.md.",
            ),
        ] {
            ui.label(egui::RichText::new(title).font(strong_font(14.0)).color(p.text));
            ui.add_space(2.0);
            ui.label(egui::RichText::new(text).color(p.text));
            ui.add_space(14.0);
        }
        if way_card(
            ui,
            p,
            "Abrir la Biblioteca",
            "Cargar, actualizar y purgar familias y tipos",
            true,
        ) {
            *choice = Some(Choice::Library);
        }
    }

    /// News: what each version brought, and keeping up to date.
    fn start_news(&mut self, ui: &mut egui::Ui, p: &Palette, choice: &mut Option<Choice>) {
        Self::start_heading(
            ui,
            p,
            "Novedades",
            "Lo que trae cada versión. ArchiSim te avisa de las nuevas al abrirse.",
        );
        ui.horizontal(|ui| {
            if ui
                .switch(
                    &mut self.prefs.check_updates,
                    "Buscar versiones nuevas al abrir",
                )
                .changed()
            {
                self.prefs.save();
            }
            ui.add_space(12.0);
            if ui.button("Buscar ahora").clicked() {
                *choice = Some(Choice::Updates);
            }
            if self.update.check.is_some() {
                ui.spinner();
            }
        });
        ui.add_space(14.0);
        news(ui, p, NOVEDADES, 4);
    }
    /// The projects opened lately, as cards.
    fn start_recent(&mut self, ui: &mut egui::Ui, p: &Palette, size: Vec2) -> Option<Choice> {
        let mut choice = None;
        ui.vertical(|ui| {
            ui.add_space(20.0);
            ui.label(egui::RichText::new("Recientes").font(strong_font(15.0)).color(p.text));
            ui.add_space(8.0);
            if self.prefs.recent.is_empty() {
                ui.add_space(40.0);
                ui.label(
                    egui::RichText::new(
                        "Aquí saldrán los proyectos que abras o guardes, con un dibujo de su planta.",
                    )
                    .color(p.muted),
                );
                return;
            }
            let card = Vec2::new(176.0, 160.0);
            let cols = ((size.x - 24.0) / (card.x + 10.0)).floor().max(1.0) as usize;
            egui::ScrollArea::vertical()
                .max_height(size.y - 64.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let recent = self.prefs.recent.clone();
                    egui::Grid::new("start-recent")
                        .spacing(Vec2::new(10.0, 10.0))
                        .show(ui, |ui| {
                            for (i, r) in recent.iter().enumerate() {
                                if let Some(c) = self.recent_card(ui, p, r, card) {
                                    choice = Some(c);
                                }
                                if (i + 1) % cols == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });
        });
        choice
    }

    fn recent_card(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        r: &str,
        card: Vec2,
    ) -> Option<Choice> {
        let path = PathBuf::from(r);
        let exists = path.exists();
        let (rect, resp) = ui.allocate_exact_size(card, Sense::click());
        let painter = ui.painter_at(rect);
        let hovered = resp.hovered() && exists;
        painter.rect(
            rect,
            CornerRadius::same(8),
            if hovered { p.accent_soft } else { p.raised },
            Stroke::new(1.0, if hovered { p.accent } else { p.line }),
            egui::StrokeKind::Inside,
        );
        let pic = Rect::from_min_size(
            rect.min + Vec2::new(6.0, 6.0),
            Vec2::new(card.x - 12.0, 100.0),
        );
        let tex = self
            .start
            .thumbs
            .entry(canonical(&path))
            .or_insert_with(|| {
                load_thumbnail(&canonical(&path)).map(|img| {
                    ui.ctx()
                        .load_texture(format!("thumb-{r}"), img, egui::TextureOptions::LINEAR)
                })
            })
            .clone();
        painter.rect_filled(pic, CornerRadius::same(5), Color32::WHITE);
        match tex {
            Some(t) => {
                // Fitted, keeping its proportions.
                let [w, h] = t.size().map(|v| v as f32);
                let k = (pic.width() / w).min(pic.height() / h);
                let r = Rect::from_center_size(pic.center(), Vec2::new(w * k, h * k));
                painter.image(
                    t.id(),
                    r,
                    Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                    if exists {
                        Color32::WHITE
                    } else {
                        Color32::from_white_alpha(90)
                    },
                );
            }
            None => {
                let kind = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_uppercase())
                    .unwrap_or_default();
                painter.text(
                    pic.center(),
                    Align2::CENTER_CENTER,
                    kind,
                    strong_font(18.0),
                    p.faint,
                );
            }
        }
        // A shared project is known by its folder.
        let team = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(archisim_team::EXTENSION));
        let named = if team {
            path.parent()
        } else {
            Some(path.as_path())
        };
        let name = named
            .and_then(|p| if team { p.file_name() } else { p.file_stem() })
            .map_or_else(|| r.to_string(), |n| n.to_string_lossy().into_owned());
        let text_x = rect.left() + 8.0;
        let mut y = pic.bottom() + 8.0;
        let fit = |s: &str, n: usize| {
            if s.chars().count() > n {
                format!("{}…", s.chars().take(n - 1).collect::<String>())
            } else {
                s.to_string()
            }
        };
        painter.text(
            egui::pos2(text_x, y),
            Align2::LEFT_TOP,
            fit(&name, 22),
            strong_font(13.0),
            if exists { p.text } else { p.faint },
        );
        y += 18.0;
        let sub = if exists {
            when(&path).unwrap_or_default()
        } else {
            "No se encuentra".to_string()
        };
        painter.text(
            egui::pos2(text_x, y),
            Align2::LEFT_TOP,
            sub,
            egui::FontId::proportional(11.0),
            p.muted,
        );
        let mut choice = None;
        let resp = resp.on_hover_text(r);
        if resp.clicked() && exists {
            choice = Some(Choice::Recent(path.clone()));
        }
        resp.context_menu(|ui| {
            if exists && ui.button("Abrir").clicked() {
                choice = Some(Choice::Recent(path.clone()));
                ui.close();
            }
            if ui.button("Quitar de la lista").clicked() {
                choice = Some(Choice::Forget(r.to_string()));
                ui.close();
            }
        });
        choice
    }
}

/// A card to begin something: a title and a line under it.
fn way_card(ui: &mut egui::Ui, p: &Palette, title: &str, sub: &str, accent: bool) -> bool {
    let size = Vec2::new(210.0, 74.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    let (fill, ink, muted) = if accent {
        (p.accent, Color32::WHITE, Color32::from_white_alpha(210))
    } else if hovered {
        (p.accent_soft, p.text, p.muted)
    } else {
        (p.panel, p.text, p.muted)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(12),
        fill,
        Stroke::new(1.0, if accent || hovered { p.accent } else { p.line }),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.left_top() + Vec2::new(14.0, 14.0),
        Align2::LEFT_TOP,
        title,
        strong_font(14.0),
        ink,
    );
    let galley = ui.painter().layout(
        sub.to_string(),
        egui::FontId::proportional(11.5),
        muted,
        size.x - 28.0,
    );
    ui.painter()
        .galley(rect.left_top() + Vec2::new(14.0, 36.0), galley, muted);
    resp.clicked()
}

/// The frequent questions, with their answers.
const QUESTIONS: &[(&str, &str)] = &[
    (
        "¿Cómo dibujo un muro de una medida exacta?",
        "Pincha el primer punto, mueve el ratón hacia donde va, teclea la longitud en milímetros (4500) y pulsa Intro.",
    ),
    (
        "¿Por qué no se unen dos muros?",
        "Se unen por la prioridad de sus capas; si uno tiene «No permitir unión» en ese extremo, no se une: clic derecho en el extremo para cambiarlo.",
    ),
    (
        "¿Cómo paso un proyecto de ArchiCAD o Revit?",
        "Exporta desde ellos un IFC y ábrelo con «Importar IFC»: muros, forjados, puertas, ventanas, locales y tipos llegan editables.",
    ),
    (
        "¿Cómo entrego los planos?",
        "Con «Entregar», arriba a la derecha: PDF de los planos, DXF, IFC, mediciones y BC3, imágenes y el modelo 3D.",
    ),
    (
        "¿Puedo tener varios proyectos abiertos?",
        "Sí: cada uno en su pestaña de la barra superior. Lo copiado en uno se pega en otro con sus tipos y materiales.",
    ),
    (
        "¿Dónde están mis tipos y familias?",
        "En «Tipos y materiales» los del proyecto; en la Biblioteca los de tu estudio, para cualquier proyecto.",
    ),
    (
        "¿Cómo comparto un proyecto con el estudio?",
        "«En equipo» sobre una carpeta compartida (Google Drive, el NAS…): cada uno reserva lo que toca y ve lo de los demás.",
    ),
    (
        "¿Qué hace la Maqueta?",
        "Es el entorno para decorar y presentar: catálogo de muebles, materiales en tarjetas y luz de día, tarde o noche. F4 cambia entre Técnica y Maqueta.",
    ),
];

fn start_questions(ui: &mut egui::Ui, p: &Palette) {
    ArchiSimApp::start_heading(
        ui,
        p,
        "Preguntas frecuentes",
        "Lo que más se pregunta al empezar.",
    );
    for (q, a) in QUESTIONS {
        egui::CollapsingHeader::new(
            egui::RichText::new(*q)
                .font(strong_font(13.5))
                .color(p.text),
        )
        .id_salt(q)
        .show(ui, |ui| {
            ui.label(egui::RichText::new(*a).color(p.text));
            ui.add_space(6.0);
        });
        ui.add_space(4.0);
    }
}

/// The first `versions` versions of NOVEDADES.md: titles and points.
fn news(ui: &mut egui::Ui, p: &Palette, text: &str, versions: usize) {
    let mut seen = 0;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("## ") {
            seen += 1;
            if seen > versions {
                break;
            }
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(format!("Versión {v}"))
                    .font(strong_font(16.0))
                    .color(p.text),
            );
            ui.add_space(4.0);
        } else if seen > 0 {
            if let Some(point) = line.strip_prefix("- ") {
                let plain = point.replace("**", "");
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("•").color(p.accent));
                    ui.label(egui::RichText::new(plain).color(p.text));
                });
                ui.add_space(2.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_files_first_and_without_repeats() {
        let mut r = Vec::new();
        for f in ["/a.archisim", "/b.archisim", "/a.archisim"] {
            remember(&mut r, Path::new(f));
        }
        assert_eq!(
            r,
            vec!["/a.archisim".to_string(), "/b.archisim".to_string()]
        );
        for i in 0..20 {
            remember(&mut r, Path::new(&format!("/p{i}.archisim")));
        }
        assert_eq!(r.len(), RECENT_MAX);
        assert_eq!(r[0], "/p19.archisim");
    }

    #[test]
    fn the_news_shows_the_latest_versions() {
        let first = NOVEDADES
            .lines()
            .find_map(|l| l.strip_prefix("## "))
            .unwrap();
        assert_eq!(
            first,
            env!("CARGO_PKG_VERSION"),
            "NOVEDADES.md starts with this version"
        );
    }

    #[test]
    fn dates_of_files() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_748), (2026, 10, 22));
    }
}
