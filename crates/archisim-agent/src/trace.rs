//! Modelling from a CAD drawing (DXF, or DWG through the ODA converter):
//! read what it holds, lay it as a tracing under a level, and find its
//! walls — pairs (or stacks) of parallel lines a wall's thickness apart —
//! with the gaps between them as doors and windows.

use std::collections::BTreeMap;
use std::path::Path;

use archisim_core::{
    Hand, LevelId, Model, NewOpening, NewWall, Point2, ReferenceLine, Shape, ViewRef, WallSide,
    WallTop,
};
use archisim_export::dxf_read::Drawing;
use serde_json::{json, Value};

use crate::{f, level, m, R};

pub(crate) fn tools() -> Vec<(&'static str, &'static str, Value, bool)> {
    let path =
        json!({"type": "string", "description": "Ruta del fichero .dxf o .dwg en este ordenador"});
    let layers = json!({"type": "array", "items": {"type": "string"}, "description": "Solo estas capas (basta parte del nombre); sin ellas, todas"});
    vec![
        (
            "leer_dxf",
            "Lee un plano DXF o DWG: unidades, tamaño, capas con lo que tiene cada una, textos y una imagen del dibujo con una rejilla de coordenadas (las mismas que usará «calcar_dxf» y «muros_desde_dxf», con la esquina inferior izquierda del dibujo en 0,0). Úsala antes de modelar desde un plano.",
            json!({"type": "object", "properties": {"ruta": path, "capas": layers}, "required": ["ruta"]}),
            false,
        ),
        (
            "calcar_dxf",
            "Pone el dibujo de un DXF o DWG como líneas de dibujo bajo una planta, para dibujar encima (como un calco).",
            json!({
                "type": "object",
                "properties": {"ruta": path, "planta": {"type": ["string", "integer"]}, "capas": layers},
                "required": ["ruta", "planta"],
            }),
            true,
        ),
        (
            "muros_desde_dxf",
            "Levanta los muros de un plano DXF o DWG: cada pareja (o grupo) de líneas paralelas a distancia de un grueso de muro es un muro de ese grueso, con el tipo de muro del proyecto de grueso más parecido; los cortes en un muro entre 0,6 y 3 m son puertas (muros interiores) o ventanas (de fachada). Pasa las capas de muros que viste con «leer_dxf» para no confundir muebles con muros. Revisa después con «ver».",
            json!({
                "type": "object",
                "properties": {
                    "ruta": path,
                    "planta": {"type": ["string", "integer"]},
                    "capas": layers,
                    "altura": {"type": "number", "description": "Altura de los muros, m (por defecto 3)"},
                    "grueso_min": {"type": "number", "description": "m (por defecto 0,05)"},
                    "grueso_max": {"type": "number", "description": "m (por defecto 0,5)"},
                    "huecos": {"type": "boolean", "description": "Poner puertas y ventanas en los cortes (por defecto sí)"},
                    "exterior_desde": {"type": "number", "description": "Grueso desde el que un muro es de fachada, m (por defecto 0,2)"},
                },
                "required": ["ruta", "planta"],
            }),
            true,
        ),
    ]
}

pub(crate) fn call(
    model: &mut Model,
    name: &str,
    args: &Value,
) -> Option<Result<(String, Option<crate::Picture>), String>> {
    Some(match name {
        "leer_dxf" => read(args),
        "calcar_dxf" => tracing(model, args).map(|t| (t, None)),
        "muros_desde_dxf" => walls(model, args).map(|t| (t, None)),
        _ => return None,
    })
}

/// The drawing in metres, moved so its lower left corner is at 0,0, and
/// kept to the layers asked for.
pub fn drawing(args: &Value) -> Result<(Drawing, Point2), String> {
    let path = args
        .get("ruta")
        .and_then(Value::as_str)
        .ok_or("Falta la «ruta» del plano.")?;
    let d = archisim_export::dwg::read_cad(Path::new(path))?;
    let mut d = d.in_unit(d.likely_unit());
    if let Some(wanted) = args.get("capas").and_then(Value::as_array) {
        let wanted: Vec<String> = wanted
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_lowercase)
            .collect();
        if !wanted.is_empty() {
            d.items
                .retain(|i| wanted.iter().any(|w| i.layer.to_lowercase().contains(w)));
        }
    }
    let (lo, _) = d
        .extent()
        .ok_or("El plano no tiene nada dibujado (en esas capas).")?;
    let t = archisim_draft::Transform::translate(archisim_core::Vec2::new(-lo.x, -lo.y));
    for it in &mut d.items {
        it.shape = archisim_draft::transform_shape(&it.shape, &t);
    }
    Ok((d, lo))
}

/// The straight lines of a drawing.
fn segments(d: &Drawing) -> Vec<(Point2, Point2)> {
    let mut out = Vec::new();
    for it in &d.items {
        match &it.shape {
            Shape::Line { a, b } => out.push((*a, *b)),
            Shape::Polyline(p) => {
                let n = p.points.len();
                let last = if p.closed { n } else { n.saturating_sub(1) };
                for i in 0..last {
                    if p.bulges.get(i).copied().unwrap_or(0.0).abs() < 1e-6 {
                        out.push((p.points[i], p.points[(i + 1) % n]));
                    }
                }
            }
            _ => {}
        }
    }
    out.retain(|(a, b)| a.distance(*b) > 0.01);
    out
}

fn read(args: &Value) -> Result<(String, Option<crate::Picture>), String> {
    let (d, lo) = drawing(args)?;
    let (_, hi) = d
        .extent()
        .unwrap_or((Point2::new(0.0, 0.0), Point2::new(1.0, 1.0)));
    let mut per_layer: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    let mut texts = Vec::new();
    for it in &d.items {
        let kind = match &it.shape {
            Shape::Line { .. } => "líneas",
            Shape::Polyline(_) => "polilíneas",
            Shape::Circle { .. } | Shape::Arc { .. } | Shape::Ellipse { .. } => "curvas",
            Shape::Text(t) => {
                if texts.len() < 60 {
                    texts.push(format!(
                        "«{}» en [{}, {}]",
                        t.content.replace('\n', " "),
                        m(t.at.x),
                        m(t.at.y)
                    ));
                }
                "textos"
            }
            Shape::Hatch(_) => "sombreados",
            _ => "otros",
        };
        *per_layer
            .entry(it.layer.as_str())
            .or_default()
            .entry(kind)
            .or_default() += 1;
    }
    let mut s = format!(
        "Plano de {} × {} m (unidad {} m; movido {}, {} m para que empiece en 0,0).\nCapas:\n",
        m(hi.x),
        m(hi.y),
        d.unit,
        m(-lo.x),
        m(-lo.y)
    );
    for (layer, kinds) in &per_layer {
        let k: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}")).collect();
        s += &format!("- {layer}: {}\n", k.join(", "));
    }
    if !d.skipped.is_empty() {
        let k: Vec<String> = d.skipped.iter().map(|(k, n)| format!("{n} {k}")).collect();
        s += &format!("No leídos: {}.\n", k.join(", "));
    }
    if !texts.is_empty() {
        s += &format!("Textos: {}\n", texts.join("; "));
    }
    Ok((s, Some(picture(&d)?)))
}

/// The drawing as a picture with the coordinate grid of «ver».
fn picture(d: &Drawing) -> Result<crate::Picture, String> {
    let (lo, hi) = d
        .extent()
        .unwrap_or((Point2::new(0.0, 0.0), Point2::new(1.0, 1.0)));
    let pad = (hi.x - lo.x).max(hi.y - lo.y) * 0.03 + 0.5;
    let (x0, y0, w, h) = (
        lo.x - pad,
        -(hi.y + pad),
        hi.x - lo.x + 2.0 * pad,
        hi.y - lo.y + 2.0 * pad,
    );
    let stroke = w.max(h) / 2500.0;
    let mut body = String::new();
    for (a, b) in segments(d) {
        body += &format!("M{},{} L{},{} ", a.x, -a.y, b.x, -b.y);
    }
    for it in &d.items {
        if let Shape::Arc {
            centre,
            radius,
            start,
            sweep,
        } = it.shape
        {
            let n = 12;
            for i in 0..n {
                let t0 = start + sweep * i as f64 / n as f64;
                let t1 = start + sweep * (i + 1) as f64 / n as f64;
                body += &format!(
                    "M{},{} L{},{} ",
                    centre.x + radius * t0.cos(),
                    -(centre.y + radius * t0.sin()),
                    centre.x + radius * t1.cos(),
                    -(centre.y + radius * t1.sin())
                );
            }
        }
    }
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="{x0} {y0} {w} {h}"><rect x="{x0}" y="{y0}" width="{w}" height="{h}" fill="white"/><path d="{body}" fill="none" stroke="black" stroke-width="{stroke}"/></svg>"#,
        w * 10.0,
        h * 10.0
    );
    crate::see::picture(&crate::see::with_grid(&svg))
}

fn tracing(model: &mut Model, args: &Value) -> R {
    let (d, _) = drawing(args)?;
    let level = level(model, args.get("planta"))?;
    let report = archisim_export::dxf_read::add_to(
        model,
        ViewRef::Level(level),
        &d,
        archisim_core::Vec2::new(0.0, 0.0),
        0.1,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("Calco puesto en la planta: {}", report.describe()))
}

/// A line of the drawing along a direction: its offset across and its
/// span along.
#[derive(Debug, Clone, Copy)]
struct Run {
    c: f64,
    a: f64,
    b: f64,
}

/// A wall found: its axis and thickness.
#[derive(Debug, Clone, Copy)]
pub struct FoundWall {
    pub start: Point2,
    pub end: Point2,
    pub thickness: f64,
}

/// A cut in a found wall, to be a door or a window.
#[derive(Debug, Clone, Copy)]
pub struct FoundGap {
    pub wall: usize,
    pub along: f64,
    pub width: f64,
}

/// The walls of a set of lines: stacks of parallel lines within `min`..
/// `max` across, merged along their axis, ends taken to their corners.
pub fn find_walls(
    segs: &[(Point2, Point2)],
    min: f64,
    max: f64,
) -> (Vec<FoundWall>, Vec<FoundGap>) {
    // Lines by direction, in bins of a degree (0..180), measured in their
    // bin's frame: offset across and span along.
    let mut bins: BTreeMap<i64, Vec<Run>> = BTreeMap::new();
    for (p, q) in segs {
        let mut ang = (q.y - p.y).atan2(q.x - p.x).to_degrees();
        if ang < 0.0 {
            ang += 180.0;
        }
        let bin = (ang.round() as i64).rem_euclid(180);
        let t = (bin as f64).to_radians();
        let (u, n) = ((t.cos(), t.sin()), (-t.sin(), t.cos()));
        let (a, b) = (p.x * u.0 + p.y * u.1, q.x * u.0 + q.y * u.1);
        bins.entry(bin).or_default().push(Run {
            c: (p.x * n.0 + p.y * n.1 + q.x * n.0 + q.y * n.1) / 2.0,
            a: a.min(b),
            b: a.max(b),
        });
    }
    let mut raw: Vec<(i64, f64, f64, f64, f64)> = Vec::new(); // bin, c (axis), a, b, thickness
    for (bin, runs) in &mut bins {
        runs.sort_by(|x, y| x.c.total_cmp(&y.c));
        // Covered intervals of each run (already part of a wall).
        let mut covered: Vec<Vec<(f64, f64)>> = vec![Vec::new(); runs.len()];
        let mut pairs: Vec<(f64, usize, usize, f64, f64)> = Vec::new();
        for i in 0..runs.len() {
            for j in i + 1..runs.len() {
                let d = runs[j].c - runs[i].c;
                if d > max + 1e-9 {
                    break;
                }
                if d < min - 1e-9 {
                    continue;
                }
                let (a, b) = (runs[i].a.max(runs[j].a), runs[i].b.min(runs[j].b));
                if b - a >= 0.25_f64.max(d * 0.8) {
                    pairs.push((d, i, j, a, b));
                }
            }
        }
        // The widest stacks first: the inner lines of a layered wall are
        // then inside it, not walls of their own.
        pairs.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        let free = |cov: &Vec<(f64, f64)>, a: f64, b: f64| {
            let taken: f64 = cov
                .iter()
                .map(|(x, y)| (y.min(b) - x.max(a)).max(0.0))
                .sum();
            taken < (b - a) * 0.5
        };
        for (d, i, j, a, b) in pairs {
            if !free(&covered[i], a, b) || !free(&covered[j], a, b) {
                continue;
            }
            let (ci, cj) = (runs[i].c, runs[j].c);
            for (k, r) in runs.iter().enumerate() {
                if r.c >= ci - 1e-6 && r.c <= cj + 1e-6 {
                    covered[k].push((a, b));
                }
            }
            raw.push((*bin, (ci + cj) / 2.0, a, b, d));
        }
    }
    // Pieces of one wall along the same axis, joined; their gaps are cuts.
    raw.sort_by(|x, y| {
        x.0.cmp(&y.0)
            .then(x.1.total_cmp(&y.1))
            .then(x.2.total_cmp(&y.2))
    });
    let mut walls: Vec<(i64, f64, f64, f64, f64)> = Vec::new();
    let mut gaps: Vec<(usize, f64, f64)> = Vec::new(); // wall, from, to (along)
    for r in raw {
        let count = walls.len();
        if let Some(w) = walls.last_mut() {
            let same = w.0 == r.0 && (w.1 - r.1).abs() < 0.03 && (w.4 - r.4).abs() < 0.03;
            let gap = r.2 - w.3;
            if same && gap <= 3.0 {
                if gap >= 0.6 {
                    gaps.push((count - 1, w.3, r.2));
                }
                if gap < 0.6 && gap > 0.05 {
                    // A short break (a pilaster, a step): two walls.
                } else {
                    w.3 = w.3.max(r.3);
                    continue;
                }
            }
        }
        walls.push(r);
    }
    let mut out: Vec<FoundWall> = walls
        .iter()
        .map(|(bin, c, a, b, d)| {
            let t = (*bin as f64).to_radians();
            let (u, n) = ((t.cos(), t.sin()), (-t.sin(), t.cos()));
            let at = |s: f64| Point2::new(u.0 * s + n.0 * c, u.1 * s + n.1 * c);
            FoundWall {
                start: at(*a),
                end: at(*b),
                thickness: *d,
            }
        })
        .collect();
    // Ends to the corners: each end meets the axis of a crossing wall it
    // stops short of or runs past by up to a thickness.
    let originals = out.clone();
    for (i, w) in out.iter_mut().enumerate() {
        for start in [true, false] {
            let (p, q) = if start {
                (w.start, w.end)
            } else {
                (w.end, w.start)
            };
            let dir = archisim_core::Vec2::new(p.x - q.x, p.y - q.y);
            let len = (dir.x * dir.x + dir.y * dir.y).sqrt();
            if len < 1e-9 {
                continue;
            }
            let u = (dir.x / len, dir.y / len);
            let mut best: Option<(f64, Point2)> = None;
            for (j, o) in originals.iter().enumerate() {
                if i == j {
                    continue;
                }
                let v = (o.end.x - o.start.x, o.end.y - o.start.y);
                let lv = (v.0 * v.0 + v.1 * v.1).sqrt();
                let v = (v.0 / lv, v.1 / lv);
                let cross = u.0 * v.1 - u.1 * v.0;
                if cross.abs() < 0.34 {
                    continue; // nearly parallel
                }
                // p + u·s = o.start + v·t
                let w0 = (o.start.x - p.x, o.start.y - p.y);
                let s = (w0.0 * v.1 - w0.1 * v.0) / cross;
                let t = (w0.0 * u.1 - w0.1 * u.0) / cross;
                let reach = o.thickness.max(w.thickness) + 0.05;
                if s.abs() <= reach && t >= -reach && t <= lv + reach {
                    let x = Point2::new(p.x + u.0 * s, p.y + u.1 * s);
                    if best.is_none_or(|(b, _)| s.abs() < b) {
                        best = Some((s.abs(), x));
                    }
                }
            }
            if let Some((_, x)) = best {
                if start {
                    w.start = x;
                } else {
                    w.end = x;
                }
            }
        }
    }
    let found_gaps: Vec<FoundGap> = gaps
        .into_iter()
        .map(|(wi, from, to)| {
            // Along from the wall's (possibly moved) start.
            let (bin, c, a, _, _) = walls[wi];
            let t = (bin as f64).to_radians();
            let (u, n) = ((t.cos(), t.sin()), (-t.sin(), t.cos()));
            let mid = (from + to) / 2.0;
            let p = Point2::new(u.0 * mid + n.0 * c, u.1 * mid + n.1 * c);
            let _ = a;
            FoundGap {
                wall: wi,
                along: out[wi].start.distance(p),
                width: to - from,
            }
        })
        .collect();
    // Very short pieces go, and the cuts keep pointing at their walls.
    let mut index = Vec::with_capacity(out.len());
    let mut kept = Vec::new();
    for w in out {
        if w.start.distance(w.end) > 0.05 {
            index.push(Some(kept.len()));
            kept.push(w);
        } else {
            index.push(None);
        }
    }
    let found_gaps: Vec<FoundGap> = found_gaps
        .into_iter()
        .filter_map(|g: FoundGap| index[g.wall].map(|wall| FoundGap { wall, ..g }))
        .collect();
    (kept, found_gaps)
}

fn walls(model: &mut Model, args: &Value) -> R {
    let (d, _) = drawing(args)?;
    let level: LevelId = level(model, args.get("planta"))?;
    let (min, max) = (
        f(args, "grueso_min").unwrap_or(0.05),
        f(args, "grueso_max").unwrap_or(0.5),
    );
    let outside_from = f(args, "exterior_desde").unwrap_or(0.2);
    let height = f(args, "altura").unwrap_or(3.0);
    let (mut found, mut gaps) = find_walls(&segments(&d), min, max);
    // Facade walls with their exterior face (on the left) outwards: away
    // from the middle of the plan.
    if !found.is_empty() {
        let n = found.len() as f64;
        let cx = found
            .iter()
            .map(|w| (w.start.x + w.end.x) / 2.0)
            .sum::<f64>()
            / n;
        let cy = found
            .iter()
            .map(|w| (w.start.y + w.end.y) / 2.0)
            .sum::<f64>()
            / n;
        for (i, w) in found.iter_mut().enumerate() {
            if w.thickness < outside_from {
                continue;
            }
            let (dx, dy) = (w.end.x - w.start.x, w.end.y - w.start.y);
            let (mx, my) = (
                (w.start.x + w.end.x) / 2.0 - cx,
                (w.start.y + w.end.y) / 2.0 - cy,
            );
            // Left normal (−dy, dx).
            if -dy * mx + dx * my < 0.0 {
                std::mem::swap(&mut w.start, &mut w.end);
                let len = w.start.distance(w.end);
                for g in gaps.iter_mut().filter(|g| g.wall == i) {
                    g.along = len - g.along;
                }
            }
        }
    }
    if found.is_empty() {
        return Err("No he encontrado parejas de líneas paralelas a distancia de muro. Mira las capas con «leer_dxf» y pasa las de muros, o cambia «grueso_min»/«grueso_max».".into());
    }
    let types: Vec<(archisim_core::WallTypeId, f64, String)> = model
        .wall_types()
        .map(|t| (t.id, t.thickness(), t.name.clone()))
        .collect();
    if types.is_empty() {
        return Err("El proyecto no tiene tipos de muro.".into());
    }
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut ids = Vec::new();
    for w in &found {
        let t = types
            .iter()
            .min_by(|a, b| {
                (a.1 - w.thickness)
                    .abs()
                    .total_cmp(&(b.1 - w.thickness).abs())
            })
            .unwrap();
        *used
            .entry(format!(
                "{} ({} cm dibujado ≈ {} cm)",
                t.2,
                (w.thickness * 100.0).round(),
                (t.1 * 100.0).round()
            ))
            .or_default() += 1;
        let id = model
            .add_wall(NewWall {
                wall_type: t.0,
                level,
                start: w.start,
                end: w.end,
                reference: ReferenceLine::Center,
                height,
                base_offset: 0.0,
                bulge: 0.0,
                top: WallTop::Unconnected,
            })
            .map_err(|e| e.to_string())?;
        ids.push((id, w.thickness));
    }
    let mut placed = 0;
    let mut skipped = 0;
    if args.get("huecos").and_then(Value::as_bool).unwrap_or(true) {
        for g in &gaps {
            let Some(&(wall, thick)) = ids.get(g.wall) else {
                continue;
            };
            let door = thick < outside_from;
            let best = model
                .opening_types()
                .filter(|t| t.is_door() == door)
                .min_by(|a, b| {
                    (a.width - g.width)
                        .abs()
                        .total_cmp(&(b.width - g.width).abs())
                })
                .map(|t| t.id);
            let Some(opening_type) = best else { continue };
            let r = model.add_opening(NewOpening {
                opening_type,
                wall,
                along: g.along,
                sill: if door { 0.0 } else { 0.9 },
                opens_to: WallSide::Interior,
                hand: Hand::Left,
                setback: None,
            });
            if r.is_ok() {
                placed += 1;
            } else {
                skipped += 1;
            }
        }
    }
    let mut s = format!(
        "{} muros levantados a {} m de alto:\n",
        ids.len(),
        m(height)
    );
    for (k, n) in used {
        s += &format!("- {n} × {k}\n");
    }
    s += &format!("{placed} puertas y ventanas en los cortes");
    if skipped > 0 {
        s += &format!(" ({skipped} cortes no cabían)");
    }
    s += ". Mira el resultado con «ver» y corrige lo que haga falta (tipos con «cambiar_tipo», muros sobrantes con «borrar»).";
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(Point2, Point2)> {
        let p = |x, y| Point2::new(x, y);
        vec![
            (p(x0, y0), p(x1, y0)),
            (p(x1, y0), p(x1, y1)),
            (p(x1, y1), p(x0, y1)),
            (p(x0, y1), p(x0, y0)),
        ]
    }

    /// A room of 6 × 4 m drawn with 30 cm walls (two rectangles), a 10 cm
    /// partition across it, and a 1,2 m window cut in the south wall.
    #[test]
    fn the_walls_of_a_drawn_plan() {
        let mut segs = rect(0.0, 0.0, 6.0, 4.0);
        // Inside face, with the window's cut in the south wall (x 2..3.2).
        let p = |x, y| Point2::new(x, y);
        segs.extend([
            (p(0.3, 0.3), p(2.0, 0.3)),
            (p(3.2, 0.3), p(5.7, 0.3)),
            (p(5.7, 0.3), p(5.7, 3.7)),
            (p(5.7, 3.7), p(0.3, 3.7)),
            (p(0.3, 3.7), p(0.3, 0.3)),
        ]);
        // The outside face cut too.
        segs.retain(|(a, b)| !(a.y == 0.0 && b.y == 0.0));
        segs.extend([(p(0.0, 0.0), p(2.0, 0.0)), (p(3.2, 0.0), p(6.0, 0.0))]);
        // A partition at x = 3.
        segs.extend([(p(2.95, 0.3), p(2.95, 3.7)), (p(3.05, 0.3), p(3.05, 3.7))]);
        let (walls, gaps) = find_walls(&segs, 0.05, 0.5);
        assert_eq!(walls.len(), 5, "{walls:#?}");
        let thick: Vec<f64> = walls
            .iter()
            .map(|w| (w.thickness * 100.0).round())
            .collect();
        assert_eq!(thick.iter().filter(|t| **t == 30.0).count(), 4, "{thick:?}");
        assert_eq!(thick.iter().filter(|t| **t == 10.0).count(), 1);
        // The facade walls meet at their axes' corners.
        for c in [p(0.15, 0.15), p(5.85, 0.15), p(5.85, 3.85), p(0.15, 3.85)] {
            let ends = walls
                .iter()
                .flat_map(|w| [w.start, w.end])
                .filter(|q| q.distance(c) < 1e-6)
                .count();
            assert_eq!(ends, 2, "corner {c:?}: {walls:#?}");
        }
        assert_eq!(gaps.len(), 1);
        assert!((gaps[0].width - 1.2).abs() < 1e-6);
    }
}
