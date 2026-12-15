//! «ver»: the project as a picture for a model to look at — a plan, a
//! section or elevation, or an axonometric — drawn by the same code as the
//! drawings, so what the model sees is what the architect prints.

use archisim_core::{Axo, Model};
use archisim_plan::PlanOptions;
use serde_json::{json, Value};

use crate::{f, find, level, Picture};

/// The longest side of the pictures, in pixels: enough to read a plan at
/// 1:100, small enough for a model's turn.
pub const LONG_SIDE: f64 = 1568.0;

pub fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "vista": {"type": "string", "enum": ["planta", "seccion", "3d"]},
            "planta": {"type": ["string", "integer"], "description": "La planta (para «planta»); por defecto, la primera"},
            "seccion": {"type": ["string", "integer"], "description": "La sección o alzado (nombre o id)"},
            "escala": {"type": "number", "description": "Denominador de la escala, 50 o 100 (por defecto 100)"},
            "giro": {"type": "number", "description": "En 3D: desde dónde se mira, en grados (por defecto -55, desde el sureste)"},
        },
        "required": ["vista"],
    })
}

/// Rasterises a drawing to fit `LONG_SIDE`.
pub fn picture(svg: &str) -> Result<Picture, String> {
    let (w, h) = archisim_export::paths::paper_mm(svg).unwrap_or((420.0, 297.0));
    let side = w.max(h).max(1.0);
    let dpi = (LONG_SIDE / (side / 25.4)).clamp(10.0, 600.0);
    archisim_export::png::png(svg, dpi).map(Picture::png)
}

/// A plan's drawing with a grid of coordinates over it (red, labelled in
/// metres at its edges), so that a model can read positions off the
/// picture: the plan's viewBox is in metres with y flipped.
pub fn with_grid(svg: &str) -> String {
    let Some(vb) = svg
        .split("viewBox=\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .map(|v| {
            v.split_whitespace()
                .filter_map(|n| n.parse::<f64>().ok())
                .collect::<Vec<_>>()
        })
        .filter(|v| v.len() == 4)
    else {
        return svg.to_string();
    };
    let (x0, y0, w, h) = (vb[0], vb[1], vb[2], vb[3]);
    let span = w.max(h);
    let step = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]
        .into_iter()
        .find(|s| span / s <= 25.0)
        .unwrap_or(200.0);
    let text_h = span / 90.0;
    let mut g = format!(
        r##"<g stroke="#d33" stroke-width="{}" stroke-opacity="0.45" fill="none">"##,
        span / 1500.0
    );
    let mut labels = String::new();
    let mut x = (x0 / step).ceil() * step;
    while x <= x0 + w {
        g += &format!(r#"<path d="M{x},{y0} L{x},{}"/>"#, y0 + h);
        let at = archisim_core::Point2::new(x + text_h * 0.3, -(y0 + h) + text_h * 0.4);
        labels += &archisim_plan::lettering::text_path(
            &format!("{}", x + 0.0),
            at,
            archisim_core::Point2::new(1.0, 0.0),
            text_h,
            archisim_plan::lettering::Align::Left,
        );
        labels.push(' ');
        x += step;
    }
    // Rows: model y is −svg y.
    let mut y = (-(y0 + h) / step).ceil() * step;
    while y <= -y0 {
        g += &format!(r#"<path d="M{x0},{} L{},{}"/>"#, -y, x0 + w, -y);
        let at = archisim_core::Point2::new(x0 + text_h * 0.3, y + text_h * 0.3);
        labels += &archisim_plan::lettering::text_path(
            &format!("{}", y + 0.0),
            at,
            archisim_core::Point2::new(1.0, 0.0),
            text_h,
            archisim_plan::lettering::Align::Left,
        );
        labels.push(' ');
        y += step;
    }
    g += "</g>";
    g += &format!(
        r#"<path d="{labels}" {}/>"#,
        archisim_plan::lettering::paint(text_h, "#c22")
    );
    match svg.rfind("</svg>") {
        Some(i) => format!("{}{g}{}", &svg[..i], &svg[i..]),
        None => svg.to_string(),
    }
}

/// The picture asked for and a line saying what it is.
pub fn see(model: &Model, args: &Value) -> Result<(String, Picture), String> {
    let scale = f(args, "escala").unwrap_or(100.0);
    match args
        .get("vista")
        .and_then(Value::as_str)
        .unwrap_or("planta")
    {
        "seccion" | "sección" | "alzado" => {
            let items: Vec<_> = model
                .sections()
                .map(|s| (s.id, s.id.0, s.name.clone()))
                .collect();
            let id = match args.get("seccion").filter(|v| !v.is_null()) {
                Some(v) => find(Some(v), &items, "sección")?,
                None => items
                    .first()
                    .map(|i| i.0)
                    .ok_or("No hay secciones: crea una con «crear_seccion».")?,
            };
            let s = model.section(id).ok_or("No hay esa sección.")?;
            let d = archisim_plan::section::section_drawing(model, s);
            let o = PlanOptions {
                scale,
                ..PlanOptions::default()
            };
            let svg = archisim_plan::section::render_section(model, &d, &o);
            Ok((
                format!("{} a 1:{scale}. Con las cotas de las plantas.", s.title()),
                picture(&svg)?,
            ))
        }
        "3d" | "axonometria" => {
            let axo = Axo {
                yaw: f(args, "giro").unwrap_or(-55.0).to_radians(),
                pitch: 30.0f64.to_radians(),
            };
            let d = archisim_plan::axo::axo_drawing(
                model,
                &axo,
                archisim_core::ViewStyle::default().focus,
            );
            let (lo, hi) = archisim_plan::axo::axo_extent(model, &axo, scale);
            let svg = archisim_plan::axo::render_axo(&d, (lo, hi), scale);
            // Its paper size, which the drawing leaves to the sheet.
            let (w, h) = (
                (hi.x - lo.x) * 1000.0 / scale,
                (hi.y - lo.y) * 1000.0 / scale,
            );
            let svg = svg.replacen(
                "<svg ",
                &format!(r#"<svg width="{w:.2}mm" height="{h:.2}mm" "#),
                1,
            );
            let svg = svg.replacen(
                "<g class=\"axo\"",
                &format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="white"/><g class="axo""#,
                    lo.x,
                    -hi.y,
                    hi.x - lo.x,
                    hi.y - lo.y
                ),
                1,
            );
            Ok((
                format!("Axonometría desde {}°.", f(args, "giro").unwrap_or(-55.0)),
                picture(&svg)?,
            ))
        }
        _ => {
            let l = match args.get("planta").filter(|v| !v.is_null()) {
                Some(v) => level(model, Some(v))?,
                None => model
                    .levels()
                    .first()
                    .map(|l| l.id)
                    .ok_or("No hay plantas.")?,
            };
            let o = PlanOptions {
                scale,
                ..PlanOptions::default()
            };
            let svg = with_grid(&archisim_plan::render_plan(model, l, &o));
            let name = model.level(l).map_or(String::new(), |l| l.name.clone());
            Ok((
                format!("Planta «{name}» a 1:{scale}, con una rejilla de coordenadas en metros (x hacia la derecha, y hacia arriba)."),
                picture(&svg)?,
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_the_section_and_the_3d_as_pictures() {
        let mut m = archisim_library::new_project("Prueba");
        let wall = m.wall_types().next().unwrap().name.clone();
        let level = m.levels()[0].name.clone();
        for (a, b) in [
            ([0.0, 0.0], [6.0, 0.0]),
            ([6.0, 0.0], [6.0, 4.0]),
            ([6.0, 4.0], [0.0, 4.0]),
            ([0.0, 4.0], [0.0, 0.0]),
        ] {
            let r = crate::call(
                &mut m,
                "crear_muro",
                &json!({"tipo": wall, "planta": level, "desde": a, "hasta": b}),
            );
            assert!(!r.error, "{}", r.text);
        }
        let r = crate::call(
            &mut m,
            "crear_seccion",
            &json!({"nombre": "A", "desde": [-1, 2], "hasta": [7, 2]}),
        );
        assert!(!r.error, "{}", r.text);
        for vista in ["planta", "seccion", "3d"] {
            let r = crate::call(&mut m, "ver", &json!({"vista": vista}));
            assert!(!r.error, "{vista}: {}", r.text);
            let p = &r.images[0];
            assert!(p.data.starts_with(b"\x89PNG"), "{vista}");
            if let Ok(dir) = std::env::var("ARCHISIM_VER_OUT") {
                std::fs::write(format!("{dir}/ver-{vista}.png"), &p.data).unwrap();
            }
        }
    }
}
