//! The shop drawings of the light frames (phase 6 of the steel frame,
//! `docs/ENTRAMADOS.md`): one A3 sheet per wall panel (its elevation from
//! outside with every piece numbered, the plan of its tracks and studs,
//! dimensions, the table of its pieces with their operations and a 3D
//! picture), one assembly sheet per level (where each panel goes and in
//! what order) and the purchase list with the prices of the budget.

use std::fmt::Write as _;

use archisim_core::{FrameMaterial, Model, Point2};
use archisim_geom::box_services::stud_holes;
use archisim_geom::factory::{panel_pieces, MachineFormat};
use archisim_geom::framing::{all_members, cut_list, panel_elevation, wall_panels, Panel, Role};

use crate::factory::{dim_x, dim_y, mm};
use crate::framing::fill;
use crate::structure_sheets::{
    centred, line, n, page, rect, table, text, BLOCK_H, BLOCK_W, GREY, H, INK, MARGIN, W,
};

/// The scales a panel may be drawn at, the largest that fits first:
/// paper mm per metre and the denominator.
const PANEL_SCALES: [(f64, f64); 4] = [(50.0, 20.0), (40.0, 25.0), (20.0, 50.0), (10.0, 100.0)];
/// The scales of the assembly plans.
const PLAN_SCALES: [f64; 7] = [50.0, 75.0, 100.0, 150.0, 200.0, 250.0, 500.0];
/// The left part of a panel sheet (elevation and plan) ends here; the
/// right one holds the table and the 3D picture.
const SPLIT: f64 = 268.0;

fn dec(v: f64, places: usize) -> String {
    format!("{v:.places$}").replace('.', ",")
}

fn frame(s: &mut String, model: &Model, code: &str, title: &str, note: &str) {
    rect(
        s,
        MARGIN,
        MARGIN,
        W - 2.0 * MARGIN,
        H - 2.0 * MARGIN,
        0.5,
        INK,
    );
    let (x, y) = (W - MARGIN - BLOCK_W, H - MARGIN - BLOCK_H);
    rect(s, x, y, BLOCK_W, BLOCK_H, 0.35, INK);
    line(
        s,
        (x + BLOCK_W - 30.0, y),
        (x + BLOCK_W - 30.0, y + BLOCK_H),
        0.25,
        INK,
    );
    text(s, &model.project_name, x + 4.0, y + 7.0, 3.5, INK);
    text(s, title, x + 4.0, y + 15.0, 3.0, INK);
    text(s, note, x + 4.0, y + 22.5, 2.5, GREY);
    centred(s, code, x + BLOCK_W - 15.0, y + 17.0, 5.0, INK);
}

/// The level and the name of a panel's wall.
fn place_of(model: &Model, p: &Panel) -> (String, f64) {
    let w = model.wall(p.wall);
    let level = w.and_then(|w| model.level(w.level));
    (
        level.map_or(String::new(), |l| l.name.clone()),
        level.map_or(0.0, |l| l.elevation),
    )
}

/// The format a panel's pieces are listed with: the operations of steel
/// panels, by the open format's names.
fn is_steel(model: &Model, p: &Panel) -> bool {
    model
        .wall(p.wall)
        .and_then(|w| model.type_framing(w.wall_type.0))
        .is_some_and(|f| f.material == FrameMaterial::Steel)
}

/// One A3 sheet per wall panel, `(code, svg)`, in the order of
/// [`wall_panels`].
pub fn panel_sheets(model: &Model) -> Vec<(String, String)> {
    let holes = stud_holes(model);
    let format = MachineFormat::open();
    wall_panels(model)
        .iter()
        .map(|p| {
            let pieces = panel_pieces(model, p, "", &holes, &format);
            let steel = is_steel(model, p);
            let code = format!("T-{}", p.mark);
            let (level, _) = place_of(model, p);
            // The scale: the largest that fits the left part.
            let room_w = SPLIT - MARGIN - 30.0;
            let room_h = 150.0;
            let (k, denom) = PANEL_SCALES
                .iter()
                .copied()
                .find(|(k, _)| p.length() * k <= room_w && p.height() * k <= room_h)
                .unwrap_or(*PANEL_SCALES.last().unwrap());
            let mut s = String::new();
            frame(
                &mut s,
                model,
                &code,
                &format!("Panel {} · {}", p.mark, level),
                &format!(
                    "Taller de entramados · E 1:{denom:.0} · {} kg",
                    dec(p.weight(model), 0)
                ),
            );
            // The elevation, from outside, every piece numbered.
            let (x, y) = (MARGIN + 18.0, MARGIN + 22.0);
            let (pw, ph) = (p.length() * k, p.height() * k);
            let y0 = y + ph;
            text(&mut s, "ALZADO DESDE EL EXTERIOR", x, MARGIN + 8.0, 3.0, INK);
            let items = panel_elevation(p);
            let mut studs: Vec<f64> = Vec::new();
            let mut tags: Vec<(f64, f64, usize)> = Vec::new();
            for (i, (role, a, c, w)) in items.iter().enumerate() {
                let to = |q: &[f64; 2]| (x + q[0] * k, y0 - q[1] * k);
                let (pa, pc) = (to(a), to(c));
                let (dx, dy) = (pc.0 - pa.0, pc.1 - pa.1);
                let l = (dx * dx + dy * dy).sqrt();
                let half = (w * k / 2.0).max(0.15);
                let (nx, ny) = if l < 1e-9 { (half, 0.0) } else { (-dy / l * half, dx / l * half) };
                let _ = writeln!(
                    s,
                    r#"<path d="M{},{} L{},{} L{},{} L{},{} Z" fill="{}" stroke="{INK}" stroke-width="0.15"/>"#,
                    n(pa.0 + nx), n(pa.1 + ny), n(pc.0 + nx), n(pc.1 + ny),
                    n(pc.0 - nx), n(pc.1 - ny), n(pa.0 - nx), n(pa.1 - ny),
                    fill(*role)
                );
                if dy.abs() > dx.abs() && !matches!(role, Role::Strap | Role::Brace | Role::Gusset) {
                    studs.push((pa.0 + pc.0) / 2.0);
                }
                // The number at a third of the piece, so those that cross
                // do not share it.
                let t = 0.35 + 0.3 * ((i % 3) as f64) / 2.0;
                tags.push((pa.0 + dx * t, pa.1 + dy * t, i + 1));
            }
            for (tx, ty, i) in tags {
                let _ = writeln!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="1.7" fill="white" stroke="{INK}" stroke-width="0.12"/>"#,
                    n(tx),
                    n(ty)
                );
                centred(&mut s, &i.to_string(), tx, ty + 0.65, 1.6, INK);
            }
            dim_x(&mut s, x, x + pw, y - 6.0, &mm(p.length()));
            dim_y(&mut s, x - 6.0, y, y0, &mm(p.height()));
            studs.sort_by(|a, b| a.total_cmp(b));
            studs.dedup_by(|a, b| (*a - *b).abs() < 0.2);
            let mut last = x;
            for sx in &studs {
                if sx - last > 0.5 {
                    dim_x(&mut s, last, *sx, y0 + 5.0, &mm((sx - last) / k));
                    last = *sx;
                }
            }
            if x + pw - last > 0.5 {
                dim_x(&mut s, last, x + pw, y0 + 5.0, &mm((x + pw - last) / k));
            }
            // The plan: the tracks seen from above with the studs cut.
            let depth = p
                .members
                .iter()
                .filter(|m| !m.section.is_flat())
                .map(|m| m.section.depth)
                .fold(0.0, f64::max)
                .max(0.05);
            let py = y0 + 16.0;
            text(&mut s, "PLANTA", x, py - 2.0, 3.0, INK);
            let dh = depth * k;
            rect(&mut s, x, py, pw, dh, 0.25, INK);
            let flange = p
                .members
                .iter()
                .find(|m| m.role == Role::Stud)
                .map_or(0.04, |m| m.section.width);
            for sx in &studs {
                let fw = (flange * k).max(0.6);
                let _ = writeln!(
                    s,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{INK}" stroke-width="0.12"/>"#,
                    n(sx - fw / 2.0),
                    n(py),
                    n(fw),
                    n(dh),
                    fill(Role::Stud)
                );
            }
            text(&mut s, "Exterior", x + pw + 2.0, py + 1.5, 2.0, GREY);
            dim_y(&mut s, x - 6.0, py, py + dh, &mm(depth));
            // The pieces.
            let tx = SPLIT;
            text(&mut s, "PIEZAS", tx, MARGIN + 8.0, 3.0, INK);
            let rows: Vec<Vec<String>> = pieces
                .iter()
                .enumerate()
                .map(|(i, q)| {
                    let ops = if steel {
                        let mut kinds: Vec<(String, usize)> = Vec::new();
                        for (_, op) in &q.operations {
                            let c = format.code(*op);
                            let c = c.split(' ').next().unwrap_or("").to_string();
                            match kinds.iter_mut().find(|k| k.0 == c) {
                                Some(k) => k.1 += 1,
                                None => kinds.push((c, 1)),
                            }
                        }
                        kinds
                            .iter()
                            .map(|(c, k)| {
                                let c = c.to_lowercase();
                                if *k > 1 && !c.ends_with('s') {
                                    format!("{k} {c}s")
                                } else {
                                    format!("{k} {c}")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    } else {
                        String::new()
                    };
                    vec![
                        (i + 1).to_string(),
                        q.name.clone(),
                        q.section.clone(),
                        mm(q.length),
                        ops,
                    ]
                })
                .collect();
            let avail = 150.0;
            let rh = (avail / (rows.len() + 1) as f64).clamp(2.6, 5.0);
            let widths = [7.0, 40.0, 30.0, 12.0, 48.0];
            table(
                &mut s,
                tx,
                MARGIN + 11.0,
                &widths,
                &["Nº", "Pieza", "Perfil", "Largo", if steel { "Operaciones" } else { "" }],
                &rows,
                rh,
            );
            // The 3D picture.
            let iy = MARGIN + 11.0 + rh * (rows.len() + 1) as f64 + 8.0;
            let bottom = H - MARGIN - BLOCK_H - 4.0;
            if bottom - iy > 30.0 {
                text(&mut s, "VISTA 3D", tx, iy, 3.0, INK);
                picture(&mut s, p, tx, iy + 3.0, W - MARGIN - 4.0 - tx, bottom - iy - 3.0);
            }
            (code, page(&s))
        })
        .collect()
}

type P3 = [f64; 3];

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: P3) -> P3 {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The panel's pieces as boxes in its own axes (along from the left seen
/// from outside, across from the exterior face, up from its bottom), seen
/// from outside, left and above, drawn far to near into the rectangle.
fn picture(s: &mut String, p: &Panel, x: f64, y: f64, w: f64, h: f64) {
    let view = unit([-0.55, -1.0, 0.7]);
    let right = unit(cross([0.0, 0.0, 1.0], view));
    let up = cross(view, right);
    // Each piece: eight corners and its colour.
    let mut boxes: Vec<([P3; 8], Role)> = Vec::new();
    for ((role, a, c, width), m) in panel_elevation(p).into_iter().zip(&p.members) {
        let (dx, dz) = (c[0] - a[0], c[1] - a[1]);
        let l = (dx * dx + dz * dz).sqrt();
        if l < 1e-6 {
            continue;
        }
        let half = width / 2.0;
        let (nx, nz) = (-dz / l * half, dx / l * half);
        let (v0, v1) = if m.section.is_flat() {
            (-0.004, 0.0)
        } else {
            (0.0, m.section.depth)
        };
        let corner = |q: [f64; 2], s: f64, v: f64| [q[0] + s * nx, v, q[1] + s * nz];
        boxes.push((
            [
                corner(a, -1.0, v0),
                corner(c, -1.0, v0),
                corner(c, 1.0, v0),
                corner(a, 1.0, v0),
                corner(a, -1.0, v1),
                corner(c, -1.0, v1),
                corner(c, 1.0, v1),
                corner(a, 1.0, v1),
            ],
            role,
        ));
    }
    if boxes.is_empty() {
        return;
    }
    let flat = |q: P3| (dot(q, right), dot(q, up));
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (b, _) in &boxes {
        for q in b {
            let (u, v) = flat(*q);
            x0 = x0.min(u);
            x1 = x1.max(u);
            y0 = y0.min(v);
            y1 = y1.max(v);
        }
    }
    let k = (w / (x1 - x0)).min(h / (y1 - y0));
    let (ox, oy) = (x + (w - (x1 - x0) * k) / 2.0, y + (h - (y1 - y0) * k) / 2.0);
    let to = |q: P3| {
        let (u, v) = flat(q);
        (ox + (u - x0) * k, oy + (y1 - v) * k)
    };
    // Far first: the nearer the centre to the eye, the later.
    boxes.sort_by(|a, b| {
        let c = |q: &[P3; 8]| q.iter().map(|p| dot(*p, view)).sum::<f64>();
        c(&a.0).total_cmp(&c(&b.0))
    });
    const FACES: [[usize; 4]; 6] = [
        [0, 1, 2, 3],
        [4, 7, 6, 5],
        [0, 4, 5, 1],
        [1, 5, 6, 2],
        [2, 6, 7, 3],
        [3, 7, 4, 0],
    ];
    let light = unit([-0.3, -0.6, 1.0]);
    for (b, role) in &boxes {
        let centre = b.iter().fold([0.0; 3], |a, q| {
            [a[0] + q[0] / 8.0, a[1] + q[1] / 8.0, a[2] + q[2] / 8.0]
        });
        for f in FACES {
            let q: Vec<P3> = f.iter().map(|i| b[*i]).collect();
            let mut nrm = cross(
                [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]],
                [q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]],
            );
            let len = dot(nrm, nrm).sqrt();
            if len < 1e-12 {
                continue;
            }
            nrm = [nrm[0] / len, nrm[1] / len, nrm[2] / len];
            // Pointing out of the box.
            let mid = [
                (q[0][0] + q[2][0]) / 2.0 - centre[0],
                (q[0][1] + q[2][1]) / 2.0 - centre[1],
                (q[0][2] + q[2][2]) / 2.0 - centre[2],
            ];
            if dot(nrm, mid) < 0.0 {
                nrm = [-nrm[0], -nrm[1], -nrm[2]];
            }
            if dot(nrm, view) <= 0.0 {
                continue;
            }
            let shade = 0.35 * (1.0 - dot(nrm, light).max(0.0));
            let pts: Vec<String> = q
                .iter()
                .map(|p| {
                    let (u, v) = to(*p);
                    format!("{},{}", n(u), n(v))
                })
                .collect();
            let _ = writeln!(
                s,
                r#"<polygon points="{}" fill="{}" stroke="{INK}" stroke-width="0.06"/><polygon points="{}" fill="black" fill-opacity="{}"/>"#,
                pts.join(" "),
                fill(*role),
                pts.join(" "),
                n(shade)
            );
        }
    }
}

/// The panels of a level in the order they go up: from the one nearest
/// the bottom left corner, the nearest free one each time.
fn assembly_order(panels: &[(Panel, Point2, Point2)]) -> Vec<usize> {
    let mut left: Vec<usize> = (0..panels.len()).collect();
    let mut out = Vec::new();
    let Some(first) = left.iter().copied().min_by(|a, b| {
        let key = |i: usize| {
            let (_, s, e) = &panels[i];
            (s.x.min(e.x) + s.y.min(e.y), s.x.min(e.x))
        };
        key(*a)
            .partial_cmp(&key(*b))
            .unwrap_or(std::cmp::Ordering::Equal)
    }) else {
        return out;
    };
    let mut at = panels[first].2;
    left.retain(|i| *i != first);
    out.push(first);
    while !left.is_empty() {
        let (pos, best) = left
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let (_, s, e) = &panels[*i];
                (k, s.distance(at).min(e.distance(at)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let i = left.remove(pos);
        let _ = best;
        let (_, s, e) = &panels[i];
        at = if s.distance(at) < e.distance(at) {
            *e
        } else {
            *s
        };
        out.push(i);
    }
    out
}

/// One A3 sheet per level with framed walls: every wall of the level, the
/// panels on theirs with their marks and the order they go up in.
pub fn assembly_sheets(model: &Model) -> Vec<(String, String)> {
    let panels = wall_panels(model);
    let mut out = Vec::new();
    let mut levels = model.levels();
    levels.sort_by(|a, b| a.elevation.total_cmp(&b.elevation));
    for (li, level) in levels.iter().enumerate() {
        // Each panel's ends in plan: its bottom track's, else its pieces'.
        let mine: Vec<(Panel, Point2, Point2)> = panels
            .iter()
            .filter(|p| model.wall(p.wall).is_some_and(|w| w.level == level.id))
            .filter_map(|p| {
                let w = model.wall(p.wall)?;
                let d = w.end - w.start;
                let len = d.length();
                if len < 1e-9 {
                    return None;
                }
                let t = d * (1.0 / len);
                let a = w.start + t * p.from.max(0.0);
                let b = w.start + t * p.to.min(len);
                Some((p.clone(), a, b))
            })
            .collect();
        if mine.is_empty() {
            continue;
        }
        let walls: Vec<_> = model.walls().filter(|w| w.level == level.id).collect();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for w in &walls {
            for q in [w.start, w.end] {
                x0 = x0.min(q.x);
                x1 = x1.max(q.x);
                y0 = y0.min(q.y);
                y1 = y1.max(q.y);
            }
        }
        let (room_w, room_h) = (W - 2.0 * MARGIN - 40.0, H - 2.0 * MARGIN - BLOCK_H - 60.0);
        let denom = PLAN_SCALES
            .iter()
            .copied()
            .find(|d| (x1 - x0) * 1000.0 / d <= room_w && (y1 - y0) * 1000.0 / d <= room_h)
            .unwrap_or(1000.0);
        let k = 1000.0 / denom;
        let (ox, oy) = (
            MARGIN + 20.0 + (room_w - (x1 - x0) * k) / 2.0,
            MARGIN + 20.0 + (room_h - (y1 - y0) * k) / 2.0,
        );
        let to = |q: Point2| (ox + (q.x - x0) * k, oy + (y1 - q.y) * k);
        let code = format!("TM-{:02}", li + 1);
        let mut s = String::new();
        frame(
            &mut s,
            model,
            &code,
            &format!("Montaje de paneles · {}", level.name),
            &format!(
                "Taller de entramados · E 1:{denom:.0} · {} paneles",
                mine.len()
            ),
        );
        text(
            &mut s,
            &format!(
                "MONTAJE · {} (cota {} m)",
                level.name,
                dec(level.elevation, 2)
            ),
            MARGIN + 6.0,
            MARGIN + 8.0,
            3.5,
            INK,
        );
        for w in &walls {
            let thick = model.wall_type(w.wall_type).map_or(0.2, |t| t.thickness());
            let _ = writeln!(
                s,
                r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#d9d9d9" stroke-width="{}" stroke-linecap="square"/>"##,
                n(to(w.start).0),
                n(to(w.start).1),
                n(to(w.end).0),
                n(to(w.end).1),
                n((thick * k).max(0.4))
            );
        }
        let order = assembly_order(&mine);
        let mut legend: Vec<String> = Vec::new();
        for (step, i) in order.iter().enumerate() {
            let (p, a, b) = &mine[*i];
            let (pa, pb) = (to(*a), to(*b));
            let colour = if step % 2 == 0 { "#c8553d" } else { "#4f6d8a" };
            line(&mut s, pa, pb, (0.12 * k).clamp(0.8, 3.0), colour);
            for q in [pa, pb] {
                line(&mut s, (q.0 - 0.0, q.1), (q.0, q.1), 0.1, INK);
            }
            // The mark on the outside, the order in a circle.
            let w = model.wall(p.wall).unwrap();
            let d = w.end - w.start;
            let nrm = d.perp_left() * (1.0 / d.length());
            let mid = (*a + *b) * 0.5;
            let off = 0.25 + 3.5 / k;
            let (lx, ly) = to(mid + nrm * off);
            let (cx, cy) = to(mid - nrm * off);
            centred(&mut s, &p.mark, lx, ly + 1.0, 2.2, INK);
            let _ = writeln!(
                s,
                r#"<circle cx="{}" cy="{}" r="2.4" fill="white" stroke="{colour}" stroke-width="0.3"/>"#,
                n(cx),
                n(cy)
            );
            centred(&mut s, &(step + 1).to_string(), cx, cy + 0.8, 2.2, INK);
            legend.push(format!(
                "{}. {} ({} kg)",
                step + 1,
                p.mark,
                dec(p.weight(model), 0)
            ));
        }
        // The order, written.
        let ly0 = H - MARGIN - BLOCK_H - 30.0;
        text(&mut s, "ORDEN DE MONTAJE", MARGIN + 6.0, ly0, 3.0, INK);
        let per_col = 5;
        for (i, l) in legend.iter().enumerate() {
            let (c, r) = (i / per_col, i % per_col);
            text(
                &mut s,
                l,
                MARGIN + 6.0 + c as f64 * 42.0,
                ly0 + 5.0 + r as f64 * 4.5,
                2.3,
                INK,
            );
            if MARGIN + 6.0 + (c + 1) as f64 * 42.0 > W - MARGIN - BLOCK_W - 4.0 && r == per_col - 1
            {
                break;
            }
        }
        out.push((code, page(&s)));
    }
    out
}

/// A line of the purchase list of the frames.
#[derive(Debug, Clone, PartialEq)]
pub struct FramePurchase {
    /// «Perfiles», «Madera», «Tableros», «Fijaciones».
    pub group: &'static str,
    pub what: String,
    /// What is bought («barras de 6 m», «tableros de 2,40 × 1,20 m»…).
    pub buy: String,
    /// The unit of the price and its amount (kg, m³, m², ud).
    pub unit: &'static str,
    pub amount: f64,
    /// Euros per unit, from the price given to its measurement in the
    /// budget (`entramado:<perfil>`, `tablero:<nombre>`), if any.
    pub price: Option<f64>,
}

impl FramePurchase {
    pub fn cost(&self) -> Option<f64> {
        self.price.map(|p| p * self.amount)
    }
}

/// What to buy for the light frames of the new work, with the prices of
/// the budget where its measurement has one.
pub fn purchase_list(model: &Model) -> Vec<FramePurchase> {
    let members: Vec<_> = all_members(model)
        .into_iter()
        .filter(|m| model.phase(m.owner.id()) == archisim_core::Phase::New)
        .collect();
    if members.is_empty() {
        return Vec::new();
    }
    let list = cut_list(model, &members);
    let price = |key: String| model.price_of(&key).map(|c| c.price);
    let mut out = Vec::new();
    for t in &list.totals {
        // Straps and plates are steel whatever the frame.
        let strap = t.section.starts_with("Fleje") || t.section.starts_with("Chapa");
        let steel = t.material == FrameMaterial::Steel || strap;
        let kg = if t.kg > 0.0 || !strap {
            t.kg
        } else {
            strap_kg(&t.section, t.metres)
        };
        let bar = if steel {
            archisim_geom::framing::BAR_STEEL
        } else {
            archisim_geom::framing::BAR_TIMBER
        };
        out.push(FramePurchase {
            group: if strap {
                "Flejes y chapas"
            } else if steel {
                "Perfiles"
            } else {
                "Madera"
            },
            what: t.section.clone(),
            buy: format!(
                "{} {} de {} m ({} m)",
                t.bars,
                if t.bars == 1 { "barra" } else { "barras" },
                dec(bar, 1),
                dec(t.metres, 1)
            ),
            unit: if steel { "kg" } else { "m3" },
            amount: if steel { kg } else { t.m3 },
            price: price(format!("entramado:{}", t.section)),
        });
    }
    for b in &list.boards {
        out.push(FramePurchase {
            group: "Tableros",
            what: b.name.clone(),
            buy: format!(
                "{} tableros de {} × {} m",
                b.boards,
                dec(b.board.0, 2),
                dec(b.board.1, 2)
            ),
            unit: "m2",
            amount: b.area,
            price: price(format!("tablero:{}", b.name)),
        });
    }
    for (what, count) in [
        ("Tornillos autotaladrantes", list.screws),
        ("Clavos", list.nails),
        ("Anclajes de los muros", list.anchors),
    ] {
        if count > 0 {
            out.push(FramePurchase {
                group: "Fijaciones",
                what: what.into(),
                buy: format!("{count} (estimación)"),
                unit: "ud",
                amount: count as f64,
                price: None,
            });
        }
    }
    // Steel together, then timber, boards and fixings.
    let rank = |g: &str| {
        [
            "Perfiles",
            "Flejes y chapas",
            "Madera",
            "Tableros",
            "Fijaciones",
        ]
        .iter()
        .position(|x| *x == g)
        .unwrap_or(9)
    };
    out.sort_by_key(|p| rank(p.group));
    out
}

/// The weight of a strap or plate named «Fleje 60×1,5», kg.
fn strap_kg(name: &str, metres: f64) -> f64 {
    let dims: Vec<f64> = name
        .split(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.'))
        .filter(|t| !t.is_empty())
        .filter_map(|t| t.replace(',', ".").parse().ok())
        .collect();
    match dims.as_slice() {
        [w, t, ..] => metres * w / 1000.0 * t / 1000.0 * 7850.0,
        _ => 0.0,
    }
}

/// The purchase list as CSV (`;`, decimal commas), with its total.
pub fn purchase_csv(model: &Model) -> String {
    let mut s = String::from("Grupo;Concepto;Compra;Unidad;Cantidad;Precio (€);Importe (€)\n");
    let mut total = 0.0;
    for p in purchase_list(model) {
        total += p.cost().unwrap_or(0.0);
        let _ = writeln!(
            s,
            "{};{};{};{};{};{};{}",
            p.group,
            p.what,
            p.buy,
            p.unit,
            dec(p.amount, 3),
            p.price.map_or(String::new(), |v| dec(v, 2)),
            p.cost().map_or(String::new(), |v| dec(v, 2))
        );
    }
    let _ = writeln!(s, "Total;;;;;;{}", dec(total, 2));
    s
}

/// The purchase list on an A3 sheet, `None` if nothing is framed.
pub fn purchase_sheet(model: &Model) -> Option<(String, String)> {
    let list = purchase_list(model);
    if list.is_empty() {
        return None;
    }
    let code = "TC-01".to_string();
    let mut s = String::new();
    frame(
        &mut s,
        model,
        &code,
        "Lista de compra del entramado",
        "Taller de entramados",
    );
    text(
        &mut s,
        "LISTA DE COMPRA",
        MARGIN + 6.0,
        MARGIN + 8.0,
        3.5,
        INK,
    );
    let mut total = 0.0;
    let mut priced = 0;
    let rows: Vec<Vec<String>> = list
        .iter()
        .map(|p| {
            if let Some(c) = p.cost() {
                total += c;
                priced += 1;
            }
            vec![
                p.group.to_string(),
                p.what.clone(),
                p.buy.clone(),
                format!(
                    "{} {}",
                    dec(
                        p.amount,
                        match p.unit {
                            "m3" => 3,
                            "ud" => 0,
                            _ => 1,
                        }
                    ),
                    p.unit.replace("m2", "m²").replace("m3", "m³")
                ),
                p.price.map_or("—".into(), |v| format!("{} €", dec(v, 2))),
                p.cost().map_or("—".into(), |v| format!("{} €", dec(v, 2))),
            ]
        })
        .collect();
    let rh = (180.0 / (rows.len() + 1) as f64).clamp(3.0, 6.0);
    let h = table(
        &mut s,
        MARGIN + 6.0,
        MARGIN + 14.0,
        &[28.0, 70.0, 110.0, 40.0, 32.0, 36.0],
        &[
            "Grupo", "Concepto", "Compra", "Cantidad", "Precio", "Importe",
        ],
        &rows,
        rh,
    );
    let y = MARGIN + 14.0 + h + 8.0;
    text(
        &mut s,
        &format!(
            "Total con precio: {} € ({} de {} líneas con precio)",
            dec(total, 2),
            priced,
            rows.len()
        ),
        MARGIN + 6.0,
        y,
        3.0,
        INK,
    );
    text(
        &mut s,
        "Los precios son los de las partidas de entramado y tableros del presupuesto (Mediciones). Sin IVA.",
        MARGIN + 6.0,
        y + 6.0,
        2.4,
        GREY,
    );
    Some((code, page(&s)))
}

/// Everything for the workshop: the assembly sheets, a sheet per panel
/// and the purchase list.
pub fn shop_pages(model: &Model) -> Vec<(String, String)> {
    let mut out = assembly_sheets(model);
    out.extend(panel_sheets(model));
    out.extend(purchase_sheet(model));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::*;

    fn framed_house() -> Model {
        let mut m = Model::new("Entramado");
        let level = m.add_level("Planta baja", 0.0);
        let wool = m.add_material("Lana", "insulation", [230, 220, 120], CutPattern::Solid);
        let board = m.add_material("Placa", "gypsum", [240, 240, 240], CutPattern::Solid);
        let layer = |material, thickness, function| Layer {
            material,
            thickness,
            function,
        };
        let wt = m
            .add_wall_type(
                "Entramado 150",
                WallFunction::Exterior,
                vec![
                    layer(board, 0.015, LayerFunction::Finish),
                    layer(wool, 0.15, LayerFunction::Structure),
                    layer(board, 0.015, LayerFunction::Finish),
                ],
            )
            .unwrap();
        m.set_type_framing(wt.0, Some(Framing::for_depth(FrameMaterial::Steel, 0.15)))
            .unwrap();
        let pts = [
            Point2::new(0.0, 0.0),
            Point2::new(9.0, 0.0),
            Point2::new(9.0, 6.0),
            Point2::new(0.0, 6.0),
        ];
        for i in 0..4 {
            m.add_wall(NewWall {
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
        }
        m
    }

    #[test]
    fn a_framed_house_has_its_shop_drawings_and_purchase_list() {
        let m = framed_house();
        let panels = wall_panels(&m);
        assert!(!panels.is_empty());
        let sheets = panel_sheets(&m);
        assert_eq!(sheets.len(), panels.len());
        let (code, svg) = &sheets[0];
        assert!(code.starts_with("T-M"), "{code}");
        assert!(svg.contains("<circle"), "the pieces are numbered");
        assert!(svg.contains("<polygon"), "the 3D picture is drawn");
        let assembly = assembly_sheets(&m);
        assert!(!assembly.is_empty());
        // One numbered circle per panel (text is drawn as strokes).
        assert_eq!(assembly[0].1.matches("<circle").count(), panels.len());
        // Prices from the budget.
        let mut m = m;
        let list = purchase_list(&m);
        let first = list
            .iter()
            .find(|p| p.group == "Perfiles" || p.group == "Madera")
            .unwrap()
            .clone();
        let key = format!("entramado:{}", first.what);
        m.set_price(
            &key,
            Some(PriceConcept {
                unit: first.unit.into(),
                summary: "Perfil".into(),
                price: 2.0,
                ..Default::default()
            }),
        )
        .unwrap();
        let list = purchase_list(&m);
        let line = list.iter().find(|p| p.what == first.what).unwrap();
        assert_eq!(line.price, Some(2.0));
        assert!((line.cost().unwrap() - 2.0 * line.amount).abs() < 1e-9);
        assert!(purchase_csv(&m).contains("Total;"));
        assert!(purchase_sheet(&m).is_some());
        assert_eq!(shop_pages(&m).len(), assembly.len() + sheets.len() + 1);
    }
}
