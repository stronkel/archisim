//! What goes wrong between walls after much editing: two walls one on top
//! of the other, and an end left just short of the wall it was meant to
//! meet (a few centimetres that no one sees in plan, but that leave a
//! crack in the 3D, the IFC and the measurements).

use archisim_core::{LevelId, Model, Point2, WallId};

use crate::{wall_geometries, EndCut};

/// An end closer than this to another wall, without touching it, is a gap.
pub const GAP_REACH: f64 = 0.15;
/// Two walls side by side overlap when they share more than this length.
pub const MIN_OVERLAP: f64 = 0.05;

/// One problem between walls.
#[derive(Debug, Clone, PartialEq)]
pub enum WallIssue {
    /// `a` and `b` lie one over the other for `length` metres.
    Overlap { a: WallId, b: WallId, length: f64 },
    /// An end of `wall` (its start or not) stops `gap` metres short of
    /// `other`.
    Gap {
        wall: WallId,
        start: bool,
        other: WallId,
        gap: f64,
        at: Point2,
    },
}

/// The problems between the walls of a level.
pub fn wall_issues(model: &Model, level: LevelId) -> Vec<WallIssue> {
    let geos = wall_geometries(model, level);
    let mut v = Vec::new();
    // Overlaps: straight, parallel, their bodies across overlapping, and
    // running along each other.
    for (i, a) in geos.iter().enumerate() {
        if a.arc.is_some() {
            continue;
        }
        let Some(u) = (a.axis.1 - a.axis.0).normalized() else {
            continue;
        };
        let n = u.perp_left();
        let (alo, ahi) = band(a.exterior_offset, a.interior_offset);
        for b in &geos[i + 1..] {
            if b.arc.is_some() {
                continue;
            }
            let Some(ub) = (b.axis.1 - b.axis.0).normalized() else {
                continue;
            };
            if u.cross(ub).abs() > 0.01 {
                continue;
            }
            // `b`'s faces as offsets from `a`'s line.
            let base = (b.axis.0 - a.axis.0).dot(n);
            let sign = if u.dot(ub) > 0.0 { 1.0 } else { -1.0 };
            let (blo, bhi) = band(
                base + sign * b.exterior_offset,
                base + sign * b.interior_offset,
            );
            if alo.max(blo) >= ahi.min(bhi) - 0.01 {
                continue;
            }
            let len = (a.axis.1 - a.axis.0).length();
            let s0 = (b.axis.0 - a.axis.0).dot(u);
            let s1 = (b.axis.1 - a.axis.0).dot(u);
            let along = len.min(s0.max(s1)) - 0.0f64.max(s0.min(s1));
            if along > MIN_OVERLAP {
                v.push(WallIssue::Overlap {
                    a: a.wall,
                    b: b.wall,
                    length: along,
                });
            }
        }
    }
    // Gaps: a free end (square, and meant to join) just short of another
    // wall's outline.
    for g in &geos {
        let Some(w) = model.wall(g.wall) else {
            continue;
        };
        for (start, cut, p) in [
            (true, &g.start_cut, g.axis.0),
            (false, &g.end_cut, g.axis.1),
        ] {
            if *cut != EndCut::Square || !w.allow_join[if start { 0 } else { 1 }] {
                continue;
            }
            // Measured to each wall's body as drawn from its line and
            // faces (not to its outline, which has notches where other
            // walls butt into it).
            let dists: Vec<(f64, WallId)> = geos
                .iter()
                .filter(|o| o.wall != g.wall)
                .filter_map(|o| body_distance(o, p).map(|d| (d, o.wall)))
                .collect();
            // Touching its body, or its outline where a corner grows it.
            let touching = dists.iter().any(|(d, _)| *d <= 0.005)
                || geos
                    .iter()
                    .filter(|o| o.wall != g.wall)
                    .any(|o| contains(&o.outline, p) || outline_distance(&o.outline, p) <= 0.005);
            let near = dists
                .iter()
                .filter(|(d, _)| *d <= GAP_REACH)
                .min_by(|x, y| x.0.total_cmp(&y.0))
                .copied();
            if let (Some((gap, other)), false) = (near, touching) {
                v.push(WallIssue::Gap {
                    wall: g.wall,
                    start,
                    other,
                    gap,
                    at: p,
                });
            }
        }
    }
    v
}

fn band(a: f64, b: f64) -> (f64, f64) {
    (a.min(b), a.max(b))
}

/// Distance from `p` to a straight wall's body (its line between its ends,
/// between its faces); `None` for a curved wall.
fn body_distance(g: &crate::WallGeometry, p: Point2) -> Option<f64> {
    if g.arc.is_some() {
        return None;
    }
    let d = g.axis.1 - g.axis.0;
    let len = d.length();
    let u = d.normalized()?;
    let n = u.perp_left();
    let (lo, hi) = band(g.exterior_offset, g.interior_offset);
    let s = (p - g.axis.0).dot(u);
    let off = (p - g.axis.0).dot(n);
    let dx = 0.0f64.max(-s).max(s - len);
    let dy = 0.0f64.max(lo - off).max(off - hi);
    Some(dx.hypot(dy))
}

fn contains(poly: &[Point2], p: Point2) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

fn outline_distance(poly: &[Point2], p: Point2) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let d = b - a;
            let l2 = d.dot(d);
            let t = if l2 > 0.0 {
                ((p - a).dot(d) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            p.distance(a + d * t)
        })
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{
        CutPattern, Layer, LayerFunction, NewWall, ReferenceLine, WallFunction, WallTop,
    };

    fn wall(m: &mut Model, level: LevelId, a: Point2, b: Point2) -> WallId {
        let first = m.wall_types().next().map(|t| t.id);
        let t = match first {
            Some(t) => t,
            None => {
                let mat = m.add_material("A", "brick", [0, 0, 0], CutPattern::Solid);
                m.add_wall_type(
                    "Muro 20",
                    WallFunction::Exterior,
                    vec![Layer {
                        material: mat,
                        thickness: 0.2,
                        function: LayerFunction::Structure,
                    }],
                )
                .unwrap()
            }
        };
        m.add_wall(NewWall {
            wall_type: t,
            level,
            start: a,
            end: b,
            bulge: 0.0,
            reference: ReferenceLine::Center,
            height: 3.0,
            base_offset: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap()
    }

    #[test]
    fn overlaps_and_gaps_are_found() {
        let mut m = Model::new("Prueba");
        let lvl = m.add_level("Planta baja", 0.0);
        let p = Point2::new;
        let a = wall(&mut m, lvl, p(0.0, 0.0), p(6.0, 0.0));
        // Over the first, from 4 to 9 m: 2 m one over the other.
        let b = wall(&mut m, lvl, p(4.0, 0.02), p(9.0, 0.02));
        // A wall left 8 cm short of the first one's face.
        let t = m
            .wall_type(m.wall(a).unwrap().wall_type)
            .unwrap()
            .thickness();
        let c = wall(&mut m, lvl, p(2.0, 3.0), p(2.0, t / 2.0 + 0.08));
        let issues = wall_issues(&m, lvl);
        assert!(issues.iter().any(|i| matches!(i,
            WallIssue::Overlap { a: x, b: y, length } if *x == a && *y == b && (*length - 2.0).abs() < 1e-6)),
            "{issues:?}");
        assert!(issues.iter().any(|i| matches!(i,
            WallIssue::Gap { wall, start: false, other, gap, .. } if *wall == c && *other == a && (*gap - 0.08).abs() < 1e-6)),
            "{issues:?}");
        // Closed: no gap.
        m.stretch_wall(c, p(2.0, 3.0), p(2.0, 0.0)).unwrap();
        assert!(!wall_issues(&m, lvl)
            .iter()
            .any(|i| matches!(i, WallIssue::Gap { .. })));
    }
}
