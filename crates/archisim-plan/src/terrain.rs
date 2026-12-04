//! The terrain in plan, as a topographic plan: contour lines every
//! interval (each fifth one heavier, with its height), the survey points
//! as small crosses with their heights, and the edge of the surveyed
//! ground dashed. And the north arrow of the drawings.

use std::fmt::Write as _;

use archisim_core::{Model, Point2, Terrain};

use crate::lettering::{text_path, Align};
use crate::{annotate, num, pens, pt, INK};

/// Colour of the contour lines.
const CONTOUR: &str = "#8a7a62";

pub fn terrain_points(t: &Terrain) -> Vec<Point2> {
    t.points.iter().map(|p| p.at).collect()
}

/// A height as written on a topographic plan: "+12,50".
fn height(z: f64) -> String {
    let s = format!("{:.2}", z.abs()).replace('.', ",");
    if z < -0.0005 {
        format!("-{s}")
    } else {
        format!("+{s}")
    }
}

pub fn draw_terrain(s: &mut String, model: &Model, t: &Terrain, k: f64) {
    let _ = writeln!(s, r#"<g class="terrain" stroke-linecap="round">"#);
    // The areas painted over it (lawn, gravel…), in their colour, under
    // the contour lines.
    for patch in &t.patches {
        let [r, g, b] = model.surface_color(patch.material);
        let mut d = String::new();
        for (outer, holes) in &patch.regions {
            for ring in std::iter::once(outer).chain(holes.iter()) {
                if ring.len() < 3 {
                    continue;
                }
                let pts: Vec<String> = ring.iter().map(|q| pt(*q)).collect();
                let _ = write!(d, "M{} Z ", pts.join(" L"));
            }
        }
        if d.is_empty() {
            continue;
        }
        let _ = writeln!(
            s,
            r##"<path class="terrain-patch" d="{}" fill="#{r:02x}{g:02x}{b:02x}" fill-opacity="0.55" fill-rule="evenodd" stroke="{CONTOUR}" stroke-width="{}"/>"##,
            d.trim_end(),
            num(pens().hatch * k)
        );
        draw_growth(s, model, patch, k);
    }
    let th = annotate::TEXT_HEIGHT * 0.8 * k;
    let step = t.contour;
    let lines = t.contours();
    // Few lines: every one with its height; many: every fifth, heavier.
    let few = lines.len() <= 12;
    for (z, pieces) in lines {
        let index = step > 0.0 && ((z / step).round() as i64) % 5 == 0;
        let labelled = few || index;
        let mut d = String::new();
        for (a, b) in &pieces {
            let _ = write!(d, "M{} L{} ", pt(*a), pt(*b));
        }
        let _ = writeln!(
            s,
            r#"<path d="{}" fill="none" stroke="{CONTOUR}" stroke-width="{}"/>"#,
            d.trim_end(),
            num(if index { pens().view } else { pens().hatch } * k)
        );
        if labelled {
            // The height on the longest piece, along it.
            if let Some((a, b)) = pieces
                .iter()
                .max_by(|x, y| x.0.distance(x.1).total_cmp(&y.0.distance(y.1)))
            {
                let mut dir = (*b - *a).normalized().unwrap_or(Point2::new(1.0, 0.0));
                if dir.x < 0.0 {
                    dir = dir * -1.0;
                }
                let mid = (*a + *b) * 0.5 + dir.perp_left() * (0.6 * k);
                let _ = writeln!(
                    s,
                    r#"<path d="{}" {}/>"#,
                    text_path(&height(z), mid, dir, th, Align::Centre),
                    crate::lettering::paint(th, CONTOUR)
                );
            }
        }
    }
    // The edge of the surveyed ground: drawn by hand, or its hull.
    let edge: Vec<Point2> = match t.outline.as_deref().filter(|o| o.len() >= 3) {
        Some(o) => o.to_vec(),
        None => t.boundary().iter().map(|i| t.points[*i].at).collect(),
    };
    if edge.len() >= 3 {
        let pts: Vec<String> = edge.iter().map(|q| pt(*q)).collect();
        let _ = writeln!(
            s,
            r#"<path d="M{} Z" fill="none" stroke="{CONTOUR}" stroke-width="{}" stroke-dasharray="{} {}"/>"#,
            pts.join(" L"),
            num(pens().hatch * k),
            num(3.0 * k),
            num(1.5 * k)
        );
    }
    // Platforms (E8): their edge, their banks and their height.
    draw_pads(s, t, k, th);
    // Slope arrows, downhill, with their gradient (E5).
    if t.slope_arrows {
        let step = slope_step(t);
        let len = (step * 0.45).min(25.0 * k);
        for (q, dir, g) in t.slope_marks(step) {
            let (a, b) = (q - dir * (len / 2.0), q + dir * (len / 2.0));
            let n = dir.perp_left();
            let head = 2.2 * k;
            let _ = writeln!(
                s,
                r#"<path class="terrain-slope" d="M{} L{} M{} L{} L{}" fill="none" stroke="{CONTOUR}" stroke-width="{}"/>"#,
                pt(a),
                pt(b),
                pt(b - dir * head + n * (head * 0.5)),
                pt(b),
                pt(b - dir * head - n * (head * 0.5)),
                num(pens().view * k)
            );
            let label = format!("{:.1} %", g * 100.0).replace('.', ",");
            let mut d = dir;
            if d.x < 0.0 {
                d = d * -1.0;
            }
            let _ = writeln!(
                s,
                r#"<path d="{}" {}/>"#,
                text_path(
                    &label,
                    q + d.perp_left() * (0.9 * k),
                    d,
                    th * 0.85,
                    Align::Centre
                ),
                crate::lettering::paint(th * 0.85, CONTOUR)
            );
        }
    }
    // Survey points (outside an edge drawn by hand, none); their heights
    // only when asked for (E5).
    let c = 0.8 * k;
    let edge_by_hand = t.outline.as_deref().filter(|o| o.len() >= 3);
    // (Those of the platforms, added to grade the ground, are not.)
    for p in t.points.iter().take(t.survey().len()) {
        let q = p.at;
        // (Points on the edge itself are kept.)
        if edge_by_hand.is_some_and(|o| !archisim_core::point_in_polygon(q, o) && !on_edge(q, o)) {
            continue;
        }
        let _ = writeln!(
            s,
            r#"<path class="terrain-point" d="M{} L{} M{} L{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
            pt(q - Point2::new(c, 0.0)),
            pt(q + Point2::new(c, 0.0)),
            pt(q - Point2::new(0.0, c)),
            pt(q + Point2::new(0.0, c)),
            num(pens().hatch * k),
        );
        if t.show_heights {
            let _ = writeln!(
                s,
                r#"<path class="terrain-height" d="{}" {}/>"#,
                text_path(
                    &height(p.z),
                    q + Point2::new(c, c * 0.6),
                    Point2::new(1.0, 0.0),
                    th,
                    Align::Left
                ),
                crate::lettering::paint(th, INK)
            );
        }
    }
    s.push_str("</g>\n");
}

/// How far apart the slope arrows are: about a tenth of the terrain's
/// size, at least 2 m.
fn slope_step(t: &Terrain) -> f64 {
    let (mut lo, mut hi) = (
        Point2::new(f64::MAX, f64::MAX),
        Point2::new(f64::MIN, f64::MIN),
    );
    for p in &t.points {
        lo = Point2::new(lo.x.min(p.at.x), lo.y.min(p.at.y));
        hi = Point2::new(hi.x.max(p.at.x), hi.y.max(p.at.y));
    }
    ((hi.x - lo.x).max(hi.y - lo.y) / 8.0).max(2.0)
}

/// Whether `q` lies on an edge of a polygon (within a millimetre).
fn on_edge(q: Point2, poly: &[Point2]) -> bool {
    let n = poly.len();
    (0..n).any(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let ab = b - a;
        let len2 = ab.dot(ab);
        if len2 < 1e-18 {
            return q.distance(a) < 1e-3;
        }
        let t = ((q - a).dot(ab) / len2).clamp(0.0, 1.0);
        q.distance(a + ab * t) < 1e-3
    })
}

/// The north arrow, centred at `at`: a circle with an arrow towards true
/// north (`angle` radians clockwise from up) and an N.
pub fn draw_north(s: &mut String, at: Point2, angle: f64, k: f64) {
    let r = 6.0 * k;
    let up = Point2::new(angle.sin(), angle.cos());
    let side = Point2::new(up.y, -up.x);
    let tip = at + up * r;
    let tail = at - up * r;
    let _ = writeln!(
        s,
        r#"<g class="north"><circle cx="{}" cy="{}" r="{}" fill="none" stroke="{INK}" stroke-width="{}"/><path d="M{} L{} L{} Z" fill="{INK}" stroke="none"/><path d="M{} L{}" fill="none" stroke="{INK}" stroke-width="{}"/><path d="{}" {}/></g>"#,
        num(at.x),
        num(-at.y),
        num(r),
        num(pens().hatch * k),
        pt(tip),
        pt(at + side * (r * 0.3) - up * (r * 0.2)),
        pt(at - side * (r * 0.3) - up * (r * 0.2)),
        pt(at),
        pt(tail),
        num(pens().hatch * k),
        text_path(
            "N",
            tip + up * (2.4 * k),
            Point2::new(1.0, 0.0),
            2.5 * k,
            Align::Centre
        ),
        crate::lettering::paint(2.5 * k, INK)
    );
}

/// The grass and flowers of a painted area, as the plan shows them: little
/// strokes of grass where it grows tall and dots of each flower's colour,
/// a few millimetres of paper apart (not on screen at small scales).
fn draw_growth(s: &mut String, model: &Model, patch: &archisim_core::TerrainPatch, k: f64) {
    let Some(g) = model.appearance(patch.material).growth else {
        return;
    };
    if crate::coarse() {
        return;
    }
    let inside = |p: Point2| {
        patch.regions.iter().any(|(o, holes)| {
            archisim_core::point_in_polygon(p, o)
                && !holes.iter().any(|h| archisim_core::point_in_polygon(p, h))
        })
    };
    let (mut lo, mut hi) = (
        Point2::new(f64::INFINITY, f64::INFINITY),
        Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
    );
    for (o, _) in &patch.regions {
        for q in o {
            lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
            hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
        }
    }
    if !lo.x.is_finite() {
        return;
    }
    let hash = |i: i64, j: i64, salt: u64| {
        let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt;
        x ^= x >> 31;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 29;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    // Points a little apart on the paper, at most a few thousand.
    let points = |spacing: f64, salt: u64| -> Vec<(Point2, f64)> {
        let area = (hi.x - lo.x) * (hi.y - lo.y);
        let spacing = spacing.max((area / 4000.0).sqrt());
        let mut out = Vec::new();
        let (nx, ny) = (
            ((hi.x - lo.x) / spacing).ceil() as i64,
            ((hi.y - lo.y) / spacing).ceil() as i64,
        );
        for j in 0..ny {
            for i in 0..nx {
                let p = Point2::new(
                    lo.x + (i as f64 + hash(i, j, salt)) * spacing,
                    lo.y + (j as f64 + hash(j, i, salt ^ 7)) * spacing,
                );
                if inside(p) {
                    out.push((p, hash(i, j, salt ^ 13)));
                }
            }
        }
        out
    };
    if g.height >= 0.15 {
        let [r, gg, b] = model.surface_color(patch.material);
        let dark = [r, gg, b].map(|c| (c as f64 * 0.55) as u8);
        let mut d = String::new();
        let len = 1.2 * k;
        for (p, h) in points(3.0 * k, 1) {
            let a = 1.2 + h * 0.7;
            for side in [-1.0, 1.0] {
                let q = Point2::new(p.x + side * len * 0.35 * a.cos(), p.y + len * a.sin());
                let _ = write!(d, "M{} L{} ", pt(p), pt(q));
            }
        }
        if !d.is_empty() {
            let _ = writeln!(
                s,
                r##"<path class="pat" d="{}" fill="none" stroke="#{:02x}{:02x}{:02x}" stroke-width="{}"/>"##,
                d.trim_end(),
                dark[0],
                dark[1],
                dark[2],
                num(pens().hatch * k)
            );
        }
    }
    let colours = g.flower_colours();
    if g.bloom > 0.0 && !colours.is_empty() {
        let r = 0.45 * k;
        let mut by: Vec<String> = vec![String::new(); colours.len()];
        for (p, h) in points((2.2 * k).max(1.0 / g.bloom.sqrt()), 2) {
            let i = (h * colours.len() as f64) as usize % colours.len();
            let _ = write!(
                by[i],
                "M{} a{r} {r} 0 1 0 {} 0 a{r} {r} 0 1 0 {} 0 ",
                pt(Point2::new(p.x - r, p.y)),
                num(2.0 * r),
                num(-2.0 * r),
                r = num(r)
            );
        }
        for (c, d) in colours.iter().zip(by) {
            if d.is_empty() {
                continue;
            }
            let _ = writeln!(
                s,
                r##"<path class="pat" d="{}" fill="#{:02x}{:02x}{:02x}" stroke="none"/>"##,
                d.trim_end(),
                c[0],
                c[1],
                c[2]
            );
        }
    }
}

/// Colour of the ground dug, and of the ground filled, when the plan shows
/// them.
const CUT_TINT: &str = "#d9735f";
const FILL_TINT: &str = "#5f9f6a";

/// Volumes as written beside a platform: "23,4".
fn m3(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

/// The platforms of a terrain (E8 and bloque Terreno): with the
/// earthworks shown, the ground dug and filled coloured; each one's edge
/// (dash-dot), its banks (the line where they meet the ground and the
/// bank ticks, long and short, from the top of the bank towards its
/// foot), its name and height (a ramp's, from one end to the other with
/// an arrow uphill and its grade) and, with the earthworks shown, its cut
/// and fill.
fn draw_pads(s: &mut String, t: &Terrain, k: f64, th: f64) {
    if t.pads.is_empty() {
        return;
    }
    let plan = t.earth_plan(t.show_earthworks);
    if t.show_earthworks {
        if let Some(map) = &plan.map {
            for (sign, tint, class) in [
                (-1.0, CUT_TINT, "terrain-cut"),
                (1.0, FILL_TINT, "terrain-fill"),
            ] {
                let mut d = String::new();
                for j in 0..map.ny.saturating_sub(1) {
                    let y0 = map.lo.y + j as f64 * map.step;
                    let mut run: Option<usize> = None;
                    for i in 0..map.nx {
                        let on = i + 1 < map.nx && map.cell(i, j).is_some_and(|c| c * sign > 0.02);
                        match (on, run) {
                            (true, None) => run = Some(i),
                            (false, Some(i0)) => {
                                let x0 = map.lo.x + i0 as f64 * map.step;
                                let x1 = map.lo.x + i as f64 * map.step;
                                let _ = write!(
                                    d,
                                    "M{} L{} L{} L{} Z ",
                                    pt(Point2::new(x0, y0)),
                                    pt(Point2::new(x1, y0)),
                                    pt(Point2::new(x1, y0 + map.step)),
                                    pt(Point2::new(x0, y0 + map.step))
                                );
                                run = None;
                            }
                            _ => {}
                        }
                    }
                }
                if !d.is_empty() {
                    let _ = writeln!(
                        s,
                        r#"<path class="{class}" d="{}" fill="{tint}" fill-opacity="0.35" stroke="none"/>"#,
                        d.trim_end()
                    );
                }
            }
        }
    }
    let (banks, volumes) = (&plan.banks, &plan.volumes);
    for (i, pad) in t.pads.iter().enumerate() {
        let pts: Vec<String> = pad.outline.iter().map(|q| pt(*q)).collect();
        let _ = writeln!(
            s,
            r#"<path class="terrain-pad" d="M{} Z" fill="none" stroke="{INK}" stroke-width="{}" stroke-dasharray="{} {} {} {}"/>"#,
            pts.join(" L"),
            num(pens().view * k),
            num(6.0 * k),
            num(1.2 * k),
            num(1.2 * k),
            num(1.2 * k),
        );
        // Held by a retaining wall: its edge drawn as the wall's line
        // (the walls themselves are drawn as walls, if placed).
        if pad.walled {
            let _ = writeln!(
                s,
                r#"<path class="terrain-pad-wall" d="M{} Z" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                pts.join(" L"),
                num(pens().cut * k),
            );
        }
        // Its banks: where they meet the ground, and the ticks.
        let marks = banks.get(i).map(Vec::as_slice).unwrap_or(&[]);
        let mut edge_line = String::new();
        let mut ticks = String::new();
        for (n, m) in marks.iter().enumerate() {
            if m.edge.distance(m.ground) < 0.05 {
                continue;
            }
            if let Some(next) = marks
                .get(n + 1)
                .or(marks.first())
                .filter(|_| marks.len() > 2)
            {
                if next.edge.distance(next.ground) >= 0.05
                    && next.ground.distance(m.ground) < 3.0
                    && next.cut == m.cut
                {
                    let _ = write!(edge_line, "M{} L{} ", pt(m.ground), pt(next.ground));
                }
            }
            let (top, foot) = m.top_foot();
            let end = if n % 2 == 0 {
                foot
            } else {
                top + (foot - top) * 0.5
            };
            let _ = write!(ticks, "M{} L{} ", pt(top), pt(end));
        }
        if !edge_line.is_empty() {
            let _ = writeln!(
                s,
                r#"<path class="terrain-bank-edge" d="{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                edge_line.trim_end(),
                num(pens().hatch * k)
            );
        }
        if !ticks.is_empty() {
            let _ = writeln!(
                s,
                r#"<path class="terrain-bank" d="{}" fill="none" stroke="{CONTOUR}" stroke-width="{}"/>"#,
                ticks.trim_end(),
                num(pens().hatch * k)
            );
        }
        // Its name and height outside its longest side, along it (inside,
        // the building covers it).
        let n = pad.outline.len();
        let (a, b) = (0..n)
            .map(|i| (pad.outline[i], pad.outline[(i + 1) % n]))
            .max_by(|x, y| x.0.distance(x.1).total_cmp(&y.0.distance(y.1)))
            .unwrap_or((pad.outline[0], pad.outline[0]));
        let along = (b - a).normalized().unwrap_or(Point2::new(1.0, 0.0));
        // Counter-clockwise: outside is to the right.
        let out = along.perp_left() * -1.0;
        let dir = if along.x < 0.0 { along * -1.0 } else { along };
        let label = match pad.ramp_ends() {
            Some((z0, z1, len)) => format!(
                "{} {} a {} · {} %",
                pad.label(i),
                height(z0),
                height(z1),
                format!("{:.1}", ((z1 - z0) / len.max(1e-9)).abs() * 100.0).replace('.', ",")
            ),
            None => format!("{} {}", pad.label(i), height(pad.z)),
        };
        // Beyond the banks, if they run along that side.
        let reach = marks
            .iter()
            .filter(|m| {
                let ab = b - a;
                let t = ((m.edge - a).dot(ab) / ab.dot(ab).max(1e-12)).clamp(0.0, 1.0);
                m.edge.distance(a + ab * t) < 0.05
            })
            .map(|m| m.edge.distance(m.ground))
            .fold(0.0, f64::max);
        let mid = (a + b) * 0.5 + out * (reach + th * 1.4);
        let _ = writeln!(
            s,
            r#"<path class="terrain-pad-height" d="{}" {}/>"#,
            text_path(&label, mid, dir, th, Align::Centre),
            crate::lettering::paint(th, INK)
        );
        if let Some(v) = volumes.get(i) {
            let text = format!(
                "Desmonte {} m³ · Terraplén {} m³",
                m3(v.cut.volume),
                m3(v.fill.volume)
            );
            let below = mid + out * (th * 1.6);
            let _ = writeln!(
                s,
                r#"<path class="terrain-pad-volumes" d="{}" {}/>"#,
                text_path(&text, below, dir, th * 0.85, Align::Centre),
                crate::lettering::paint(th * 0.85, INK)
            );
        }
        // A ramp: an arrow uphill along its middle.
        if let Some(tilt) = pad.tilt.filter(|t| t.grade.abs() > 1e-6) {
            let mut up = Point2::new(tilt.dir.cos(), tilt.dir.sin());
            if tilt.grade < 0.0 {
                up = up * -1.0;
            }
            let c = pad
                .outline
                .iter()
                .fold(Point2::new(0.0, 0.0), |acc, p| acc + *p * (1.0 / n as f64));
            let span = pad
                .outline
                .iter()
                .map(|p| (*p - c).dot(up).abs())
                .fold(0.0, f64::max);
            let (p0, p1) = (c - up * (span * 0.6), c + up * (span * 0.6));
            let nrm = up.perp_left();
            let head = 2.5 * k;
            let _ = writeln!(
                s,
                r#"<path class="terrain-ramp" d="M{} L{} M{} L{} L{}" fill="none" stroke="{INK}" stroke-width="{}"/>"#,
                pt(p0),
                pt(p1),
                pt(p1 - up * head + nrm * (head * 0.5)),
                pt(p1),
                pt(p1 - up * head - nrm * (head * 0.5)),
                num(pens().view * k)
            );
        }
    }
}

/// A number with a decimal comma.
fn dec(v: f64, places: usize) -> String {
    format!("{v:.places$}").replace('.', ",")
}

/// What each earthwork is, as the report and the IFC say it.
pub fn earthwork_kind(e: &archisim_core::Earthwork) -> &'static str {
    use archisim_core::{EarthSide, EarthUse, PadKind};
    match (e.side, e.what) {
        (EarthSide::Fill, _) => "Terraplén",
        (_, EarthUse::Pool) => "Vaciado de piscina",
        (_, EarthUse::Pad(PadKind::Basement)) => "Vaciado de sótano",
        (_, EarthUse::Pad(PadKind::Ramp)) => "Desmonte de rampa",
        (_, EarthUse::Trench) => "Zanja",
        _ => "Desmonte",
    }
}

/// The earthworks report: every platform with its height and banks, then
/// each earthwork with its area in plan, its greatest depth and its
/// volume, and the totals with the balance between cut and fill (no
/// swelling of the soil: volumes as dug and as placed).
pub fn earthworks_report(model: &Model) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "Movimiento de tierras · {}", model.project_name);
    for t in model.terrains().filter(|t| !t.pads.is_empty()) {
        let level = model
            .level(t.level)
            .map_or(String::new(), |l| l.name.clone());
        let _ = writeln!(s, "\nTerreno de {level}: {} explanaciones", t.pads.len());
        for (i, p) in t.pads.iter().enumerate() {
            let bank = if p.walled {
                "con muro de contención".to_string()
            } else {
                format!("talud {}:1", dec(1.0 / p.slope, 2))
            };
            let at = match p.ramp_ends() {
                Some((a, b, len)) => format!(
                    "de {} a {} en {} m ({} %)",
                    height(a),
                    height(b),
                    dec(len, 2),
                    dec(((b - a) / len.max(1e-9)).abs() * 100.0, 1)
                ),
                None => format!("a {}", height(p.z)),
            };
            let area = archisim_core::signed_area(&p.outline).abs();
            let _ = writeln!(
                s,
                "  {} ({}): {at}, {} m², {bank}",
                p.label(i),
                p.kind.name(),
                dec(area, 1)
            );
        }
    }
    let works = model.earthworks();
    if works.is_empty() {
        let _ = writeln!(s, "\nSin movimiento de tierras.");
        return s;
    }
    let _ = writeln!(
        s,
        "\n  {:<44} {:<20} {:>10} {:>9} {:>10}",
        "Elemento", "Clase", "Planta m²", "Prof. m", "Volumen m³"
    );
    let (mut cut, mut fill, mut dig, mut trench) = (0.0, 0.0, 0.0, 0.0);
    let (mut cut_area, mut fill_area) = (0.0, 0.0);
    for e in &works {
        let kind = earthwork_kind(e);
        let _ = writeln!(
            s,
            "  {:<44} {:<20} {:>10} {:>9} {:>10}",
            e.name,
            kind,
            dec(e.mesh.area, 1),
            dec(e.mesh.depth, 2),
            dec(e.mesh.volume, 2)
        );
        if e.what == archisim_core::EarthUse::Trench {
            trench += e.mesh.volume;
            continue;
        }
        match (e.side, kind.starts_with("Vaciado")) {
            (archisim_core::EarthSide::Fill, _) => {
                fill += e.mesh.volume;
                fill_area += e.mesh.area;
            }
            (_, true) => dig += e.mesh.volume,
            _ => {
                cut += e.mesh.volume;
                cut_area += e.mesh.area;
            }
        }
    }
    let out = cut + dig + trench;
    let _ = writeln!(s);
    let _ = writeln!(
        s,
        "  Desmonte: {} m³ en {} m²",
        dec(cut, 2),
        dec(cut_area, 1)
    );
    if dig > 0.0 {
        let _ = writeln!(s, "  Vaciados (sótanos y piscinas): {} m³", dec(dig, 2));
    }
    if trench > 0.0 {
        let _ = writeln!(
            s,
            "  Zanjas de las redes: {} m³ (medidas con las redes)",
            dec(trench, 2)
        );
    }
    let _ = writeln!(
        s,
        "  Terraplén: {} m³ en {} m²",
        dec(fill, 2),
        dec(fill_area, 1)
    );
    // The soil's coefficients: those of the terrain with the platforms.
    let (swell, compaction) = model
        .terrains()
        .find(|t| !t.pads.is_empty())
        .or_else(|| model.terrains().next())
        .map_or(
            (archisim_core::USUAL_SWELL, archisim_core::USUAL_COMPACTION),
            |t| (t.swell, t.compaction),
        );
    // The fill is measured compacted; the soil it takes, in place.
    let needed = fill / compaction.max(1e-6);
    let balance = out - needed;
    let _ = writeln!(
        s,
        "  Compensación (en perfil): se excavan {} m³ y el terraplén pide {} m³ ({} compactados ÷ {}): {}",
        dec(out, 2),
        dec(needed, 2),
        dec(fill, 2),
        dec(compaction, 2),
        if balance >= 0.0 {
            format!(
                "sobran {} m³, {} m³ esponjados a vertedero o a otro uso",
                dec(balance, 2),
                dec(balance * swell, 2)
            )
        } else {
            format!("faltan {} m³ de préstamo", dec(-balance, 2))
        }
    );
    let _ = writeln!(
        s,
        "  Transporte: {} m³ excavados son {} m³ esponjados (esponjamiento {} %).",
        dec(out, 2),
        dec(out * swell, 2),
        dec((swell - 1.0) * 100.0, 0)
    );
    let walled: Vec<String> = model
        .terrains()
        .flat_map(|t| {
            t.pads
                .iter()
                .enumerate()
                .filter(|(_, p)| p.walled)
                .map(|(i, p)| p.label(i))
        })
        .collect();
    if !walled.is_empty() {
        let _ = writeln!(
            s,
            "  Con muro de contención en lugar de talud: {}.",
            walled.join(", ")
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{Appearance, Growth, NewTerrain, SurveyPoint, TerrainPatch};

    /// A meadow with flowers is drawn with its tufts and a dot of each
    /// flower's colour; plain earth, without.
    #[test]
    fn meadows_show_their_flowers() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let earth = m.add_material(
            "Tierra",
            "earth",
            [150, 120, 90],
            archisim_core::CutPattern::Solid,
        );
        let meadow = m.add_material(
            "Pradera",
            "grass",
            [110, 160, 70],
            archisim_core::CutPattern::Solid,
        );
        m.set_appearance(
            meadow,
            Appearance {
                growth: Some(Growth::flowering(0.3, 12.0, &[[238, 112, 40]], 10.0)),
                ..Default::default()
            },
        )
        .unwrap();
        let sp = |x: f64, y: f64| SurveyPoint {
            at: Point2::new(x, y),
            z: 0.0,
        };
        let id = m
            .add_terrain(NewTerrain {
                level: l,
                points: vec![sp(0.0, 0.0), sp(10.0, 0.0), sp(10.0, 10.0), sp(0.0, 10.0)],
                material: earth,
                depth: 1.0,
                contour: 0.5,
                lines: Vec::new(),
            })
            .unwrap();
        let square = |x: f64| {
            vec![
                Point2::new(x, 1.0),
                Point2::new(x + 3.0, 1.0),
                Point2::new(x + 3.0, 4.0),
                Point2::new(x, 4.0),
            ]
        };
        m.edit_terrain(id, |t| {
            t.patches = vec![
                TerrainPatch {
                    material: meadow,
                    regions: vec![(square(1.0), Vec::new())],
                },
                TerrainPatch {
                    material: earth,
                    regions: vec![(square(5.0), Vec::new())],
                },
            ]
        })
        .unwrap();
        let mut s = String::new();
        draw_terrain(&mut s, &m, m.terrain(id).unwrap(), 0.05);
        assert!(s.contains("fill=\"#ee7028\""), "flower dots");
        assert_eq!(s.matches("class=\"pat\"").count(), 2, "tufts and flowers");
    }

    /// E5: the heights of the points only when asked for; the slope
    /// arrows too.
    #[test]
    fn heights_and_slope_arrows_when_asked() {
        let mut m = Model::new("t");
        let l = m.add_level("PB", 0.0);
        let earth = m.add_material(
            "Tierra",
            "earth",
            [150, 120, 90],
            archisim_core::CutPattern::Solid,
        );
        let sp = |x: f64, y: f64, z: f64| SurveyPoint {
            at: Point2::new(x, y),
            z,
        };
        let id = m
            .add_terrain(NewTerrain {
                level: l,
                points: vec![
                    sp(0.0, 0.0, 0.0),
                    sp(20.0, 0.0, 0.0),
                    sp(20.0, 20.0, 2.0),
                    sp(0.0, 20.0, 2.0),
                ],
                material: earth,
                depth: 1.0,
                contour: 0.5,
                lines: Vec::new(),
            })
            .unwrap();
        let draw = |m: &Model| {
            let mut s = String::new();
            draw_terrain(&mut s, m, m.terrain(id).unwrap(), 0.05);
            s
        };
        let plain = draw(&m);
        assert!(!plain.contains("terrain-height") && !plain.contains("terrain-slope"));
        assert!(plain.contains("terrain-point"));
        m.edit_terrain(id, |t| {
            t.show_heights = true;
            t.slope_arrows = true;
        })
        .unwrap();
        let both = draw(&m);
        assert_eq!(both.matches("terrain-height").count(), 4);
        assert!(both.contains("terrain-slope"));
        // E8: a platform draws its edge and height; its points are not
        // survey points.
        m.edit_terrain(id, |t| {
            t.set_pads(vec![archisim_core::TerrainPad {
                outline: vec![
                    Point2::new(5.0, 5.0),
                    Point2::new(12.0, 5.0),
                    Point2::new(12.0, 12.0),
                    Point2::new(5.0, 12.0),
                ],
                z: 0.5,
                slope: 1.0,
                ..archisim_core::TerrainPad::flat(Vec::new(), 0.0, 1.0)
            }])
        })
        .unwrap();
        let graded = draw(&m);
        assert_eq!(graded.matches("class=\"terrain-pad\"").count(), 1);
        assert!(graded.contains("terrain-pad-height"));
        assert_eq!(graded.matches("terrain-point").count(), 4);
        // And its cut goes to the measurements.
        let chapters = crate::schedules::measurements(&m);
        let (_, title, items) = chapters.iter().find(|c| c.0 == "12").unwrap();
        assert_eq!(*title, "Movimiento de tierras");
        assert_eq!(items[0].key, "tierras:desmonte");
        assert!(items[0].total() > 49.0 * 0.35, "{}", items[0].total());
        // Its banks, and with the earthworks shown, the ground coloured
        // and its volumes.
        assert!(graded.contains("terrain-bank"));
        assert!(!graded.contains("terrain-cut"));
        m.edit_terrain(id, |t| t.show_earthworks = true).unwrap();
        let shown = draw(&m);
        assert!(shown.contains("terrain-cut") && shown.contains("terrain-pad-volumes"));
    }
}
