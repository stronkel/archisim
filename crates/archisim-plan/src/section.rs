//! Sections and elevations, drawn from the same 3D solids as the 3D view
//! and the IFC.
//!
//! - **Cut**: where the section's vertical plane crosses a solid, its cut
//!   is filled with the material's colour and hatch (the poché), outlined
//!   with the heavy cut line; where two layers of a wall or slab meet
//!   inside the cut, a thin line, as in plan.
//! - **Beyond**: what the section sees beyond its plane, up to its depth,
//!   is drawn with its visible edges only (hidden lines removed): faces are
//!   painted far to near, each white with the edges of its solid that are
//!   corners (not the diagonals of the triangles), so nearer faces cover
//!   what lies behind them.
//! - **Levels**: a thin dash-dot line at each level, with its name and
//!   elevation, as is usual in Spanish sections.
//!
//! Coordinates of the drawing: `x` along the section line from its start,
//! `y` the height above project zero (metres), so an elevation can be
//! measured like a plan.

use std::collections::HashMap;
use std::fmt::Write as _;

use archisim_core::{MaterialId, Model, NewSection, Point2, SectionKind, SectionLine};
use archisim_geom::solid::{model_solids, SolidOwner, P3};

use crate::lettering::{text_path, Align};
use crate::{annotate, fill_cut, num, path, pens, pt, PlanOptions, INK, TEXT_SIZE};

/// What a section draws, worked out once for a model and a section line;
/// [`render_section`] writes it to SVG for any view of it.
#[derive(Debug, Clone, Default)]
pub struct SectionDrawing {
    /// Cut pieces: material, the loops of its cut, and for each loop which
    /// of its edges are faces of the element (heavy) or joins between
    /// layers (thin).
    cuts: Vec<CutPiece>,
    /// Faces beyond the cut, far to near.
    faces: Vec<Face>,
    /// Levels: name and elevation.
    levels: Vec<(String, f64)>,
    /// Height dimensions: the points measured (vertical, along x = the
    /// first point's) and where the dimension line goes (x).
    heights: Vec<(Vec<Point2>, f64)>,
    /// Grid lines it crosses: distance along its line and name.
    grids: Vec<(f64, String)>,
    /// Lines drawn over the cut at a fine scale: the bed joints of the
    /// brick cut (E17).
    fine_lines: Vec<(Point2, Point2)>,
    /// The bars of the elements cut, at a fine scale (E17): the element,
    /// the bars cut (centre and radius) and those seen along the cut.
    rebar: Vec<RebarCut>,
    /// The members of the light frames cut, at a fine scale: the element
    /// and the outline of each plate.
    frames: Vec<(SolidOwner, Vec<Vec<Point2>>)>,
    /// The pipes and ducts the section cuts.
    services: Vec<ServiceCut>,
    pub lo: Point2,
    pub hi: Point2,
    pub title: String,
    /// The section or elevation it draws (its lines, texts and dimensions
    /// go over it).
    pub section: Option<archisim_core::SectionId>,
    /// The box round each face (made the first time the cursor asks what
    /// is under it: a façade has tens of thousands).
    boxes: std::sync::OnceLock<Vec<(Point2, Point2)>>,
}

/// A cut solid: its material, loops, which loop edges are heavy, and the
/// element it belongs to.
type CutPiece = (MaterialId, Vec<Vec<Point2>>, Vec<Vec<bool>>, SolidOwner);
/// An edge as the keys of its two ends.
type EdgeKey = ((i64, i64, i64), (i64, i64, i64));

#[derive(Debug, Clone)]
struct Face {
    owner: SolidOwner,
    poly: Vec<Point2>,
    fill: [u8; 3],
    edges: Vec<(Point2, Point2)>,
    /// An opening line of a door or window (thin): `Some(true)` dashed, as
    /// when its leaves open away from the viewer.
    opening_line: Option<bool>,
    /// A plant drawn as architects draw them seen from the side, not by
    /// its mesh: its marks are made when the drawing is written, of
    /// presentation or technical as the view is (`poly` is only the box
    /// round it, to pick it).
    figure: Option<Figure>,
    /// How near to the section its nearest point is (the depth it is
    /// hidden from); `-∞` for what is never left out (figures).
    near: f64,
    /// How far its farthest point is, for an opaque face that hides what
    /// is behind it; `NaN` for anything else.
    far: f64,
    /// Entirely behind opaque faces: not drawn (see [`mark_hidden`]).
    hidden: bool,
    /// A detail drawn only at a fine scale (the joints of a façade's
    /// pieces, E17).
    fine: bool,
    /// A pipe or duct seen beyond, drawn in the colour of its system:
    /// its band (`poly`, tinted) or its axis (`edges`) when it is thinner
    /// than a pen on paper; and whether it is a duct.
    service: Option<([u8; 3], bool)>,
    /// The texture of its material, drawn over it in a presentation with
    /// textures (a wall, slab, roof, column or beam seen from in front;
    /// W3).
    texture: Option<archisim_core::HatchPattern>,
}

/// A plant, a person or a car seen from the side in a section or
/// elevation, drawn whole rather than face by face.
#[derive(Debug, Clone)]
enum Figure {
    /// A plant: its marks are made when the drawing is written.
    Plant {
        object: archisim_core::ObjectId,
        /// Its foot, in the drawing.
        at: Point2,
        /// The direction the section looks, in plan.
        toward: [f64; 2],
        /// The drawing's `x` runs to the viewer's left (marks are drawn
        /// to the viewer's right).
        flip: bool,
    },
    /// An object with its own drawing for elevations (a DXF, a PNG):
    /// which one, flipped or not, is decided when the drawing is written
    /// (a DXF in technical, a picture in presentation).
    Custom {
        object: archisim_core::ObjectId,
        at: Point2,
        toward: [f64; 2],
        flip: bool,
    },
    /// A person or a car: what each of its materials covers, the largest
    /// first, and its silhouette.
    Body {
        pieces: Vec<(MaterialId, Vec<archisim_geom::junctions::Shape>)>,
        outline: Vec<archisim_geom::junctions::Shape>,
    },
}

/// Faces are split until no edge is longer than this, so that painting
/// them far to near hides correctly (metres).
const MAX_EDGE: f64 = 0.6;
/// How far ahead of their place edges are painted (metres).
const EDGE_LEAD: f64 = 0.03;
/// Edges between faces turning more than this are drawn.
const CREASE_COS: f64 = 0.966; // 15°
const SOFT_CREASE_COS: f64 = 0.5; // 60°, upholstery (W3)

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}
fn lerp(a: P3, b: P3, t: f64) -> P3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A key for a point, to match ends of edges and segments.
fn key(p: P3) -> (i64, i64, i64) {
    let q = |v: f64| (v * 1e5).round() as i64;
    (q(p[0]), q(p[1]), q(p[2]))
}

fn key2(p: Point2) -> (i64, i64) {
    let q = |v: f64| (v * 1e5).round() as i64;
    (q(p.x), q(p.y))
}

/// A triangle with, for each of its edges (0: a–b, 1: b–c, 2: c–a),
/// whether it is a corner of its solid.
type Tri = ([P3; 3], [bool; 3]);

/// Splits a triangle on its longest edge until every edge is short.
fn subdivide(t: Tri, out: &mut Vec<Tri>, depth: usize) {
    let (p, f) = t;
    let l = [
        len(sub(p[1], p[0])),
        len(sub(p[2], p[1])),
        len(sub(p[0], p[2])),
    ];
    let k = (0..3).max_by(|a, b| l[*a].total_cmp(&l[*b])).unwrap_or(0);
    if l[k] <= MAX_EDGE || depth > 10 {
        out.push(t);
        return;
    }
    // Rotate so that the edge to split is the first one (a–b).
    let (a, b, c) = (p[k], p[(k + 1) % 3], p[(k + 2) % 3]);
    let (fab, fbc, fca) = (f[k], f[(k + 1) % 3], f[(k + 2) % 3]);
    let m = lerp(a, b, 0.5);
    subdivide(([a, m, c], [fab, false, fca]), out, depth + 1);
    subdivide(([m, b, c], [fab, fbc, false]), out, depth + 1);
}

/// Whether `p` lies inside the polygon (even–odd).
fn inside(p: Point2, poly: &[Point2]) -> bool {
    let mut odd = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

impl SectionDrawing {
    /// The element seen at `p` (drawing coordinates): one cut by the
    /// section there, or else the nearest one seen beyond it.
    pub fn pick(&self, p: Point2) -> Option<SolidOwner> {
        for (_, loops, _, owner) in self.cuts.iter().rev() {
            let n = loops.iter().filter(|l| inside(p, l)).count();
            if n % 2 == 1 {
                return Some(*owner);
            }
        }
        self.faces
            .iter()
            .zip(self.face_boxes())
            .rev()
            .find(|(f, (lo, hi))| {
                p.x >= lo.x
                    && p.x <= hi.x
                    && p.y >= lo.y
                    && p.y <= hi.y
                    && f.poly.len() >= 3
                    && inside(p, &f.poly)
            })
            .map(|(f, _)| f.owner)
    }

    /// Everything at `p`, front first: what the section cuts there, then
    /// what is seen beyond it from the nearest back; each once.
    pub fn pick_all(&self, p: Point2) -> Vec<SolidOwner> {
        let mut out: Vec<SolidOwner> = Vec::new();
        for (_, loops, _, owner) in self.cuts.iter().rev() {
            let n = loops.iter().filter(|l| inside(p, l)).count();
            if n % 2 == 1 && !out.contains(owner) {
                out.push(*owner);
            }
        }
        let boxes = self.face_boxes();
        for (f, (lo, hi)) in self.faces.iter().zip(boxes).rev() {
            if p.x < lo.x || p.x > hi.x || p.y < lo.y || p.y > hi.y {
                continue;
            }
            if f.poly.len() >= 3 && !out.contains(&f.owner) && inside(p, &f.poly) {
                out.push(f.owner);
            }
        }
        out
    }

    /// The box round each face, in the order of the faces.
    fn face_boxes(&self) -> &[(Point2, Point2)] {
        self.boxes.get_or_init(|| {
            self.faces
                .iter()
                .map(|f| {
                    f.poly.iter().fold(
                        (
                            Point2::new(f64::INFINITY, f64::INFINITY),
                            Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
                        ),
                        |(lo, hi), q| {
                            (
                                Point2::new(lo.x.min(q.x), lo.y.min(q.y)),
                                Point2::new(hi.x.max(q.x), hi.y.max(q.y)),
                            )
                        },
                    )
                })
                .collect()
        })
    }

    /// The outline of an element as drawn: the edges of its cut and of the
    /// faces seen that no other face of it shares (the lines inside it,
    /// where its faces meet, are left out).
    pub fn outline_of(&self, owner: SolidOwner) -> Vec<[Point2; 2]> {
        use std::collections::HashMap;
        /// A corner rounded to half a millimetre.
        type Corner = (i64, i64);
        let key = |p: Point2| ((p.x * 2000.0).round() as i64, (p.y * 2000.0).round() as i64);
        let mut edges: HashMap<(Corner, Corner), ([Point2; 2], u32)> = HashMap::new();
        for f in self
            .faces
            .iter()
            .filter(|f| f.owner == owner && f.poly.len() >= 3)
        {
            let n = f.poly.len();
            for i in 0..n {
                let (a, b) = (f.poly[i], f.poly[(i + 1) % n]);
                let (ka, kb) = (key(a), key(b));
                if ka == kb {
                    continue;
                }
                let k = if ka < kb { (ka, kb) } else { (kb, ka) };
                edges.entry(k).or_insert(([a, b], 0)).1 += 1;
            }
        }
        let mut out: Vec<[Point2; 2]> = edges
            .into_values()
            .filter(|(_, n)| *n == 1)
            .map(|(e, _)| e)
            .collect();
        for (_, loops, _, o) in &self.cuts {
            if *o != owner {
                continue;
            }
            for l in loops {
                let n = l.len();
                for i in 0..n {
                    out.push([l[i], l[(i + 1) % n]]);
                }
            }
        }
        out
    }

    /// Whether an object is seen in the section (cut or beyond).
    pub fn pick_object(&self, id: archisim_core::ObjectId) -> bool {
        let me = SolidOwner::Object(id);
        self.cuts.iter().any(|c| c.3 == me) || self.faces.iter().any(|f| f.owner == me)
    }

    /// The corners of everything drawn but the elements in `skip`, to
    /// snap to (E15: move from an exact point in a section or an
    /// elevation).
    pub fn points_except(&self, skip: &[SolidOwner]) -> Vec<Point2> {
        let mut out: Vec<Point2> = Vec::new();
        for (_, loops, _, owner) in &self.cuts {
            if !skip.contains(owner) {
                out.extend(loops.iter().flatten().copied());
            }
        }
        for f in self
            .faces
            .iter()
            .filter(|f| !f.hidden && !skip.contains(&f.owner))
        {
            out.extend(f.poly.iter().copied());
        }
        out
    }

    /// The heights of the levels drawn.
    pub fn level_heights(&self) -> Vec<f64> {
        self.levels.iter().map(|(_, z)| *z).collect()
    }

    /// What an element looks like in the section, to highlight it: the
    /// loops of its cut, and its faces seen beyond (pieces of polygons).
    pub fn shape_of(&self, owner: SolidOwner) -> (Vec<Vec<Point2>>, Vec<Vec<Point2>>) {
        let cut = self
            .cuts
            .iter()
            .filter(|c| c.3 == owner)
            .flat_map(|c| c.1.iter().cloned())
            .collect();
        let faces = self
            .faces
            .iter()
            .filter(|f| f.owner == owner && f.poly.len() >= 3)
            .map(|f| f.poly.clone())
            .collect();
        (cut, faces)
    }
}

/// Works out what a section draws.
impl SectionDrawing {
    /// How far right of the drawing its level labels reach at a scale
    /// (they start a metre past it), metres.
    /// How far above its top the grid bubbles reach, model metres.
    pub fn grids_reach(&self, scale: f64) -> f64 {
        if self.grids.is_empty() {
            0.0
        } else {
            (2.0 * crate::grids::BUBBLE_RADIUS + 1.0) * scale / 1000.0
        }
    }

    pub fn labels_reach(&self, scale: f64) -> f64 {
        let k = scale / 1000.0;
        let h = annotate::TEXT_HEIGHT * k;
        let widest = self
            .levels
            .iter()
            .map(|(name, z)| {
                crate::lettering::text_width(
                    &format!("{} {}", annotate::format_elevation(*z), name),
                    h,
                )
            })
            .fold(0.0, f64::max);
        1.0 + 0.5 * k + widest + 2.0 * k
    }
}

/// The path of shapes with their holes (to fill with `evenodd`).
fn shapes_path(shapes: &[archisim_geom::junctions::Shape]) -> String {
    let mut d = String::new();
    for (outer, holes) in shapes {
        d.push_str(&path(outer));
        for h in holes {
            d.push(' ');
            d.push_str(&path(h));
        }
        d.push(' ');
    }
    d.trim_end().to_string()
}

/// A person or a car as architects draw them seen from the side: in a
/// presentation, each material in its colour; otherwise white, its
/// pieces (glass, wheels, face) in thin lines. Its outline over all.
fn draw_body(
    out: &mut String,
    model: &Model,
    pieces: &[(MaterialId, Vec<archisim_geom::junctions::Shape>)],
    outline: &[archisim_geom::junctions::Shape],
    presenting: bool,
    k: f64,
) {
    let whole = shapes_path(outline);
    if presenting {
        for (m, shapes) in pieces {
            let [r, g, b] = model.material(*m).map_or([200, 200, 200], |m| m.cut_color);
            let _ = writeln!(
                out,
                r#"<path d="{}" fill="rgb({r},{g},{b})" fill-rule="evenodd" stroke="none"/>"#,
                shapes_path(shapes)
            );
        }
    } else {
        let _ = writeln!(
            out,
            r#"<path d="{whole}" fill="white" fill-rule="evenodd" stroke="none"/>"#
        );
        for (_, shapes) in pieces.iter().skip(1) {
            let _ = writeln!(
                out,
                r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                shapes_path(shapes),
                num(pens().thin * k)
            );
        }
    }
    let _ = writeln!(
        out,
        r#"<path d="{whole}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
        num(pens().view * k)
    );
}

/// An object's own drawing for elevations standing at `at`: a DXF's lines
/// (over white where they close, so it hides what is behind it) or a
/// picture. `axis_flip`: the drawing's `x` runs to the viewer's left.
pub(crate) fn draw_custom(
    out: &mut String,
    shown: &archisim_core::ShownFigure,
    at: Point2,
    axis_flip: bool,
    k: f64,
) {
    use archisim_core::ElevationArt;
    let h = shown.height;
    let mirror = shown.flip != axis_flip;
    match &shown.figure.art {
        ElevationArt::Lines(items) => {
            use archisim_draft::Transform;
            let origin = Point2::new(0.0, 0.0);
            let mut t = Transform::scale(origin, h);
            if mirror {
                t = t.then(&Transform::mirror(origin, Point2::new(0.0, 1.0)));
            }
            let t = t.then(&Transform::translate(at - origin));
            // Paper under what closes: it hides what is behind.
            for item in items {
                let shape = archisim_draft::transform_shape(&item.shape, &t);
                let ring: Option<Vec<Point2>> = match &shape {
                    archisim_core::Shape::Polyline(p) if p.closed && p.points.len() >= 3 => {
                        Some(p.points.clone())
                    }
                    archisim_core::Shape::Circle { centre, radius } => Some(
                        (0..32)
                            .map(|i| {
                                let a = std::f64::consts::TAU * i as f64 / 32.0;
                                *centre + archisim_core::Vec2::new(a.cos(), a.sin()) * *radius
                            })
                            .collect(),
                    ),
                    _ => None,
                };
                if let Some(r) = ring {
                    let _ = writeln!(
                        out,
                        r#"<path d="{}" fill="white" stroke="none"/>"#,
                        path(&r)
                    );
                }
            }
            out.push_str("<g fill=\"none\">\n");
            for item in items {
                let look = archisim_core::DraftLook {
                    color: item.color.unwrap_or([26, 26, 26]),
                    weight: item.weight.unwrap_or(pens().thin),
                    line: archisim_core::LineStyle::Continuous,
                };
                let shape = archisim_draft::transform_shape(&item.shape, &t);
                crate::drafting::draw_shape(out, &shape, &look, k);
            }
            out.push_str("</g>\n");
        }
        ElevationArt::Image { png, aspect } => {
            let w = h * aspect;
            let (x, y) = (at.x - w / 2.0, -(at.y + h));
            let turn = if mirror {
                format!(
                    r#" transform="translate({},0) scale(-1,1)""#,
                    num(2.0 * at.x)
                )
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                r#"<image x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="none" href="data:image/png;base64,{}"{turn}/>"#,
                num(x),
                num(y),
                num(w),
                num(h),
                crate::base64(png)
            );
        }
    }
}

/// The points of a mark (an arc by its ends and centre).
fn mark_points(m: &archisim_core::family::Mark) -> Vec<[f64; 2]> {
    use archisim_core::family::Mark;
    match m {
        Mark::Line { from, to, .. } => vec![*from, *to],
        Mark::Polygon { points, .. } => points.clone(),
        Mark::Arc {
            center, from, to, ..
        } => vec![*center, *from, *to],
    }
}

pub fn section_drawing(model: &Model, sec: &SectionLine) -> SectionDrawing {
    let mut d = SectionDrawing {
        title: sec.title(),
        section: Some(sec.id),
        ..Default::default()
    };
    let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
        return d;
    };
    let o = sec.start;
    let view: P3 = [look.x, look.y, 0.0];
    // A hair in front of the line, so faces lying on it are not cut.
    let plane = 1e-5;
    let to2 = |p: P3| {
        let rel = Point2::new(p[0] - o.x, p[1] - o.y);
        Point2::new(rel.dot(u), p[2])
    };
    let depth_of = |p: P3| Point2::new(p[0] - o.x, p[1] - o.y).dot(look);

    let mut lo = Point2::new(f64::INFINITY, f64::INFINITY);
    let mut hi = Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    fn grow_to(lo: &mut Point2, hi: &mut Point2, p: Point2) {
        *lo = Point2::new(lo.x.min(p.x), lo.y.min(p.y));
        *hi = Point2::new(hi.x.max(p.x), hi.y.max(p.y));
    }

    let mut faces: Vec<(f64, Face)> = Vec::new();
    // The pieces of the façades are a 3D matter: the elevations show the
    // plain finish (E9).
    // Objects wholly behind the line or beyond the depth seen are not
    // made at all: in a section through a building full of furniture
    // they are most of its triangles.
    let unseen: std::collections::HashSet<archisim_core::ObjectId> = model
        .objects()
        .filter(|ob| {
            let outline = model.object_outline(ob.id);
            if outline.is_empty() {
                return false;
            }
            let ds = outline.iter().map(|q| (*q - o).dot(look));
            let (near, far) = ds.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(v), b.max(v))
            });
            far < plane - 0.01 || near > sec.depth + 0.01
        })
        .map(|ob| ob.id)
        .collect();
    let all = archisim_geom::solid::without_detail(|| {
        archisim_geom::solid::with_coarse_props(|| {
            archisim_geom::solid::without_plants(|| {
                archisim_geom::solid::model_solids_except(model, &unseen)
            })
        })
    });
    // The faces between the layers of the walls, floors and roofs the line
    // cuts: the 3D solids leave them out (they are hidden in 3D), and
    // without them each layer's cut is an open line that would be closed
    // straight across the others (a finish turned over the top of a wall,
    // its coping, then filled the whole wall).
    let between = layer_joints(model, &all, &depth_of, plane);
    // A wall whose two faces have the same finish (a parapet rendered on
    // both sides, a partition lined both sides) gives one solid per face
    // of the same material; the faces between layers come by owner and
    // material, so those pieces are cut as one (their loops stay apart).
    let all = {
        let mut merged: Vec<archisim_geom::solid::Solid> = Vec::with_capacity(all.len());
        let mut at: HashMap<(SolidOwner, MaterialId), usize> = HashMap::new();
        for s in all {
            let key = (s.owner, s.material);
            let layered = between.contains_key(&key);
            match at.get(&key) {
                Some(&i) if layered => merged[i].triangles.extend(s.triangles),
                _ => {
                    if layered {
                        at.insert(key, merged.len());
                    }
                    merged.push(s);
                }
            }
        }
        merged
    };
    // Objects with drawings of their own for elevations: those (below).
    let customs: std::collections::HashSet<archisim_core::ObjectId> = model
        .objects()
        .filter(|o| {
            model
                .object_type(o.object_type)
                .is_some_and(|t| !t.elevation.is_empty())
        })
        .map(|o| o.id)
        .collect();
    // Plants are drawn as figures (below), not by their mesh.
    let plants: std::collections::HashSet<archisim_core::ObjectId> = model
        .objects()
        .filter(|o| model.type_grows(o.object_type) && !customs.contains(&o.id))
        .map(|o| o.id)
        .collect();
    // People and vehicles: drawn by their silhouette (below).
    let bodies: std::collections::HashSet<archisim_core::ObjectId> = model
        .objects()
        .filter(|o| !plants.contains(&o.id) && !customs.contains(&o.id))
        .filter(|o| {
            model
                .object_type(o.object_type)
                .and_then(|t| model.family(t.family))
                .is_some_and(|f| matches!(f.def().category.as_str(), "people" | "vehicle"))
        })
        .map(|o| o.id)
        .collect();
    // Their faces seen from the section, flat on the drawing, by
    // material; and how deep they are.
    #[allow(clippy::type_complexity)]
    let mut body_faces: HashMap<
        archisim_core::ObjectId,
        (Vec<(MaterialId, Vec<[Point2; 3]>)>, f64, usize),
    > = HashMap::new();
    let mut upholstery: HashMap<archisim_core::ObjectId, Vec<MaterialId>> = HashMap::new();
    for solid in all {
        if matches!(solid.owner, SolidOwner::Object(o) if plants.contains(&o) || customs.contains(&o))
        {
            continue;
        }
        // Pipes, ducts, risers and downpipes: drawn by their axis in the
        // colour of their system (below), not by their mesh.
        if drawn_as_line(model, solid.owner) {
            continue;
        }
        if let SolidOwner::Object(o) = solid.owner {
            if bodies.contains(&o) {
                let entry = body_faces.entry(o).or_default();
                let mut tris = Vec::new();
                for t in &solid.triangles {
                    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                    if dot(n, view) > -1e-12 {
                        continue;
                    }
                    let ds = t.map(depth_of);
                    if ds.iter().all(|v| *v < plane) || ds.iter().all(|v| *v > sec.depth) {
                        continue;
                    }
                    entry.1 += ds.iter().sum::<f64>() / 3.0;
                    entry.2 += 1;
                    tris.push(t.map(to2));
                }
                if !tris.is_empty() {
                    match entry.0.iter_mut().find(|(m, _)| *m == solid.material) {
                        Some((_, v)) => v.extend(tris),
                        None => entry.0.push((solid.material, tris)),
                    }
                }
                continue;
            }
        }
        let glass = model
            .material(solid.material)
            .is_some_and(|m| m.category == "glass");
        // Corners of the solid: edges of one face only, or between faces
        // that turn.
        let normals: Vec<P3> = solid
            .triangles
            .iter()
            .map(|t| {
                let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                let l = len(n).max(1e-30);
                [n[0] / l, n[1] / l, n[2] / l]
            })
            .collect();
        let mut edge_faces: HashMap<EdgeKey, Vec<usize>> = HashMap::new();
        for (i, t) in solid.triangles.iter().enumerate() {
            for e in 0..3 {
                let (a, b) = (key(t[e]), key(t[(e + 1) % 3]));
                let k = if a <= b { (a, b) } else { (b, a) };
                edge_faces.entry(k).or_default().push(i);
            }
        }
        // Upholstery (cushions, soft parts of sofas and beds, W3): only its
        // outline and its sharp folds, not the facets of its rounded faces.
        let padded = match solid.owner {
            SolidOwner::Object(o) => upholstery
                .entry(o)
                .or_insert_with(|| model.object_upholstery_materials(o))
                .contains(&solid.material),
            _ => false,
        };
        let crease = if padded { SOFT_CREASE_COS } else { CREASE_COS };
        // A corner, or the outline of a rounded body (a crown, a car, a
        // person): the face on its other side looks away from the viewer.
        let is_corner = |a: P3, b: P3, me: usize| {
            let (a, b) = (key(a), key(b));
            let k = if a <= b { (a, b) } else { (b, a) };
            match edge_faces.get(&k) {
                Some(list) if list.len() >= 2 => list.iter().any(|&j| {
                    j != me
                        && (dot(normals[j], normals[me]) < crease || dot(normals[j], view) > -1e-3)
                }),
                _ => true,
            }
        };

        // The cut: one segment per triangle crossing the plane, oriented
        // with the solid's outside on its right.
        let mut segments: Vec<(Point2, Point2)> = Vec::new();
        let joints = between
            .get(&(solid.owner, solid.material))
            .map_or(&[][..], |v| v.as_slice());
        for (i, t) in solid.triangles.iter().chain(joints).enumerate() {
            let s: Vec<f64> = t.iter().map(|p| depth_of(*p) - plane).collect();
            let mut pts: Vec<P3> = Vec::new();
            for e in 0..3 {
                let (a, b) = (e, (e + 1) % 3);
                if (s[a] < 0.0) != (s[b] < 0.0) {
                    let k = s[a] / (s[a] - s[b]);
                    pts.push(lerp(t[a], t[b], k));
                }
            }
            if pts.len() != 2 {
                continue;
            }
            let (p, q) = (to2(pts[0]), to2(pts[1]));
            if p.distance(q) < 1e-7 {
                continue;
            }
            let n = normals.get(i).copied().unwrap_or_else(|| {
                let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                let l = len(n).max(1e-30);
                [n[0] / l, n[1] / l, n[2] / l]
            });
            let n2 = Point2::new(n[0] * u.x + n[1] * u.y, n[2]);
            let dir = q - p;
            let right = Point2::new(dir.y, -dir.x);
            if right.dot(n2) >= 0.0 {
                segments.push((p, q));
            } else {
                segments.push((q, p));
            }
        }
        if !segments.is_empty() {
            let (loops, solid_edges) = chain(segments);
            for l in &loops {
                for p in l {
                    grow_to(&mut lo, &mut hi, *p);
                }
            }
            d.cuts
                .push((solid.material, loops, solid_edges, solid.owner));
        }

        // Beyond the cut: faces seen from the section, clipped to its
        // depth. The building's own faces with their material's texture
        // (W3), when the view draws textures.
        let texture = matches!(
            solid.owner,
            SolidOwner::Wall(_)
                | SolidOwner::Slab(_)
                | SolidOwner::Roof(_)
                | SolidOwner::Column(_)
                | SolidOwner::Beam(_)
        )
        .then(|| model.material(solid.material).and_then(|m| m.texture))
        .flatten();
        for (i, t) in solid.triangles.iter().enumerate() {
            let n = normals[i];
            if dot(n, view) > -1e-3 {
                continue;
            }
            let ds: Vec<f64> = t.iter().map(|p| depth_of(*p)).collect();
            if ds.iter().all(|v| *v < plane) || ds.iter().all(|v| *v > sec.depth) {
                continue;
            }
            let flags = [
                is_corner(t[0], t[1], i),
                is_corner(t[1], t[2], i),
                is_corner(t[2], t[0], i),
            ];
            let mut small = Vec::new();
            subdivide((*t, flags), &mut small, 0);
            for (p, f) in small {
                let Some((poly, edges)) = clip(&p, &f, &depth_of, plane, sec.depth) else {
                    continue;
                };
                let centre = poly.iter().map(|q| depth_of(*q)).sum::<f64>() / poly.len() as f64;
                let span = poly
                    .iter()
                    .map(|q| depth_of(*q))
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                        (a.min(v), b.max(v))
                    });
                let poly2: Vec<Point2> = poly.iter().map(|q| to2(*q)).collect();
                for q in &poly2 {
                    grow_to(&mut lo, &mut hi, *q);
                }
                faces.push((
                    centre,
                    Face {
                        texture: if glass || dot(n, view) > -0.5 {
                            None
                        } else {
                            texture
                        },
                        owner: solid.owner,
                        poly: poly2,
                        fill: if glass { GLASS } else { [255, 255, 255] },
                        edges: Vec::new(),
                        opening_line: None,
                        figure: None,
                        near: span.0,
                        far: if glass { f64::NAN } else { span.1 },
                        hidden: false,
                        fine: false,
                        service: None,
                    },
                ));
                // Each edge is painted on its own, a little ahead of where
                // it is: faces level with it (the next layer, the next
                // triangle of the same face) do not cover it.
                for (a, b) in edges {
                    let at = depth_of(a).min(depth_of(b)) - EDGE_LEAD;
                    faces.push((
                        at,
                        Face {
                            owner: solid.owner,
                            poly: Vec::new(),
                            fill: [0, 0, 0],
                            edges: vec![(to2(a), to2(b))],
                            opening_line: None,
                            figure: None,
                            near: at,
                            far: f64::NAN,
                            hidden: false,
                            fine: false,
                            service: None,
                            texture: None,
                        },
                    ));
                }
            }
        }
    }
    // Plants behind the line and within the depth, as figures: standing
    // at their foot, at its depth among the faces.
    let right = Point2::new(look.y, -look.x);
    for &id in &plants {
        let Some(obj) = model.object(id) else {
            continue;
        };
        let z0 = model.level(obj.level).map_or(0.0, |l| l.elevation) + obj.base_offset;
        let foot = [obj.position.x, obj.position.y, z0];
        let depth = depth_of(foot);
        if depth < plane || depth > sec.depth {
            continue;
        }
        let toward = [look.x, look.y];
        let flip = right.dot(u) < 0.0;
        let at = to2(foot);
        // The box round its technical drawing, to pick it and to frame
        // the drawing.
        let Some(marks) = model.plant_side_marks(id, toward, false, 100.0) else {
            continue;
        };
        let (mut a, mut b) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in marks.iter().flat_map(mark_points) {
            for k in 0..2 {
                a[k] = a[k].min(p[k]);
                b[k] = b[k].max(p[k]);
            }
        }
        if a[0] > b[0] {
            continue;
        }
        let x = |v: f64| at.x + if flip { -v } else { v };
        let (x0, x1) = (x(a[0]).min(x(b[0])), x(a[0]).max(x(b[0])));
        let poly = vec![
            Point2::new(x0, at.y + a[1]),
            Point2::new(x1, at.y + a[1]),
            Point2::new(x1, at.y + b[1]),
            Point2::new(x0, at.y + b[1]),
        ];
        for q in &poly {
            grow_to(&mut lo, &mut hi, *q);
        }
        faces.push((
            depth,
            Face {
                owner: SolidOwner::Object(id),
                poly,
                fill: [255, 255, 255],
                edges: Vec::new(),
                opening_line: None,
                figure: Some(Figure::Plant {
                    object: id,
                    at,
                    toward,
                    flip,
                }),
                near: f64::NEG_INFINITY,
                far: f64::NAN,
                hidden: false,
                fine: false,
                service: None,
                texture: None,
            },
        ));
    }
    for &id in &customs {
        let Some(obj) = model.object(id) else {
            continue;
        };
        let z0 = model.level(obj.level).map_or(0.0, |l| l.elevation) + obj.base_offset;
        let foot = [obj.position.x, obj.position.y, z0];
        let depth = depth_of(foot);
        if depth < plane || depth > sec.depth {
            continue;
        }
        let toward = [look.x, look.y];
        let Some(shown) = model.shown_figure(id, toward, false) else {
            continue;
        };
        let at = to2(foot);
        let w = shown.height * shown.figure.art.aspect();
        let poly = vec![
            Point2::new(at.x - w / 2.0, at.y),
            Point2::new(at.x + w / 2.0, at.y),
            Point2::new(at.x + w / 2.0, at.y + shown.height),
            Point2::new(at.x - w / 2.0, at.y + shown.height),
        ];
        for q in &poly {
            grow_to(&mut lo, &mut hi, *q);
        }
        faces.push((
            depth,
            Face {
                owner: SolidOwner::Object(id),
                poly,
                fill: [255, 255, 255],
                edges: Vec::new(),
                opening_line: None,
                figure: Some(Figure::Custom {
                    object: id,
                    at,
                    toward,
                    flip: right.dot(u) < 0.0,
                }),
                near: f64::NEG_INFINITY,
                far: f64::NAN,
                hidden: false,
                fine: false,
                service: None,
                texture: None,
            },
        ));
    }
    for (id, (by_material, depth_sum, count)) in body_faces {
        if count == 0 {
            continue;
        }
        // Traced on a centimetre grid: a fifth of a millimetre at 1:50.
        let cell = 0.01;
        let all: Vec<[Point2; 3]> = by_material.iter().flat_map(|(_, t)| t.clone()).collect();
        let outline = archisim_geom::cover::cover(&all, cell);
        if outline.is_empty() {
            continue;
        }
        let mut pieces: Vec<(MaterialId, Vec<archisim_geom::junctions::Shape>)> = by_material
            .iter()
            .map(|(m, t)| (*m, archisim_geom::cover::cover(t, cell)))
            .filter(|(_, s)| !s.is_empty())
            .collect();
        pieces.sort_by(|a, b| {
            archisim_geom::junctions::area(&b.1).total_cmp(&archisim_geom::junctions::area(&a.1))
        });
        let poly: Vec<Point2> = outline.iter().flat_map(|(o, _)| o.clone()).collect();
        let (mut a, mut b) = (
            Point2::new(f64::MAX, f64::MAX),
            Point2::new(f64::MIN, f64::MIN),
        );
        for q in &poly {
            a = Point2::new(a.x.min(q.x), a.y.min(q.y));
            b = Point2::new(b.x.max(q.x), b.y.max(q.y));
        }
        grow_to(&mut lo, &mut hi, a);
        grow_to(&mut lo, &mut hi, b);
        faces.push((
            depth_sum / count as f64,
            Face {
                owner: SolidOwner::Object(id),
                poly: vec![a, Point2::new(b.x, a.y), b, Point2::new(a.x, b.y)],
                fill: [255, 255, 255],
                edges: Vec::new(),
                opening_line: None,
                figure: Some(Figure::Body { pieces, outline }),
                near: f64::NEG_INFINITY,
                far: f64::NAN,
                hidden: false,
                fine: false,
                service: None,
                texture: None,
            },
        ));
    }
    // Opening lines of the doors and windows seen beyond the cut, on the
    // face that looks at the section: as drawn if their leaves open
    // towards it, dashed if they open away.
    for o in model.openings() {
        let (lines, opens) = archisim_geom::solid::opening_elevation_lines(model, o.id);
        let towards = opens[0] * look.x + opens[1] * look.y < 0.0;
        for l in lines {
            let (a, b) = if towards { l.front } else { l.back };
            let (da, db) = (depth_of(a), depth_of(b));
            if da.min(db) < plane || da.max(db) > sec.depth {
                continue;
            }
            faces.push((
                da.min(db) - EDGE_LEAD,
                Face {
                    owner: SolidOwner::Opening(o.id),
                    poly: Vec::new(),
                    fill: [0, 0, 0],
                    edges: vec![(to2(a), to2(b))],
                    opening_line: Some(l.dashed || !towards),
                    figure: None,
                    near: da.min(db) - EDGE_LEAD,
                    far: f64::NAN,
                    hidden: false,
                    fine: false,
                    service: None,
                    texture: None,
                },
            ));
        }
    }
    // The pipes and ducts, in the colour of their system.
    d.services = service_lines(model, sec, &mut faces);
    // The joints of the façades seen beyond the cut and the bed joints of
    // the brick cut (E17).
    facade_detail(model, sec, &mut faces, &mut d.fine_lines, &d.cuts);
    // The bars of the elements cut (E17).
    d.rebar = rebar_detail(model, sec, &d.cuts);
    // The studs, joists and rafters of the light frames cut.
    d.frames = frame_detail(model, sec, &d.cuts);
    mark_hidden(&mut faces, lo, hi);
    // Far to near. The faces are large: sort their order, not them.
    let mut order: Vec<(f64, u32)> = faces
        .iter()
        .enumerate()
        .map(|(i, (k, _))| (*k, i as u32))
        .collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut slots: Vec<Option<Face>> = faces.into_iter().map(|(_, f)| Some(f)).collect();
    d.faces = order
        .into_iter()
        .filter_map(|(_, i)| slots[i as usize].take())
        .collect();
    d.levels = model
        .levels()
        .iter()
        .map(|l| (l.name.clone(), l.elevation))
        .collect();
    if lo.x.is_finite() {
        for (_, z) in &d.levels {
            let x = lo.x;
            grow_to(&mut lo, &mut hi, Point2::new(x, *z));
        }
        if sec.heights {
            d.heights = heights(model, sec, &d.levels, &d.cuts, lo.x);
            // Room for the chain of levels on the left.
            if d.heights.iter().any(|(_, x)| *x < lo.x) {
                lo = Point2::new(lo.x - 1.5, lo.y);
            }
        }
        d.lo = lo;
        d.hi = hi;
    } else {
        d.lo = Point2::new(0.0, 0.0);
        d.hi = Point2::new(o.distance(sec.end), 3.0);
    }
    d.grids = crate::grids::grids_crossing(model, sec.start, sec.end)
        .into_iter()
        .filter(|(x, _)| *x >= d.lo.x - 1e-6 && *x <= d.hi.x + 1e-6)
        .collect();
    d
}

/// A pipe or duct cut by a section: drawn as a disc (a box, a duct) in
/// the colour of its system, with its name and size at a fine scale.
#[derive(Debug, Clone)]
struct ServiceCut {
    owner: SolidOwner,
    at: Point2,
    /// Half its size across the drawing and up.
    half: Point2,
    colour: [u8; 3],
    duct: bool,
    label: String,
}

/// The pipes and ducts cut: a disc in the colour of the system (a box
/// with its diagonals, a duct), and at a fine scale its name and size
/// where it falls clear of the others'.
fn draw_service_cuts(
    s: &mut String,
    d: &SectionDrawing,
    fine: bool,
    k: f64,
    visible: &dyn Fn(&[Point2]) -> bool,
) {
    // Where a label must not go: the pipes seen and the discs of those cut.
    let mut placed: Vec<(Point2, Point2)> = d
        .faces
        .iter()
        .filter(|f| f.service.is_some() && f.poly.len() == 4)
        .map(|f| {
            let (mut a, mut b) = (f.poly[0], f.poly[0]);
            for p in &f.poly {
                a = Point2::new(a.x.min(p.x), a.y.min(p.y));
                b = Point2::new(b.x.max(p.x), b.y.max(p.y));
            }
            let m = Point2::new(0.4 * k, 0.4 * k);
            (a - m, b + m)
        })
        .chain(d.services.iter().map(|c| {
            let r = Point2::new(c.half.x.max(0.6 * k), c.half.y.max(0.6 * k));
            (c.at - r, c.at + r)
        }))
        .collect();
    for c in &d.services {
        if !visible(&[c.at]) {
            continue;
        }
        let ink = crate::services::hex(c.colour);
        crate::dim::element(s, c.owner.id(), |s| {
            let min = 0.6 * k;
            let (hx, hy) = (c.half.x.max(min), c.half.y.max(min));
            if c.duct {
                let o = [
                    c.at + Point2::new(-hx, -hy),
                    c.at + Point2::new(hx, -hy),
                    c.at + Point2::new(hx, hy),
                    c.at + Point2::new(-hx, hy),
                ];
                let _ = writeln!(
                    s,
                    r#"<path d="{} M{} L{} M{} L{}" fill="white" stroke="{ink}" stroke-width="{}"/>"#,
                    path(&o),
                    pt(o[0]),
                    pt(o[2]),
                    pt(o[1]),
                    pt(o[3]),
                    num(pens().cut * k)
                );
            } else {
                let _ = writeln!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="{ink}" stroke="{INK}" stroke-width="{}"/>"#,
                    num(c.at.x),
                    num(-c.at.y),
                    num(hx),
                    num(pens().thin * k)
                );
            }
            if !fine {
                return;
            }
            let h = 1.8 * k;
            let w = archisim_draft::font::text_width(&c.label, h);
            let gap = 0.8 * k;
            // Right, above, left, below, then farther out.
            // Above, below, right, left, then farther up and down.
            let mut spots = vec![
                (Point2::new(-w / 2.0, hy + gap), Align::Left),
                (Point2::new(-w / 2.0, -hy - gap - h), Align::Left),
                (Point2::new(hx + gap, -h / 2.0), Align::Left),
                (Point2::new(-hx - gap - w, -h / 2.0), Align::Left),
            ];
            for i in 1..4 {
                let up = f64::from(i) * (h + gap);
                spots.push((Point2::new(-w / 2.0, hy + gap + up), Align::Left));
                spots.push((Point2::new(-w / 2.0, -hy - gap - h - up), Align::Left));
            }
            let free = |lo: Point2, hi: Point2| {
                !placed
                    .iter()
                    .any(|(a, b)| lo.x < b.x && hi.x > a.x && lo.y < b.y && hi.y > a.y)
            };
            let Some((at, align)) = spots
                .iter()
                .map(|(off, a)| (c.at + *off, *a))
                .find(|(at, _)| free(*at, *at + Point2::new(w, h)))
            else {
                return;
            };
            placed.push((at, at + Point2::new(w, h)));
            // On white, over what is seen behind.
            let pad = 0.3 * k;
            let _ = writeln!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="white" fill-opacity="0.85"/>"#,
                num(at.x - pad),
                num(-(at.y + h + pad)),
                num(w + 2.0 * pad),
                num(h + 2.0 * pad)
            );
            let _ = writeln!(
                s,
                r#"<path d="{}" {}/>"#,
                text_path(&c.label, at, Point2::new(1.0, 0.0), h, align),
                crate::lettering::paint(h, &ink)
            );
        });
    }
}

/// Whether a solid is of a pipe, a duct (with its fittings) or a riser,
/// downpipe or extract shaft: what sections draw by its axis.
fn drawn_as_line(model: &Model, owner: SolidOwner) -> bool {
    match owner {
        SolidOwner::Run(_) => true,
        SolidOwner::Device(id) => model.devices().any(|d| d.id == id && d.kind.is_vertical()),
        _ => false,
    }
}

/// The pipes, ducts, risers and downpipes of a section: what it sees of
/// them beyond the cut, as faces in `faces` (their band, or their axis),
/// and where it cuts them.
fn service_lines(
    model: &Model,
    sec: &SectionLine,
    faces: &mut Vec<(f64, Face)>,
) -> Vec<ServiceCut> {
    let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
        return Vec::new();
    };
    let o = sec.start;
    let plane = 1e-5;
    let depth_of = |p: P3| Point2::new(p[0] - o.x, p[1] - o.y).dot(look);
    let to2 = |p: P3| Point2::new(Point2::new(p[0] - o.x, p[1] - o.y).dot(u), p[2]);
    let mut cuts = Vec::new();
    // An elevation does not see what is buried: below the lowest level.
    let ground = if sec.kind == SectionKind::Elevation {
        model
            .levels()
            .iter()
            .map(|l| l.elevation)
            .fold(f64::INFINITY, f64::min)
            - 0.05
    } else {
        f64::NEG_INFINITY
    };
    // A stretch seen, from `a` to `b`, `thick` across.
    let mut seen = |owner: SolidOwner, a: P3, b: P3, thick: f64, colour: [u8; 3], duct: bool| {
        if a[2].max(b[2]) < ground {
            return;
        }
        let (da, db) = (depth_of(a), depth_of(b));
        // Clipped to what the section sees.
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (lim, keep_above) in [(plane, true), (sec.depth, false)] {
            let (fa, fb) = (da - lim, db - lim);
            let (fa, fb) = if keep_above { (fa, fb) } else { (-fa, -fb) };
            if fa < 0.0 && fb < 0.0 {
                return;
            }
            if fa < 0.0 {
                t0 = t0.max(fa / (fa - fb));
            } else if fb < 0.0 {
                t1 = t1.min(fa / (fa - fb));
            }
        }
        if t1 - t0 < 1e-9 {
            return;
        }
        let (p, q) = (lerp(a, b, t0), lerp(a, b, t1));
        let (p2, q2) = (to2(p), to2(q));
        let Some(dir) = (q2 - p2).normalized() else {
            return;
        };
        if p2.distance(q2) < 1e-3 {
            return;
        }
        let n = dir.perp_left() * (thick / 2.0);
        let (dp, dq) = (depth_of(p), depth_of(q));
        let centre = (dp + dq) / 2.0;
        faces.push((
            centre,
            Face {
                owner,
                poly: vec![p2 - n, q2 - n, q2 + n, p2 + n],
                fill: colour,
                edges: vec![(p2, q2)],
                opening_line: None,
                figure: None,
                near: dp.min(dq),
                far: f64::NAN,
                hidden: false,
                fine: false,
                service: Some((colour, duct)),
                texture: None,
            },
        ));
    };
    for r in model.runs() {
        let base = model.level(r.level).map_or(0.0, |l| l.elevation);
        let zs = r.point_elevations();
        let pts: Vec<P3> = r
            .path
            .iter()
            .zip(&zs)
            .map(|(p, z)| [p.x, p.y, base + z])
            .collect();
        let colour = r.system.color();
        let duct = r.is_duct();
        let owner = SolidOwner::Run(r.id);
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let flat = (a[2] - b[2]).abs() < 0.5 * Point2::new(a[0] - b[0], a[1] - b[1]).length();
            // Seen from the side, a duct shows its height when it lies
            // and its width when it rises.
            let thick = if duct && flat { r.height } else { r.width };
            seen(owner, a, b, thick, colour, duct);
            let (sa, sb) = (depth_of(a) - plane, depth_of(b) - plane);
            if (sa < 0.0) != (sb < 0.0) {
                let at = lerp(a, b, sa / (sa - sb));
                let half = if duct {
                    Point2::new(r.width / 2.0, r.height / 2.0)
                } else {
                    Point2::new(r.width / 2.0, r.width / 2.0)
                };
                cuts.push(ServiceCut {
                    owner,
                    at: to2(at),
                    half,
                    colour,
                    duct,
                    label: format!("{} {}", r.system.name(), r.size_text()),
                });
            }
        }
    }
    for d in model.devices().filter(|d| d.kind.is_vertical()) {
        let base = model.level(d.level).map_or(0.0, |l| l.elevation) + d.elevation;
        let a = [d.position.x, d.position.y, base];
        let b = [d.position.x, d.position.y, base + d.height];
        let colour = d.kind.system().map_or([90, 90, 90], |s| s.color());
        // A riser cut along its length is seen whole: it is drawn as seen
        // from where the section cuts it.
        let at = depth_of(a);
        let shift = if at < plane && at > -d.width.max(d.depth) / 2.0 {
            let k = plane + 1e-6 - at;
            [look.x * k, look.y * k, 0.0]
        } else {
            [0.0; 3]
        };
        let moved = |p: P3| [p[0] + shift[0], p[1] + shift[1], p[2]];
        seen(
            SolidOwner::Device(d.id),
            moved(a),
            moved(b),
            d.width,
            colour,
            d.kind == archisim_core::DeviceKind::AirShaft,
        );
    }
    cuts
}

/// The finest scale (denominator) at which a section draws the joints of
/// the façades and the bars of the reinforcement (E17).
/// The bars of an element in a section: the element, the bars cut
/// (centre and radius) and those seen along the cut (ends and radius).
type RebarCut = (SolidOwner, Vec<(Point2, f64)>, Vec<(Point2, Point2, f64)>);

pub const FINE_SCALE: f64 = 50.0;

/// The pieces of the façades a section sees, as fine edges at the depth of
/// each piece, and the bed joints of the brick it cuts.
fn facade_detail(
    model: &Model,
    sec: &SectionLine,
    faces: &mut Vec<(f64, Face)>,
    fine_lines: &mut Vec<(Point2, Point2)>,
    cuts: &[CutPiece],
) {
    let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
        return;
    };
    let o = sec.start;
    let plane = 1e-5;
    let to2 = |p: P3| Point2::new(Point2::new(p[0] - o.x, p[1] - o.y).dot(u), p[2]);
    let depth_of = |p: P3| Point2::new(p[0] - o.x, p[1] - o.y).dot(look);
    let walls: Vec<_> = model
        .walls()
        .filter(|w| model.wall_facade(w.id).is_some())
        .collect();
    if walls.is_empty() {
        return;
    }
    let idx = archisim_geom::WallIndex::new(model);
    for w in walls {
        let Some(dir) = (w.end - w.start).normalized() else {
            continue;
        };
        let n = dir.perp_left();
        let facing = n.dot(look) < -0.3;
        let cut_here = cuts
            .iter()
            .any(|c| c.3 == SolidOwner::Wall(w.id) || c.3 == SolidOwner::Facade(w.id));
        if !facing && !cut_here {
            continue;
        }
        let solids = archisim_geom::solid::wall_solids_in(&idx, w.id);
        let Some(layout) = archisim_geom::facade::facade_layout(&idx, w.id, &solids) else {
            continue;
        };
        if facing {
            for p in &layout.pieces {
                let pts: Vec<P3> = p
                    .outline
                    .iter()
                    .map(|q| layout.point(q.x, q.y, p.out))
                    .collect();
                let ds: Vec<f64> = pts.iter().map(|q| depth_of(*q)).collect();
                let near = ds.iter().copied().fold(f64::INFINITY, f64::min);
                if near < plane || ds.iter().any(|v| *v > sec.depth) {
                    continue;
                }
                let k = pts.len();
                let edges: Vec<(Point2, Point2)> = (0..k)
                    .map(|i| (to2(pts[i]), to2(pts[(i + 1) % k])))
                    .collect();
                let at = near - EDGE_LEAD;
                faces.push((
                    at,
                    Face {
                        owner: SolidOwner::Facade(w.id),
                        poly: Vec::new(),
                        fill: [0, 0, 0],
                        edges,
                        opening_line: None,
                        figure: None,
                        near: at,
                        far: f64::NAN,
                        hidden: false,
                        fine: true,
                        service: None,
                        texture: None,
                    },
                ));
            }
        }
        if cut_here {
            // The courses where the plane cuts the outer leaf: a line across
            // the cut at each bed joint.
            let Some(t) = model.wall_type(w.wall_type) else {
                continue;
            };
            let (Some(first), Some(f)) = (t.layers.first(), model.wall_facade(w.id)) else {
                continue;
            };
            let ch = f.coursing.course_height();
            for (mat, loops, _, owner) in cuts {
                if *owner != SolidOwner::Wall(w.id) || *mat != first.material {
                    continue;
                }
                for l in loops {
                    let (mut lo, mut hi) = (
                        Point2::new(f64::MAX, f64::MAX),
                        Point2::new(f64::MIN, f64::MIN),
                    );
                    for q in l {
                        lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
                        hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
                    }
                    // Only a leaf cut across (thin in the drawing).
                    if hi.x - lo.x > first.thickness * 1.6 {
                        continue;
                    }
                    let mut z = (lo.y / ch).ceil() * ch;
                    while z < hi.y - 1e-6 {
                        fine_lines.push((Point2::new(lo.x, z), Point2::new(hi.x, z)));
                        z += ch;
                    }
                }
            }
        }
    }
}

/// The members of the light frames that the section cuts, each plate's
/// outline on the plane, by element.
fn frame_detail(
    model: &Model,
    sec: &SectionLine,
    cuts: &[CutPiece],
) -> Vec<(SolidOwner, Vec<Vec<Point2>>)> {
    let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
        return Vec::new();
    };
    if model.framings().next().is_none() {
        return Vec::new();
    }
    let o = sec.start;
    let to2 = |p: P3| Point2::new(Point2::new(p[0] - o.x, p[1] - o.y).dot(u), p[2]);
    let mut by: std::collections::BTreeMap<SolidOwner, Vec<Vec<Point2>>> = Default::default();
    for m in archisim_geom::framing::all_members(model) {
        if !cuts.iter().any(|c| c.3 == m.owner) {
            continue;
        }
        let plates = archisim_geom::framing::member_cut(&m, [o.x, o.y, 0.0], [look.x, look.y, 0.0]);
        if plates.is_empty() {
            continue;
        }
        // Only within the length of the section line.
        let inside = plates.iter().flatten().all(|p| {
            let x = to2(*p).x;
            x >= -1e-6 && x <= sec.start.distance(sec.end) + 1e-6
        });
        if !inside {
            continue;
        }
        let e = by.entry(m.owner).or_default();
        for q in plates {
            e.push(q.iter().map(|p| to2(*p)).collect());
        }
    }
    by.into_iter().collect()
}

/// The bars of every element with reinforcement that the section cuts:
/// those crossing the plane as dots, those along it (within the element,
/// beyond the cut) as lines.
#[allow(clippy::type_complexity)]
fn rebar_detail(
    model: &Model,
    sec: &SectionLine,
    cuts: &[CutPiece],
) -> Vec<(SolidOwner, Vec<(Point2, f64)>, Vec<(Point2, Point2, f64)>)> {
    let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
        return Vec::new();
    };
    let o = sec.start;
    let plane = 1e-5;
    let to2 = |p: P3| Point2::new(Point2::new(p[0] - o.x, p[1] - o.y).dot(u), p[2]);
    let depth_of = |p: P3| Point2::new(p[0] - o.x, p[1] - o.y).dot(look);
    let mut out = Vec::new();
    for (id, _) in model.reinforcements() {
        let Some(owner) = archisim_geom::rebar::owner_of(model, id) else {
            continue;
        };
        if !cuts.iter().any(|c| c.3 == owner) {
            continue;
        }
        // How deep the element reaches beyond the cut.
        let reach = archisim_geom::solid::without_detail(|| match owner {
            SolidOwner::Column(c) => archisim_geom::solid::column_solids(model, c),
            SolidOwner::Beam(b) => archisim_geom::solid::beam_solids(model, b),
            SolidOwner::Footing(f) => archisim_geom::solid::footing_solids(model, f),
            SolidOwner::Slab(s) => archisim_geom::solid::slab_solids(model, s),
            _ => Vec::new(),
        })
        .iter()
        .flat_map(|s| s.triangles.iter().flatten())
        .map(|p| depth_of(*p))
        .fold(plane, f64::max);
        let mut dots = Vec::new();
        let mut lines = Vec::new();
        for g in archisim_geom::rebar::element_bars(model, id) {
            let r = g.diameter / 2.0;
            for bar in &g.bars {
                for w in bar.windows(2) {
                    let (da, db) = (depth_of(w[0]), depth_of(w[1]));
                    if (da - plane) * (db - plane) < 0.0 {
                        let k = (plane - da) / (db - da);
                        let p = [
                            w[0][0] + (w[1][0] - w[0][0]) * k,
                            w[0][1] + (w[1][1] - w[0][1]) * k,
                            w[0][2] + (w[1][2] - w[0][2]) * k,
                        ];
                        dots.push((to2(p), r));
                    } else if da >= plane && db >= plane && da <= reach && db <= reach {
                        // Along the cut, seen through it.
                        let (a, b) = (to2(w[0]), to2(w[1]));
                        if a.distance(b) > 1e-6 && (da - db).abs() < 0.2 * a.distance(b) + 1e-6 {
                            lines.push((a, b, g.diameter));
                        }
                    }
                }
            }
        }
        if !dots.is_empty() || !lines.is_empty() {
            out.push((owner, dots, lines));
        }
    }
    out
}

/// The heights a section dimensions: the floor-to-floor heights of its
/// levels, in a chain a metre left of the drawing (`left`), and, in a
/// section (not an elevation), the clear height of each room the line cuts,
/// in the middle of the room: from the top of what is cut under its floor
/// to the underside of what is cut above (a room with its own height, a
/// false ceiling, up to it).
fn heights(
    model: &Model,
    sec: &SectionLine,
    levels: &[(String, f64)],
    cuts: &[CutPiece],
    left: f64,
) -> Vec<(Vec<Point2>, f64)> {
    // Heights at which the cut pieces cross the vertical through x.
    let crossings = |x: f64| -> Vec<f64> {
        let mut v = Vec::new();
        for (_, loops, _, _) in cuts {
            for l in loops {
                let n = l.len();
                for i in 0..n {
                    let (a, b) = (l[i], l[(i + 1) % n]);
                    if (a.x <= x) != (b.x <= x) && (b.x - a.x).abs() > 1e-12 {
                        v.push(a.y + (x - a.x) / (b.x - a.x) * (b.y - a.y));
                    }
                }
            }
        }
        v
    };
    let mut out = Vec::new();
    let mut zs: Vec<f64> = levels.iter().map(|(_, z)| *z).collect();
    zs.sort_by(f64::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    if zs.len() >= 2 {
        let x = left - 1.0;
        out.push((zs.iter().map(|z| Point2::new(x, *z)).collect(), x));
    }
    if sec.kind != archisim_core::SectionKind::Section {
        return out;
    }
    let (Some(u), len) = (sec.along(), sec.start.distance(sec.end)) else {
        return out;
    };
    for r in model.rooms() {
        let Some(level) = model.level(r.level) else {
            continue;
        };
        // Where the line crosses the room's outline, along the line.
        let n = r.outline.len();
        let mut ts: Vec<f64> = Vec::new();
        for i in 0..n {
            let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
            let e = b - a;
            let denom = u.x * e.y - u.y * e.x;
            if denom.abs() < 1e-12 {
                continue;
            }
            let w = a - sec.start;
            let t = (w.x * e.y - w.y * e.x) / denom;
            let s = (w.x * u.y - w.y * u.x) / denom;
            if (0.0..1.0).contains(&s) {
                ts.push(t.clamp(0.0, len));
            }
        }
        ts.sort_by(f64::total_cmp);
        for pair in ts.chunks(2) {
            let [t0, t1] = pair else { continue };
            if t1 - t0 < 0.6 {
                continue;
            }
            let mid = (t0 + t1) / 2.0;
            if !r.contains(sec.start + u * mid) {
                continue;
            }
            let ys = crossings(mid);
            let base = level.elevation;
            // The floor: the top of what is cut just under the level.
            let z0 = ys
                .iter()
                .copied()
                .filter(|y| (*y - base).abs() <= 0.3)
                .fold(f64::NEG_INFINITY, f64::max);
            let z0 = if z0.is_finite() { z0 } else { base };
            let z1 = match r.height {
                Some(h) => base + h,
                None => {
                    let up = ys
                        .iter()
                        .copied()
                        .filter(|y| *y > z0 + 0.5)
                        .fold(f64::INFINITY, f64::min);
                    if up.is_finite() {
                        up
                    } else {
                        base + model.room_height(r)
                    }
                }
            };
            if z1 - z0 > 0.5 {
                out.push((vec![Point2::new(mid, z0), Point2::new(mid, z1)], mid));
            }
        }
    }
    out
}

/// Glass seen beyond the cut.
const GLASS: [u8; 3] = [222, 236, 243];

/// Clips a triangle to `plane <= depth <= far`; returns the polygon and
/// the edges of it that are corners of the solid.
#[allow(clippy::type_complexity)]
fn clip(
    p: &[P3; 3],
    f: &[bool; 3],
    depth_of: &dyn Fn(P3) -> f64,
    plane: f64,
    far: f64,
) -> Option<(Vec<P3>, Vec<(P3, P3)>)> {
    // Polygon as (point, flag of the edge from this point to the next).
    let mut poly: Vec<(P3, bool)> = (0..3).map(|i| (p[i], f[i])).collect();
    for (limit, keep_above) in [(plane, true), (far, false)] {
        let inside = |q: P3| {
            let v = depth_of(q);
            if keep_above {
                v >= limit
            } else {
                v <= limit
            }
        };
        let mut out: Vec<(P3, bool)> = Vec::new();
        let n = poly.len();
        for i in 0..n {
            let (a, fa) = poly[i];
            let (b, _) = poly[(i + 1) % n];
            let (ia, ib) = (inside(a), inside(b));
            if ia {
                out.push((a, fa));
            }
            if ia != ib {
                let da = depth_of(a) - limit;
                let db = depth_of(b) - limit;
                let t = da / (da - db);
                let m = lerp(a, b, t);
                // Leaving: the new edge along the limit is not drawn;
                // entering: the rest of the original edge keeps its flag.
                out.push((m, if ia { false } else { fa }));
            }
        }
        if out.len() < 3 {
            return None;
        }
        poly = out;
    }
    let n = poly.len();
    let edges = (0..n)
        .filter(|i| poly[*i].1)
        .map(|i| (poly[i].0, poly[(i + 1) % n].0))
        .collect();
    Some((poly.into_iter().map(|(q, _)| q).collect(), edges))
}

/// Chains oriented segments into closed loops. Segments that end where no
/// other starts (a layer whose inner faces are shared with the next layer)
/// are joined to the nearest free start; those joins are marked `false`
/// (a thin line between layers), the segments themselves `true`.
/// The faces between the layers of the walls, floors and roofs that the
/// section plane crosses, by element and material: a layer's own share of
/// them closes its cut.
#[allow(clippy::type_complexity)]
fn layer_joints(
    model: &Model,
    all: &[archisim_geom::solid::Solid],
    depth_of: &dyn Fn(P3) -> f64,
    plane: f64,
) -> HashMap<(SolidOwner, MaterialId), Vec<[P3; 3]>> {
    let mut owners: Vec<SolidOwner> = all
        .iter()
        .filter(|s| {
            matches!(
                s.owner,
                SolidOwner::Wall(_) | SolidOwner::Slab(_) | SolidOwner::Roof(_)
            )
        })
        .filter(|s| {
            let (mut a, mut b) = (f64::MAX, f64::MIN);
            for t in &s.triangles {
                for p in t {
                    let d = depth_of(*p) - plane;
                    a = a.min(d);
                    b = b.max(d);
                }
            }
            a < 0.0 && b > 0.0
        })
        .map(|s| s.owner)
        .collect();
    owners.sort();
    owners.dedup();
    let mut out: HashMap<(SolidOwner, MaterialId), Vec<[P3; 3]>> = HashMap::new();
    if owners.is_empty() {
        return out;
    }
    let idx = archisim_geom::WallIndex::new(model);
    for owner in owners {
        let faces = match owner {
            SolidOwner::Wall(w) => archisim_geom::solid::wall_inner_faces(&idx, w),
            SolidOwner::Slab(s) => archisim_geom::solid::slab_inner_faces(&idx, s),
            SolidOwner::Roof(r) => archisim_geom::solid::roof_inner_faces(model, r),
            _ => Vec::new(),
        };
        for f in faces {
            out.entry((owner, f.material))
                .or_default()
                .extend(f.triangles);
        }
    }
    out
}

fn chain(segments: Vec<(Point2, Point2)>) -> (Vec<Vec<Point2>>, Vec<Vec<bool>>) {
    let mut by_start: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, (a, _)) in segments.iter().enumerate() {
        by_start.entry(key2(*a)).or_default().push(i);
    }
    let ends: std::collections::HashSet<(i64, i64)> =
        segments.iter().map(|(_, b)| key2(*b)).collect();
    // Open chains are started at their beginning (a start no segment ends
    // at), so that none is split in two.
    let mut order: Vec<usize> = (0..segments.len())
        .filter(|i| !ends.contains(&key2(segments[*i].0)))
        .collect();
    order.extend((0..segments.len()).filter(|i| ends.contains(&key2(segments[*i].0))));
    let mut used = vec![false; segments.len()];
    let mut loops = Vec::new();
    let mut flags = Vec::new();
    for first in order {
        if used[first] {
            continue;
        }
        let mut pts = vec![segments[first].0];
        let mut fl = Vec::new();
        let mut cur = first;
        let start_key = key2(segments[first].0);
        loop {
            used[cur] = true;
            let end = segments[cur].1;
            fl.push(true);
            if key2(end) == start_key {
                break;
            }
            let next = by_start
                .get(&key2(end))
                .and_then(|v| v.iter().copied().find(|j| !used[*j]));
            match next {
                Some(j) => {
                    pts.push(end);
                    cur = j;
                }
                None => {
                    // Jump to the nearest free start (or close the loop).
                    pts.push(end);
                    // Only to the start of another open chain: closed
                    // loops are whole on their own.
                    let jump = (0..segments.len())
                        .filter(|j| !used[*j] && !ends.contains(&key2(segments[*j].0)))
                        .map(|j| (segments[j].0.distance(end), j))
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    match jump {
                        Some((_, j)) => {
                            fl.push(false);
                            pts.push(segments[j].0);
                            cur = j;
                        }
                        _ => {
                            fl.push(false);
                            break;
                        }
                    }
                }
            }
        }
        if pts.len() >= 3 {
            // `fl[i]` is the edge from pts[i] to pts[i + 1]; the last one
            // closes the loop.
            fl.resize(pts.len(), false);
            loops.push(pts);
            flags.push(fl);
        }
    }
    (loops, flags)
}

/// Radius of the head of a section or elevation marker, on paper (mm).
pub const MARKER_RADIUS: f64 = 4.0;

/// The heads of a section marker (where its circles are) and the
/// direction its arrows point; an elevation has one head, in the middle.
pub fn marker_heads(sec: &SectionLine, k: f64) -> Vec<Point2> {
    let Some(u) = sec.along() else {
        return Vec::new();
    };
    let r = MARKER_RADIUS * k;
    match sec.kind {
        SectionKind::Section => vec![sec.start - u * r, sec.end + u * r],
        SectionKind::Elevation => vec![sec.start + (sec.end - sec.start) * 0.5],
    }
}

/// Points a plan must include to show the markers whole.
pub fn marker_points(model: &Model, k: f64) -> Vec<Point2> {
    let r = MARKER_RADIUS * k * 2.0;
    let mut v = Vec::new();
    for sec in model.sections() {
        v.push(sec.start);
        v.push(sec.end);
        for h in marker_heads(sec, k) {
            v.extend([h + Point2::new(r, r), h + Point2::new(-r, -r)]);
        }
    }
    v
}

/// Draws the section and elevation markers in a plan: a section, a
/// dash-dot line with heavy ends and, beyond each end, a circle with its
/// name and an arrow pointing where it looks; an elevation, a thin line
/// with one circle in its middle and its arrow.
pub fn draw_markers(s: &mut String, model: &Model, k: f64) {
    let r = MARKER_RADIUS * k;
    s.push_str("<g id=\"section-marks\" stroke-linejoin=\"round\">\n");
    for sec in model.sections() {
        let (Some(u), Some(look)) = (sec.along(), sec.looks()) else {
            continue;
        };
        let (a, b) = (sec.start, sec.end);
        match sec.kind {
            SectionKind::Section => {
                let _ = writeln!(
                    s,
                    r#"<path d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-dasharray="{} {} {} {}"/>"#,
                    pt(a),
                    pt(b),
                    num(pens().thin * k),
                    num(10.0 * k),
                    num(1.5 * k),
                    num(1.0 * k),
                    num(1.5 * k)
                );
                let end = (6.0 * k).min(a.distance(b) / 2.0);
                let _ = writeln!(
                    s,
                    r#"<path d="M{} L{} M{} L{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                    pt(a),
                    pt(a + u * end),
                    pt(b),
                    pt(b - u * end),
                    num(pens().cut * k)
                );
            }
            SectionKind::Elevation => {
                let _ = writeln!(
                    s,
                    r#"<path d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-dasharray="{} {}"/>"#,
                    pt(a),
                    pt(b),
                    num(pens().thin * k),
                    num(2.0 * k),
                    num(1.5 * k)
                );
            }
        }
        let label: String = match sec.kind {
            SectionKind::Section => sec.name.clone(),
            SectionKind::Elevation => sec.name.chars().take(1).collect(),
        };
        let th = 2.5 * k;
        for h in marker_heads(sec, k) {
            let apex = h + look * (r * 1.9);
            let _ = writeln!(
                s,
                r#"<path d="M{} L{} L{} Z" fill="{INK}" stroke="{INK}" stroke-width="{}"/><circle cx="{}" cy="{}" r="{}" fill="white" stroke="{INK}" stroke-width="{}"/><path d="{}" {}/>"#,
                pt(h + u * r),
                pt(apex),
                pt(h - u * r),
                num(pens().thin * k),
                num(h.x),
                num(-h.y),
                num(r),
                num(pens().view * k),
                text_path(
                    &label,
                    h - Point2::new(0.0, th / 2.0),
                    Point2::new(1.0, 0.0),
                    th,
                    Align::Centre
                ),
                crate::lettering::paint(th, INK)
            );
        }
    }
    s.push_str("</g>\n");
}

/// The four elevations of a model (north, south, east and west), each a
/// few metres outside it, looking at it, wide and deep enough to see it
/// whole. Names that are taken are skipped.
pub fn elevations_around(model: &Model) -> Vec<NewSection> {
    // The building, not the plot: its walls, floors, roofs, curtain
    // walls, columns and stairs (not the furniture, the plants, the
    // neighbours' masses or the street, nor their 3D).
    let mut lo = Point2::new(f64::INFINITY, f64::INFINITY);
    let mut hi = Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut grow = |q: Point2, r: f64| {
        lo = Point2::new(lo.x.min(q.x - r), lo.y.min(q.y - r));
        hi = Point2::new(hi.x.max(q.x + r), hi.y.max(q.y + r));
    };
    for w in model.walls() {
        let t = model.wall_type(w.wall_type).map_or(0.0, |t| t.thickness());
        grow(w.start, t);
        grow(w.end, t);
    }
    for s in model.slabs() {
        s.outline.iter().for_each(|q| grow(*q, 0.0));
    }
    for r in model.roofs() {
        r.outline.iter().for_each(|q| grow(*q, r.overhang));
    }
    for c in model.curtain_walls() {
        grow(c.start, 0.1);
        grow(c.end, 0.1);
    }
    for c in model.columns() {
        grow(c.position, 0.3);
    }
    for s in model.stairs() {
        s.path.iter().for_each(|q| grow(*q, s.width));
    }
    if !lo.x.is_finite() {
        // Nothing built yet: what there is.
        let solids =
            archisim_geom::solid::with_plant_detail(archisim_core::flora::Lod::Medium, || {
                archisim_geom::solid::without_detail(|| model_solids(model))
            })
            .into_iter()
            .filter(|s| !matches!(s.owner, archisim_geom::solid::SolidOwner::Terrain(_)));
        for solid in solids {
            for t in &solid.triangles {
                for p in t {
                    lo = Point2::new(lo.x.min(p[0]), lo.y.min(p[1]));
                    hi = Point2::new(hi.x.max(p[0]), hi.y.max(p[1]));
                }
            }
        }
    }
    if !lo.x.is_finite() {
        return Vec::new();
    }
    let gap = 3.0;
    let side = 1.0;
    let w = hi.x - lo.x;
    let d = hi.y - lo.y;
    let p = Point2::new;
    let all = [
        // Seen from the north, looking south: east is on the left.
        (
            "Norte",
            p(hi.x + side, hi.y + gap),
            p(lo.x - side, hi.y + gap),
            d + 2.0 * gap,
        ),
        (
            "Sur",
            p(lo.x - side, lo.y - gap),
            p(hi.x + side, lo.y - gap),
            d + 2.0 * gap,
        ),
        (
            "Este",
            p(hi.x + gap, lo.y - side),
            p(hi.x + gap, hi.y + side),
            w + 2.0 * gap,
        ),
        (
            "Oeste",
            p(lo.x - gap, hi.y + side),
            p(lo.x - gap, lo.y - side),
            w + 2.0 * gap,
        ),
    ];
    // Named by where they face on the compass, not on the sheet: with the
    // true north turned, the elevation seen from the plan's top may be the
    // east one.
    let names = ["Norte", "Este", "Sur", "Oeste"];
    let north = model.true_north();
    let all = all.map(|(name, start, end, depth)| {
        // The side it is seen from, in plan, as an angle clockwise from up.
        let from = match name {
            "Norte" => 0.0,
            "Este" => 90.0,
            "Sur" => 180.0,
            _ => 270.0,
        };
        let bearing = (from - north.to_degrees()).rem_euclid(360.0);
        let k = ((bearing / 90.0).round() as usize) % 4;
        (names[k], start, end, depth)
    });
    all.into_iter()
        .filter(|(name, ..)| {
            !model
                .sections()
                .any(|s| s.kind == SectionKind::Elevation && s.name == *name)
        })
        .map(|(name, start, end, depth)| NewSection {
            name: name.into(),
            kind: SectionKind::Elevation,
            start,
            end,
            depth,
        })
        .collect()
}

/// Writes a section drawing to SVG, with the same options as a plan
/// (scale, viewport for the screen, thin lines).
/// Spacing of the points that decide what is hidden (m).
const HIDING_STEP: f64 = 0.025;
/// Most points: a larger drawing spaces them more.
const HIDING_POINTS: f64 = 4.0e6;

/// Marks what is seen beyond the cut but entirely behind opaque faces
/// (the furniture inside a house in its elevation, the back of things):
/// painted far to near, it would be covered anyway, and drawing it made
/// sections and elevations slow. On a grid of points over the drawing,
/// each point keeps the farthest depth of the nearest opaque face over
/// it; what has every point round it, with a margin, covered nearer than
/// itself is hidden. Only a gap narrower than the spacing (2.5 cm) could
/// let something unseen through, and its edges are drawn anyway.
fn mark_hidden(faces: &mut [(f64, Face)], lo: Point2, hi: Point2) {
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    if !(w > 0.0 && h > 0.0) || faces.is_empty() {
        return;
    }
    let step = HIDING_STEP.max((w * h / HIDING_POINTS).sqrt());
    let nx = (w / step).ceil() as usize + 1;
    let ny = (h / step).ceil() as usize + 1;
    let mut front = vec![f64::INFINITY; nx * ny];
    // The first point at or after `v`, and the last at or before it.
    let first = |v: f64, from: f64, n: usize| (((v - from) / step).ceil().max(0.0) as usize).min(n);
    let last = |v: f64, from: f64, n: usize| {
        let k = ((v - from) / step).floor();
        if k < 0.0 {
            None
        } else {
            Some((k as usize).min(n - 1))
        }
    };
    for (_, f) in faces.iter() {
        if f.far.is_nan() || f.poly.len() < 3 {
            continue;
        }
        let poly = &f.poly;
        let turn = twice_area(poly).signum();
        if turn == 0.0 {
            continue;
        }
        let inside = |p: Point2| {
            let n = poly.len();
            (0..n).all(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) * turn >= -1e-12
            })
        };
        let (mut a, mut b) = (poly[0], poly[0]);
        for p in poly {
            a = Point2::new(a.x.min(p.x), a.y.min(p.y));
            b = Point2::new(b.x.max(p.x), b.y.max(p.y));
        }
        let (Some(i1), Some(j1)) = (last(b.x, lo.x, nx), last(b.y, lo.y, ny)) else {
            continue;
        };
        for j in first(a.y, lo.y, ny)..=j1 {
            for i in first(a.x, lo.x, nx)..=i1 {
                let p = Point2::new(lo.x + i as f64 * step, lo.y + j as f64 * step);
                if inside(p) {
                    let c = &mut front[j * nx + i];
                    *c = c.min(f.far);
                }
            }
        }
    }
    for (_, f) in faces.iter_mut() {
        if !f.near.is_finite() {
            continue;
        }
        let pts = f
            .poly
            .iter()
            .copied()
            .chain(f.edges.iter().flat_map(|(a, b)| [*a, *b]));
        let mut any = false;
        let (mut a, mut b) = (
            Point2::new(f64::MAX, f64::MAX),
            Point2::new(f64::MIN, f64::MIN),
        );
        for p in pts {
            any = true;
            a = Point2::new(a.x.min(p.x), a.y.min(p.y));
            b = Point2::new(b.x.max(p.x), b.y.max(p.y));
        }
        if !any {
            continue;
        }
        // Two points of margin (its lines are drawn with a width), and at
        // least one point on each side of it.
        let margin = 2.0 * step;
        let (i0, j0) = (
            (((a.x - margin - lo.x) / step).floor().max(0.0) as usize).min(nx - 1),
            (((a.y - margin - lo.y) / step).floor().max(0.0) as usize).min(ny - 1),
        );
        let (i1, j1) = (
            (((b.x + margin - lo.x) / step).ceil().max(0.0) as usize).min(nx - 1),
            (((b.y + margin - lo.y) / step).ceil().max(0.0) as usize).min(ny - 1),
        );
        let limit = f.near - 0.005;
        f.hidden = (j0..=j1).all(|j| (i0..=i1).all(|i| front[j * nx + i] < limit));
    }
}

/// Faces under this area (m², a square millimetre) are not drawn: faces
/// seen edge-on, a fraction of a pixel at any scale, and an elevation has
/// thousands of them.
const SLIVER: f64 = 1e-6;

/// Twice the signed area of a polygon (positive anticlockwise).
fn twice_area(poly: &[Point2]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// Whether a face is too small to be seen.
fn sliver(poly: &[Point2]) -> bool {
    twice_area(poly).abs() * 0.5 < SLIVER
}

/// What is seen beyond, waiting to be written in order: the faces of one
/// colour in a row as a single path (an elevation has tens of thousands
/// of them, and one element each made its picture slow to draw), then
/// the loose edges after them, together.
#[derive(Default)]
struct Pending {
    fill: Option<[u8; 3]>,
    faces: String,
    edges: String,
}

impl Pending {
    /// Adds a face, after what is waiting: it joins the faces waiting if
    /// it has their colour and no edge came between them.
    fn face(&mut self, out: &mut String, fill: [u8; 3], poly: &[Point2], k: f64) {
        if !self.edges.is_empty() || self.fill != Some(fill) {
            self.flush(out, k);
            self.fill = Some(fill);
        }
        // All turning the same way: in one path (non-zero rule) two faces
        // turning opposite ways would cancel out where they overlap.
        if twice_area(poly) < 0.0 {
            let back: Vec<Point2> = poly.iter().rev().copied().collect();
            self.faces.push_str(&path(&back));
        } else {
            self.faces.push_str(&path(poly));
        }
        self.faces.push(' ');
    }

    /// Writes what is waiting, faces first.
    fn flush(&mut self, out: &mut String, k: f64) {
        if let (Some([r, g, b]), false) = (self.fill, self.faces.is_empty()) {
            let _ = writeln!(
                out,
                r#"<path d="{}" fill="rgb({r},{g},{b})" stroke="rgb({r},{g},{b})" stroke-width="{}"/>"#,
                self.faces.trim_end(),
                num(0.15 * k)
            );
        }
        self.faces.clear();
        self.fill = None;
        if !self.edges.is_empty() {
            let _ = writeln!(
                out,
                r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                self.edges.trim_end(),
                num(pens().view * k)
            );
            self.edges.clear();
        }
    }
}

pub fn render_section(model: &Model, d: &SectionDrawing, options: &PlanOptions) -> String {
    if options.style.discipline.is_some() {
        let mut o = options.clone();
        o.style = options.style.effective().into_owned();
        o.style.discipline = None;
        return render_section(model, d, &o);
    }
    let _font = crate::lettering::use_font(model.graphics.font);
    let look = crate::presentation::style_of(model, &options.style);
    let pens = options
        .pens
        .unwrap_or_else(|| crate::presentation::pens(model, look, options.scale));
    crate::set_pens(pens);
    let _greyed = crate::dim::begin(model, &options.style);
    let _poche = crate::presentation::begin(look);
    let mut svg = render_section_inner(model, d, options);
    crate::set_pens(archisim_core::Pens::FINE);
    if let Some(p) = look {
        svg = crate::presentation::apply(&svg, p);
    }
    let accented = look.and_then(|p| p.accented(&options.style));
    let graphics = accented.as_ref().unwrap_or(&options.style);
    if !graphics.overrides.is_empty() {
        svg = crate::overrides::apply(&svg, graphics);
    }
    svg
}

/// The lines, texts and dimensions drawn by hand on a section or elevation.
fn draw_annotations(
    s: &mut String,
    model: &Model,
    id: archisim_core::SectionId,
    options: &PlanOptions,
) {
    let k = options.scale / 1000.0;
    s.push_str("<g data-cat=\"drafting\">\n");
    crate::drafting::draw_drafts(
        s,
        model,
        archisim_core::ViewRef::Section(id),
        k,
        options.viewport,
        options.px_per_mm.is_none(),
        &options.style.hidden_layers,
        false,
        None,
    );
    s.push_str("</g>\n");
    let dims: Vec<&archisim_core::Dimension> = model.dimensions_in_section(id).collect();
    if !dims.is_empty() {
        s.push_str("<g data-cat=\"dimensions\">\n");
        for d in dims {
            annotate::draw_dimension(s, d, k);
        }
        s.push_str("</g>\n");
    }
}

/// The usual scale of a construction detail: its numbered materials are
/// first made for it (W10, as ArchKit).
pub const LEGEND_SCALE: f64 = 20.0;

/// The cut materials of a detail, numbered left to right as they are
/// first met, each with a point inside its largest piece.
/// A polygon clipped to the box `lo`–`hi` (Sutherland–Hodgman).
fn clip_to_box(poly: &[Point2], lo: Point2, hi: Point2) -> Vec<Point2> {
    let mut out: Vec<Point2> = poly.to_vec();
    // Each side of the box: which side a point is on, and where a segment
    // crosses it.
    let sides: [(usize, f64, bool); 4] = [
        (0, lo.x, true),
        (0, hi.x, false),
        (1, lo.y, true),
        (1, hi.y, false),
    ];
    for (axis, at, keep_above) in sides {
        let coord = |p: &Point2| if axis == 0 { p.x } else { p.y };
        let inside = |p: &Point2| {
            if keep_above {
                coord(p) >= at
            } else {
                coord(p) <= at
            }
        };
        let input = std::mem::take(&mut out);
        let n = input.len();
        for i in 0..n {
            let (a, b) = (input[i], input[(i + 1) % n]);
            let (ia, ib) = (inside(&a), inside(&b));
            if ia {
                out.push(a);
            }
            if ia != ib {
                let t = (at - coord(&a)) / (coord(&b) - coord(&a));
                out.push(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
            }
        }
        if out.len() < 3 {
            return Vec::new();
        }
    }
    out
}

/// The materials a section cuts, numbered left to right as they are
/// first met, each with a point inside its largest piece and its number a
/// little up and to its right (clear of the others), on paper at `scale`:
/// what a view's legend starts from (`Model::set_detail_legend`). Within
/// `frame` only, if given (a detail's zone).
pub fn number_materials(
    model: &Model,
    d: &SectionDrawing,
    frame: Option<(Point2, Point2)>,
    scale: f64,
) -> Vec<archisim_core::DetailMark> {
    let k = scale / 1000.0;
    let mut best: HashMap<MaterialId, (f64, Point2)> = HashMap::new();
    for (mat, loops, _, owner) in &d.cuts {
        if crate::dim::is_hidden(owner.id()) {
            continue;
        }
        for whole in loops {
            let clipped;
            let l: &[Point2] = match frame {
                Some((lo, hi)) => {
                    clipped = clip_to_box(whole, lo, hi);
                    &clipped
                }
                None => whole,
            };
            if l.len() < 3 {
                continue;
            }
            let area = twice_area(l).abs() / 2.0;
            if area < 1e-6 {
                continue;
            }
            let n = l.len() as f64;
            let c = Point2::new(
                l.iter().map(|p| p.x).sum::<f64>() / n,
                l.iter().map(|p| p.y).sum::<f64>() / n,
            );
            let at = if inside(c, l) { c } else { l[0] };
            let e = best.entry(*mat).or_insert((0.0, at));
            if area > e.0 {
                *e = (area, at);
            }
        }
    }
    let mut list: Vec<(MaterialId, Point2)> = best.into_iter().map(|(m, (_, p))| (m, p)).collect();
    list.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(b.1.y.total_cmp(&a.1.y)));
    let r = archisim_core::DetailLegend::default().size * k;
    let mut placed: Vec<Point2> = Vec::new();
    list.into_iter()
        .filter_map(|(m, p)| Some((m, model.material(m)?.name.clone(), p)))
        .take(40)
        .enumerate()
        .map(|(i, (material, text, anchor))| {
            let mut label = Point2::new(anchor.x + 3.5 * k, anchor.y + 3.5 * k);
            while placed.iter().any(|q| q.distance(label) < 2.0 * r + 0.6 * k) {
                label.y += 2.0 * r + 0.8 * k;
            }
            placed.push(label);
            archisim_core::DetailMark {
                number: i as u32 + 1,
                material,
                text,
                anchor,
                label,
            }
        })
        .collect()
}

/// The legend's size on paper at `k`: its width and height (metres of
/// the drawing).
pub fn legend_size(l: &archisim_core::DetailLegend, k: f64) -> (f64, f64) {
    let h = l.text_size * k;
    let lines = l.marks.len() + usize::from(!l.title.is_empty());
    let w = l
        .marks
        .iter()
        .map(|m| format!("{}  {}", m.number, m.text))
        .chain((!l.title.is_empty()).then(|| l.title.clone()))
        .map(|t| crate::lettering::text_width(&t, h))
        .fold(0.0, f64::max)
        + 4.0 * k;
    (w, lines as f64 * 1.7 * h + 1.6 * k)
}

/// Where a legend's top left corner goes, beside `frame` (lower left and
/// upper right corners) as it says, or where it was put.
pub fn legend_corner(l: &archisim_core::DetailLegend, frame: (Point2, Point2), k: f64) -> Point2 {
    let (w, tall) = legend_size(l, k);
    let (lo, hi) = frame;
    let gap = 4.0 * k;
    match l.place {
        archisim_core::LegendPlace::Right => Point2::new(hi.x + gap, hi.y),
        archisim_core::LegendPlace::Left => Point2::new(lo.x - gap - w, hi.y),
        archisim_core::LegendPlace::Above => Point2::new(lo.x, hi.y + gap + tall),
        archisim_core::LegendPlace::Below => Point2::new(lo.x, lo.y - gap),
        archisim_core::LegendPlace::At(p) => p,
    }
}

/// The outline of a number's shape round `c`, radius `r`.
fn mark_outline(shape: archisim_core::MarkShape, c: Point2, r: f64) -> Option<Vec<Point2>> {
    use archisim_core::MarkShape;
    let corners = |n: usize, turn: f64| {
        (0..n)
            .map(|i| {
                let a = turn + std::f64::consts::TAU * i as f64 / n as f64;
                Point2::new(c.x + r * a.cos(), c.y + r * a.sin())
            })
            .collect::<Vec<_>>()
    };
    match shape {
        MarkShape::Circle => None,
        MarkShape::Square => Some(vec![
            Point2::new(c.x - r, c.y - r),
            Point2::new(c.x + r, c.y - r),
            Point2::new(c.x + r, c.y + r),
            Point2::new(c.x - r, c.y + r),
        ]),
        MarkShape::Hexagon => Some(corners(6, 0.0)),
        MarkShape::Plain => Some(Vec::new()),
    }
}

/// A view's numbers by their materials, with their leaders, and its
/// legend with its top left corner at `corner`.
fn draw_legend(s: &mut String, l: &archisim_core::DetailLegend, corner: Point2, k: f64) {
    if l.marks.is_empty() {
        return;
    }
    s.push_str("<g id=\"legend\" data-cat=\"annotations\">\n");
    let r = l.size * k;
    let h = l.text_size * k;
    let (w, tall) = legend_size(l, k);
    let _ = writeln!(
        s,
        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="white" fill-opacity="0.92" stroke="{INK}" stroke-width="{}"/>"#,
        num(corner.x - 2.0 * k),
        num(-(corner.y + 1.5 * k)),
        num(w + 2.0 * k),
        num(tall + 1.5 * k),
        num(pens().thin * k)
    );
    let x = corner.x;
    let mut y = corner.y;
    let line = |s: &mut String, text: &str, y: f64| {
        let _ = writeln!(
            s,
            r#"<path d="{}" {}/>"#,
            text_path(
                text,
                Point2::new(x, y - h),
                Point2::new(1.0, 0.0),
                h,
                Align::Left
            ),
            crate::lettering::paint(h, INK)
        );
    };
    if !l.title.is_empty() {
        line(s, &l.title.to_uppercase(), y);
        y -= 1.7 * h;
    }
    for m in &l.marks {
        line(s, &format!("{}  {}", m.number, m.text), y);
        y -= 1.7 * h;
    }
    for m in &l.marks {
        let ball = m.label;
        let toward = Point2::new(ball.x - m.anchor.x, ball.y - m.anchor.y);
        let len = (toward.x * toward.x + toward.y * toward.y).sqrt().max(1e-9);
        // The leader stops at the shape (or under the number alone).
        let stop = match l.shape {
            archisim_core::MarkShape::Plain => 0.6 * h,
            _ => r,
        };
        let edge = Point2::new(
            ball.x - toward.x / len * stop,
            ball.y - toward.y / len * stop,
        );
        if len > stop {
            let _ = writeln!(
                s,
                r#"<path class="callout" d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                pt(m.anchor),
                pt(edge),
                num(pens().thin * k)
            );
        }
        let _ = writeln!(
            s,
            r#"<circle cx="{}" cy="{}" r="{}" fill="{INK}"/>"#,
            num(m.anchor.x),
            num(-m.anchor.y),
            num(0.45 * k)
        );
        match mark_outline(l.shape, ball, r) {
            None => {
                let _ = writeln!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="{}" fill="white" stroke="{INK}" stroke-width="{}"/>"#,
                    num(ball.x),
                    num(-ball.y),
                    num(r),
                    num(pens().thin * k)
                );
            }
            Some(p) if p.len() >= 3 => {
                let _ = writeln!(
                    s,
                    r#"<path d="{}" fill="white" stroke="{INK}" stroke-width="{}"/>"#,
                    path(&p),
                    num(pens().thin * k)
                );
            }
            Some(_) => {}
        }
        let size = (0.9 * h).min(1.3 * r);
        let _ = writeln!(
            s,
            r#"<path d="{}" {}/>"#,
            text_path(
                &m.number.to_string(),
                Point2::new(ball.x, ball.y - 0.45 * size),
                Point2::new(1.0, 0.0),
                size,
                Align::Centre
            ),
            crate::lettering::paint(size, INK)
        );
    }
    s.push_str("</g>\n");
}

fn render_section_inner(model: &Model, d: &SectionDrawing, options: &PlanOptions) -> String {
    let k = options.scale / 1000.0;
    let margin = options.margin_mm * k;
    // The view's numbered materials and legend, if it has them.
    let legend = options
        .legend
        .or(d.section.map(|s| s.0))
        .and_then(|v| model.detail_legend(v))
        .filter(|l| !l.marks.is_empty());
    let frame = options.legend_frame.unwrap_or((d.lo, d.hi));
    let corner = legend.map(|l| legend_corner(l, frame, k));
    let (vb_x, vb_y, vb_w, vb_h) = match options.viewport {
        Some((lo, hi)) => (
            lo.x,
            -hi.y,
            (hi.x - lo.x).max(1e-9),
            (hi.y - lo.y).max(1e-9),
        ),
        None => {
            let extra = d.labels_reach(options.scale); // the level labels
            let (mut lo, mut hi) = (
                Point2::new(d.lo.x - margin, d.lo.y - margin - 4.0 * TEXT_SIZE * k),
                Point2::new(d.hi.x + margin + extra, d.hi.y + margin),
            );
            // The legend and the numbers on the page too.
            if let (Some(l), Some(c)) = (legend, corner) {
                let (w, tall) = legend_size(l, k);
                let r = l.size * k;
                let pts = [c, Point2::new(c.x + w, c.y - tall)].into_iter().chain(
                    l.marks.iter().flat_map(|m| {
                        [
                            Point2::new(m.label.x - r, m.label.y - r),
                            Point2::new(m.label.x + r, m.label.y + r),
                        ]
                    }),
                );
                for p in pts {
                    lo = Point2::new(lo.x.min(p.x - margin), lo.y.min(p.y - margin));
                    hi = Point2::new(hi.x.max(p.x + margin), hi.y.max(p.y + margin));
                }
            }
            (lo.x, -hi.y, hi.x - lo.x, hi.y - lo.y)
        }
    };
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{:.2}mm" height="{:.2}mm" viewBox="{} {} {} {}">"#,
        vb_w / k,
        vb_h / k,
        num(vb_x),
        num(vb_y),
        num(vb_w),
        num(vb_h)
    );
    if options.viewport.is_none() {
        let _ = writeln!(
            s,
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="white"/>"#,
            num(vb_x),
            num(vb_y),
            num(vb_w),
            num(vb_h)
        );
    }
    let visible = |poly: &[Point2]| match options.viewport {
        Some((lo, hi)) => poly.iter().any(|p| {
            p.x >= lo.x - 1.0 && p.x <= hi.x + 1.0 && p.y >= lo.y - 1.0 && p.y <= hi.y + 1.0
        }),
        None => true,
    };

    // Plants drawn in colour in a presentation view, in lines otherwise.
    let presenting = crate::presentation::style_of(model, &options.style).is_some();
    // Beyond: far to near.
    s.push_str("<g id=\"beyond\" stroke-linejoin=\"round\" stroke-linecap=\"round\">\n");
    let mut edges = Pending::default();
    let flush = |s: &mut String, edges: &mut Pending| edges.flush(s, k);
    // One face of what is seen beyond, into `out` (its loose edges into
    // `edges`, drawn together).
    let face = |out: &mut String, edges: &mut Pending, f: &Face| {
        if let Some(fig) = &f.figure {
            if !visible(&f.poly) {
                return;
            }
            flush(out, edges);
            match fig {
                Figure::Plant {
                    object,
                    at,
                    toward,
                    flip,
                } => {
                    if let Some(marks) =
                        model.plant_side_marks(*object, *toward, presenting, options.scale)
                    {
                        let world = |p: [f64; 2]| {
                            Point2::new(at.x + if *flip { -p[0] } else { p[0] }, at.y + p[1])
                        };
                        crate::draw_marks(out, model, marks, &world, k);
                    }
                }
                Figure::Body { pieces, outline } => {
                    draw_body(out, model, pieces, outline, presenting, k);
                }
                Figure::Custom {
                    object,
                    at,
                    toward,
                    flip,
                } => {
                    if let Some(shown) = model.shown_figure(*object, *toward, presenting) {
                        draw_custom(out, &shown, *at, *flip, k);
                    }
                }
            }
            return;
        }
        if let Some((colour, duct)) = f.service {
            if !visible(&f.poly) {
                return;
            }
            flush(out, edges);
            let ink = crate::services::hex(colour);
            let thick = f.poly[0].distance(f.poly[3]);
            if duct || thick > 1.2 * k {
                // Its band, tinted, with its two sides.
                let tint = colour.map(|c| (255.0 - (255.0 - f64::from(c)) * 0.25) as u8);
                let _ = writeln!(
                    out,
                    r#"<path d="{}" fill="{}" stroke="{ink}" stroke-width="{}"/>"#,
                    path(&f.poly),
                    crate::services::hex(tint),
                    num(pens().view * k)
                );
            } else {
                let (a, b) = f.edges[0];
                let _ = writeln!(
                    out,
                    r#"<path d="M{} L{}" fill="none" stroke="{ink}" stroke-width="{}" stroke-linecap="round"/>"#,
                    pt(a),
                    pt(b),
                    num(pens().cut * k)
                );
            }
            return;
        }
        if let Some(dashed) = f.opening_line {
            flush(out, edges);
            let mut dashes = String::new();
            for (a, b) in &f.edges {
                if visible(&[*a, *b]) {
                    let _ = write!(dashes, "M{} L{} ", pt(*a), pt(*b));
                }
            }
            if !dashes.is_empty() {
                let pattern = if dashed {
                    format!(r#" stroke-dasharray="{} {}""#, num(2.0 * k), num(1.0 * k))
                } else {
                    String::new()
                };
                let _ = writeln!(
                    out,
                    r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}"{pattern}/>"#,
                    dashes.trim_end(),
                    num(pens().thin * k),
                );
            }
            return;
        }
        if f.poly.is_empty() {
            for (a, b) in &f.edges {
                if visible(&[*a, *b]) {
                    let _ = write!(edges.edges, "M{} L{} ", pt(*a), pt(*b));
                }
            }
            return;
        }
        if !visible(&f.poly) || sliver(&f.poly) {
            return;
        }
        edges.face(out, f.fill, &f.poly, k);
        if let Some(t) = f.texture.filter(|_| crate::textured()) {
            // Over its face, under whatever is nearer.
            edges.flush(out, k);
            let h = archisim_core::Hatch {
                loops: vec![archisim_core::Polyline::straight(f.poly.clone(), true)],
                pattern: t,
                scale: 1.0,
                angle: 0.0,
                background: None,
                opacity: 1.0,
            };
            crate::drafting::draw_hatch(out, &h, "#787878", &num(pens().hatch * k), k);
        }
    };
    // Hidden faces stay out unless some elements are hidden from the
    // view: what hid them may be among those.
    let all_faces = !options.style.hidden_disciplines.is_empty();
    let fine = options.scale <= FINE_SCALE + 1e-9;
    for f in &d.faces {
        if crate::dim::is_hidden(f.owner.id()) || (f.hidden && !all_faces) || (f.fine && !fine) {
            continue;
        }
        if crate::dim::is_dimmed(f.owner.id()) {
            // In grey, on its own.
            flush(&mut s, &mut edges);
            let (mut t, mut te) = (String::new(), Pending::default());
            face(&mut t, &mut te, f);
            flush(&mut t, &mut te);
            s.push_str(&crate::dim::grey(&t));
        } else {
            face(&mut s, &mut edges, f);
        }
    }
    flush(&mut s, &mut edges);
    s.push_str("</g>\n");

    // The cut, over everything.
    s.push_str("<g id=\"cut\" stroke-linejoin=\"miter\">\n");
    for (ci, (mat, loops, _, owner)) in d.cuts.iter().enumerate() {
        let Some(material) = model.material(*mat) else {
            continue;
        };
        crate::dim::element(&mut s, owner.id(), |s| {
            for (li, l) in loops.iter().enumerate() {
                if visible(l) {
                    fill_cut(s, material, l, &format!("cut-{ci}-{li}"), k);
                }
            }
        });
    }
    for (_, loops, flags, owner) in &d.cuts {
        if crate::dim::is_hidden(owner.id()) {
            continue;
        }
        let greyed = crate::dim::is_dimmed(owner.id());
        let mut t = String::new();
        let out = if greyed { &mut t } else { &mut s };
        for (l, fl) in loops.iter().zip(flags) {
            if !visible(l) {
                continue;
            }
            let (mut heavy, mut thin) = (String::new(), String::new());
            let n = l.len();
            for i in 0..n {
                let (a, b) = (l[i], l[(i + 1) % n]);
                let target = if fl[i] { &mut heavy } else { &mut thin };
                let _ = write!(target, "M{} L{} ", pt(a), pt(b));
            }
            for (d_, w) in [(thin, pens().thin), (heavy, pens().cut)] {
                if !d_.is_empty() {
                    let _ = writeln!(
                        out,
                        r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-linecap="round"/>"#,
                        d_.trim_end(),
                        num(w * k)
                    );
                }
            }
        }
        if greyed {
            s.push_str(&crate::dim::grey(&t));
        }
    }
    draw_service_cuts(&mut s, d, fine, k, &visible);
    // The bed joints of the brick cut and the bars, at a fine scale (E17).
    if fine {
        let mut joints = String::new();
        for (a, b) in &d.fine_lines {
            if visible(&[*a, *b]) {
                let _ = write!(joints, "M{} L{} ", pt(*a), pt(*b));
            }
        }
        if !joints.is_empty() {
            let _ = writeln!(
                s,
                r#"<path d="{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                joints.trim_end(),
                num(pens().thin * k)
            );
        }
        for (owner, plates) in &d.frames {
            if crate::dim::is_hidden(owner.id()) {
                continue;
            }
            let mut d = String::new();
            for q in plates {
                if visible(q) {
                    d.push_str(&path(q));
                    d.push(' ');
                }
            }
            if !d.is_empty() {
                let _ = writeln!(
                    s,
                    r#"<path class="frame-cut" d="{}" fill="white" stroke="{INK}" stroke-width="{}"/>"#,
                    d.trim_end(),
                    num(pens().thin * k)
                );
            }
        }
        for (owner, dots, lines) in &d.rebar {
            if crate::dim::is_hidden(owner.id()) {
                continue;
            }
            for (c, r) in dots {
                if visible(&[*c]) {
                    let _ = writeln!(
                        s,
                        r#"<circle cx="{}" cy="{}" r="{}" fill="{INK}"/>"#,
                        num(c.x),
                        num(-c.y),
                        num(r.max(0.25 * k))
                    );
                }
            }
            for (a, b, dia) in lines {
                if visible(&[*a, *b]) {
                    let _ = writeln!(
                        s,
                        r#"<path d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-linecap="round"/>"#,
                        pt(*a),
                        pt(*b),
                        num(dia.max(pens().view * k))
                    );
                }
            }
        }
    }
    s.push_str("</g>\n");

    crate::grids::draw_section_grids(&mut s, &d.grids, d.lo.y, d.hi.y, k);
    // Levels.
    if !d.heights.is_empty() {
        s.push_str("<g id=\"heights\">\n");
        for (points, x) in &d.heights {
            let mid = (points[0].y + points[points.len() - 1].y) / 2.0;
            let dim = archisim_core::Dimension {
                id: archisim_core::DimensionId(0),
                level: archisim_core::LevelId(0),
                points: points.clone(),
                direction: Point2::new(0.0, 1.0),
                position: Point2::new(*x, mid),
                anchors: vec![None; points.len()],
                section: None,
            };
            annotate::draw_dimension(&mut s, &dim, k);
        }
        s.push_str("</g>\n");
    }
    s.push_str("<g id=\"levels\">\n");
    let (x0, x1) = (d.lo.x - 1.0, d.hi.x + 1.0);
    for (name, z) in &d.levels {
        let _ = writeln!(
            s,
            r#"<path d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-dasharray="{} {} {} {}"/>"#,
            pt(Point2::new(x0, *z)),
            pt(Point2::new(x1, *z)),
            num(pens().thin * k),
            num(8.0 * k),
            num(1.5 * k),
            num(1.0 * k),
            num(1.5 * k)
        );
        let label = format!("{} {}", annotate::format_elevation(*z), name);
        let h = annotate::TEXT_HEIGHT * k;
        let _ = writeln!(
            s,
            r#"<path d="{}" {}/>"#,
            text_path(
                &label,
                Point2::new(x1 + 0.5 * k, *z + 0.8 * k),
                Point2::new(1.0, 0.0),
                h,
                Align::Left
            ),
            crate::lettering::paint(h, INK)
        );
    }
    s.push_str("</g>\n");
    if let (Some(l), Some(c)) = (legend, corner) {
        draw_legend(&mut s, l, c, k);
    }
    // What was drawn and dimensioned over it by hand.
    if let Some(id) = d.section {
        draw_annotations(&mut s, model, id, options);
    }

    if options.viewport.is_none() && options.title {
        // Title, in the technical lettering (no fonts needed).
        let h = TEXT_SIZE * k;
        let text = format!(
            "{} · {} · E 1:{}",
            model.project_name, d.title, options.scale
        );
        let _ = writeln!(
            s,
            r#"<path class="title" d="{}" {}/>"#,
            crate::lettering::text_path(
                &text,
                Point2::new(d.lo.x, d.lo.y - margin * 0.6 - h),
                Point2::new(1.0, 0.0),
                h,
                Align::Left
            ),
            crate::lettering::paint(h, INK)
        );
    }
    s.push_str("</svg>\n");
    if options.thin_lines {
        let mm = options
            .px_per_mm
            .map_or(crate::HAIRLINE_MM, |px| 1.0 / px.max(1e-6));
        return crate::hairlines(&s, mm * k);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{
        CutPattern, Layer, LayerFunction, NewWall, ReferenceLine, WallFunction, WallTop,
    };

    /// A wall whose finish turns over its top (a parapet's coping) cut
    /// square: each layer its own closed piece, the finish an L over the
    /// others, none spread across the wall; numbered only on request.
    #[test]
    fn a_coped_wall_shows_its_layers_cut() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let render = m.add_material("Revoco", "render", [240, 240, 235], CutPattern::Solid);
        let wool = m.add_material(
            "Lana",
            "insulation",
            [220, 200, 120],
            CutPattern::Insulation,
        );
        let board = m.add_material("Placa", "plaster", [250, 250, 250], CutPattern::Solid);
        let wt = m
            .add_wall_type(
                "Peto",
                WallFunction::Exterior,
                vec![
                    Layer {
                        material: render,
                        thickness: 0.01,
                        function: LayerFunction::Finish,
                    },
                    Layer {
                        material: wool,
                        thickness: 0.09,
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
        m.set_wall_type_wrap_top(wt, archisim_core::Wrap::Exterior)
            .unwrap();
        m.add_wall(NewWall {
            wall_type: wt,
            level: l,
            start: Point2::new(0.0, 0.0),
            end: Point2::new(4.0, 0.0),
            reference: ReferenceLine::Center,
            height: 1.0,
            base_offset: 0.0,
            bulge: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap();
        let sec = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(2.0, -1.0),
                end: Point2::new(2.0, 1.0),
                depth: 3.0,
            })
            .unwrap();
        let d = section_drawing(&m, m.section(sec).unwrap());
        let area = |mat: MaterialId| -> f64 {
            d.cuts
                .iter()
                .filter(|c| c.0 == mat)
                .flat_map(|c| c.1.iter())
                .map(|l| twice_area(l).abs() / 2.0)
                .sum()
        };
        let whole = 0.115 * 1.0;
        let (r, w, b) = (area(render), area(wool), area(board));
        assert!(
            (r + w + b - whole).abs() < 0.01 * whole,
            "{r} + {w} + {b} ≠ {whole}"
        );
        assert!(
            r < 0.25 * whole && w > 0.6 * whole && b > 0.0,
            "{r} {w} {b}"
        );
        // No numbers at 1:20 until asked for.
        let o = PlanOptions {
            scale: 20.0,
            ..Default::default()
        };
        assert!(!render_section(&m, &d, &o).contains("id=\"legend\""));
        let marks = number_materials(&m, &d, None, 20.0);
        assert_eq!(marks.len(), 3);
        m.set_detail_legend(
            sec.0,
            Some(archisim_core::DetailLegend {
                marks,
                ..Default::default()
            }),
        )
        .unwrap();
        let svg = render_section(&m, &d, &o);
        assert!(svg.contains("id=\"legend\""));
    }

    /// A parapet rendered on both faces, three coats each, all turned over
    /// its top: every coat's cut closes on itself (no straight line across
    /// the wall where two pieces of the same material were joined), and the
    /// layers fill the wall.
    #[test]
    fn a_parapet_rendered_both_sides_cuts_closed() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let coat = |m: &mut Model, n: &str| {
            m.add_material(n, "render", [240, 240, 235], CutPattern::Solid)
        };
        let (c0, c1, c2) = (
            coat(&mut m, "Acabado"),
            coat(&mut m, "Malla"),
            coat(&mut m, "Base"),
        );
        let wool = m.add_material(
            "Lana",
            "insulation",
            [220, 200, 120],
            CutPattern::Insulation,
        );
        let layer = |material, thickness, function| Layer {
            material,
            thickness,
            function,
        };
        use LayerFunction as F;
        let wt = m
            .add_wall_type(
                "Peto",
                WallFunction::Exterior,
                vec![
                    layer(c0, 0.002, F::Finish),
                    layer(c1, 0.005, F::Finish),
                    layer(c2, 0.003, F::Finish),
                    layer(wool, 0.09, F::Structure),
                    layer(c2, 0.003, F::Finish),
                    layer(c1, 0.005, F::Finish),
                    layer(c0, 0.002, F::Finish),
                ],
            )
            .unwrap();
        m.set_wall_type_wrap(wt, archisim_core::Wrap::Both, archisim_core::Wrap::Both)
            .unwrap();
        m.set_wall_type_wrap_top(wt, archisim_core::Wrap::Exterior)
            .unwrap();
        m.set_wall_type_wrap_layers(wt, [3, 3]).unwrap();
        m.add_wall(NewWall {
            wall_type: wt,
            level: l,
            start: Point2::new(0.0, 0.0),
            end: Point2::new(4.0, 0.0),
            reference: ReferenceLine::Center,
            height: 0.6,
            base_offset: 0.0,
            bulge: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap();
        let sec = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(2.0, -1.0),
                end: Point2::new(2.0, 1.0),
                depth: 3.0,
            })
            .unwrap();
        let d = section_drawing(&m, m.section(sec).unwrap());
        for (mat, loops, closed, _) in &d.cuts {
            assert!(
                closed.iter().flatten().all(|c| *c),
                "{}: {loops:?}",
                m.material(*mat).unwrap().name
            );
        }
        let area: f64 = d
            .cuts
            .iter()
            .flat_map(|c| c.1.iter())
            .map(|l| twice_area(l).abs() / 2.0)
            .sum();
        let whole = 0.11 * 0.6;
        assert!((area - whole).abs() < 0.005 * whole, "{area} ≠ {whole}");
    }

    /// A two-layer wall cut square: two pieces of poché with the thin line
    /// between them, and a wall beyond drawn with its edges.
    #[test]
    fn cuts_and_sees_beyond() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let brick = m.add_material("Ladrillo", "brick", [200, 120, 90], CutPattern::Diagonal);
        let plaster = m.add_material("Yeso", "plaster", [240, 240, 240], CutPattern::Solid);
        let wt = m
            .add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![
                    Layer {
                        material: brick,
                        thickness: 0.2,
                        function: LayerFunction::Structure,
                    },
                    Layer {
                        material: plaster,
                        thickness: 0.02,
                        function: LayerFunction::Finish,
                    },
                ],
            )
            .unwrap();
        let mut walls = Vec::new();
        for (a, b) in [
            (Point2::new(0.0, 0.0), Point2::new(0.0, 5.0)),
            (Point2::new(4.0, 5.0), Point2::new(4.0, 0.0)),
            (Point2::new(10.0, 6.0), Point2::new(-2.0, 6.0)),
        ] {
            let w = m
                .add_wall(NewWall {
                    wall_type: wt,
                    level: l,
                    start: a,
                    end: b,
                    reference: ReferenceLine::Center,
                    height: 3.0,
                    base_offset: 0.0,
                    bulge: 0.0,
                    top: WallTop::Unconnected,
                })
                .unwrap();
            walls.push(w);
        }
        let sec = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(-1.0, 2.0),
                end: Point2::new(6.0, 2.0),
                depth: 10.0,
            })
            .unwrap();
        let d = section_drawing(&m, m.section(sec).unwrap());
        // Two walls cut, two layers each.
        assert_eq!(d.cuts.len(), 4, "{:?}", d.cuts.len());
        let brick_cuts: Vec<_> = d.cuts.iter().filter(|c| c.0 == brick).collect();
        assert_eq!(brick_cuts.len(), 2);
        for (_, loops, _, _) in &brick_cuts {
            assert_eq!(loops.len(), 1);
            let area = archisim_core::signed_area(&loops[0]).abs();
            assert!((area - 0.2 * 3.0).abs() < 1e-6, "{area}");
        }
        // The wall beyond is seen: faces with edges.
        assert!(d.faces.iter().any(|f| !f.edges.is_empty()));
        assert!(d.faces.iter().any(|f| !f.poly.is_empty()));
        assert!(d.hi.y >= 3.0 - 1e-9 && d.lo.y <= 0.0 + 1e-9);
        let svg = render_section(&m, &d, &PlanOptions::default());
        assert!(svg.contains("id=\"cut\"") && svg.contains("id=\"levels\""));
        // Picked: the first wall where it is cut, the far wall between the
        // two, nothing above them.
        let wall = |i: usize| Some(SolidOwner::Wall(walls[i]));
        assert_eq!(d.pick(Point2::new(1.0, 1.5)), wall(0));
        assert_eq!(d.pick(Point2::new(3.0, 1.5)), wall(2));
        assert_eq!(d.pick(Point2::new(3.0, 3.5)), None);
        // Everything at a point, front first: where a cut wall stands in
        // front of the far one, both; the outline of the far one is its
        // edges only, not the lines inside it.
        let here = d.pick_all(Point2::new(3.0, 1.5));
        assert_eq!(here.first().copied(), wall(2));
        let outline = d.outline_of(SolidOwner::Wall(walls[2]));
        assert!(!outline.is_empty());
        let (_, faces) = d.shape_of(SolidOwner::Wall(walls[2]));
        let all_edges: usize = faces.iter().map(|f| f.len()).sum();
        assert!(outline.len() <= all_edges, "{} {all_edges}", outline.len());
        let (cut, faces) = d.shape_of(SolidOwner::Wall(walls[0]));
        assert_eq!(cut.len(), 2);
        assert!(faces.is_empty());
        assert!(!d.shape_of(SolidOwner::Wall(walls[2])).1.is_empty());

        // Four elevations around, each looking at the building.
        let els = elevations_around(&m);
        assert_eq!(els.len(), 4);
        let middle = Point2::new(4.0, 3.0);
        for e in els {
            let id = m.add_section(e).unwrap();
            let sec = m.section(id).unwrap();
            let look = sec.looks().unwrap();
            assert!((middle - sec.start).dot(look) > 0.0, "{}", sec.title());
            let d = section_drawing(&m, sec);
            assert!(d.cuts.is_empty() && !d.faces.is_empty(), "{}", sec.title());
        }
        assert!(elevations_around(&m).is_empty());
        let mut plan = String::new();
        draw_markers(&mut plan, &m, 0.05);
        assert_eq!(plan.matches("<circle").count(), 6);
    }

    /// What is wholly behind a wall seen beyond is left out (it would be
    /// covered anyway); what shows over it is kept.
    #[test]
    fn leaves_out_what_is_hidden() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let brick = m.add_material("Ladrillo", "brick", [200, 120, 90], CutPattern::Diagonal);
        let wt = m
            .add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![Layer {
                    material: brick,
                    thickness: 0.2,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        let mut wall = |a: Point2, b: Point2, height: f64| {
            m.add_wall(NewWall {
                wall_type: wt,
                level: l,
                start: a,
                end: b,
                reference: ReferenceLine::Center,
                height,
                base_offset: 0.0,
                bulge: 0.0,
                top: WallTop::Unconnected,
            })
            .unwrap()
        };
        let front = wall(Point2::new(-2.0, 4.0), Point2::new(10.0, 4.0), 3.0);
        let behind = wall(Point2::new(1.0, 7.0), Point2::new(3.0, 7.0), 2.0);
        let taller = wall(Point2::new(5.0, 7.0), Point2::new(7.0, 7.0), 4.0);
        let sec = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(-3.0, 2.0),
                end: Point2::new(11.0, 2.0),
                depth: 10.0,
            })
            .unwrap();
        let d = section_drawing(&m, m.section(sec).unwrap());
        let of = |w| {
            d.faces
                .iter()
                .filter(move |f| f.owner == SolidOwner::Wall(w))
                .collect::<Vec<_>>()
        };
        assert!(!of(behind).is_empty() && of(behind).iter().all(|f| f.hidden));
        assert!(of(taller).iter().any(|f| !f.hidden && !f.poly.is_empty()));
        assert!(of(front).iter().any(|f| !f.hidden && !f.poly.is_empty()));
        // The hidden faces are not written, and the white faces go
        // together in few paths.
        let screen = PlanOptions {
            viewport: Some((Point2::new(-3.0, -1.0), Point2::new(11.0, 5.0))),
            px_per_mm: Some(1.0),
            ..PlanOptions::default()
        };
        let svg = render_section(&m, &d, &screen);
        let fills = d
            .faces
            .iter()
            .filter(|f| !f.poly.is_empty() && !f.hidden)
            .count();
        assert!(
            svg.matches("<path").count() < fills,
            "{}",
            svg.matches("<path").count()
        );
        // With a discipline hidden, nothing is left out (what hid a face
        // may be hidden).
        let mut hiding = screen.clone();
        hiding
            .style
            .hidden_disciplines
            .insert(archisim_core::ElementDiscipline::Services);
        let all = render_section(&m, &d, &hiding);
        assert!(all.len() > svg.len());
    }

    /// Faces in one path all turn the same way, or overlaps would cancel.
    #[test]
    fn joined_faces_turn_the_same_way() {
        let mut p = Pending::default();
        let mut out = String::new();
        let square = [
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
        ];
        let back: Vec<Point2> = square.iter().rev().copied().collect();
        p.face(&mut out, [255, 255, 255], &square, 1.0);
        p.face(&mut out, [255, 255, 255], &back, 1.0);
        p.flush(&mut out, 1.0);
        assert_eq!(out.matches("<path").count(), 1);
        let d = out.split('"').nth(1).unwrap();
        let first: Vec<&str> = d.split('Z').take(2).collect();
        assert_eq!(first[0].trim(), first[1].trim(), "{d}");
        assert!(sliver(&[
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(2.0, 1e-7)
        ]));
    }

    /// Pipes are drawn by their axis in the colour of their system: the
    /// one the section cuts as a disc with its name and size at 1:50, the
    /// one it sees as a line; nothing of the mesh is cut.
    #[test]
    fn draws_the_pipes_in_their_colour() {
        use archisim_core::{NewRun, ServiceSystem};
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let run = |m: &mut Model, sys, a: Point2, b: Point2| {
            m.add_run(NewRun {
                level: l,
                system: sys,
                path: vec![a, b],
                elevation: 2.5,
                width: 0.02,
                height: 0.02,
                slope: 0.0,
            })
            .unwrap()
        };
        // Across the section line, and along it, 2 m behind.
        let cut = run(
            &mut m,
            ServiceSystem::ColdWater,
            Point2::new(2.0, -1.0),
            Point2::new(2.0, 5.0),
        );
        let seen = run(
            &mut m,
            ServiceSystem::HotWater,
            Point2::new(0.0, 4.0),
            Point2::new(5.0, 4.0),
        );
        let sec = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Section,
                start: Point2::new(-1.0, 2.0),
                end: Point2::new(6.0, 2.0),
                depth: 10.0,
            })
            .unwrap();
        let d = section_drawing(&m, m.section(sec).unwrap());
        assert!(d.cuts.is_empty(), "the pipes are not cut as solids");
        assert_eq!(d.services.len(), 1);
        assert_eq!(d.services[0].owner, SolidOwner::Run(cut));
        assert!((d.services[0].at.y - 2.5).abs() < 1e-9);
        assert!(d
            .faces
            .iter()
            .any(|f| f.owner == SolidOwner::Run(seen) && f.service.is_some()));
        let cold = crate::services::hex(ServiceSystem::ColdWater.color());
        let hot = crate::services::hex(ServiceSystem::HotWater.color());
        let at = |scale: f64| {
            render_section(
                &m,
                &d,
                &PlanOptions {
                    scale,
                    ..PlanOptions::default()
                },
            )
        };
        let (fifty, hundred) = (at(50.0), at(100.0));
        assert!(fifty.contains(&format!(r#"fill="{cold}""#)), "the disc");
        assert!(fifty.contains(&format!(r#"stroke="{hot}""#)), "the line");
        // Its label is a path painted in its colour, only at 1:50.
        let labels = |svg: &str| svg.matches(r#"fill-opacity="0.85""#).count();
        assert_eq!(labels(&fifty), 1);
        assert_eq!(labels(&hundred), 0);
    }
}

#[cfg(test)]
mod upholstery_tests {
    use super::*;
    use archisim_core::{NewObject, NewSection, SectionKind};

    /// W3: sofas and armchairs in an elevation are drawn by their outline
    /// and their sharp folds, not by the facets of their cushions. With
    /// `ARCHISIM_SOFAS_OUT`, writes the elevation.
    #[test]
    fn sofas_are_drawn_with_few_lines() {
        let mut m = archisim_library::new_project("Sofás");
        let level = m.levels()[0].id;
        let sofas: Vec<_> = m
            .object_types()
            .filter(|t| {
                let n = t.name.to_lowercase();
                n.contains("sofá") || n.contains("butaca") || n.contains("sillón")
            })
            .map(|t| t.id)
            .take(12)
            .collect();
        assert!(!sofas.is_empty());
        for (i, t) in sofas.iter().enumerate() {
            m.add_object(NewObject {
                level,
                object_type: *t,
                position: Point2::new(i as f64 * 3.0, 0.0),
                rotation: std::f64::consts::PI,
                base_offset: 0.0,
            })
            .unwrap();
        }
        let id = m
            .add_section(NewSection {
                name: "A".into(),
                kind: SectionKind::Elevation,
                start: Point2::new(-2.0, -4.0),
                end: Point2::new(sofas.len() as f64 * 3.0 + 1.0, -4.0),
                depth: 10.0,
            })
            .unwrap();
        // Their cushions are known as such.
        assert!(m
            .objects()
            .any(|o| !m.object_upholstery_materials(o.id).is_empty()));
        let sec = m.section(id).unwrap().clone();
        let d = section_drawing(&m, &sec);
        let options = PlanOptions {
            scale: 50.0,
            ..Default::default()
        };
        let svg = render_section(&m, &d, &options);
        if let Some(dir) = std::env::var_os("ARCHISIM_SOFAS_OUT") {
            std::fs::write(std::path::Path::new(&dir).join("sofas.svg"), &svg).unwrap();
        }
        assert!(svg.contains("<path"));
    }
}
