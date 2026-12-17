//! Light framing (steel frame and timber frame): the members of the walls,
//! floors and roofs whose types are framed (`Model::type_framing`), laid
//! from the elements as they are, so that they follow every change. Nothing
//! is stored: the members, the prefabricated panels and the cut list are
//! worked out here each time.
//!
//! - Walls (straight ones): cut into panels no longer than [`PANEL_MAX`]
//!   at a stud; each panel with its bottom and top tracks (plates; a double
//!   top plate in timber), studs at the spacing from the start of the wall,
//!   a double stud at each end, and round every door and window a king
//!   stud, a jack stud, a header, a sill track and short studs above and
//!   below; a row of noggins at mid-height. The frame stands in the type's
//!   frame layer (`Model::frame_layer`). Where a wall meets another, it
//!   stops at the other's frame (a T), or one of the two (the older) runs
//!   to the outside of the other's (an L).
//! - Floors: joists square to the longest side of the outline at the
//!   spacing, cut by the outline and its holes, with a rim joist round the
//!   edges and the holes, and a row of blocking at the middle.
//! - Roofs: rafters down each plane, with a rim along its edges (eaves,
//!   verges, ridge and hips).

use crate::solid::{Solid, SolidOwner, P3};
use archisim_core::{
    BlockKind, Bracing, FrameMaterial, FrameSection, Framing, HeaderKind, JoistKind, Model, Point2,
    PostKind, StudMode, TrussKind, Vec2, WallId,
};

/// The longest prefabricated wall panel that travels on a lorry, metres.
pub const PANEL_MAX: f64 = 6.0;
/// The widest floor or roof cassette that travels without escort, metres.
pub const CASSETTE_MAX: f64 = 2.4;

/// What a member does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    BottomTrack,
    TopTrack,
    /// The second top plate of a timber wall, over the joints of the panels.
    TopPlate,
    Stud,
    /// The full-height stud beside a door or window.
    KingStud,
    /// The stud under the header, beside the king stud.
    JackStud,
    Header,
    /// The track under a window.
    SillTrack,
    /// A short stud above a header or under a sill.
    Cripple,
    Noggin,
    Joist,
    Rim,
    Blocking,
    Rafter,
    /// The edge members of a roof plane: eaves, verge, ridge, hip.
    RoofRim,
    /// The tie across the foot of a pair of rafters (with them, a truss).
    Tie,
    /// A flat strap across the studs, at a row of blocking.
    Strap,
    /// A diagonal strap of a St Andrew's cross.
    Brace,
    /// A gusset plate at the end of a diagonal strap.
    Gusset,
    /// A stud or diagonal inside a truss header.
    HeaderWeb,
    /// A diagonal between studs of a wall framed as a lattice (celosía).
    Diagonal,
    /// A post or diagonal of a roof truss or a floor truss.
    Web,
    /// The collar of an attic truss, over the room.
    Collar,
    /// The top or bottom chord of a floor truss.
    Chord,
    /// A stud of a framed column.
    Post,
    /// A member of a framed beam.
    BeamMember,
    /// A knee brace from a framed column up to a framed beam.
    Knee,
    /// A stringer of a steel frame stair.
    Stringer,
    /// A track under a tread or across a landing of a steel frame stair.
    Tread,
    /// A post or diagonal of a floor's rim made a truss (its chords stay
    /// rims): it bears on the wall under it, so it is no spanning truss.
    RimWeb,
}

impl Role {
    pub const ALL: [Role; 30] = [
        Role::BottomTrack,
        Role::TopTrack,
        Role::TopPlate,
        Role::Stud,
        Role::KingStud,
        Role::JackStud,
        Role::Header,
        Role::SillTrack,
        Role::Cripple,
        Role::Noggin,
        Role::Joist,
        Role::Rim,
        Role::Blocking,
        Role::Rafter,
        Role::RoofRim,
        Role::Tie,
        Role::Strap,
        Role::Brace,
        Role::Gusset,
        Role::HeaderWeb,
        Role::Diagonal,
        Role::Web,
        Role::Collar,
        Role::Chord,
        Role::Post,
        Role::BeamMember,
        Role::Knee,
        Role::Stringer,
        Role::Tread,
        Role::RimWeb,
    ];

    /// Its name, as each trade calls it.
    pub fn name(self, m: FrameMaterial) -> &'static str {
        let steel = m == FrameMaterial::Steel;
        match self {
            Role::BottomTrack if steel => "Canal inferior",
            Role::BottomTrack => "Durmiente inferior",
            Role::TopTrack if steel => "Canal superior",
            Role::TopTrack => "Carrera superior",
            Role::TopPlate => "Carrera de atado",
            Role::Stud => "Montante",
            Role::KingStud => "Montante de refuerzo",
            Role::JackStud => "Montante de apoyo del dintel",
            Role::Header => "Dintel",
            Role::SillTrack if steel => "Canal de antepecho",
            Role::SillTrack => "Travesaño de antepecho",
            Role::Cripple => "Montante corto",
            Role::Noggin if steel => "Travesaño (bloqueo)",
            Role::Noggin => "Travesaño (noggin)",
            Role::Joist => "Vigueta",
            Role::Rim if steel => "Canal de borde (zuncho)",
            Role::Rim => "Zuncho de borde",
            Role::Blocking => "Riostra",
            Role::Rafter => "Cabio",
            Role::RoofRim => "Zuncho de faldón",
            Role::Tie => "Tirante (cercha)",
            Role::Strap => "Fleje horizontal",
            Role::Brace => "Fleje diagonal (cruz)",
            Role::Gusset => "Cartela",
            Role::HeaderWeb => "Montante o diagonal del dintel",
            Role::Diagonal => "Diagonal de celosía",
            Role::Web => "Montante o diagonal de cercha",
            Role::Collar => "Puente (cercha habitable)",
            Role::Chord => "Cordón (cercha de forjado)",
            Role::Post => "Montante de pilar",
            Role::BeamMember => "Viga de entramado",
            Role::Knee => "Tornapunta",
            Role::Stringer => "Zanca",
            Role::Tread => "Soporte de peldaño",
            Role::RimWeb => "Montante o diagonal del zuncho",
        }
    }

    /// Whether it is cut from the track section (else from the stud's).
    fn of_track(self) -> bool {
        matches!(
            self,
            Role::BottomTrack
                | Role::TopTrack
                | Role::TopPlate
                | Role::SillTrack
                | Role::Noggin
                | Role::Rim
                | Role::RimWeb
                | Role::Blocking
                | Role::RoofRim
        )
    }
}

/// One member of a frame: a straight piece of a section between two
/// points, its web (`depth`) along `across`, its flanges (`width`) along
/// `open` (steel Cs open that way).
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    pub owner: SolidOwner,
    pub role: Role,
    pub material: FrameMaterial,
    pub section: FrameSection,
    pub start: P3,
    pub end: P3,
    pub across: P3,
    pub open: P3,
    /// The prefabricated panel it belongs to (walls, floor and roof
    /// cassettes), from 0.
    pub panel: Option<usize>,
    /// Where it runs along its wall's drawn line, from the start (walls).
    pub along: [f64; 2],
}

impl Member {
    pub fn length(&self) -> f64 {
        len(sub(self.end, self.start))
    }

    pub fn kg(&self) -> f64 {
        self.length() * self.section.kg_per_m()
    }

    /// Volume of timber, m³ (0 for steel).
    pub fn m3(&self) -> f64 {
        if self.section.is_steel() {
            0.0
        } else {
            self.length() * self.section.area()
        }
    }
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: P3, k: f64) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}
fn p3(p: Point2, z: f64) -> P3 {
    [p.x, p.y, z]
}
fn v3(v: Vec2) -> P3 {
    [v.x, v.y, 0.0]
}
const UP: P3 = [0.0, 0.0, 1.0];

thread_local! {
    static SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with the framed walls, floors and roofs drawn as their bare
/// frames (the 3D view's «Entramado a la vista», the pictures).
pub fn with_frames_shown<T>(f: impl FnOnce() -> T) -> T {
    let old = SHOWN.with(|c| c.replace(true));
    let out = f();
    SHOWN.with(|c| c.set(old));
    out
}

/// Whether [`crate::solid::model_solids`] draws the bare frames.
pub fn frames_shown() -> bool {
    SHOWN.with(|c| c.get())
}

/// Where the frame of a type stands in its layers: the offset of its
/// middle from the first face (the exterior face of a wall, the top of a
/// slab) and the depth of its layer.
fn frame_band(layers: &[archisim_core::Layer]) -> Option<(f64, f64)> {
    let k = Model::frame_layer(layers)?;
    let before: f64 = layers[..k].iter().map(|l| l.thickness).sum();
    Some((before + layers[k].thickness / 2.0, layers[k].thickness))
}

/// A wall's frame line: the middle of its frame layer, straight or along
/// the arc of a curved wall, measured `u` along the drawn line from its
/// start; with its frame's depth and the wall's top.
struct WallLine {
    wall: archisim_core::Wall,
    length: f64,
    /// Offset of the frame's middle from the drawn line (left positive).
    centre: f64,
    depth: f64,
    framed: bool,
    curved: bool,
    /// The wall's own top, from project zero, and its base.
    top: f64,
    base: f64,
    /// The undersides of the roof it is trimmed under (`z = a·x + b·y + c`).
    trims: Vec<[f64; 3]>,
    /// How deep the finishes turned over its top are (a parapet's coping):
    /// the frame stops under them.
    cap: f64,
}

impl WallLine {
    /// The frame's middle at `u`, `off` more to the left.
    fn point(&self, u: f64, off: f64) -> Point2 {
        if self.curved {
            self.wall
                .point_at((u / self.length).clamp(-0.5, 1.5), self.centre + off)
        } else {
            let d = self.wall.end - self.wall.start;
            let t = d.normalized().unwrap_or(Vec2::new(1.0, 0.0));
            self.wall.start + t * u + t.perp_left() * (self.centre + off)
        }
    }

    /// The direction of the wall at `u`.
    fn tangent(&self, u: f64) -> Vec2 {
        let h = 0.01;
        (self.wall.point_at((u + h) / self.length, 0.0)
            - self.wall.point_at((u - h) / self.length, 0.0))
        .normalized()
        .unwrap_or(Vec2::new(1.0, 0.0))
    }

    /// Its exterior side at `u`.
    fn normal(&self, u: f64) -> Vec2 {
        self.tangent(u).perp_left()
    }

    /// The top of the wall at `u` (from project zero): its own, the
    /// upper edge of its profile, or under the roof it is trimmed under.
    fn top_at(&self, u: f64) -> f64 {
        // (`top` is already under the coping, `cap`.)
        let mut z = match &self.wall.profile {
            Some(p) => {
                self.base + upper_edge(&p.outline, u).unwrap_or(self.top + self.cap - self.base)
                    - self.cap
            }
            None => self.top,
        };
        let p = self.point(u, 0.0);
        for t in &self.trims {
            z = z.min(t[0] * p.x + t[1] * p.y + t[2] - self.cap);
        }
        z
    }

    /// How steep the top is at `u` (rise per run).
    fn top_slope(&self, u: f64) -> f64 {
        let h = 0.02;
        (self.top_at(u + h) - self.top_at(u - h)) / (2.0 * h)
    }
}

/// The highest point of a polygon over `x` (an outline in elevation).
fn upper_edge(outline: &[Point2], x: f64) -> Option<f64> {
    let n = outline.len();
    let mut best: Option<f64> = None;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
        if x < lo - 1e-9 || x > hi + 1e-9 {
            continue;
        }
        let z = if (b.x - a.x).abs() < 1e-9 {
            a.y.max(b.y)
        } else {
            a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x)
        };
        best = Some(best.map_or(z, |m: f64| m.max(z)));
    }
    best
}

fn wall_line(model: &Model, id: WallId) -> Option<WallLine> {
    let w = model.wall(id)?;
    let t = model.wall_type(w.wall_type)?;
    let (ext, _) = w.face_offsets(t.thickness());
    let (mid, layer) = frame_band(&t.layers)?;
    let framed = model.type_framing(w.wall_type.0).is_some();
    let depth = model
        .type_framing(w.wall_type.0)
        .map_or(layer, |f| f.stud.depth.max(f.track.depth));
    let length = w.length();
    if length < 1e-6 {
        return None;
    }
    let level = model.level(w.level).map_or(0.0, |l| l.elevation);
    let base = level + w.base_offset;
    let trims = model.wall_trim_planes(id);
    let top = if trims.is_empty() {
        base + w.height
    } else {
        model.wall_top_z(w)
    };
    let (over_ext, over_int) = t.wrapping_sets(t.wrap_top);
    let cap: f64 = if over_ext.is_empty() {
        over_int
    } else {
        over_ext
    }
    .iter()
    .map(|&l| t.layers[l].thickness)
    .sum();
    Some(WallLine {
        wall: w.clone(),
        length,
        centre: ext - mid,
        depth,
        framed,
        curved: w.is_curved(),
        top: top - cap,
        base,
        trims,
        cap,
    })
}

/// Where along a straight wall's frame (from `u0` to `u1`) the pillars
/// standing in it are, merged and sorted: those reaching across the frame's
/// band for most of its height.
fn pillar_spans(model: &Model, id: WallId, line: &WallLine, u0: f64, u1: f64) -> Vec<(f64, f64)> {
    if line.curved {
        return Vec::new();
    }
    let p0 = line.point(0.0, 0.0);
    let t = line.tangent(0.0);
    let n = t.perp_left();
    let half = line.depth / 2.0;
    let height = line.top - line.base;
    let mut spans: Vec<(f64, f64)> = crate::junctions::wall_column_cuts(model, id)
        .into_iter()
        .filter(|c| {
            let over = c.z.1.min(line.top) - c.z.0.max(line.base);
            over > height * 0.5
        })
        .filter_map(|c| {
            let us = c.outline.iter().map(|v| (*v - p0).dot(t));
            let ns: Vec<f64> = c.outline.iter().map(|v| (*v - p0).dot(n)).collect();
            let (nmin, nmax) = (
                ns.iter().copied().fold(f64::INFINITY, f64::min),
                ns.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            );
            // It must cut through the frame, not stand beside it.
            if nmax < -half + 0.01 || nmin > half - 0.01 {
                return None;
            }
            let (a, b) = us.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), u| {
                (a.min(u), b.max(u))
            });
            let (a, b) = (a.max(u0), b.min(u1));
            (b - a > 0.02).then_some((a, b))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for s in spans {
        match out.last_mut() {
            Some(l) if s.0 <= l.1 + 0.01 => l.1 = l.1.max(s.1),
            _ => out.push(s),
        }
    }
    out
}

/// How much the frame of `id` is lengthened (positive) or shortened at its
/// start and end where it meets other walls (straight ones).
fn wall_end_trims(model: &Model, id: WallId, line: &WallLine) -> [f64; 2] {
    let w = &line.wall;
    let mut out = [0.0; 2];
    for (k, u_end) in [(0usize, 0.0), (1, line.length)] {
        // Pointing out of the wall at this end.
        let t = line.tangent(u_end);
        let out_dir = if k == 0 { -t } else { t };
        let p = line.point(u_end, 0.0);
        let mut best: Option<f64> = None;
        for o in model.walls() {
            if o.id == id || o.level != w.level || !w.allow_join[k] || o.is_curved() {
                continue;
            }
            let Some(ol) = wall_line(model, o.id) else {
                continue;
            };
            let (oa, ou) = (o.start, ol.tangent(0.0));
            let on = ou.perp_left();
            let thick = model.wall_type(o.wall_type).map_or(0.3, |t| t.thickness());
            // Near the other's drawn line, within its length.
            let along = (p - oa).dot(ou);
            if along < -thick || along > ol.length + thick {
                continue;
            }
            let off = (p - oa).dot(on);
            if (off - ol.centre).abs() > thick + line.depth {
                continue;
            }
            let k_dir = out_dir.dot(on);
            if k_dir.abs() < 0.3 {
                continue;
            }
            // An L: the ends are together. The older wall runs through.
            let at_end = along < thick || along > ol.length - thick;
            let through = at_end && ol.framed && id.0 < o.id.0;
            let target = if (k_dir > 0.0) != through {
                ol.centre - ol.depth / 2.0
            } else {
                ol.centre + ol.depth / 2.0
            };
            let t = (target - off) / k_dir;
            if t.abs() <= thick + line.depth {
                best = Some(best.map_or(t, |b: f64| if t.abs() < b.abs() { t } else { b }));
            }
        }
        out[k] = best.unwrap_or(0.0);
    }
    out
}

/// The studs of a post at an end, from the end inwards (`inward` 1 at a
/// start, -1 at an end): which way each opens. A box closes lip to lip.
fn post_studs(kind: PostKind, inward: f64, open: f64) -> Vec<f64> {
    match kind {
        PostKind::None | PostKind::Single => vec![open],
        PostKind::Double => vec![open, open],
        PostKind::Box => vec![inward, -inward],
        PostKind::Triple => vec![open, open, open],
    }
}

/// The studs of a post where another wall `half` × 2 wide butts in, as
/// offsets from its middle along the wall and which way each opens: one in
/// the middle, one each side of it, a box in the middle, or all three.
fn tee_studs(kind: PostKind, half: f64, sw: f64, open: f64) -> Vec<(f64, f64)> {
    let side = half + sw / 2.0;
    match kind {
        PostKind::None => Vec::new(),
        PostKind::Single => vec![(0.0, open)],
        // Each faces away from the other wall, its web to it.
        PostKind::Double => vec![(-side, -1.0), (side, 1.0)],
        PostKind::Box => vec![(-sw / 2.0, 1.0), (sw / 2.0, -1.0)],
        PostKind::Triple => vec![(-side, -1.0), (0.0, open), (side, 1.0)],
    }
}

/// Where other straight walls butt into the straight wall `id` (their
/// ends inside its length, coming in at a clear angle): the point along
/// its frame line and half the width of the other's frame (or wall).
fn tees_into(model: &Model, id: WallId, line: &WallLine) -> Vec<(f64, f64)> {
    if line.curved {
        return Vec::new();
    }
    let host_thick = model
        .wall_type(line.wall.wall_type)
        .map_or(0.3, |t| t.thickness());
    let (p0, t, n) = (line.point(0.0, 0.0), line.tangent(0.0), line.normal(0.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for o in model.walls() {
        if o.id == id || o.level != line.wall.level || o.is_curved() {
            continue;
        }
        let Some(dir) = (o.end - o.start).normalized() else {
            continue;
        };
        if (dir.x * n.x + dir.y * n.y).abs() < 0.26 {
            continue;
        }
        let half = wall_line(model, o.id).map_or_else(
            || model.wall_type(o.wall_type).map_or(0.1, |t| t.thickness()) / 2.0,
            |l| l.depth / 2.0,
        );
        for (k, p) in [(0usize, o.start), (1, o.end)] {
            if !o.allow_join[k] {
                continue;
            }
            let d = p - p0;
            let along = d.x * t.x + d.y * t.y;
            let off = d.x * n.x + d.y * n.y;
            let inside = along > half + 0.05 && along < line.length - half - 0.05;
            if inside
                && off.abs() <= host_thick + 0.05
                && !out.iter().any(|q| (q.0 - along).abs() < 0.01)
            {
                out.push((along, half));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The section of a header over a hole `span` wide: two of the studs'
/// section on edge, deeper as the span grows (about an eighth of the span
/// in timber and a tenth in steel), no deeper than `room`.
pub fn header_section(f: &Framing, span: f64, room: f64) -> FrameSection {
    let want = match f.material {
        FrameMaterial::Steel => span / 10.0,
        FrameMaterial::Timber => span / 8.0,
    };
    if want <= f.stud.depth {
        return f.stud.clone();
    }
    let list: Vec<FrameSection> = match f.material {
        FrameMaterial::Steel => archisim_core::steel_studs()
            .into_iter()
            .filter(|s| (s.thickness - f.stud.thickness.max(0.0015)).abs() < 1e-6)
            .collect(),
        FrameMaterial::Timber => archisim_core::timber_sections()
            .into_iter()
            .filter(|s| (s.width - f.stud.width).abs() < 1e-6)
            .collect(),
    };
    let fits = |s: &&FrameSection| s.depth <= room + 1e-6;
    list.iter()
        .filter(fits)
        .filter(|s| s.depth >= want - 1e-6)
        .min_by(|a, b| a.depth.total_cmp(&b.depth))
        .or_else(|| {
            list.iter()
                .filter(fits)
                .max_by(|a, b| a.depth.total_cmp(&b.depth))
        })
        .filter(|s| s.depth > f.stud.depth)
        .cloned()
        .unwrap_or_else(|| f.stud.clone())
}

/// The members of a framed wall (none if its type is not framed), panel
/// by panel. Straight or curved; its top follows its profile or the roof
/// it is trimmed under (gables, lean-tos).
/// The narrowest stretch of wall that gets diagonals to its corners.
const CORNER_BRACE_MIN: f64 = 0.5;

pub fn wall_members(model: &Model, id: WallId) -> Vec<Member> {
    let Some(w) = model.wall(id) else {
        return Vec::new();
    };
    let Some(f) = model.type_framing(w.wall_type.0).cloned() else {
        return Vec::new();
    };
    let Some(line) = wall_line(model, id) else {
        return Vec::new();
    };
    let trims = wall_end_trims(model, id, &line);
    let edits = model.frame_edits(id).cloned().unwrap_or_default();
    let level_z = model.level(w.level).map_or(0.0, |l| l.elevation);
    let base = line.base;
    let (u0, u1) = (-trims[0], line.length + trims[1]);
    if u1 - u0 < f.stud.width * 2.0 || line.top_at((u0 + u1) / 2.0) - base < 0.2 {
        return Vec::new();
    }
    let sw = f.stud.width;
    let steel = f.material == FrameMaterial::Steel;
    // How high a track or plate lies.
    let lay = |s: &FrameSection| if s.is_steel() { s.thickness } else { s.width };
    let tw = lay(f.track_section());
    // A track's line runs through the middle of its profile (the solid is
    // built about it), so its web is half its flange width off the line:
    // that far in from the face it lies on. (A timber plate, half its
    // thickness: the same.)
    let tl = f.track_section().width / 2.0;
    let plates = if steel { 1.0 } else { 2.0 };
    let stud_lo = base + tw;
    // Where the studs stop under the top track(s), square to a sloping top.
    let stud_hi = |u: f64| {
        let s = line.top_slope(u);
        line.top_at(u) - tw * plates * (1.0 + s * s).sqrt()
    };
    // The holes: along the frame line, and their bottom and top.
    let holes: Vec<(f64, f64, f64, f64)> = model
        .openings_in_wall(id)
        .filter_map(|o| {
            let t = model.opening_type(o.opening_type)?;
            // The rough opening: the frame of the door or window and the
            // gap round it.
            let g = f.layout.gap.max(0.0);
            let (a, b) = o.span(t.width);
            let (a, b) = (a - g, b + g);
            let zb = level_z + o.sill - if o.sill > 0.01 { g } else { 0.0 };
            let top = stud_hi(a).min(stud_hi(b));
            Some((
                a,
                b,
                zb.max(base),
                (level_z + o.sill + t.height + g).min(top),
            ))
        })
        .filter(|h| h.1 > u0 && h.0 < u1 && h.3 > h.2)
        .collect();
    // Jack and king studs at each side of a hole.
    let (jacks, kings) = (
        f.layout.jacks.clamp(1, 3) as f64,
        f.layout.kings.clamp(1, 3) as f64,
    );
    let beside = (jacks + kings + 0.5) * sw;
    let in_hole = |u: f64| holes.iter().any(|h| u > h.0 - beside && u < h.1 + beside);
    let mut lay_out = f.layout;
    if let Some(b) = edits.bracing {
        lay_out.bracing = b;
    }
    // Which way the studs open: along the wall, or back (flipped).
    let open_k = if lay_out.flipped { -1.0 } else { 1.0 };
    // The regular studs, at the spacing from the start (or from the
    // project's grid, so that they stand over the studs below).
    let shift = if lay_out.on_grid && !line.curved {
        let p0 = line.point(0.0, 0.0);
        let t0 = line.tangent(0.0);
        (p0.x * t0.x + p0.y * t0.y).rem_euclid(f.spacing)
    } else {
        0.0
    };
    let mut regular = Vec::new();
    let mut u = u0 + sw / 2.0;
    while u < u1 - sw / 2.0 - 0.05 {
        regular.push(u);
        u = if regular.len() == 1 {
            ((u0 + shift) / f.spacing).floor() * f.spacing + f.spacing - shift
        } else {
            u + f.spacing
        };
        if regular.len() == 1 && u - regular[0] < sw * 1.5 {
            u += f.spacing;
        }
    }
    // The studs this wall takes away from its type's set-out.
    regular.retain(|s| edits.removed.iter().all(|r| (r - s).abs() > 0.05));
    // Where other walls butt into this one (T-junctions): the middle of
    // each, along this wall, and half its frame's width.
    let tees: Vec<(f64, f64)> = if lay_out.tees == PostKind::None {
        Vec::new()
    } else {
        tees_into(model, id, &line)
    };
    // The panels: as many as the lorry needs, as even as the studs let
    // them be, cut at a regular stud clear of the holes.
    // The wall's own joints first; then each stretch as the lorry needs.
    // The pillars standing in the wall: the frame stops at each side of
    // them (a façade framed between the structure's columns).
    let pillars = pillar_spans(model, id, &line, u0, u1);
    let in_pillar = |u: f64| pillars.iter().any(|p| u > p.0 - 1e-6 && u < p.1 + 1e-6);
    let (u0, u1) = (
        pillars
            .iter()
            .find(|p| p.0 <= u0 + 1e-6)
            .map_or(u0, |p| p.1),
        pillars
            .iter()
            .find(|p| p.1 >= u1 - 1e-6)
            .map_or(u1, |p| p.0),
    );
    if u1 - u0 < f.stud.width * 2.0 {
        return Vec::new();
    }
    let mut cuts = vec![u0];
    let mut fixed: Vec<f64> = edits
        .cuts
        .iter()
        .copied()
        .filter(|&c| c > u0 + 0.3 && c < u1 - 0.3 && !in_hole(c) && !in_pillar(c))
        .collect();
    for p in &pillars {
        if p.0 > u0 + 1e-6 && p.1 < u1 - 1e-6 {
            fixed.push(p.0);
            fixed.push(p.1);
        }
    }
    fixed.sort_by(f64::total_cmp);
    fixed.push(u1);
    for stop in fixed {
        loop {
            let from = *cuts.last().unwrap();
            let left = stop - from;
            if left <= PANEL_MAX {
                break;
            }
            let parts = (left / PANEL_MAX).ceil();
            let aim = from + left / parts;
            let cut = regular
                .iter()
                .copied()
                .filter(|&s| {
                    s > from + 0.6
                        && s <= from + PANEL_MAX
                        && stop - s > 0.6
                        && !in_hole(s)
                        && !in_pillar(s)
                })
                .min_by(|a, b| (a - aim).abs().total_cmp(&(b - aim).abs()));
            match cut {
                Some(c) => cuts.push(c),
                None => break,
            }
        }
        cuts.push(stop);
    }
    let owner = SolidOwner::Wall(id);
    let at = |u: f64, z: f64| p3(line.point(u, 0.0), z);
    let at_off = |u: f64, z: f64, o: f64| p3(line.point(u, o), z);
    let n3 = |u: f64| v3(line.normal(u));
    let mut out = Vec::new();
    let mut push = |role: Role,
                    a: (f64, P3),
                    b: (f64, P3),
                    across: P3,
                    open: P3,
                    panel: usize,
                    section: Option<FrameSection>| {
        let section = section.unwrap_or_else(|| {
            if role.of_track() {
                f.track_section().clone()
            } else {
                f.stud.clone()
            }
        });
        out.push(Member {
            owner,
            role,
            material: f.material,
            section,
            start: a.1,
            end: b.1,
            across,
            open,
            panel: Some(panel),
            along: [a.0, b.0],
        });
    };
    // A track or plate from `pa` to `pb` at `z(u)`: one piece where it
    // runs straight, broken where the top changes slope and, in a curved
    // wall, at every stud (chords).
    let pieces = |pa: f64, pb: f64, follow_top: bool, stations: &[f64]| -> Vec<(f64, f64)> {
        let mut knots = vec![pa, pb];
        if line.curved {
            knots.extend(
                stations
                    .iter()
                    .copied()
                    .filter(|&s| s > pa + 0.01 && s < pb - 0.01),
            );
        }
        if follow_top {
            // Where the slope of the top changes.
            let n = ((pb - pa) / 0.05).ceil().max(1.0) as usize;
            let step = (pb - pa) / n as f64;
            let mut last = line.top_slope(pa + step / 2.0);
            for i in 1..n {
                let s = line.top_slope(pa + step * (i as f64 + 0.5));
                if (s - last).abs() > 0.01 {
                    knots.push(pa + step * i as f64);
                    last = s;
                }
            }
        }
        knots.sort_by(|a, b| a.total_cmp(b));
        knots.dedup_by(|a, b| (*a - *b).abs() < 0.005);
        // Two knots either side of a corner of the top (sampled): the
        // corner itself, where the two slopes meet.
        if follow_top {
            let mut i = 1;
            while i + 2 < knots.len() {
                let (c, d) = (knots[i], knots[i + 1]);
                if d - c < 0.12 {
                    let (sl, sr) = (line.top_slope(c - 0.05), line.top_slope(d + 0.05));
                    if (sl - sr).abs() > 1e-3 {
                        let u = (line.top_at(d) - line.top_at(c) + sl * c - sr * d) / (sl - sr);
                        knots[i] = u.clamp(c, d);
                        knots.remove(i + 1);
                        continue;
                    }
                }
                i += 1;
            }
        }
        knots.windows(2).map(|w| (w[0], w[1])).collect()
    };
    // The stretches of `cuts` that are a pillar: no frame there.
    let skip: Vec<bool> = cuts
        .windows(2)
        .map(|c| in_pillar((c[0] + c[1]) / 2.0))
        .collect();
    let skipped = |i: usize| skip.get(i).copied().unwrap_or(false);
    for (pi, pair) in cuts.windows(2).enumerate() {
        let (pa, pb) = (pair[0], pair[1]);
        if skipped(pi) {
            continue;
        }
        // The studs of this panel: both ends (double at the ends of the
        // wall) and the regular ones in between, clear of the holes.
        // Each stud: where along the wall, bottom, top, role and which way
        // it opens (1 along the wall, -1 back).
        let mut studs: Vec<(f64, f64, f64, Role, f64)> = Vec::new();
        let full = |u: f64, k: f64| (u, stud_lo, stud_hi(u), Role::Stud, k);
        // The ends of the panel; at the ends of the wall, the post chosen.
        // Against a pillar, a panel ends as at the end of the wall.
        let first = pi == 0 || skipped(pi - 1);
        let last = pi + 2 == cuts.len() || skipped(pi + 1);
        for (end, inward, wall_end) in [(pa, 1.0, first), (pb, -1.0, last)] {
            let kind = if wall_end {
                lay_out.ends
            } else {
                PostKind::Single
            };
            for (i, k) in post_studs(kind, inward, open_k).into_iter().enumerate() {
                studs.push(full(end + inward * sw * (0.5 + i as f64), k));
            }
        }
        // The posts at the T-junctions, clear of the holes.
        let mut posts: Vec<f64> = Vec::new();
        for &(tu, half) in &tees {
            if tu < pa + sw * 2.0 || tu > pb - sw * 2.0 || in_hole(tu) {
                continue;
            }
            for (du, k) in tee_studs(lay_out.tees, half, sw, open_k) {
                let u = tu + du;
                if u > pa + sw && u < pb - sw {
                    studs.push(full(u, k));
                    posts.push(u);
                }
            }
        }
        for &s in &regular {
            let clear = posts.iter().all(|&p| (p - s).abs() > sw * 1.5);
            if s > pa + sw * 1.4 && s < pb - sw * 1.4 && !in_hole(s) && clear {
                match lay_out.studs {
                    StudMode::Single => studs.push(full(s, open_k)),
                    // Web to web: the two open away from each other.
                    StudMode::BackToBack => {
                        studs.push(full(s - sw / 2.0, -1.0));
                        studs.push(full(s + sw / 2.0, 1.0));
                    }
                }
            }
        }
        // The studs this wall adds, full height, clear of the holes.
        for &a in &edits.added {
            if a > pa + sw && a < pb - sw && !in_hole(a) {
                studs.push(full(a, open_k));
            }
        }
        let stations: Vec<f64> = studs.iter().map(|s| s.0).collect();
        // Bottom and top tracks.
        for (a, b) in pieces(pa, pb, false, &stations) {
            push(
                Role::BottomTrack,
                (a, at(a, base + tl)),
                (b, at(b, base + tl)),
                n3((a + b) / 2.0),
                UP,
                pi,
                None,
            );
        }
        let track_z = |u: f64| {
            let s = line.top_slope(u);
            line.top_at(u) - (if steel { tl } else { tw * 1.5 }) * (1.0 + s * s).sqrt()
        };
        for (a, b) in pieces(pa, pb, true, &stations) {
            push(
                Role::TopTrack,
                (a, at(a, track_z(a + 0.001))),
                (b, at(b, track_z(b - 0.001))),
                n3((a + b) / 2.0),
                mul(UP, -1.0),
                pi,
                None,
            );
        }
        // Round each hole in this panel.
        let mut header_spans: Vec<(f64, f64, f64, f64)> = Vec::new();
        for &(a, b, zb, zt) in &holes {
            let reach = (jacks + kings) * sw;
            let (a, b) = (a.max(pa + reach), b.min(pb - reach));
            if b <= a {
                continue;
            }
            let room = stud_hi(a).min(stud_hi(b)) - zt;
            let hs = header_section(&f, b - a, room.max(0.0));
            let truss = lay_out.header == HeaderKind::Truss;
            // A truss header is as deep as it can usefully be.
            let hd = if truss {
                room.max(0.0)
                    .min((b - a) / 3.0)
                    .max(hs.depth.min(room.max(0.0)))
            } else {
                hs.depth.min(room.max(0.0))
            };
            for (edge, k) in [(a, -1.0), (b, 1.0)] {
                // Opening away from the hole, their webs to it: the jack
                // studs under the header, then the kings, full height.
                for i in 0..jacks as usize {
                    let u = edge + k * sw * (0.5 + i as f64);
                    studs.push((u, stud_lo, zt.min(stud_hi(u)), Role::JackStud, k));
                }
                for j in 0..kings as usize {
                    let u = edge + k * sw * (jacks + 0.5 + j as f64);
                    studs.push((u, stud_lo, stud_hi(u), Role::KingStud, k));
                }
            }
            let (ha, hb) = (a - sw * jacks, b + sw * jacks);
            header_spans.push((ha, hb, zb, zt + hd));
            let mid = (a + b) / 2.0;
            if hd > 0.02 {
                match lay_out.header {
                    // Two members on edge, one at each face of the frame
                    // (a box), over the jack studs.
                    HeaderKind::Box => {
                        let side = (line.depth - hs.width) / 2.0;
                        for k in [-1.0, 1.0] {
                            push(
                                Role::Header,
                                (ha, at_off(ha, zt + hd / 2.0, k * side)),
                                (hb, at_off(hb, zt + hd / 2.0, k * side)),
                                UP,
                                mul(n3(mid), -k),
                                pi,
                                Some(hs.clone()),
                            );
                        }
                    }
                    // Two members web to web in the middle of the frame.
                    HeaderKind::BackToBack => {
                        for k in [-1.0, 1.0] {
                            push(
                                Role::Header,
                                (ha, at_off(ha, zt + hd / 2.0, k * hs.width / 2.0)),
                                (hb, at_off(hb, zt + hd / 2.0, k * hs.width / 2.0)),
                                UP,
                                mul(n3(mid), k),
                                pi,
                                Some(hs.clone()),
                            );
                        }
                    }
                    // A track above and below, and studs and diagonals
                    // between them.
                    HeaderKind::Truss => {
                        let lo = zt + tl;
                        let hi = zt + hd - tl;
                        for (z, up) in [(lo, 1.0), (hi, -1.0)] {
                            push(
                                Role::Header,
                                (ha, at(ha, z)),
                                (hb, at(hb, z)),
                                n3(mid),
                                mul(UP, up),
                                pi,
                                Some(f.track_section().clone()),
                            );
                        }
                        let (wa, wb) = (ha + sw / 2.0, hb - sw / 2.0);
                        let bays = ((wb - wa) / (hd - tw).max(0.1)).round().max(1.0) as usize;
                        let step = (wb - wa) / bays as f64;
                        let (z0, z1) = (zt + tw, zt + hd - tw);
                        for i in 0..=bays {
                            let u = wa + step * i as f64;
                            push(
                                Role::HeaderWeb,
                                (u, at(u, z0)),
                                (u, at(u, z1)),
                                n3(u),
                                v3(line.tangent(u)),
                                pi,
                                None,
                            );
                            if i < bays {
                                let (u0, u1) = (u, u + step);
                                let (za, zb2) = if i % 2 == 0 { (z0, z1) } else { (z1, z0) };
                                let (p0, p1) = (at(u0, za), at(u1, zb2));
                                let axis = sub(p1, p0);
                                let open = cross(n3(u0), axis);
                                let open = mul(open, 1.0 / len(open).max(1e-9));
                                push(Role::HeaderWeb, (u0, p0), (u1, p1), n3(u0), open, pi, None);
                            }
                        }
                    }
                }
            }
            let sill = zb > stud_lo + tw * 2.0;
            if sill {
                push(
                    Role::SillTrack,
                    (a, at(a, zb - tl)),
                    (b, at(b, zb - tl)),
                    n3((a + b) / 2.0),
                    UP,
                    pi,
                    None,
                );
            }
            // Short studs at the spacing over the header and under the sill.
            for &s in &regular {
                if s > a + sw && s < b - sw {
                    if zt + hd < stud_hi(s) - 0.05 {
                        studs.push((s, zt + hd, stud_hi(s), Role::Cripple, open_k));
                    }
                    if sill && zb - tw > stud_lo + 0.05 {
                        studs.push((s, stud_lo, zb - tw, Role::Cripple, open_k));
                    }
                }
            }
        }
        studs.sort_by(|x, y| x.0.total_cmp(&y.0));
        for &(s, z0, z1, role, k) in &studs {
            if z1 - z0 > 0.02 {
                push(
                    role,
                    (s, at(s, z0)),
                    (s, at(s, z1)),
                    n3(s),
                    mul(v3(line.tangent(s)), k),
                    pi,
                    None,
                );
            }
        }
        // Diagonals to the corners: from the top of the stud at each end
        // of a stretch clear of holes (the end of the panel, a jamb, a T)
        // down to the bottom track a stud or more inwards, as the walls of
        // light steel framing are braced where a pillar would stand. They
        // run whole from corner to track: the rows of blocking stop at
        // them. Each: where along the wall and how high at its two ends.
        let mut corner_braces: Vec<((f64, f64), (f64, f64))> = Vec::new();
        if lay_out.bracing == Bracing::Corners && !line.curved {
            let mut full: Vec<f64> = studs
                .iter()
                .filter(|s| (s.1 - stud_lo).abs() < 1e-6 && (s.2 - stud_hi(s.0)).abs() < 1e-6)
                .map(|s| s.0)
                .collect();
            full.sort_by(f64::total_cmp);
            full.dedup_by(|x, y| (*x - *y).abs() < sw * 1.2);
            // The stretches: the panel less its holes, broken at the Ts.
            let mut breaks: Vec<(f64, f64)> = header_spans.iter().map(|h| (h.0, h.1)).collect();
            breaks.extend(posts.iter().map(|&u| (u, u)));
            breaks.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut stretches = Vec::new();
            let mut from = pa;
            for (b0, b1) in breaks {
                if b0 > from {
                    stretches.push((from, b0.min(pb)));
                }
                from = from.max(b1);
            }
            if pb > from {
                stretches.push((from, pb));
            }
            for (c0, c1) in stretches {
                let ends: Vec<f64> = full
                    .iter()
                    .copied()
                    .filter(|&u| u >= c0 - sw && u <= c1 + sw)
                    .collect();
                let (Some(&e0), Some(&e1)) = (ends.first(), ends.last()) else {
                    continue;
                };
                let width = e1 - e0;
                if width < CORNER_BRACE_MIN {
                    continue;
                }
                let high = stud_hi(e0).min(stud_hi(e1));
                // About 55° when there is room; meeting in a V when not.
                let reach = ((high - stud_lo) * 0.7).min(width / 2.0);
                for (end, inward) in [(e0, 1.0), (e1, -1.0)] {
                    let goal = end + inward * reach;
                    let Some(&foot) = ends
                        .iter()
                        .filter(|&&u| (u - end) * inward > sw)
                        .min_by(|a, b| (*a - goal).abs().total_cmp(&(*b - goal).abs()))
                    else {
                        continue;
                    };
                    let top = stud_hi(end) - tw * 0.5;
                    corner_braces.push(((end, top), (foot, stud_lo)));
                    let (p0, p1) = (at(end, top), at(foot, stud_lo));
                    let axis = sub(p1, p0);
                    let open = cross(n3(end), axis);
                    let open = mul(open, 1.0 / len(open).max(1e-9));
                    push(
                        Role::Diagonal,
                        (end.min(foot), if end < foot { p0 } else { p1 }),
                        (end.max(foot), if end < foot { p1 } else { p0 }),
                        n3((end + foot) / 2.0),
                        open,
                        pi,
                        None,
                    );
                }
            }
        }
        // Where along the wall the corner diagonals cross the height `z`.
        let crossings = |z: f64| -> Vec<f64> {
            corner_braces
                .iter()
                .filter(|((_, za), (_, zb))| z < za.max(*zb) && z > za.min(*zb))
                .map(|((ua, za), (ub, zb))| ua + (ub - ua) * (z - za) / (zb - za))
                .collect()
        };
        // Rows of blocking between the full-height studs, evenly up the
        // wall: noggins (in line or alternately higher) and straps.
        let rows = lay_out.block_rows(f.noggins);
        let strap_t = f.stud.thickness.max(0.001) * 1000.0;
        let strap = FrameSection::plate(50.0, strap_t);
        // Off a face of the frame, `k` = 1 left, -1 right.
        let face = |k: f64, t: f64| k * (line.depth / 2.0 + t / 2.0);
        if rows > 0 || !edits.rows.is_empty() {
            let low = (0..=40)
                .map(|i| stud_hi(u0 + (u1 - u0) * i as f64 / 40.0))
                .fold(f64::INFINITY, f64::min);
            let span = low.max(stud_lo + 0.4) - stud_lo;
            let full: Vec<f64> = studs
                .iter()
                .filter(|s| (s.1 - stud_lo).abs() < 1e-6 && (s.2 - stud_hi(s.0)).abs() < 1e-6)
                .map(|s| s.0)
                .collect();
            let blocked = |s0: f64, s1: f64, z: f64| {
                header_spans
                    .iter()
                    .any(|h| s1 > h.0 && s0 < h.1 && z > h.2 - tw && z < h.3 + tw)
            };
            // The type's rows, evenly up the wall, and the wall's own.
            let mut heights: Vec<f64> = (1..=rows)
                .map(|r| stud_lo + span * r as f64 / (rows as f64 + 1.0))
                .collect();
            heights.extend(
                edits
                    .rows
                    .iter()
                    .map(|z| base + z)
                    .filter(|z| *z > stud_lo + 0.1 && *z < low - 0.1),
            );
            for zm in heights {
                if lay_out.blocking.noggins() {
                    for (i, pair) in full.windows(2).enumerate() {
                        let (s0, s1) = (pair[0] + sw / 2.0, pair[1] - sw / 2.0);
                        let staggered = lay_out.blocking == BlockKind::Staggered && i % 2 == 1;
                        let z = zm
                            + if staggered {
                                f.track_section().width * 1.5
                            } else {
                                0.0
                            };
                        if s1 - s0 < 0.05
                            || z > stud_hi(pair[0]).min(stud_hi(pair[1])) - 0.1
                            || blocked(s0, s1, z)
                        {
                            continue;
                        }
                        // Stopped at a corner diagonal that crosses it.
                        let gap = sw * 0.75;
                        let mut pieces = vec![(s0, s1)];
                        for c in crossings(z) {
                            pieces = pieces
                                .into_iter()
                                .flat_map(|(a, b)| {
                                    if c > a && c < b {
                                        vec![(a, c - gap), (c + gap, b)]
                                    } else {
                                        vec![(a, b)]
                                    }
                                })
                                .filter(|(a, b)| b - a > 0.05)
                                .collect();
                        }
                        for (n0, n1) in pieces {
                            push(
                                Role::Noggin,
                                (n0, at(n0, z)),
                                (n1, at(n1, z)),
                                n3((n0 + n1) / 2.0),
                                UP,
                                pi,
                                None,
                            );
                        }
                    }
                }
                if lay_out.blocking.straps() {
                    // Along the panel on both faces, broken at the holes.
                    let mut cuts_at: Vec<(f64, f64)> = header_spans
                        .iter()
                        .filter(|h| zm > h.2 - tw && zm < h.3 + tw)
                        .map(|h| (h.0, h.1))
                        .collect();
                    cuts_at.sort_by(|x, y| x.0.total_cmp(&y.0));
                    let mut from = pa;
                    let mut runs = Vec::new();
                    for (h0, h1) in cuts_at {
                        if h0 > from {
                            runs.push((from, h0.min(pb)));
                        }
                        from = from.max(h1);
                    }
                    if pb > from {
                        runs.push((from, pb));
                    }
                    for (r0, r1) in runs.into_iter().filter(|r| r.1 - r.0 > 0.1) {
                        for k in [-1.0, 1.0] {
                            let o = face(k, strap.thickness);
                            push(
                                Role::Strap,
                                (r0, at_off(r0, zm, o)),
                                (r1, at_off(r1, zm, o)),
                                UP,
                                mul(n3((r0 + r1) / 2.0), k),
                                pi,
                                Some(strap.clone()),
                            );
                        }
                    }
                }
            }
        }
        // A St Andrew's cross of straps over each panel clear of holes,
        // with a gusset plate at each end.
        let faces: &[f64] = match lay_out.bracing {
            Bracing::None | Bracing::Lattice | Bracing::Corners => &[],
            Bracing::OneFace => &[-1.0],
            Bracing::BothFaces => &[-1.0, 1.0],
        };
        // A lattice: in each bay between full-height studs clear of
        // holes, a diagonal from row to row of blocking, turning each row,
        // so the panel works as a truss (the walls of the photographs of
        // light steel framing).
        if lay_out.bracing == Bracing::Lattice && !line.curved {
            let mut full: Vec<f64> = studs
                .iter()
                .filter(|s| (s.1 - stud_lo).abs() < 1e-6 && (s.2 - stud_hi(s.0)).abs() < 1e-6)
                .map(|s| s.0)
                .collect();
            full.sort_by(f64::total_cmp);
            full.dedup_by(|x, y| (*x - *y).abs() < sw * 1.2);
            let rows = lay_out.block_rows(f.noggins);
            for (bay, w) in full.windows(2).enumerate() {
                let (s0, s1) = (w[0] + sw / 2.0, w[1] - sw / 2.0);
                if s1 - s0 < 0.15 || header_spans.iter().any(|h| h.1 > s0 && h.0 < s1) {
                    continue;
                }
                let top = stud_hi(s0).min(stud_hi(s1));
                let span = top - stud_lo;
                // As many bands as rows of blocking plus one, and never
                // steeper than about 60° nor flatter than 30°.
                let bands = ((rows as usize) + 1)
                    .max((span / ((s1 - s0) * 1.7)).ceil() as usize)
                    .min((span / ((s1 - s0) * 0.58)).floor().max(1.0) as usize)
                    .max(1);
                for j in 0..bands {
                    let z0 = stud_lo + span * j as f64 / bands as f64;
                    let z1 = stud_lo + span * (j + 1) as f64 / bands as f64;
                    let (ua, ub) = if (bay + j) % 2 == 0 {
                        (s0, s1)
                    } else {
                        (s1, s0)
                    };
                    let (p0, p1) = (at(ua, z0), at(ub, z1));
                    let axis = sub(p1, p0);
                    let open = cross(n3(ua), axis);
                    let open = mul(open, 1.0 / len(open).max(1e-9));
                    push(
                        Role::Diagonal,
                        (ua.min(ub), p0),
                        (ua.max(ub), p1),
                        n3(ua),
                        open,
                        pi,
                        None,
                    );
                }
            }
        }
        let clear = !header_spans.iter().any(|h| h.1 > pa && h.0 < pb) && !line.curved;
        if clear && pb - pa > 0.6 {
            let brace = FrameSection::plate(60.0, strap_t);
            let gusset = FrameSection::plate(200.0, strap_t);
            let (ua, ub) = (pa + sw / 2.0, pb - sw / 2.0);
            for &k in faces {
                let o = face(k, brace.thickness);
                for (from, to) in [
                    ((ua, stud_lo), (ub, stud_hi(ub))),
                    ((ua, stud_hi(ua)), (ub, stud_lo)),
                ] {
                    let (p0, p1) = (at_off(from.0, from.1, o), at_off(to.0, to.1, o));
                    let n = n3((ua + ub) / 2.0);
                    let axis = sub(p1, p0);
                    let across = cross(n, axis);
                    let across = mul(across, 1.0 / len(across).max(1e-9));
                    push(
                        Role::Brace,
                        (from.0, p0),
                        (to.0, p1),
                        across,
                        mul(n, k),
                        pi,
                        Some(brace.clone()),
                    );
                }
                let og = face(k, brace.thickness * 2.0 + gusset.thickness);
                for (u, inward) in [(pa, 1.0), (pb, -1.0)] {
                    for z in [stud_lo + 0.1, stud_hi(u) - 0.1] {
                        let (g0, g1) = (u, u + inward * 0.2);
                        push(
                            Role::Gusset,
                            (g0.min(g1), at_off(g0.min(g1), z, og)),
                            (g0.max(g1), at_off(g0.max(g1), z, og)),
                            UP,
                            mul(n3(u), k),
                            pi,
                            Some(gusset.clone()),
                        );
                    }
                }
            }
        }
    }
    // The second top plate of timber, over the whole wall.
    if !steel {
        let all: Vec<f64> = regular.clone();
        // The plates run on from panel to panel, broken at the pillars.
        let mut runs: Vec<(f64, f64)> = Vec::new();
        for (i, c) in cuts.windows(2).enumerate() {
            if skipped(i) {
                continue;
            }
            match runs.last_mut() {
                Some(r) if (r.1 - c[0]).abs() < 1e-9 => r.1 = c[1],
                _ => runs.push((c[0], c[1])),
            }
        }
        for (a, b) in runs
            .iter()
            .flat_map(|&(ra, rb)| pieces(ra, rb, true, &all))
            .collect::<Vec<_>>()
        {
            let z = |u: f64| {
                let s = line.top_slope(u);
                line.top_at(u) - tl * (1.0 + s * s).sqrt()
            };
            let panel = cuts
                .windows(2)
                .position(|c| (a + b) / 2.0 >= c[0] && (a + b) / 2.0 <= c[1])
                .unwrap_or(0);
            push(
                Role::TopPlate,
                (a, at(a, z(a + 0.001))),
                (b, at(b, z(b - 0.001))),
                n3((a + b) / 2.0),
                mul(UP, -1.0),
                panel,
                None,
            );
        }
    }
    // The panels cut across: every upright broken at the height, a top
    // track under and a bottom track over, except across the holes.
    for (k, h) in edits.splits.iter().enumerate() {
        let z = base + h;
        let split_panel = |p: Option<usize>| p.map(|p| p + SPLIT_PANELS * (k + 1));
        let mut broken = Vec::new();
        for m in out.drain(..) {
            let upright = (m.start[2] - m.end[2]).abs() > 0.3
                && (m.start[0] - m.end[0]).hypot(m.start[1] - m.end[1]) < 1e-6;
            let (lo, hi) = (m.start[2].min(m.end[2]), m.start[2].max(m.end[2]));
            // A noggin where the tracks go is in the way.
            if m.role == Role::Noggin && (m.start[2] - z).abs() < tw * 1.5 {
                continue;
            }
            if !upright || lo > z - tw * 1.5 || hi < z + tw * 1.5 {
                broken.push(m);
                continue;
            }
            let (bottom, top) = if m.start[2] < m.end[2] {
                (m.start, m.end)
            } else {
                (m.end, m.start)
            };
            broken.push(Member {
                start: bottom,
                end: [bottom[0], bottom[1], z - tw],
                ..m.clone()
            });
            broken.push(Member {
                start: [top[0], top[1], z + tw],
                end: top,
                panel: split_panel(m.panel),
                ..m
            });
        }
        out = broken;
        for (pi, pair) in cuts.windows(2).enumerate() {
            let (pa, pb) = (pair[0], pair[1]);
            if skipped(pi) || z > line.top_at((pa + pb) / 2.0) - tw * 2.0 {
                continue;
            }
            // The runs of the panel clear of the holes at that height.
            let mut runs = vec![(pa, pb)];
            for &(ha, hb, zb, zt) in &holes {
                if z <= zb - tw || z >= zt + tw {
                    continue;
                }
                runs = runs
                    .into_iter()
                    .flat_map(|(a, b)| {
                        let mut r = Vec::new();
                        if ha > a {
                            r.push((a, ha.min(b)));
                        }
                        if hb < b {
                            r.push((hb.max(a), b));
                        }
                        r
                    })
                    .filter(|(a, b)| b - a > 0.05)
                    .collect();
            }
            let track = f.track_section().clone();
            for (a, b) in runs {
                for (role, zz, open, panel) in [
                    (Role::TopTrack, z - tl, mul(UP, -1.0), pi),
                    (Role::BottomTrack, z + tl, UP, pi + SPLIT_PANELS * (k + 1)),
                ] {
                    out.push(Member {
                        owner,
                        role,
                        material: f.material,
                        section: track.clone(),
                        start: at(a, zz),
                        end: at(b, zz),
                        across: n3((a + b) / 2.0),
                        open,
                        panel: Some(panel),
                        along: [a, b],
                    });
                }
            }
        }
    }
    // Drawn by hand: only the pieces.
    if edits.own {
        out.clear();
    }
    // The pieces put by hand. Drawn whole by hand, they take their
    // part by where they stand: a slanting stud is a diagonal, a track at
    // the foot or the head of the wall its bottom or top track.
    let (foot, head) = edits
        .pieces
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.from.1.min(p.to.1)), hi.max(p.from.1.max(p.to.1)))
        });
    let own_role = |p: &archisim_core::LoosePiece, role: Role| -> Role {
        if !edits.own {
            return role;
        }
        let (dx, dz) = ((p.to.0 - p.from.0).abs(), (p.to.1 - p.from.1).abs());
        match p.kind {
            archisim_core::LooseKind::Stud if dx > 0.02 && dz > 0.02 => Role::Diagonal,
            archisim_core::LooseKind::Track if dz < 0.01 => {
                let z = (p.from.1 + p.to.1) / 2.0;
                if z < foot + 0.01 {
                    Role::BottomTrack
                } else if z > head - 0.01 {
                    Role::TopTrack
                } else {
                    Role::Noggin
                }
            }
            _ => role,
        }
    };
    for p in &edits.pieces {
        let (a, b) = (p.from, p.to);
        let (pa, pb) = (at(a.0, base + a.1), at(b.0, base + b.1));
        let axis = sub(pb, pa);
        if len(axis) < 0.02 {
            continue;
        }
        let mid = (a.0 + b.0) / 2.0;
        let n = n3(mid);
        let in_plane = {
            let c = cross(n, axis);
            mul(c, 1.0 / len(c).max(1e-9))
        };
        let panel = cuts
            .windows(2)
            .position(|c| mid >= c[0] && mid <= c[1])
            .unwrap_or(0);
        let (role, section, start, end, across, open) = match p.kind {
            archisim_core::LooseKind::Stud => (Role::Stud, f.stud.clone(), pa, pb, n, in_plane),
            archisim_core::LooseKind::Track => {
                (Role::Noggin, f.track_section().clone(), pa, pb, n, in_plane)
            }
            archisim_core::LooseKind::Strap | archisim_core::LooseKind::Plate => {
                let plate = if p.kind == archisim_core::LooseKind::Strap {
                    FrameSection::plate(50.0, f.stud.thickness.max(0.001) * 1000.0)
                } else {
                    FrameSection::plate(200.0, f.stud.thickness.max(0.001) * 1000.0)
                };
                let o = line.depth / 2.0 + plate.thickness / 2.0;
                let (s0, s1) = (at_off(a.0, base + a.1, o), at_off(b.0, base + b.1, o));
                let role = if p.kind == archisim_core::LooseKind::Strap {
                    Role::Strap
                } else {
                    Role::Gusset
                };
                (role, plate, s0, s1, in_plane, n)
            }
        };
        out.push(Member {
            owner,
            role: own_role(p, role),
            material: f.material,
            section,
            start,
            end,
            across,
            open,
            panel: Some(panel),
            along: [a.0, b.0],
        });
    }
    out
}

/// The panels over a cut across a wall are numbered from here (one more
/// for each cut).
const SPLIT_PANELS: usize = 100;

/// The members of a deck (a floor or a roof plane): members along `dir` at
/// the spacing, cut by the outline and the holes, a rim round every edge,
/// and (`blocking`) a row at the middle. `z` gives the middle of the frame
/// at a point.
#[allow(clippy::too_many_arguments)]
fn deck_members(
    owner: SolidOwner,
    f: &Framing,
    outline: &[Point2],
    holes: &[Vec<Point2>],
    dir: Vec2,
    z: &dyn Fn(Point2) -> f64,
    main: Role,
    rim: Role,
) -> Vec<Member> {
    let mut out = Vec::new();
    if outline.len() < 3 {
        return out;
    }
    // Set out from the same side whichever way the deck runs: the rafters
    // of the two planes of a gable stand in pairs (each pair a truss).
    let mut across_dir = dir.perp_left();
    if across_dir.x < -1e-9 || (across_dir.x.abs() <= 1e-9 && across_dir.y < 0.0) {
        across_dir = across_dir * -1.0;
    }
    let rim_w = f.track.width;
    let half = f.stud.width / 2.0;
    let mk = |role: Role, a: Point2, b: Point2, open: Vec2| {
        let section = if role.of_track() {
            f.track.clone()
        } else {
            f.stud.clone()
        };
        let (pa, pb) = (p3(a, z(a)), p3(b, z(b)));
        let axis = sub(pb, pa);
        let l = len(axis).max(1e-9);
        let ax = mul(axis, 1.0 / l);
        // The web square to the member, as near to plumb as it goes.
        let o3 = v3(open);
        let mut up = cross(o3, ax);
        if up[2] < 0.0 {
            up = mul(up, -1.0);
        }
        let ul = len(up).max(1e-9);
        Member {
            owner,
            role,
            material: f.material,
            section,
            start: pa,
            end: pb,
            across: mul(up, 1.0 / ul),
            open: o3,
            panel: None,
            along: [0.0; 2],
        }
    };
    let mut rings: Vec<&[Point2]> = vec![outline];
    rings.extend(holes.iter().map(|h| h.as_slice()));
    // The main members: lines along `dir` across the outline.
    let all: Vec<Point2> = rings.iter().flat_map(|r| r.iter().copied()).collect();
    let (lo, hi) = all
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            let t = p.dot(across_dir);
            (lo.min(t), hi.max(t))
        });
    let origin = Point2::new(0.0, 0.0);
    let mut lines: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut stations: Vec<f64> = Vec::new();
    let mut t = lo + rim_w + half;
    while t < hi - rim_w - half + 1e-9 {
        stations.push(t);
        t += f.spacing;
    }
    if stations
        .last()
        .is_none_or(|&l| hi - rim_w - half - l > f.spacing * 0.3)
    {
        stations.push(hi - rim_w - half);
    }
    // Prefabricated cassettes no wider than CASSETTE_MAX: at each seam
    // the member is doubled, one for each cassette.
    let mut band_of: Vec<usize> = Vec::new();
    let mut seams: Vec<f64> = Vec::new();
    {
        let mut start = stations.first().copied().unwrap_or(0.0) - half - rim_w;
        let mut more = Vec::new();
        let mut prev: Option<f64> = None;
        for &t in &stations {
            if let Some(p) = prev {
                if t + half - start > CASSETTE_MAX && p - start > 0.3 {
                    // The seam just after the last member that fits, and
                    // the next cassette's first member beside it.
                    let c = p + half;
                    seams.push(c);
                    if t - (c + half) > 3.0 * half {
                        more.push((c + half, seams.len()));
                    }
                    start = c;
                }
            }
            band_of.push(seams.len());
            prev = Some(t);
        }
        for (t, b) in more {
            let i = stations.partition_point(|&x| x < t);
            stations.insert(i, t);
            band_of.insert(i, b);
        }
    }
    let band_at = |t: f64| seams.iter().filter(|&&c| t > c).count();
    for (ti, &t) in stations.iter().enumerate() {
        let band = band_of[ti];
        let base = origin + across_dir * t;
        // Where the line crosses the rings.
        let mut cuts: Vec<f64> = Vec::new();
        for ring in &rings {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let (ta, tb) = (a.dot(across_dir) - t, b.dot(across_dir) - t);
                if (ta > 0.0) != (tb > 0.0) {
                    let k = ta / (ta - tb);
                    let p = a + (b - a) * k;
                    cuts.push((p - base).dot(dir));
                }
            }
        }
        cuts.sort_by(|a, b| a.total_cmp(b));
        let mut segs = Vec::new();
        for pair in cuts.chunks(2) {
            if let [s0, s1] = *pair {
                // Between the rims, square to the line where the edge is
                // not: a little short of them.
                let (s0, s1) = (s0 + rim_w * 1.05, s1 - rim_w * 1.05);
                if s1 - s0 > 0.1 {
                    let mut m = mk(main, base + dir * s0, base + dir * s1, dir.perp_left());
                    m.panel = Some(band);
                    out.push(m);
                    segs.push((s0, s1));
                }
            }
        }
        lines.push(segs);
    }
    // The rims, set in by half their width.
    let ccw = archisim_core::signed_area(outline) > 0.0;
    for (ri, ring) in rings.iter().enumerate() {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let Some(u) = (b - a).normalized() else {
                continue;
            };
            // Inward: left of a counter-clockwise outline; holes go the
            // other way round for the same rule, so look outward of them.
            let mut inward = u.perp_left();
            if !ccw {
                inward = -inward;
            }
            if ri > 0 {
                let hole_ccw = archisim_core::signed_area(ring) > 0.0;
                if hole_ccw == ccw {
                    inward = -inward;
                }
            }
            let off = inward * (rim_w / 2.0);
            let (a, b) = (a + off, b + off);
            // Cut at the seams of the cassettes.
            let (ta, tb) = (a.dot(across_dir), b.dot(across_dir));
            let mut ks = vec![0.0, 1.0];
            for &c in &seams {
                if (ta - c) * (tb - c) < 0.0 {
                    ks.push((c - ta) / (tb - ta));
                }
            }
            ks.sort_by(|x, y| x.total_cmp(y));
            for w in ks.windows(2) {
                let (p, q) = (a + (b - a) * w[0], a + (b - a) * w[1]);
                if p.distance(q) < 0.02 {
                    continue;
                }
                let mut m = mk(rim, p, q, inward);
                m.panel = Some(band_at(((p + q) * 0.5).dot(across_dir)));
                out.push(m);
            }
        }
    }
    // A row of blocking across the middle.
    if f.noggins && lines.len() > 1 {
        let (mut smin, mut smax) = (f64::INFINITY, f64::NEG_INFINITY);
        for segs in &lines {
            for &(a, b) in segs {
                smin = smin.min(a);
                smax = smax.max(b);
            }
        }
        let sm = (smin + smax) / 2.0;
        let has = |segs: &Vec<(f64, f64)>| segs.iter().any(|&(a, b)| sm > a + 0.2 && sm < b - 0.2);
        for i in 0..lines.len() - 1 {
            if has(&lines[i]) && has(&lines[i + 1]) {
                let a = origin + across_dir * (stations[i] + half) + dir * sm;
                let b = origin + across_dir * (stations[i + 1] - half) + dir * sm;
                if (b - a).length() > 0.05 && band_of[i] == band_of[i + 1] {
                    let mut m = mk(Role::Blocking, a, b, dir);
                    m.panel = Some(band_of[i]);
                    out.push(m);
                }
            }
        }
    }
    out
}

/// The members of a framed floor: joists square to its longest side.
pub fn slab_members(model: &Model, id: archisim_core::SlabId) -> Vec<Member> {
    let Some(s) = model.slab(id) else {
        return Vec::new();
    };
    let Some(f) = model.type_framing(s.slab_type.0) else {
        return Vec::new();
    };
    let Some(t) = model.slab_type(s.slab_type) else {
        return Vec::new();
    };
    let Some((mid, _)) = frame_band(&t.layers) else {
        return Vec::new();
    };
    let n = s.outline.len();
    let longest = (0..n)
        .map(|i| s.outline[(i + 1) % n] - s.outline[i])
        .max_by(|a, b| a.length().total_cmp(&b.length()));
    let Some(dir) = longest.and_then(|e| e.normalized()).map(|e| e.perp_left()) else {
        return Vec::new();
    };
    let top = model.level(s.level).map_or(0.0, |l| l.elevation) + s.top_offset;
    let slope = s.slope;
    let z = move |p: Point2| match slope {
        Some(sl) => top + sl.rise_at(p) - sl.vertical(mid),
        None => top - mid,
    };
    let deck = deck_members(
        SolidOwner::Slab(id),
        f,
        &s.outline,
        &s.holes,
        dir,
        &z,
        Role::Joist,
        Role::Rim,
    );
    match f.layout.joists {
        JoistKind::Plain => deck,
        JoistKind::Box => deck
            .into_iter()
            .flat_map(|j| {
                if j.role != Role::Joist {
                    return vec![j];
                }
                // Two closed lip to lip, each with its web outside.
                let w = j.section.width / 2.0;
                let mut a = j.clone();
                let mut b = j;
                for (m, k) in [(&mut a, -1.0), (&mut b, 1.0)] {
                    let shift = mul(m.open, k * w);
                    m.start = add(m.start, shift);
                    m.end = add(m.end, shift);
                    m.open = mul(m.open, -k);
                }
                vec![a, b]
            })
            .collect(),
        JoistKind::Truss => deck
            .into_iter()
            .flat_map(|j| {
                // The rims too: the edge of the floor is a truss as deep
                // as the joists, the band of V webs of the photographs.
                if j.role == Role::Joist {
                    floor_truss(&j, &f.track, j.section.depth)
                } else if j.role == Role::Rim {
                    floor_truss(&j, &f.track, j.section.depth)
                        .into_iter()
                        .map(|mut x| {
                            x.role = match x.role {
                                Role::Chord => Role::Rim,
                                Role::Web => Role::RimWeb,
                                r => r,
                            };
                            x
                        })
                        .collect()
                } else {
                    vec![j]
                }
            })
            .collect(),
    }
}

/// The joist `j` as a floor truss `depth` deep (its section for the
/// webs): a flat chord at its top and bottom
/// (of `chord`, opening inwards) and diagonals between them as long as its
/// depth, with a post at each bearing.
fn floor_truss(j: &Member, chord: &FrameSection, depth: f64) -> Vec<Member> {
    let d = depth;
    let (up, side) = (j.across, j.open);
    let axis = sub(j.end, j.start);
    let length = len(axis);
    if length < 0.3 || d < 0.1 {
        return vec![j.clone()];
    }
    let flat = chord.width;
    let mut out = Vec::new();
    for k in [1.0, -1.0] {
        let shift = mul(up, k * (d / 2.0 - flat / 2.0));
        out.push(Member {
            role: Role::Chord,
            section: chord.clone(),
            start: add(j.start, shift),
            end: add(j.end, shift),
            across: side,
            open: mul(up, -k),
            ..j.clone()
        });
    }
    let inner = d / 2.0 - flat;
    let bays = ((length / (d * 1.2).clamp(0.3, 0.8)).round() as usize).max(2);
    let at = |x: f64, k: f64| add(add(j.start, mul(axis, x)), mul(up, k * inner));
    let along = |x: f64| j.along[0] + (j.along[1] - j.along[0]) * x;
    let mut web = |x0: f64, k0: f64, x1: f64, k1: f64| {
        let (p0, p1) = (at(x0, k0), at(x1, k1));
        let a = sub(p1, p0);
        let normal = cross(side, a);
        let normal = mul(normal, 1.0 / len(normal).max(1e-9));
        // Its web across the joist, as the chords': it stands in the
        // truss's plane by its flanges only, between the chords (its
        // depth in the plane would put its corners out of the floor).
        out.push(Member {
            role: Role::Web,
            section: j.section.clone(),
            start: p0,
            end: p1,
            across: side,
            open: normal,
            along: [along(x0), along(x1)],
            ..j.clone()
        });
    };
    let end = (j.section.width / length).min(0.2);
    web(end, -1.0, end, 1.0);
    web(1.0 - end, -1.0, 1.0 - end, 1.0);
    for i in 0..bays {
        let (x0, x1) = (i as f64 / bays as f64, (i + 1) as f64 / bays as f64);
        let (x0, x1) = (x0.max(end), x1.min(1.0 - end));
        if i % 2 == 0 {
            web(x0, -1.0, x1, 1.0);
        } else {
            web(x0, 1.0, x1, -1.0);
        }
    }
    out
}

/// The members of a framed roof: rafters down each plane.
pub fn roof_members(model: &Model, id: archisim_core::RoofId) -> Vec<Member> {
    let Some(r) = model.roof(id) else {
        return Vec::new();
    };
    let Some(f) = model.type_framing(r.roof_type.0) else {
        return Vec::new();
    };
    let Some(t) = model.slab_type(r.roof_type) else {
        return Vec::new();
    };
    let Some((mid, _)) = frame_band(&t.layers) else {
        return Vec::new();
    };
    let base = model.level(r.level).map_or(0.0, |l| l.elevation);
    let mut out = Vec::new();
    let planes = r.planes();
    for (pi, plane) in planes.iter().enumerate() {
        let Some(dir) = plane.slope.direction() else {
            continue;
        };
        let sl = plane.slope;
        let z = |p: Point2| base + r.base_offset + sl.rise_at(p) - sl.vertical(mid);
        for mut m in deck_members(
            SolidOwner::Roof(id),
            f,
            &plane.outline,
            &[],
            dir,
            &z,
            Role::Rafter,
            Role::RoofRim,
        ) {
            // Each plane's cassettes on their own.
            m.panel = m.panel.map(|b| pi * ROOF_PLANE_PANELS + b);
            out.push(m);
        }
    }
    // A gable roof (its planes all run one way, down either side): a tie
    // at the foot of each pair of rafters, across the footprint, so that
    // each pair with its tie is a truss.
    let dirs: Vec<Vec2> = planes.iter().filter_map(|p| p.slope.direction()).collect();
    if let Some(&d0) = dirs.first() {
        if dirs.len() >= 2 && dirs.iter().all(|d| d.dot(d0).abs() > 0.999) {
            let sl = planes[0].slope;
            let across = d0.perp_left();
            let rafter_bottom = mid + f.stud.depth / 2.0;
            let z = base + r.base_offset - sl.vertical(rafter_bottom) - f.stud.depth / 2.0;
            let rafters: Vec<f64> = out
                .iter()
                .filter(|m| {
                    m.role == Role::Rafter && m.panel.is_some_and(|p| p < ROOF_PLANE_PANELS)
                })
                .map(|m| Point2::new(m.start[0], m.start[1]).dot(across))
                .collect();
            for t in rafters {
                let base_pt = across * t;
                let mut cuts: Vec<f64> = Vec::new();
                let n = r.outline.len();
                for i in 0..n {
                    let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
                    let (ta, tb) = (a.dot(across) - t, b.dot(across) - t);
                    if (ta > 0.0) != (tb > 0.0) {
                        let k = ta / (ta - tb);
                        cuts.push((a + (b - a) * k - base_pt).dot(d0));
                    }
                }
                cuts.sort_by(|a, b| a.total_cmp(b));
                if let (Some(&s0), Some(&s1)) = (cuts.first(), cuts.last()) {
                    if s1 - s0 > 0.5 {
                        let (a, b) = (base_pt + d0 * s0, base_pt + d0 * s1);
                        out.push(Member {
                            owner: SolidOwner::Roof(id),
                            role: Role::Tie,
                            material: f.material,
                            section: f.stud.clone(),
                            start: p3(a, z),
                            end: p3(b, z),
                            across: UP,
                            open: v3(across),
                            panel: None,
                            along: [0.0; 2],
                        });
                    }
                }
            }
        }
    }
    // Inside each pair of rafters with its tie, the truss's webs.
    let kind = f.layout.truss;
    if kind != TrussKind::Tie {
        let sloped: Vec<_> = planes
            .iter()
            .filter(|p| p.slope.direction().is_some())
            .collect();
        let bottom = |p: Point2| {
            sloped
                .iter()
                .map(|pl| {
                    base + r.base_offset + pl.slope.rise_at(p)
                        - pl.slope.vertical(mid)
                        - pl.slope.vertical(f.stud.depth / 2.0)
                })
                .fold(f64::INFINITY, f64::min)
        };
        let ties: Vec<Member> = out
            .iter()
            .filter(|m| m.role == Role::Tie)
            .cloned()
            .collect();
        for t in &ties {
            out.extend(truss_webs(t, kind, &bottom));
        }
    }
    out
}

/// The posts and diagonals of a truss over the tie `t`, up to the
/// underside of the rafters (`bottom`, its height over a point), as
/// `kind` says; the attic truss also its collar.
fn truss_webs(t: &Member, kind: TrussKind, bottom: &dyn Fn(Point2) -> f64) -> Vec<Member> {
    let (a, b) = (
        Point2::new(t.start[0], t.start[1]),
        Point2::new(t.end[0], t.end[1]),
    );
    let span = (b - a).length();
    let top = t.start[2] + t.section.depth / 2.0;
    let pt = |x: f64| a + (b - a) * x;
    let h = |x: f64| bottom(pt(x)) - top;
    let xm = (0..=200)
        .map(|i| i as f64 / 200.0)
        .max_by(|p, q| h(*p).total_cmp(&h(*q)))
        .unwrap_or(0.5);
    if span < 1.0 || h(xm) < 0.3 {
        return Vec::new();
    }
    let side = t.open;
    let mut out = Vec::new();
    let mut piece = |p0: P3, p1: P3, role: Role| {
        let axis = sub(p1, p0);
        if len(axis) < 0.15 {
            return;
        }
        let across = cross(side, axis);
        out.push(Member {
            role,
            start: p0,
            end: p1,
            across: mul(across, 1.0 / len(across).max(1e-9)),
            open: side,
            ..t.clone()
        });
    };
    let mut web = |xb: f64, xt: f64| {
        if h(xt) > 0.08 && h(xb) > 0.0 {
            piece(p3(pt(xb), top), p3(pt(xt), bottom(pt(xt))), Role::Web);
        }
    };
    // Nodes up each half from its bearing to the ridge, no more than
    // 1,2 m apart.
    let halves = |web: &mut dyn FnMut(f64, f64), rising: bool| {
        for (from, to) in [(0.0, xm), (1.0, xm)] {
            let n = ((to - from).abs() * span / 1.2).ceil().max(2.0) as usize;
            let x = |i: usize| from + (to - from) * i as f64 / n as f64;
            for i in 1..n {
                web(x(i), x(i));
                if rising {
                    web(x(i), x(i + 1));
                } else {
                    web(x(i + 1), x(i));
                }
            }
        }
        web(xm, xm);
    };
    match kind {
        TrussKind::Tie => {}
        TrussKind::KingPost => web(xm, xm),
        TrussKind::Howe => halves(&mut web, true),
        TrussKind::Pratt => halves(&mut web, false),
        TrussKind::Fink => {
            let (bl, br) = (xm * 2.0 / 3.0, xm + (1.0 - xm) / 3.0);
            web(bl, xm / 2.0);
            web(bl, xm);
            web(br, xm);
            web(br, (1.0 + xm) / 2.0);
        }
        TrussKind::Warren => {
            let m = ((span / 1.2).ceil() as usize).max(4).next_multiple_of(2);
            for i in 0..m {
                let (x0, x1) = (i as f64 / m as f64, (i + 1) as f64 / m as f64);
                if i % 2 == 0 {
                    web(x0, x1);
                } else {
                    web(x1, x0);
                }
            }
        }
        TrussKind::Attic => {
            let (ql, qr) = (xm / 2.0, (1.0 + xm) / 2.0);
            web(ql, ql);
            web(qr, qr);
            // The collar: the room's ceiling, 2,5 m up at most.
            let zc = h(ql).max(h(qr)).max((h(xm) * 0.8).min(2.5));
            if zc < h(xm) - 0.2 {
                let cross_at = |from: f64, to: f64| {
                    (0..=100)
                        .map(|i| from + (to - from) * i as f64 / 100.0)
                        .find(|x| h(*x) >= zc)
                        .unwrap_or(to)
                };
                let (xl, xr) = (cross_at(0.0, xm), cross_at(1.0, xm));
                piece(p3(pt(xl), top + zc), p3(pt(xr), top + zc), Role::Collar);
            }
        }
    }
    out
}

/// Cassettes of a roof are numbered plane by plane: plane `i`'s start at
/// `i · ROOF_PLANE_PANELS`.
const ROOF_PLANE_PANELS: usize = 1000;

/// Every member of the project, walls first.
pub fn all_members(model: &Model) -> Vec<Member> {
    let framed_stairs = model
        .stairs()
        .any(|s| s.design.structure == archisim_core::StairStructure::LightFrame);
    if model.framings().next().is_none() && !framed_stairs {
        return Vec::new();
    }
    let mut out = Vec::new();
    for w in model.walls() {
        out.extend(wall_members(model, w.id));
    }
    for s in model.slabs() {
        out.extend(slab_members(model, s.id));
    }
    for r in model.roofs() {
        out.extend(roof_members(model, r.id));
    }
    for c in model.columns() {
        out.extend(column_members(model, c.id));
    }
    for b in model.beams() {
        out.extend(beam_members(model, b.id));
    }
    if framed_stairs {
        for st in model.stairs() {
            out.extend(stair_members(model, st.id));
        }
    }
    out
}

/// The spacing of the tracks across a landing of a steel frame stair, m.
pub const LANDING_TRACKS: f64 = 0.40;

/// The frame of a steel frame stair (`StairStructure::LightFrame`): a C
/// stringer under each side, its back on the edge and opening inwards,
/// in one piece per straight stretch (a flight, a landing's side); a
/// track under the middle of each tread from stringer to stringer, web
/// up; and tracks across each landing every [`LANDING_TRACKS`]. The C is
/// the stud of a steel framing as deep as the stair's stringers.
pub fn stair_members(model: &Model, id: archisim_core::StairId) -> Vec<Member> {
    use archisim_core::StairStructure;
    let Some(st) = model.stair(id) else {
        return Vec::new();
    };
    let d = st.design;
    if d.structure != StairStructure::LightFrame {
        return Vec::new();
    }
    let z0 = model.level(st.level).map_or(0.0, |l| l.elevation);
    let l = st.layout();
    let f = Framing::for_depth(FrameMaterial::Steel, d.stringer[1].clamp(0.09, 0.30));
    let stud = f.stud.clone();
    let track = f.track_section().clone();
    let owner = SolidOwner::Stair(id);
    let member = |role, section: &FrameSection, start: P3, end: P3, across: P3, open: P3| Member {
        owner,
        role,
        material: FrameMaterial::Steel,
        section: section.clone(),
        start,
        end,
        across,
        open,
        panel: None,
        along: [0.0, 0.0],
    };
    let mut out = Vec::new();
    // The stringers: the line of the nosings of each side, under the
    // treads, cut where it turns or changes slope.
    for left in [true, false] {
        let pts: Vec<P3> = l
            .side(left)
            .iter()
            .map(|s| p3(s.p, z0 + s.z - d.tread - stud.depth / 2.0))
            .collect();
        let mut runs: Vec<(P3, P3)> = Vec::new();
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if len(sub(b, a)) < 1e-6 {
                continue;
            }
            match runs.last_mut() {
                Some((s, e))
                    if {
                        let (u, v) = (sub(*e, *s), sub(b, a));
                        len(cross(u, v)) < 1e-6 * len(u) * len(v) && dot(u, v) > 0.0
                    } =>
                {
                    *e = b
                }
                _ => runs.push((a, b)),
            }
        }
        for (a, b) in runs {
            let t = sub(b, a);
            let h = [t[0], t[1], 0.0];
            let hl = len(h);
            if hl < 1e-6 {
                continue;
            }
            let h = mul(h, 1.0 / hl);
            // Inwards: to the right walking up on the left side.
            let open = if left {
                [h[1], -h[0], 0.0]
            } else {
                [-h[1], h[0], 0.0]
            };
            let axis = mul(t, 1.0 / len(t));
            let mut across = cross(open, axis);
            if across[2] < 0.0 {
                across = mul(across, -1.0);
            }
            let shift = mul(open, stud.width / 2.0);
            out.push(member(
                Role::Stringer,
                &stud,
                add(a, shift),
                add(b, shift),
                across,
                open,
            ));
        }
    }
    // A track under each tread, between the stringers.
    let inset = stud.width;
    let across_track = |out: &mut Vec<Member>, a: Point2, b: Point2, z: f64, going: Vec2| {
        let Some(u) = (b - a).normalized() else {
            return;
        };
        if a.distance(b) <= 2.0 * inset + 0.05 {
            return;
        }
        let (a, b) = (a + u * inset, b - u * inset);
        let zc = z - track.width / 2.0;
        out.push(member(
            Role::Tread,
            &track,
            p3(a, zc),
            p3(b, zc),
            v3(going),
            [0.0, 0.0, -1.0],
        ));
    };
    for s in &l.steps {
        let lp = (s.front[0] + s.back[0]) * 0.5;
        let rp = (s.front[1] + s.back[1]) * 0.5;
        let going = ((s.back[0] + s.back[1]) * 0.5 - (s.front[0] + s.front[1]) * 0.5)
            .normalized()
            .unwrap_or(Vec2::new(1.0, 0.0));
        across_track(&mut out, lp, rp, z0 + s.top - d.tread, going);
    }
    // Across the landings, from its left side to its right.
    for landing in &l.landings {
        let (Some(l0), Some(l1), Some(r0), Some(r1)) = (
            landing.left.first(),
            landing.left.last(),
            landing.right.first(),
            landing.right.last(),
        ) else {
            continue;
        };
        let along = l0.distance(*l1).max(r0.distance(*r1));
        let n = (along / LANDING_TRACKS).ceil().max(1.0) as usize;
        let going = ((*l1 + *r1) * 0.5 - (*l0 + *r0) * 0.5)
            .normalized()
            .unwrap_or(Vec2::new(1.0, 0.0));
        for i in 0..=n {
            let k = i as f64 / n as f64;
            let a = *l0 + (*l1 - *l0) * k;
            let b = *r0 + (*r1 - *r0) * k;
            across_track(&mut out, a, b, z0 + landing.top - d.tread, going);
        }
    }
    out
}

/// The studs of a framed column: one, two back to back, a box of two
/// closed lip to lip, or three, as its framing's `ends` says, standing from
/// its base to its top with their depth along the section's `x`.
pub fn column_members(model: &Model, id: archisim_core::ColumnId) -> Vec<Member> {
    let Some(c) = model.column(id) else {
        return Vec::new();
    };
    let Some(f) = model.type_framing(c.member_type.0) else {
        return Vec::new();
    };
    let base = model.level(c.level).map_or(0.0, |l| l.elevation) + c.base_offset;
    let (ex, ey) = (
        [c.rotation.cos(), c.rotation.sin(), 0.0],
        [-c.rotation.sin(), c.rotation.cos(), 0.0],
    );
    let w = f.stud.width;
    let studs: Vec<(f64, f64)> = match f.layout.ends {
        PostKind::None | PostKind::Single => vec![(0.0, 1.0)],
        PostKind::Double => vec![(-w / 2.0, -1.0), (w / 2.0, 1.0)],
        PostKind::Box => vec![(-w / 2.0, 1.0), (w / 2.0, -1.0)],
        PostKind::Triple => vec![(-w, -1.0), (0.0, 1.0), (w, 1.0)],
    };
    studs
        .into_iter()
        .map(|(o, k)| {
            let at = add(p3(c.position, base), mul(ey, o));
            Member {
                owner: SolidOwner::Column(id),
                role: Role::Post,
                material: f.material,
                section: f.stud.clone(),
                start: at,
                end: add(at, [0.0, 0.0, c.height]),
                across: ex,
                open: mul(ey, k),
                panel: None,
                along: [0.0; 2],
            }
        })
        .collect()
}

/// A framed beam: one member, two closed lip to lip, or a lattice as deep
/// as its section (its framing's `joists`), hanging from its top; with
/// `knees`, a knee brace under each end that meets a framed column.
pub fn beam_members(model: &Model, id: archisim_core::BeamId) -> Vec<Member> {
    let Some(b) = model.beam(id) else {
        return Vec::new();
    };
    let Some(f) = model.type_framing(b.member_type.0) else {
        return Vec::new();
    };
    let Some(dir) = (b.end - b.start).normalized() else {
        return Vec::new();
    };
    let top = model.level(b.level).map_or(0.0, |l| l.elevation) + b.top_offset;
    let side = v3(dir.perp_left());
    let depth = model
        .member_type(b.member_type)
        .map_or(f.stud.depth, |t| t.profile.size().1)
        .max(f.stud.depth);
    let d = if f.layout.joists == JoistKind::Truss {
        depth
    } else {
        f.stud.depth
    };
    let axis_z = top - d / 2.0;
    let one = Member {
        owner: SolidOwner::Beam(id),
        role: Role::BeamMember,
        material: f.material,
        section: f.stud.clone(),
        start: p3(b.start, axis_z),
        end: p3(b.end, axis_z),
        across: UP,
        open: side,
        panel: None,
        along: [0.0, b.length()],
    };
    let mut out = match f.layout.joists {
        JoistKind::Plain => vec![one.clone()],
        JoistKind::Box => {
            let w = f.stud.width / 2.0;
            [-1.0, 1.0]
                .into_iter()
                .map(|k| {
                    let shift = mul(side, k * w);
                    Member {
                        start: add(one.start, shift),
                        end: add(one.end, shift),
                        open: mul(side, -k),
                        ..one.clone()
                    }
                })
                .collect()
        }
        JoistKind::Truss => floor_truss(&one, &f.track, d)
            .into_iter()
            .map(|mut m| {
                if m.role == Role::Chord {
                    m.role = Role::BeamMember;
                }
                m
            })
            .collect(),
    };
    if f.layout.knees {
        let bottom = top - d;
        for (end, inward) in [(b.start, dir), (b.end, dir * -1.0)] {
            let Some(c) = model.columns().find(|c| {
                c.level == b.level
                    && c.position.distance(end) < 0.3
                    && model.type_framing(c.member_type.0).is_some()
            }) else {
                continue;
            };
            let col_base = model.level(c.level).map_or(0.0, |l| l.elevation) + c.base_offset;
            let reach = 0.6_f64.min((bottom - col_base) * 0.4).min(b.length() * 0.3);
            if reach < 0.2 {
                continue;
            }
            let p0 = p3(c.position + inward * (f.stud.depth / 2.0), bottom - reach);
            let p1 = p3(c.position + inward * (f.stud.depth / 2.0 + reach), bottom);
            let a = sub(p1, p0);
            let across = cross(side, a);
            out.push(Member {
                role: Role::Knee,
                start: p0,
                end: p1,
                across: mul(across, 1.0 / len(across).max(1e-9)),
                open: side,
                along: [0.0; 2],
                ..one.clone()
            });
        }
    }
    out
}

/// Whether an element is drawn by its frame when the frames are shown.
pub fn is_framed(model: &Model, owner: SolidOwner) -> bool {
    match owner {
        SolidOwner::Wall(id) | SolidOwner::Facade(id) => model
            .wall(id)
            .is_some_and(|w| model.type_framing(w.wall_type.0).is_some()),
        SolidOwner::Slab(id) => model
            .slab(id)
            .is_some_and(|s| model.type_framing(s.slab_type.0).is_some()),
        SolidOwner::Roof(id) | SolidOwner::Dormer(id, _) => model
            .roof(id)
            .is_some_and(|r| model.type_framing(r.roof_type.0).is_some()),
        SolidOwner::Column(id) => model
            .column(id)
            .is_some_and(|c| model.type_framing(c.member_type.0).is_some()),
        SolidOwner::Beam(id) => model
            .beam(id)
            .is_some_and(|b| model.type_framing(b.member_type.0).is_some()),
        _ => false,
    }
}

/// The solid of one member: a C or U of thin plates in steel, a rectangle
/// in timber.
pub fn member_triangles(m: &Member) -> Vec<[P3; 3]> {
    let axis = sub(m.end, m.start);
    let s = &m.section;
    let (d, w) = (s.depth / 2.0, s.width / 2.0);
    let rects: Vec<(f64, f64, f64, f64)> = if s.is_flat() {
        vec![(-d, d, -w, w)]
    } else if s.is_steel() {
        let t = s.thickness.max(0.0005);
        let mut r = vec![(-d, d, -w, -w + t), (-d, -d + t, -w, w), (d - t, d, -w, w)];
        if s.lip > 0.0 {
            r.push((-d + t, -d + s.lip, w - t, w));
            r.push((d - s.lip, d - t, w - t, w));
        }
        r
    } else {
        vec![(-d, d, -w, w)]
    };
    let mut out = Vec::new();
    for (d0, d1, w0, w1) in rects {
        let o = add(add(m.start, mul(m.across, d0)), mul(m.open, w0));
        cuboid(
            &mut out,
            o,
            mul(m.across, d1 - d0),
            mul(m.open, w1 - w0),
            axis,
        );
    }
    out
}

/// The twelve triangles of the box `o + a·ex + b·ey + c·ez`, facing out.
pub(crate) fn cuboid(out: &mut Vec<[P3; 3]>, o: P3, ex: P3, ey: P3, ez: P3) {
    let (ex, ey) = if dot(cross(ex, ey), ez) < 0.0 {
        (ey, ex)
    } else {
        (ex, ey)
    };
    let c = |i: u8| {
        let mut p = o;
        if i & 1 != 0 {
            p = add(p, ex);
        }
        if i & 2 != 0 {
            p = add(p, ey);
        }
        if i & 4 != 0 {
            p = add(p, ez);
        }
        p
    };
    // Each face as a quad, counter-clockwise from outside.
    for q in [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ] {
        out.push([c(q[0]), c(q[1]), c(q[2])]);
        out.push([c(q[0]), c(q[2]), c(q[3])]);
    }
}

/// The solids of the frames of the project: one per element and material.
pub fn frame_solids(model: &Model) -> Vec<Solid> {
    let mut by: std::collections::BTreeMap<(SolidOwner, archisim_core::MaterialId), Vec<[P3; 3]>> =
        Default::default();
    for m in all_members(model) {
        // A stair draws its own frame with its treads.
        if matches!(m.owner, SolidOwner::Stair(_)) {
            continue;
        }
        let Some(mat) = model
            .frame_member_material(m.material)
            .or_else(|| model.materials().next().map(|x| x.id))
        else {
            continue;
        };
        by.entry((m.owner, mat))
            .or_default()
            .extend(member_triangles(&m));
    }
    by.into_iter()
        .map(|((owner, material), triangles)| Solid {
            owner,
            material,
            triangles,
        })
        .collect()
}

/// A line of the cut list: so many pieces of one section and length.
#[derive(Debug, Clone, PartialEq)]
pub struct CutLine {
    pub material: FrameMaterial,
    pub section: String,
    pub role: Role,
    /// Millimetres.
    pub length_mm: i64,
    pub count: usize,
    pub kg_per_m: f64,
    pub area: f64,
}

impl CutLine {
    pub fn metres(&self) -> f64 {
        self.length_mm as f64 / 1000.0 * self.count as f64
    }
    pub fn kg(&self) -> f64 {
        self.metres() * self.kg_per_m
    }
    pub fn m3(&self) -> f64 {
        if self.material == FrameMaterial::Timber {
            self.metres() * self.area
        } else {
            0.0
        }
    }
}

/// The total of one section.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionTotal {
    pub material: FrameMaterial,
    pub section: String,
    pub pieces: usize,
    pub metres: f64,
    pub kg: f64,
    pub m3: f64,
    /// Bars of the commercial length ([`BAR_STEEL`], [`BAR_TIMBER`]) to buy.
    pub bars: usize,
}

/// The commercial length of a steel profile, m.
pub const BAR_STEEL: f64 = 6.0;
/// The commercial length of a timber piece, m.
pub const BAR_TIMBER: f64 = 5.4;
/// What is lost cutting boards.
pub const BOARD_WASTE: f64 = 0.10;

/// The boards of one kind.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardTotal {
    pub name: String,
    pub area: f64,
    pub boards: usize,
    pub board: (f64, f64),
}

/// The breakdown of the frames of the project.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CutList {
    pub lines: Vec<CutLine>,
    pub totals: Vec<SectionTotal>,
    pub boards: Vec<BoardTotal>,
    /// Screws (steel) and nails (timber), estimated.
    pub screws: usize,
    pub nails: usize,
    /// Hold-downs and anchors of the walls to what carries them.
    pub anchors: usize,
}

/// The members of the light frame of each modular box (M2): those of the
/// walls, floors and roofs it holds, for a cut list per box.
pub fn members_by_box(
    model: &Model,
) -> std::collections::BTreeMap<archisim_core::BoxId, Vec<Member>> {
    let mut owner_box: std::collections::HashMap<u64, archisim_core::BoxId> = Default::default();
    let levels: std::collections::BTreeSet<_> = model.boxes().map(|b| b.level).collect();
    for level in levels {
        for (b, m) in model.box_members_on(level) {
            for id in m.ids() {
                owner_box.insert(id, b);
            }
        }
    }
    let mut out: std::collections::BTreeMap<archisim_core::BoxId, Vec<Member>> = Default::default();
    if owner_box.is_empty() {
        return out;
    }
    for m in all_members(model) {
        if let Some(b) = owner_box.get(&m.owner.id()) {
            out.entry(*b).or_default().push(m);
        }
    }
    out
}

/// The cut list of `members`, with the boards of the framed elements.
pub fn cut_list(model: &Model, members: &[Member]) -> CutList {
    let mut lines: std::collections::BTreeMap<(String, Role, i64), CutLine> = Default::default();
    let mut screws = 0usize;
    let mut nails = 0usize;
    for m in members {
        let mm = (m.length() * 1000.0).round() as i64;
        if mm <= 0 {
            continue;
        }
        let e = lines
            .entry((m.section.name.clone(), m.role, mm))
            .or_insert_with(|| CutLine {
                material: m.material,
                section: m.section.name.clone(),
                role: m.role,
                length_mm: mm,
                count: 0,
                kg_per_m: m.section.kg_per_m(),
                area: m.section.area(),
            });
        e.count += 1;
        match m.material {
            FrameMaterial::Steel => screws += 4,
            FrameMaterial::Timber => nails += 4,
        }
    }
    let mut lines: Vec<CutLine> = lines.into_values().collect();
    lines.sort_by(|a, b| {
        (a.section.as_str(), a.role, -a.length_mm).cmp(&(b.section.as_str(), b.role, -b.length_mm))
    });
    let mut totals: Vec<SectionTotal> = Vec::new();
    for l in &lines {
        let t = match totals.iter_mut().find(|t| t.section == l.section) {
            Some(t) => t,
            None => {
                totals.push(SectionTotal {
                    material: l.material,
                    section: l.section.clone(),
                    pieces: 0,
                    metres: 0.0,
                    kg: 0.0,
                    m3: 0.0,
                    bars: 0,
                });
                totals.last_mut().unwrap()
            }
        };
        t.pieces += l.count;
        t.metres += l.metres();
        t.kg += l.kg();
        t.m3 += l.m3();
    }
    // Bars to buy: the pieces packed into commercial lengths, longest first.
    for t in &mut totals {
        let bar = if t.material == FrameMaterial::Steel {
            BAR_STEEL
        } else {
            BAR_TIMBER
        };
        let mut pieces: Vec<f64> = lines
            .iter()
            .filter(|l| l.section == t.section)
            .flat_map(|l| std::iter::repeat_n(l.length_mm as f64 / 1000.0, l.count))
            .collect();
        pieces.sort_by(|a, b| b.total_cmp(a));
        let mut open: Vec<f64> = Vec::new();
        for p in pieces {
            if p > bar {
                // Longer than a bar: joined from whole bars.
                t.bars += (p / bar).ceil() as usize;
                continue;
            }
            match open.iter_mut().find(|r| **r >= p + 0.003) {
                Some(r) => *r -= p + 0.003,
                None => open.push(bar - p - 0.003),
            }
        }
        t.bars += open.len();
    }
    // Boards and their fixings, and the anchors of the walls.
    let mut boards: Vec<BoardTotal> = Vec::new();
    let mut anchors = 0usize;
    for (area, sheathing, material, anchor) in sheathed_areas(model) {
        if let Some(s) = sheathing {
            match boards.iter_mut().find(|b| b.name == s.name) {
                Some(b) => b.area += area,
                None => boards.push(BoardTotal {
                    name: s.name.clone(),
                    area,
                    boards: 0,
                    board: s.board,
                }),
            }
            match material {
                FrameMaterial::Steel => screws += (area * 20.0).ceil() as usize,
                FrameMaterial::Timber => nails += (area * 30.0).ceil() as usize,
            }
        }
        anchors += anchor;
    }
    for b in &mut boards {
        let one = b.board.0 * b.board.1;
        b.boards = (b.area * (1.0 + BOARD_WASTE) / one).ceil() as usize;
    }
    CutList {
        lines,
        totals,
        boards,
        screws,
        nails,
        anchors,
    }
}

/// The sheathed area of each framed element (one face), its boards, its
/// material and the anchors it takes (walls: one every 1,2 m and at each
/// end).
fn sheathed_areas(
    model: &Model,
) -> Vec<(f64, Option<archisim_core::Sheathing>, FrameMaterial, usize)> {
    let mut out = Vec::new();
    for w in model.walls() {
        let Some(f) = model.type_framing(w.wall_type.0) else {
            continue;
        };
        let l = w.length();
        let holes: f64 = model
            .openings_in_wall(w.id)
            .filter_map(|o| model.opening_type(o.opening_type))
            .map(|t| t.width * t.height)
            .sum();
        let anchors = (l / 1.2).ceil() as usize + 1;
        // Its face: up to its top, gable or not.
        let face = match wall_line(model, w.id) {
            Some(line) => {
                let n = ((l / 0.1).ceil() as usize).max(1);
                (0..n)
                    .map(|i| {
                        let u = l * (i as f64 + 0.5) / n as f64;
                        (line.top_at(u) - line.base).max(0.0) * l / n as f64
                    })
                    .sum::<f64>()
            }
            None => l * w.height,
        };
        out.push((
            (face - holes).max(0.0),
            f.sheathing.clone(),
            f.material,
            anchors,
        ));
    }
    for s in model.slabs() {
        let Some(f) = model.type_framing(s.slab_type.0) else {
            continue;
        };
        let k = s.slope.map_or(1.0, |sl| (1.0 + sl.slope * sl.slope).sqrt());
        let area = archisim_core::signed_area(&s.outline).abs()
            - s.holes
                .iter()
                .map(|h| archisim_core::signed_area(h).abs())
                .sum::<f64>();
        out.push((area.max(0.0) * k, f.sheathing.clone(), f.material, 0));
    }
    for r in model.roofs() {
        let Some(f) = model.type_framing(r.roof_type.0) else {
            continue;
        };
        let area: f64 = r
            .planes()
            .iter()
            .map(|p| {
                archisim_core::signed_area(&p.outline).abs()
                    * (1.0 + p.slope.slope * p.slope.slope).sqrt()
            })
            .sum();
        out.push((area, f.sheathing.clone(), f.material, 0));
    }
    out
}

/// A prefabricated wall panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    /// «M3-2»: the third framed wall, its second panel.
    pub mark: String,
    pub wall: WallId,
    pub index: usize,
    /// From and to along the wall's frame line, from its start, m.
    pub from: f64,
    pub to: f64,
    pub bottom: f64,
    pub top: f64,
    pub members: Vec<Member>,
}

impl Panel {
    pub fn length(&self) -> f64 {
        self.to - self.from
    }
    pub fn height(&self) -> f64 {
        self.top - self.bottom
    }
    /// The frame's weight with its boards (on one face), kg.
    pub fn weight(&self, model: &Model) -> f64 {
        let frame: f64 = self
            .members
            .iter()
            .map(|m| {
                if m.section.is_steel() {
                    m.kg()
                } else {
                    m.m3() * FrameMaterial::Timber.density()
                }
            })
            .sum();
        let board = model
            .wall(self.wall)
            .and_then(|w| model.type_framing(w.wall_type.0))
            .and_then(|f| f.sheathing.as_ref())
            .map_or(0.0, |s| s.thickness * 600.0 * self.length() * self.height());
        frame + board
    }
}

/// The prefabricated panels of the framed walls, in the order of the walls.
pub fn wall_panels(model: &Model) -> Vec<Panel> {
    let mut out = Vec::new();
    let mut n = 0;
    for w in model.walls() {
        let members = wall_members(model, w.id);
        if members.is_empty() {
            continue;
        }
        n += 1;
        let base = model.level(w.level).map_or(0.0, |l| l.elevation) + w.base_offset;
        let count = members.iter().filter_map(|m| m.panel).max().unwrap_or(0) + 1;
        // Numbered as they come: along the wall, then the ones over a cut
        // across.
        let mut seq = 0;
        for i in 0..count {
            let mine: Vec<Member> = members
                .iter()
                .filter(|m| m.panel == Some(i) && m.role != Role::TopPlate)
                .cloned()
                .collect();
            let bottoms: Vec<&Member> = mine
                .iter()
                .filter(|m| m.role == Role::BottomTrack)
                .collect();
            if bottoms.is_empty() {
                continue;
            }
            let from = bottoms
                .iter()
                .map(|m| m.along[0].min(m.along[1]))
                .fold(f64::INFINITY, f64::min);
            let to = bottoms
                .iter()
                .map(|m| m.along[0].max(m.along[1]))
                .fold(f64::NEG_INFINITY, f64::max);
            let top = mine
                .iter()
                .map(|m| m.start[2].max(m.end[2]) + m.section.thickness.max(0.0))
                .fold(base, f64::max);
            // A panel over a cut across stands on its own bottom track.
            let bottom = bottoms
                .iter()
                .map(|m| m.start[2].min(m.end[2]) - m.section.width / 2.0)
                .fold(f64::INFINITY, f64::min)
                .max(base);
            seq += 1;
            out.push(Panel {
                mark: format!("M{n}-{seq}"),
                wall: w.id,
                index: i,
                from,
                to,
                bottom: if bottom - base < 0.05 { base } else { bottom },
                top: top.max(base + 0.1),
                members: mine,
            });
        }
    }
    out
}

/// A member of a panel in the panel's own elevation: from its left end and
/// its bottom, m, as seen from the exterior face.
pub fn panel_elevation(p: &Panel) -> Vec<(Role, [f64; 2], [f64; 2], f64)> {
    // Seen from outside (the left of the wall), its start is on the right.
    let at = |u: f64, q: P3| [p.to - u, q[2] - p.bottom];
    p.members
        .iter()
        .map(|m| {
            // How wide it is drawn: the flange of the studs, how high the
            // tracks lie.
            // Straps, plates and members lying on edge show their depth.
            let w = if m.section.is_flat() || m.across[2].abs() > 0.5 {
                m.section.depth
            } else if m.role.of_track() {
                if m.section.is_steel() {
                    m.section.width.min(0.04)
                } else {
                    m.section.width
                }
            } else {
                m.section.width
            };
            (m.role, at(m.along[0], m.start), at(m.along[1], m.end), w)
        })
        .collect()
}

/// A prefabricated floor or roof cassette: a strip of joists or rafters no
/// wider than [`CASSETTE_MAX`] with its rims.
#[derive(Debug, Clone, PartialEq)]
pub struct Cassette {
    /// «F2-3»: the second framed floor, its third cassette; «C1-2» for
    /// roofs.
    pub mark: String,
    pub owner: SolidOwner,
    pub index: usize,
    /// Along the joists and across them, m.
    pub length: f64,
    pub width: f64,
    pub members: Vec<Member>,
}

impl Cassette {
    /// The frame's weight with its boards (on one face), kg.
    pub fn weight(&self, model: &Model) -> f64 {
        let frame: f64 = self
            .members
            .iter()
            .map(|m| {
                if m.section.is_steel() {
                    m.kg()
                } else {
                    m.m3() * FrameMaterial::Timber.density()
                }
            })
            .sum();
        let ty = match self.owner {
            SolidOwner::Slab(s) => model.slab(s).map(|s| s.slab_type.0),
            SolidOwner::Roof(r) => model.roof(r).map(|r| r.roof_type.0),
            _ => None,
        };
        let board = ty
            .and_then(|t| model.type_framing(t))
            .and_then(|f| f.sheathing.as_ref())
            .map_or(0.0, |s| s.thickness * 600.0 * self.length * self.width);
        frame + board
    }

    /// Along its joists and across them, m.
    pub fn size(&self) -> (f64, f64) {
        let mut size = (0.0f64, 0.0f64);
        for (_, a, b, w) in self.plan() {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0);
            for q in [a, b] {
                for sgn in [-1.0, 1.0] {
                    size.0 = size.0.max(q[0] + nx * sgn);
                    size.1 = size.1.max(q[1] + ny * sgn);
                }
            }
        }
        size
    }

    /// Its members seen from above in its own axes: along the joists and
    /// across them, from its corner, m; with how wide each is drawn.
    pub fn plan(&self) -> Vec<(Role, [f64; 2], [f64; 2], f64)> {
        let Some(main) = self
            .members
            .iter()
            .find(|m| matches!(m.role, Role::Joist | Role::Rafter))
        else {
            return Vec::new();
        };
        let ex = {
            let a = sub(main.end, main.start);
            mul(a, 1.0 / len(a).max(1e-9))
        };
        let ey = {
            let c = cross(UP, ex);
            mul(c, 1.0 / len(c).max(1e-9))
        };
        // Each member as its two ends and its width square to it, in the
        // cassette's axes.
        let flat: Vec<(Role, [f64; 2], [f64; 2], f64)> = self
            .members
            .iter()
            .map(|m| {
                let at = |p: P3| [dot(p, ex), dot(p, ey)];
                (m.role, at(m.start), at(m.end), m.section.width)
            })
            .collect();
        let mut lo = [f64::INFINITY; 2];
        for (_, a, b, w) in &flat {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-9);
            let (nx, ny) = (-dy / l * w / 2.0, dx / l * w / 2.0);
            for q in [a, b] {
                for sgn in [-1.0, 1.0] {
                    let c = [q[0] + nx * sgn, q[1] + ny * sgn];
                    for k in 0..2 {
                        lo[k] = lo[k].min(c[k]);
                    }
                }
            }
        }
        flat.into_iter()
            .map(|(r, a, b, w)| {
                (
                    r,
                    [a[0] - lo[0], a[1] - lo[1]],
                    [b[0] - lo[0], b[1] - lo[1]],
                    w,
                )
            })
            .collect()
    }
}

/// The cassettes of the framed floors and roofs, floors first.
pub fn deck_panels(model: &Model) -> Vec<Cassette> {
    let mut out = Vec::new();
    let mut groups: Vec<(char, SolidOwner, Vec<Member>)> = Vec::new();
    for s in model.slabs() {
        let ms = slab_members(model, s.id);
        if !ms.is_empty() {
            groups.push(('F', SolidOwner::Slab(s.id), ms));
        }
    }
    for r in model.roofs() {
        let ms = roof_members(model, r.id);
        if !ms.is_empty() {
            groups.push(('C', SolidOwner::Roof(r.id), ms));
        }
    }
    let mut count = std::collections::BTreeMap::<char, usize>::new();
    for (letter, owner, ms) in groups {
        let n = {
            let c = count.entry(letter).or_insert(0);
            *c += 1;
            *c
        };
        let mut keys: Vec<usize> = ms.iter().filter_map(|m| m.panel).collect();
        keys.sort_unstable();
        keys.dedup();
        for (i, key) in keys.into_iter().enumerate() {
            let mine: Vec<Member> = ms
                .iter()
                .filter(|m| m.panel == Some(key))
                .cloned()
                .collect();
            let mut c = Cassette {
                mark: format!("{letter}{n}-{}", i + 1),
                owner,
                index: i,
                length: 0.0,
                width: 0.0,
                members: mine,
            };
            let (l, w) = c.size();
            c.length = l;
            c.width = w;
            out.push(c);
        }
    }
    out
}

/// Where a member crosses a plane (`origin`, `normal`): the outline of
/// each plate of its section there (corners on the plane). Empty if it
/// does not cross it.
pub fn member_cut(m: &Member, origin: P3, normal: P3) -> Vec<[P3; 4]> {
    let axis = sub(m.end, m.start);
    let (da, db) = (
        dot(sub(m.start, origin), normal),
        dot(sub(m.end, origin), normal),
    );
    if da * db > 0.0 || (da - db).abs() < 1e-12 {
        return Vec::new();
    }
    let s = &m.section;
    let (d, w) = (s.depth / 2.0, s.width / 2.0);
    let rects: Vec<(f64, f64, f64, f64)> = if s.is_steel() {
        let t = s.thickness.max(0.0005);
        let mut r = vec![(-d, d, -w, -w + t), (-d, -d + t, -w, w), (d - t, d, -w, w)];
        if s.lip > 0.0 {
            r.push((-d + t, -d + s.lip, w - t, w));
            r.push((d - s.lip, d - t, w - t, w));
        }
        r
    } else {
        vec![(-d, d, -w, w)]
    };
    let an = dot(axis, normal);
    let on_plane = |c: P3| {
        // Slide the corner along the member to the plane.
        let k = -dot(sub(c, origin), normal) / an;
        add(c, mul(axis, k))
    };
    rects
        .into_iter()
        .map(|(d0, d1, w0, w1)| {
            let c =
                |dd: f64, ww: f64| on_plane(add(add(m.start, mul(m.across, dd)), mul(m.open, ww)));
            [c(d0, w0), c(d1, w0), c(d1, w1), c(d0, w1)]
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use archisim_core::*;

    #[test]
    fn a_steel_frame_stair_has_stringers_and_treads() {
        let mut m = Model::new("Escalera");
        let level = m.add_level("Planta baja", 0.0);
        let steel = m.add_material("Acero", "steel", [150, 150, 150], CutPattern::Solid);
        let id = m
            .add_stair(NewStair {
                level,
                path: vec![Point2::new(0.0, 0.0), Point2::new(4.0, 0.0)],
                width: 1.0,
                going: 0.28,
                base_offset: 0.0,
                top: WallTop::Unconnected,
                height: 2.8,
                waist: 0.15,
                material: steel,
                usage: StairUse::General,
                design: StairDesign {
                    structure: StairStructure::LightFrame,
                    stringer: [0.05, 0.2],
                    ..Default::default()
                },
            })
            .unwrap();
        let members = stair_members(&m, id);
        let stringers: Vec<&Member> = members
            .iter()
            .filter(|x| x.role == Role::Stringer)
            .collect();
        // One straight stringer each side, sloping up, opening inwards.
        assert_eq!(stringers.len(), 2, "{stringers:?}");
        for s in &stringers {
            assert!(s.end[2] > s.start[2] + 2.0);
            assert!(s.across[2] > 0.5 && s.open[2].abs() < 1e-9);
            // Towards the middle of the stair (y = 0).
            assert!(-s.start[1] * s.open[1] > 0.0, "{s:?}");
        }
        let treads = members.iter().filter(|x| x.role == Role::Tread).count();
        assert_eq!(treads, m.stair(id).unwrap().layout().steps.len());
        // They count in the cut list and draw with the stair.
        let list = cut_list(&m, &all_members(&m));
        assert!(list.totals.iter().any(|t| t.section.starts_with('C')));
        let parts = crate::stairs::stair_parts(&m, id);
        assert!(parts
            .iter()
            .any(|p| p.kind == crate::stairs::StairPartKind::Frame));
        // In 3D with the frames, not twice.
        assert!(frame_solids(&m).is_empty());
    }

    pub(crate) fn framed_house(material: FrameMaterial) -> Model {
        let mut m = Model::new("Entramado");
        let level = m.add_level("Planta baja", 0.0);
        let mat = m.add_material(
            "Lana mineral",
            "insulation",
            [230, 220, 120],
            CutPattern::Solid,
        );
        let board = m.add_material(
            "Placa de yeso",
            "gypsum",
            [240, 240, 240],
            CutPattern::Solid,
        );
        let wt = m
            .add_wall_type(
                "Entramado 150",
                WallFunction::Exterior,
                vec![
                    Layer {
                        material: board,
                        thickness: 0.015,
                        function: LayerFunction::Finish,
                    },
                    Layer {
                        material: mat,
                        thickness: 0.15,
                        function: LayerFunction::Structure,
                    },
                    Layer {
                        material: board,
                        thickness: 0.015,
                        function: LayerFunction::Finish,
                    },
                ],
            )
            .unwrap();
        m.set_type_framing(wt.0, Some(Framing::for_depth(material, 0.15)))
            .unwrap();
        let pts = [
            Point2::new(0.0, 0.0),
            Point2::new(9.0, 0.0),
            Point2::new(9.0, 6.0),
            Point2::new(0.0, 6.0),
        ];
        let mut first = None;
        for i in 0..4 {
            let id = m
                .add_wall(NewWall {
                    wall_type: wt,
                    level,
                    start: pts[i],
                    end: pts[(i + 1) % 4],
                    bulge: 0.0,
                    reference: ReferenceLine::Center,
                    height: 2.7,
                    base_offset: 0.0,
                    top: WallTop::Unconnected,
                })
                .unwrap();
            first.get_or_insert(id);
        }
        let ot = m
            .add_opening_type(NewOpeningType {
                name: "Puerta".into(),
                kind: OpeningKind::Door(DoorOperation::SingleSwing),
                width: 0.9,
                height: 2.1,
                frame_width: 0.05,
                frame_depth: 0.07,
                frame_material: board,
                panel_material: board,
            })
            .unwrap();
        m.add_opening(NewOpening {
            opening_type: ot,
            wall: first.unwrap(),
            along: 3.0,
            sill: 0.0,
            opens_to: WallSide::Interior,
            hand: Hand::Left,
            setback: None,
        })
        .unwrap();
        let st = m
            .add_slab_type(
                "Forjado de entramado",
                SlabFunction::Floor,
                vec![Layer {
                    material: mat,
                    thickness: 0.22,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        m.set_type_framing(st.0, Some(Framing::for_depth(material, 0.22)))
            .unwrap();
        m.add_slab(NewSlab {
            slab_type: st,
            level,
            outline: pts.to_vec(),
            top_offset: 2.92,
        })
        .unwrap();
        m
    }

    #[test]
    fn walls_and_floors_are_framed_and_counted() {
        for material in FrameMaterial::ALL {
            let m = framed_house(material);
            let members = all_members(&m);
            let studs = members.iter().filter(|x| x.role == Role::Stud).count();
            // 9 m and 6 m walls at 600: some sixty studs.
            assert!(studs > 40 && studs < 90, "{material:?}: {studs} studs");
            assert!(members.iter().any(|x| x.role == Role::Joist));
            assert!(members.iter().any(|x| x.role == Role::Rim));
            // The 9 m walls go in two panels.
            let panels = wall_panels(&m);
            assert!(panels.len() >= 6, "{} panels", panels.len());
            assert!(panels.iter().all(|p| p.length() <= PANEL_MAX + 1e-6));
            // Every stud stands between the tracks, and no piece of a wall
            // pokes out under its base or over its top (a track's web lies
            // on them).
            for s in members.iter().filter(|x| x.role == Role::Stud) {
                assert!(s.start[2] > 0.0 && s.end[2] < 2.7, "{s:?}");
            }
            for x in members
                .iter()
                .filter(|x| matches!(x.owner, SolidOwner::Wall(_)))
            {
                for t in member_triangles(x) {
                    for p in t {
                        assert!(p[2] > -1e-6 && p[2] < 2.7 + 1e-6, "{material:?} {x:?}");
                    }
                }
            }
            let list = cut_list(&m, &members);
            assert!(!list.lines.is_empty() && !list.totals.is_empty());
            let total: usize = list.totals.iter().map(|t| t.pieces).sum();
            assert_eq!(total, members.len());
            assert!(list.boards.iter().any(|b| b.boards > 10));
            // Solids close: each member a positive volume.
            for x in members.iter().take(30) {
                let s = Solid {
                    owner: x.owner,
                    material: MaterialId(0),
                    triangles: member_triangles(x),
                };
                assert!(s.volume() > 0.0, "{x:?}");
            }
        }
    }

    #[test]
    fn the_frame_stops_at_the_pillars_in_the_wall() {
        for material in FrameMaterial::ALL {
            let mut m = framed_house(material);
            // The first wall: from (0, 0) to (9, 0), or the other way.
            let wall = m
                .walls()
                .find(|w| w.start.y.abs() < 1e-9 && w.end.y.abs() < 1e-9)
                .unwrap()
                .clone();
            let steel = m.add_material("Acero", "metal", [150, 150, 150], CutPattern::Solid);
            let pillar = m
                .add_member_type(
                    "Pilar 25×25",
                    MemberUsage::Column,
                    steel,
                    Profile::Rectangle {
                        width: 0.25,
                        depth: 0.25,
                    },
                )
                .unwrap();
            m.add_column(NewColumn {
                member_type: pillar,
                level: wall.level,
                position: Point2::new(4.5, 0.0),
                rotation: 0.0,
                base_offset: 0.0,
                top: WallTop::Unconnected,
                height: 2.7,
            })
            .unwrap();
            let members = wall_members(&m, wall.id);
            // Nothing of the frame in the pillar, from 4,375 to 4,625.
            let u_of = |p: P3| {
                let (dx, dy) = (wall.end.x - wall.start.x, wall.end.y - wall.start.y);
                let len = dx.hypot(dy);
                ((p[0] - wall.start.x) * dx + (p[1] - wall.start.y) * dy) / len
            };
            let start_u = u_of([4.375, 0.0, 0.0]).min(u_of([4.625, 0.0, 0.0]));
            let end_u = u_of([4.375, 0.0, 0.0]).max(u_of([4.625, 0.0, 0.0]));
            for x in &members {
                let (a, b) = (x.along[0].min(x.along[1]), x.along[0].max(x.along[1]));
                assert!(
                    b <= start_u + 1e-6 || a >= end_u - 1e-6,
                    "{material:?}: {:?} from {a} to {b}",
                    x.role
                );
            }
            // A panel either side, each closed by its end studs at the pillar.
            let panels: std::collections::BTreeSet<usize> =
                members.iter().filter_map(|x| x.panel).collect();
            assert!(panels.len() >= 2, "{panels:?}");
            for edge in [start_u, end_u] {
                assert!(
                    members
                        .iter()
                        .filter(|x| x.role == Role::Stud)
                        .any(|x| (x.along[0] - edge).abs() < 0.12),
                    "{material:?}: no stud by the pillar at {edge}"
                );
            }
        }
    }

    /// Lays a partition from `a` to `b` of the house's wall type.
    fn add_partition(m: &mut Model, a: Point2, b: Point2) -> WallId {
        let w = m.walls().next().unwrap().clone();
        m.add_wall(NewWall {
            wall_type: w.wall_type,
            level: w.level,
            start: a,
            end: b,
            bulge: 0.0,
            reference: ReferenceLine::Center,
            height: 2.7,
            base_offset: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap()
    }

    fn with_layout(m: &mut Model, f: impl Fn(&mut FrameLayout)) {
        let wt = m.walls().next().unwrap().wall_type;
        let mut fr = m.type_framing(wt.0).unwrap().clone();
        f(&mut fr.layout);
        m.set_type_framing(wt.0, Some(fr)).unwrap();
    }

    #[test]
    fn a_wall_takes_its_own_modifiers() {
        let mut m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let studs = |m: &Model| -> Vec<f64> {
            let mut v: Vec<f64> = wall_members(m, w)
                .iter()
                .filter(|x| x.role == Role::Stud)
                .map(|x| x.along[0])
                .collect();
            v.sort_by(|a, b| a.total_cmp(b));
            v
        };
        let before = studs(&m);
        let panels_before = wall_members(&m, w)
            .iter()
            .filter_map(|x| x.panel)
            .max()
            .unwrap();
        // Take away the regular stud nearest 6 m, add one at 7,1 m.
        let gone = *before
            .iter()
            .min_by(|a, b| (*a - 6.0).abs().total_cmp(&(*b - 6.0).abs()))
            .unwrap();
        m.set_frame_edits(
            w,
            archisim_core::FrameEdits {
                added: vec![7.1],
                removed: vec![gone + 0.02],
                cuts: vec![7.8],
                rows: vec![1.0, 2.2],
                ..archisim_core::FrameEdits::default()
            },
        )
        .unwrap();
        let after = studs(&m);
        assert!(
            after.iter().all(|s| (s - gone).abs() > 0.03),
            "{gone} {after:?}"
        );
        assert!(after.iter().any(|s| (s - 7.1).abs() < 1e-9));
        // A joint more: one panel more, with its end studs there.
        let parts = wall_members(&m, w);
        let panels = parts.iter().filter_map(|x| x.panel).max().unwrap();
        assert_eq!(panels, panels_before + 1);
        assert!(parts
            .iter()
            .any(|x| x.role == Role::BottomTrack && (x.along[1] - 7.8).abs() < 1e-9));
        // Two rows of noggins of its own, at their heights.
        let noggin_z: std::collections::BTreeSet<i64> = parts
            .iter()
            .filter(|x| x.role == Role::Noggin)
            .map(|x| (x.start[2] * 100.0).round() as i64)
            .collect();
        let base = m.levels()[0].elevation;
        for z in [1.0, 2.2] {
            assert!(
                noggin_z.contains(&(((base + z) * 100.0).round() as i64)),
                "{noggin_z:?}"
            );
        }
        // Empty modifiers go away; and they are kept with the project.
        m.set_frame_edits(w, archisim_core::FrameEdits::default())
            .unwrap();
        assert!(m.frame_edits(w).is_none());
        assert_eq!(studs(&m), before);
    }

    #[test]
    fn a_wall_cut_across_and_with_pieces_by_hand() {
        use archisim_core::{FrameEdits, LooseKind, LoosePiece};
        let mut m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let base = m.levels()[0].elevation;
        let before = wall_members(&m, w);
        let studs_before = before.iter().filter(|x| x.role == Role::Stud).count();
        m.set_frame_edits(
            w,
            FrameEdits {
                splits: vec![1.2],
                pieces: vec![
                    LoosePiece {
                        kind: LooseKind::Plate,
                        from: (5.0, 1.0),
                        to: (5.8, 1.0),
                    },
                    LoosePiece {
                        kind: LooseKind::Stud,
                        from: (6.2, 0.1),
                        to: (6.9, 1.0),
                    },
                ],
                ..FrameEdits::default()
            },
        )
        .unwrap();
        let after = wall_members(&m, w);
        // Every full stud in two, none across the cut.
        let studs: Vec<&Member> = after.iter().filter(|x| x.role == Role::Stud).collect();
        assert!(
            studs.len() >= studs_before * 2 - 2,
            "{studs_before} → {}",
            studs.len()
        );
        let z = base + 1.2;
        for s in after
            .iter()
            .filter(|x| x.role == Role::Stud && x.start[0] == x.end[0])
        {
            let (lo, hi) = (s.start[2].min(s.end[2]), s.start[2].max(s.end[2]));
            assert!(hi <= z + 1e-9 || lo >= z - 1e-9, "{s:?}");
        }
        // A track either side of the cut, the upper on panels of their own.
        let tracks_at = |r: Role| {
            after
                .iter()
                .filter(|x| x.role == r && (x.start[2] - z).abs() < 0.1)
                .count()
        };
        assert!(tracks_at(Role::TopTrack) >= 2 && tracks_at(Role::BottomTrack) >= 2);
        let panels: std::collections::BTreeSet<usize> =
            after.iter().filter_map(|x| x.panel).collect();
        assert!(panels.iter().any(|p| *p >= SPLIT_PANELS));
        // The pieces by hand, the plate on the outer face.
        assert!(after
            .iter()
            .any(|x| x.role == Role::Gusset && x.section.is_flat()));
        assert!(after.iter().any(|x| x.role == Role::Stud
            && (x.start[2] - x.end[2]).abs() > 0.5
            && x.start[0] != x.end[0]));
        // The panels list sees one more row of panels, numbered on.
        let marks: Vec<String> = wall_panels(&m)
            .into_iter()
            .filter(|p| p.wall == w)
            .map(|p| p.mark)
            .collect();
        assert!(marks.len() >= 4, "{marks:?}");
        assert!(wall_panels(&m)
            .iter()
            .any(|p| p.wall == w && p.bottom > base + 1.0));
        // Split the wall: the modifiers go each to its part.
        let other = m.split_wall(w, 6.0).unwrap();
        let first = m.frame_edits(w).unwrap();
        let second = m.frame_edits(other).unwrap();
        assert_eq!(first.pieces.len(), 1);
        assert_eq!(second.pieces.len(), 1);
        assert!((second.pieces[0].from.0 - 0.2).abs() < 1e-9);
        assert_eq!(second.splits, vec![1.2]);
    }

    #[test]
    fn walls_are_braced_and_blocked_as_the_frame_says() {
        let mut m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let count = |m: &Model, r: Role| wall_members(m, w).iter().filter(|x| x.role == r).count();
        let one_row = count(&m, Role::Noggin);
        assert!(one_row > 4, "{one_row}");
        // Three rows: three times the noggins, give or take the door.
        with_layout(&mut m, |l| l.rows = 3);
        let three = count(&m, Role::Noggin);
        assert!(three > one_row * 2, "{one_row} → {three}");
        // Staggered: the same number, every other one higher.
        with_layout(&mut m, |l| l.blocking = BlockKind::Staggered);
        let staggered: Vec<Member> = wall_members(&m, w)
            .into_iter()
            .filter(|x| x.role == Role::Noggin)
            .collect();
        let heights: std::collections::BTreeSet<i64> = staggered
            .iter()
            .map(|x| (x.start[2] * 1000.0) as i64)
            .collect();
        assert!(heights.len() >= 6, "{heights:?}");
        // Straps only: no noggins, a flat strap on each face per row.
        with_layout(&mut m, |l| l.blocking = BlockKind::Strap);
        assert_eq!(count(&m, Role::Noggin), 0);
        let straps: Vec<Member> = wall_members(&m, w)
            .into_iter()
            .filter(|x| x.role == Role::Strap)
            .collect();
        assert!(straps.len() >= 6, "{}", straps.len());
        assert!(straps.iter().all(|x| x.section.is_flat()));
        assert!(straps.iter().any(|x| x.open[1] > 0.5) && straps.iter().any(|x| x.open[1] < -0.5));
        // A cross on both faces of the panel without the door only.
        with_layout(&mut m, |l| l.bracing = Bracing::BothFaces);
        let braces: Vec<Member> = wall_members(&m, w)
            .into_iter()
            .filter(|x| x.role == Role::Brace)
            .collect();
        assert_eq!(braces.len(), 4, "two diagonals on each face of one panel");
        assert!(
            braces.iter().all(|x| x.along[0].min(x.along[1]) > 3.5),
            "clear of the door"
        );
        assert!(braces.iter().all(|x| (x.start[2] - x.end[2]).abs() > 2.0));
        assert_eq!(count(&m, Role::Gusset), 8);
        // A lattice: diagonals of the studs' section in the bays clear of
        // the door, from row to row, turning; no straps.
        with_layout(&mut m, |l| {
            l.bracing = Bracing::Lattice;
            l.blocking = BlockKind::Noggin;
        });
        let diagonals: Vec<Member> = wall_members(&m, w)
            .into_iter()
            .filter(|x| x.role == Role::Diagonal)
            .collect();
        assert!(diagonals.len() >= 6, "{}", diagonals.len());
        assert_eq!(count(&m, Role::Brace), 0);
        assert!(diagonals.iter().all(|x| !x.section.is_flat()));
        // Every piece still a closed solid.
        for x in wall_members(&m, w) {
            let s = Solid {
                owner: x.owner,
                material: MaterialId(0),
                triangles: member_triangles(&x),
            };
            assert!(s.volume() > 0.0, "{x:?}");
        }
    }

    /// Diagonals to the corners: one at each end of each stretch clear of
    /// the door, from the top corner to the bottom track, whole; the rows
    /// of blocking stop at them instead of crossing them.
    #[test]
    fn corner_diagonals_reach_the_corners_whole() {
        let mut m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        with_layout(&mut m, |l| {
            l.bracing = Bracing::Corners;
            l.blocking = BlockKind::Noggin;
            l.rows = 2;
        });
        let all = wall_members(&m, w);
        let diagonals: Vec<&Member> = all.iter().filter(|x| x.role == Role::Diagonal).collect();
        assert!(
            diagonals.len() >= 2 && diagonals.len().is_multiple_of(2),
            "{}",
            diagonals.len()
        );
        let studs: Vec<&Member> = all.iter().filter(|x| x.role == Role::Stud).collect();
        let (lo, hi) = studs
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), s| {
                (
                    lo.min(s.start[2].min(s.end[2])),
                    hi.max(s.start[2].max(s.end[2])),
                )
            });
        for d in &diagonals {
            let (z0, z1) = (d.start[2].min(d.end[2]), d.start[2].max(d.end[2]));
            assert!((z0 - lo).abs() < 0.01, "to the track: {z0} vs {lo}");
            assert!(hi - z1 < 0.1, "from the corner: {z1} vs {hi}");
            let run = (d.along[1] - d.along[0]).abs();
            assert!(run > 0.3 && run < (z1 - z0) * 1.2, "about 55°: {run}");
            // No noggin passes through it.
            for n in all.iter().filter(|x| x.role == Role::Noggin) {
                let z = n.start[2];
                if z <= z0 || z >= z1 {
                    continue;
                }
                let t = (z - d.start[2]) / (d.end[2] - d.start[2]);
                let u = d.along[0] + (d.along[1] - d.along[0]) * t;
                let (a, b) = (n.along[0].min(n.along[1]), n.along[0].max(n.along[1]));
                assert!(
                    !(u > a + 0.01 && u < b - 0.01),
                    "a noggin crosses a diagonal at {u}"
                );
            }
        }
    }

    #[test]
    fn openings_take_the_header_and_studs_of_the_frame() {
        let mut m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let of = |m: &Model, r: Role| -> Vec<Member> {
            wall_members(m, w)
                .into_iter()
                .filter(|x| x.role == r)
                .collect()
        };
        assert_eq!(of(&m, Role::JackStud).len(), 2);
        assert_eq!(of(&m, Role::KingStud).len(), 2);
        with_layout(&mut m, |l| {
            l.jacks = 2;
            l.kings = 2;
        });
        assert_eq!(of(&m, Role::JackStud).len(), 4);
        assert_eq!(of(&m, Role::KingStud).len(), 4);
        // The gap widens the hole by its two sides.
        let span = |m: &Model| {
            let j = of(m, Role::JackStud);
            let a = j.iter().map(|x| x.along[0]).fold(f64::INFINITY, f64::min);
            let b = j
                .iter()
                .map(|x| x.along[0])
                .fold(f64::NEG_INFINITY, f64::max);
            b - a
        };
        let before = span(&m);
        with_layout(&mut m, |l| l.gap = 0.02);
        assert!(
            (span(&m) - before - 0.04).abs() < 0.005,
            "{before} → {}",
            span(&m)
        );
        // Back to back: two headers side by side, opening away.
        with_layout(&mut m, |l| l.header = HeaderKind::BackToBack);
        let h = of(&m, Role::Header);
        assert_eq!(h.len(), 2);
        assert!(h[0].open[1] * h[1].open[1] < 0.0);
        // A truss: two chords, posts and diagonals.
        with_layout(&mut m, |l| l.header = HeaderKind::Truss);
        assert_eq!(of(&m, Role::Header).len(), 2);
        let webs = of(&m, Role::HeaderWeb);
        assert!(webs.len() >= 3, "{}", webs.len());
        assert!(webs.iter().any(|x| (x.start[0] - x.end[0]).abs() > 0.05));
    }

    #[test]
    fn studs_follow_the_layout_of_the_frame() {
        let mut m = framed_house(FrameMaterial::Steel);
        // A partition across the house, butting into the two long walls.
        add_partition(&mut m, Point2::new(4.5, 0.0), Point2::new(4.5, 6.0));
        let w = m.walls().next().unwrap().id;
        let studs = |m: &Model| -> Vec<Member> {
            wall_members(m, w)
                .into_iter()
                .filter(|x| x.role == Role::Stud)
                .collect()
        };
        let plain = studs(&m);
        // Back to back: every regular stud doubled, the two opening away
        // from each other.
        with_layout(&mut m, |l| l.studs = StudMode::BackToBack);
        let btb = studs(&m);
        assert!(
            btb.len() > plain.len() + 8,
            "{} → {}",
            plain.len(),
            btb.len()
        );
        assert!(btb.windows(2).any(|p| {
            (p[0].start[0] - p[1].start[0]).abs() < 0.05 && p[0].open[0] * p[1].open[0] < 0.0
        }));
        // A box at the ends: the two first studs open towards each other.
        with_layout(&mut m, |l| {
            l.studs = StudMode::Single;
            l.ends = PostKind::Box;
        });
        let boxed = studs(&m);
        let mut first: Vec<&Member> = boxed.iter().filter(|x| x.start[0] < 0.2).collect();
        first.sort_by(|a, b| a.start[0].total_cmp(&b.start[0]));
        assert_eq!(first.len(), 2);
        assert!(first[0].open[0] > 0.0 && first[1].open[0] < 0.0);
        // Two studs either side of the partition where it butts in.
        with_layout(&mut m, |l| {
            l.ends = PostKind::Double;
            l.tees = PostKind::Double;
        });
        let teed = studs(&m);
        let near = |x: f64| {
            teed.iter()
                .filter(|s| (s.start[0] - x).abs() < 0.03)
                .count()
        };
        let half = 0.075 + 0.02;
        assert!(near(4.5 - half - 0.0) + near(4.5 + half) >= 1, "{teed:?}");
        assert!(
            teed.iter()
                .filter(|s| (s.start[0] - 4.5).abs() < 0.2)
                .count()
                >= 2
        );
        // C tracks: the studs' own section, with its lips.
        with_layout(&mut m, |l| l.family = TrackFamily::Cc);
        let tracks: Vec<Member> = wall_members(&m, w)
            .into_iter()
            .filter(|x| x.role == Role::BottomTrack)
            .collect();
        assert!(tracks.iter().all(|t| t.section.lip > 0.0));
    }

    #[test]
    fn studs_on_the_grid_stand_on_its_lines() {
        let mut m = framed_house(FrameMaterial::Steel);
        let p = add_partition(&mut m, Point2::new(0.95, 3.0), Point2::new(8.0, 3.0));
        // Every line of the grid (every 600 from the origin) in the wall
        // has a stud on it (or, at a joint of panels, a stud either side).
        let on_lines = |m: &Model| {
            let xs: Vec<f64> = wall_members(m, p)
                .into_iter()
                .filter(|x| x.role == Role::Stud)
                .map(|x| x.start[0])
                .collect();
            (2..=13).all(|k| {
                let g = k as f64 * 0.6;
                xs.iter().any(|x| (x - g).abs() < 0.03)
            })
        };
        assert!(!on_lines(&m), "from the wall's start they are off the grid");
        with_layout(&mut m, |l| l.on_grid = true);
        assert!(on_lines(&m));
    }

    #[test]
    fn doors_get_kings_jacks_and_a_header() {
        let m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let ms = wall_members(&m, w);
        assert_eq!(ms.iter().filter(|x| x.role == Role::KingStud).count(), 2);
        assert_eq!(ms.iter().filter(|x| x.role == Role::JackStud).count(), 2);
        assert_eq!(ms.iter().filter(|x| x.role == Role::Header).count(), 2);
        // No regular stud inside the door.
        let o = m.openings_in_wall(w).next().unwrap();
        let t = m.opening_type(o.opening_type).unwrap();
        let (a, b) = o.span(t.width);
        for s in ms.iter().filter(|x| x.role == Role::Stud) {
            assert!(s.start[0] < a || s.start[0] > b, "{s:?}");
        }
    }

    #[test]
    fn roofs_are_trussed_and_floors_take_their_joists() {
        let mut m = framed_house(FrameMaterial::Steel);
        let level = m.levels()[0].id;
        let st = m.slabs().next().unwrap().slab_type;
        let roof = m
            .add_roof(NewRoof {
                roof_type: st,
                level,
                outline: vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(9.0, 0.0),
                    Point2::new(9.0, 6.0),
                    Point2::new(0.0, 6.0),
                ],
                slopes: vec![Some(0.6), None, Some(0.6), None],
                base_offset: 2.7,
                overhang: 0.3,
            })
            .unwrap();
        let set = |m: &mut Model, f: &dyn Fn(&mut FrameLayout)| {
            let mut fr = m.type_framing(st.0).unwrap().clone();
            f(&mut fr.layout);
            m.set_type_framing(st.0, Some(fr)).unwrap();
        };
        let of = |m: &Model, r: Role| -> Vec<Member> {
            roof_members(m, roof)
                .into_iter()
                .filter(|x| x.role == r)
                .collect()
        };
        let ties = of(&m, Role::Tie).len();
        assert!(ties > 8, "{ties}");
        assert!(of(&m, Role::Web).is_empty());
        let mut counts = Vec::new();
        for kind in TrussKind::ALL {
            set(&mut m, &|l| l.truss = kind);
            let webs = of(&m, Role::Web);
            counts.push((kind, webs.len() / ties));
            // Every web from the tie up to the rafters, inside the roof.
            for w in &webs {
                assert!(w.end[2] > w.start[2] + 0.05, "{kind:?}: {w:?}");
                assert!(w.end[2] < 2.7 + 0.6 * 3.0 + 0.1, "{kind:?}: {w:?}");
            }
        }
        let per = |k: TrussKind| counts.iter().find(|c| c.0 == k).unwrap().1;
        assert_eq!(per(TrussKind::Tie), 0);
        assert_eq!(per(TrussKind::KingPost), 1);
        assert_eq!(per(TrussKind::Fink), 4);
        assert!(per(TrussKind::Howe) >= 5, "{counts:?}");
        assert!(per(TrussKind::Pratt) == per(TrussKind::Howe), "{counts:?}");
        assert!(per(TrussKind::Warren) >= 3, "{counts:?}");
        assert_eq!(per(TrussKind::Attic), 2);
        assert_eq!(
            of(&m, Role::Collar).len(),
            ties,
            "a collar in each attic truss"
        );
        let collar = &of(&m, Role::Collar)[0];
        assert!((collar.start[2] - collar.end[2]).abs() < 1e-6);
        // The floor: box beams double the joists; trusses take chords and
        // webs instead.
        let slab = m.slabs().next().unwrap().id;
        let joists =
            |m: &Model, r: Role| slab_members(m, slab).iter().filter(|x| x.role == r).count();
        let plain = joists(&m, Role::Joist);
        let rims = joists(&m, Role::Rim);
        set(&mut m, &|l| l.joists = JoistKind::Box);
        assert_eq!(joists(&m, Role::Joist), plain * 2);
        // Trusses: the rims too, the band of V webs round the floor.
        set(&mut m, &|l| l.joists = JoistKind::Truss);
        assert_eq!(joists(&m, Role::Joist), 0);
        assert_eq!(joists(&m, Role::Rim), rims * 2);
        assert!(joists(&m, Role::RimWeb) > rims * 2);
        assert_eq!(joists(&m, Role::Chord), plain * 2);
        assert!(joists(&m, Role::Web) > plain * 6);
        for x in slab_members(&m, slab)
            .iter()
            .chain(roof_members(&m, roof).iter())
        {
            let s = Solid {
                owner: x.owner,
                material: MaterialId(0),
                triangles: member_triangles(x),
            };
            assert!(s.volume() > 0.0, "{x:?}");
        }
    }

    #[test]
    fn framed_columns_and_beams_make_a_light_portal() {
        let mut m = framed_house(FrameMaterial::Steel);
        let level = m.levels()[0].id;
        let mat = m.materials().next().unwrap().id;
        let square = Profile::Rectangle {
            width: 0.15,
            depth: 0.15,
        };
        let ct = m
            .add_member_type("Pilar SF", MemberUsage::Column, mat, square)
            .unwrap();
        let bt = m
            .add_member_type(
                "Viga SF",
                MemberUsage::Beam,
                mat,
                Profile::Rectangle {
                    width: 0.1,
                    depth: 0.4,
                },
            )
            .unwrap();
        let mut cols = Vec::new();
        for x in [12.0, 16.0] {
            cols.push(
                m.add_column(NewColumn {
                    member_type: ct,
                    level,
                    position: Point2::new(x, 0.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                    top: WallTop::Unconnected,
                    height: 2.7,
                })
                .unwrap(),
            );
        }
        let beam = m
            .add_beam(NewBeam {
                member_type: bt,
                level,
                start: Point2::new(12.0, 0.0),
                end: Point2::new(16.0, 0.0),
                top_offset: 2.7,
            })
            .unwrap();
        // Not framed yet: nothing.
        assert!(column_members(&m, cols[0]).is_empty());
        let mut f = Framing::steel();
        f.layout.ends = PostKind::Box;
        f.layout.joists = JoistKind::Truss;
        f.layout.knees = true;
        m.set_type_framing(ct.0, Some(f.clone())).unwrap();
        m.set_type_framing(bt.0, Some(f)).unwrap();
        let posts = column_members(&m, cols[0]);
        assert_eq!(posts.len(), 2);
        assert!(
            posts[0].open[1] * posts[1].open[1] < 0.0,
            "a box: lip to lip"
        );
        assert!((posts[0].end[2] - 2.7).abs() < 1e-9);
        let parts = beam_members(&m, beam);
        let count = |r: Role| parts.iter().filter(|x| x.role == r).count();
        assert_eq!(count(Role::BeamMember), 2, "two chords");
        assert!(count(Role::Web) >= 8, "{}", count(Role::Web));
        assert_eq!(count(Role::Knee), 2);
        // The lattice is as deep as the beam's section, under its top.
        let top = parts
            .iter()
            .map(|x| x.start[2].max(x.end[2]))
            .fold(0.0, f64::max);
        let low = parts
            .iter()
            .filter(|x| x.role != Role::Knee)
            .map(|x| x.start[2].min(x.end[2]))
            .fold(9.0, f64::min);
        assert!(top < 2.7 + 1e-6 && top > 2.6, "{top}");
        assert!((top - low) > 0.3 && (top - low) < 0.41, "{low}");
        // The knees from the posts up to the beam's underside.
        for k in parts.iter().filter(|x| x.role == Role::Knee) {
            assert!(k.end[2] > k.start[2] + 0.2);
            assert!((k.end[2] - (2.7 - 0.4)).abs() < 1e-6, "{k:?}");
        }
        assert!(is_framed(&m, SolidOwner::Column(cols[1])));
        assert!(all_members(&m)
            .iter()
            .any(|x| x.owner == SolidOwner::Beam(beam)));
    }

    #[test]
    fn gables_follow_the_roof_and_floors_go_in_cassettes() {
        let mut m = framed_house(FrameMaterial::Timber);
        let level = m.levels()[0].id;
        let st = m.slabs().next().unwrap().slab_type;
        let roof = m
            .add_roof(NewRoof {
                roof_type: st,
                level,
                outline: vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(9.0, 0.0),
                    Point2::new(9.0, 6.0),
                    Point2::new(0.0, 6.0),
                ],
                // Gables at x = 0 and x = 9: the planes rise from the long
                // sides.
                slopes: vec![Some(0.5), None, Some(0.5), None],
                base_offset: 2.7,
                overhang: 0.3,
            })
            .unwrap();
        let walls: Vec<WallId> = m.walls().map(|w| w.id).collect();
        for &w in &walls {
            m.set_wall_roof(w, Some(roof)).unwrap();
        }
        // The gable at x = 9 (from (9,0) to (9,6)): its middle studs rise
        // to under the ridge, 1,5 m over the eaves.
        let gable = walls[1];
        let studs: Vec<Member> = wall_members(&m, gable)
            .into_iter()
            .filter(|x| x.role == Role::Stud)
            .collect();
        let highest = studs.iter().map(|x| x.end[2]).fold(0.0, f64::max);
        assert!(highest > 3.6 && highest < 4.3, "{highest}");
        let lowest = studs.iter().map(|x| x.end[2]).fold(9.0, f64::min);
        assert!(lowest < 2.9, "{lowest}");
        // Its top track breaks at the ridge: at least two pieces sloping.
        let tops: Vec<Member> = wall_members(&m, gable)
            .into_iter()
            .filter(|x| x.role == Role::TopTrack)
            .collect();
        let rises: Vec<(f64, f64, f64)> = tops
            .iter()
            .map(|t| (t.along[0], t.along[1], t.end[2] - t.start[2]))
            .collect();
        assert!(
            tops.len() >= 2 && tops.iter().all(|t| (t.end[2] - t.start[2]).abs() > 0.3),
            "{rises:?}"
        );
        // The floor in cassettes no wider than 2,4 m, with their joists.
        let cassettes = deck_panels(&m);
        let floors: Vec<&Cassette> = cassettes
            .iter()
            .filter(|c| c.mark.starts_with('F'))
            .collect();
        assert!(floors.len() >= 3, "{}", floors.len());
        assert!(
            floors.iter().all(|c| c.width <= CASSETTE_MAX + 0.05),
            "{floors:?}"
        );
        // The roof's rafter pairs are tied: trusses.
        let ties = roof_members(&m, roof)
            .into_iter()
            .filter(|x| x.role == Role::Tie)
            .count();
        assert!(ties >= 10, "{ties}");
    }

    #[test]
    fn curved_walls_are_framed_along_their_arc() {
        let mut m = framed_house(FrameMaterial::Steel);
        let level = m.levels()[0].id;
        let wt = m.walls().next().unwrap().wall_type;
        let w = m
            .add_wall(NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 20.0),
                end: Point2::new(8.0, 20.0),
                bulge: 0.4,
                reference: ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                top: WallTop::Unconnected,
            })
            .unwrap();
        let ms = wall_members(&m, w);
        let wall = m.wall(w).unwrap().clone();
        // Studs at the spacing along the arc, every one on it.
        let studs: Vec<&Member> = ms.iter().filter(|x| x.role == Role::Stud).collect();
        assert!(studs.len() as f64 > wall.length() / 0.6, "{}", studs.len());
        let arc = wall.arc().unwrap();
        for s in &studs {
            let r = Point2::new(s.start[0], s.start[1]).distance(arc.centre);
            assert!((r - arc.radius).abs() < 0.1, "{r} {}", arc.radius);
        }
        // The tracks are chords, stud to stud.
        let bottoms = ms.iter().filter(|x| x.role == Role::BottomTrack).count();
        assert!(bottoms > 10, "{bottoms}");
    }

    #[test]
    fn wide_holes_get_deeper_headers_and_cuts_are_plates() {
        let f = Framing::for_depth(FrameMaterial::Timber, 0.15);
        assert!(header_section(&f, 0.9, 1.0).depth <= f.stud.depth + 1e-9);
        let wide = header_section(&f, 2.4, 1.0);
        assert!(wide.depth >= 0.24 - 1e-9, "{}", wide.name);
        let steel = Framing::for_depth(FrameMaterial::Steel, 0.15);
        assert!(header_section(&steel, 3.0, 1.0).depth >= 0.25 - 1e-9);
        // A stud cut by a level plane: a C of three plates and two lips.
        let m = framed_house(FrameMaterial::Steel);
        let w = m.walls().next().unwrap().id;
        let stud = wall_members(&m, w)
            .into_iter()
            .find(|x| x.role == Role::Stud)
            .unwrap();
        let cut = member_cut(&stud, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert_eq!(cut.len(), 5);
        assert!(cut.iter().flatten().all(|p| (p[2] - 1.0).abs() < 1e-9));
        assert!(member_cut(&stud, [0.0, 0.0, 9.0], [0.0, 0.0, 1.0]).is_empty());
    }
}
