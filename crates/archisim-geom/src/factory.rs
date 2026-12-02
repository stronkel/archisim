//! What the factory needs from a project of modular boxes (M16,
//! `docs/MODULAR.md`): each piece of the wall panels with its mark, its
//! panel and box, its length and what the roll former does to it (the
//! service holes of M6, the screw dimples where studs meet tracks, the
//! notches of the lips at the ends of the tracks), and the file for the
//! roll former in a plain, open format (CSV, one line a piece) that any
//! machine's software can map. Nothing is kept: all comes from the model.

use archisim_core::{BoxId, Model, TrackFamily};

use crate::box_services::{stud_holes, StudHole};
use crate::framing::{wall_panels, Member, Panel, Role};

/// What the roll former does at a point of a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    /// A service hole through the web, its diameter, m.
    Hole(f64),
    /// A dimple (pilot) for a screw through both flanges.
    Dimple,
    /// The lips cut so another piece slides in (at a track's end).
    LipCut,
    /// The flanges notched so the piece wraps the one it meets (the ends
    /// of a noggin round a stud).
    Notch,
    /// The end pressed in so it slides inside the track (C in C track).
    Swage,
    /// A service hole punched at a standard height, its diameter, m.
    Service(f64),
    /// A hole for an anchor through the bottom track, its diameter, m.
    Anchor(f64),
}

impl Operation {
    /// The code of the open format.
    pub fn code(self) -> String {
        MachineFormat::open().code(self)
    }

    /// Its kind, for a machine format's codes.
    pub fn kind(self) -> &'static str {
        match self {
            Operation::Hole(_) => "agujero",
            Operation::Dimple => "tornillo",
            Operation::LipCut => "labio",
            Operation::Notch => "muesca",
            Operation::Swage => "embutido",
            Operation::Service(_) => "pasatubos",
            Operation::Anchor(_) => "anclaje",
        }
    }

    fn diameter(self) -> Option<f64> {
        match self {
            Operation::Hole(d) | Operation::Service(d) | Operation::Anchor(d) => Some(d),
            _ => None,
        }
    }
}

/// How one roll former wants its file and what it does: a text file of
/// the studio's library («Formatos de máquina», `.asmaq`), `clave = valor`
/// a line. Nothing of any maker in the program: the open format is ours,
/// and a machine's comes from its own file.
#[derive(Debug, Clone, PartialEq)]
pub struct MachineFormat {
    pub name: String,
    pub separator: String,
    /// The first line of the file, if any.
    pub header: String,
    /// A line per piece: `{pieza}`, `{caja}`, `{panel}`, `{elemento}`,
    /// `{perfil}`, `{largo}`, `{cantidad}`, `{operaciones}`.
    pub line: String,
    /// An operation: `{codigo}`, `{posicion}`.
    pub operation: String,
    /// Between operations.
    pub join: String,
    /// Lengths in millimetres (`mm`) or metres (`m`).
    pub millimetres: bool,
    /// The code of each kind (see [`Operation::kind`]); `{d}` is its
    /// diameter in millimetres.
    pub codes: Vec<(String, String)>,
    /// Service holes punched in every stud at these heights over the
    /// level, m (none: only where a pipe or duct is drawn).
    pub service_heights: Vec<f64>,
    pub service_diameter: f64,
    /// Anchor holes in the bottom tracks: diameter (0, none) and spacing,
    /// m, with one at 15 cm from each end.
    pub anchor_diameter: f64,
    pub anchor_spacing: f64,
    /// Noggin ends notched; stud ends swaged (C in C track).
    pub notches: bool,
    pub swages: bool,
    /// The punches the machine has, m: a hole is made with the smallest
    /// that is not smaller (none listed: any).
    pub tools: Vec<f64>,
}

impl MachineFormat {
    /// The open format: CSV with `;`, millimetres, the operations by name.
    pub fn open() -> MachineFormat {
        MachineFormat {
            name: "Formato abierto".into(),
            separator: ";".into(),
            header: "Pieza;Caja;Panel;Elemento;Perfil;Largo mm;Cantidad;Operaciones".into(),
            line: "{pieza};{caja};{panel};{elemento};{perfil};{largo};{cantidad};{operaciones}"
                .into(),
            operation: "{codigo}@{posicion}".into(),
            join: "|".into(),
            millimetres: true,
            codes: [
                ("tornillo", "TORNILLO"),
                ("agujero", "AGUJERO Ø{d}"),
                ("labio", "CORTE DE LABIO"),
                ("muesca", "MUESCA"),
                ("embutido", "EMBUTIDO"),
                ("pasatubos", "PASATUBOS Ø{d}"),
                ("anclaje", "ANCLAJE Ø{d}"),
            ]
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
            service_heights: Vec::new(),
            service_diameter: 0.035,
            anchor_diameter: 0.0,
            anchor_spacing: 1.2,
            notches: false,
            swages: false,
            tools: Vec::new(),
        }
    }

    /// Reads a machine format file: what it does not say stays as in the
    /// open format. Lines `clave = valor`; `#` starts a comment.
    pub fn parse(text: &str) -> Result<MachineFormat, String> {
        let mut f = MachineFormat::open();
        let mm = |v: &str| -> Result<Vec<f64>, String> {
            v.split(';')
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(|x| {
                    x.replace(',', ".")
                        .parse::<f64>()
                        .map(|n| n / 1000.0)
                        .map_err(|_| format!("«{x}» no es un número"))
                })
                .collect()
        };
        let one = |v: &str| -> Result<f64, String> {
            mm(v)?
                .first()
                .copied()
                .ok_or_else(|| "falta el número".to_string())
        };
        let yes = |v: &str| matches!(v.trim().to_lowercase().as_str(), "si" | "sí" | "1" | "true");
        for (n, raw) in text.lines().enumerate() {
            let l = raw.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let Some((k, v)) = l.split_once('=') else {
                return Err(format!("línea {}: falta «=»", n + 1));
            };
            let (k, v) = (k.trim().to_lowercase(), v.trim());
            let at = |e: String| format!("línea {}: {e}", n + 1);
            match k.as_str() {
                "nombre" => f.name = v.to_string(),
                "separador" => {
                    f.separator = match v {
                        "tab" | "tabulador" => "\t".to_string(),
                        _ => v.to_string(),
                    }
                }
                "cabecera" => f.header = v.to_string(),
                "linea" | "línea" => f.line = v.to_string(),
                "operacion" | "operación" => f.operation = v.to_string(),
                "union" | "unión" => f.join = v.to_string(),
                "unidad" => f.millimetres = v != "m",
                "alturas_pasatubos" => f.service_heights = mm(v).map_err(at)?,
                "diametro_pasatubos" | "diámetro_pasatubos" => {
                    f.service_diameter = one(v).map_err(at)?
                }
                "diametro_anclaje" | "diámetro_anclaje" => {
                    f.anchor_diameter = one(v).map_err(at)?
                }
                "anclaje_cada" => f.anchor_spacing = one(v).map_err(at)?.max(0.1),
                "muescas" => f.notches = yes(v),
                "embutidos" => f.swages = yes(v),
                "herramientas" => {
                    f.tools = mm(v).map_err(at)?;
                    f.tools.sort_by(|a, b| a.total_cmp(b));
                }
                _ => {
                    if let Some(kind) = k
                        .strip_prefix("codigo.")
                        .or_else(|| k.strip_prefix("código."))
                    {
                        if let Some(c) = f.codes.iter_mut().find(|c| c.0 == kind) {
                            c.1 = v.to_string();
                        } else {
                            return Err(format!("línea {}: no hay operación «{kind}»", n + 1));
                        }
                    } else {
                        return Err(format!("línea {}: no sé qué es «{k}»", n + 1));
                    }
                }
            }
        }
        if f.separator == "\t" {
            f.separator = "	".into();
            f.line = f.line.replace(';', "	");
            f.header = f.header.replace(';', "	");
        }
        Ok(f)
    }

    /// The tool for a hole of `d`: the smallest punch not smaller.
    pub fn tool_for(&self, d: f64) -> Option<f64> {
        if self.tools.is_empty() {
            return Some(d);
        }
        self.tools.iter().copied().find(|t| *t >= d - 1e-6)
    }

    /// The code of an operation in this format.
    pub fn code(&self, op: Operation) -> String {
        let c = self
            .codes
            .iter()
            .find(|c| c.0 == op.kind())
            .map_or(op.kind().to_uppercase(), |c| c.1.clone());
        match op.diameter() {
            Some(d) => {
                let d = self.tool_for(d).unwrap_or(d);
                c.replace("{d}", &format!("{:.0}", d * 1000.0))
            }
            None => c,
        }
    }

    fn length(&self, v: f64) -> String {
        if self.millimetres {
            format!("{:.0}", v * 1000.0)
        } else {
            format!("{v:.3}")
        }
    }

    /// The holes this machine has no punch for (diameter, how many).
    pub fn missing_tools(&self, pieces: &[FactoryPiece]) -> Vec<(f64, usize)> {
        let mut out: Vec<(f64, usize)> = Vec::new();
        for (_, op) in pieces.iter().flat_map(|p| p.operations.iter()) {
            if let Some(d) = op.diameter() {
                if self.tool_for(d).is_none() {
                    match out.iter_mut().find(|x| (x.0 - d).abs() < 1e-6) {
                        Some(x) => x.1 += 1,
                        None => out.push((d, 1)),
                    }
                }
            }
        }
        out
    }

    /// The file for the machine.
    pub fn write(&self, pieces: &[FactoryPiece]) -> String {
        let mut s = String::new();
        if !self.header.is_empty() {
            s.push_str(&self.header);
            s.push('\n');
        }
        for p in pieces {
            let ops: Vec<String> = p
                .operations
                .iter()
                .map(|(at, o)| {
                    self.operation
                        .replace("{codigo}", &self.code(*o))
                        .replace("{posicion}", &self.length(*at))
                })
                .collect();
            // A value with the separator in it, between quotes.
            let q = |v: &str| {
                if !self.separator.is_empty() && v.contains(self.separator.as_str()) {
                    format!("\"{}\"", v.replace('"', "\"\""))
                } else {
                    v.to_string()
                }
            };
            s.push_str(
                &self
                    .line
                    .replace("{pieza}", &q(&p.mark))
                    .replace("{caja}", &q(&p.box_mark))
                    .replace("{panel}", &q(&p.panel))
                    .replace("{elemento}", &q(&p.name))
                    .replace("{perfil}", &q(&p.section))
                    .replace("{largo}", &self.length(p.length))
                    .replace("{cantidad}", "1")
                    .replace("{operaciones}", &ops.join(&self.join)),
            );
            s.push('\n');
        }
        s
    }
}

/// A piece for the factory.
#[derive(Debug, Clone, PartialEq)]
pub struct FactoryPiece {
    /// «MOD-01·M3-2·07»: box, panel, piece.
    pub mark: String,
    pub box_mark: String,
    pub panel: String,
    pub role: Role,
    pub name: String,
    pub section: String,
    /// m.
    pub length: f64,
    /// Along the piece from its start, m.
    pub operations: Vec<(f64, Operation)>,
}

/// Screws at each end of a stud, from the end, m.
pub const END_SCREW: f64 = 0.010;

fn vertical(m: &Member) -> bool {
    (m.end[2] - m.start[2]).abs() > 0.5 * m.length()
}

/// The pieces of the panels of a box's walls, in panel order.
pub fn box_pieces(model: &Model, id: BoxId) -> Vec<FactoryPiece> {
    box_pieces_for(model, id, &MachineFormat::open())
}

/// The same, with what `format`'s machine does.
pub fn box_pieces_for(model: &Model, id: BoxId, format: &MachineFormat) -> Vec<FactoryPiece> {
    let Some(b) = model.modular_box(id) else {
        return Vec::new();
    };
    let held = model.box_members(id);
    let holes = stud_holes(model);
    wall_panels(model)
        .into_iter()
        .filter(|p| held.walls.contains(&p.wall))
        .flat_map(|p| panel_pieces(model, &p, &b.mark, &holes, format))
        .collect()
}

/// The pieces of every steel-framed wall of the project, panel by panel
/// (those of a box marked with it), with what `format`'s machine does.
pub fn wall_pieces(model: &Model, format: &MachineFormat) -> Vec<FactoryPiece> {
    let holes = stud_holes(model);
    wall_panels(model)
        .into_iter()
        .filter(|p| {
            model
                .wall(p.wall)
                .and_then(|w| model.type_framing(w.wall_type.0))
                .is_some_and(|f| f.material == archisim_core::FrameMaterial::Steel)
        })
        .flat_map(|p| {
            let box_mark = model
                .box_of(p.wall.0)
                .and_then(|b| model.modular_box(b))
                .map_or(String::new(), |b| b.mark.clone());
            panel_pieces(model, &p, &box_mark, &holes, format)
        })
        .collect()
}

/// The pieces of one panel with their operations.
pub fn panel_pieces(
    model: &Model,
    p: &Panel,
    box_mark: &str,
    holes: &[StudHole],
    format: &MachineFormat,
) -> Vec<FactoryPiece> {
    let base = model
        .wall(p.wall)
        .and_then(|w| model.level(w.level))
        .map_or(0.0, |l| l.elevation);
    let cc = model
        .wall(p.wall)
        .and_then(|w| model.type_framing(w.wall_type.0))
        .is_some_and(|f| f.layout.family == TrackFamily::Cc);
    let studs: Vec<f64> = p
        .members
        .iter()
        .filter(|m| vertical(m))
        .map(|m| m.along[0])
        .collect();
    let mut out = Vec::new();
    for (k, m) in p.members.iter().enumerate() {
        let length = m.length();
        let mut ops: Vec<(f64, Operation)> = Vec::new();
        let flat = m.section.is_flat();
        if vertical(m) && !flat {
            ops.push((END_SCREW, Operation::Dimple));
            ops.push((length - END_SCREW, Operation::Dimple));
            if format.swages && cc {
                ops.push((0.0, Operation::Swage));
                ops.push((length, Operation::Swage));
            }
            let z0 = m.start[2].min(m.end[2]) - base;
            for h in holes
                .iter()
                .filter(|h| h.wall == p.wall && (h.along - m.along[0]).abs() < 1e-6)
            {
                ops.push((h.z - z0, Operation::Hole(h.diameter)));
            }
            // The standard service holes, where they fall on the stud and
            // clear of its ends.
            for z in &format.service_heights {
                let at = z - z0;
                if at > 0.15 && at < length - 0.15 {
                    ops.push((at, Operation::Service(format.service_diameter)));
                }
            }
        } else if !flat {
            // Along a track or a noggin: a dimple where each stud meets
            // it, and the lips cut at its ends.
            let (a0, a1) = (m.along[0].min(m.along[1]), m.along[0].max(m.along[1]));
            let track = matches!(m.role, Role::BottomTrack | Role::TopTrack | Role::SillTrack);
            if track {
                ops.push((0.0, Operation::LipCut));
                ops.push((length, Operation::LipCut));
            }
            if format.notches && m.role == Role::Noggin {
                ops.push((0.0, Operation::Notch));
                ops.push((length, Operation::Notch));
            }
            for s in &studs {
                if *s >= a0 - 1e-6 && *s <= a1 + 1e-6 {
                    ops.push((*s - a0, Operation::Dimple));
                }
            }
            // Anchors through the bottom track: one at 15 cm from each
            // end and at the spacing between, clear of the studs.
            if m.role == Role::BottomTrack && format.anchor_diameter > 0.0 && length > 0.4 {
                let d = format.anchor_diameter;
                let n = ((length - 0.3) / format.anchor_spacing).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let mut at = 0.15 + (length - 0.3) * i as f64 / n as f64;
                    // Off a stud by half a flange.
                    if studs.iter().any(|s| (*s - a0 - at).abs() < 0.05) {
                        at += 0.06;
                    }
                    if at < length - 0.05 {
                        ops.push((at, Operation::Anchor(d)));
                    }
                }
            }
        }
        ops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mark = if box_mark.is_empty() {
            format!("{}·{:02}", p.mark, k + 1)
        } else {
            format!("{box_mark}·{}·{:02}", p.mark, k + 1)
        };
        out.push(FactoryPiece {
            mark,
            box_mark: box_mark.to_string(),
            panel: p.mark.clone(),
            role: m.role,
            name: m.role.name(m.material).to_string(),
            section: m.section.name.clone(),
            length,
            operations: ops,
        });
    }
    out
}

/// The pieces of every box, in the boxes' order by mark.
pub fn all_pieces(model: &Model) -> Vec<FactoryPiece> {
    let mut boxes: Vec<_> = model.boxes().collect();
    boxes.sort_by(|a, b| a.mark.cmp(&b.mark));
    boxes.iter().flat_map(|b| box_pieces(model, b.id)).collect()
}

/// The file for the roll former: one line a piece, `;` between fields,
/// lengths and positions in millimetres; the operations as
/// «TORNILLO@10|AGUJERO Ø35@1250». Open and plain on purpose: the
/// machine's own software maps it to its format.
pub fn machine_csv(model: &Model) -> String {
    MachineFormat::open().write(&all_pieces(model))
}

/// The text a piece's label's code carries: what the reader shows on the
/// floor of the factory and on site.
pub fn label_code(model: &Model, p: &FactoryPiece) -> String {
    format!(
        "ARCHISIM;{};{};{};{};{:.0}",
        model.project_name,
        p.mark,
        p.section,
        p.name,
        p.length * 1000.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_sit_on_their_piece() {
        let p = FactoryPiece {
            mark: "MOD-01·M1-1·01".into(),
            box_mark: "MOD-01".into(),
            panel: "M1-1".into(),
            role: Role::Stud,
            name: "Montante".into(),
            section: "C 100×40×12×1,2".into(),
            length: 2.5,
            operations: vec![(0.01, Operation::Dimple), (1.0, Operation::Hole(0.035))],
        };
        assert!(p
            .operations
            .iter()
            .all(|(at, _)| *at >= 0.0 && *at <= p.length));
        assert_eq!(Operation::Hole(0.035).code(), "AGUJERO Ø35");
    }

    const SAMPLE: &str = "# Una perfiladora inventada para la prueba\n\
        nombre = Perfiladora de ensayo\n\
        separador = ,\n\
        cabecera = ID,LEN,OPS\n\
        linea = {pieza},{largo},{operaciones}\n\
        operacion = {codigo}:{posicion}\n\
        union = /\n\
        codigo.tornillo = D\n\
        codigo.pasatubos = S{d}\n\
        codigo.anclaje = B{d}\n\
        alturas_pasatubos = 300; 1100\n\
        diametro_pasatubos = 32\n\
        diametro_anclaje = 12\n\
        anclaje_cada = 1200\n\
        muescas = sí\n\
        herramientas = 12; 35\n";

    #[test]
    fn a_machine_format_reads_and_writes_its_file() {
        let f = MachineFormat::parse(SAMPLE).unwrap();
        assert_eq!(f.name, "Perfiladora de ensayo");
        assert_eq!(f.service_heights, vec![0.3, 1.1]);
        assert!(f.notches && !f.swages);
        // 32 mm is punched with the 35.
        assert_eq!(f.code(Operation::Service(0.032)), "S35");
        assert_eq!(f.tool_for(0.05), None);
        assert!(MachineFormat::parse("rueda = 3").is_err());
        assert!(MachineFormat::parse("sin igual").is_err());

        let m = crate::framing::tests::framed_house(archisim_core::FrameMaterial::Steel);
        let pieces = wall_pieces(&m, &f);
        assert!(pieces.len() > 50, "{}", pieces.len());
        let ops = |o: fn(&Operation) -> bool| {
            pieces
                .iter()
                .flat_map(|p| p.operations.iter())
                .filter(|(_, x)| o(x))
                .count()
        };
        assert!(ops(|o| matches!(o, Operation::Service(_))) > 20);
        assert!(ops(|o| matches!(o, Operation::Anchor(_))) > 8);
        assert!(ops(|o| matches!(o, Operation::Notch)) > 4);
        assert!(pieces.iter().all(|p| p
            .operations
            .iter()
            .all(|(at, _)| *at >= -1e-9 && *at <= p.length + 1e-9)));
        let file = f.write(&pieces);
        let mut lines = file.lines();
        assert_eq!(lines.next(), Some("ID,LEN,OPS"));
        let first = lines.next().unwrap();
        assert_eq!(first.split(',').count(), 3, "{first}");
        // A section with the separator in it goes between quotes.
        let g = MachineFormat {
            line: "{perfil},{largo}".into(),
            ..f.clone()
        };
        let one = g.write(&pieces[..1]);
        assert_eq!(one.lines().nth(1).unwrap().matches('"').count(), 2, "{one}");
        assert!(file.contains("B12:") && file.contains("S35:"));
        // Nothing missing with these tools; a 50 mm hole would be.
        assert!(f.missing_tools(&pieces).is_empty());
        // The open format of the boxes is as before.
        let open = MachineFormat::open();
        assert!(open.write(&[]).starts_with("Pieza;Caja;Panel"));
    }
}
