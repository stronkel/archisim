//! The 2D library (Biblioteca 2D): plan symbols drawn by AD5 — furniture,
//! sanitary ware, kitchens, tableware, people, pets, plants and vehicles,
//! 888 drawings in twenty rooms — brought from sheets of drawings by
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
    library_symbol, FamilyId, Model, ModelError, ObjectTypeId, ParamScope, PlanSymbol, Value,
};
pub use archisim_symbols::{Drawing, Layer};

/// The gallery category of the 2D library.
pub const CATEGORY: &str = "Simbología 2D";

/// One drawing of the library, as ArchiSim offers it.
#[derive(Debug, Clone)]
pub struct Symbol2d {
    /// Its code: sheet and number (`3C-07`, `5A-01`, conjuntos `3C-C2`).
    pub id: &'static str,
    /// Its name, unique in the library and apart from ArchiSim's own types.
    pub name: String,
    /// The room it belongs to (`Comedor`, `Personas`…): its folder.
    pub room: &'static str,
    pub layer: Layer,
    /// It stands against a wall (at the lowest `y`).
    pub wall: bool,
    /// Size in plan and height of its box in 3D, metres (as it faces).
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub drawing: &'static Drawing,
}

/// Every drawing of the library, in the order of the sheets.
pub fn symbols() -> &'static [Symbol2d] {
    static ALL: std::sync::OnceLock<Vec<Symbol2d>> = std::sync::OnceLock::new();
    ALL.get_or_init(named)
}

/// A drawing by its name.
pub fn find(name: &str) -> Option<&'static Symbol2d> {
    symbols().iter().find(|s| s.name == name)
}

/// A drawing by its code.
pub fn by_id(id: &str) -> Option<&'static Symbol2d> {
    symbols().iter().find(|s| s.id == id)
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

/// The drawings with names of their own: a name that the catalogue, the
/// plants or an earlier drawing already have takes its code.
fn named() -> Vec<Symbol2d> {
    let taken: std::collections::HashSet<&str> = crate::OBJECT_CATALOGUE
        .iter()
        .map(|e| e.0)
        .chain(crate::flora::FLORA_CATALOGUE.iter().map(|e| e.name))
        .collect();
    let mut names = std::collections::HashSet::new();
    archisim_symbols::drawings()
        .iter()
        .map(|d| {
            let mut name = d.name.to_string();
            if taken.contains(name.as_str()) || names.contains(&name) {
                name = format!("{name} · {}", d.id);
            }
            names.insert(name.clone());
            Symbol2d {
                id: d.id,
                name,
                room: d.room,
                layer: d.layer,
                wall: d.wall,
                width: d.width,
                depth: d.depth,
                height: d.height,
                drawing: d,
            }
        })
        .collect()
}

impl Symbol2d {
    /// It is a vehicle (its own family, for IFC).
    pub fn is_vehicle(&self) -> bool {
        self.drawing.is_vehicle()
    }

    /// Its plan drawing: stretched with its object (its ends keep their
    /// size) or at its own size, in metres.
    pub fn plan_symbol(&self, fit: bool) -> PlanSymbol {
        library_symbol(self.id, fit).expect("a drawing of the library")
    }

    /// The object types of the catalogue this drawing is, seen from above
    /// (the first is the one it becomes in 3D), and the values it changes
    /// in that type.
    pub fn as_objects(&self) -> Option<(&'static [&'static str], Changes)> {
        AS_OBJECTS
            .iter()
            .find(|e| e.0 == self.id)
            .map(|e| (e.1, e.2))
    }
}

/// Values a drawing changes in the catalogue type it becomes.
pub type Changes = &'static [(&'static str, f64)];

/// Drawings that are an object of the catalogue seen from above: the
/// drawing, the catalogue types it draws (the first is the one it becomes
/// in 3D when chosen from the 2D library) and the values it changes in
/// that type (a table without its chairs). Each catalogue type is drawn in
/// plan with the first drawing that names it and changes nothing; the
/// drawings of the types of its family are its alternatives.
const AS_OBJECTS: &[(&str, &[&str], Changes)] = &[
    // Comedor.
    ("3A-01", &["Mesa de comedor 160×90"], &[("chairs", 0.0)]),
    ("3A-03", &["Mesa de comedor 160×90"], &[("chairs", 0.0)]),
    (
        "3A-02",
        &["Mesa redonda Ø120 · 4 sillas"],
        &[("chairs", 0.0)],
    ),
    ("3A-04", &["Aparador 160", "Aparador de lamas 180"], &[]),
    ("3B-05", &["Silla"], &[]),
    ("3B-01", &["Silla metálica"], &[]),
    ("3B-06", &["Silla tapizada"], &[]),
    ("3B-02", &["Silla"], &[]),
    ("3B-03", &["Silla"], &[]),
    ("3B-04", &["Taburete tapizado"], &[]),
    // Salón.
    (
        "2A-02",
        &["Sofá de 3 plazas", "Sofá acogedor de 3 plazas"],
        &[],
    ),
    ("2E-04", &["Sofá clásico de 3 plazas"], &[]),
    (
        "2E-02",
        &["Sofá nórdico de 2 plazas", "Sofá nórdico con cojines"],
        &[],
    ),
    (
        "2A-01",
        &["Sofá rinconera 260×170", "Sofá rinconera 300×200"],
        &[],
    ),
    ("2E-03", &["Sofá rinconera 300×200"], &[]),
    ("2E-01", &["Sofá de 3 plazas"], &[]),
    (
        "2A-03",
        &["Butaca de orejas", "Sillón", "Butaca baja de patas"],
        &[],
    ),
    ("2A-05", &["Butaca redonda"], &[]),
    ("2A-04", &["Puf cubo"], &[]),
    ("5B-C-06", &["Puf redondo", "Puf de punto"], &[]),
    (
        "2A-06",
        &["Mesa auxiliar redonda", "Mesa auxiliar de tres patas"],
        &[],
    ),
    ("2B-C-05", &["Mesa auxiliar redonda"], &[]),
    ("2B-C-02", &["Mesas nido"], &[]),
    (
        "2B-C-04",
        &["Mesa de centro", "Mesa de centro de vidrio"],
        &[],
    ),
    ("2B-03", &["Mesa de centro"], &[]),
    ("2B-C-01", &["Mueble TV 180"], &[]),
    (
        "2B-C-03",
        &[
            "Alfombra 200×140",
            "Alfombra de rayas 240×170",
            "Alfombra bereber 300×200",
        ],
        &[],
    ),
    ("2C-15", &["Lámpara de arco"], &[]),
    // Dormitorio.
    ("5F-C-03", &["Cama con cabecero tapizado 160"], &[]),
    ("5E-C-04", &["Cama tarima 150×200"], &[]),
    (
        "5A-01",
        &[
            "Cama doble 150×200",
            "Cama de madera 160×200",
            "Cama tarima 150×200",
            "Cama con cabecero tapizado 160",
            "Cama de lamas 160",
        ],
        &[],
    ),
    ("5A-02", &["Cama doble 150×200"], &[]),
    ("5E-C-01", &["Cama doble 150×200"], &[]),
    ("5E-C-02", &["Cama doble 150×200"], &[]),
    ("5E-C-03", &["Cama doble 150×200"], &[]),
    (
        "5A-03",
        &["Cama individual 90×190", "Cama infantil 90×190"],
        &[],
    ),
    ("5F-C-01", &["Cama individual 90×190"], &[]),
    ("5F-C-02", &["Cama individual 90×190"], &[]),
    ("5A-04", &["Cuna"], &[]),
    ("5B-C-01", &["Armario 120"], &[]),
    ("5B-C-02", &["Mesita de noche", "Mesita flotante"], &[]),
    ("5B-C-03", &["Mesita de patas cónicas"], &[]),
    (
        "5B-C-04",
        &["Cómoda 4 cajones", "Cómoda de patas 2×3 cajones"],
        &[],
    ),
    ("5B-C-05", &["Banco de pie de cama"], &[]),
    ("5C-11", &["Cesto de ropa"], &[]),
    // Baño y lavandería.
    ("6A-01", &["Inodoro"], &[]),
    ("6E-01", &["Inodoro suspendido"], &[]),
    ("6E-02", &["Inodoro"], &[]),
    ("6E-03", &["Inodoro"], &[]),
    ("6E-04", &["Inodoro"], &[]),
    ("6A-02", &["Bidé", "Bidé suspendido"], &[]),
    ("6A-03", &["Bañera 170×70"], &[]),
    (
        "6A-04",
        &["Plato de ducha 120×80", "Ducha con mampara 120×80"],
        &[],
    ),
    ("6F-02", &["Plato de ducha 90×90"], &[]),
    ("6F-01", &["Plato de ducha 90×90"], &[]),
    ("6F-03", &["Plato de ducha 90×90"], &[]),
    ("6F-04", &["Plato de ducha 120×80"], &[]),
    (
        "6B-01",
        &["Lavabo con mueble 80", "Lavabo 60", "Lavabo suspendido 60"],
        &[],
    ),
    ("6B-02", &["Lavabo con mueble 80"], &[]),
    ("6B-03", &["Lavadora 60"], &[]),
    ("6C-02", &["Toallas dobladas"], &[]),
    // Cocina.
    (
        "4A-04",
        &["Isla de cocina 180", "Mesa de trabajo de cocina 140"],
        &[],
    ),
    ("4C-C1", &["Cafetera y tazas"], &[]),
    // Oficina y estudio.
    ("1F-02", &["Silla de oficina"], &[]),
    ("1F-01", &["Silla de oficina de malla"], &[]),
    ("1E-04", &["Escritorio 140", "Escritorio metálico 120"], &[]),
    ("1E-01", &["Escritorio 140"], &[]),
    ("1E-03", &["Puestos de trabajo"], &[]),
    // Recibidor.
    ("10A-03", &["Perchero de pie"], &[]),
    ("10A-02", &["Recibidor con banco"], &[]),
    // Personas.
    ("7A-01", &["Persona"], &[]),
    ("7A-02", &["Mujer"], &[]),
    ("7A-03", &["Persona"], &[]),
    ("7A-04", &["Persona"], &[]),
    ("7B-01", &["Mujer"], &[]),
    ("7B-02", &["Persona"], &[]),
    ("7B-03", &["Persona"], &[]),
    ("7B-04", &["Persona"], &[]),
    ("7B-05", &["Mujer"], &[]),
    ("7C-01", &["Persona"], &[]),
    ("7C-04", &["Persona"], &[]),
    // Vehículos.
    ("11A-01", &["Turismo"], &[]),
    ("11A-02", &["Todoterreno"], &[]),
    ("11A-03", &["Turismo"], &[]),
    ("11B-01", &["Bicicleta"], &[]),
    ("11B-02", &["Bicicleta de carretera"], &[]),
    ("11B-04", &["Bicicleta de carga"], &[]),
    // Plantas.
    ("8B-01", &["Costilla de Adán"], &[]),
    ("8B-05", &["Kentia"], &[]),
    ("8C-03", &["Helecho"], &[]),
    ("8C-01", &["Ficus en maceta"], &[]),
    ("8B-03", &["Ficus en maceta"], &[]),
    // Exterior y terraza.
    ("9A-01", &["Tumbona de teca", "Tumbona de aluminio"], &[]),
    ("9A-02", &["Sombrilla redonda 250"], &[]),
    ("9A-C1", &["Mesa de bistró con dos sillas"], &[]),
    ("9A-03", &["Silla de exterior"], &[]),
    ("9A-05", &["Silla de exterior"], &[]),
    ("9A-04", &["Mesa de terraza"], &[]),
    ("9A-06", &["Hamaca con bastidor"], &[]),
    // Decoración.
    ("3C-A2-17", &["Frutero"], &[]),
    // Árboles: el primero que nombra un tipo es su dibujo.
    ("12A-01", &["Árbol grande 12 m"], &[]),
    ("12A-03", &["Árbol grande 12 m"], &[]),
    ("12A-02", &["Olivo 5 m"], &[]),
    ("12D-01", &["Olivo 5 m"], &[]),
    ("12E-01", &["Árbol de hoja caduca 6 m"], &[]),
    ("12C-01", &["Árbol de hoja caduca 6 m"], &[]),
    ("12C-02", &["Árbol de hoja caduca 6 m"], &[]),
    ("12C-03", &["Árbol de hoja caduca 6 m"], &[]),
    ("12E-02", &["Árbol de hoja caduca 6 m"], &[]),
    ("12E-03", &["Árbol de hoja caduca 6 m"], &[]),
    ("12A-04", &["Árbol otoñal 8 m"], &[]),
    ("12D-02", &["Árbol otoñal 8 m"], &[]),
    ("12D-03", &["Árbol en flor 5 m"], &[]),
    ("12B-01", &["Palmera"], &[]),
    ("12B-03", &["Palmera"], &[]),
    ("12B-02", &["Pino 10 m"], &[]),
    ("13C-02", &["Seto 3 m"], &[]),
    // Naturaleza.
    ("13A-01", &["Grupo de rocas"], &[]),
    ("13B-02", &["Estanque con surtidor"], &[]),
    // Urbano.
    (
        "14A-01",
        &["Banco con respaldo", "Banco de hormigón y madera"],
        &[],
    ),
    ("14A-02", &["Banco con respaldo"], &[]),
    ("14B-01", &["Aparcabicis 5 plazas"], &[]),
    ("14D-01", &["Farola de vial 9 m"], &[]),
    ("14B-02", &["Farola de vial 9 m"], &[]),
    ("14B-03", &["Farola de vial 9 m"], &[]),
    ("14D-03", &["Farola de vial 9 m"], &[]),
    ("14D-04", &["Farola de vial 9 m"], &[]),
    ("14B-04", &["Papelera"], &[]),
    ("14B-05", &["Papelera doble de reciclaje"], &[]),
    ("14B-06", &["Bolardo"], &[]),
    ("14B-07", &["Bolardo de acero"], &[]),
    ("14B-08", &["Bolardo"], &[]),
    ("14B-09", &["Fuente de beber"], &[]),
    ("14B-10", &["Alcorque 120", "Alcorque de pletinas"], &[]),
    ("14C-02", &["Sombrilla redonda 250"], &[]),
    // Hostelería.
    ("15A-01", &["Barra de bar"], &[]),
    ("15A-02", &["Mesa de bar"], &[]),
    ("15A-03", &["Mesa de bar"], &[]),
    ("15A-04", &["Banco corrido"], &[]),
    ("15A-05", &["Taburete de madera"], &[]),
    ("15A-06", &["Taburete tapizado"], &[]),
    ("15A-07", &["Silla de bar"], &[]),
    ("15A-08", &["Silla de bar"], &[]),
    ("15B-C-C1", &["Cafetera y tazas"], &[]),
    // Comercio.
    ("16A-01", &["Mostrador de tienda"], &[]),
    ("16A-02", &["Burro de ropa"], &[]),
    ("16A-03", &["Burro de ropa"], &[]),
    ("16A-04", &["Mesa expositora"], &[]),
    ("16A-C1", &["Probador"], &[]),
    ("16A-05", &["Probador"], &[]),
    // Deporte.
    ("17A-01", &["Cinta de correr"], &[]),
    ("17A-02", &["Bicicleta estática"], &[]),
    ("17A-04", &["Banco de pesas"], &[]),
    ("17A-05", &["Mesa de ping-pong"], &[]),
    ("17B-01", &["Esterilla de yoga"], &[]),
    // Música.
    ("18A-01", &["Piano de cola"], &[]),
    ("18A-C1", &["Piano de cola"], &[]),
    ("18A-02", &["Piano de pared"], &[]),
    ("18A-C2", &["Piano de pared"], &[]),
    // Infantil.
    ("19A-04", &["Tobogán"], &[]),
    ("19A-06", &["Columpio"], &[]),
    ("19D-01", &["Niño"], &[]),
    ("19D-04", &["Niño"], &[]),
    ("19D-05", &["Niño"], &[]),
    ("19E-04", &["Niño"], &[]),
    ("19D-02", &["Niño"], &[]),
    // Personas de las estancias nuevas, alternativas de las de siempre.
    ("15C-01", &["Persona"], &[]),
    ("15C-02", &["Persona"], &[]),
    ("15C-04", &["Persona"], &[]),
    ("15C-C-01", &["Mujer"], &[]),
    ("15C-C-02", &["Mujer"], &[]),
    ("15X-02", &["Mujer"], &[]),
    ("15X-03", &["Mujer"], &[]),
    ("15X-04", &["Mujer"], &[]),
    ("16C-01", &["Mujer"], &[]),
    ("16C-02", &["Persona"], &[]),
    ("16C-04", &["Persona"], &[]),
    ("17C-01", &["Mujer"], &[]),
    ("17C-04", &["Persona"], &[]),
    ("18E-02", &["Persona"], &[]),
    ("18E-03", &["Mujer"], &[]),
    ("20C-01", &["Persona"], &[]),
    ("20C-02", &["Mujer"], &[]),
    ("20C-03", &["Mujer"], &[]),
];

/// The drawing a type of the catalogue is drawn with in plan, if the 2D
/// library has one of it.
pub fn main_drawing(catalogue_name: &str) -> Option<&'static Symbol2d> {
    AS_OBJECTS
        .iter()
        .find(|e| e.2.is_empty() && e.1.contains(&catalogue_name))
        .and_then(|e| by_id(e.0))
}

/// The drawings of the 2D library that can draw a type of a family: those
/// of the catalogue types of that family (the type's own first).
pub fn drawings_for(m: &Model, t: ObjectTypeId) -> Vec<&'static Symbol2d> {
    let Some(ty) = m.object_type(t) else {
        return Vec::new();
    };
    let Some(family) = m.family(ty.family).map(|f| f.name().to_string()) else {
        return Vec::new();
    };
    let of_family = |name: &str| {
        crate::OBJECT_CATALOGUE
            .iter()
            .any(|e| e.0 == name && e.1 == family)
    };
    let mut out: Vec<&'static Symbol2d> = Vec::new();
    let mut push = |s: &'static Symbol2d| {
        if !out.iter().any(|x| x.id == s.id) {
            out.push(s);
        }
    };
    // The type's own drawing first (a drawing chosen from the library, or
    // the one of its name in the catalogue).
    if let Some(s) = find(&ty.name).or_else(|| main_drawing(&ty.name)) {
        push(s);
    }
    for e in AS_OBJECTS {
        if e.1.iter().any(|n| of_family(n)) {
            if let Some(s) = by_id(e.0) {
                push(s);
            }
        }
    }
    out
}

/// A drawing of the library as the plan symbol of an object type: turned
/// a quarter if its long side would otherwise go across the type's (and it
/// does not stand against a wall), stretched with the object when the two
/// are of a like size, at its own size when not (a person drawn walking on
/// a type that is only as deep as a person standing).
pub fn symbol_for_type(m: &Model, t: ObjectTypeId, s: &Symbol2d) -> PlanSymbol {
    let Some((lo, hi)) = m.object_type_box(t) else {
        return s.plan_symbol(true);
    };
    let (bw, bd) = ((hi[0] - lo[0]).max(0.01), (hi[1] - lo[1]).max(0.01));
    let long = |a: f64, b: f64| (a / b).max(b / a);
    let turned = !s.wall
        && (s.width >= s.depth) != (bw >= bd)
        && long(s.width, s.depth) > 1.15
        && long(bw, bd) > 1.15;
    let (w, d) = if turned {
        (s.depth, s.width)
    } else {
        (s.width, s.depth)
    };
    let alike = |a: f64, b: f64| (0.6..=1.65).contains(&(a / b));
    let fit = alike(bw, w) && alike(bd, d);
    let key = if turned {
        format!("{}@1", s.id)
    } else {
        s.id.to_string()
    };
    library_symbol(&key, fit).expect("a drawing of the library")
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

/// Adds a drawing as an object type, or gives back the one the project
/// has: an object of the catalogue in 3D when the drawing is one seen from
/// above (a bed is a bed), with the drawing's size where the family takes
/// it; otherwise a type of its own family, a box in 3D.
pub fn add_symbol_type(m: &mut Model, s: &Symbol2d) -> Result<ObjectTypeId, ModelError> {
    if let Some(t) = m.object_types().find(|t| t.name == s.name) {
        return Ok(t.id);
    }
    if let Some(t) = add_as_object(m, s)? {
        return Ok(t);
    }
    let f = family_for(m, s)?;
    let mut values = m.family_defaults(f, ParamScope::Type)?;
    // A vehicle's family is drawn along `x`: its length is the long side.
    let turned = s.is_vehicle() && s.depth > s.width;
    let (w, d) = if turned {
        (s.depth, s.width)
    } else {
        (s.width, s.depth)
    };
    values.insert("width".into(), Value::Number(w.max(0.01)));
    values.insert("depth".into(), Value::Number(d.max(0.01)));
    values.insert("height".into(), Value::Number(s.height.max(0.001)));
    let t = m.add_object_type(s.name.clone(), f, values)?;
    let key = if turned {
        format!("{}@3", s.id)
    } else {
        s.id.to_string()
    };
    m.set_object_type_symbol(t, library_symbol(&key, true))?;
    Ok(t)
}

/// A drawing that is an object of the catalogue, as a type of that
/// object's family named as the drawing: its sizes when the family's box
/// then matches the drawing (within a tenth), the catalogue's when not.
fn add_as_object(m: &mut Model, s: &Symbol2d) -> Result<Option<ObjectTypeId>, ModelError> {
    let Some((names, changes)) = s.as_objects() else {
        return Ok(None);
    };
    let Some((f, mut values)) = crate::entry_values(m, names[0])? else {
        return Ok(None);
    };
    for (k, v) in changes {
        values.insert((*k).into(), Value::Number(*v));
    }
    let base = values.clone();
    let sized = !s.is_vehicle() && values.contains_key("width") && values.contains_key("depth");
    if sized {
        values.insert("width".into(), Value::Number(s.width));
        values.insert("depth".into(), Value::Number(s.depth));
    }
    let t = match m.add_object_type(s.name.clone(), f, values) {
        Ok(t) => t,
        Err(_) if sized => m.add_object_type(s.name.clone(), f, base.clone())?,
        Err(e) => return Err(e),
    };
    if sized {
        let like = m.object_type_box(t).is_some_and(|(lo, hi)| {
            let near = |a: f64, b: f64| (a - b).abs() <= 0.1 * b.max(0.1);
            near(hi[0] - lo[0], s.width) && near(hi[1] - lo[1], s.depth)
        });
        if !like {
            m.set_object_type_values(t, base)?;
        }
    }
    let symbol = symbol_for_type(m, t, s);
    m.set_object_type_symbol(t, Some(symbol))?;
    Ok(Some(t))
}

/// Gives a type of the catalogue its drawing of the 2D library, if there
/// is one.
pub(crate) fn dress_catalogue_type(
    m: &mut Model,
    t: ObjectTypeId,
    name: &str,
) -> Result<(), ModelError> {
    if let Some(s) = main_drawing(name) {
        let symbol = symbol_for_type(m, t, s);
        m.set_object_type_symbol(t, Some(symbol))?;
    }
    Ok(())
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
        assert_eq!(all.len(), 888);
        let names: std::collections::HashSet<&str> = all.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.len(), all.len(), "names are unique");
        let bed = by_id("5A-01").unwrap();
        assert!(bed.name.starts_with("Cama doble"), "{}", bed.name);
        assert!(bed.wall && (bed.depth - 2.1).abs() < 0.05, "{bed:?}");
        assert!(rooms().len() >= 11);
        // Every drawing that says it is an object of the catalogue names
        // types that exist.
        for e in AS_OBJECTS {
            assert!(by_id(e.0).is_some(), "{}", e.0);
            for n in e.1 {
                assert!(
                    crate::OBJECT_CATALOGUE.iter().any(|c| c.0 == *n),
                    "{}: {n}",
                    e.0
                );
            }
        }
    }

    #[test]
    fn every_drawing_becomes_a_type_with_its_box() {
        let m = symbol_library();
        assert_eq!(m.object_types().count(), symbols().len());
        for s in symbols() {
            let t = m.object_types().find(|t| t.name == s.name).unwrap();
            let sym = t.symbol.as_ref().expect("drawn");
            assert!(sym.library.is_some() && sym.stretch.is_some());
            if s.as_objects().is_some() {
                continue;
            }
            let (lo, hi) = m.object_type_box(t.id).unwrap();
            let long = (hi[0] - lo[0]).max(hi[1] - lo[1]);
            assert!(
                (long - s.width.max(s.depth)).abs() < 0.01,
                "{}: {long} for {}",
                s.id,
                s.width.max(s.depth)
            );
        }
        // A bed of the library is a bed in 3D.
        let bed = m
            .object_types()
            .find(|t| t.name == by_id("5A-01").unwrap().name)
            .unwrap();
        assert_eq!(m.family(bed.family).unwrap().name(), "Cama");
        // A dining table without its chairs.
        let table = by_id("3A-01").unwrap();
        let t = m.object_types().find(|t| t.name == table.name).unwrap();
        assert_eq!(m.family(t.family).unwrap().name(), "Mesa");
        assert_eq!(t.values.get("chairs"), Some(&Value::Number(0.0)));
        let (lo, hi) = m.object_type_box(t.id).unwrap();
        assert!(((hi[0] - lo[0]) - table.width).abs() < 0.1, "{lo:?} {hi:?}");
    }

    #[test]
    fn a_library_name_loads_its_drawing() {
        let mut m = crate::new_project("Prueba");
        let s = &symbols()[0];
        let t = crate::add_object_entry(&mut m, &s.name).unwrap();
        assert!(m.object_type(t).unwrap().symbol.is_some());
    }

    #[test]
    fn the_catalogue_is_drawn_with_the_library() {
        let m = crate::new_project("Prueba");
        let bed = m
            .object_types()
            .find(|t| t.name == "Cama doble 150×200")
            .unwrap();
        let sym = bed.symbol.as_ref().expect("the bed has its drawing");
        assert_eq!(sym.library.as_deref(), Some("5A-01"));
        assert!(sym.fit, "a bed is stretched with its object");
        // A chair can choose among the chairs.
        let chair = m.object_types().find(|t| t.name == "Silla").unwrap();
        let choices = drawings_for(&m, chair.id);
        assert!(choices.len() >= 5, "{}", choices.len());
        assert_eq!(choices[0].id, "3B-05");
        // A table with chairs keeps ArchiSim's drawing.
        let set = m
            .object_types()
            .find(|t| t.name == "Comedor de 4 · 140×80")
            .unwrap();
        assert!(set.symbol.is_none());
    }
}
