//! Finding elements under the cursor or inside a selection window.

use crate::geo::Geo;
use archisim_core::{
    DimensionId, DraftId, ElevationMarkId, LevelId, Model, OpeningId, Point2, Shape, SlabId,
    ViewRef, WallId,
};
use archisim_geom::opening_geometry;

/// A selectable element of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Element {
    /// A dimension (annotation of the plan).
    Dimension(DimensionId),
    /// A level mark (annotation of the plan).
    Mark(ElevationMarkId),
    /// A drafting element: line, arc, text, hatch…
    Draft(DraftId),
    Opening(OpeningId),
    Wall(WallId),
    Slab(SlabId),
    Column(archisim_core::ColumnId),
    Beam(archisim_core::BeamId),
    /// A section or elevation line (seen on every level).
    Section(archisim_core::SectionId),
    /// A pitched roof, picked by its eaves.
    Roof(archisim_core::RoofId),
    /// A dormer or roof window of a roof (its index there), picked by its
    /// footprint.
    Dormer(archisim_core::RoofId, u16),
    /// A stair, picked by its flights and landings.
    Stair(archisim_core::StairId),
    /// The terrain, picked anywhere on it if nothing else is there.
    Terrain(archisim_core::TerrainId),
    /// A curtain wall, picked by its line.
    CurtainWall(archisim_core::CurtainWallId),
    /// A loose railing, picked by its line.
    Railing(archisim_core::RailingId),
    /// Furniture, sanitary ware…, picked by its box.
    Object(archisim_core::ObjectId),
    /// A room ("local").
    Room(archisim_core::RoomId),
    /// A tag of a door, window, wall or room.
    Tag(archisim_core::TagId),
    /// A footing or tie beam.
    Footing(archisim_core::FootingId),
    /// A setting-out grid line (seen on every level).
    Grid(archisim_core::GridId),
    /// A reference plane (seen on every level).
    RefPlane(archisim_core::RefPlaneId),
    /// A copy of a module, picked anywhere inside its box.
    Module(archisim_core::ModuleId),
    /// A volume of the concept phase.
    Mass(archisim_core::MassId),
    /// A plot, picked by its boundary or inside it if nothing else is.
    Plot(archisim_core::PlotId),
    Road(archisim_core::RoadId),
    /// A roundabout or square, picked inside its circle.
    Roundabout(archisim_core::RoundaboutId),
    /// A road marking, picked on its paint or along its path.
    Marking(archisim_core::MarkingId),
    /// A square, island, median, car park or garden (N5).
    Surface(archisim_core::SurfaceId),
    Decal(archisim_core::DecalId),
    /// A false ceiling (M7), picked inside its outline in a ceiling plan.
    Ceiling(archisim_core::CeilingId),
    /// A modular box (M1), picked by its mark or along its sides.
    Box(archisim_core::BoxId),
    /// A pool built in the ground, picked inside its coping.
    Pool(archisim_core::PoolId),
    /// A lift, picked inside its shaft on any level it crosses.
    Elevator(archisim_core::ElevatorId),
    /// Plants along a line or over an area, picked by its line.
    Planting(archisim_core::PlantingId),
    /// A pipe or duct, picked by its band.
    Run(archisim_core::RunId),
    /// A loose edge of the concept phase, picked by its line.
    Edge(archisim_core::EdgeId),
    /// A light, socket, switch or piece of equipment, picked by its box.
    Device(archisim_core::DeviceId),
}

/// Whether a closed polygon contains a point (ray casting).
pub fn contains(poly: &[Point2], p: Point2) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) {
            let x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
            if p.x < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// The point of segment `a`–`b` closest to `p`.
pub fn nearest_on_segment(a: Point2, b: Point2, p: Point2) -> Point2 {
    let d = b - a;
    let len2 = d.dot(d);
    if len2 < 1e-18 {
        return a;
    }
    let t = ((p - a).dot(d) / len2).clamp(0.0, 1.0);
    a + d * t
}

/// The smallest convex outline round some points (counter-clockwise).
pub fn convex_hull(mut pts: Vec<Point2>) -> Vec<Point2> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.distance(*b) < 1e-9);
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: Point2, a: Point2, b: Point2| (a - o).cross(b - o);
    let mut hull: Vec<Point2> = Vec::with_capacity(pts.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &Point2>> = if pass == 0 {
            Box::new(pts.iter())
        } else {
            Box::new(pts.iter().rev())
        };
        for &p in iter {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// Distance from `p` to the outline of a closed polygon.
pub fn distance_to_outline(poly: &[Point2], p: Point2) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| nearest_on_segment(poly[i], poly[(i + 1) % n], p).distance(p))
        .fold(f64::INFINITY, f64::min)
}

/// Plan outline of an element, as drawn: walls with their joins, doors and
/// windows by their rough opening, slabs by their contour.
pub fn outline<G: Geo + ?Sized>(geo: &G, element: Element) -> Option<Vec<Point2>> {
    let model = geo.model();
    match element {
        Element::Wall(id) => geo.wall_geometry(id).map(|g| g.outline.clone()),
        Element::Opening(id) => opening_geometry(model, id).map(|g| g.footprint()),
        Element::Slab(id) => model.slab(id).map(|s| s.outline.clone()),
        Element::Dimension(id) => model.dimension(id).map(dimension_outline),
        Element::Mark(id) => model.elevation_mark(id).map(|m| mark_outline(model, m)),
        Element::Column(id) => model
            .column(id)
            .map(|c| archisim_plan::members::column_outline(model, c)),
        Element::Beam(id) => model
            .beam(id)
            .map(|b| archisim_plan::members::beam_outline(model, b)),
        Element::Section(id) => model.section(id).map(section_outline),
        Element::Roof(id) => model.roof(id).map(|r| r.eaves()),
        Element::Dormer(id, i) => model
            .roof(id)
            .and_then(|r| {
                r.dormers
                    .get(usize::from(i))
                    .and_then(|d| r.dormer_shape(d))
            })
            .map(|s| s.footprint),
        Element::Stair(id) => model.stair(id).map(stair_outline),
        Element::Terrain(id) => model
            .terrain(id)
            .map(|t| t.boundary().iter().map(|i| t.points[*i].at).collect()),
        Element::CurtainWall(id) => model
            .curtain_wall(id)
            .zip(model.curtain_design(id))
            .map(|(c, d)| c.outline(d)),
        Element::Railing(id) => model.railing(id).map(railing_outline),
        Element::Object(id) => Some(model.object_outline(id)).filter(|o| !o.is_empty()),
        Element::Draft(id) => model.draft(id).map(|d| {
            let (lo, hi) = archisim_draft::bounds(&d.shape, paper_k());
            vec![lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)]
        }),
        Element::Room(id) => model.room(id).map(|r| r.outline.clone()),
        Element::Tag(id) => model.tag(id).map(|t| tag_box(model, t, paper_k()).to_vec()),
        Element::Footing(id) => model.footing(id).map(|f| f.outline()),
        Element::Grid(id) => model.grid(id).map(grid_outline),
        Element::RefPlane(id) => model
            .ref_plane(id)
            .map(|r| archisim_core::strip(&[r.start, r.end], -0.05, 0.05)),
        Element::Module(id) => Some(model.module_outline(id)).filter(|o| o.len() > 2),
        Element::Mass(id) => model.mass(id).map(|m| m.outline()),
        Element::Plot(id) => model.plot(id).map(|p| p.outline.clone()),
        Element::Road(id) => model.road(id).map(|r| r.outline()),
        Element::Roundabout(id) => model.roundabout(id).map(|r| r.outline()),
        Element::Marking(id) => model.marking(id).map(marking_outline),
        Element::Surface(id) => model.surface(id).map(|s| s.outline.clone()),
        Element::Decal(id) => model.decal(id).map(|d| decal_outline(model, d)),
        Element::Pool(id) => model.pool(id).map(|p| p.coping_outline()),
        Element::Elevator(id) => model.elevator(id).map(|e| e.outside()),
        Element::Planting(id) => model.planting(id).map(|p| {
            let line = archisim_core::planting_line(&p.path, p.closed, p.smooth);
            archisim_core::strip(&line, -0.25, 0.25)
        }),
        Element::Run(id) => model.run(id).map(|r| r.outline()),
        Element::Edge(id) => model
            .edge(id)
            .map(|e| archisim_core::strip(&e.points, -0.005, 0.005)),
        Element::Device(id) => model.device(id).map(|d| d.outline()),
        Element::Ceiling(id) => model.ceiling(id).map(|c| c.outline.clone()),
        Element::Box(id) => model.modular_box(id).map(|b| b.outline()),
    }
}

/// A grid line as it is picked: its bubbles at both ends and a hair along
/// the line between them (the click's tolerance makes it a line to hit),
/// so a wall under the grid is still picked by its body.
fn grid_outline(g: &archisim_core::GridLine) -> Vec<Point2> {
    let r = archisim_plan::grids::BUBBLE_RADIUS * MM();
    let u = (g.end - g.start)
        .normalized()
        .unwrap_or(Point2::new(1.0, 0.0));
    let n = u.perp_left() * r;
    let hair = u.perp_left() * 0.001;
    let (s0, s1) = (g.start - u * (2.0 * r), g.start);
    let (e0, e1) = (g.end, g.end + u * (2.0 * r));
    vec![
        s0 - n,
        s1 - n,
        s1 - hair,
        e0 - hair,
        e0 - n,
        e1 - n,
        e1 + n,
        e0 + n,
        e0 + hair,
        s1 + hair,
        s1 + n,
        s0 + n,
    ]
}

/// A thin band round a railing's line, there and back.
fn railing_outline(r: &archisim_core::Railing) -> Vec<Point2> {
    let half = archisim_core::HANDRAIL_SIZE / 2.0;
    let side = |sign: f64| -> Vec<Point2> {
        r.path
            .windows(2)
            .flat_map(|w| {
                let n = (w[1] - w[0])
                    .normalized()
                    .map_or(archisim_core::Vec2::new(0.0, 0.0), |u| {
                        u.perp_left() * (half * sign)
                    });
                [w[0] + n, w[1] + n]
            })
            .collect()
    };
    let mut v = side(1.0);
    v.extend(side(-1.0).into_iter().rev());
    v
}

/// The box round a stair's flights and landings.
fn stair_outline(s: &archisim_core::Stair) -> Vec<Point2> {
    let pts: Vec<Point2> = s.outlines().into_iter().flatten().collect();
    let lo = pts.iter().fold(Point2::new(f64::MAX, f64::MAX), |a, p| {
        Point2::new(a.x.min(p.x), a.y.min(p.y))
    });
    let hi = pts.iter().fold(Point2::new(f64::MIN, f64::MIN), |a, p| {
        Point2::new(a.x.max(p.x), a.y.max(p.y))
    });
    vec![lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)]
}

/// A band along a section line, wide enough to take its heads.
fn section_outline(s: &archisim_core::SectionLine) -> Vec<Point2> {
    let r = archisim_plan::section::MARKER_RADIUS * MM();
    let u = s.along().unwrap_or(Point2::new(1.0, 0.0));
    let n = u.perp_left();
    let (a, b) = match s.kind {
        archisim_core::SectionKind::Section => (s.start - u * (2.0 * r), s.end + u * (2.0 * r)),
        archisim_core::SectionKind::Elevation => (s.start, s.end),
    };
    // On the side it looks to, as far as the arrows go.
    vec![a - n * r, b - n * r, b + n * (2.0 * r), a + n * (2.0 * r)]
}

fn box_of(pts: impl IntoIterator<Item = Point2>) -> [Point2; 4] {
    let (mut lo, mut hi) = (
        Point2::new(f64::INFINITY, f64::INFINITY),
        Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
    );
    for p in pts {
        lo = Point2::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = Point2::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    [lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)]
}

/// The box around a room's stamp (name, number, area).
pub fn stamp_box(model: &Model, r: &archisim_core::Room, k: f64) -> [Point2; 4] {
    box_of(
        archisim_plan::rooms::room_stamp(model, r, k)
            .iter()
            .flat_map(|t| archisim_draft::font::text_frame(t, k)),
    )
}

/// The box around a tag.
pub fn tag_box(model: &Model, t: &archisim_core::Tag, k: f64) -> [Point2; 4] {
    let l = archisim_plan::rooms::tag_layout(model, t, k);
    match l.frame {
        Some(f) => f,
        None if l.texts.is_empty() => box_of([t.at, t.at]),
        None => box_of(
            l.texts
                .iter()
                .flat_map(|x| archisim_draft::font::text_frame(x, k)),
        ),
    }
}

thread_local! {
    /// Metres of the plan per paper millimetre in the view being used.
    static PAPER_K: std::cell::Cell<f64> = const { std::cell::Cell::new(0.05) };
}

/// Sets the scale of the active plan view (50 for 1:50), so annotations
/// and texts are picked by their size on screen.
pub fn set_scale(scale: f64) {
    PAPER_K.with(|k| k.set(scale / 1000.0));
}

/// Metres of the plan per paper millimetre in the active view.
pub fn paper_k() -> f64 {
    PAPER_K.with(|k| k.get())
}

/// What is drawn of a drafting element, as polylines in the plan: its
/// lines, the boxes of texts, the boundaries of hatches.
pub fn draft_paths(model: &Model, id: DraftId) -> Vec<Vec<Point2>> {
    let Some(d) = model.draft(id) else {
        return Vec::new();
    };
    shape_paths(&d.shape, paper_k())
}

/// The polylines of a shape (texts as their box; points as a cross).
pub fn shape_paths(shape: &Shape, k: f64) -> Vec<Vec<Point2>> {
    match shape {
        Shape::Text(t) => {
            let mut f = archisim_draft::font::text_frame(t, k).to_vec();
            f.push(f[0]);
            vec![f]
        }
        Shape::Point { at } => {
            let r = 0.8 * k;
            vec![
                vec![*at - Point2::new(r, 0.0), *at + Point2::new(r, 0.0)],
                vec![*at - Point2::new(0.0, r), *at + Point2::new(0.0, r)],
            ]
        }
        Shape::Ellipse {
            centre,
            axis,
            ratio,
            start,
            sweep,
        } => vec![archisim_draft::ellipse_points(
            *centre, *axis, *ratio, *start, *sweep, 1e-3,
        )],
        Shape::Hatch(h) => h
            .loops
            .iter()
            .map(|l| {
                let mut p = archisim_draft::loop_polygon(l, 1e-3);
                if let Some(f) = p.first().copied() {
                    p.push(f);
                }
                p
            })
            .collect(),
        Shape::Dim(m) => {
            let d = archisim_draft::dims::drawing(m, k, archisim_draft::dims::DIM_TEXT);
            let mut out: Vec<Vec<Point2>> = d.segs.iter().map(|s| s.tessellate(1e-3)).collect();
            out.extend(d.arrows.iter().map(|a| vec![a[0], a[1], a[2], a[0]]));
            out.extend(archisim_draft::font::text_strokes(&d.text, k));
            out
        }
        _ => {
            let segs = archisim_draft::shape_segs(shape);
            let mut out: Vec<Vec<Point2>> = Vec::new();
            for s in segs {
                let pts = s.tessellate(1e-3);
                match out.last_mut() {
                    Some(last) if last.last().is_some_and(|q| q.approx_eq(pts[0])) => {
                        last.extend_from_slice(&pts[1..]);
                    }
                    _ => out.push(pts),
                }
            }
            out
        }
    }
}

/// Paper millimetres in metres at the active view's scale.
#[allow(non_snake_case)]
fn MM() -> f64 {
    paper_k()
}

/// A thin band around the dimension line and its texts.
fn dimension_outline(d: &archisim_core::Dimension) -> Vec<Point2> {
    let g = archisim_plan::annotate::dimension_lines(d, MM());
    let (a, b) = g.line;
    let u = (b - a).normalized().unwrap_or(Point2::new(1.0, 0.0));
    let n = u.perp_left();
    let below = 1.0 * MM();
    let above = (archisim_plan::annotate::TEXT_HEIGHT + 1.5) * MM();
    vec![a - n * below, b - n * below, b + n * above, a + n * above]
}

/// The box of a level mark: its triangle and its text.
fn mark_outline(model: &Model, m: &archisim_core::ElevationMark) -> Vec<Point2> {
    let value = model.floor_elevation_at(m.level, m.point).unwrap_or(0.0);
    let text = archisim_plan::annotate::format_elevation(value);
    let w =
        archisim_plan::lettering::text_width(&text, archisim_plan::annotate::TEXT_HEIGHT * MM());
    let p = m.point;
    let (x0, x1) = (p.x - 1.6 * MM(), p.x + 2.5 * MM() + w);
    let (y0, y1) = (p.y - 0.3 * MM(), p.y + 6.0 * MM());
    vec![
        Point2::new(x0, y0),
        Point2::new(x1, y0),
        Point2::new(x1, y1),
        Point2::new(x0, y1),
    ]
}

/// Every selectable element on a level, in picking priority: doors and
/// windows first (they sit inside walls), then walls, then slabs.
pub fn elements_on_level(model: &Model, level: LevelId) -> Vec<Element> {
    let mut v: Vec<Element> = Vec::new();
    v.extend(
        model
            .drafts_in(ViewRef::Level(level))
            .filter(|d| model.draft_editable(d))
            .map(|d| Element::Draft(d.id)),
    );
    v.extend(
        model
            .elevation_marks_on_level(level)
            .map(|m| Element::Mark(m.id)),
    );
    v.extend(
        model
            .dimensions_on_level(level)
            .map(|d| Element::Dimension(d.id)),
    );
    // Doors and windows by wall (going through them once: there may be
    // thousands).
    let mut by_wall: std::collections::HashMap<WallId, Vec<Element>> = Default::default();
    for o in model.openings() {
        by_wall
            .entry(o.wall)
            .or_default()
            .push(Element::Opening(o.id));
    }
    for w in model.walls_on_level(level) {
        v.extend(by_wall.remove(&w.id).unwrap_or_default());
    }
    v.extend(model.sections().map(|s| Element::Section(s.id)));
    v.extend(model.columns_on_level(level).map(|c| Element::Column(c.id)));
    v.extend(model.walls_on_level(level).map(|w| Element::Wall(w.id)));
    // Grids and reference planes after the walls: on top of a wall its
    // body is picked, the grid by its bubble or where it runs free (Tab
    // reaches it under the wall).
    v.extend(model.grids().map(|g| Element::Grid(g.id)));
    v.extend(model.ref_planes().map(|r| Element::RefPlane(r.id)));
    v.extend(
        model
            .curtain_walls_on_level(level)
            .map(|c| Element::CurtainWall(c.id)),
    );
    v.extend(
        model
            .railings_on_level(level)
            .map(|r| Element::Railing(r.id)),
    );
    v.extend(model.objects_on_level(level).map(|o| Element::Object(o.id)));
    v.extend(model.beams_on_level(level).map(|b| Element::Beam(b.id)));
    v.extend(model.stairs_on_level(level).map(|s| Element::Stair(s.id)));
    v.extend(
        model
            .roofs_on_level(level)
            .flat_map(|r| (0..r.dormers.len()).map(move |i| Element::Dormer(r.id, i as u16))),
    );
    v.extend(model.roofs_on_level(level).map(|r| Element::Roof(r.id)));
    v.extend(model.slabs_on_level(level).map(|s| Element::Slab(s.id)));
    v.extend(
        model
            .footings_on_level(level)
            .map(|f| Element::Footing(f.id)),
    );
    v.extend(
        model
            .terrains_on_level(level)
            .map(|t| Element::Terrain(t.id)),
    );
    v.extend(model.tags_on_level(level).map(|t| Element::Tag(t.id)));
    v.extend(model.rooms_on_level(level).map(|r| Element::Room(r.id)));
    v.extend(model.modules_on_level(level).map(|m| Element::Module(m.id)));
    v.extend(model.masses_on_level(level).map(|m| Element::Mass(m.id)));
    v.extend(model.roads_on_level(level).map(|r| Element::Road(r.id)));
    v.extend(
        model
            .roundabouts_on_level(level)
            .map(|r| Element::Roundabout(r.id)),
    );
    v.extend(
        model
            .markings_on_level(level)
            .map(|m| Element::Marking(m.id)),
    );
    v.extend(
        model
            .surfaces_on_level(level)
            .map(|s| Element::Surface(s.id)),
    );
    v.extend(model.decals_on_level(level).map(|d| Element::Decal(d.id)));
    v.extend(
        model
            .plantings_on_level(level)
            .map(|p| Element::Planting(p.id)),
    );
    v.extend(model.runs_on_level(level).map(|r| Element::Run(r.id)));
    v.extend(model.edges_on_level(level).map(|e| Element::Edge(e.id)));
    v.extend(model.devices_on_level(level).map(|d| Element::Device(d.id)));
    v.extend(model.plots_on_level(level).map(|p| Element::Plot(p.id)));
    v.extend(model.pools_on_level(level).map(|p| Element::Pool(p.id)));
    // False ceilings: only a ceiling plan lets them be picked (see
    // `in_view`).
    v.extend(
        model
            .ceilings_on_level(level)
            .map(|c| Element::Ceiling(c.id)),
    );
    v.extend(
        model
            .elevators_on_level(level)
            .map(|e| Element::Elevator(e.id)),
    );
    v.extend(model.boxes_on_level(level).map(|b| Element::Box(b.id)));
    v
}

/// What type an element is of, to find the others of the same type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeOf {
    Wall(archisim_core::WallTypeId),
    Slab(archisim_core::SlabTypeId),
    Opening(archisim_core::OpeningTypeId),
    Member(archisim_core::MemberTypeId),
    Object(archisim_core::ObjectTypeId),
}

/// The type of a wall, slab, door or window (annotations have none).
pub fn type_of(model: &Model, e: Element) -> Option<TypeOf> {
    match e {
        Element::Wall(id) => model.wall(id).map(|w| TypeOf::Wall(w.wall_type)),
        Element::Slab(id) => model.slab(id).map(|s| TypeOf::Slab(s.slab_type)),
        Element::Opening(id) => model.opening(id).map(|o| TypeOf::Opening(o.opening_type)),
        Element::Column(id) => model.column(id).map(|c| TypeOf::Member(c.member_type)),
        Element::Beam(id) => model.beam(id).map(|b| TypeOf::Member(b.member_type)),
        Element::Roof(id) => model.roof(id).map(|r| TypeOf::Slab(r.roof_type)),
        Element::Object(id) => model.object(id).map(|o| TypeOf::Object(o.object_type)),
        Element::Dormer(..) => None,
        Element::Dimension(_)
        | Element::Mark(_)
        | Element::Room(_)
        | Element::Draft(_)
        | Element::Tag(_)
        | Element::Section(_)
        | Element::Stair(_)
        | Element::Terrain(_)
        | Element::CurtainWall(_)
        | Element::Railing(_)
        | Element::Footing(_)
        | Element::Grid(_)
        | Element::RefPlane(_)
        | Element::Module(_)
        | Element::Mass(_)
        | Element::Plot(_)
        | Element::Road(_)
        | Element::Roundabout(_)
        | Element::Marking(_)
        | Element::Surface(_)
        | Element::Decal(_)
        | Element::Pool(_)
        | Element::Elevator(_)
        | Element::Planting(_)
        | Element::Run(_)
        | Element::Edge(_)
        | Element::Device(_)
        | Element::Ceiling(_)
        | Element::Box(_) => None,
    }
}

/// The elements of a level of type `t` (Revit's "select all instances
/// visible in view").
pub fn of_type_on_level(model: &Model, level: LevelId, t: TypeOf) -> Vec<Element> {
    elements_on_level(model, level)
        .into_iter()
        .filter(|e| type_of(model, *e) == Some(t))
        .collect()
}

/// The element under `p`, within `tolerance` metres of its outline.
///
/// Doors and windows win over their walls, and walls over slabs. Among
/// elements of the same kind, the one whose outline is closest wins.
/// The category a plan draws an element in (what a view's visibility
/// says of it); `None`, always drawn.
pub fn category(model: &archisim_core::Model, e: Element) -> Option<archisim_core::Category> {
    use archisim_core::Category as C;
    Some(match e {
        Element::Dimension(_) => C::Dimensions,
        Element::Mark(_) => C::LevelMarks,
        Element::Draft(_) => C::Drafting,
        Element::Opening(_) => C::Openings,
        Element::Wall(_) => C::Walls,
        Element::Slab(_) => C::Slabs,
        Element::Column(_) | Element::Beam(_) => C::Structure,
        Element::Section(_) => C::SectionMarks,
        Element::Roof(_) | Element::Dormer(..) => C::Roofs,
        Element::Stair(_) => C::Stairs,
        Element::Terrain(_) => C::Terrain,
        Element::CurtainWall(_) => C::CurtainWalls,
        Element::Railing(_) => C::Railings,
        Element::Object(o) => match model.object(o) {
            Some(ob) => archisim_plan::object_category(model, ob),
            None => C::Objects,
        },
        Element::Room(_) => C::Rooms,
        Element::Tag(_) => C::Tags,
        Element::Footing(_) => C::Foundations,
        Element::Grid(_) => C::Grids,
        Element::RefPlane(_) => C::RefPlanes,
        Element::Mass(_) | Element::Edge(_) => C::Masses,
        Element::Plot(_) => C::Plots,
        Element::Road(_) | Element::Roundabout(_) | Element::Marking(_) | Element::Surface(_) => {
            C::Roads
        }
        Element::Pool(_) => C::Pools,
        Element::Ceiling(_) => C::Ceilings,
        Element::Box(_) => C::Boxes,
        Element::Run(_) | Element::Device(_) => C::Services,
        Element::Planting(_) => C::Vegetation,
        _ => return None,
    })
}

/// Whether a view with `style` (as drawn: [`archisim_core::ViewStyle::effective`])
/// lets an element be picked: what it leaves out or draws in grey cannot
/// be (Revit's underlay), so a crowded plan picks what is worked on.
pub fn pickable(
    model: &archisim_core::Model,
    style: &archisim_core::ViewStyle,
    e: Element,
) -> bool {
    if category(model, e).is_some_and(|c| !style.shows(c)) {
        return false;
    }
    let Some(id) = crate::app::discipline_ui::element_id(e) else {
        return true;
    };
    !model.hidden_by_discipline(&style.hidden_disciplines, id)
        && !model.dimmed(style.focus, id)
        && !model.hidden_by_group(&style.systems, id)
}

/// Whether an element can be picked in a plan: false ceilings only in a
/// ceiling plan (in a floor plan they are above the cut and not drawn), and
/// in a ceiling plan only them and what is drawn with them.
pub fn in_view(e: Element, ceiling_plan: bool) -> bool {
    !matches!(e, Element::Ceiling(_)) || ceiling_plan
}

pub fn pick<G: Geo + ?Sized>(
    geo: &G,
    level: LevelId,
    p: Point2,
    tolerance: f64,
) -> Option<Element> {
    // Out of a ceiling plan (only the plan view lets false ceilings be
    // picked, through `pick_all` and `in_view`).
    pick_all(geo, level, p, tolerance)
        .into_iter()
        .find(|e| in_view(*e, false))
}

/// Every element under a point, the one [`pick`] takes first: what Tab
/// goes through when several overlap (a grid line over a wall, a wall
/// over a slab).
pub fn pick_all<G: Geo + ?Sized>(
    geo: &G,
    level: LevelId,
    p: Point2,
    tolerance: f64,
) -> Vec<Element> {
    let model = geo.model();
    let rank = |e: &Element| match e {
        Element::Dimension(_)
        | Element::Mark(_)
        | Element::Section(_)
        | Element::Draft(_)
        | Element::Tag(_) => 0,
        // Behind the walls and columns they run over (picked by the
        // bubble, where they run free, or with Tab), before the slabs.
        Element::Grid(_) | Element::RefPlane(_) => 3,
        Element::Opening(_) => 1,
        // Columns stand in front of the walls they go through.
        Element::Column(_) => 1,
        Element::Wall(_) | Element::CurtainWall(_) => 2,
        Element::Railing(_) | Element::Object(_) => 1,
        Element::Beam(_) => 3,
        Element::Roof(_) => 3,
        // On the roof: before it.
        Element::Dormer(..) => 2,
        Element::Stair(_) => 1,
        Element::Room(_) => 3,
        Element::Slab(_) => 4,
        // Under the floor: after the slab.
        Element::Footing(_) => 5,
        // Its elements are not the project's: inside its box, if nothing
        // of the project is there.
        Element::Module(_) => 5,
        // In the concept phase the volumes are what is worked on.
        Element::Mass(_) => 2,
        Element::Road(_) => 5,
        Element::Roundabout(_) => 4,
        Element::Marking(_) => 3,
        // On the street or the ground, under what stands on it.
        Element::Surface(_) => 4,
        // Small, on what it is stuck to.
        Element::Decal(_) => 1,
        // In the ground, as a slab.
        Element::Pool(_) => 4,
        // Over the slabs it goes through.
        Element::Elevator(_) => 2,
        // Its line, under the plants it made.
        Element::Planting(_) => 4,
        // Under the ceiling, in front of the slab.
        Element::Run(_) => 2,
        // Lines in front of the faces they may close.
        Element::Edge(_) => 1,
        Element::Device(_) => 1,
        // Under the room seen from below, as a slab.
        Element::Ceiling(_) => 4,
        // Along its sides, after the walls and slabs on them (its mark is
        // picked first, below).
        Element::Box(_) => 5,
        // The ground everything stands on: last.
        Element::Plot(_) => 7,
        Element::Terrain(_) => 6,
    };
    let k = paper_k();
    let mut found: Vec<(u8, f64, Element)> = elements_on_level(model, level)
        .into_iter()
        .filter_map(|e| {
            if let Element::Draft(id) = e {
                // Lines by their lines; a hatch also from inside (after
                // walls, before slabs).
                let d = model.draft(id)?;
                let dist = archisim_draft::distance(&d.shape, p, k);
                let edge = match &d.shape {
                    Shape::Hatch(h) => h
                        .loops
                        .iter()
                        .flat_map(archisim_draft::polyline_segs)
                        .map(|s| s.distance(p))
                        .fold(f64::INFINITY, f64::min),
                    _ => dist,
                };
                if edge <= tolerance {
                    return Some((0, edge, e));
                }
                return (dist <= tolerance).then_some((3, 0.0, e));
            }
            if let Element::Room(id) = e {
                // By its stamp first; from inside after walls, before
                // slabs.
                let r = model.room(id)?;
                if contains(&stamp_box(model, r, k), p) {
                    return Some((0, 0.0, e));
                }
                return r.contains(p).then_some((3, 0.0, e));
            }
            if let Element::Box(id) = e {
                // By its mark first; then along its sides, not from
                // inside (it holds what is inside).
                let b = model.modular_box(id)?;
                if contains(&archisim_plan::boxes::box_tag(b, k), p) {
                    return Some((0, 0.0, e));
                }
                let d = distance_to_outline(&b.outline(), p);
                return (d <= tolerance).then_some((rank(&e), d, e));
            }
            if let Element::Opening(id) = e {
                // By its hole, and also by its leaves and their swing:
                // what is drawn of it in front of the wall.
                let g = opening_geometry(model, id)?;
                let hole = g.footprint();
                if contains(&hole, p) {
                    return Some((rank(&e), 0.0, e));
                }
                let d = distance_to_outline(&hole, p);
                if d <= tolerance {
                    return Some((rank(&e), d, e));
                }
                if d > g.width() * 1.2 + tolerance {
                    return None;
                }
                let mut pts = archisim_plan::opening_symbol_points(model, &g, 50.0);
                pts.extend(hole);
                let reach = convex_hull(pts);
                return (contains(&reach, p) || distance_to_outline(&reach, p) <= tolerance)
                    .then_some((rank(&e), d, e));
            }
            let poly = outline(geo, e)?;
            // A hole of a slab is not the slab.
            let inside = match e {
                Element::Slab(id) => model.slab(id).is_some_and(|s| s.covers(p)),
                _ => contains(&poly, p),
            };
            let d = distance_to_outline(&poly, p);
            (inside || d <= tolerance).then_some((rank(&e), if inside { 0.0 } else { d }, e))
        })
        .collect();
    // By rank, then nearest.
    found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    found.into_iter().map(|(_, _, e)| e).collect()
}

/// Elements found by a selection window from `a` to `b`, as in AutoCAD:
/// dragged from left to right, those entirely inside it; from right to
/// left (a crossing window), also those it touches.
pub fn in_window<G: Geo + ?Sized>(geo: &G, level: LevelId, a: Point2, b: Point2) -> Vec<Element> {
    let model = geo.model();
    let crossing = b.x < a.x;
    let (lo, hi) = (
        Point2::new(a.x.min(b.x), a.y.min(b.y)),
        Point2::new(a.x.max(b.x), a.y.max(b.y)),
    );
    let k = paper_k();
    let inside = |p: &Point2| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y;
    elements_on_level(model, level)
        .into_iter()
        .filter(|e| {
            if let Element::Draft(id) = e {
                return model.draft(*id).is_some_and(|d| {
                    if crossing {
                        archisim_draft::crosses_window(&d.shape, lo, hi, k)
                    } else {
                        archisim_draft::inside_window(&d.shape, lo, hi, k)
                    }
                });
            }
            outline(geo, *e).is_some_and(|poly| {
                poly.iter().all(inside) || (crossing && polygon_touches(&poly, lo, hi))
            })
        })
        .collect()
}

/// The element a solid of the 3D (or of a section drawn from them) belongs
/// to.
pub fn of_solid(owner: archisim_geom::solid::SolidOwner) -> Element {
    use archisim_geom::solid::SolidOwner;
    match owner {
        SolidOwner::Wall(id) | SolidOwner::Facade(id) => Element::Wall(id),
        SolidOwner::Slab(id) => Element::Slab(id),
        SolidOwner::Opening(id) => Element::Opening(id),
        SolidOwner::Column(id) => Element::Column(id),
        SolidOwner::Beam(id) => Element::Beam(id),
        SolidOwner::Roof(id) => Element::Roof(id),
        SolidOwner::Dormer(id, i) => Element::Dormer(id, i),
        SolidOwner::Stair(id) => Element::Stair(id),
        SolidOwner::Terrain(id) | SolidOwner::Growth(id) => Element::Terrain(id),
        SolidOwner::CurtainWall(id) => Element::CurtainWall(id),
        SolidOwner::Railing(id) => Element::Railing(id),
        SolidOwner::Object(id) => Element::Object(id),
        SolidOwner::Footing(id) => Element::Footing(id),
        SolidOwner::Mass(id) => Element::Mass(id),
        SolidOwner::Road(id) => Element::Road(id),
        SolidOwner::Marking(id) => Element::Marking(id),
        SolidOwner::Surface(id) => Element::Surface(id),
        SolidOwner::Decal(id) => Element::Decal(id),
        SolidOwner::Pool(id) => Element::Pool(id),
        SolidOwner::Elevator(id) => Element::Elevator(id),
        SolidOwner::Run(id) => Element::Run(id),
        SolidOwner::Device(id) => Element::Device(id),
        SolidOwner::Ceiling(id) => Element::Ceiling(id),
        SolidOwner::Box(id) => Element::Box(id),
        // The picture on the ground has no element of its own: it goes
        // with the terrain (the 3D view gives it the real one).
        SolidOwner::Orthophoto => Element::Terrain(archisim_core::TerrainId(0)),
        SolidOwner::Traffic(_) => Element::Terrain(archisim_core::TerrainId(0)),
    }
}

/// The solid owner of an element that has a body (not dimensions, marks,
/// rooms or sections).
pub fn solid_of(e: Element) -> Option<archisim_geom::solid::SolidOwner> {
    use archisim_geom::solid::SolidOwner;
    Some(match e {
        Element::Wall(id) => SolidOwner::Wall(id),
        Element::Slab(id) => SolidOwner::Slab(id),
        Element::Opening(id) => SolidOwner::Opening(id),
        Element::Column(id) => SolidOwner::Column(id),
        Element::Beam(id) => SolidOwner::Beam(id),
        Element::Roof(id) => SolidOwner::Roof(id),
        Element::Dormer(id, i) => SolidOwner::Dormer(id, i),
        Element::Stair(id) => SolidOwner::Stair(id),
        Element::Terrain(id) => SolidOwner::Terrain(id),
        Element::CurtainWall(id) => SolidOwner::CurtainWall(id),
        Element::Railing(id) => SolidOwner::Railing(id),
        Element::Object(id) => SolidOwner::Object(id),
        Element::Footing(id) => SolidOwner::Footing(id),
        Element::Mass(id) => SolidOwner::Mass(id),
        Element::Road(id) => SolidOwner::Road(id),
        Element::Marking(id) => SolidOwner::Marking(id),
        Element::Surface(id) => SolidOwner::Surface(id),
        Element::Decal(id) => SolidOwner::Decal(id),
        Element::Pool(id) => SolidOwner::Pool(id),
        Element::Elevator(id) => SolidOwner::Elevator(id),
        Element::Run(id) => SolidOwner::Run(id),
        Element::Device(id) => SolidOwner::Device(id),
        Element::Ceiling(id) => SolidOwner::Ceiling(id),
        Element::Box(id) => SolidOwner::Box(id),
        _ => return None,
    })
}

/// The drafting element of a sheet under `p` (texts, lines and hatches
/// drawn on the paper).
pub fn pick_on_sheet(
    model: &Model,
    sheet: archisim_core::SheetId,
    p: Point2,
    tolerance: f64,
) -> Option<Element> {
    pick_drafts(model, ViewRef::Sheet(sheet), p, tolerance)
}

/// The drafting element of a view (a sheet, a view for drawing) under a
/// point: its edge first.
/// The lines, texts and dimensions drawn on a section or elevation under
/// a point: the lines first, then the dimensions.
pub fn pick_in_section(
    model: &Model,
    id: archisim_core::SectionId,
    p: Point2,
    tolerance: f64,
) -> Option<Element> {
    pick_drafts(model, ViewRef::Section(id), p, tolerance).or_else(|| {
        model
            .dimensions_in_section(id)
            .find(|d| archisim_core::point_in_polygon(p, &dimension_outline(d)))
            .map(|d| Element::Dimension(d.id))
    })
}

/// What a selection window takes of what is drawn on a section.
pub fn in_window_section(
    model: &Model,
    id: archisim_core::SectionId,
    a: Point2,
    b: Point2,
) -> Vec<Element> {
    let mut v = in_window_drafts(model, ViewRef::Section(id), a, b);
    let (lo, hi) = (
        Point2::new(a.x.min(b.x), a.y.min(b.y)),
        Point2::new(a.x.max(b.x), a.y.max(b.y)),
    );
    let inside = |q: &Point2| q.x >= lo.x && q.x <= hi.x && q.y >= lo.y && q.y <= hi.y;
    v.extend(
        model
            .dimensions_in_section(id)
            .filter(|d| d.points.iter().all(inside))
            .map(|d| Element::Dimension(d.id)),
    );
    v
}

pub fn pick_drafts(model: &Model, view: ViewRef, p: Point2, tolerance: f64) -> Option<Element> {
    let k = paper_k();
    model
        .drafts_in(view)
        .filter(|d| model.draft_editable(d))
        .filter_map(|d| {
            let dist = archisim_draft::distance(&d.shape, p, k);
            let edge = match &d.shape {
                Shape::Hatch(h) => h
                    .loops
                    .iter()
                    .flat_map(archisim_draft::polyline_segs)
                    .map(|s| s.distance(p))
                    .fold(f64::INFINITY, f64::min),
                _ => dist,
            };
            if edge <= tolerance {
                Some((0, edge, Element::Draft(d.id)))
            } else {
                (dist <= tolerance).then_some((1, 0.0, Element::Draft(d.id)))
            }
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, e)| e)
}

/// [`in_window`] for what is drawn on a sheet.
pub fn in_window_on_sheet(
    model: &Model,
    sheet: archisim_core::SheetId,
    a: Point2,
    b: Point2,
) -> Vec<Element> {
    in_window_drafts(model, ViewRef::Sheet(sheet), a, b)
}

/// The drafting elements of a view a selection window takes.
pub fn in_window_drafts(model: &Model, view: ViewRef, a: Point2, b: Point2) -> Vec<Element> {
    let crossing = b.x < a.x;
    let (lo, hi) = (
        Point2::new(a.x.min(b.x), a.y.min(b.y)),
        Point2::new(a.x.max(b.x), a.y.max(b.y)),
    );
    let k = paper_k();
    model
        .drafts_in(view)
        .filter(|d| model.draft_editable(d))
        .filter(|d| {
            if crossing {
                archisim_draft::crosses_window(&d.shape, lo, hi, k)
            } else {
                archisim_draft::inside_window(&d.shape, lo, hi, k)
            }
        })
        .map(|d| Element::Draft(d.id))
        .collect()
}

/// Whether a closed polygon touches a box: a corner inside it, the box
/// inside the polygon, or an edge crossing it.
fn polygon_touches(poly: &[Point2], lo: Point2, hi: Point2) -> bool {
    let inside = |p: &Point2| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y;
    if poly.iter().any(inside) || contains(poly, (lo + hi) * 0.5) {
        return true;
    }
    let rect = [lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)];
    let n = poly.len();
    (0..n).any(|i| {
        let e = archisim_draft::Seg::Line {
            a: poly[i],
            b: poly[(i + 1) % n],
        };
        (0..4).any(|j| {
            let r = archisim_draft::Seg::Line {
                a: rect[j],
                b: rect[(j + 1) % 4],
            };
            !archisim_draft::intersect(&e, &r).is_empty()
        })
    })
}

/// What a road marking is picked by: the box round its paint (a line,
/// a strip half a metre wide along its path).
/// A decal in plan: on a floor, its rectangle; on a wall, a thin strip
/// along its trace.
fn decal_outline(model: &Model, d: &archisim_core::Decal) -> Vec<Point2> {
    let base = model.level(d.level).map_or(0.0, |l| l.elevation);
    let c = d.corners(base);
    let p = |q: [f64; 3]| Point2::new(q[0], q[1]);
    if d.lying() {
        return c.iter().map(|q| p(*q)).collect();
    }
    let (a, b) = (p(c[0]), p(c[1]));
    let n = archisim_core::Vec2::new(d.normal[0], d.normal[1])
        .normalized()
        .unwrap_or(archisim_core::Vec2::new(0.0, 1.0))
        * 0.08;
    vec![a - n, b - n, b + n, a + n]
}

fn marking_outline(m: &archisim_core::Marking) -> Vec<Point2> {
    match m.kind.place() {
        archisim_core::MarkingPlace::Area => m.path.clone(),
        archisim_core::MarkingPlace::Line => archisim_core::strip(&m.path, -0.4, 0.4),
        _ => {
            let pts: Vec<Point2> = m.shapes().into_iter().flatten().collect();
            let (lo, hi) = pts.iter().fold(
                (
                    Point2::new(f64::MAX, f64::MAX),
                    Point2::new(f64::MIN, f64::MIN),
                ),
                |(lo, hi), p| {
                    (
                        Point2::new(lo.x.min(p.x), lo.y.min(p.y)),
                        Point2::new(hi.x.max(p.x), hi.y.max(p.y)),
                    )
                },
            );
            vec![lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)]
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use archisim_core::{Hand, NewOpening, NewSlab, NewWall, ReferenceLine, WallSide};
    use archisim_library::{add_library, Library};

    /// A 6 × 4 m room drawn clockwise along its exterior faces, a door in
    /// the south wall and a slab under it.
    pub(crate) fn room() -> (Model, LevelId, Library) {
        let mut m = Model::new("Prueba");
        let lvl = m.add_level("Planta baja", 0.0);
        let lib = add_library(&mut m).unwrap();
        let c = [
            Point2::new(0.0, 0.0),
            Point2::new(0.0, 4.0),
            Point2::new(6.0, 4.0),
            Point2::new(6.0, 0.0),
        ];
        for i in 0..4 {
            m.add_wall(NewWall {
                wall_type: lib.facade,
                level: lvl,
                start: c[i],
                end: c[(i + 1) % 4],
                reference: ReferenceLine::ExteriorFace,
                height: 3.0,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
            .unwrap();
        }
        let south = m.walls().last().unwrap().id;
        m.add_opening(NewOpening {
            opening_type: lib.interior_door,
            wall: south,
            along: 3.0,
            sill: 0.0,
            opens_to: WallSide::Interior,
            hand: Hand::Left,
            setback: None,
        })
        .unwrap();
        m.add_slab(NewSlab {
            slab_type: lib.ground_slab,
            level: lvl,
            outline: c.to_vec(),
            top_offset: 0.0,
        })
        .unwrap();
        (m, lvl, lib)
    }

    /// A grid over a wall's axis does not hide the wall: a click on the
    /// wall's body takes the wall (Tab reaches the grid), the bubble and
    /// the line where it runs free take the grid.
    #[test]
    fn a_grid_over_a_wall_leaves_the_wall_pickable() {
        let (mut m, lvl, _) = room();
        let west = m.walls().next().unwrap().id;
        let grid = m
            .add_grid(archisim_core::NewGrid {
                name: "A".into(),
                start: Point2::new(0.15, -2.0),
                end: Point2::new(0.15, 6.0),
            })
            .unwrap();
        let tol = 0.03;
        let on_wall = Point2::new(0.15, 2.0);
        assert_eq!(pick(&m, lvl, on_wall, tol), Some(Element::Wall(west)));
        assert!(pick_all(&m, lvl, on_wall, tol).contains(&Element::Grid(grid)));
        let r = archisim_plan::grids::BUBBLE_RADIUS * MM();
        let bubble = Point2::new(0.15, 6.0 + r);
        assert_eq!(pick(&m, lvl, bubble, tol), Some(Element::Grid(grid)));
        assert_eq!(
            pick(&m, lvl, Point2::new(0.15, -1.0), tol),
            Some(Element::Grid(grid))
        );
        // Beside the line, off the walls: not the grid any more.
        assert_ne!(
            pick(&m, lvl, Point2::new(0.4, -1.0), tol),
            Some(Element::Grid(grid))
        );
    }

    /// W2b: a door is taken by its leaf and its swing, in front of the
    /// wall, not only from inside its hole; past its swing, the floor.
    #[test]
    fn a_door_is_taken_by_its_leaf() {
        let (m, lvl, _) = room();
        let door = m.openings().next().unwrap().id;
        let slab = m.slabs().next().unwrap().id;
        // Into the room, where the leaf swings.
        assert_eq!(
            pick(&m, lvl, Point2::new(3.0, 0.6), 0.01),
            Some(Element::Opening(door))
        );
        // Past the swing: the slab.
        assert_eq!(
            pick(&m, lvl, Point2::new(3.0, 1.8), 0.01),
            Some(Element::Slab(slab))
        );
        // Outside, where it does not open: not the door.
        assert_ne!(
            pick(&m, lvl, Point2::new(3.0, -0.6), 0.01),
            Some(Element::Opening(door))
        );
    }

    #[test]
    fn convex_hull_of_points() {
        let h = convex_hull(vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.5, 0.2),
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.5, 0.5),
        ]);
        assert_eq!(h.len(), 4);
        assert!(contains(&h, Point2::new(0.5, 0.9)));
    }

    #[test]
    fn picking_priority() {
        let (m, lvl, _) = room();
        let walls: Vec<_> = m.walls().map(|w| w.id).collect();
        let door = m.openings().next().unwrap().id;
        let slab = m.slabs().next().unwrap().id;
        // Inside the west wall (exterior face at x = 0, 26.5 cm thick).
        assert_eq!(
            pick(&m, lvl, Point2::new(0.1, 2.0), 0.01),
            Some(Element::Wall(walls[0]))
        );
        // On the door in the south wall (the south wall runs east → west).
        assert_eq!(
            pick(&m, lvl, Point2::new(3.0, 0.1), 0.01),
            Some(Element::Opening(door))
        );
        // In the middle of the room: the slab.
        assert_eq!(
            pick(&m, lvl, Point2::new(3.0, 2.0), 0.01),
            Some(Element::Slab(slab))
        );
        // Just outside the building, within tolerance of the west wall.
        assert_eq!(
            pick(&m, lvl, Point2::new(-0.05, 2.0), 0.1),
            Some(Element::Wall(walls[0]))
        );
        assert_eq!(pick(&m, lvl, Point2::new(-1.0, 2.0), 0.1), None);
    }

    #[test]
    fn window_selection_takes_whole_elements() {
        let (m, lvl, _) = room();
        // The west wall and nothing else.
        let got = in_window(&m, lvl, Point2::new(-0.5, -0.5), Point2::new(0.5, 4.5));
        assert_eq!(got, vec![Element::Wall(m.walls().next().unwrap().id)]);
        // Everything.
        let all = in_window(&m, lvl, Point2::new(7.0, 5.0), Point2::new(-1.0, -1.0));
        assert_eq!(all.len(), 6);
    }

    #[test]
    fn polygon_helpers() {
        let sq = [
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        assert!(contains(&sq, Point2::new(1.0, 1.0)));
        assert!(!contains(&sq, Point2::new(3.0, 1.0)));
        assert!((distance_to_outline(&sq, Point2::new(3.0, 1.0)) - 1.0).abs() < 1e-12);
        assert_eq!(
            nearest_on_segment(sq[0], sq[1], Point2::new(5.0, 3.0)),
            Point2::new(2.0, 0.0)
        );
    }

    #[test]
    fn elements_of_the_same_type() {
        let (mut m, lvl, lib) = room();
        // A partition across the room: another wall type.
        let partition = m
            .add_wall(NewWall {
                wall_type: lib.partition,
                level: lvl,
                start: Point2::new(3.0, 0.265),
                end: Point2::new(3.0, 3.735),
                reference: ReferenceLine::Center,
                height: 3.0,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
            .unwrap();
        let west = m.walls().next().unwrap().id;
        let facades = of_type_on_level(&m, lvl, type_of(&m, Element::Wall(west)).unwrap());
        assert_eq!(facades.len(), 4);
        assert!(!facades.contains(&Element::Wall(partition)));
        assert_eq!(
            of_type_on_level(&m, lvl, TypeOf::Wall(lib.partition)),
            vec![Element::Wall(partition)]
        );
        let door = m.openings().next().unwrap().id;
        assert_eq!(
            of_type_on_level(&m, lvl, type_of(&m, Element::Opening(door)).unwrap()),
            vec![Element::Opening(door)]
        );
        assert_eq!(
            of_type_on_level(&m, lvl, TypeOf::Slab(lib.ground_slab)).len(),
            1
        );
        assert_eq!(
            type_of(&m, Element::Dimension(archisim_core::DimensionId(1))),
            None
        );
    }
}
