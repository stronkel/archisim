//! The trusses of light frame floors and roofs worked out as lattices: the
//! chords continuous, the posts and diagonals pinned at both ends, on
//! their two bearings, with the load of their strip of floor or roof on
//! the nodes of the top chord. Each piece is then checked for its axial
//! force (tension, or compression with buckling over its length) and the
//! chords also for their bending; the deflection at the middle against
//! the span / 300.

use std::collections::{BTreeMap, HashSet};

use archisim_core::{FrameMaterial, Framing, Model, Point2};
use archisim_geom::framing::{Member, Role};

use crate::cases::{Case, Combination, Kind};
use crate::cold::{self, Cold};
use crate::frame::{internal, Bar, Fixity, Frame, Load, Section, Solver, PINNED, ROLLER};
use crate::gravity::{self, area_loads, Takedown};
use crate::lightframe::{Check, Status, Subject};
use crate::timber::{self, Piece};

fn dec(v: f64, p: usize) -> String {
    crate::text::dec(v, p)
}

fn status(u: f64) -> Status {
    if u <= 1.0 {
        Status::Pass
    } else {
        Status::Fail
    }
}

/// Members two ends closer than this are the same node.
const SAME_NODE: f64 = 0.06;
/// A truss's deflection limit, of its span.
const DEFLECTION: f64 = 300.0;

/// What a piece of a truss is, for the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Top,
    Bottom,
    Web,
}

impl Part {
    fn label(self) -> &'static str {
        match self {
            Part::Top => "cordón superior",
            Part::Bottom => "cordón inferior o tirante",
            Part::Web => "montante o diagonal",
        }
    }
}

/// The members of one truss: those in one upright plane.
fn trusses(members: &[Member]) -> Vec<Vec<usize>> {
    let plan = |m: &Member| {
        (
            Point2::new(m.start[0], m.start[1]),
            Point2::new(m.end[0], m.end[1]),
        )
    };
    // The lines (angle, offset) of the pieces that run along in plan.
    let mut lines: Vec<(Point2, archisim_core::Vec2, Vec<usize>)> = Vec::new();
    let mut upright: Vec<usize> = Vec::new();
    for (i, m) in members.iter().enumerate() {
        if !in_truss(m.role) {
            continue;
        }
        let (a, b) = plan(m);
        let Some(d) = (b - a).normalized() else {
            upright.push(i);
            continue;
        };
        if (b - a).length() < 0.05 {
            upright.push(i);
            continue;
        }
        let found = lines
            .iter_mut()
            .find(|(p, u, _)| u.cross(d).abs() < 0.02 && (a - *p).cross(*u).abs() < 0.03);
        match found {
            Some((_, _, list)) => list.push(i),
            None => lines.push((a, d, vec![i])),
        }
    }
    for i in upright {
        let (a, _) = plan(&members[i]);
        if let Some((_, _, list)) = lines
            .iter_mut()
            .find(|(p, u, _)| (a - *p).cross(*u).abs() < 0.05)
        {
            list.push(i);
        }
    }
    lines
        .into_iter()
        .map(|(_, _, list)| list)
        .filter(|list| list.iter().any(|&i| members[i].role == Role::Web))
        .collect()
}

fn in_truss(r: Role) -> bool {
    matches!(
        r,
        Role::Chord | Role::Web | Role::Rafter | Role::Tie | Role::Collar
    )
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// The section a piece has in the solver, and its resistances.
enum Res {
    Steel(Cold),
    Timber(Piece),
}

impl Res {
    fn of(m: &Member) -> Res {
        match m.material {
            FrameMaterial::Steel => Res::Steel(Cold::from_section(&m.section)),
            FrameMaterial::Timber => Res::Timber(Piece::from_section(&m.section)),
        }
    }

    fn section(&self) -> Section {
        let (a, i, e, g) = match self {
            Res::Steel(c) => {
                let s = c.gross();
                (s.a * 1e-6, s.iy * 1e-12, 210e6, 81e6)
            }
            Res::Timber(p) => (p.area() * 1e-6, p.i_strong() * 1e-12, 11e6, 0.69e6),
        };
        Section {
            a,
            iy: i,
            iz: i * 0.2,
            j: i * 0.05,
            e,
            g,
        }
    }
}

/// One truss solved: its pieces as bars and the forces of each bar per
/// case: N (tension positive), and |M| at its ends.
struct Solved {
    bars: Vec<(usize, Part, f64)>,
    forces: BTreeMap<Case, Vec<(f64, f64)>>,
    /// Per case, the largest downward movement of a node (m).
    sag: BTreeMap<Case, f64>,
    span: f64,
}

#[allow(clippy::too_many_arguments)]
fn solve(
    model: &Model,
    td: &Takedown,
    plates: &[gravity::Plate],
    i: usize,
    framing: &Framing,
    members: &[Member],
    list: &[usize],
    cases: &[Case],
) -> Option<Solved> {
    let mut nodes: Vec<[f64; 3]> = Vec::new();
    let node = |p: [f64; 3], nodes: &mut Vec<[f64; 3]>| -> usize {
        if let Some(k) = nodes.iter().position(|q| norm(sub(*q, p)) < SAME_NODE) {
            return k;
        }
        nodes.push(p);
        nodes.len() - 1
    };
    let chords: Vec<usize> = list
        .iter()
        .copied()
        .filter(|&k| members[k].role != Role::Web)
        .collect();
    let webs: Vec<usize> = list
        .iter()
        .copied()
        .filter(|&k| members[k].role == Role::Web)
        .collect();
    // The chords' axes as they meet: a tie's ends on the rafters at the
    // heels, the rafters' tops on each other at the ridge.
    let project = |p: [f64; 3], a: [f64; 3], b: [f64; 3]| -> ([f64; 3], f64) {
        let ax = sub(b, a);
        let l2 = dot(ax, ax).max(1e-12);
        let t = (dot(sub(p, a), ax) / l2).clamp(0.0, 1.0);
        let q = [a[0] + ax[0] * t, a[1] + ax[1] * t, a[2] + ax[2] * t];
        (q, norm(sub(p, q)))
    };
    let mut ends: Vec<(usize, [f64; 3], [f64; 3], f64)> = chords
        .iter()
        .map(|&c| (c, members[c].start, members[c].end, 0.0))
        .collect();
    for k in 0..ends.len() {
        let (c, a, b, _) = ends[k];
        if members[c].role != Role::Tie {
            continue;
        }
        let heel = |p: [f64; 3]| {
            ends.iter()
                .filter(|e| members[e.0].role == Role::Rafter)
                .map(|e| project(p, e.1, e.2))
                .filter(|(_, d)| *d < 0.35)
                .min_by(|x, y| x.1.total_cmp(&y.1))
                .map_or((p, 0.0), |x| x)
        };
        let ((a2, da), (b2, db)) = (heel(a), heel(b));
        ends[k] = (c, a2, b2, da.max(db));
    }
    for k in 0..ends.len() {
        let (c, a, b, shift) = ends[k];
        let reach = |o: &(usize, [f64; 3], [f64; 3], f64)| {
            let m = &members[o.0];
            m.section.depth.max(m.section.width) / 2.0 + 0.04
        };
        let meet = |p: [f64; 3]| {
            ends.iter()
                .enumerate()
                .filter(|(j, o)| *j != k && o.0 != c)
                .map(|(_, o)| {
                    let (q, d) = project(p, o.1, o.2);
                    (q, d, reach(o))
                })
                .filter(|(_, d, r)| *d > 1e-9 && *d < *r)
                .min_by(|x, y| x.1.total_cmp(&y.1))
                .map_or(p, |x| x.0)
        };
        if members[c].role == Role::Rafter {
            ends[k] = (c, meet(a), meet(b), shift);
        }
    }
    // Where a web's end meets a chord: on its axis, if near enough.
    let onto = |p: [f64; 3]| -> Option<[f64; 3]> {
        ends.iter()
            .map(|&(c, a, b, shift)| {
                let m = &members[c];
                let (q, d) = project(p, a, b);
                (
                    q,
                    d,
                    m.section.depth.max(m.section.width) / 2.0 + 0.04 + shift,
                )
            })
            .filter(|(_, d, r)| d < r)
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|x| x.0)
    };
    for &(_, a, b, _) in &ends {
        node(a, &mut nodes);
        node(b, &mut nodes);
    }
    let mut web_ends: Vec<(usize, usize, usize)> = Vec::new();
    for &w in &webs {
        let m = &members[w];
        let a = node(onto(m.start).unwrap_or(m.start), &mut nodes);
        let b = node(onto(m.end).unwrap_or(m.end), &mut nodes);
        if a != b {
            web_ends.push((w, a, b));
        }
    }
    // The chords cut at the nodes on them.
    let mut bars: Vec<(usize, Part, Bar)> = Vec::new();
    let top_z = chords
        .iter()
        .map(|&c| (members[c].start[2] + members[c].end[2]) / 2.0)
        .fold(f64::NEG_INFINITY, f64::max);
    for &(c, start, end, _) in &ends {
        let m = &members[c];
        let ax = sub(end, start);
        let l = norm(ax);
        if l < 1e-6 {
            continue;
        }
        let mut on: Vec<(f64, usize)> = nodes
            .iter()
            .enumerate()
            .filter_map(|(k, p)| {
                let t = dot(sub(*p, start), ax) / (l * l);
                let q = [
                    start[0] + ax[0] * t,
                    start[1] + ax[1] * t,
                    start[2] + ax[2] * t,
                ];
                ((-0.01..=1.01).contains(&t) && norm(sub(*p, q)) < 0.02).then_some((t, k))
            })
            .collect();
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        on.dedup_by(|a, b| a.1 == b.1);
        let mid_z = (m.start[2] + m.end[2]) / 2.0;
        let part = match m.role {
            Role::Rafter => Part::Top,
            Role::Chord if (mid_z - top_z).abs() < 0.05 => Part::Top,
            _ => Part::Bottom,
        };
        let sec = Res::of(m).section();
        for w in on.windows(2) {
            bars.push((
                c,
                part,
                Bar {
                    i: w[0].1,
                    j: w[1].1,
                    section: sec,
                    up: m.across,
                    hinge_i: false,
                    hinge_j: false,
                },
            ));
        }
    }
    for (w, a, b) in web_ends {
        let m = &members[w];
        bars.push((
            w,
            Part::Web,
            Bar {
                i: a,
                j: b,
                section: Res::of(m).section(),
                up: m.across,
                hinge_i: true,
                hinge_j: true,
            },
        ));
    }
    if bars.len() < 3 {
        return None;
    }
    // The bearings: the ends of the tie or bottom chord, the two farthest
    // apart in plan.
    let bottom: Vec<usize> = bars
        .iter()
        .filter(|b| b.1 == Part::Bottom)
        .flat_map(|b| [b.2.i, b.2.j])
        .collect();
    let mut pair = None;
    let mut far = 0.0;
    for &a in &bottom {
        for &b in &bottom {
            let d =
                ((nodes[a][0] - nodes[b][0]).powi(2) + (nodes[a][1] - nodes[b][1]).powi(2)).sqrt();
            if d > far {
                far = d;
                pair = Some((a, b));
            }
        }
    }
    let (sa, sb) = pair?;
    if far < 0.5 {
        return None;
    }
    // Also on the walls and beams under it on the way (a bearing wall in
    // the middle of a floor): its bottom chord's nodes over them.
    let held_by = gravity::plate_supports(model, td, &plates[i]);
    let mut supports: Vec<(usize, Fixity)> = vec![(sa, PINNED), (sb, ROLLER)];
    let (ea, eb) = (
        Point2::new(nodes[sa][0], nodes[sa][1]),
        Point2::new(nodes[sb][0], nodes[sb][1]),
    );
    let mut along: Vec<f64> = vec![0.0, far];
    // Where the line of the truss crosses each of them, a node on the
    // bottom chord (the bar there cut in two) held up and down.
    let mut hits: Vec<Point2> = Vec::new();
    for sp in held_by.iter().filter(|sp| sp.path.len() > 1) {
        for w in sp.path.windows(2) {
            if let Some(h) = crossing(ea, eb, w[0], w[1]) {
                let t = h.distance(ea);
                if t > 0.2 && t < far - 0.2 {
                    hits.push(h);
                }
            }
        }
    }
    for h in hits {
        let found = bars.iter().position(|b| {
            if b.1 != Part::Bottom {
                return false;
            }
            let (p, q) = (nodes[b.2.i], nodes[b.2.j]);
            let (d, _) =
                crate::geo::to_segment(h, Point2::new(p[0], p[1]), Point2::new(q[0], q[1]));
            d < 0.05
        });
        let Some(k) = found else { continue };
        let (p, q) = (nodes[bars[k].2.i], nodes[bars[k].2.j]);
        let lp = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2))
            .sqrt()
            .max(1e-9);
        let t = (((h.x - p[0]) * (q[0] - p[0]) + (h.y - p[1]) * (q[1] - p[1])) / (lp * lp))
            .clamp(0.0, 1.0);
        let at = [
            p[0] + (q[0] - p[0]) * t,
            p[1] + (q[1] - p[1]) * t,
            p[2] + (q[2] - p[2]) * t,
        ];
        let n = node(at, &mut nodes);
        if n != bars[k].2.i && n != bars[k].2.j {
            let mut second = bars[k].clone();
            second.2.i = n;
            bars[k].2.j = n;
            bars.push(second);
        }
        if !supports.iter().any(|x| x.0 == n) {
            supports.push((n, ROLLER));
            along.push(h.distance(ea).min(far));
        }
    }
    along.sort_by(f64::total_cmp);
    // The longest span between its bearings.
    let span = along
        .windows(2)
        .map(|w| w[1] - w[0])
        .fold(0.0, f64::max)
        .max(0.5);
    let _ = eb;
    let frame = Frame {
        nodes: nodes.clone(),
        bars: bars.iter().map(|b| b.2.clone()).collect(),
        supports,
        springs: Vec::new(),
    };
    // The loads of its strip on the top chord's nodes.
    let rooms: Vec<_> = model.rooms_on_level(plates[i].level).collect();
    let s = framing.spacing;
    let mut node_loads: BTreeMap<Case, Vec<f64>> = BTreeMap::new();
    for (_, part, b) in &bars {
        if *part != Part::Top {
            continue;
        }
        let (p, q) = (nodes[b.i], nodes[b.j]);
        let lp = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
        let mid = Point2::new((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
        for (case, kn_m2) in area_loads(model, plates, i, &rooms, mid) {
            let v = node_loads
                .entry(case)
                .or_insert_with(|| vec![0.0; nodes.len()]);
            let w = kn_m2 * s * lp;
            v[b.i] += w / 2.0;
            v[b.j] += w / 2.0;
        }
    }
    // What stands on it (walls, posts) at its nearest top node.
    let tops: Vec<usize> = bars
        .iter()
        .filter(|b| b.1 == Part::Top)
        .flat_map(|b| [b.2.i, b.2.j])
        .collect();
    // What stands right over a wall or beam under the floor goes into
    // it, not into the truss.
    let supports_of = &held_by;
    let (pa, pb) = (
        Point2::new(nodes[sa][0], nodes[sa][1]),
        Point2::new(nodes[sb][0], nodes[sb][1]),
    );
    for (p, case, kn) in &td.plate_incoming[i] {
        let over = supports_of
            .iter()
            .any(|sp| sp.path.len() > 1 && crate::geo::to_path(*p, &sp.path).0 < 0.12);
        if over || crate::geo::to_segment(*p, pa, pb).0 > s / 2.0 {
            continue;
        }
        let near = tops.iter().copied().min_by(|a, b| {
            let d = |k: usize| (nodes[k][0] - p.x).hypot(nodes[k][1] - p.y);
            d(*a).total_cmp(&d(*b))
        });
        if let Some(k) = near {
            {
                node_loads
                    .entry(*case)
                    .or_insert_with(|| vec![0.0; nodes.len()])[k] += kn;
            }
        }
    }
    let solver = Solver::new(&frame);
    let mut forces = BTreeMap::new();
    let mut sag = BTreeMap::new();
    for case in cases {
        let Some(v) = node_loads.get(case) else {
            continue;
        };
        let loads: Vec<Load> = v
            .iter()
            .enumerate()
            .filter(|(_, f)| f.abs() > 1e-9)
            .map(|(k, f)| Load::Node {
                node: k,
                f: [0.0, 0.0, -f, 0.0, 0.0, 0.0],
            })
            .collect();
        if loads.is_empty() {
            continue;
        }
        let sol = solver.solve(&loads);
        let per: Vec<(f64, f64)> = (0..bars.len())
            .map(|k| {
                let a = internal(&sol.end_forces[k], &[], 0.0);
                let l = solver.bar_length(k);
                let b = internal(&sol.end_forces[k], &[], l);
                (
                    a[0],
                    a[4].abs().max(b[4].abs()).max(a[5].abs()).max(b[5].abs()),
                )
            })
            .collect();
        forces.insert(*case, per);
        let down = sol.displacements.iter().map(|d| -d[2]).fold(0.0, f64::max);
        sag.insert(*case, down);
    }
    // A lattice that moves more than its span is not one (a piece with
    // nothing at one end): it is left to the checks as beams.
    if sag.values().any(|d| !d.is_finite() || *d > far / 10.0) {
        return None;
    }
    Some(Solved {
        bars: bars
            .iter()
            .enumerate()
            .map(|(k, b)| (b.0, b.1, solver.bar_length(k)))
            .collect(),
        forces,
        sag,
        span,
    })
}

/// The trusses among a framed floor's or roof's members: works each out
/// and adds the worst piece of each kind (top chord, bottom chord or tie,
/// webs) and the worst deflection. Returns the members it took (for the
/// rafters not to be checked again as beams).
#[allow(clippy::too_many_arguments)]
pub(crate) fn lattices(
    model: &Model,
    td: &Takedown,
    plates: &[gravity::Plate],
    i: usize,
    framing: &Framing,
    members: &[Member],
    subject: Subject,
    combos: &[Combination],
    cases: &[Case],
    out: &mut Vec<Check>,
) -> HashSet<usize> {
    let mut taken = HashSet::new();
    let altitude = model.site_altitude();
    let mut worst: BTreeMap<Part, Check> = BTreeMap::new();
    let mut sag_worst: Option<Check> = None;
    let level = model
        .level(plates[i].level)
        .map_or(String::new(), |l| l.name.clone());
    let what = if plates[i].roof {
        "Cercha"
    } else {
        "Vigueta en celosía"
    };
    for list in trusses(members) {
        let Some(solved) = solve(model, td, plates, i, framing, members, &list, cases) else {
            continue;
        };
        taken.extend(list.iter().copied());
        for (k, &(m_idx, part, bar_len)) in solved.bars.iter().enumerate() {
            let m = &members[m_idx];
            let res = Res::of(m);
            // Buckling between the nodes.
            let l = bar_len.max(0.1);
            for combo in combos {
                if !matches!(combo.kind, Kind::Ultimate) {
                    continue;
                }
                let (mut n, mut mm) = (0.0, 0.0);
                for (case, per) in &solved.forces {
                    let f = combo.factor(*case);
                    n += f * per[k].0;
                    mm += f * per[k].1;
                }
                // The webs are pinned: no bending; the top chord is held
                // sideways by the deck, the rest buckle both ways.
                let held = part == Part::Top;
                let (u, detail) = match &res {
                    Res::Steel(c) => {
                        let g = c.gross();
                        let nt = g.a * cold::FYB / cold::GAMMA_M0 / 1000.0;
                        let (nb, _) = c.nb_rd(l, if held { None } else { Some(l) });
                        let mc = c.mc_rd();
                        let um = if part == Part::Web { 0.0 } else { mm / mc };
                        if n >= 0.0 {
                            (
                                n / nt + um,
                                format!("tracción {} kN (Nt,Rd {})", dec(n, 1), dec(nt, 1)),
                            )
                        } else {
                            (
                                -n / nb + um,
                                format!(
                                    "compresión {} kN (Nb,Rd {} en {} m)",
                                    dec(-n, 1),
                                    dec(nb, 1),
                                    dec(l, 2)
                                ),
                            )
                        }
                    }
                    Res::Timber(p) => {
                        let kmod = timber::kmod_of(combo, altitude);
                        let mb = if part == Part::Web { 0.0 } else { mm };
                        if n >= 0.0 {
                            let (ub, _) = p.bending_shear(mb, 0.0, kmod);
                            (
                                p.tension(n, kmod) + ub,
                                format!("tracción {} kN", dec(n, 1)),
                            )
                        } else {
                            (
                                p.compression_bending(
                                    -n,
                                    mb,
                                    l,
                                    if held { None } else { Some(l) },
                                    kmod,
                                ),
                                format!("compresión {} kN en {} m", dec(-n, 1), dec(l, 2)),
                            )
                        }
                    }
                };
                let c = Check {
                    subject,
                    what: format!(
                        "{what} de {} m ({level}), {} {}: {detail}{}",
                        dec(solved.span, 2),
                        part.label(),
                        m.section.name,
                        if part != Part::Web && mm > 0.005 {
                            format!(", M {} kN·m", dec(mm, 2))
                        } else {
                            String::new()
                        }
                    ),
                    rule: match m.material {
                        FrameMaterial::Steel => {
                            "Celosía: esfuerzo axil y pandeo de cada pieza (EN 1993-1-3, 6.1.2, 6.1.3 y 6.2)"
                        }
                        FrameMaterial::Timber => {
                            "Celosía: esfuerzo axil y pandeo de cada pieza (EN 1995-1-1, 6.1.2, 6.2.4 y 6.3.2)"
                        }
                    },
                    ratio: u,
                    status: status(u),
                    advice: (u > 1.0).then(|| match part {
                        Part::Web => "una pieza más gruesa o más montantes".to_string(),
                        _ => "más canto o espesor en los cordones, o las cerchas más juntas"
                            .to_string(),
                    }),
                };
                if worst.get(&part).is_none_or(|w| c.ratio > w.ratio) {
                    worst.insert(part, c);
                }
            }
        }
        // The deflection under the characteristic loads.
        for combo in combos {
            if !matches!(combo.kind, Kind::Characteristic) {
                continue;
            }
            let d: f64 = solved
                .sag
                .iter()
                .map(|(case, s)| combo.factor(*case) * s)
                .sum();
            let limit = solved.span / DEFLECTION;
            let u = d / limit;
            let c = Check {
                subject,
                what: format!(
                    "{what} de {} m ({level}): flecha {} mm (límite L/{} = {} mm)",
                    dec(solved.span, 2),
                    dec(d * 1000.0, 1),
                    DEFLECTION,
                    dec(limit * 1000.0, 1)
                ),
                rule: "Flecha de la celosía (DB-SE, 4.3.3.1)",
                ratio: u,
                status: status(u),
                advice: (u > 1.0).then(|| "más canto de cercha".to_string()),
            };
            if sag_worst.as_ref().is_none_or(|w| c.ratio > w.ratio) {
                sag_worst = Some(c);
            }
        }
    }
    out.extend(worst.into_values());
    out.extend(sag_worst);
    taken
}

/// Where the segments `a`–`b` and `c`–`d` cross, in plan.
fn crossing(a: Point2, b: Point2, c: Point2, d: Point2) -> Option<Point2> {
    let r = b - a;
    let q = d - c;
    let den = r.cross(q);
    if den.abs() < 1e-12 {
        return None;
    }
    let t = (c - a).cross(q) / den;
    let u = (c - a).cross(r) / den;
    ((0.0..=1.0).contains(&t) && (-0.02..=1.02).contains(&u)).then(|| a + r * t)
}
