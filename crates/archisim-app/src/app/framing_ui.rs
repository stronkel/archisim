//! The group «Entramado ligero» of the wall and slab types (roofs take
//! slab types): whether the type's structure layer is a light frame,
//! steel frame or timber frame, and with what studs, tracks, spacing,
//! noggins and boards. What it gives (the members in 3D, the cut list and
//! the panels) is worked out from the model by `archisim_geom::framing`.

use std::path::PathBuf;
use std::sync::Mutex;
use web_time::{Duration, Instant};

use archisim_core::{
    parse_section_catalogue, steel_studs, steel_tracks, timber_sections, BlockKind, Bracing,
    FrameMaterial, FrameSection, Framing, HeaderKind, JoistKind, Layer, Model, PostKind, Sheathing,
    StudMode, TrackFamily, TrussKind,
};
use eframe::egui::{self, Ui};

use super::props;

/// The library folder with the studio's own section catalogues (a
/// supplier's profiles, say): text files with one section a line, read by
/// `parse_section_catalogue`. The program itself carries only generic
/// sections, without brands.
pub const FOLDER: &str = "Perfiles de entramado";

/// How often the folder is looked at again.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

pub fn catalogue_folder() -> PathBuf {
    crate::editor::library::library_dir().join(FOLDER)
}

/// The sections of every catalogue in the library folder, by file name
/// order (read again every few seconds, not every frame).
pub fn library_sections() -> Vec<(FrameMaterial, FrameSection)> {
    type Cache = Option<(Instant, Vec<(FrameMaterial, FrameSection)>)>;
    static CACHE: Mutex<Cache> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < LOOK_AGAIN {
            return list.clone();
        }
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(catalogue_folder())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|x| {
                ["csv", "txt", "tsv"]
                    .iter()
                    .any(|e| x.eq_ignore_ascii_case(e))
            })
        })
        .collect();
    files.sort();
    let list: Vec<_> = files
        .iter()
        .filter_map(|p| std::fs::read(p).ok())
        .flat_map(|b| parse_section_catalogue(&String::from_utf8_lossy(&b)))
        .collect();
    *cache = Some((Instant::now(), list.clone()));
    list
}

/// The generic sections of `material` followed by those of the
/// catalogues: studs (or joists) and tracks. Lipped steel sections of a
/// catalogue go first among the studs, plain U first among the tracks;
/// both lists carry all of them.
pub fn sections_for(
    material: FrameMaterial,
    extra: &[(FrameMaterial, FrameSection)],
) -> (Vec<FrameSection>, Vec<FrameSection>) {
    let (mut studs, mut tracks) = match material {
        FrameMaterial::Steel => (steel_studs(), steel_tracks()),
        FrameMaterial::Timber => (timber_sections(), timber_sections()),
    };
    let mine: Vec<&FrameSection> = extra
        .iter()
        .filter(|(m, _)| *m == material)
        .map(|(_, s)| s)
        .collect();
    let add = |list: &mut Vec<FrameSection>, first: bool| {
        let (a, b): (Vec<&FrameSection>, Vec<&FrameSection>) = mine
            .iter()
            .partition(|s| material == FrameMaterial::Timber || (s.lip > 0.0) == first);
        for s in a.into_iter().chain(b) {
            if !list.iter().any(|x| x.name == s.name) {
                list.push(s.clone());
            }
        }
    };
    add(&mut studs, true);
    add(&mut tracks, false);
    (studs, tracks)
}

/// The boards that can go over a frame.
fn boards() -> Vec<Sheathing> {
    vec![
        Sheathing::osb(),
        Sheathing {
            name: "OSB/3 15 mm".into(),
            thickness: 0.015,
            board: (2.5, 1.25),
        },
        Sheathing {
            name: "Contrachapado fenólico 18 mm".into(),
            thickness: 0.018,
            board: (2.5, 1.25),
        },
        Sheathing {
            name: "Placa de yeso 12,5 mm".into(),
            thickness: 0.0125,
            board: (2.6, 1.2),
        },
        Sheathing {
            name: "Placa de cemento 12,5 mm".into(),
            thickness: 0.0125,
            board: (2.4, 1.2),
        },
    ]
}

/// The group for type `id` with `layers`. Returns the new framing (or
/// `Some(None)` to take it away) when something changed.
pub fn framing_group(
    ui: &mut Ui,
    model: &Model,
    id: u64,
    layers: &[Layer],
    floor: bool,
    extra: &[(FrameMaterial, FrameSection)],
) -> Option<Option<Framing>> {
    let mut out = None;
    let now = model.type_framing(id).cloned();
    let depth = Model::frame_layer(layers).map_or(0.15, |k| layers[k].thickness);
    props::group(
        ui,
        &format!("types-framing-{id}"),
        "Entramado ligero",
        |ui| {
            let mut on = now.is_some();
            props::row(
            ui,
            "Entramado",
            "La capa de estructura del tipo es un entramado ligero: ArchiSim coloca los montantes, canales, dinteles, viguetas o cabios en cada elemento de este tipo y saca su despiece (Archivo → Exportar)",
            |ui, _| {
                super::widgets::switch(ui, &mut on, "");
            },
        );
            if on != now.is_some() {
                out = Some(on.then(|| Framing::for_depth(FrameMaterial::Steel, depth)));
                return;
            }
            let Some(f) = now.clone() else {
                ui.label(
                egui::RichText::new(
                    "Actívalo para levantar los muros, forjados y cubiertas de este tipo en steel frame o en madera.",
                )
                .small()
                .color(super::theme::Palette::current(ui.ctx()).muted),
            );
                return;
            };
            let mut next = f.clone();
            props::row(ui, "Sistema", "", |ui, w| {
                next.material = props::choice(
                    ui,
                    ("fr-mat", id),
                    w,
                    f.material,
                    &[
                        (FrameMaterial::Steel, "Steel frame (acero)"),
                        (FrameMaterial::Timber, "Madera C24"),
                    ],
                );
            });
            if next.material != f.material {
                let mut g = Framing::for_depth(next.material, depth);
                g.spacing = f.spacing;
                g.noggins = f.noggins;
                g.sheathing = f.sheathing.clone();
                g.layout = f.layout;
                out = Some(Some(g));
                return;
            }
            let (mut studs, mut tracks) = sections_for(f.material, extra);
            // A section that came from a catalogue no longer in the
            // library is still shown, as it is.
            for (list, now) in [(&mut studs, &f.stud), (&mut tracks, &f.track)] {
                if !list.iter().any(|s| s.name == now.name) {
                    list.push(now.clone());
                }
            }
            let pick =
                |ui: &mut Ui, salt: &str, w: f32, list: &[FrameSection], now: &FrameSection| {
                    let at = list
                        .iter()
                        .position(|s| s.name == now.name)
                        .unwrap_or(usize::MAX);
                    let names: Vec<(usize, &str)> = list
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, s.name.as_str()))
                        .collect();
                    let v = props::choice(ui, (salt, id), w, at, &names);
                    (v != at).then(|| list.get(v).cloned()).flatten()
                };
            let (main, edge) = if floor {
                ("Viguetas / cabios", "Zunchos")
            } else {
                ("Montantes", "Canales / durmientes")
            };
            props::row(ui, main, "Perfil de las piezas principales (canto × ala × pestaña × espesor en acero; ancho × canto en madera)", |ui, w| {
            if let Some(s) = pick(ui, "fr-stud", w, &studs, &f.stud) {
                next.stud = s;
            }
        });
            props::row(
                ui,
                edge,
                "Perfil de los bordes, travesaños y antepechos",
                |ui, w| {
                    if let Some(s) = pick(ui, "fr-track", w, &tracks, &f.track) {
                        next.track = s;
                    }
                },
            );
            props::row(
                ui,
                "Separación",
                "Entre ejes de montantes, viguetas o cabios",
                |ui, w| {
                    let mm = (f.spacing * 1000.0).round() as u32;
                    let v = props::choice(
                        ui,
                        ("fr-sp", id),
                        w,
                        mm,
                        &[
                            (300, "300 mm"),
                            (400, "400 mm"),
                            (488, "488 mm"),
                            (600, "600 mm"),
                            (625, "625 mm"),
                        ],
                    );
                    next.spacing = v as f64 / 1000.0;
                },
            );
            props::row(
            ui,
            "Travesaños",
            "Una fila de travesaños (bloqueos) a media altura entre montantes, o de riostras a media luz entre viguetas",
            |ui, _| {
                super::widgets::switch(ui, &mut next.noggins, "");
            },
        );
            if !floor {
                layout_rows(ui, id, &f, &mut next);
            } else {
                props::row(
                    ui,
                    "Viguetas",
                    "En los forjados: viguetas sencillas, vigas en cajón (dos C cerradas pestaña con pestaña) o cerchas de forjado en celosía, por las que pasan conductos y tuberías",
                    |ui, w| {
                        let all: Vec<(JoistKind, &str)> =
                            JoistKind::ALL.iter().map(|k| (*k, k.name())).collect();
                        next.layout.joists =
                            props::choice(ui, ("fr-joists", id), w, f.layout.joists, &all);
                    },
                );
                props::row(
                    ui,
                    "Cerchas",
                    "En las cubiertas a dos aguas: lo que va dentro de cada par de cabios con su tirante (pendolón, Howe, Pratt, Fink, Warren o habitable, con dos montantes y un puente para el bajo cubierta)",
                    |ui, w| {
                        let all: Vec<(TrussKind, &str)> =
                            TrussKind::ALL.iter().map(|k| (*k, k.name())).collect();
                        next.layout.truss =
                            props::choice(ui, ("fr-truss", id), w, f.layout.truss, &all);
                    },
                );
            }
            props::row(ui, "Tablero", "El tablero de arriostramiento sobre una cara (para la compra y el peso de los paneles)", |ui, w| {
            let list = boards();
            let at = f
                .sheathing
                .as_ref()
                .and_then(|s| list.iter().position(|b| b.name == s.name))
                .map_or(0, |i| i + 1);
            let mut names: Vec<(usize, &str)> = vec![(0, "Sin tablero")];
            names.extend(list.iter().enumerate().map(|(i, b)| (i + 1, b.name.as_str())));
            let v = props::choice(ui, ("fr-board", id), w, at, &names);
            if v != at {
                next.sheathing = if v == 0 { None } else { list.get(v - 1).cloned() };
            }
        });
            if f.stud.depth > depth + 0.006 {
                ui.label(
                    egui::RichText::new(format!(
                    "El perfil tiene más canto ({:.0} mm) que la capa de estructura ({:.0} mm).",
                    f.stud.depth * 1000.0,
                    depth * 1000.0
                ))
                    .small()
                    .color(super::theme::Palette::current(ui.ctx()).bad),
                );
            }
            ui.label(
                egui::RichText::new(format!(
                    "Comprobación de los perfiles en Colaboración → Cálculo de la estructura. Tus catálogos de perfiles, en la carpeta «{FOLDER}» de la biblioteca."
                ))
                .small()
                .color(super::theme::Palette::current(ui.ctx()).muted),
            );
            if next != f {
                out = Some(Some(next));
            }
        },
    );
    out
}

/// The «Entramado ligero» group of a column or beam type: whether it is
/// built up of light-frame members, of which section, and how. Returns the
/// new framing (or `Some(None)` to take it away) when something changed.
pub fn member_framing_group(
    ui: &mut Ui,
    model: &Model,
    id: u64,
    beam: bool,
    extra: &[(FrameMaterial, FrameSection)],
) -> Option<Option<Framing>> {
    let mut out = None;
    let now = model.type_framing(id).cloned();
    props::group(
        ui,
        &format!("member-framing-{id}"),
        "Entramado ligero",
        |ui| {
            let mut on = now.is_some();
            props::row(
                ui,
                "Entramado",
                if beam {
                    "La viga se hace con perfiles de entramado: una pieza, dos en cajón o una celosía tan alta como su sección, con tornapuntas a los pilares de entramado si se quiere (un pórtico ligero)"
                } else {
                    "El pilar se hace con montantes de entramado: uno, dos espalda con espalda, un cajón o tres"
                },
                |ui, _| {
                    super::widgets::switch(ui, &mut on, "");
                },
            );
            if on != now.is_some() {
                out = Some(on.then(|| {
                    let mut f = Framing::for_depth(FrameMaterial::Steel, 0.15);
                    f.layout.ends = PostKind::Box;
                    f.layout.joists = JoistKind::Box;
                    f
                }));
                return;
            }
            let Some(f) = now.clone() else {
                return;
            };
            let mut next = f.clone();
            props::row(ui, "Sistema", "", |ui, w| {
                next.material = props::choice(
                    ui,
                    ("mfr-mat", id),
                    w,
                    f.material,
                    &[
                        (FrameMaterial::Steel, "Steel frame (acero)"),
                        (FrameMaterial::Timber, "Madera C24"),
                    ],
                );
            });
            if next.material != f.material {
                let mut g = Framing::for_depth(next.material, f.stud.depth);
                g.layout = f.layout;
                out = Some(Some(g));
                return;
            }
            let (mut studs, _) = sections_for(f.material, extra);
            if !studs.iter().any(|s| s.name == f.stud.name) {
                studs.push(f.stud.clone());
            }
            props::row(ui, "Perfil", "El perfil de cada pieza", |ui, w| {
                let at = studs
                    .iter()
                    .position(|s| s.name == f.stud.name)
                    .unwrap_or(usize::MAX);
                let names: Vec<(usize, &str)> = studs
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (i, s.name.as_str()))
                    .collect();
                let v = props::choice(ui, ("mfr-stud", id), w, at, &names);
                if let Some(s) = (v != at).then(|| studs.get(v).cloned()).flatten() {
                    next.stud = s.clone();
                    next.track = s;
                }
            });
            if beam {
                props::row(ui, "Composición", "Una pieza, dos C cerradas pestaña con pestaña o una celosía con cordones planos", |ui, w| {
                let all = [
                    (JoistKind::Plain, "Una pieza"),
                    (JoistKind::Box, "En cajón"),
                    (JoistKind::Truss, "En celosía"),
                ];
                next.layout.joists = props::choice(ui, ("mfr-beam", id), w, f.layout.joists, &all);
            });
                props::row(ui, "Tornapuntas", "Bajo cada extremo que llega a un pilar de entramado, una diagonal del pilar a la viga", |ui, _| {
                super::widgets::switch(ui, &mut next.layout.knees, "");
            });
            } else {
                props::row(
                    ui,
                    "Composición",
                    "Cómo se juntan los montantes del pilar",
                    |ui, w| {
                        let all = [
                            (PostKind::Single, "Un montante"),
                            (PostKind::Double, "Dos espalda con espalda"),
                            (PostKind::Box, "Cajón (dos en C cerradas)"),
                            (PostKind::Triple, "Tres montantes"),
                        ];
                        next.layout.ends =
                            props::choice(ui, ("mfr-col", id), w, f.layout.ends, &all);
                    },
                );
            }
            if next != f {
                out = Some(Some(next));
            }
        },
    );
    out
}

/// How the studs of a wall are laid and finished: what the roll-former is
/// set up for.
fn layout_rows(ui: &mut Ui, id: u64, f: &Framing, next: &mut Framing) {
    let posts: Vec<(PostKind, &str)> = PostKind::ALL.iter().map(|k| (*k, k.name())).collect();
    if f.material == FrameMaterial::Steel {
        props::row(
            ui,
            "Canales",
            "C en canal U: los montantes entran en un canal sin pestañas. C en canal C: el canal es el mismo perfil que los montantes, con la pestaña cortada donde entra cada uno (una sola bobina en la perfiladora)",
            |ui, w| {
                let all: Vec<(TrackFamily, &str)> =
                    TrackFamily::ALL.iter().map(|k| (*k, k.name())).collect();
                next.layout.family =
                    props::choice(ui, ("fr-family", id), w, f.layout.family, &all);
            },
        );
    }
    props::row(
        ui,
        "Montantes",
        "Sencillos, o dobles espalda con espalda (alma con alma) para los muros más cargados",
        |ui, w| {
            let all: Vec<(StudMode, &str)> = StudMode::ALL.iter().map(|k| (*k, k.name())).collect();
            next.layout.studs = props::choice(ui, ("fr-studs", id), w, f.layout.studs, &all);
        },
    );
    props::row(
        ui,
        "Extremos del muro",
        "Lo que va en cada extremo de un muro: uno, dos o tres montantes, o un cajón de dos en C cerradas pestaña con pestaña",
        |ui, w| {
            next.layout.ends = props::choice(ui, ("fr-ends", id), w, f.layout.ends, &posts);
        },
    );
    props::row(
        ui,
        "Encuentros en T",
        "En un muro donde otro llega de frente: un montante en el centro, uno a cada lado del otro muro (para atornillar su canal y las placas de las dos caras), un cajón o los tres",
        |ui, w| {
            next.layout.tees = props::choice(ui, ("fr-tees", id), w, f.layout.tees, &posts);
        },
    );
    props::row(
        ui,
        "Volteados",
        "Los montantes abren hacia el final del muro en lugar de hacia su inicio",
        |ui, _| {
            super::widgets::switch(ui, &mut next.layout.flipped, "");
        },
    );
    props::row(
        ui,
        "En la rejilla del proyecto",
        "Los montantes se replantean cada separación desde el origen del proyecto, no desde el inicio de cada muro: así quedan uno encima de otro entre plantas y en línea a lo largo de varios muros",
        |ui, _| {
            super::widgets::switch(ui, &mut next.layout.on_grid, "");
        },
    );
    if f.noggins {
        props::row(
            ui,
            "Filas de travesaños",
            "Cuántas filas de bloqueo hay entre el canal de abajo y el de arriba, repartidas a la misma distancia",
            |ui, w| {
                next.layout.rows = props::choice(
                    ui,
                    ("fr-rows", id),
                    w,
                    f.layout.rows.clamp(1, 4),
                    &[(1, "Una"), (2, "Dos"), (3, "Tres"), (4, "Cuatro")],
                );
            },
        );
        props::row(
            ui,
            "Bloqueo",
            "Travesaños en línea, al tresbolillo (uno arriba y otro abajo, para atornillarlos de frente), flejes por las dos caras o travesaños y flejes",
            |ui, w| {
                let all: Vec<(BlockKind, &str)> =
                    BlockKind::ALL.iter().map(|k| (*k, k.name())).collect();
                next.layout.blocking =
                    props::choice(ui, ("fr-block", id), w, f.layout.blocking, &all);
            },
        );
    }
    props::row(
        ui,
        "Arriostramiento",
        "Cruces de San Andrés de fleje con cartelas en las esquinas, en los paneles sin huecos: por una cara o por las dos",
        |ui, w| {
            let all: Vec<(Bracing, &str)> = Bracing::ALL.iter().map(|k| (*k, k.name())).collect();
            next.layout.bracing = props::choice(ui, ("fr-brace", id), w, f.layout.bracing, &all);
        },
    );
    props::row(
        ui,
        "Dintel",
        "Sobre cada hueco: un cajón de dos C, dos C espalda con espalda o una cercha (dos canales con montantes y diagonales) para luces grandes",
        |ui, w| {
            let all: Vec<(HeaderKind, &str)> =
                HeaderKind::ALL.iter().map(|k| (*k, k.name())).collect();
            next.layout.header = props::choice(ui, ("fr-header", id), w, f.layout.header, &all);
        },
    );
    props::row(
        ui,
        "Montantes de apoyo",
        "A cada lado del hueco, los que recogen el dintel",
        |ui, w| {
            next.layout.jacks = props::choice(
                ui,
                ("fr-jacks", id),
                w,
                f.layout.jacks.min(3),
                &[(0, "Ninguno"), (1, "Uno"), (2, "Dos"), (3, "Tres")],
            );
        },
    );
    props::row(
        ui,
        "Montantes de refuerzo",
        "A cada lado del hueco, los de altura completa junto a los de apoyo",
        |ui, w| {
            next.layout.kings = props::choice(
                ui,
                ("fr-kings", id),
                w,
                f.layout.kings.clamp(1, 3),
                &[(1, "Uno"), (2, "Dos"), (3, "Tres")],
            );
        },
    );
    props::row(
        ui,
        "Holgura del hueco",
        "Lo que el hueco del entramado es mayor que el de la carpintería, por cada lado (para el premarco y la espuma)",
        |ui, w| {
            let mm = (f.layout.gap * 1000.0).round() as u32;
            let v = props::choice(
                ui,
                ("fr-gap", id),
                w,
                mm,
                &[(0, "0 mm"), (5, "5 mm"), (10, "10 mm"), (15, "15 mm"), (20, "20 mm")],
            );
            next.layout.gap = v as f64 / 1000.0;
        },
    );
}

/// Lengths written for a list row: in the unit in use, apart by «; ».
fn list_text(v: &[f64]) -> String {
    v.iter()
        .map(|x| crate::units::fmt_len(*x))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A list of lengths typed by the user: apart by «;» or spaces (a comma is
/// the decimal sign). `None` if any of them does not read.
fn read_list(text: &str) -> Option<Vec<f64>> {
    text.split(|c: char| c == ';' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(crate::units::parse_length)
        .collect()
}

/// A list of lengths in a text box: what it shows while not typed in, and
/// what was typed when it loses the focus (`Err` if it does not read).
fn list_field(
    ui: &mut Ui,
    mem: egui::Id,
    value: &[f64],
    width: f32,
) -> Result<Option<Vec<f64>>, ()> {
    let mut text: String = ui
        .data_mut(|d| d.get_temp::<String>(mem))
        .unwrap_or_else(|| list_text(value));
    let r = ui.add(
        egui::TextEdit::singleline(&mut text)
            .desired_width(width)
            .hint_text("—"),
    );
    if r.changed() {
        ui.data_mut(|d| d.insert_temp(mem, text.clone()));
    }
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(mem));
        return read_list(&text).map(Some).ok_or(());
    }
    if !r.has_focus() {
        ui.data_mut(|d| d.remove::<String>(mem));
    }
    Ok(None)
}

/// The lists of a wall's modifiers: name, hint and where it lives.
type ListOf = fn(&mut archisim_core::FrameEdits) -> &mut Vec<f64>;
const LISTS: [(&str, &str, &str, ListOf); 5] = [
    (
        "Montantes añadidos",
        "Montantes de altura completa en estos puntos, medidos desde el inicio del muro (separados por «;»)",
        "added",
        |e| &mut e.added,
    ),
    (
        "Montantes quitados",
        "Quita el montante del tipo más cercano a cada punto (a menos de 5 cm)",
        "removed",
        |e| &mut e.removed,
    ),
    (
        "Cortes de panel",
        "Juntas de panel en estos puntos; los paneles que sigan siendo más largos que el camión se cortan además solos",
        "cuts",
        |e| &mut e.cuts,
    ),
    (
        "Filas de refuerzo",
        "Filas de travesaños a estas alturas sobre la base del muro, además de las del tipo (para colgar muebles, por ejemplo)",
        "rows",
        |e| &mut e.rows,
    ),
    (
        "Cortes en horizontal",
        "Los paneles se cortan a estas alturas sobre la base del muro: los montantes se parten, con un canal arriba y otro abajo (muros altos, paneles que suben en dos)",
        "splits",
        |e| &mut e.splits,
    ),
];

impl super::ArchiSimApp {
    /// «Entramado de este muro»: what a framed wall does differently from
    /// its type (the modifiers of one element). With several walls
    /// selected, what is typed goes to all of them.
    pub(super) fn wall_frame_group(&mut self, ui: &mut Ui, id: archisim_core::WallId) {
        use archisim_core::{FrameEdits, LooseKind, LoosePiece};
        let m = self.ed.model();
        let Some(w) = m.wall(id) else {
            return;
        };
        if m.type_framing(w.wall_type.0).is_none() {
            return;
        }
        let (length, height) = (w.length(), w.height);
        let walls: Vec<archisim_core::WallId> = {
            let picked: Vec<archisim_core::WallId> = self
                .ed
                .selection
                .iter()
                .filter_map(|e| match e {
                    crate::pick::Element::Wall(w) => Some(*w),
                    _ => None,
                })
                .filter(|w| {
                    m.wall(*w)
                        .is_some_and(|w| m.type_framing(w.wall_type.0).is_some())
                })
                .collect();
            if picked.contains(&id) {
                picked
            } else {
                vec![id]
            }
        };
        let now = m.frame_edits(id).cloned().unwrap_or_default();
        let like = m.walls_like(id);
        let mut next: Option<FrameEdits> = None;
        let mut copy: Option<bool> = None;
        let mut bad = false;
        let mut table = false;
        let mut between = false;
        let mut elevation = false;
        let mut by_hand = false;
        let title = if walls.len() > 1 {
            format!("Entramado de estos {} muros", walls.len())
        } else {
            "Entramado de este muro".to_string()
        };
        props::group(ui, "wall-frame-edits", &title, |ui| {
            let mut e = now.clone();
            // Its own bracing, and the frame drawn whole by hand.
            props::row(
                ui,
                "Arriostramiento",
                "Cómo se arriostra este muro; «Como el tipo» toma el de su tipo",
                |ui, w| {
                    let mut all: Vec<(Option<archisim_core::Bracing>, &str)> =
                        vec![(None, "Como el tipo")];
                    all.extend(
                        archisim_core::Bracing::ALL
                            .iter()
                            .map(|b| (Some(*b), b.name())),
                    );
                    e.bracing =
                        props::choice(ui, ("wall-frame-bracing", id.0), w, now.bracing, &all);
                },
            );
            props::row(ui, "", "", |ui, _| {
                let label = if now.own {
                    "Seguir dibujándolo cara a cara…"
                } else {
                    "Dibujar el entramado cara a cara…"
                };
                if ui
                    .button(label)
                    .on_hover_text("Todo el entramado del muro como líneas sobre su alzado visto desde fuera: montantes, diagonales, travesaños, flejes y placas. Muévelas, bórralas, cópialas en serie o dibuja nuevas con las órdenes de siempre y pulsa Aceptar; desde entonces el muro tiene el entramado que dibujaste")
                    .clicked()
                {
                    by_hand = true;
                }
                if now.own
                    && ui
                        .button("Volver al entramado del tipo")
                        .on_hover_text("Quita el entramado dibujado a mano: el muro vuelve a tener el de su tipo, con sus cambios")
                        .clicked()
                {
                    e.own = false;
                    e.pieces.clear();
                }
            });
            if now.own {
                ui.label(
                    egui::RichText::new("Dibujado a mano: el entramado es el de sus piezas.")
                        .size(11.0)
                        .weak(),
                );
            }
            for (name, hint, key, list) in LISTS {
                props::row(ui, name, hint, |ui, w| {
                    let mem = egui::Id::unique(("wall-frame-edit", key, id.0));
                    match list_field(ui, mem, list(&mut now.clone()), w) {
                        Ok(Some(v)) => *list(&mut e) = v,
                        Ok(None) => {}
                        Err(()) => bad = true,
                    }
                });
            }
            // The pieces put by hand: what, from and to (along, up).
            ui.add(egui::Label::new(egui::RichText::new("Piezas sueltas").size(12.0).strong()))
                .on_hover_text("Perfiles, flejes y placas puestos a mano sobre el alzado del muro: desde un punto hasta otro, a lo largo del muro desde su inicio y en altura sobre su base, en metros");
            let mut gone = None;
            for (k, p) in now.pieces.iter().enumerate() {
                let mut q = *p;
                ui.horizontal(|ui| {
                    let all: Vec<(LooseKind, &str)> =
                        LooseKind::ALL.iter().map(|k| (*k, k.name())).collect();
                    q.kind = props::choice(ui, ("wall-frame-piece", id.0, k), 92.0, p.kind, &all);
                    for v in [&mut q.from.0, &mut q.from.1, &mut q.to.0, &mut q.to.1] {
                        ui.add(
                            egui::DragValue::new(v)
                                .speed(0.01)
                                .max_decimals(2)
                                .range(0.0..=length.max(height)),
                        );
                    }
                    if ui
                        .small_button("✕")
                        .on_hover_text("Quitar esta pieza")
                        .clicked()
                    {
                        gone = Some(k);
                    }
                });
                if q != *p {
                    e.pieces[k] = q;
                }
            }
            if let Some(k) = gone {
                e.pieces.remove(k);
            }
            props::row(ui, "", "", |ui, _| {
                if ui
                    .button("Añadir pieza")
                    .on_hover_text("Una placa a 0,90 m, para colgar algo pesado; cámbiala de clase y de sitio en su fila")
                    .clicked()
                {
                    let x = (length / 2.0).max(0.4);
                    e.pieces.push(LoosePiece {
                        kind: LooseKind::Plate,
                        from: (x - 0.3, 0.9_f64.min(height)),
                        to: (x + 0.3, 0.9_f64.min(height)),
                    });
                }
                if ui
                    .button("Mover en el alzado…")
                    .on_hover_text("Las piezas sueltas como líneas sobre el alzado del muro visto desde fuera, con su entramado en gris: muévelas, estíralas, cópialas o dibuja nuevas con las órdenes de siempre y pulsa Aceptar")
                    .clicked()
                {
                    elevation = true;
                }
            });
            if e != now {
                next = Some(e);
            }
            if !now.is_empty() {
                props::row(ui, "", "", |ui, _| {
                    if ui
                        .add_enabled(
                            !like.is_empty(),
                            egui::Button::new(format!("Copiar a iguales ({})", like.len())),
                        )
                        .on_hover_text("A los muros del mismo tipo, largo y alto")
                        .on_disabled_hover_text("No hay otro muro del mismo tipo, largo y alto")
                        .clicked()
                    {
                        copy = Some(false);
                    }
                    if ui
                        .add_enabled(!like.is_empty(), egui::Button::new("… en simetría"))
                        .on_hover_text(
                            "Lo mismo, reflejado: el inicio de este muro en el final del otro",
                        )
                        .clicked()
                    {
                        copy = Some(true);
                    }
                });
                props::row(ui, "", "", |ui, _| {
                    if ui
                        .button("Como el tipo")
                        .on_hover_text(
                            "Quita los cambios de este muro: vuelve el entramado de su tipo",
                        )
                        .clicked()
                    {
                        next = Some(FrameEdits::default());
                    }
                });
            }
            if walls.len() == 2 {
                props::row(ui, "", "", |ui, _| {
                    if ui
                        .button("Muro entre los dos")
                        .on_hover_text("Un muro del mismo tipo de un muro al otro, en escuadra con el primero, por la mitad de lo que tienen enfrente; luego se mueve como cualquier muro")
                        .clicked()
                    {
                        between = true;
                    }
                });
            }
            props::row(ui, "", "", |ui, _| {
                if ui
                    .button("Tabla de los muros…")
                    .on_hover_text("Todos los muros con entramado en una tabla, para cambiar muchos de una vez")
                    .clicked()
                {
                    table = true;
                }
            });
        });
        if table {
            self.frame_table = true;
        }
        if elevation {
            self.start_sketch(crate::sketch::SketchTarget::FramePieces(id));
            return;
        }
        if by_hand {
            self.start_sketch(crate::sketch::SketchTarget::Frame(id));
            return;
        }
        if between {
            let mut made = None;
            let r = self.ed.transact("Muro entre dos", |m| {
                made = Some(m.wall_between(walls[0], walls[1], None, None)?);
                Ok(())
            });
            if let (Ok(()), Some(w)) = (&r, made) {
                self.ed.selection.clear();
                self.ed.selection.insert(crate::pick::Element::Wall(w));
            }
            self.report(
                r.map_err(|_| "Los dos muros tienen que ser rectos, paralelos, de la misma planta y estar enfrente.".to_string()),
                "Muro puesto entre los dos.",
            );
        }
        if bad {
            self.report(
                Err("No se entiende alguna medida: sepáralas con «;» (la coma es la de los decimales).".into()),
                "",
            );
        }
        if let Some(e) = next {
            let r = self.ed.transact("Entramado del muro", |m| {
                for w in &walls {
                    m.set_frame_edits(*w, e.clone())?;
                }
                Ok(())
            });
            self.report(
                r,
                "Entramado del muro cambiado: míralo en 3D con «Entramado a la vista».",
            );
        }
        if let Some(reflected) = copy {
            let r = self.ed.transact("Copiar el entramado del muro", |m| {
                m.copy_frame_edits(id, &like, reflected).map(|_| ())
            });
            self.report(r, "Entramado copiado a los muros iguales.");
        }
    }

    /// «Entramado de los muros»: every framed wall in a row, with its
    /// panels and studs, and its modifiers to type in.
    pub(super) fn frame_table_dialog(&mut self, ctx: &egui::Context) {
        if !self.frame_table {
            return;
        }
        let mut open = true;
        let mut change: Option<(archisim_core::WallId, archisim_core::FrameEdits)> = None;
        let mut pick: Option<archisim_core::WallId> = None;
        let mut bad = false;
        super::widgets::side_sheet(ctx, "Entramado de los muros", 900.0)
            .open(&mut open)
            .show(ctx, |ui| {
                let m = self.ed.model();
                let rows: Vec<(archisim_core::WallId, String, f64, usize, usize, archisim_core::FrameEdits)> = m
                    .walls()
                    .filter(|w| m.type_framing(w.wall_type.0).is_some())
                    .map(|w| {
                        let members = archisim_geom::framing::wall_members(m, w.id);
                        let panels: std::collections::BTreeSet<usize> =
                            members.iter().filter_map(|x| x.panel).collect();
                        let studs = members
                            .iter()
                            .filter(|x| x.role == archisim_geom::framing::Role::Stud)
                            .count();
                        let level = m.level(w.level).map_or(String::new(), |l| l.name.clone());
                        let ty = m.wall_type(w.wall_type).map_or(String::new(), |t| t.name.clone());
                        (
                            w.id,
                            format!("{ty} · {level}"),
                            w.length(),
                            panels.len(),
                            studs,
                            m.frame_edits(w.id).cloned().unwrap_or_default(),
                        )
                    })
                    .collect();
                if rows.is_empty() {
                    ui.label("No hay muros con entramado: dale entramado a un tipo de muro en Tipos y materiales.");
                    return;
                }
                ui.label(
                    egui::RichText::new(
                        "Las medidas, en metros desde el inicio de cada muro y separadas por «;»; las alturas, sobre su base.",
                    )
                    .size(11.0),
                );
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("frame-table").striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
                        for h in ["Muro", "Largo", "Paneles", "Montantes"] {
                            ui.label(egui::RichText::new(h).strong());
                        }
                        for (name, ..) in LISTS {
                            ui.label(egui::RichText::new(name).strong());
                        }
                        ui.label(egui::RichText::new("Piezas").strong());
                        ui.end_row();
                        for (wid, name, len, panels, studs, edits) in &rows {
                            if ui.link(name).on_hover_text("Elegirlo").clicked() {
                                pick = Some(*wid);
                            }
                            ui.label(crate::units::fmt_len(*len));
                            ui.label(panels.to_string());
                            ui.label(studs.to_string());
                            let mut e = edits.clone();
                            for (_, _, key, list) in LISTS {
                                let mem = egui::Id::unique(("frame-table", key, wid.0));
                                match list_field(ui, mem, list(&mut edits.clone()), 110.0) {
                                    Ok(Some(v)) => *list(&mut e) = v,
                                    Ok(None) => {}
                                    Err(()) => bad = true,
                                }
                            }
                            ui.label(edits.pieces.len().to_string());
                            if &e != edits {
                                change = Some((*wid, e));
                            }
                            ui.end_row();
                        }
                    });
                });
            });
        self.frame_table = open;
        if bad {
            self.report(
                Err("No se entiende alguna medida: sepáralas con «;» (la coma es la de los decimales).".into()),
                "",
            );
        }
        if let Some((w, e)) = change {
            let r = self
                .ed
                .transact("Entramado del muro", |m| m.set_frame_edits(w, e));
            self.report(r, "Entramado del muro cambiado.");
        }
        if let Some(w) = pick {
            self.ed.selection = [crate::pick::Element::Wall(w)].into_iter().collect();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn lists_read_with_decimal_commas() {
        let v = super::read_list("0,6; 1,25m  2").unwrap();
        assert_eq!(v.len(), 3);
        assert!(super::read_list("abc").is_none());
        assert_eq!(super::read_list("").unwrap().len(), 0);
    }

    use super::*;

    #[test]
    fn catalogue_sections_join_the_generic_ones() {
        let extra = parse_section_catalogue(
            "C-90;acero;90;40;12;1\nU-92;acero;92;35;0;1\nPino 45x95;madera;95;45\n",
        );
        let (studs, tracks) = sections_for(FrameMaterial::Steel, &extra);
        let n = steel_studs().len();
        assert_eq!(studs.len(), n + 2);
        assert_eq!(studs[n].name, "C-90", "lipped first among the studs");
        assert_eq!(
            tracks[steel_tracks().len()].name,
            "U-92",
            "plain U first among the tracks"
        );
        let (wood, _) = sections_for(FrameMaterial::Timber, &extra);
        assert!(wood.iter().any(|s| s.name == "Pino 45x95"));
        assert!(!wood.iter().any(|s| s.name == "C-90"));
    }
}
