//! The 2D library (Biblioteca 2D): plan symbols drawn by AD5 — furniture,
//! sanitary ware, kitchens, tableware, people, pets, plants and vehicles,
//! 464 drawings in eleven rooms — brought from sheets of drawings by
//! `scripts/biblioteca_2d.py` (`docs/BIBLIOTECA_2D.md`).
//!
//! Each symbol is real-sized, with a white mask under its lines that hides
//! the floor, and two pens (outline and detail). It is offered two ways:
//! as an object type of its own (families «Símbolo 2D», «Figura 2D» and
//! «Vehículo 2D»: the symbol in plan, a plain box in 3D) and as the plan
//! drawing of any other object type.
//!
//! In the data, what stands against a wall has the wall at `y` = 0, as the
//! object families do.

use archisim_core::{
    FamilyId, Hatch, HatchPattern, Model, ModelError, ObjectTypeId, ParamScope, PlanSymbol, Point2,
    Polyline, Shape, SymbolItem, Value,
};

const DATA: &str = include_str!("../biblioteca2d/biblioteca_2d.txt");

/// The gallery category of the 2D library.
pub const CATEGORY: &str = "Simbología 2D";

/// Line weights of the two pens, paper millimetres.
const OUTLINE_PEN: f64 = 0.18;
const DETAIL_PEN: f64 = 0.09;
const INK: [u8; 3] = [26, 26, 26];
const MASK: [u8; 3] = [255, 255, 255];

/// Where a symbol goes in the drawing order: furniture under the things
/// of daily life, these under people and pets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Furniture,
    Objects,
    People,
}

/// One drawing of the library.
#[derive(Debug, Clone)]
pub struct Symbol2d {
    /// Its code: sheet and number (`3C-07`, `5A-01`, conjuntos `3C-C2`).
    pub id: &'static str,
    /// Its name, unique in the library and apart from ArchiSim's own types.
    pub name: String,
    /// The room it belongs to (`Comedor`, `Personas`…): its folder.
    pub room: &'static str,
    pub layer: Layer,
    /// It stands against a wall (at `y` = 0).
    pub wall: bool,
    /// Size in plan and height of its box in 3D, metres.
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    /// White outlines under the lines (metres, centred on the box).
    masks: Vec<Vec<Point2>>,
    /// Lines: outline pen or detail pen, closed, points.
    lines: Vec<(bool, bool, Vec<Point2>)>,
}

/// Every drawing of the library, in the order of the sheets.
pub fn symbols() -> &'static [Symbol2d] {
    static ALL: std::sync::OnceLock<Vec<Symbol2d>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| parse(DATA))
}

/// A drawing by its name.
pub fn find(name: &str) -> Option<&'static Symbol2d> {
    symbols().iter().find(|s| s.name == name)
}

/// The rooms, in the order of the library, with their drawings.
pub fn rooms() -> Vec<(&'static str, Vec<&'static Symbol2d>)> {
    let mut out: Vec<(&'static str, Vec<&'static Symbol2d>)> = Vec::new();
    for s in symbols() {
        match out.iter_mut().find(|(r, _)| *r == s.room) {
            Some((_, v)) => v.push(s),
            None => out.push((s.room, vec![s])),
        }
    }
    out
}

/// A point list `x,y;dx,dy;…` in tenths of a millimetre.
fn points(text: &str) -> Vec<Point2> {
    let (mut x, mut y) = (0i64, 0i64);
    let mut out = Vec::new();
    for (i, pair) in text.split(';').enumerate() {
        let Some((a, b)) = pair.split_once(',') else {
            continue;
        };
        let (Ok(a), Ok(b)) = (a.trim().parse::<i64>(), b.trim().parse::<i64>()) else {
            continue;
        };
        if i == 0 {
            (x, y) = (a, b);
        } else {
            x += a;
            y += b;
        }
        out.push(Point2::new(x as f64 / 10_000.0, y as f64 / 10_000.0));
    }
    out
}

fn parse(data: &'static str) -> Vec<Symbol2d> {
    let taken: std::collections::HashSet<&str> = crate::OBJECT_CATALOGUE
        .iter()
        .map(|e| e.0)
        .chain(crate::flora::FLORA_CATALOGUE.iter().map(|e| e.name))
        .collect();
    let mut names = std::collections::HashSet::new();
    let mut out: Vec<Symbol2d> = Vec::new();
    for line in data.lines() {
        let mut f = line.split('|');
        match f.next() {
            Some("S") => {
                let v: Vec<&'static str> = f.collect();
                if v.len() < 8 {
                    continue;
                }
                let num = |s: &str| s.parse::<f64>().unwrap_or(0.5);
                let mut name = v[1].to_string();
                if taken.contains(name.as_str()) || names.contains(&name) {
                    name = format!("{name} · {}", v[0]);
                }
                names.insert(name.clone());
                out.push(Symbol2d {
                    id: v[0],
                    name,
                    room: v[2],
                    layer: match v[3] {
                        "personas" => Layer::People,
                        "objetos" => Layer::Objects,
                        _ => Layer::Furniture,
                    },
                    wall: v[4] == "1",
                    width: num(v[5]),
                    depth: num(v[6]),
                    height: num(v[7]),
                    masks: Vec::new(),
                    lines: Vec::new(),
                });
            }
            Some("M") => {
                if let (Some(s), Some(p)) = (out.last_mut(), f.next()) {
                    s.masks.push(points(p));
                }
            }
            Some(k @ ("C" | "D")) => {
                let closed = f.next() == Some("1");
                if let (Some(s), Some(p)) = (out.last_mut(), f.next()) {
                    s.lines.push((k == "C", closed, points(p)));
                }
            }
            _ => {}
        }
    }
    out
}

impl Symbol2d {
    /// It is a vehicle (its own family, for IFC).
    pub fn is_vehicle(&self) -> bool {
        self.room == "Vehículos"
    }

    /// Its plan drawing: stretched to the type's size (fitted in a square
    /// of side 1) or at its own size, in metres.
    pub fn plan_symbol(&self, fit: bool) -> PlanSymbol {
        self.drawn(fit, false)
    }

    /// Its plan drawing, turned a quarter clockwise if `turned`.
    fn drawn(&self, fit: bool, turned: bool) -> PlanSymbol {
        let k = if fit {
            1.0 / self.width.max(self.depth).max(1e-6)
        } else {
            1.0
        };
        let scaled = |pts: &[Point2]| -> Vec<Point2> {
            pts.iter()
                .map(|p| {
                    if turned {
                        Point2::new(p.y * k, -p.x * k)
                    } else {
                        Point2::new(p.x * k, p.y * k)
                    }
                })
                .collect()
        };
        let mut items = Vec::new();
        for m in &self.masks {
            items.push(SymbolItem {
                shape: Shape::Hatch(Hatch {
                    loops: vec![Polyline::straight(scaled(m), true)],
                    pattern: HatchPattern::Solid,
                    scale: 1.0,
                    angle: 0.0,
                    background: None,
                    opacity: 1.0,
                }),
                color: Some(MASK),
                weight: None,
            });
        }
        for (outline, closed, pts) in &self.lines {
            items.push(SymbolItem {
                shape: Shape::Polyline(Polyline::straight(scaled(pts), *closed)),
                color: Some(INK),
                weight: Some(if *outline { OUTLINE_PEN } else { DETAIL_PEN }),
            });
        }
        PlanSymbol {
            source: format!("Biblioteca 2D · {} · {}", self.id, self.name),
            fit,
            items,
        }
    }
}

/// The families of the library's types: the symbol in plan and a box in
/// 3D (`height` high; people and pets lie flat on the floor).
const SYMBOL_FAMILY: &str = r#"family "Símbolo 2D"
  category furniture
  host none
  version 1
  description "Dibujo en planta de la Biblioteca 2D; en 3D, su caja"
  folder "Simbología 2D"

type_params
  section "Dimensiones"
    width  length = 1.00 range 0.01..8.00 label "Ancho"
    depth  length = 1.00 range 0.01..8.00 label "Fondo"
    height length = 0.75 range 0.001..4.00 label "Altura en 3D"
  section "Materiales"
    mat material = "Figura" label "Caja en 3D"

body
  box (-width / 2, 0, 0) to (width / 2, depth, height) material mat

plan 1:50
  polygon (-width / 2, 0) (width / 2, 0) (width / 2, depth) (-width / 2, depth) pen view

outputs
  ifc_class = "IfcFurniture"
  ifc_type = "USERDEFINED"
"#;

const FIGURE_FAMILY: &str = r#"family "Figura 2D"
  category people
  host none
  version 1
  description "Persona o mascota dibujada en planta (Biblioteca 2D); en 3D, una lámina en el suelo"
  folder "Simbología 2D"

type_params
  section "Dimensiones"
    width  length = 0.60 range 0.01..4.00 label "Ancho"
    depth  length = 0.60 range 0.01..4.00 label "Fondo"
    height length = 0.01 range 0.001..2.20 label "Altura en 3D"
  section "Materiales"
    mat material = "Figura" label "Lámina en 3D"

body
  box (-width / 2, 0, 0) to (width / 2, depth, height) material mat

plan 1:50
  polygon (-width / 2, 0) (width / 2, 0) (width / 2, depth) (-width / 2, depth) pen view

outputs
  ifc_class = "IfcBuildingElementProxy"
  ifc_type = "USERDEFINED"
"#;

const VEHICLE_FAMILY: &str = r#"family "Vehículo 2D"
  category vehicle
  host none
  version 1
  description "Vehículo dibujado en planta (Biblioteca 2D); en 3D, su caja"
  folder "Simbología 2D"

type_params
  section "Dimensiones"
    width  length = 4.30 range 0.20..8.00 label "Largo"
    depth  length = 1.80 range 0.20..8.00 label "Ancho"
    height length = 1.50 range 0.001..4.00 label "Altura en 3D"
  section "Materiales"
    mat material = "Figura" label "Caja en 3D"

body
  box (-width / 2, 0, 0) to (width / 2, depth, height) material mat

plan 1:50
  polygon (-width / 2, 0) (width / 2, 0) (width / 2, depth) (-width / 2, depth) pen view

outputs
  ifc_class = "IfcVehicle"
  ifc_type = "USERDEFINED"
"#;

/// The names of the library's families.
pub const FAMILIES: [&str; 3] = ["Símbolo 2D", "Figura 2D", "Vehículo 2D"];

/// Whether an object type's family is one of the library's.
pub fn is_symbol_family(name: &str) -> bool {
    FAMILIES.contains(&name)
}

/// The family of a drawing, added to the project if it lacks it.
fn family_for(m: &mut Model, s: &Symbol2d) -> Result<FamilyId, ModelError> {
    let source = if s.is_vehicle() {
        VEHICLE_FAMILY
    } else if s.layer == Layer::People {
        FIGURE_FAMILY
    } else {
        SYMBOL_FAMILY
    };
    let name = source
        .lines()
        .next()
        .and_then(|l| l.split('"').nth(1))
        .unwrap_or_default();
    if let Some(f) = m.family_by_name(name) {
        return Ok(f.id);
    }
    crate::object_materials(m);
    m.add_family(source)
}

/// Adds a drawing as an object type of its own (its plan symbol stretched
/// to its size), or gives back the one the project has.
pub fn add_symbol_type(m: &mut Model, s: &Symbol2d) -> Result<ObjectTypeId, ModelError> {
    if let Some(t) = m.object_types().find(|t| t.name == s.name) {
        return Ok(t.id);
    }
    let f = family_for(m, s)?;
    let mut values = m.family_defaults(f, ParamScope::Type)?;
    // A vehicle's family is drawn along `x`: its length is the long side.
    let (w, d) = if s.is_vehicle() && s.depth > s.width {
        (s.depth, s.width)
    } else {
        (s.width, s.depth)
    };
    values.insert("width".into(), Value::Number(w.max(0.01)));
    values.insert("depth".into(), Value::Number(d.max(0.01)));
    values.insert("height".into(), Value::Number(s.height.max(0.001)));
    let t = m.add_object_type(s.name.clone(), f, values)?;
    // A vehicle drawn lengthwise is turned to lie along its type's length.
    let symbol = s.drawn(true, s.is_vehicle() && s.depth > s.width);
    m.set_object_type_symbol(t, Some(symbol))?;
    Ok(t)
}

/// A model with every drawing of the library as an object type, for the
/// gallery's pictures.
pub fn symbol_library() -> Model {
    let mut m = Model::new("Biblioteca 2D");
    m.add_level("Planta baja", 0.0);
    for s in symbols() {
        // A drawing that cannot be a type (it should not happen) is left
        // out of the gallery rather than stopping it.
        let _ = add_symbol_type(&mut m, s);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_reads_whole() {
        let all = symbols();
        assert_eq!(all.len(), 464);
        let names: std::collections::HashSet<&str> = all.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), all.len(), "names are unique");
        for s in all {
            assert!(!s.masks.is_empty(), "{} has its mask", s.id);
            assert!(!s.lines.is_empty(), "{} has lines", s.id);
            assert!(s.width > 0.0 && s.depth > 0.0, "{}", s.id);
            // Centred on its box.
            let pts: Vec<&Point2> = s.lines.iter().flat_map(|l| l.2.iter()).collect();
            let max_x = pts.iter().map(|p| p.x).fold(f64::MIN, f64::max);
            let min_x = pts.iter().map(|p| p.x).fold(f64::MAX, f64::min);
            assert!((max_x + min_x).abs() < 0.05, "{} centred", s.id);
        }
        let bed = all.iter().find(|s| s.id == "5A-01").unwrap();
        assert!(bed.name.starts_with("Cama doble"), "{}", bed.name);
        assert!(bed.wall && (bed.depth - 2.1).abs() < 0.05, "{bed:?}");
        assert!(rooms().len() >= 11);
    }

    #[test]
    fn every_drawing_becomes_a_type_with_its_box() {
        let m = symbol_library();
        assert_eq!(m.object_types().count(), symbols().len());
        for s in symbols() {
            let t = m.object_types().find(|t| t.name == s.name).unwrap();
            assert!(t.symbol.is_some());
            let (lo, hi) = m.object_type_box(t.id).unwrap();
            let long = (hi[0] - lo[0]).max(hi[1] - lo[1]);
            assert!(
                (long - s.width.max(s.depth)).abs() < 0.01,
                "{}: {long} for {}",
                s.id,
                s.width.max(s.depth)
            );
        }
    }

    #[test]
    fn a_library_name_loads_its_drawing() {
        let mut m = crate::new_project("Prueba");
        let s = &symbols()[0];
        let t = crate::add_object_entry(&mut m, &s.name).unwrap();
        assert!(m.object_type(t).unwrap().symbol.is_some());
    }
}
