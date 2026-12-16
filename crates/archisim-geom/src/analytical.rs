//! The structure as bars and nodes, for a structural engineer's program
//! (CYPE 3D, SAP2000, RFEM…): an analytical model to start from, not to
//! calculate with as it is.
//!
//! Every member of the light frame (studs, tracks, joists, headers, posts,
//! beams…) becomes a bar along its axis, and every column or beam that is
//! not framed, one along its own. The members of a frame do not meet on
//! their axes (a stud stops at its track's web, a joist on the wall under
//! it), so each end is carried onto the nearest axis it rests on, within
//! the sizes of the two sections: there the two are joined in a node, and
//! the bar it lands on is split. The nodes at the foot of the lowest walls
//! and posts are supports (pinned).
//!
//! Plates (straps across the studs, gussets) are left out: they are not
//! bars. Diagonal straps stay, as bars that the engineer will make
//! tension-only.

use std::collections::HashMap;

use archisim_core::{FrameMaterial, FrameSection, Model, Profile};

use crate::framing::{all_members, Role};
use crate::solid::SolidOwner;

type P3 = [f64; 3];

/// A bar's section: a framing profile or a column's or beam's own.
#[derive(Debug, Clone, PartialEq)]
pub enum BarSection {
    Frame(FrameSection, FrameMaterial),
    Member { name: String, profile: Profile },
}

impl BarSection {
    /// Its name, as a catalogue would call it.
    pub fn name(&self) -> String {
        match self {
            BarSection::Frame(s, _) => s.name.clone(),
            BarSection::Member { name, .. } => name.clone(),
        }
    }

    fn reach(&self) -> f64 {
        match self {
            BarSection::Frame(s, _) => s.depth.max(s.width),
            BarSection::Member { profile, .. } => {
                let (w, d) = profile.size();
                w.max(d)
            }
        }
    }
}

/// A node: a point where bars meet, or a support.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub at: P3,
    /// Translations held (a pinned support at the foundation).
    pub support: bool,
}

/// A bar between two nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub a: usize,
    pub b: usize,
    pub section: BarSection,
    /// The material's name (steel grade, timber class, the member type's).
    pub material: String,
    /// What it is (montante, canal, vigueta, pilar…).
    pub role: String,
    pub owner: SolidOwner,
    /// The direction of the section's depth (its local z), across the bar.
    pub axis: P3,
}

/// The analytical model.
#[derive(Debug, Clone, Default)]
pub struct Network {
    pub nodes: Vec<Node>,
    pub bars: Vec<Bar>,
    /// Bars left out because they did not reach anything that stands
    /// (a piece of blocking whose studs were not found).
    pub loose: usize,
}

impl Network {
    pub fn supports(&self) -> usize {
        self.nodes.iter().filter(|n| n.support).count()
    }
}

/// A member before it is joined: an axis with its section.
struct Line {
    a: P3,
    b: P3,
    section: BarSection,
    material: String,
    role: String,
    owner: SolidOwner,
    axis: P3,
}

/// The analytical model of everything that carries load in the model.
pub fn frame_network(model: &Model) -> Network {
    let mut lines: Vec<Line> = Vec::new();
    for m in all_members(model) {
        if matches!(m.role, Role::Strap | Role::Gusset) || m.section.is_flat() {
            continue;
        }
        if len(sub(m.end, m.start)) < 1e-3 {
            continue;
        }
        let grade = if m.section.is_steel() {
            "S350GD"
        } else {
            "C24"
        };
        lines.push(Line {
            a: m.start,
            b: m.end,
            role: m.role.name(m.material).to_string(),
            section: BarSection::Frame(m.section.clone(), m.material),
            material: grade.to_string(),
            owner: m.owner,
            axis: m.across,
        });
    }
    // Columns and beams that are not framed, along their own axes.
    for c in model.columns() {
        if model.type_framing(c.member_type.0).is_some() {
            continue;
        }
        let Some(t) = model.member_type(c.member_type) else {
            continue;
        };
        let base = model.level(c.level).map_or(0.0, |l| l.elevation) + c.base_offset;
        let p = [c.position.x, c.position.y, base];
        lines.push(Line {
            a: p,
            b: [p[0], p[1], base + c.height],
            section: BarSection::Member {
                name: t.name.clone(),
                profile: t.profile,
            },
            material: model
                .material(t.material)
                .map_or(String::new(), |m| m.name.clone()),
            role: "Pilar".into(),
            owner: SolidOwner::Column(c.id),
            axis: [c.rotation.cos(), c.rotation.sin(), 0.0],
        });
    }
    for b in model.beams() {
        if model.type_framing(b.member_type.0).is_some() {
            continue;
        }
        let Some(t) = model.member_type(b.member_type) else {
            continue;
        };
        let top = model.level(b.level).map_or(0.0, |l| l.elevation) + b.top_offset;
        let z = top - t.profile.size().1 / 2.0;
        lines.push(Line {
            a: [b.start.x, b.start.y, z],
            b: [b.end.x, b.end.y, z],
            section: BarSection::Member {
                name: t.name.clone(),
                profile: t.profile,
            },
            material: model
                .material(t.material)
                .map_or(String::new(), |m| m.name.clone()),
            role: "Viga".into(),
            owner: SolidOwner::Beam(b.id),
            axis: [0.0, 0.0, 1.0],
        });
    }
    join(lines)
}

/// How far apart two members may be and still be joined: half of each
/// section, and what lies between them (a floor's boards and screed between
/// a wall's track and the joists under it).
fn reach(a: &BarSection, b: &BarSection) -> f64 {
    0.5 * (a.reach() + b.reach()) + REACH_MARGIN
}

/// See `reach`.
const REACH_MARGIN: f64 = 0.10;

/// Joins the lines into bars and nodes: an end onto the axis it rests on;
/// two members of different elements that cross, at their crossing; a node
/// of one element onto a bar of another beside it (a wall's corner stud
/// against the next wall's, a floor's rim against the wall it stands in).
/// Joined points that are apart (the axes are offset) meet on the one that
/// carries: the analytical model has its bars on the axes, joined, as an
/// engineer would draw it.
fn join(mut lines: Vec<Line>) -> Network {
    const CELL: f64 = 0.5;
    let cell = |p: P3| {
        [
            (p[0] / CELL).floor() as i64,
            (p[1] / CELL).floor() as i64,
            (p[2] / CELL).floor() as i64,
        ]
    };
    let grid_of = |lines: &[Line]| {
        let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            let (lo, hi) = (cell(min3(l.a, l.b)), cell(max3(l.a, l.b)));
            for x in lo[0] - 1..=hi[0] + 1 {
                for y in lo[1] - 1..=hi[1] + 1 {
                    for z in lo[2] - 1..=hi[2] + 1 {
                        grid.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        grid
    };
    let grid = grid_of(&lines);
    // 1. Each end onto the nearest axis within reach; where it lands, a split.
    let mut splits: Vec<Vec<P3>> = vec![Vec::new(); lines.len()];
    let mut moved: Vec<(usize, bool, P3)> = Vec::new();
    for i in 0..lines.len() {
        for at_b in [false, true] {
            let e = if at_b { lines[i].b } else { lines[i].a };
            let dir = unit(sub(lines[i].b, lines[i].a));
            let mut best: Option<(f64, usize, P3)> = None;
            for &j in grid.get(&cell(e)).into_iter().flatten() {
                if j == i {
                    continue;
                }
                let (q, t) = closest(lines[j].a, lines[j].b, e);
                let d = len(sub(q, e));
                let r = if lines[i].owner == lines[j].owner {
                    0.5 * (lines[i].section.reach() + lines[j].section.reach()) + 0.03
                } else {
                    reach(&lines[i].section, &lines[j].section)
                };
                if d > r {
                    continue;
                }
                // Not onto a line it runs along (two tracks end to end are
                // joined at their ends).
                let other = unit(sub(lines[j].b, lines[j].a));
                let parallel = dot(dir, other).abs() > 0.999;
                if parallel && t > 1e-6 && t < 1.0 - 1e-6 {
                    continue;
                }
                if best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, j, q));
                }
            }
            if let Some((_, j, q)) = best {
                splits[j].push(q);
                moved.push((i, at_b, q));
            }
        }
    }
    for (i, at_b, q) in moved {
        if at_b {
            lines[i].b = q;
        } else {
            lines[i].a = q;
        }
    }
    // 2. Members of different elements that cross: split both, and join.
    let mut pairs: Vec<(P3, P3)> = Vec::new();
    let grid = grid_of(&lines);
    let mut seen_pairs = std::collections::HashSet::new();
    let mut cells: Vec<_> = grid.iter().collect();
    cells.sort_by_key(|(k, _)| **k);
    for (_, cellist) in cells {
        for (k, &i) in cellist.iter().enumerate() {
            for &j in &cellist[k + 1..] {
                if lines[i].owner == lines[j].owner || !seen_pairs.insert((i.min(j), i.max(j))) {
                    continue;
                }
                let Some((pi, ti, pj, tj)) =
                    segments_closest(lines[i].a, lines[i].b, lines[j].a, lines[j].b)
                else {
                    continue;
                };
                let inside = |t: f64| t > 1e-3 && t < 1.0 - 1e-3;
                if !inside(ti) || !inside(tj) {
                    continue;
                }
                if len(sub(pi, pj)) > reach(&lines[i].section, &lines[j].section) {
                    continue;
                }
                splits[i].push(pi);
                splits[j].push(pj);
                // The one that carries more (the bigger section) keeps its place.
                if lines[i].section.reach() >= lines[j].section.reach() {
                    pairs.push((pj, pi));
                } else {
                    pairs.push((pi, pj));
                }
            }
        }
    }
    // 3. Bars and nodes (merged within a millimetre).
    let mut net = Network::default();
    let mut index: HashMap<[i64; 3], usize> = HashMap::new();
    let key = |p: P3| {
        [
            (p[0] * 1000.0).round() as i64,
            (p[1] * 1000.0).round() as i64,
            (p[2] * 1000.0).round() as i64,
        ]
    };
    let mut node = |net: &mut Network, p: P3| -> usize {
        *index.entry(key(p)).or_insert_with(|| {
            net.nodes.push(Node {
                at: p,
                support: false,
            });
            net.nodes.len() - 1
        })
    };
    for (l, cuts) in lines.iter().zip(&splits) {
        cut_into_bars(&mut net, &mut node, l, cuts);
    }
    let mut joins: Vec<(usize, usize)> = pairs
        .iter()
        .map(|(from, to)| (node(&mut net, *from), node(&mut net, *to)))
        .collect();
    // 4. A node of one element onto a bar of another beside it.
    let owners_at: Vec<Vec<SolidOwner>> = {
        let mut v: Vec<Vec<SolidOwner>> = vec![Vec::new(); net.nodes.len()];
        for b in &net.bars {
            for n in [b.a, b.b] {
                if !v[n].contains(&b.owner) {
                    v[n].push(b.owner);
                }
            }
        }
        v
    };
    let bar_grid = {
        let mut g: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, b) in net.bars.iter().enumerate() {
            let (pa, pb) = (net.nodes[b.a].at, net.nodes[b.b].at);
            let (lo, hi) = (cell(min3(pa, pb)), cell(max3(pa, pb)));
            for x in lo[0] - 1..=hi[0] + 1 {
                for y in lo[1] - 1..=hi[1] + 1 {
                    for z in lo[2] - 1..=hi[2] + 1 {
                        g.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        g
    };
    let mut bar_cuts: Vec<Vec<(f64, usize)>> = vec![Vec::new(); net.bars.len()];
    for (n, own) in owners_at.iter().enumerate() {
        let p = net.nodes[n].at;
        if own.is_empty() {
            continue;
        }
        let mine = net
            .bars
            .iter()
            .position(|b| b.a == n || b.b == n)
            .map(|i| net.bars[i].section.clone());
        let Some(mine) = mine else { continue };
        let mut best: Option<(f64, usize, f64)> = None;
        for &bi in bar_grid.get(&cell(p)).into_iter().flatten() {
            let b = &net.bars[bi];
            if own.contains(&b.owner) || b.a == n || b.b == n {
                continue;
            }
            let (q, t) = closest(net.nodes[b.a].at, net.nodes[b.b].at, p);
            let d = len(sub(q, p));
            if d > reach(&mine, &b.section) {
                continue;
            }
            if best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, bi, t));
            }
        }
        if let Some((_, bi, t)) = best {
            bar_cuts[bi].push((t, n));
        }
    }
    // Split each bar where nodes land on it, at an end if within 3 cm.
    let old_bars = std::mem::take(&mut net.bars);
    for (bi, b) in old_bars.into_iter().enumerate() {
        let (pa, pb) = (net.nodes[b.a].at, net.nodes[b.b].at);
        let length = len(sub(pb, pa));
        let mut stops: Vec<(f64, usize)> = vec![(0.0, b.a), (1.0, b.b)];
        for &(t, n) in &bar_cuts[bi] {
            let target = if t * length < 0.03 {
                b.a
            } else if (1.0 - t) * length < 0.03 {
                b.b
            } else {
                let q = add(pa, mul(sub(pb, pa), t));
                let id = node(&mut net, q);
                stops.push((t, id));
                id
            };
            joins.push((n, target));
        }
        stops.sort_by(|x, y| x.0.total_cmp(&y.0));
        stops.dedup_by(|x, y| x.1 == y.1);
        for w in stops.windows(2) {
            net.bars.push(Bar {
                a: w[0].1,
                b: w[1].1,
                ..b.clone()
            });
        }
    }
    // 5. Joined nodes become one, where the carrying one is; then bars
    // shorter than 2 cm (two axes a few millimetres apart) close up.
    let mut out = merged(net, joins);
    // Supports: the nodes at the foot of the structure.
    if let Some(low) = out.nodes.iter().map(|n| n.at[2]).min_by(f64::total_cmp) {
        for n in &mut out.nodes {
            n.support = n.at[2] < low + 0.05;
        }
    }
    loop {
        let short: Vec<(usize, usize)> = out
            .bars
            .iter()
            .filter(|b| len(sub(out.nodes[b.a].at, out.nodes[b.b].at)) < SHORTEST)
            .map(|b| {
                // Onto a support, if one is.
                if out.nodes[b.a].support {
                    (b.b, b.a)
                } else {
                    (b.a, b.b)
                }
            })
            .collect();
        if short.is_empty() {
            break;
        }
        out = merged(out, short);
    }
    drop_loose(out)
}

/// Without the pieces that do not reach a support.
fn drop_loose(net: Network) -> Network {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); net.nodes.len()];
    for b in &net.bars {
        adj[b.a].push(b.b);
        adj[b.b].push(b.a);
    }
    let mut held = vec![false; net.nodes.len()];
    let mut stack: Vec<usize> = (0..net.nodes.len())
        .filter(|&i| net.nodes[i].support)
        .collect();
    while let Some(n) = stack.pop() {
        if std::mem::replace(&mut held[n], true) {
            continue;
        }
        stack.extend(adj[n].iter().copied().filter(|&m| !held[m]));
    }
    let total = net.bars.len();
    let mut out = net;
    out.bars.retain(|b| held[b.a]);
    out.loose = total - out.bars.len();
    // Renumber the nodes still used.
    let mut used = vec![false; out.nodes.len()];
    for b in &out.bars {
        used[b.a] = true;
        used[b.b] = true;
    }
    let mut map = vec![usize::MAX; out.nodes.len()];
    let mut nodes = Vec::new();
    for (i, n) in out.nodes.drain(..).enumerate() {
        if used[i] {
            map[i] = nodes.len();
            nodes.push(n);
        }
    }
    out.nodes = nodes;
    for b in &mut out.bars {
        b.a = map[b.a];
        b.b = map[b.b];
    }
    out
}

/// The shortest bar kept: two nodes nearer than this become one.
const SHORTEST: f64 = 0.02;

/// The network with each pair (from, to) joined into one node, where `to`
/// is; the bars that come to nothing, or twice, go.
fn merged(net: Network, joins: Vec<(usize, usize)>) -> Network {
    let mut parent: Vec<usize> = (0..net.nodes.len()).collect();
    fn root(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for (from, to) in joins {
        let (a, b) = (root(&mut parent, from), root(&mut parent, to));
        if a != b {
            parent[a] = b;
        }
    }
    let mut renumber = vec![usize::MAX; net.nodes.len()];
    let mut nodes: Vec<Node> = Vec::new();
    for i in 0..net.nodes.len() {
        let r = root(&mut parent, i);
        if renumber[r] == usize::MAX {
            renumber[r] = nodes.len();
            nodes.push(net.nodes[r].clone());
        }
        renumber[i] = renumber[r];
        if net.nodes[i].support {
            nodes[renumber[r]].support = true;
        }
    }
    let mut seen = std::collections::HashSet::new();
    let bars: Vec<Bar> = net
        .bars
        .into_iter()
        .filter_map(|mut b| {
            b.a = renumber[b.a];
            b.b = renumber[b.b];
            let k = (b.a.min(b.b), b.a.max(b.b), b.owner, b.role.clone());
            (b.a != b.b && seen.insert(k)).then_some(b)
        })
        .collect();
    // Only the nodes the bars use.
    let mut used = vec![false; nodes.len()];
    for b in &bars {
        used[b.a] = true;
        used[b.b] = true;
    }
    let mut keep = vec![usize::MAX; nodes.len()];
    let mut out = Network::default();
    for (i, n) in nodes.into_iter().enumerate() {
        if used[i] {
            keep[i] = out.nodes.len();
            out.nodes.push(n);
        }
    }
    out.bars = bars
        .into_iter()
        .map(|mut b| {
            b.a = keep[b.a];
            b.b = keep[b.b];
            b
        })
        .collect();
    out
}

/// A line cut where other members meet it, as bars.
fn cut_into_bars(
    net: &mut Network,
    node: &mut impl FnMut(&mut Network, P3) -> usize,
    l: &Line,
    cuts: &[P3],
) {
    let d = sub(l.b, l.a);
    let length = len(d);
    if length < 1e-3 {
        return;
    }
    let mut ts: Vec<f64> = cuts
        .iter()
        .map(|p| dot(sub(*p, l.a), d) / (length * length))
        .chain([0.0, 1.0])
        .map(|t| t.clamp(0.0, 1.0))
        .collect();
    ts.sort_by(f64::total_cmp);
    ts.dedup_by(|x, y| (*x - *y).abs() * length < 1e-3);
    for w in ts.windows(2) {
        let (pa, pb) = (add(l.a, mul(d, w[0])), add(l.a, mul(d, w[1])));
        let (a, b) = (node(net, pa), node(net, pb));
        if a == b {
            continue;
        }
        net.bars.push(Bar {
            a,
            b,
            section: l.section.clone(),
            material: l.material.clone(),
            role: l.role.clone(),
            owner: l.owner,
            axis: l.axis,
        });
    }
}

/// The closest points of two segments and where they are along each, if
/// the segments are not parallel.
fn segments_closest(a0: P3, a1: P3, b0: P3, b1: P3) -> Option<(P3, f64, P3, f64)> {
    let (u, v, w) = (sub(a1, a0), sub(b1, b0), sub(a0, b0));
    let (a, b, c, d, e) = (dot(u, u), dot(u, v), dot(v, v), dot(u, w), dot(v, w));
    let den = a * c - b * b;
    if den < 1e-9 * a * c || a < 1e-12 || c < 1e-12 {
        return None;
    }
    let s = ((b * e - c * d) / den).clamp(0.0, 1.0);
    let t = ((a * e - b * d) / den).clamp(0.0, 1.0);
    Some((add(a0, mul(u, s)), s, add(b0, mul(v, t)), t))
}

fn closest(a: P3, b: P3, p: P3) -> (P3, f64) {
    let d = sub(b, a);
    let l2 = dot(d, d);
    let t = if l2 < 1e-12 {
        0.0
    } else {
        (dot(sub(p, a), d) / l2).clamp(0.0, 1.0)
    };
    (add(a, mul(d, t)), t)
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
fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: P3) -> P3 {
    let l = len(a);
    if l < 1e-12 {
        a
    } else {
        mul(a, 1.0 / l)
    }
}
fn min3(a: P3, b: P3) -> P3 {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]
}
fn max3(a: P3, b: P3) -> P3 {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{
        Framing, LayerFunction, NewWall, Point2, ReferenceLine, WallFunction, WallTop,
    };

    /// A framed wall on the ground: one connected frame (every bar reaches
    /// every other through the nodes), its studs standing on the bottom
    /// track's axis, and supports along its foot only.
    #[test]
    fn a_framed_wall_is_one_frame_on_its_supports() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let mat = m.add_material(
            "Lana",
            "insulation",
            [200, 200, 100],
            archisim_core::CutPattern::Solid,
        );
        let wt = m
            .add_wall_type(
                "Muro",
                WallFunction::Exterior,
                vec![archisim_core::Layer {
                    material: mat,
                    thickness: 0.09,
                    function: LayerFunction::Structure,
                }],
            )
            .unwrap();
        m.set_type_framing(wt.0, Some(Framing::for_depth(FrameMaterial::Steel, 0.09)))
            .unwrap();
        m.add_wall(NewWall {
            wall_type: wt,
            level: l,
            start: Point2::new(0.0, 0.0),
            end: Point2::new(3.0, 0.0),
            reference: ReferenceLine::Center,
            height: 2.7,
            base_offset: 0.0,
            bulge: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap();
        let net = frame_network(&m);
        assert!(net.bars.len() > 10, "{}", net.bars.len());
        // One piece.
        let mut seen = vec![false; net.nodes.len()];
        let mut stack = vec![net.bars[0].a];
        while let Some(n) = stack.pop() {
            if std::mem::replace(&mut seen[n], true) {
                continue;
            }
            for b in &net.bars {
                if b.a == n {
                    stack.push(b.b);
                }
                if b.b == n {
                    stack.push(b.a);
                }
            }
        }
        assert!(seen.iter().all(|s| *s), "the frame falls apart");
        // Supports on the foot, nowhere else.
        assert!(net.supports() >= 4);
        for n in net.nodes.iter().filter(|n| n.support) {
            assert!(n.at[2] < 0.06, "{n:?}");
        }
        // No bar of nothing.
        for b in &net.bars {
            assert!(len(sub(net.nodes[b.a].at, net.nodes[b.b].at)) > 1e-3);
        }
    }
}
