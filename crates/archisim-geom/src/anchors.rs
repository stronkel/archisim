//! Associative dimensions: the points of a dimension tied to wall corners,
//! jambs of doors and windows and slab corners, so that the dimension
//! follows them when they move, as in Revit and ArchiCAD.

use std::collections::BTreeMap;

use archisim_core::{
    Anchor, AnchorSide, DimensionId, LevelId, Model, OpeningEdge, Point2, SectionId, SectionLine,
    WallId,
};

use crate::{opening_geometry, wall_geometry, WallGeometry};

/// How close a dimension point must be to a corner or jamb to be tied to it.
pub const ANCHOR_TOL: f64 = 1e-4;

/// Wall geometries computed once per change.
#[derive(Default)]
struct Cache {
    walls: BTreeMap<WallId, Option<WallGeometry>>,
}

impl Cache {
    fn wall(&mut self, model: &Model, id: WallId) -> Option<&WallGeometry> {
        self.walls
            .entry(id)
            .or_insert_with(|| wall_geometry(model, id))
            .as_ref()
    }
}

/// Where an anchor is now; `None` if its element is gone.
pub fn resolve(model: &Model, anchor: Anchor) -> Option<Point2> {
    resolve_in(model, &mut Cache::default(), anchor)
}

fn resolve_in(model: &Model, cache: &mut Cache, anchor: Anchor) -> Option<Point2> {
    match anchor {
        Anchor::WallEnd { wall, start, side } => {
            let w = model.wall(wall)?;
            if side == AnchorSide::Axis {
                return Some(if start { w.start } else { w.end });
            }
            let g = cache.wall(model, wall)?;
            let (s, e) = g.end_points();
            let end = if start { s } else { e };
            match side {
                AnchorSide::Exterior => end.first().copied(),
                _ => end.last().copied(),
            }
        }
        Anchor::Jamb { opening, end, side } => {
            let g = opening_geometry(model, opening)?;
            let t = if end { g.t1 } else { g.t0 };
            let off = match side {
                AnchorSide::Exterior => g.exterior_offset,
                AnchorSide::Axis => 0.0,
                AnchorSide::Interior => g.interior_offset,
            };
            // Curved walls: jambs are on the arc; straight ones on the line.
            match model.wall(g.wall).and_then(|w| w.arc()) {
                Some(_) => None,
                None => Some(g.point(t, off)),
            }
        }
        Anchor::SlabCorner { slab, index } => model.slab(slab)?.outline.get(index).copied(),
        // Section anchors are resolved with their section.
        Anchor::LevelHeight { .. } | Anchor::SlabFace { .. } | Anchor::OpeningEdge { .. } => None,
    }
}

/// How close a point of a dimension in a section must be to a height or a
/// jamb to be tied to it (the drawing's corners carry rounding).
pub const SECTION_TOL: f64 = 2e-3;

/// Where a section's x of a plan point is: along its line from its start.
fn along_section(s: &SectionLine, p: Point2) -> Option<f64> {
    let u = s.along()?;
    Some((p.x - s.start.x) * u.x + (p.y - s.start.y) * u.y)
}

/// The heights of a slab's top and underside, and its x range in a section.
fn slab_in_section(
    model: &Model,
    s: &SectionLine,
    slab: archisim_core::SlabId,
) -> Option<(f64, f64, f64, f64)> {
    let x = model.slab(slab)?;
    let level = model.level(x.level)?.elevation;
    let top = level + x.top_offset;
    let bottom = top - model.slab_type(x.slab_type).map_or(0.0, |t| t.thickness());
    let xs: Vec<f64> = x
        .outline
        .iter()
        .filter_map(|p| along_section(s, *p))
        .collect();
    let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Some((top, bottom, lo, hi))
}

/// A door or window as a section sees it: its x span and heights.
fn opening_in_section(
    model: &Model,
    s: &SectionLine,
    opening: archisim_core::OpeningId,
) -> Option<(f64, f64, f64, f64)> {
    let g = opening_geometry(model, opening)?;
    let w = model.wall(g.wall)?;
    let level = model.level(w.level)?.elevation;
    let a = along_section(s, g.point(g.t0, 0.0))?;
    let b = along_section(s, g.point(g.t1, 0.0))?;
    Some((a, b, level + g.sill, level + g.head))
}

/// Where a section anchor puts the point `p` of a dimension that measures
/// along `direction`: only the measured coordinate moves.
pub fn resolve_in_section(
    model: &Model,
    section: SectionId,
    anchor: Anchor,
    p: Point2,
    direction: Point2,
) -> Option<Point2> {
    let s = model.section(section)?;
    let q = match anchor {
        Anchor::LevelHeight { level } => Point2::new(p.x, model.level(level)?.elevation),
        Anchor::SlabFace { slab, top } => {
            let (t, b, ..) = slab_in_section(model, s, slab)?;
            Point2::new(p.x, if top { t } else { b })
        }
        Anchor::OpeningEdge { opening, edge } => {
            let (a, b, sill, head) = opening_in_section(model, s, opening)?;
            match edge {
                OpeningEdge::Sill => Point2::new(p.x, sill),
                OpeningEdge::Head => Point2::new(p.x, head),
                OpeningEdge::Start => Point2::new(a, p.y),
                OpeningEdge::End => Point2::new(b, p.y),
            }
        }
        _ => return None,
    };
    let k = (q.x - p.x) * direction.x + (q.y - p.y) * direction.y;
    Some(Point2::new(p.x + direction.x * k, p.y + direction.y * k))
}

/// The section anchor at a point of a dimension drawn in a section: a
/// sill, head or jamb of a door or window, a slab's top or underside, or a
/// level's floor.
pub fn find_in_section(
    model: &Model,
    section: SectionId,
    p: Point2,
    direction: Point2,
) -> Option<Anchor> {
    let s = model.section(section)?;
    let reach = s.depth + 0.5;
    let near = |a: f64, b: f64| (a - b).abs() <= SECTION_TOL;
    let seen = |q: Point2| {
        let Some(u) = s.along() else { return false };
        let n = u.perp_left();
        let d = (q.x - s.start.x) * n.x + (q.y - s.start.y) * n.y;
        (-0.5..=reach).contains(&d)
    };
    let heights = direction.y.abs() > 0.9;
    let mut openings: Vec<_> = model
        .openings()
        .filter(|o| {
            opening_geometry(model, o.id).is_some_and(|g| seen(g.point((g.t0 + g.t1) / 2.0, 0.0)))
        })
        .map(|o| o.id)
        .collect();
    openings.sort();
    for o in openings {
        let Some((a, b, sill, head)) = opening_in_section(model, s, o) else {
            continue;
        };
        let (lo, hi) = (a.min(b), a.max(b));
        if heights {
            if p.x >= lo - 0.05 && p.x <= hi + 0.05 {
                if near(p.y, sill) {
                    return Some(Anchor::OpeningEdge {
                        opening: o,
                        edge: OpeningEdge::Sill,
                    });
                }
                if near(p.y, head) {
                    return Some(Anchor::OpeningEdge {
                        opening: o,
                        edge: OpeningEdge::Head,
                    });
                }
            }
        } else if p.y >= sill - 0.05 && p.y <= head + 0.05 {
            if near(p.x, a) {
                return Some(Anchor::OpeningEdge {
                    opening: o,
                    edge: OpeningEdge::Start,
                });
            }
            if near(p.x, b) {
                return Some(Anchor::OpeningEdge {
                    opening: o,
                    edge: OpeningEdge::End,
                });
            }
        }
    }
    if !heights {
        return None;
    }
    for x in model.slabs() {
        let Some((top, bottom, lo, hi)) = slab_in_section(model, s, x.id) else {
            continue;
        };
        if p.x < lo - 0.05 || p.x > hi + 0.05 {
            continue;
        }
        if near(p.y, top) {
            return Some(Anchor::SlabFace {
                slab: x.id,
                top: true,
            });
        }
        if near(p.y, bottom) {
            return Some(Anchor::SlabFace {
                slab: x.id,
                top: false,
            });
        }
    }
    model
        .levels()
        .into_iter()
        .find(|l| near(p.y, l.elevation))
        .map(|l| Anchor::LevelHeight { level: l.id })
}

/// The anchor at a point of a level, if a wall corner, a jamb or a slab
/// corner is there. Where walls meet, the wall that runs along `direction`
/// (the one whose length the dimension measures) is preferred.
pub fn find(model: &Model, level: LevelId, p: Point2, direction: Point2) -> Option<Anchor> {
    find_in(model, &mut Cache::default(), level, p, direction)
}

fn find_in(
    model: &Model,
    cache: &mut Cache,
    level: LevelId,
    p: Point2,
    direction: Point2,
) -> Option<Anchor> {
    let near = |q: Point2| q.distance(p) <= ANCHOR_TOL;
    let mut walls: Vec<(f64, WallId)> = model
        .walls_on_level(level)
        .map(|w| {
            let d = w.end - w.start;
            let along = d.normalized().map_or(0.0, |u| u.dot(direction).abs());
            (along, w.id)
        })
        .collect();
    walls.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let walls: Vec<WallId> = walls.into_iter().map(|w| w.1).collect();
    for &id in &walls {
        for start in [true, false] {
            for side in [AnchorSide::Exterior, AnchorSide::Interior, AnchorSide::Axis] {
                let a = Anchor::WallEnd {
                    wall: id,
                    start,
                    side,
                };
                if resolve_in(model, cache, a).is_some_and(near) {
                    return Some(a);
                }
            }
        }
    }
    for &id in &walls {
        let ops: Vec<_> = model.openings_in_wall(id).map(|o| o.id).collect();
        for o in ops {
            for end in [false, true] {
                for side in [AnchorSide::Exterior, AnchorSide::Interior, AnchorSide::Axis] {
                    let a = Anchor::Jamb {
                        opening: o,
                        end,
                        side,
                    };
                    if resolve_in(model, cache, a).is_some_and(near) {
                        return Some(a);
                    }
                }
            }
        }
    }
    for s in model.slabs_on_level(level) {
        if let Some(index) = s.outline.iter().position(|q| near(*q)) {
            return Some(Anchor::SlabCorner { slab: s.id, index });
        }
    }
    None
}

/// After a change: dimensions created or changed by it are tied to what
/// is under their points; the others follow what they are tied to.
/// `before` holds every dimension's points before the change.
pub fn follow(model: &mut Model, before: &BTreeMap<DimensionId, Vec<Point2>>) {
    let mut cache = Cache::default();
    type Row = (
        DimensionId,
        LevelId,
        Vec<Point2>,
        Vec<Option<Anchor>>,
        Point2,
        Point2,
        Option<SectionId>,
    );
    let dims: Vec<Row> = model
        .dimensions()
        .map(|d| {
            (
                d.id,
                d.level,
                d.points.clone(),
                d.anchors.clone(),
                d.position,
                d.direction,
                d.section,
            )
        })
        .collect();
    for (id, level, points, anchors, position, direction, section) in dims {
        let edited = before.get(&id) != Some(&points);
        if edited {
            let found: Vec<Option<Anchor>> = points
                .iter()
                .map(|p| match section {
                    Some(sid) => find_in_section(model, sid, *p, direction),
                    None => find_in(model, &mut cache, level, *p, direction),
                })
                .collect();
            if found != anchors {
                let _ = model.set_dimension_anchors(id, found);
            }
            continue;
        }
        if anchors.is_empty() {
            continue;
        }
        let mut moved = points.clone();
        let mut kept = anchors.clone();
        for (i, a) in anchors.iter().enumerate() {
            let Some(a) = a else { continue };
            let now = match section {
                Some(sid) => resolve_in_section(model, sid, *a, points[i], direction),
                None => resolve_in(model, &mut cache, *a),
            };
            match now {
                Some(q) => moved[i] = q,
                // Its element is gone: the point stays where it was.
                None => kept[i] = None,
            }
        }
        if moved != points && model.set_dimension(id, moved, position).is_err() {
            // The points fell onto each other: the dimension is freed.
            kept = Vec::new();
        }
        if kept != anchors {
            let _ = model.set_dimension_anchors(id, kept);
        }
    }
}

/// Every dimension's points, for [`follow`].
pub fn snapshot(model: &Model) -> BTreeMap<DimensionId, Vec<Point2>> {
    model
        .dimensions()
        .map(|d| (d.id, d.points.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{
        CutPattern, Layer, LayerFunction, NewDimension, NewWall, ReferenceLine, WallFunction,
        WallTop,
    };

    #[test]
    fn a_dimension_follows_the_wall_it_measures() {
        let mut m = Model::new("P");
        let lvl = m.add_level("PB", 0.0);
        let a = m.add_material("A", "brick", [0, 0, 0], CutPattern::Solid);
        let t = m
            .add_wall_type(
                "Fachada",
                WallFunction::Exterior,
                vec![Layer {
                    material: a,
                    thickness: 0.3,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        let w = m
            .add_wall(NewWall {
                wall_type: t,
                level: lvl,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(5.0, 0.0),
                reference: ReferenceLine::ExteriorFace,
                height: 3.0,
                base_offset: 0.0,
                bulge: 0.0,
                top: WallTop::Unconnected,
            })
            .unwrap();
        let before = snapshot(&m);
        let d = m
            .add_dimension(NewDimension {
                level: lvl,
                points: vec![Point2::new(0.0, 0.0), Point2::new(5.0, 0.0)],
                direction: Point2::new(1.0, 0.0),
                position: Point2::new(0.0, 1.0),
                section: None,
            })
            .unwrap();
        follow(&mut m, &before);
        assert!(m.dimension(d).unwrap().anchors.iter().all(Option::is_some));
        // The wall is stretched: the dimension measures 7 m.
        let before = snapshot(&m);
        m.move_wall(w, Point2::new(0.0, 0.0), Point2::new(7.0, 0.0))
            .unwrap();
        follow(&mut m, &before);
        let v = m.dimension(d).unwrap().values();
        assert!((v[0] - 7.0).abs() < 1e-9, "{v:?}");
        // The wall is deleted: the dimension stays, free.
        let before = snapshot(&m);
        m.remove_wall(w).unwrap();
        follow(&mut m, &before);
        assert!(m.dimension(d).unwrap().anchors.is_empty());
    }
}
