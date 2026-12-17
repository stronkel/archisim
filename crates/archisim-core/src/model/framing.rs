//! Light framing (steel frame and timber frame): what a wall type or a
//! slab type is framed with, kept apart from the type, by its id, as the
//! reinforcement is (so that the types stay as they are). The members
//! themselves are not stored: `archisim_geom::framing` lays them from the
//! walls, slabs and roofs of those types, and the cut list comes from
//! them. Generic sections (no maker's catalogue): cold-formed steel C
//! studs and U tracks, and C24 timber.

use super::*;

/// The name of the material of steel members.
pub const FRAME_STEEL: &str = "Acero galvanizado (entramado)";
/// The name of the material of timber members.
pub const FRAME_TIMBER: &str = "Madera C24 (entramado)";

/// What the frame is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMaterial {
    /// Cold-formed galvanised steel (light steel frame).
    Steel,
    /// Sawn timber, C24 (timber frame).
    Timber,
}

impl FrameMaterial {
    pub const ALL: [FrameMaterial; 2] = [FrameMaterial::Steel, FrameMaterial::Timber];

    pub fn name(self) -> &'static str {
        match self {
            FrameMaterial::Steel => "Steel frame (acero galvanizado)",
            FrameMaterial::Timber => "Entramado de madera (C24)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            FrameMaterial::Steel => "steel",
            FrameMaterial::Timber => "timber",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "steel" => Some(FrameMaterial::Steel),
            "timber" => Some(FrameMaterial::Timber),
            _ => None,
        }
    }

    /// Density, kg/m³.
    pub fn density(self) -> f64 {
        match self {
            FrameMaterial::Steel => 7850.0,
            FrameMaterial::Timber => 420.0,
        }
    }
}

/// A section of the frame: a steel C (with lips) or U (`lip` 0), or a
/// timber rectangle (`thickness` 0). `depth` is across the wall (the
/// web), `width` along it (the flange).
#[derive(Debug, Clone, PartialEq)]
pub struct FrameSection {
    pub name: String,
    pub depth: f64,
    pub width: f64,
    pub lip: f64,
    pub thickness: f64,
}

impl FrameSection {
    /// A steel C (`lip` > 0) or U.
    pub fn steel(depth_mm: f64, width_mm: f64, lip_mm: f64, t_mm: f64) -> Self {
        let kind = if lip_mm > 0.0 { "C" } else { "U" };
        let name = if lip_mm > 0.0 {
            format!("{kind} {depth_mm:.0}×{width_mm:.0}×{lip_mm:.0}×{t_mm}")
        } else {
            format!("{kind} {depth_mm:.0}×{width_mm:.0}×{t_mm}")
        };
        FrameSection {
            name: name.replace('.', ","),
            depth: depth_mm / 1000.0,
            width: width_mm / 1000.0,
            lip: lip_mm / 1000.0,
            thickness: t_mm / 1000.0,
        }
    }

    /// A flat steel strap or plate `width_mm` wide: its `depth` is the
    /// width and its `width` the thickness.
    pub fn plate(width_mm: f64, t_mm: f64) -> Self {
        FrameSection {
            name: format!("Fleje {width_mm:.0}×{t_mm}").replace('.', ","),
            depth: width_mm / 1000.0,
            width: t_mm / 1000.0,
            lip: 0.0,
            thickness: t_mm / 1000.0,
        }
    }

    /// Whether it is a flat strap or plate.
    pub fn is_flat(&self) -> bool {
        self.is_steel() && self.width <= self.thickness * 1.01
    }

    /// A timber section.
    pub fn timber(width_mm: f64, depth_mm: f64) -> Self {
        FrameSection {
            name: format!("{width_mm:.0}×{depth_mm:.0} C24"),
            depth: depth_mm / 1000.0,
            width: width_mm / 1000.0,
            lip: 0.0,
            thickness: 0.0,
        }
    }

    pub fn is_steel(&self) -> bool {
        self.thickness > 0.0
    }

    /// The area of the section, m².
    pub fn area(&self) -> f64 {
        if self.is_flat() {
            self.depth * self.thickness
        } else if self.is_steel() {
            (self.depth + 2.0 * self.width + 2.0 * self.lip) * self.thickness
        } else {
            self.depth * self.width
        }
    }

    /// Its mass per metre, kg.
    pub fn kg_per_m(&self) -> f64 {
        self.area()
            * if self.is_steel() {
                FrameMaterial::Steel.density()
            } else {
                FrameMaterial::Timber.density()
            }
    }

    pub fn is_valid(&self) -> bool {
        self.depth > 0.0 && self.width > 0.0 && self.lip >= 0.0 && self.thickness >= 0.0
    }
}

/// The usual studs (C) and tracks (U) of light steel frame, mm.
pub fn steel_studs() -> Vec<FrameSection> {
    let mut v = Vec::new();
    for (d, w, l) in [
        (90.0, 40.0, 12.0),
        (100.0, 40.0, 12.0),
        (150.0, 40.0, 15.0),
        (200.0, 40.0, 15.0),
        (250.0, 50.0, 15.0),
    ] {
        for t in [0.75, 1.0, 1.2, 1.5, 2.0] {
            v.push(FrameSection::steel(d, w, l, t));
        }
    }
    v
}

pub fn steel_tracks() -> Vec<FrameSection> {
    let mut v = Vec::new();
    for (d, w) in [
        (92.0, 35.0),
        (102.0, 35.0),
        (152.0, 35.0),
        (202.0, 35.0),
        (252.0, 40.0),
    ] {
        for t in [0.75, 1.0, 1.2, 1.5, 2.0] {
            v.push(FrameSection::steel(d, w, 0.0, t));
        }
    }
    v
}

/// The usual timber sections, mm.
pub fn timber_sections() -> Vec<FrameSection> {
    [
        (45.0, 70.0),
        (45.0, 95.0),
        (45.0, 120.0),
        (45.0, 145.0),
        (45.0, 170.0),
        (45.0, 195.0),
        (45.0, 220.0),
        (45.0, 245.0),
        (70.0, 220.0),
    ]
    .into_iter()
    .map(|(w, d)| FrameSection::timber(w, d))
    .collect()
}

/// Reads a catalogue of sections, one a line, fields separated by `;` (or
/// tabs or commas): name; material (`acero`/`steel` or `madera`/`timber`);
/// depth; flange width; lip (0 for a U); thickness — all in millimetres
/// (lip and thickness are left out, or 0, for timber). Lines starting
/// with `#` and a header line that is not a section are skipped. This is
/// how a supplier's catalogue enters the project: as a file of the
/// studio's library, never inside the program.
pub fn parse_section_catalogue(text: &str) -> Vec<(FrameMaterial, FrameSection)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let sep = if line.contains(';') {
            ';'
        } else if line.contains('\t') {
            '\t'
        } else {
            ','
        };
        let f: Vec<&str> = line.split(sep).map(|x| x.trim()).collect();
        if f.len() < 4 {
            continue;
        }
        let material = match f[1].to_lowercase().as_str() {
            "acero" | "steel" | "lsf" => FrameMaterial::Steel,
            "madera" | "timber" | "wood" => FrameMaterial::Timber,
            _ => continue,
        };
        let num = |i: usize| {
            f.get(i)
                .and_then(|x| x.replace(',', ".").parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        let (d, w) = (num(2), num(3));
        if d <= 0.0 || w <= 0.0 || f[0].is_empty() {
            continue;
        }
        let mut section = match material {
            FrameMaterial::Steel => {
                let t = num(5);
                if t <= 0.0 {
                    continue;
                }
                FrameSection::steel(d, w, num(4), t)
            }
            FrameMaterial::Timber => FrameSection::timber(w, d),
        };
        section.name = f[0].to_string();
        out.push((material, section));
    }
    out
}

/// The boards over the frame (OSB, plywood, gypsum).
#[derive(Debug, Clone, PartialEq)]
pub struct Sheathing {
    pub name: String,
    pub thickness: f64,
    /// The size of a board, m.
    pub board: (f64, f64),
}

impl Sheathing {
    pub fn osb() -> Self {
        Sheathing {
            name: "OSB/3 12 mm".into(),
            thickness: 0.012,
            board: (2.44, 1.22),
        }
    }
}

/// How the tracks of a steel wall hold its studs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrackFamily {
    /// C studs in U tracks (the usual).
    #[default]
    Cu,
    /// C studs in C tracks: the tracks are the studs' own section, their
    /// lips cut where a stud goes in (one coil, one machine set-up).
    Cc,
}

impl TrackFamily {
    pub const ALL: [TrackFamily; 2] = [TrackFamily::Cu, TrackFamily::Cc];

    pub fn name(self) -> &'static str {
        match self {
            TrackFamily::Cu => "C en canal U",
            TrackFamily::Cc => "C en canal C (pestaña cortada)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            TrackFamily::Cu => "cu",
            TrackFamily::Cc => "cc",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// How each stud of a wall is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudMode {
    /// One section.
    #[default]
    Single,
    /// Two, back to back (web to web): for walls that carry more.
    BackToBack,
}

impl StudMode {
    pub const ALL: [StudMode; 2] = [StudMode::Single, StudMode::BackToBack];

    pub fn name(self) -> &'static str {
        match self {
            StudMode::Single => "Sencillos",
            StudMode::BackToBack => "Dobles espalda con espalda",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            StudMode::Single => "single",
            StudMode::BackToBack => "btb",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// What stands at each end of a wall (and stiffens a stud post).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PostKind {
    /// Nothing more than the studs there already.
    None,
    /// One stud.
    Single,
    /// Two studs side by side.
    #[default]
    Double,
    /// Two studs lip to lip, closing a box.
    Box,
    /// Three studs.
    Triple,
}

impl PostKind {
    pub const ALL: [PostKind; 5] = [
        PostKind::None,
        PostKind::Single,
        PostKind::Double,
        PostKind::Box,
        PostKind::Triple,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PostKind::None => "Ninguno",
            PostKind::Single => "Un montante",
            PostKind::Double => "Dos montantes",
            PostKind::Box => "Cajón (dos en C cerradas)",
            PostKind::Triple => "Tres montantes",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            PostKind::None => "none",
            PostKind::Single => "single",
            PostKind::Double => "double",
            PostKind::Box => "box",
            PostKind::Triple => "triple",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// What the rows of blocking between the studs of a wall are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockKind {
    /// A piece of track between each pair of studs, all at one height.
    #[default]
    Noggin,
    /// The same, every other one a little higher (to screw them through
    /// the studs from both sides).
    Staggered,
    /// A flat strap screwed across the studs, on both faces.
    Strap,
    /// Both: noggins, and a strap over them on both faces.
    NogginAndStrap,
}

impl BlockKind {
    pub const ALL: [BlockKind; 4] = [
        BlockKind::Noggin,
        BlockKind::Staggered,
        BlockKind::Strap,
        BlockKind::NogginAndStrap,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BlockKind::Noggin => "Bloqueos en línea",
            BlockKind::Staggered => "Bloqueos alternos",
            BlockKind::Strap => "Fleje por las dos caras",
            BlockKind::NogginAndStrap => "Bloqueos y fleje",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            BlockKind::Noggin => "noggin",
            BlockKind::Staggered => "staggered",
            BlockKind::Strap => "strap",
            BlockKind::NogginAndStrap => "both",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }

    pub fn noggins(self) -> bool {
        !matches!(self, BlockKind::Strap)
    }

    pub fn straps(self) -> bool {
        matches!(self, BlockKind::Strap | BlockKind::NogginAndStrap)
    }
}

/// The diagonal bracing of the panels of a wall: flat straps from corner
/// to corner (a St Andrew's cross), with a gusset plate at each end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bracing {
    /// None: the boards brace the panels.
    #[default]
    None,
    /// A cross on the inner face of each panel clear of holes.
    OneFace,
    /// A cross on each face.
    BothFaces,
    /// A lattice (celosía): in every bay between studs clear of holes, a
    /// diagonal of the studs' section from row to row of blocking,
    /// alternating, so the wall works as a truss (version 134).
    Lattice,
    /// Diagonals to the corners: at each end of a stretch clear of holes
    /// (the end of the wall or panel, a jamb, a T-junction: where a
    /// pillar would stand), one diagonal of the studs' section from the
    /// top corner down to the bottom track about 55° inwards, whole,
    /// with the rows of blocking stopping at it (version 138).
    Corners,
}

impl Bracing {
    pub const ALL: [Bracing; 5] = [
        Bracing::None,
        Bracing::OneFace,
        Bracing::BothFaces,
        Bracing::Lattice,
        Bracing::Corners,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Bracing::None => "Sin cruces (arriostran los tableros)",
            Bracing::OneFace => "Cruz de San Andrés por una cara",
            Bracing::BothFaces => "Cruz de San Andrés por las dos caras",
            Bracing::Lattice => "Celosía (diagonales entre montantes)",
            Bracing::Corners => "Diagonales a las esquinas (donde iría un pilar)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Bracing::None => "none",
            Bracing::OneFace => "one",
            Bracing::BothFaces => "both",
            Bracing::Lattice => "lattice",
            Bracing::Corners => "corners",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// How the header over a door or window is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeaderKind {
    /// Two members on edge, one at each face of the frame.
    #[default]
    Box,
    /// Two members back to back in the middle of the frame.
    BackToBack,
    /// A small truss: a track above and below and studs and diagonals
    /// between them, as deep as the room over the hole allows.
    Truss,
}

impl HeaderKind {
    pub const ALL: [HeaderKind; 3] = [HeaderKind::Box, HeaderKind::BackToBack, HeaderKind::Truss];

    pub fn name(self) -> &'static str {
        match self {
            HeaderKind::Box => "En cajón (una pieza en cada cara)",
            HeaderKind::BackToBack => "Doble espalda con espalda",
            HeaderKind::Truss => "En celosía",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            HeaderKind::Box => "box",
            HeaderKind::BackToBack => "btb",
            HeaderKind::Truss => "truss",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// How the rafters of a gable roof are tied into trusses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrussKind {
    /// A tie at the foot of each pair of rafters, nothing inside.
    #[default]
    Tie,
    /// A post from the tie to the ridge.
    KingPost,
    /// Posts, and diagonals rising towards the ridge.
    Howe,
    /// Posts, and diagonals falling towards the ridge.
    Pratt,
    /// The W: four diagonals from two nodes at the thirds of the tie.
    Fink,
    /// Diagonals one way and the other, no posts.
    Warren,
    /// Room inside: two posts at the quarters (the walls of the attic) and
    /// a collar between the rafters over them.
    Attic,
}

impl TrussKind {
    pub const ALL: [TrussKind; 7] = [
        TrussKind::Tie,
        TrussKind::KingPost,
        TrussKind::Howe,
        TrussKind::Pratt,
        TrussKind::Fink,
        TrussKind::Warren,
        TrussKind::Attic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            TrussKind::Tie => "Par y tirante",
            TrussKind::KingPost => "Pendolón",
            TrussKind::Howe => "Howe (diagonales hacia la cumbrera)",
            TrussKind::Pratt => "Pratt (diagonales hacia el apoyo)",
            TrussKind::Fink => "Fink (en W)",
            TrussKind::Warren => "Warren (sin montantes)",
            TrussKind::Attic => "Habitable (bajo cubierta)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            TrussKind::Tie => "tie",
            TrussKind::KingPost => "king",
            TrussKind::Howe => "howe",
            TrussKind::Pratt => "pratt",
            TrussKind::Fink => "fink",
            TrussKind::Warren => "warren",
            TrussKind::Attic => "attic",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// What each joist of a framed floor is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JoistKind {
    /// One member.
    #[default]
    Plain,
    /// Two closed lip to lip (a box beam).
    Box,
    /// A lattice: a flat chord above and below and diagonals between them,
    /// through which ducts and pipes run.
    Truss,
}

impl JoistKind {
    pub const ALL: [JoistKind; 3] = [JoistKind::Plain, JoistKind::Box, JoistKind::Truss];

    pub fn name(self) -> &'static str {
        match self {
            JoistKind::Plain => "Viguetas sencillas",
            JoistKind::Box => "Vigas en cajón",
            JoistKind::Truss => "Cerchas de forjado (celosía)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            JoistKind::Plain => "plain",
            JoistKind::Box => "box",
            JoistKind::Truss => "truss",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.code() == s)
    }
}

/// What a single wall's frame does differently from its type's (the
/// «modifiers» of one element): studs added or taken away, the panels cut
/// where the studio says, rows of blocking at heights of its own, panels
/// cut across at some heights and loose pieces. All along the wall from
/// its start, in metres; heights over its base.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameEdits {
    /// Full-height studs added at these points.
    pub added: Vec<f64>,
    /// Regular studs taken away: the one nearest each point (within 5 cm).
    pub removed: Vec<f64>,
    /// Panel joints at these points (the panels are still cut further
    /// where they are longer than the lorry takes).
    pub cuts: Vec<f64>,
    /// Rows of noggins at these heights, besides the type's.
    pub rows: Vec<f64>,
    /// The panels cut across at these heights: the studs broken, with a
    /// top track under and a bottom track over (tall walls, panels that go
    /// up in two).
    pub splits: Vec<f64>,
    /// Pieces put by hand on the wall, in its elevation.
    pub pieces: Vec<LoosePiece>,
    /// Drawn by hand face to face (version 138): the frame is only its
    /// `pieces`, nothing laid out from the type.
    pub own: bool,
    /// The wall's own bracing instead of its type's (version 138).
    pub bracing: Option<Bracing>,
}

/// What a piece put by hand on a framed wall is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LooseKind {
    /// A profile like the studs (a reinforcement, a post, a diagonal).
    Stud,
    /// A profile like the tracks (a blocking line, a plate of a niche).
    Track,
    /// A flat strap of 50 mm on the outer face.
    Strap,
    /// A plate of 200 mm on the outer face (to fix a heavy thing to).
    Plate,
}

impl LooseKind {
    pub const ALL: [LooseKind; 4] = [
        LooseKind::Stud,
        LooseKind::Track,
        LooseKind::Strap,
        LooseKind::Plate,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LooseKind::Stud => "Perfil (montante)",
            LooseKind::Track => "Perfil (canal)",
            LooseKind::Strap => "Fleje",
            LooseKind::Plate => "Placa",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            LooseKind::Stud => "stud",
            LooseKind::Track => "track",
            LooseKind::Strap => "strap",
            LooseKind::Plate => "plate",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code() == s)
    }
}

/// A piece put by hand on a framed wall: from one point to another of its
/// elevation, each as (along the wall from its start, height over its
/// base).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoosePiece {
    pub kind: LooseKind,
    pub from: (f64, f64),
    pub to: (f64, f64),
}

impl FrameEdits {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.cuts.is_empty()
            && self.rows.is_empty()
            && self.splits.is_empty()
            && self.pieces.is_empty()
            && !self.own
            && self.bracing.is_none()
    }

    /// The same modifiers on a wall `length` long that has been scaled by
    /// `factor` along its length (its height stays) and, if `mirrored`,
    /// turned end for end.
    pub fn transformed(&self, length: f64, factor: f64, mirrored: bool) -> FrameEdits {
        let along = |x: f64| {
            let x = if mirrored { length - x } else { x };
            x * factor
        };
        let mut e = self.clone();
        for v in [&mut e.added, &mut e.removed, &mut e.cuts] {
            for x in v.iter_mut() {
                *x = along(*x);
            }
        }
        for p in &mut e.pieces {
            p.from = (along(p.from.0), p.from.1);
            p.to = (along(p.to.0), p.to.1);
        }
        e
    }

    /// The modifiers of the part of the wall from `from` to `to` (along
    /// it), measured from `from`: what falls outside is left out.
    pub fn part(&self, from: f64, to: f64) -> FrameEdits {
        let keep = |v: &[f64]| -> Vec<f64> {
            v.iter()
                .filter(|x| **x > from && **x < to)
                .map(|x| x - from)
                .collect()
        };
        FrameEdits {
            added: keep(&self.added),
            removed: keep(&self.removed),
            cuts: keep(&self.cuts),
            rows: self.rows.clone(),
            splits: self.splits.clone(),
            pieces: self
                .pieces
                .iter()
                .filter(|p| p.from.0.min(p.to.0) >= from && p.from.0.max(p.to.0) <= to)
                .map(|p| LoosePiece {
                    from: (p.from.0 - from, p.from.1),
                    to: (p.to.0 - from, p.to.1),
                    ..*p
                })
                .collect(),
            own: self.own,
            bracing: self.bracing,
        }
    }
}

/// How the studs of a wall are laid out and finished: what a roll-former
/// is set up for (the fabrication rules of the frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLayout {
    /// Steel only: what the tracks are.
    pub family: TrackFamily,
    pub studs: StudMode,
    /// At each end of a wall.
    pub ends: PostKind,
    /// In a wall, where another wall butts into it (a T): the studs that
    /// take the other wall's frame and its boards. `None` leaves it to the
    /// regular studs.
    pub tees: PostKind,
    /// The studs open towards the wall's end instead of its start.
    pub flipped: bool,
    /// The studs are set out from the project's grid (multiples of the
    /// spacing from the origin, along the wall's direction) rather than
    /// from the wall's start, so that they stand over the studs below and
    /// in line along a run of walls.
    pub on_grid: bool,
    /// Rows of blocking up the wall (0 to 4), when the framing has
    /// noggins, and what they are.
    pub rows: u8,
    pub blocking: BlockKind,
    pub bracing: Bracing,
    /// Over doors and windows: the header, how many jack studs carry it
    /// and how many full-height king studs stand beside them (1 to 3),
    /// and how much wider and higher than the frame of the door or window
    /// the rough opening is, each side (m).
    pub header: HeaderKind,
    pub jacks: u8,
    pub kings: u8,
    pub gap: f64,
    /// Roofs: the trusses of a gable roof. Floors and framed beams: the
    /// joists (a framed column is made as `ends` says).
    pub truss: TrussKind,
    pub joists: JoistKind,
    /// Framed beams: a knee brace under each end that meets a framed
    /// column (a light portal).
    pub knees: bool,
}

impl FrameLayout {
    /// The rows of blocking of a wall framed with `noggins`.
    pub fn block_rows(&self, noggins: bool) -> u8 {
        if noggins {
            self.rows.clamp(1, 4)
        } else {
            0
        }
    }
}

impl Default for FrameLayout {
    fn default() -> Self {
        FrameLayout {
            family: TrackFamily::Cu,
            studs: StudMode::Single,
            ends: PostKind::Double,
            tees: PostKind::None,
            flipped: false,
            on_grid: false,
            rows: 1,
            blocking: BlockKind::Noggin,
            bracing: Bracing::None,
            header: HeaderKind::Box,
            jacks: 1,
            kings: 1,
            gap: 0.0,
            truss: TrussKind::Tie,
            joists: JoistKind::Plain,
            knees: false,
        }
    }
}

/// How a wall type or a slab type is framed.
#[derive(Debug, Clone, PartialEq)]
pub struct Framing {
    pub material: FrameMaterial,
    /// The studs of a wall, the joists of a floor, the rafters of a roof.
    pub stud: FrameSection,
    /// The tracks or plates of a wall, the rim joists of a floor.
    pub track: FrameSection,
    /// Centre to centre, m.
    pub spacing: f64,
    /// Rows of blocking between the studs (noggins) or the joists.
    pub noggins: bool,
    pub sheathing: Option<Sheathing>,
    /// How the studs are laid out and finished (walls).
    pub layout: FrameLayout,
}

impl Framing {
    /// The section of the tracks as laid: the studs' own in a C-in-C
    /// steel frame, else the track's.
    pub fn track_section(&self) -> &FrameSection {
        if self.material == FrameMaterial::Steel && self.layout.family == TrackFamily::Cc {
            &self.stud
        } else {
            &self.track
        }
    }

    /// Light steel frame: C 90 studs and U 92 tracks of 1 mm at 600.
    pub fn steel() -> Self {
        Framing {
            material: FrameMaterial::Steel,
            stud: FrameSection::steel(90.0, 40.0, 12.0, 1.0),
            track: FrameSection::steel(92.0, 35.0, 0.0, 1.0),
            spacing: 0.6,
            noggins: true,
            sheathing: Some(Sheathing::osb()),
            layout: FrameLayout::default(),
        }
    }

    /// Timber frame: 45 × 145 C24 at 600.
    pub fn timber() -> Self {
        Framing {
            material: FrameMaterial::Timber,
            stud: FrameSection::timber(45.0, 145.0),
            track: FrameSection::timber(45.0, 145.0),
            spacing: 0.6,
            noggins: true,
            sheathing: Some(Sheathing::osb()),
            layout: FrameLayout::default(),
        }
    }

    /// The usual framing of `material` for a structure layer `depth` deep
    /// (a floor's joists deeper than a wall's studs).
    pub fn for_depth(material: FrameMaterial, depth: f64) -> Self {
        let mut f = match material {
            FrameMaterial::Steel => Framing::steel(),
            FrameMaterial::Timber => Framing::timber(),
        };
        let fit = |list: Vec<FrameSection>| {
            list.into_iter()
                .filter(|s| s.depth <= depth + 0.006)
                .max_by(|a, b| a.depth.total_cmp(&b.depth))
        };
        match material {
            FrameMaterial::Steel => {
                if let Some(s) = fit(steel_studs()
                    .into_iter()
                    .filter(|s| (s.thickness - 0.001).abs() < 1e-6 || s.depth > 0.14)
                    .collect())
                {
                    let t = if s.depth > 0.14 { 0.0015 } else { 0.001 };
                    f.stud = steel_studs()
                        .into_iter()
                        .find(|x| x.depth == s.depth && (x.thickness - t).abs() < 1e-6)
                        .unwrap_or(s);
                    let stud = f.stud.clone();
                    f.track = steel_tracks()
                        .into_iter()
                        .filter(|x| {
                            x.depth >= stud.depth && (x.thickness - stud.thickness).abs() < 1e-6
                        })
                        .min_by(|a, b| a.depth.total_cmp(&b.depth))
                        .unwrap_or(f.track);
                }
            }
            FrameMaterial::Timber => {
                if let Some(s) = fit(timber_sections()) {
                    f.stud = s.clone();
                    f.track = s;
                }
            }
        }
        f
    }

    pub fn is_valid(&self) -> bool {
        self.stud.is_valid()
            && self.track.is_valid()
            && self.spacing >= 0.2
            && self.spacing <= 1.5
            && self
                .sheathing
                .as_ref()
                .is_none_or(|s| s.thickness > 0.0 && s.board.0 > 0.0 && s.board.1 > 0.0)
    }
}

impl Model {
    /// Whether `id` is a wall type or a slab type (what can be framed).
    fn framable(&self, id: u64) -> bool {
        self.wall_type(WallTypeId(id)).is_some()
            || self.slab_type(SlabTypeId(id)).is_some()
            || self.member_type(crate::MemberTypeId(id)).is_some()
    }

    /// The framing of a wall type or slab type, if it has one.
    /// The framing modifiers of a wall, if it has any.
    pub fn frame_edits(&self, wall: crate::WallId) -> Option<&FrameEdits> {
        self.frame_edits
            .get(&wall.0)
            .filter(|_| self.wall(wall).is_some())
    }

    /// Every wall's framing modifiers.
    pub fn all_frame_edits(&self) -> impl Iterator<Item = (crate::WallId, &FrameEdits)> {
        self.frame_edits
            .iter()
            .filter(|(id, _)| self.wall(crate::WallId(**id)).is_some())
            .map(|(id, e)| (crate::WallId(*id), e))
    }

    /// Sets (or, empty, takes away) a wall's framing modifiers.
    pub fn set_frame_edits(
        &mut self,
        wall: crate::WallId,
        edits: FrameEdits,
    ) -> Result<(), ModelError> {
        let Some(w) = self.wall(wall) else {
            return Err(ModelError::UnknownElement(wall.0));
        };
        let length = w.length();
        let mut e = edits;
        let tidy = |v: &mut Vec<f64>, top: f64| {
            v.retain(|x| x.is_finite() && *x > 0.0 && *x < top);
            v.sort_by(|a, b| a.total_cmp(b));
            v.dedup_by(|a, b| (*a - *b).abs() < 0.005);
        };
        tidy(&mut e.added, length);
        tidy(&mut e.removed, length);
        tidy(&mut e.cuts, length);
        tidy(&mut e.rows, w.height);
        tidy(&mut e.splits, w.height);
        let height = w.height;
        e.pieces.retain(|p| {
            let ok = |q: (f64, f64)| {
                q.0.is_finite()
                    && q.1.is_finite()
                    && q.0 >= -0.01
                    && q.0 <= length + 0.01
                    && q.1 >= -0.01
                    && q.1 <= height + 0.01
            };
            ok(p.from) && ok(p.to) && (p.from.0 - p.to.0).hypot(p.from.1 - p.to.1) > 0.02
        });
        if e.is_empty() {
            self.frame_edits.remove(&wall.0);
        } else {
            self.frame_edits.insert(wall.0, e);
        }
        Ok(())
    }

    /// Copies a wall's framing modifiers to other walls, as they are or
    /// reflected (its start at their end). Returns how many took them.
    pub fn copy_frame_edits(
        &mut self,
        from: crate::WallId,
        to: &[crate::WallId],
        reflected: bool,
    ) -> Result<usize, ModelError> {
        let e = self.frame_edits(from).cloned().unwrap_or_default();
        let mut n = 0;
        for &w in to {
            let Some(length) = self.wall(w).map(|w| w.length()) else {
                continue;
            };
            let c = if reflected {
                e.transformed(length, 1.0, true)
            } else {
                e.clone()
            };
            self.set_frame_edits(w, c)?;
            n += 1;
        }
        Ok(n)
    }

    /// A wall from one wall to another, square to the first, through
    /// `at` (or through the middle of where they face each other): the
    /// «muro entre dos» of the framers. Both walls straight, on the same
    /// level and facing each other; the new one is of `wall_type` (the
    /// first's if `None`), as high as the first, its ends on their middle
    /// lines so it meets them in a T.
    pub fn wall_between(
        &mut self,
        a: crate::WallId,
        b: crate::WallId,
        at: Option<crate::Point2>,
        wall_type: Option<WallTypeId>,
    ) -> Result<crate::WallId, ModelError> {
        let (wa, wb) = match (self.wall(a), self.wall(b)) {
            (Some(x), Some(y)) => (x.clone(), y.clone()),
            (None, _) => return Err(ModelError::UnknownElement(a.0)),
            (_, None) => return Err(ModelError::UnknownElement(b.0)),
        };
        let bad = |why: &str| ModelError::InvalidParameter(format!("wall between: {why}"));
        if wa.is_curved() || wb.is_curved() || wa.level != wb.level {
            return Err(bad("two straight walls on the same level"));
        }
        let middle = |w: &crate::Wall| -> Option<(crate::Point2, crate::Point2)> {
            let t = self.wall_type(w.wall_type)?.thickness();
            let (ext, int) = w.face_offsets(t);
            let n = (w.end - w.start).normalized()?.perp_left() * ((ext + int) / 2.0);
            Some((w.start + n, w.end + n))
        };
        let ((a0, a1), (b0, b1)) = match (middle(&wa), middle(&wb)) {
            (Some(x), Some(y)) => (x, y),
            _ => return Err(bad("walls without a type")),
        };
        let u = (a1 - a0).normalized().ok_or(bad("a wall without length"))?;
        let n = u.perp_left();
        let v = (b1 - b0).normalized().ok_or(bad("a wall without length"))?;
        if u.cross(v).abs() > 0.02 {
            return Err(bad("the walls are not parallel"));
        }
        // Where they face each other, along the first.
        let la = (a1 - a0).length();
        let (p, q) = ((b0 - a0).dot(u), (b1 - a0).dot(u));
        let (lo, hi) = (p.min(q).max(0.0), p.max(q).min(la));
        if hi - lo < 0.05 {
            return Err(bad("the walls do not face each other"));
        }
        let s = match at {
            Some(pt) => (pt - a0).dot(u).clamp(lo, hi),
            None => (lo + hi) / 2.0,
        };
        let start = a0 + u * s;
        let gap = (b0 - a0).dot(n);
        if gap.abs() < 0.05 {
            return Err(bad("the walls are in line"));
        }
        let end = start + n * gap;
        self.add_wall(crate::NewWall {
            wall_type: wall_type.unwrap_or(wa.wall_type),
            level: wa.level,
            start,
            end,
            bulge: 0.0,
            reference: crate::ReferenceLine::Center,
            height: wa.height,
            base_offset: wa.base_offset,
            top: wa.top,
        })
    }

    pub fn type_framing(&self, id: u64) -> Option<&Framing> {
        self.framings.get(&id).filter(|_| self.framable(id))
    }

    /// The framed types and their framing.
    pub fn framings(&self) -> impl Iterator<Item = (u64, &Framing)> {
        self.framings
            .iter()
            .filter(|(id, _)| self.framable(**id))
            .map(|(id, f)| (*id, f))
    }

    /// Frames a wall type or slab type (or takes its framing away, `None`).
    pub fn set_type_framing(&mut self, id: u64, f: Option<Framing>) -> Result<(), ModelError> {
        match f {
            None => {
                self.framings.remove(&id);
            }
            Some(f) => {
                if !self.framable(id) {
                    return Err(ModelError::UnknownElement(id));
                }
                if !f.is_valid() {
                    return Err(ModelError::NonPositive("framing"));
                }
                self.framings.insert(id, f);
            }
        }
        Ok(())
    }

    /// The material its members are drawn with: «Acero galvanizado» or
    /// «Madera C24» when the project has them (the library adds them with
    /// `archisim_library::frame_material`), or else any steel or timber.
    pub fn frame_member_material(&self, kind: FrameMaterial) -> Option<MaterialId> {
        let (name, cats): (&str, &[&str]) = match kind {
            FrameMaterial::Steel => (FRAME_STEEL, &["steel", "metal"]),
            FrameMaterial::Timber => (FRAME_TIMBER, &["timber", "wood"]),
        };
        self.materials()
            .find(|m| m.name == name)
            .or_else(|| {
                self.materials()
                    .find(|m| cats.contains(&m.category.as_str()))
            })
            .map(|m| m.id)
    }

    /// The index of the layer that the frame fills in a type's layers: its
    /// first structure layer, or else its thickest.
    pub fn frame_layer(layers: &[Layer]) -> Option<usize> {
        layers
            .iter()
            .position(|l| l.function == LayerFunction::Structure)
            .or_else(|| {
                layers
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.thickness.total_cmp(&b.1.thickness))
                    .map(|(i, _)| i)
            })
    }
}

/// What [`Model::frame_types_from_catalogue`] did with one type.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogueFit {
    /// The wall or slab type's id and name.
    pub id: u64,
    pub name: String,
    /// The depth of the layer the frame fills, m.
    pub depth: f64,
    /// The studs and tracks it took, or `None` when the catalogue has none
    /// that fits (the type keeps what it had).
    pub framing: Option<(FrameSection, FrameSection)>,
}

/// Which types [`Model::frame_types_from_catalogue`] frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogueScope {
    /// Only those that already have a frame: their sections change.
    Framed,
    /// Those, and every exterior wall type whose frame layer is
    /// insulation between boards (the cavity of a steel frame façade; the
    /// partitions inside are a drywall system of their own).
    Cavities,
}

impl Framing {
    /// A steel frame of a catalogue's sections for a layer `depth` deep:
    /// the deepest C that fits (6 mm of play), in its thinnest gauge, and
    /// the narrowest U it fits in, of that gauge or the next one up.
    /// `None` if the catalogue has no C that fits.
    pub fn from_catalogue(catalogue: &[(FrameMaterial, FrameSection)], depth: f64) -> Option<Self> {
        let steel: Vec<&FrameSection> = catalogue
            .iter()
            .filter(|(m, s)| *m == FrameMaterial::Steel && s.is_valid())
            .map(|(_, s)| s)
            .collect();
        let deepest = steel
            .iter()
            .filter(|s| s.lip > 0.0 && s.depth <= depth + 0.006)
            .map(|s| s.depth)
            .fold(f64::NEG_INFINITY, f64::max);
        if !deepest.is_finite() {
            return None;
        }
        let stud = steel
            .iter()
            .filter(|s| s.lip > 0.0 && (s.depth - deepest).abs() < 1e-6)
            .min_by(|a, b| a.thickness.total_cmp(&b.thickness))?;
        let track = steel
            .iter()
            .filter(|s| {
                s.lip == 0.0 && s.depth >= stud.depth - 1e-6 && s.thickness >= stud.thickness - 1e-6
            })
            .min_by(|a, b| {
                a.depth
                    .total_cmp(&b.depth)
                    .then(a.thickness.total_cmp(&b.thickness))
            })
            .map(|s| (*s).clone())
            .unwrap_or_else(|| FrameSection {
                name: format!(
                    "U {:.0} (sin perfil en el catálogo)",
                    stud.depth * 1000.0 + 3.0
                ),
                ..FrameSection::steel(
                    stud.depth * 1000.0 + 3.0,
                    stud.width * 1000.0,
                    0.0,
                    stud.thickness * 1000.0,
                )
            });
        Some(Framing {
            material: FrameMaterial::Steel,
            stud: (*stud).clone(),
            track,
            spacing: 0.6,
            noggins: true,
            // The boards are layers of the type already.
            sheathing: None,
            layout: FrameLayout::default(),
        })
    }
}

impl Model {
    /// Gives the wall and slab types the studs and tracks of a supplier's
    /// catalogue (a file of the studio's library, read with
    /// [`parse_section_catalogue`]), by the depth of the layer their frame
    /// fills. A type that is framed keeps its spacing, blocking and
    /// boards. Returns what was done with each type it looked at.
    pub fn frame_types_from_catalogue(
        &mut self,
        catalogue: &[(FrameMaterial, FrameSection)],
        scope: CatalogueScope,
    ) -> Vec<CatalogueFit> {
        // Each type with the layer its frame fills.
        let mut todo: Vec<(u64, String, Vec<Layer>, usize, bool)> = Vec::new();
        let mut cavity_types: Vec<(WallTypeId, usize)> = Vec::new();
        for t in self.wall_types() {
            let framed = self.framings.contains_key(&t.id.0);
            let cavity =
                if scope == CatalogueScope::Cavities && t.function == WallFunction::Exterior {
                    self.cavity_layer(&t.layers)
                } else {
                    None
                };
            let at = cavity.or_else(|| Model::frame_layer(&t.layers).filter(|_| framed));
            if let Some(i) = at {
                if !framed {
                    cavity_types.push((t.id, i));
                }
                todo.push((t.id.0, t.name.clone(), t.layers.clone(), i, framed));
            }
        }
        for t in self.slab_types() {
            if self.framings.contains_key(&t.id.0) {
                if let Some(i) = Model::frame_layer(&t.layers) {
                    todo.push((t.id.0, t.name.clone(), t.layers.clone(), i, true));
                }
            }
        }
        let mut out = Vec::new();
        for (id, name, layers, i, framed) in todo {
            let depth = layers[i].thickness;
            let fit = Framing::from_catalogue(catalogue, depth);
            let framing = fit.map(|mut f| {
                if framed {
                    if let Some(old) = self.framings.get(&id) {
                        f.spacing = old.spacing;
                        f.noggins = old.noggins;
                        f.sheathing = old.sheathing.clone();
                    }
                }
                f
            });
            if let Some(f) = &framing {
                self.framings.insert(id, f.clone());
                // A cavity framed now: it is the wall's structure (where
                // the frame goes), and what was marked so outside it (a
                // cladding read from another program) is a finish.
                if let Some((t, at)) = cavity_types.iter().find(|(t, _)| t.0 == id) {
                    if let Some(wt) = self.wall_type(*t).cloned() {
                        let layers: Vec<Layer> = wt
                            .layers
                            .iter()
                            .enumerate()
                            .map(|(k, l)| Layer {
                                function: if k == *at {
                                    LayerFunction::Structure
                                } else if l.function == LayerFunction::Structure {
                                    LayerFunction::Finish
                                } else {
                                    l.function
                                },
                                ..l.clone()
                            })
                            .collect();
                        let _ = self.edit_wall_type(*t, wt.name.clone(), wt.function, layers);
                    }
                }
            }
            out.push(CatalogueFit {
                id,
                name,
                depth,
                framing: framing.map(|f| (f.stud, f.track)),
            });
        }
        out
    }

    /// The layer a steel frame fills in a wall's layers: the thickest
    /// insulation (or air) layer with something on each side of it.
    fn cavity_layer(&self, layers: &[Layer]) -> Option<usize> {
        let soft = |l: &Layer| {
            matches!(
                l.function,
                LayerFunction::Insulation | LayerFunction::AirGap
            ) || self.material(l.material).is_some_and(|m| {
                let n = m.name.to_lowercase();
                m.category == "insulation"
                    || m.category == "air"
                    || n.contains("lana")
                    || n.contains("aislamiento")
                    || n.contains("cámara")
            })
        };
        (1..layers.len().saturating_sub(1))
            .filter(|i| soft(&layers[*i]))
            .max_by(|a, b| layers[*a].thickness.total_cmp(&layers[*b].thickness))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalogue_is_read_from_text() {
        let text = "# perfiles del proveedor\nnombre;material;canto;ala;pestaña;espesor\nC-90-10;acero;90;40;12;1,0\nU-92;steel;92;35;0;1\nPino 45x145;madera;145;45\nmal;acero;90;40\n";
        let list = parse_section_catalogue(text);
        assert_eq!(list.len(), 3, "{list:?}");
        assert_eq!(list[0].1.name, "C-90-10");
        assert!((list[0].1.thickness - 0.001).abs() < 1e-9 && list[0].1.lip > 0.0);
        assert_eq!(list[1].1.lip, 0.0);
        assert_eq!(list[2].0, FrameMaterial::Timber);
        assert!((list[2].1.depth - 0.145).abs() < 1e-9 && (list[2].1.width - 0.045).abs() < 1e-9);
    }

    #[test]
    fn own_framing_stays_in_place_when_the_wall_is_stretched() {
        let mut m = Model::new("T");
        let level = m.add_level("Planta baja", 0.0);
        let mat = m.add_material("Lana", "insulation", [180, 180, 180], CutPattern::Solid);
        let wt = m
            .add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![Layer {
                    material: mat,
                    thickness: 0.15,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        let w = m
            .add_wall(NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(6.0, 0.0),
                bulge: 0.0,
                reference: ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                top: WallTop::Unconnected,
            })
            .unwrap();
        let edits = FrameEdits {
            added: vec![1.0, 5.0],
            pieces: vec![LoosePiece {
                kind: LooseKind::Plate,
                from: (4.5, 1.0),
                to: (5.5, 1.0),
            }],
            ..Default::default()
        };
        m.set_frame_edits(w, edits).unwrap();
        // Longer at the start: everything stays where it was in the plan.
        m.stretch_wall(w, Point2::new(-1.0, 0.0), Point2::new(6.0, 0.0))
            .unwrap();
        let e = m.frame_edits(w).unwrap();
        assert_eq!(e.added, vec![2.0, 6.0]);
        assert!((e.pieces[0].from.0 - 5.5).abs() < 1e-9);
        // Shorter at the end: what falls off goes.
        m.stretch_wall(w, Point2::new(-1.0, 0.0), Point2::new(4.0, 0.0))
            .unwrap();
        let e = m.frame_edits(w).unwrap();
        assert_eq!(e.added, vec![2.0]);
        assert!(e.pieces.is_empty());
    }

    #[test]
    fn a_wall_goes_between_two() {
        let mut m = Model::new("T");
        let level = m.add_level("Planta baja", 0.0);
        let mat = m.add_material("Lana", "insulation", [180, 180, 180], CutPattern::Solid);
        let wt = m
            .add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![Layer {
                    material: mat,
                    thickness: 0.15,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        let wall = |m: &mut Model, a: Point2, b: Point2| {
            m.add_wall(NewWall {
                wall_type: wt,
                level,
                start: a,
                end: b,
                bulge: 0.0,
                reference: ReferenceLine::ExteriorFace,
                height: 2.7,
                base_offset: 0.0,
                top: WallTop::Unconnected,
            })
            .unwrap()
        };
        let a = wall(&mut m, Point2::new(0.0, 0.0), Point2::new(6.0, 0.0));
        let b = wall(&mut m, Point2::new(8.0, 4.0), Point2::new(2.0, 4.0));
        // In the middle of where they face each other, between their
        // middle lines (each one's body lies to the right of its line).
        let c = m.wall_between(a, b, None, None).unwrap();
        let w = m.wall(c).unwrap();
        assert!(
            (w.start.x - 4.0).abs() < 1e-9 && (w.start.y + 0.075).abs() < 1e-9,
            "{w:?}"
        );
        assert!((w.end.y - 4.075).abs() < 1e-9, "{w:?}");
        // Through a point, kept to where they face.
        let d = m
            .wall_between(a, b, Some(Point2::new(0.5, 2.0)), None)
            .unwrap();
        assert!((m.wall(d).unwrap().start.x - 2.0).abs() < 1e-9);
        // Not parallel: no.
        let e = wall(&mut m, Point2::new(7.0, 0.0), Point2::new(7.0, 3.0));
        assert!(m.wall_between(a, e, None, None).is_err());
    }

    #[test]
    fn sections_weigh_and_framings_are_kept() {
        let c = FrameSection::steel(90.0, 40.0, 12.0, 1.0);
        assert_eq!(c.name, "C 90×40×12×1");
        // (90 + 80 + 24) mm × 1 mm × 7850 kg/m³ ≈ 1,52 kg/m.
        assert!((c.kg_per_m() - 1.523).abs() < 0.01, "{}", c.kg_per_m());
        let t = FrameSection::timber(45.0, 145.0);
        assert!((t.area() - 0.006525).abs() < 1e-9);
        let f = Framing::for_depth(FrameMaterial::Steel, 0.15);
        assert!((f.stud.depth - 0.15).abs() < 1e-9 && f.track.depth >= f.stud.depth);
        let w = Framing::for_depth(FrameMaterial::Timber, 0.2);
        assert!((w.stud.depth - 0.195).abs() < 1e-9);
        let mut m = Model::new("T");
        let wt = m.wall_types().next().map(|t| t.id);
        let wt = wt.unwrap_or_else(|| {
            let mat = m.add_material("Hormigón", "concrete", [180, 180, 180], CutPattern::Solid);
            m.add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![Layer {
                    material: mat,
                    thickness: 0.15,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap()
        });
        m.set_type_framing(wt.0, Some(Framing::steel())).unwrap();
        assert!(m.type_framing(wt.0).is_some());
        assert!(m.set_type_framing(999_999, Some(Framing::steel())).is_err());
        let mut bad = Framing::steel();
        bad.spacing = 0.0;
        assert!(m.set_type_framing(wt.0, Some(bad)).is_err());
        m.set_type_framing(wt.0, None).unwrap();
        assert_eq!(m.framings().count(), 0);
    }

    #[test]
    fn a_catalogue_frames_the_cavities() {
        let text = "SFC090 1,2;acero;90;43;15;1,2\nSFC100 1,5;acero;100;43;15;1,5\nSFC100 1,2;acero;100;43;15;1,2\nSFU100 1,2;acero;103;43;0;1,2\nSFU090 1,2;acero;93;43;0;1,2\n";
        let cat = parse_section_catalogue(text);
        let mut m = Model::new("P");
        let board = m.add_material("Placa de yeso", "plaster", [230; 3], CutPattern::Solid);
        let wool = m.add_material(
            "Lana mineral",
            "insulation",
            [250, 230, 150],
            CutPattern::Insulation,
        );
        let block = m.add_material("Bloque", "concrete", [180; 3], CutPattern::Cross);
        let l = |m, t| Layer {
            material: m,
            thickness: t,
            function: LayerFunction::Finish,
        };
        let facade = m
            .add_wall_type(
                "Fachada",
                WallFunction::Exterior,
                vec![l(board, 0.0125), l(wool, 0.1), l(board, 0.0125)],
            )
            .unwrap();
        let thin = m
            .add_wall_type(
                "Fachada fina",
                WallFunction::Exterior,
                vec![l(board, 0.0125), l(wool, 0.05), l(board, 0.0125)],
            )
            .unwrap();
        m.add_wall_type("Bloque", WallFunction::Exterior, vec![l(block, 0.25)])
            .unwrap();
        // Only what is framed: nothing yet.
        assert!(m
            .frame_types_from_catalogue(&cat, CatalogueScope::Framed)
            .is_empty());
        let fits = m.frame_types_from_catalogue(&cat, CatalogueScope::Cavities);
        assert_eq!(fits.len(), 2, "the block wall is not a cavity: {fits:?}");
        // A partition inside is a drywall system of its own: not framed.
        let inside = m
            .add_wall_type(
                "Tabique de placa",
                WallFunction::Interior,
                vec![l(board, 0.0125), l(wool, 0.1), l(board, 0.0125)],
            )
            .unwrap();
        m.frame_types_from_catalogue(&cat, CatalogueScope::Cavities);
        assert!(m.type_framing(inside.0).is_none());
        let f = m.type_framing(facade.0).unwrap();
        assert_eq!(f.stud.name, "SFC100 1,2", "the deepest C, thinnest gauge");
        // The cavity is now the wall's structure, where the frame goes.
        let layers = &m.wall_type(facade).unwrap().layers;
        assert_eq!(Model::frame_layer(layers), Some(1));
        assert_eq!(f.track.name, "SFU100 1,2");
        // 50 mm: no C of the catalogue fits; left as it was.
        let t = fits.iter().find(|x| x.id == thin.0).unwrap();
        assert!(t.framing.is_none());
        assert!(m.type_framing(thin.0).is_none());
    }
}
