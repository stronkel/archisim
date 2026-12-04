//! Prueba de la Biblioteca 2D: lee cada DXF de una carpeta «Símbolos de
//! planta» como lo hace ArchiSim y pone unos cuantos símbolos en una planta
//! sobre un pavimento rayado, para ver que su máscara lo tapa.
//!
//! cargo run -p archisim-export --example biblioteca_2d -- <carpeta> <salida.svg>
//!
//! Con `--interna` en lugar de la carpeta, coloca como objetos unos
//! cuantos dibujos de la Biblioteca 2D que lleva ArchiSim; con
//! `--estirados`, muebles del catálogo con su dibujo a su medida y
//! estirados (los extremos guardan su tamaño).

use archisim_core::{
    DrawLayer, Hatch, HatchPattern, LineStyle, NewDraft, NewObject, ParamScope, Point2, Polyline,
    Shape, Value, ViewRef,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("carpeta");
    let out = args.next().expect("salida.svg");
    if dir == "--interna" {
        return builtin(&out);
    }
    if dir == "--estirados" {
        return stretched(&out);
    }
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "dxf"))
        .collect();
    files.sort();
    let mut picked = Vec::new();
    let mut total = 0;
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let bytes = std::fs::read(f).unwrap();
        let syms = archisim_export::symbol::symbols_from_dxf(&bytes, &name, true)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let masks = syms
            .iter()
            .filter(|s| {
                s.symbol
                    .items
                    .iter()
                    .any(|i| matches!(i.shape, Shape::Hatch(_)))
            })
            .count();
        let unit = archisim_export::dxf_read::read(&bytes).unwrap().unit;
        println!(
            "{name}: {} símbolos ({} con máscara), unidad {unit} m, mayor {:.2} m",
            syms.len(),
            masks,
            syms.iter().map(|s| s.size).fold(0.0, f64::max)
        );
        total += syms.len();
        for s in syms {
            let size = s.size;
            if (0.45..=2.6).contains(&size) && picked.len() < 24 {
                picked.push((s.symbol, size));
            }
        }
    }
    println!("{total} símbolos en {} ficheros", files.len());

    let mut m = archisim_library::new_project("Biblioteca 2D");
    let level = m.levels()[0].id;
    let layer = m
        .add_draw_layer(DrawLayer::new(
            "Pavimento",
            [150, 120, 90],
            0.09,
            LineStyle::Continuous,
        ))
        .unwrap();
    let floor = Polyline::straight(
        vec![
            Point2::new(-0.5, -0.5),
            Point2::new(18.5, -0.5),
            Point2::new(18.5, 12.5),
            Point2::new(-0.5, 12.5),
        ],
        true,
    );
    m.add_draft(NewDraft::new(
        ViewRef::Level(level),
        layer,
        Shape::Hatch(Hatch {
            loops: vec![floor],
            pattern: HatchPattern::Diagonal,
            scale: 1.0,
            angle: 0.0,
            background: None,
            opacity: 1.0,
        }),
    ))
    .unwrap();
    let family = m.system_family("Alfombra").unwrap();
    for (i, (sym, size)) in picked.into_iter().enumerate() {
        // The symbol's own proportions, from its items fitted to a side of 1.
        let pts: Vec<Point2> = sym
            .items
            .iter()
            .flat_map(|it| match &it.shape {
                Shape::Polyline(p) => p.points.clone(),
                Shape::Hatch(h) => h.loops.iter().flat_map(|l| l.points.clone()).collect(),
                _ => Vec::new(),
            })
            .collect();
        let (mut lo, mut hi) = (pts[0], pts[0]);
        for p in &pts {
            lo = Point2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = Point2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        let (w, d) = ((hi.x - lo.x) * size, (hi.y - lo.y) * size);
        let mut values = m.family_defaults(family, ParamScope::Type).unwrap();
        values.insert("width".into(), Value::Number(w.max(0.4)));
        values.insert("depth".into(), Value::Number(d.max(0.4)));
        let t = m
            .add_object_type(format!("Símbolo {i}"), family, values)
            .unwrap();
        m.set_object_type_symbol(t, Some(sym)).unwrap();
        let (col, row) = (i % 6, i / 6);
        m.add_object(NewObject {
            level,
            object_type: t,
            position: Point2::new(1.5 + col as f64 * 3.0, 1.0 + row as f64 * 3.0),
            rotation: 0.0,
            base_offset: 0.0,
        })
        .unwrap();
    }
    let options = archisim_plan::PlanOptions {
        scale: 50.0,
        ..Default::default()
    };
    std::fs::write(&out, archisim_plan::render_plan(&m, level, &options)).unwrap();
    println!("planta en {out}");
}

/// Some drawings of ArchiSim's own 2D library, placed as objects of their
/// own types on a striped floor: a bedroom, a dining table and people.
fn builtin(out: &str) {
    use archisim_library::symbols2d;
    let mut m = archisim_library::new_project("Biblioteca 2D");
    let level = m.levels()[0].id;
    let layer = m
        .add_draw_layer(DrawLayer::new(
            "Pavimento",
            [150, 120, 90],
            0.09,
            LineStyle::Continuous,
        ))
        .unwrap();
    let floor = Polyline::straight(
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(9.0, 0.0),
            Point2::new(9.0, 6.0),
            Point2::new(0.0, 6.0),
        ],
        true,
    );
    m.add_draft(NewDraft::new(
        ViewRef::Level(level),
        layer,
        Shape::Hatch(Hatch {
            loops: vec![floor],
            pattern: HatchPattern::Grid,
            scale: 1.0,
            angle: 0.0,
            background: None,
            opacity: 1.0,
        }),
    ))
    .unwrap();
    let place = |m: &mut archisim_core::Model, id: &str, x: f64, y: f64, turn: f64, on: f64| {
        let s = symbols2d::symbols().iter().find(|s| s.id == id).unwrap();
        let t = archisim_library::add_object_entry(m, &s.name).unwrap();
        m.add_object(NewObject {
            level,
            object_type: t,
            position: Point2::new(x, y),
            rotation: turn,
            base_offset: on,
        })
        .unwrap();
    };
    // A bed against the wall at y = 6 (turned to face it), nightstands.
    let half = std::f64::consts::PI;
    place(&mut m, "5E-C-01", 2.0, 6.0, half, 0.0);
    place(&mut m, "5B-C-02", 0.6, 5.75, half, 0.0);
    place(&mut m, "5B-C-03", 3.4, 5.75, half, 0.0);
    place(&mut m, "2B-C-03", 2.0, 2.2, 0.0, 0.0);
    // A dining table with chairs, plates and people.
    place(&mut m, "3A-01", 6.5, 2.5, 0.0, 0.0);
    place(&mut m, "3C-C2", 6.0, 2.9, 0.0, 0.75);
    place(&mut m, "3D-AC-01", 6.0, 3.6, 0.0, 0.0);
    place(&mut m, "7A-02", 4.5, 1.0, 0.0, 0.0);
    place(&mut m, "8A-01", 8.2, 1.0, 0.0, 0.0);
    place(&mut m, "8B-01", 8.3, 5.3, 0.0, 0.0);
    let options = archisim_plan::PlanOptions {
        scale: 50.0,
        ..Default::default()
    };
    std::fs::write(out, archisim_plan::render_plan(&m, level, &options)).unwrap();
    println!("planta en {out}");
}

/// Catalogue furniture drawn with the 2D library, at its size and
/// stretched: each row, the type as it comes and then wider.
fn stretched(out: &str) {
    let mut m = archisim_library::new_project("Estirados");
    let level = m.levels()[0].id;
    let rows: [(&str, &[f64]); 6] = [
        ("Sofá de 3 plazas", &[2.0, 3.2, 1.4]),
        ("Cama doble 150×200", &[1.5, 1.8, 2.0]),
        ("Aparador 160", &[1.6, 2.6]),
        ("Mueble TV 180", &[1.8, 3.0]),
        ("Bañera 170×70", &[1.7, 1.4]),
        ("Lavabo con mueble 80", &[0.8, 1.6]),
    ];
    let mut y = 0.0;
    for (name, widths) in rows {
        let t = archisim_library::add_object_entry(&mut m, name).unwrap();
        let ty = m.object_type(t).unwrap().clone();
        let mut x = 0.0;
        for (i, w) in widths.iter().enumerate() {
            let t = if i == 0 {
                t
            } else {
                let mut values = ty.values.clone();
                values.insert("width".into(), Value::Number(*w));
                let n = m
                    .add_object_type(format!("{name} · {w}"), ty.family, values)
                    .unwrap();
                m.set_object_type_symbol(n, ty.symbol.clone()).unwrap();
                n
            };
            m.add_object(NewObject {
                level,
                object_type: t,
                position: Point2::new(x + w / 2.0, y),
                rotation: 0.0,
                base_offset: 0.0,
            })
            .unwrap();
            x += w + 0.8;
        }
        let deep = m.object_type_box(t).map_or(1.0, |(lo, hi)| hi[1] - lo[1]);
        y += deep + 0.8;
    }
    let options = archisim_plan::PlanOptions {
        scale: 50.0,
        ..Default::default()
    };
    std::fs::write(out, archisim_plan::render_plan(&m, level, &options)).unwrap();
    println!("planta en {out}");
}
