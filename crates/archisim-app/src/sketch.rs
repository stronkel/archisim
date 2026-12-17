//! The sketch of a slab's, a roof's or a terrain's contour, as Revit's
//! «Edit Boundary» (E4): the lines of its outline (and of a slab's holes)
//! are edited on their own — vertices moved, added and taken away, edges
//! moved parallel, the whole outline offset, an edge turned into an arc,
//! two edges trimmed or extended to meet — and nothing changes in the
//! model until the sketch is finished, in one step that can be undone;
//! cancelled, it leaves the element as it was.
//!
//! No interface here: `app/sketch_ui` draws it and takes the clicks.

use archisim_core::{
    signed_area, Model, ModelError, Point2, RoofId, SlabId, SurveyPoint, TerrainId,
};

/// What is being sketched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchTarget {
    Slab(SlabId),
    /// An urban surface (a square, a car park, a garden): its outline and
    /// its holes (tree pits, fountains, beds).
    Surface(archisim_core::SurfaceId),
    Roof(RoofId),
    Terrain(TerrainId),
    /// A platform (or a ramp) of a terrain, by its index (bloque Terreno).
    TerrainPad(TerrainId, usize),
    /// The zones a face looking up or down is divided in (G3: «Dividir
    /// cara»): the element and its face.
    Zones(crate::pick::Element, archisim_core::FaceRef),
    /// The zones a side of a wall is divided in, drawn in elevation (its
    /// coordinates: along the wall from its start, up from the level).
    WallFace(archisim_core::WallId, archisim_core::FaceSide),
    /// A wall's profile in elevation, as Revit's «Editar perfil»
    /// (coordinates along the wall from its start, up from its base).
    WallProfile(archisim_core::WallId),
    /// A street's axis: one open line, not a contour (U2).
    Road(archisim_core::RoadId),
    /// A street's kerbs and façade lines: open lines that become its
    /// changes of section (U2).
    RoadEdges(archisim_core::RoadId),
    /// The joints of a wall's layer of boards, drawn by hand on the face
    /// seen from outside (M20): loose lines, and the pieces they cut
    /// marked as an accent or on site.
    BoardFace(archisim_core::WallId, usize),
    /// The joints of a slab's or a ceiling's layer of boards, drawn by
    /// hand in plan: as `BoardFace`, in the plan's own coordinates.
    BoardPlan(archisim_core::PlanHost, usize),
    /// The loose pieces of a wall's light frame (studs, tracks, straps
    /// and plates put by hand), drawn on its elevation seen from outside:
    /// one line each, moved and stretched with the drawing orders.
    FramePieces(archisim_core::WallId),
    /// The whole light frame of a wall drawn face to face: every member
    /// laid out from its type (or drawn before) as a line on its
    /// elevation seen from outside; once accepted the wall's frame is
    /// what was drawn.
    Frame(archisim_core::WallId),
}

/// A contour being edited.
#[derive(Debug, Clone, PartialEq)]
pub struct Sketch {
    pub target: SketchTarget,
    /// The outline first, then a slab's holes; each closed.
    pub loops: Vec<Vec<Point2>>,
    /// A roof's slope on each edge of its outline (`None`: a gable).
    slopes: Vec<Option<f64>>,
    /// A terrain's boundary: the point each vertex was (none: a new one)
    /// and its height.
    terrain: Vec<(Option<usize>, f64)>,
    /// A face's zones as they were, with their paint (kept by the zones
    /// drawn again as they were).
    zones: Vec<(Vec<Point2>, Option<archisim_core::MaterialId>)>,
    /// A face standing up (a side of a column or a beam, a slab's edge):
    /// sketched in its own elevation.
    elevated: bool,
    /// A face composed by hand: what its pieces take, by a point inside
    /// each.
    pub marks: Vec<archisim_core::PieceMark>,
    /// Its open joint, m, if not its material's.
    pub joint: Option<f64>,
    /// A wall's loose frame pieces as they were: each line drawn again
    /// takes the kind of the one it is nearest to.
    pub pieces: Vec<archisim_core::LoosePiece>,
    /// The kind of the lines drawn new.
    pub new_kind: archisim_core::LooseKind,
}

/// Why a sketch cannot be finished or an operation done.
#[derive(Debug, Clone, PartialEq)]
pub enum SketchError {
    /// A loop would have fewer than three vertices.
    TooFew,
    /// The model refused it (a crossing outline, a hole outside…).
    Model(ModelError),
    /// The sketch lines do not close: where they are left open.
    Open(Vec<Point2>),
    /// A roof or a terrain takes one contour only.
    OneLoop,
    /// A street's axis is one line, from one end to the other.
    OneLine,
    /// No sketch lines at all.
    Empty,
}

impl std::fmt::Display for SketchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SketchError::TooFew => write!(f, "un contorno necesita al menos tres vértices"),
            SketchError::Model(e) => write!(f, "{e}"),
            SketchError::Open(at) => write!(
                f,
                "las líneas del boceto no se cierran ({} extremos sueltos, marcados en rojo)",
                at.len()
            ),
            SketchError::OneLoop => {
                write!(f, "aquí el boceto tiene que ser un solo contorno cerrado")
            }
            SketchError::OneLine => write!(
                f,
                "el eje de la calle tiene que ser una sola línea, de un extremo a otro, sin cerrarse"
            ),
            SketchError::Empty => write!(f, "el boceto no tiene líneas"),
        }
    }
}

impl Sketch {
    /// The sketch of an element's contour as it is now.
    pub fn of(model: &Model, target: SketchTarget) -> Option<Sketch> {
        let (loops, slopes, terrain) = match target {
            SketchTarget::Slab(id) => {
                let s = model.slab(id)?;
                let mut loops = vec![s.outline.clone()];
                loops.extend(s.holes.iter().cloned());
                (loops, Vec::new(), Vec::new())
            }
            SketchTarget::Surface(id) => {
                let s = model.surface(id)?;
                let mut loops = vec![s.outline.clone()];
                loops.extend(s.holes.iter().cloned());
                (loops, Vec::new(), Vec::new())
            }
            SketchTarget::Roof(id) => {
                let r = model.roof(id)?;
                (vec![r.outline.clone()], r.slopes.clone(), Vec::new())
            }
            SketchTarget::TerrainPad(id, i) => {
                let pad = model.terrain(id)?.pads.get(i)?;
                (vec![pad.outline.clone()], Vec::new(), Vec::new())
            }
            SketchTarget::Terrain(id) => {
                let t = model.terrain(id)?;
                // An edge drawn by hand is edited as it is.
                if let Some(o) = t.outline.clone().filter(|o| o.len() >= 3) {
                    return Some(Sketch {
                        target,
                        loops: vec![o],
                        slopes: Vec::new(),
                        terrain: Vec::new(),
                        zones: Vec::new(),
                        elevated: false,
                        marks: Vec::new(),
                        joint: None,
                        pieces: Vec::new(),
                        new_kind: archisim_core::LooseKind::Stud,
                    });
                }
                let ring = t.boundary();
                let outline = ring.iter().map(|&i| t.points[i].at).collect();
                let terrain = ring.iter().map(|&i| (Some(i), t.points[i].z)).collect();
                (vec![outline], Vec::new(), terrain)
            }
            SketchTarget::BoardFace(w, layer) => {
                model.wall(w)?;
                let (joints, marks, joint) = match model.board_face(w, layer) {
                    Some(f) => (f.joints.clone(), f.marks.clone(), f.joint),
                    None => (
                        archisim_geom::boards::rule_joints(model, w, layer),
                        Vec::new(),
                        None,
                    ),
                };
                return Some(Sketch {
                    target,
                    loops: joints.iter().map(|(a, b)| vec![*a, *b]).collect(),
                    slopes: Vec::new(),
                    terrain: Vec::new(),
                    zones: Vec::new(),
                    elevated: true,
                    marks,
                    joint,
                    pieces: Vec::new(),
                    new_kind: archisim_core::LooseKind::Stud,
                });
            }
            SketchTarget::FramePieces(w) | SketchTarget::Frame(w) => {
                model.type_framing(model.wall(w)?.wall_type.0)?;
                let edits = model.frame_edits(w).cloned().unwrap_or_default();
                let pieces = if matches!(target, SketchTarget::Frame(_)) && !edits.own {
                    frame_as_pieces(model, w)
                } else {
                    edits.pieces
                };
                return Some(Sketch {
                    target,
                    loops: pieces
                        .iter()
                        .map(|p| vec![Point2::new(p.from.0, p.from.1), Point2::new(p.to.0, p.to.1)])
                        .collect(),
                    slopes: Vec::new(),
                    terrain: Vec::new(),
                    zones: Vec::new(),
                    elevated: true,
                    marks: Vec::new(),
                    joint: None,
                    pieces,
                    new_kind: archisim_core::LooseKind::Stud,
                });
            }
            SketchTarget::BoardPlan(host, layer) => {
                model.plan_host_layers(host)?.get(layer)?;
                // Started from the joints of its material's rule.
                let (joints, marks, joint) = match model.board_plan(host, layer) {
                    Some(f) => (f.joints.clone(), f.marks.clone(), f.joint),
                    None => (
                        archisim_geom::boards::plan_rule_joints(model, host, layer),
                        Vec::new(),
                        None,
                    ),
                };
                return Some(Sketch {
                    target,
                    loops: joints.iter().map(|(a, b)| vec![*a, *b]).collect(),
                    slopes: Vec::new(),
                    terrain: Vec::new(),
                    zones: Vec::new(),
                    elevated: false,
                    marks,
                    joint,
                    pieces: Vec::new(),
                    new_kind: archisim_core::LooseKind::Stud,
                });
            }
            SketchTarget::WallFace(w, side) => {
                model.wall(w)?;
                let zones: Vec<_> = model
                    .paint_zones()
                    .filter(|z| z.wall == w && z.side == side)
                    .map(|z| (z.outline.clone(), Some(z.material)))
                    .collect();
                return Some(Sketch {
                    target,
                    loops: zones.iter().map(|z| z.0.clone()).collect(),
                    slopes: Vec::new(),
                    terrain: Vec::new(),
                    zones,
                    elevated: true,
                    marks: Vec::new(),
                    joint: None,
                    pieces: Vec::new(),
                    new_kind: archisim_core::LooseKind::Stud,
                });
            }
            SketchTarget::Road(id) => {
                let r = model.road(id)?;
                (vec![r.axis.clone()], Vec::new(), Vec::new())
            }
            SketchTarget::RoadEdges(id) => {
                let r = model.road(id)?;
                let lines = r.edges().lines();
                if lines.is_empty() {
                    return None;
                }
                (lines, Vec::new(), Vec::new())
            }
            SketchTarget::WallProfile(w) => {
                let wall = model.wall(w)?;
                if wall.is_curved() {
                    return None;
                }
                let p = wall.profile.clone().unwrap_or_else(|| {
                    archisim_core::WallProfile::rectangle(wall.length(), wall.height)
                });
                let mut loops = vec![p.outline];
                loops.extend(p.holes);
                (loops, Vec::new(), Vec::new())
            }
            SketchTarget::Zones(e, face) => {
                let id = zone_element(e)?;
                let zones: Vec<_> = model
                    .face_zones()
                    .filter(|z| z.element == id && z.face == face)
                    .map(|z| (z.outline.clone(), z.material))
                    .collect();
                return Some(Sketch {
                    target,
                    loops: zones.iter().map(|z| z.0.clone()).collect(),
                    slopes: Vec::new(),
                    terrain: Vec::new(),
                    zones,
                    elevated: !model.zone_in_plan(id, face),
                    marks: Vec::new(),
                    joint: None,
                    pieces: Vec::new(),
                    new_kind: archisim_core::LooseKind::Stud,
                });
            }
        };
        let elevated = matches!(target, SketchTarget::WallProfile(_));
        Some(Sketch {
            target,
            loops,
            slopes,
            terrain,
            zones: Vec::new(),
            elevated,
            marks: Vec::new(),
            joint: None,
            pieces: Vec::new(),
            new_kind: archisim_core::LooseKind::Stud,
        })
    }

    /// Whether the sketch can have holes (a slab's).
    pub fn takes_holes(&self) -> bool {
        matches!(
            self.target,
            SketchTarget::Slab(_)
                | SketchTarget::Surface(_)
                | SketchTarget::Zones(..)
                | SketchTarget::WallFace(..)
                | SketchTarget::WallProfile(_)
        )
    }

    /// Whether it is drawn in elevation, on a view of its own: a wall's
    /// face or profile.
    pub fn in_elevation(&self) -> bool {
        self.elevated
    }

    /// Whether it is one open line (a street's axis) and not contours.
    pub fn is_open(&self) -> bool {
        matches!(
            self.target,
            SketchTarget::Road(_)
                | SketchTarget::RoadEdges(_)
                | SketchTarget::BoardFace(..)
                | SketchTarget::BoardPlan(..)
                | SketchTarget::FramePieces(_)
                | SketchTarget::Frame(_)
        )
    }

    /// Whether it is a wall's loose frame pieces, one line each.
    pub fn is_loose(&self) -> bool {
        matches!(
            self.target,
            SketchTarget::FramePieces(_) | SketchTarget::Frame(_)
        )
    }

    /// Whether it is loose joint lines, any number of them (a face
    /// composed by hand).
    pub fn is_joints(&self) -> bool {
        matches!(
            self.target,
            SketchTarget::BoardFace(..) | SketchTarget::BoardPlan(..)
        )
    }

    /// Whether its loops are zones, any number of them, none needed.
    pub fn is_zones(&self) -> bool {
        matches!(
            self.target,
            SketchTarget::Zones(..) | SketchTarget::WallFace(..)
        )
    }

    /// Puts the sketch into the model: the element's contour as sketched.
    /// The model checks it (a crossing outline, a hole outside the slab).
    pub fn apply(&self, m: &mut Model) -> Result<(), SketchError> {
        if let SketchTarget::FramePieces(w) | SketchTarget::Frame(w) = self.target {
            let lines: Vec<(Point2, Point2)> = self
                .loops
                .iter()
                .flat_map(|l| l.windows(2).map(|p| (p[0], p[1])).collect::<Vec<_>>())
                .filter(|(a, b)| a.distance(*b) > 0.02)
                .collect();
            let mut edits = m.frame_edits(w).cloned().unwrap_or_default();
            edits.pieces = loose_pieces(&lines, &self.pieces, self.new_kind);
            if matches!(self.target, SketchTarget::Frame(_)) {
                edits.own = true;
            }
            return m.set_frame_edits(w, edits).map_err(SketchError::Model);
        }
        if let SketchTarget::BoardFace(w, layer) = self.target {
            let joints: Vec<(Point2, Point2)> = self
                .loops
                .iter()
                .flat_map(|l| l.windows(2).map(|p| (p[0], p[1])).collect::<Vec<_>>())
                .filter(|(a, b)| a.distance(*b) > 1e-4)
                .collect();
            let face = archisim_core::BoardFace {
                wall: w,
                layer,
                joints,
                marks: self.marks.clone(),
                joint: self.joint,
            };
            return m
                .set_board_face(w, layer, Some(face))
                .map_err(SketchError::Model);
        }
        if let SketchTarget::BoardPlan(host, layer) = self.target {
            let joints: Vec<(Point2, Point2)> = self
                .loops
                .iter()
                .flat_map(|l| l.windows(2).map(|p| (p[0], p[1])).collect::<Vec<_>>())
                .filter(|(a, b)| a.distance(*b) > 1e-4)
                .collect();
            let face = archisim_core::BoardPlan {
                host,
                layer,
                joints,
                marks: self.marks.clone(),
                joint: self.joint,
            };
            return m
                .set_board_plan(host, layer, Some(face))
                .map_err(SketchError::Model);
        }
        if let SketchTarget::RoadEdges(id) = self.target {
            let r = m
                .road(id)
                .ok_or(SketchError::Model(ModelError::UnknownElement(id.0)))?;
            let edges = r.edges_of(self.loops.clone());
            let changes = r.changes_from_edges(&edges);
            return m
                .edit_road(id, |r| r.changes = changes)
                .map_err(SketchError::Model);
        }
        if let SketchTarget::Road(id) = self.target {
            let axis = self.loops.first().cloned().unwrap_or_default();
            if axis.len() < 2 {
                return Err(SketchError::TooFew);
            }
            return m
                .edit_road(id, |r| r.axis = axis)
                .map_err(SketchError::Model);
        }
        if self.loops.iter().any(|l| l.len() < 3) {
            return Err(SketchError::TooFew);
        }
        if let SketchTarget::WallFace(w, side) = self.target {
            // A new zone shows what the face shows until it is painted.
            let shown = m
                .face_paint(w.0, archisim_core::FaceRef::Wall(side))
                .or_else(|| {
                    let wall = m.wall(w)?;
                    let t = m.wall_type(wall.wall_type)?;
                    match side {
                        archisim_core::FaceSide::Exterior => t.layers.first(),
                        archisim_core::FaceSide::Interior => t.layers.last(),
                    }
                    .map(|l| l.material)
                });
            m.clear_paint_zones(w, side);
            for lp in &self.loops {
                let paint = self
                    .zones
                    .iter()
                    .find(|(o, _)| same_loop(o, lp))
                    .and_then(|z| z.1)
                    .or(shown);
                m.set_paint_zone(w, side, lp.clone(), paint)
                    .map_err(SketchError::Model)?;
            }
            return Ok(());
        }
        if let SketchTarget::WallProfile(w) = self.target {
            let profile = archisim_core::WallProfile {
                outline: self.loops[0].clone(),
                holes: self.loops[1..].to_vec(),
            };
            m.set_wall_profile(w, Some(profile))
                .map_err(SketchError::Model)?;
            return Ok(());
        }
        if let SketchTarget::Zones(e, face) = self.target {
            let id = zone_element(e).ok_or(SketchError::Empty)?;
            m.clear_face_zones(id, face);
            for lp in &self.loops {
                // A zone drawn as it was keeps its paint.
                let paint = self
                    .zones
                    .iter()
                    .find(|(o, _)| same_loop(o, lp))
                    .and_then(|z| z.1);
                m.set_face_zone(id, face, lp.clone(), paint)
                    .map_err(SketchError::Model)?;
            }
            return Ok(());
        }
        let outline = self.loops[0].clone();
        match self.target {
            SketchTarget::Slab(id) => {
                m.set_slab_holes(id, Vec::new())
                    .map_err(SketchError::Model)?;
                m.set_slab_outline(id, outline)
                    .map_err(SketchError::Model)?;
                m.set_slab_holes(id, self.loops[1..].to_vec())
                    .map_err(SketchError::Model)?;
            }
            SketchTarget::Surface(id) => {
                let ccw = |mut l: Vec<Point2>| {
                    if signed_area(&l) < 0.0 {
                        l.reverse();
                    }
                    l
                };
                let holes: Vec<Vec<Point2>> = self.loops[1..].iter().cloned().map(ccw).collect();
                let outline = ccw(outline);
                m.edit_surface(id, |x| {
                    x.outline = outline;
                    x.holes = holes;
                })
                .map_err(SketchError::Model)?;
            }
            SketchTarget::Roof(id) => {
                let mut slopes = self.slopes.clone();
                slopes.resize(outline.len(), slopes.last().copied().flatten());
                // The model keeps outlines counter-clockwise; the slopes go
                // with their edges.
                let (outline, slopes) = if signed_area(&outline) < 0.0 {
                    let n = outline.len();
                    let rev: Vec<Point2> = outline.iter().rev().copied().collect();
                    // Edge k of the reversed outline is edge n-2-k of the
                    // original (taken the other way).
                    let s = (0..n).map(|k| slopes[(2 * n - 2 - k) % n]).collect();
                    (rev, s)
                } else {
                    (outline, slopes)
                };
                m.edit_roof(id, |r| {
                    r.outline = outline;
                    r.slopes = slopes;
                })
                .map_err(SketchError::Model)?;
            }
            SketchTarget::Zones(..)
            | SketchTarget::WallFace(..)
            | SketchTarget::WallProfile(_)
            | SketchTarget::BoardFace(..)
            | SketchTarget::BoardPlan(..)
            | SketchTarget::FramePieces(_)
            | SketchTarget::Frame(_)
            | SketchTarget::Road(_)
            | SketchTarget::RoadEdges(_) => {}
            SketchTarget::TerrainPad(id, i) => {
                // Graded again for its new outline.
                m.edit_terrain(id, |t| {
                    let mut pads = t.pads.clone();
                    if let Some(p) = pads.get_mut(i) {
                        p.outline = outline;
                    }
                    t.set_pads(pads);
                })
                .map_err(SketchError::Model)?;
            }
            SketchTarget::Terrain(id) if self.terrain.is_empty() => {
                // An edge drawn by hand (E5): the terrain takes the new one.
                m.edit_terrain(id, |t| t.set_outline(outline))
                    .map_err(SketchError::Model)?;
            }
            SketchTarget::Terrain(id) => {
                let t = m
                    .terrain(id)
                    .ok_or(SketchError::Model(ModelError::UnknownTerrain(id)))?;
                let mut points = t.points.clone();
                let mut lines = t.lines.clone();
                let kept: Vec<usize> = self.terrain.iter().filter_map(|v| v.0).collect();
                // The boundary points taken away, the highest first.
                let mut gone: Vec<usize> = t
                    .boundary()
                    .into_iter()
                    .filter(|i| !kept.contains(i))
                    .collect();
                // Those kept, moved; the new ones, added.
                for (p, (old, z)) in outline.iter().zip(&self.terrain) {
                    match old {
                        Some(i) => points[*i] = SurveyPoint { at: *p, z: *z },
                        None => points.push(SurveyPoint { at: *p, z: *z }),
                    }
                }
                gone.sort_unstable_by(|a, b| b.cmp(a));
                for g in gone {
                    points.remove(g);
                    lines.retain(|l| !l.contains(&g));
                    for l in &mut lines {
                        for i in l.iter_mut() {
                            if *i > g {
                                *i -= 1;
                            }
                        }
                    }
                }
                m.edit_terrain(id, |t| {
                    t.points = points;
                    t.lines = lines;
                })
                .map_err(SketchError::Model)?;
            }
        }
        Ok(())
    }
}

/// How close two ends have to be to be joined (metres).
pub const JOIN: f64 = 0.002;

/// The closed contours made by sketch lines (straight or arcs, as `Seg`):
/// each one as a polygon, the arcs in short chords. Lines whose ends meet
/// no other, or three at one point, are not a contour: their ends come
/// back as the error.
pub fn loops_from_segs(segs: &[archisim_draft::Seg]) -> Result<Vec<Vec<Point2>>, SketchError> {
    let tol = 0.005;
    let mut loops = Vec::new();
    let mut open: Vec<&archisim_draft::Seg> = Vec::new();
    for s in segs {
        if s.is_full_circle() {
            let mut pts = s.tessellate(tol);
            pts.pop();
            loops.push(pts);
        } else if s.length() > 1e-6 {
            open.push(s);
        }
    }
    // Ends: (segment, at its end?) → the one point they share.
    let ends: Vec<Point2> = open.iter().flat_map(|s| [s.start(), s.end()]).collect();
    let partner = |k: usize| -> Vec<usize> {
        (0..ends.len())
            .filter(|&j| j != k && j / 2 != k / 2 && ends[j].distance(ends[k]) < JOIN)
            .collect()
    };
    let bad: Vec<Point2> = (0..ends.len())
        .filter(|&k| partner(k).len() != 1)
        .map(|k| ends[k])
        .collect();
    if !bad.is_empty() {
        return Err(SketchError::Open(bad));
    }
    let mut used = vec![false; open.len()];
    for first in 0..open.len() {
        if used[first] {
            continue;
        }
        let mut pts: Vec<Point2> = Vec::new();
        let mut i = first;
        let mut forward = true;
        loop {
            used[i] = true;
            let s = if forward {
                *open[i]
            } else {
                open[i].reversed()
            };
            let mut t = s.tessellate(tol);
            if !pts.is_empty() {
                t.remove(0);
            }
            pts.extend(t);
            // The end it reaches, and the segment that starts there.
            let at = if forward { 2 * i + 1 } else { 2 * i };
            let next = partner(at)[0];
            let j = next / 2;
            if j == first {
                break;
            }
            if used[j] {
                return Err(SketchError::Open(vec![ends[at]]));
            }
            forward = next % 2 == 0;
            i = j;
        }
        pts.pop();
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    if loops.is_empty() {
        return Err(SketchError::Empty);
    }
    Ok(loops)
}

/// The open lines made by sketch lines (a street's axis, its kerbs and
/// façade lines): each one's points from one free end to the other, the
/// arcs in short chords. Branches (three ends at a point) come back as
/// `Open` with where they are; a closed ring as `OneLine`.
pub fn chains_from_segs(segs: &[archisim_draft::Seg]) -> Result<Vec<Vec<Point2>>, SketchError> {
    let tol = 0.05;
    let open: Vec<&archisim_draft::Seg> = segs.iter().filter(|s| s.length() > 1e-6).collect();
    if open.is_empty() {
        return Err(SketchError::Empty);
    }
    let ends: Vec<Point2> = open.iter().flat_map(|s| [s.start(), s.end()]).collect();
    let partner = |k: usize| -> Vec<usize> {
        (0..ends.len())
            .filter(|&j| j != k && j / 2 != k / 2 && ends[j].distance(ends[k]) < JOIN)
            .collect()
    };
    let branches: Vec<Point2> = (0..ends.len())
        .filter(|&k| partner(k).len() > 1)
        .map(|k| ends[k])
        .collect();
    if !branches.is_empty() {
        return Err(SketchError::Open(branches));
    }
    let mut used = vec![false; open.len()];
    let mut out = Vec::new();
    for first in (0..ends.len()).filter(|&k| partner(k).is_empty()) {
        if used[first / 2] {
            continue;
        }
        let mut pts: Vec<Point2> = Vec::new();
        let mut k = first;
        loop {
            let i = k / 2;
            used[i] = true;
            let forward = k.is_multiple_of(2);
            let s = if forward {
                *open[i]
            } else {
                open[i].reversed()
            };
            let mut t = s.tessellate(tol);
            if !pts.is_empty() {
                t.remove(0);
            }
            pts.extend(t);
            let at = if forward { 2 * i + 1 } else { 2 * i };
            match partner(at).first() {
                Some(&next) if !used[next / 2] => k = next,
                _ => break,
            }
        }
        out.push(pts);
    }
    // What is left closes on itself.
    if used.iter().any(|u| !u) {
        return Err(SketchError::OneLine);
    }
    Ok(out)
}

/// The one open line made by sketch lines (a street's axis).
pub fn chain_from_segs(segs: &[archisim_draft::Seg]) -> Result<Vec<Point2>, SketchError> {
    let mut c = chains_from_segs(segs)?;
    if c.len() != 1 {
        return Err(SketchError::OneLine);
    }
    Ok(c.remove(0))
}

impl Sketch {
    /// The same element with new contours from sketch lines: a slab's
    /// largest is its outline and the rest its holes; a roof keeps the
    /// slope of each edge that lies on one of its old edges (the new ones
    /// take the nearest's); a terrain keeps the points it had where a
    /// vertex still is, and the new ones take the height of the nearest.
    pub fn with_loops(&self, mut loops: Vec<Vec<Point2>>) -> Result<Sketch, SketchError> {
        if self.is_joints() || self.is_loose() {
            let mut out = self.clone();
            out.loops = loops;
            return Ok(out);
        }
        if matches!(self.target, SketchTarget::RoadEdges(_)) {
            if loops.is_empty() || loops.len() > 4 {
                return Err(SketchError::OneLine);
            }
            let mut out = self.clone();
            out.loops = loops;
            return Ok(out);
        }
        if self.is_open() {
            if loops.len() != 1 {
                return Err(SketchError::OneLine);
            }
            let mut out = self.clone();
            out.loops = loops;
            return Ok(out);
        }
        loops.sort_by(|a, b| signed_area(b).abs().total_cmp(&signed_area(a).abs()));
        if self.is_zones() {
            let mut out = self.clone();
            out.loops = loops;
            return Ok(out);
        }
        if !self.takes_holes() && loops.len() != 1 {
            return Err(SketchError::OneLoop);
        }
        let mut out = self.clone();
        let old = self.loops[0].clone();
        let n_old = old.len();
        if matches!(self.target, SketchTarget::Roof(_)) {
            let lp = &loops[0];
            let n = lp.len();
            out.slopes = (0..n)
                .map(|i| {
                    let (a, b) = (lp[i], lp[(i + 1) % n]);
                    let mid = a + (b - a) * 0.5;
                    let best = (0..n_old).min_by(|&x, &y| {
                        let d = |k: usize| {
                            let (p, q) = (old[k], old[(k + 1) % n_old]);
                            segment_distance(mid, p, q)
                                + segment_distance(a, p, q)
                                + segment_distance(b, p, q)
                        };
                        d(x).total_cmp(&d(y))
                    });
                    best.and_then(|k| self.slopes.get(k).copied().flatten())
                })
                .collect();
        }
        if matches!(self.target, SketchTarget::Terrain(_)) && !self.terrain.is_empty() {
            out.terrain = loops[0]
                .iter()
                .map(|p| {
                    let near = (0..n_old)
                        .min_by(|&x, &y| old[x].distance(*p).total_cmp(&old[y].distance(*p)));
                    match near {
                        Some(k) if old[k].distance(*p) < JOIN => self.terrain[k],
                        Some(k) => (None, self.terrain[k].1),
                        None => (None, 0.0),
                    }
                })
                .collect();
        }
        out.loops = loops;
        Ok(out)
    }

    /// The element whose contour it is.
    pub fn element(&self) -> crate::pick::Element {
        match self.target {
            SketchTarget::Slab(id) => crate::pick::Element::Slab(id),
            SketchTarget::Surface(id) => crate::pick::Element::Surface(id),
            SketchTarget::Roof(id) => crate::pick::Element::Roof(id),
            SketchTarget::Terrain(id) | SketchTarget::TerrainPad(id, _) => {
                crate::pick::Element::Terrain(id)
            }
            SketchTarget::Zones(e, _) => e,
            SketchTarget::WallFace(w, _)
            | SketchTarget::WallProfile(w)
            | SketchTarget::BoardFace(w, _)
            | SketchTarget::FramePieces(w)
            | SketchTarget::Frame(w) => crate::pick::Element::Wall(w),
            SketchTarget::Road(id) | SketchTarget::RoadEdges(id) => crate::pick::Element::Road(id),
            SketchTarget::BoardPlan(archisim_core::PlanHost::Slab(id), _) => {
                crate::pick::Element::Slab(id)
            }
            SketchTarget::BoardPlan(archisim_core::PlanHost::Ceiling(id), _) => {
                crate::pick::Element::Ceiling(id)
            }
        }
    }
}

/// The id of an element whose faces are divided.
fn zone_element(e: crate::pick::Element) -> Option<u64> {
    use crate::pick::Element;
    match e {
        Element::Slab(id) => Some(id.0),
        Element::Footing(id) => Some(id.0),
        Element::Column(id) => Some(id.0),
        Element::Beam(id) => Some(id.0),
        Element::Roof(id) => Some(id.0),
        _ => None,
    }
}

/// Whether two loops are the same corners, wherever they start and either
/// way round.
fn same_loop(a: &[Point2], b: &[Point2]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let n = a.len();
    let Some(k) = b.iter().position(|q| q.distance(a[0]) < JOIN) else {
        return false;
    };
    let fwd = (0..n).all(|i| a[i].distance(b[(k + i) % n]) < JOIN);
    let back = (0..n).all(|i| a[i].distance(b[(k + n - i) % n]) < JOIN);
    fwd || back
}

fn segment_distance(p: Point2, a: Point2, b: Point2) -> f64 {
    let ab = b - a;
    let len2 = ab.dot(ab);
    if len2 < 1e-18 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// The loose frame pieces of the lines of a sketch: each line takes the
/// kind of the piece it was (the nearest by its ends, either way round,
/// each piece once), and the lines left over, `new_kind`.
/// A wall's frame as laid out (from its type and its changes) as loose
/// pieces on its elevation: the studs and diagonals as profiles like the
/// studs, tracks, noggins and headers like the tracks, the straps and
/// gussets flat, each by its axis along the wall and up from its base.
pub fn frame_as_pieces(m: &Model, w: archisim_core::WallId) -> Vec<archisim_core::LoosePiece> {
    use archisim_core::LooseKind;
    use archisim_geom::framing::Role;
    let Some(wall) = m.wall(w) else {
        return Vec::new();
    };
    let base = m.level(wall.level).map_or(0.0, |l| l.elevation) + wall.base_offset;
    archisim_geom::framing::wall_members(m, w)
        .into_iter()
        .filter_map(|x| {
            let kind = match x.role {
                Role::BottomTrack
                | Role::TopTrack
                | Role::TopPlate
                | Role::Header
                | Role::SillTrack
                | Role::Noggin
                | Role::Blocking => LooseKind::Track,
                Role::Strap | Role::Brace => LooseKind::Strap,
                Role::Gusset => LooseKind::Plate,
                _ => LooseKind::Stud,
            };
            let from = (x.along[0], x.start[2] - base);
            let to = (x.along[1], x.end[2] - base);
            ((from.0 - to.0).hypot(from.1 - to.1) > 0.02).then_some(archisim_core::LoosePiece {
                kind,
                from,
                to,
            })
        })
        .collect()
}

pub fn loose_pieces(
    lines: &[(Point2, Point2)],
    was: &[archisim_core::LoosePiece],
    new_kind: archisim_core::LooseKind,
) -> Vec<archisim_core::LoosePiece> {
    let cost = |l: &(Point2, Point2), p: &archisim_core::LoosePiece| {
        let (a, b) = (Point2::new(p.from.0, p.from.1), Point2::new(p.to.0, p.to.1));
        (l.0.distance(a) + l.1.distance(b)).min(l.0.distance(b) + l.1.distance(a))
    };
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        for (j, p) in was.iter().enumerate() {
            pairs.push((cost(l, p), i, j));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut kind: Vec<Option<archisim_core::LooseKind>> = vec![None; lines.len()];
    let mut used = vec![false; was.len()];
    for (_, i, j) in pairs {
        if kind[i].is_none() && !used[j] {
            kind[i] = Some(was[j].kind);
            used[j] = true;
        }
    }
    lines
        .iter()
        .zip(kind)
        .map(|((a, b), k)| archisim_core::LoosePiece {
            // A new line lying flat is a track, unless another kind is
            // asked for.
            kind: k.unwrap_or(
                if new_kind == archisim_core::LooseKind::Stud
                    && (b.y - a.y).abs() < 0.01
                    && (b.x - a.x).abs() > 0.05
                {
                    archisim_core::LooseKind::Track
                } else {
                    new_kind
                },
            ),
            from: (a.x, a.y),
            to: (b.x, b.y),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{CutPattern, NewSlab};

    fn p(x: f64, y: f64) -> Point2 {
        Point2::new(x, y)
    }

    fn slab_model() -> (Model, SlabId) {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let mat = m.add_material("HA", "concrete", [200, 200, 200], CutPattern::Solid);
        let t = m
            .add_slab_type(
                "Losa",
                archisim_core::SlabFunction::Floor,
                vec![archisim_core::Layer {
                    material: mat,
                    thickness: 0.25,
                    function: archisim_core::LayerFunction::Structure,
                }],
            )
            .unwrap();
        let id = m
            .add_slab(NewSlab {
                slab_type: t,
                level: l,
                outline: vec![p(0.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(0.0, 4.0)],
                top_offset: 0.0,
            })
            .unwrap();
        (m, id)
    }

    fn line(a: Point2, b: Point2) -> archisim_draft::Seg {
        archisim_draft::Seg::from_bulge(a, b, 0.0)
    }

    /// Loose lines in any order and direction close into contours; the
    /// largest is the slab's outline and the one inside it a hole; nothing
    /// changes until it is applied.
    #[test]
    fn sketch_lines_make_the_contours() {
        let (mut m, id) = slab_model();
        let s = Sketch::of(&m, SketchTarget::Slab(id)).unwrap();
        // An L outline (one edge drawn backwards, one an arc) and a square
        // hole.
        let segs = vec![
            line(p(0.0, 0.0), p(7.0, 0.0)),
            line(p(7.0, 3.0), p(7.0, 0.0)),
            archisim_draft::Seg::from_bulge(p(7.0, 3.0), p(4.0, 3.0), 0.2),
            line(p(4.0, 3.0), p(4.0, 5.0)),
            line(p(4.0, 5.0), p(0.0, 5.0)),
            line(p(0.0, 5.0), p(0.0, 0.0)),
            line(p(1.0, 1.0), p(2.0, 1.0)),
            line(p(2.0, 1.0), p(2.0, 2.0)),
            line(p(2.0, 2.0), p(1.0, 2.0)),
            line(p(1.0, 2.0), p(1.0, 1.0)),
        ];
        let loops = loops_from_segs(&segs).unwrap();
        assert_eq!(loops.len(), 2);
        let s = s.with_loops(loops).unwrap();
        assert!(s.loops[0].len() > 6, "the arc in chords");
        assert_eq!(s.loops[1].len(), 4);
        assert_eq!(m.slab(id).unwrap().outline.len(), 4);
        s.apply(&mut m).unwrap();
        let slab = m.slab(id).unwrap();
        assert!(slab.outline.len() > 6);
        assert_eq!(slab.holes.len(), 1);
        // A square with a tree pit, the same way (remates del territorio).
        let level = m.levels()[0].id;
        let mat = m.materials().next().unwrap().id;
        let sq = m
            .add_surface(archisim_core::NewSurface {
                name: "Plaza".into(),
                level,
                kind: archisim_core::SurfaceKind::Square,
                outline: vec![p(10.0, 0.0), p(20.0, 0.0), p(20.0, 10.0), p(10.0, 10.0)],
                material: mat,
                edge_material: mat,
            })
            .unwrap();
        let ss = Sketch::of(&m, SketchTarget::Surface(sq)).unwrap();
        assert!(ss.takes_holes());
        let segs = vec![
            line(p(10.0, 0.0), p(20.0, 0.0)),
            line(p(20.0, 0.0), p(20.0, 10.0)),
            line(p(20.0, 10.0), p(10.0, 10.0)),
            line(p(10.0, 10.0), p(10.0, 0.0)),
            line(p(14.0, 4.0), p(16.0, 4.0)),
            line(p(16.0, 4.0), p(16.0, 6.0)),
            line(p(16.0, 6.0), p(14.0, 6.0)),
            line(p(14.0, 6.0), p(14.0, 4.0)),
        ];
        let ss = ss.with_loops(loops_from_segs(&segs).unwrap()).unwrap();
        ss.apply(&mut m).unwrap();
        assert_eq!(m.surface(sq).unwrap().holes.len(), 1);
        // An open line: its ends come back.
        let open = vec![
            line(p(0.0, 0.0), p(5.0, 0.0)),
            line(p(5.0, 0.0), p(5.0, 4.0)),
        ];
        match loops_from_segs(&open) {
            Err(SketchError::Open(at)) => assert_eq!(at.len(), 2),
            other => panic!("{other:?}"),
        }
        // A circle is a contour on its own.
        let circle = archisim_draft::shape_segs(&archisim_core::Shape::Circle {
            centre: p(3.0, 2.0),
            radius: 1.0,
        });
        assert_eq!(loops_from_segs(&circle).unwrap().len(), 1);
        // A hole outside is refused, and the slab stays as it was.
        let before = m.clone();
        let mut bad = Sketch::of(&m, SketchTarget::Slab(id)).unwrap();
        bad.loops
            .push(vec![p(20.0, 20.0), p(21.0, 20.0), p(21.0, 21.0)]);
        assert!(matches!(
            bad.apply(&mut m.clone()),
            Err(SketchError::Model(_))
        ));
        assert_eq!(m, before);
    }

    /// A roof keeps the slope of each edge on an old one; the new edges
    /// take the nearest's. It takes one contour only.
    #[test]
    fn a_street_axis_is_one_open_line() {
        let segs = vec![
            line(p(10.0, 0.0), p(10.0, 10.0)),
            line(p(0.0, 0.0), p(10.0, 0.0)),
        ];
        let chain = chain_from_segs(&segs).unwrap();
        assert_eq!(chain.len(), 3);
        assert!(chain[1].distance(p(10.0, 0.0)) < 1e-9);
        // Closed, or two lines: not an axis.
        let ring = vec![
            line(p(0.0, 0.0), p(10.0, 0.0)),
            line(p(10.0, 0.0), p(10.0, 10.0)),
            line(p(10.0, 10.0), p(0.0, 0.0)),
        ];
        assert_eq!(chain_from_segs(&ring), Err(SketchError::OneLine));
        let apart = vec![
            line(p(0.0, 0.0), p(1.0, 0.0)),
            line(p(5.0, 0.0), p(6.0, 0.0)),
        ];
        assert_eq!(chain_from_segs(&apart), Err(SketchError::OneLine));
        // Three ends at a point: where it branches.
        let tee = vec![
            line(p(0.0, 0.0), p(5.0, 0.0)),
            line(p(5.0, 0.0), p(10.0, 0.0)),
            line(p(5.0, 0.0), p(5.0, 5.0)),
        ];
        assert!(matches!(chain_from_segs(&tee), Err(SketchError::Open(_))));
    }

    #[test]
    fn a_roof_keeps_its_slopes() {
        let s = Sketch {
            target: SketchTarget::Roof(RoofId(1)),
            loops: vec![vec![p(0.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(0.0, 4.0)]],
            slopes: vec![Some(0.5), None, Some(0.5), None],
            terrain: Vec::new(),
            zones: Vec::new(),
            elevated: false,
            marks: Vec::new(),
            joint: None,
            pieces: Vec::new(),
            new_kind: archisim_core::LooseKind::Stud,
        };
        // The east edge split in two.
        let r = s
            .with_loops(vec![vec![
                p(0.0, 0.0),
                p(6.0, 0.0),
                p(6.0, 2.0),
                p(6.0, 4.0),
                p(0.0, 4.0),
            ]])
            .unwrap();
        assert_eq!(r.slopes, vec![Some(0.5), None, None, Some(0.5), None]);
        assert_eq!(
            s.with_loops(vec![s.loops[0].clone(), s.loops[0].clone()]),
            Err(SketchError::OneLoop)
        );
    }
}
