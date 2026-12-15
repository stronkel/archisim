//! ArchiSim for AI agents (`docs/AGENTES.md`): the project read and changed
//! through a small set of named tools with JSON arguments, the same for any
//! model (Claude, ChatGPT, a local one). [`tools`] lists them with their
//! JSON Schema; [`call`] runs one on a [`Model`]. The MCP server
//! (`mcp::serve`, `archisim mcp <proyecto>`) and the assistant inside
//! ArchiSim both use them, so what one agent can do, any can.
//!
//! Measures are in metres, angles in degrees, points as `[x, y]` in plan.
//! Levels and types are named by their id or by their name (or part of it).

pub mod chat;
pub mod layout;
pub mod mcp;
mod more;
pub mod see;
pub mod trace;

use archisim_core::{
    Hand, LevelId, Model, NewObject, NewOpening, NewRoom, NewSlab, NewWall, ObjectId, OpeningId,
    Point2, ReferenceLine, RoomId, ScheduleKind, SlabId, WallId, WallSide, WallTop,
};
use serde_json::{json, Value};

/// A tool: its name, what it does (for the model to choose it) and the
/// JSON Schema of its arguments.
#[derive(Debug, Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
    /// Whether it changes the project (the caller saves after it).
    pub changes: bool,
}

/// What a tool gives back: text for the model, and whether it failed.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub text: String,
    pub error: bool,
    /// Pictures for the model to look at (a plan, a section, the 3D).
    pub images: Vec<Picture>,
}

/// A picture: its bytes and their kind ("image/png", "image/jpeg").
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub mime: String,
    pub data: Vec<u8>,
}

impl Picture {
    pub fn png(data: Vec<u8>) -> Picture {
        Picture {
            mime: "image/png".into(),
            data,
        }
    }

    pub fn base64(&self) -> String {
        archisim_core::base64_encode(&self.data)
    }
}

impl Outcome {
    pub fn ok(text: impl Into<String>) -> Self {
        Outcome {
            text: text.into(),
            error: false,
            images: Vec::new(),
        }
    }

    pub fn fail(text: impl Into<String>) -> Self {
        Outcome {
            text: text.into(),
            error: true,
            images: Vec::new(),
        }
    }
}

fn point_schema(description: &str) -> Value {
    json!({
        "type": "array",
        "items": {"type": "number"},
        "minItems": 2,
        "maxItems": 2,
        "description": description,
    })
}

fn name_or_id(description: &str) -> Value {
    json!({"type": ["string", "integer"], "description": description})
}

/// Every tool, in the order an agent would usually need them.
pub fn tools() -> Vec<Tool> {
    let mut list = vec![
        Tool {
            name: "resumen",
            description: "Resumen del proyecto: nombre, plantas con su cota, cuántos muros, forjados, puertas y ventanas, objetos y locales hay, y los tipos disponibles. Empieza por aquí.",
            schema: json!({"type": "object", "properties": {}}),
            changes: false,
        },
        Tool {
            name: "tipos",
            description: "Los tipos del proyecto de una clase, con su id, nombre y medidas: muro (con sus capas de exterior a interior), forjado, puerta, ventana u objeto (mobiliario, sanitarios, vegetación…).",
            schema: json!({
                "type": "object",
                "properties": {"clase": {"type": "string", "enum": ["muro", "forjado", "puerta", "ventana", "objeto"]}},
                "required": ["clase"],
            }),
            changes: false,
        },
        Tool {
            name: "elementos",
            description: "Los elementos de una clase (muros, forjados, huecos, objetos o locales), con su id, tipo y posición; de una planta o de todas.",
            schema: json!({
                "type": "object",
                "properties": {
                    "clase": {"type": "string", "enum": ["muros", "forjados", "huecos", "objetos", "locales"]},
                    "planta": name_or_id("La planta (id o nombre); sin ella, todas"),
                },
                "required": ["clase"],
            }),
            changes: false,
        },
        Tool {
            name: "crear_muro",
            description: "Dibuja un muro recto de un tipo entre dos puntos de una planta, por su eje. Los muros que se tocan en sus extremos se unen solos.",
            schema: json!({
                "type": "object",
                "properties": {
                    "tipo": name_or_id("Tipo de muro (id o nombre)"),
                    "planta": name_or_id("Planta (id o nombre)"),
                    "desde": point_schema("Inicio [x, y] en metros"),
                    "hasta": point_schema("Final [x, y] en metros"),
                    "altura": {"type": "number", "description": "Altura en metros (por defecto, 3)"},
                },
                "required": ["tipo", "planta", "desde", "hasta"],
            }),
            changes: true,
        },
        Tool {
            name: "crear_forjado",
            description: "Crea un forjado (o solera, o cubierta plana) de un tipo con su contorno en planta, con su cara de arriba a una altura sobre la planta.",
            schema: json!({
                "type": "object",
                "properties": {
                    "tipo": name_or_id("Tipo de forjado (id o nombre)"),
                    "planta": name_or_id("Planta (id o nombre)"),
                    "contorno": {"type": "array", "items": point_schema("Esquina [x, y]"), "minItems": 3},
                    "cota": {"type": "number", "description": "Altura de su cara de arriba sobre la planta, m (por defecto 0)"},
                },
                "required": ["tipo", "planta", "contorno"],
            }),
            changes: true,
        },
        Tool {
            name: "colocar_hueco",
            description: "Coloca una puerta o ventana de un tipo en un muro: su centro a una distancia del inicio del muro, y su antepecho (0 para puertas).",
            schema: json!({
                "type": "object",
                "properties": {
                    "muro": {"type": "integer", "description": "Id del muro"},
                    "tipo": name_or_id("Tipo de puerta o ventana (id, nombre o marca)"),
                    "a_lo_largo": {"type": "number", "description": "Distancia del centro del hueco al inicio del muro, m"},
                    "antepecho": {"type": "number", "description": "Altura del alféizar sobre la planta, m (puertas: 0)"},
                },
                "required": ["muro", "tipo", "a_lo_largo"],
            }),
            changes: true,
        },
        Tool {
            name: "colocar_objeto",
            description: "Coloca un objeto (mueble, sanitario, árbol…) de un tipo en un punto de una planta, girado unos grados.",
            schema: json!({
                "type": "object",
                "properties": {
                    "tipo": name_or_id("Tipo de objeto (id o nombre)"),
                    "planta": name_or_id("Planta (id o nombre)"),
                    "en": point_schema("Punto [x, y], m"),
                    "giro": {"type": "number", "description": "Giro en grados, contrario a las agujas del reloj"},
                },
                "required": ["tipo", "planta", "en"],
            }),
            changes: true,
        },
        Tool {
            name: "crear_local",
            description: "Crea un local (estancia) en el recinto cerrado por muros que contiene un punto, con su nombre; su superficie la calcula ArchiSim.",
            schema: json!({
                "type": "object",
                "properties": {
                    "planta": name_or_id("Planta (id o nombre)"),
                    "en": point_schema("Un punto dentro del recinto [x, y]"),
                    "nombre": {"type": "string"},
                },
                "required": ["planta", "en", "nombre"],
            }),
            changes: true,
        },
        Tool {
            name: "mover",
            description: "Mueve unos elementos (muros, forjados, objetos, locales) en planta.",
            schema: json!({
                "type": "object",
                "properties": {
                    "ids": {"type": "array", "items": {"type": "integer"}},
                    "dx": {"type": "number"},
                    "dy": {"type": "number"},
                },
                "required": ["ids", "dx", "dy"],
            }),
            changes: true,
        },
        Tool {
            name: "borrar",
            description: "Borra unos elementos por su id (muros con sus huecos, forjados, huecos, objetos, locales).",
            schema: json!({
                "type": "object",
                "properties": {"ids": {"type": "array", "items": {"type": "integer"}}},
                "required": ["ids"],
            }),
            changes: true,
        },
        Tool {
            name: "comprobar_cte",
            description: "Comprueba el proyecto con el Código Técnico (evacuación, accesibilidad, escaleras, superficies, salubridad, estructura y energía cuando hay datos) y devuelve qué cumple y qué no, con el elemento y la regla.",
            schema: json!({"type": "object", "properties": {}}),
            changes: false,
        },
        Tool {
            name: "revisar",
            description: "Repaso del modelo: muros solapados o que no llegan a tocarse, extremos cortos y lo que no cumple el CTE, para proponer arreglos.",
            schema: json!({"type": "object", "properties": {}}),
            changes: false,
        },
        Tool {
            name: "tabla",
            description: "Una tabla del proyecto en CSV (punto y coma): carpinterías, muros, forjados, superficies, pilares y vigas, cubiertas, escaleras, muros cortina o materiales por tipo.",
            schema: json!({
                "type": "object",
                "properties": {"clase": {"type": "string", "enum": ScheduleKind::ALL.iter().map(|k| k.code()).collect::<Vec<_>>()}},
                "required": ["clase"],
            }),
            changes: false,
        },
        Tool {
            name: "mediciones",
            description: "Las mediciones del proyecto por capítulos (partida, unidad y cantidad).",
            schema: json!({"type": "object", "properties": {}}),
            changes: false,
        },
        Tool {
            name: "exportar_ifc",
            description: "Escribe el proyecto en IFC 4.3 en una ruta del ordenador donde corre ArchiSim.",
            schema: json!({
                "type": "object",
                "properties": {"ruta": {"type": "string", "description": "Fichero .ifc"}},
                "required": ["ruta"],
            }),
            changes: false,
        },
    ];
    list.push(Tool {
        name: "ver",
        description: "Mira el proyecto como una imagen: la planta de un nivel, una sección o alzado, o una axonometría en 3D. Úsala para revisar lo dibujado (choques, proporciones, lo que falta) antes y después de cambiarlo.",
        schema: see::schema(),
        changes: false,
    });
    for (name, description, schema, changes) in more::tools()
        .into_iter()
        .chain(trace::tools())
        .chain(layout::tools())
    {
        list.push(Tool {
            name,
            description,
            schema,
            changes,
        });
    }
    list
}

/// Runs the tool `name` with `args` on `model`.
pub fn call(model: &mut Model, name: &str, args: &Value) -> Outcome {
    if name == "ver" {
        return match see::see(model, args) {
            Ok((text, picture)) => Outcome {
                images: vec![picture],
                ..Outcome::ok(text)
            },
            Err(e) => Outcome::fail(e),
        };
    }
    if let Some(r) = layout::call(model, name, args) {
        return match r {
            Ok((text, images)) => Outcome {
                images,
                ..Outcome::ok(text)
            },
            Err(e) => Outcome::fail(e),
        };
    }
    if let Some(r) = trace::call(model, name, args) {
        return match r {
            Ok((text, picture)) => Outcome {
                images: picture.into_iter().collect(),
                ..Outcome::ok(text)
            },
            Err(e) => Outcome::fail(e),
        };
    }
    if let Some(r) = more::call(model, name, args) {
        return match r {
            Ok(t) => Outcome::ok(t),
            Err(e) => Outcome::fail(e),
        };
    }
    let r = match name {
        "resumen" => Ok(summary(model)),
        "tipos" => types(model, args),
        "elementos" => elements(model, args),
        "crear_muro" => add_wall(model, args),
        "crear_forjado" => add_slab(model, args),
        "colocar_hueco" => add_opening(model, args),
        "colocar_objeto" => add_object(model, args),
        "crear_local" => add_room(model, args),
        "mover" => move_elements(model, args),
        "borrar" => remove(model, args),
        "comprobar_cte" => Ok(archisim_cte::check(model).to_text(model)),
        "revisar" => Ok(review(model)),
        "tabla" => table(model, args),
        "mediciones" => Ok(measurements(model)),
        "exportar_ifc" => export_ifc(model, args),
        other => Err(format!("No hay ninguna herramienta «{other}».")),
    };
    match r {
        Ok(t) => Outcome::ok(t),
        Err(e) => Outcome::fail(e),
    }
}

/// Whether the tool changes the project.
pub fn changes(name: &str) -> bool {
    tools().iter().any(|t| t.name == name && t.changes)
}

pub(crate) type R = Result<String, String>;

pub(crate) fn f(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(Value::as_f64)
}

pub(crate) fn point(args: &Value, key: &str) -> Result<Point2, String> {
    point_of(args.get(key)).ok_or_else(|| format!("Falta «{key}» como [x, y]."))
}

pub(crate) fn point_of(v: Option<&Value>) -> Option<Point2> {
    let a = v?.as_array()?;
    Some(Point2::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?))
}

/// An id or a name (exact, then contained, ignoring case) among `items`.
pub(crate) fn find<T: Copy>(
    v: Option<&Value>,
    items: &[(T, u64, String)],
    what: &str,
) -> Result<T, String> {
    let v = v.ok_or_else(|| format!("Falta {what}."))?;
    if let Some(id) = v.as_u64() {
        return items
            .iter()
            .find(|i| i.1 == id)
            .map(|i| i.0)
            .ok_or_else(|| format!("No hay {what} con id {id}."));
    }
    let text = v.as_str().unwrap_or_default().trim().to_lowercase();
    if let Ok(id) = text.parse::<u64>() {
        if let Some(i) = items.iter().find(|i| i.1 == id) {
            return Ok(i.0);
        }
    }
    items
        .iter()
        .find(|i| i.2.to_lowercase() == text)
        .or_else(|| items.iter().find(|i| i.2.to_lowercase().contains(&text)))
        .map(|i| i.0)
        .ok_or_else(|| {
            let names: Vec<&str> = items.iter().take(30).map(|i| i.2.as_str()).collect();
            format!("No hay {what} «{text}». Hay: {}.", names.join(", "))
        })
}

pub(crate) fn level(model: &Model, v: Option<&Value>) -> Result<LevelId, String> {
    let items: Vec<_> = model
        .levels()
        .into_iter()
        .map(|l| (l.id, l.id.0, l.name.clone()))
        .collect();
    find(v, &items, "planta")
}

pub(crate) fn m(x: f64) -> String {
    format!("{x:.2}")
}

fn summary(model: &Model) -> String {
    let mut s = format!("Proyecto «{}».\nPlantas:\n", model.project_name);
    for l in model.levels() {
        s += &format!(
            "- {} (id {}): cota {} m; {} muros, {} forjados\n",
            l.name,
            l.id.0,
            m(l.elevation),
            model.walls_on_level(l.id).count(),
            model.slabs().filter(|x| x.level == l.id).count()
        );
    }
    s += &format!(
        "En total: {} muros, {} forjados, {} puertas y ventanas, {} objetos, {} locales, {} cubiertas.\n",
        model.walls().count(),
        model.slabs().count(),
        model.openings().count(),
        model.objects().count(),
        model.rooms().count(),
        model.roofs().count(),
    );
    s += &format!(
        "Tipos: {} de muro, {} de forjado, {} de puerta y ventana, {} de objeto (pídelos con «tipos»).",
        model.wall_types().count(),
        model.slab_types().count(),
        model.opening_types().count(),
        model.object_types().count()
    );
    s
}

fn types(model: &Model, args: &Value) -> R {
    let class = args.get("clase").and_then(Value::as_str).unwrap_or("");
    let mat = |id| {
        model
            .material(id)
            .map_or("?".to_string(), |x| x.name.clone())
    };
    let mut s = String::new();
    match class {
        "muro" => {
            for t in model.wall_types() {
                let layers: Vec<String> = t
                    .layers
                    .iter()
                    .map(|l| format!("{} {} mm", mat(l.material), (l.thickness * 1000.0).round()))
                    .collect();
                s += &format!(
                    "- {} «{}»: {} cm; {}\n",
                    t.id.0,
                    t.name,
                    (t.thickness() * 100.0).round(),
                    layers.join(" | ")
                );
            }
        }
        "forjado" => {
            for t in model.slab_types() {
                s += &format!(
                    "- {} «{}» ({:?}): {} cm\n",
                    t.id.0,
                    t.name,
                    t.function,
                    (t.thickness() * 100.0).round()
                );
            }
        }
        "puerta" | "ventana" => {
            let door = class == "puerta";
            for t in model.opening_types().filter(|t| t.is_door() == door) {
                s += &format!(
                    "- {} «{}» marca {}: {} × {} m\n",
                    t.id.0,
                    t.name,
                    t.mark,
                    m(t.width),
                    m(t.height)
                );
            }
        }
        "objeto" => {
            for t in model.object_types() {
                s += &format!("- {} «{}»\n", t.id.0, t.name);
            }
        }
        _ => return Err("La clase es muro, forjado, puerta, ventana u objeto.".into()),
    }
    Ok(if s.is_empty() { "Ninguno.".into() } else { s })
}

fn elements(model: &Model, args: &Value) -> R {
    let only = match args.get("planta") {
        Some(v) if !v.is_null() => Some(level(model, Some(v))?),
        _ => None,
    };
    let on = |l: LevelId| only.is_none_or(|o| o == l);
    let p = |q: Point2| format!("[{}, {}]", m(q.x), m(q.y));
    let mut s = String::new();
    match args.get("clase").and_then(Value::as_str).unwrap_or("") {
        "muros" => {
            for w in model.walls().filter(|w| on(w.level)) {
                let t = model
                    .wall_type(w.wall_type)
                    .map_or("?", |t| t.name.as_str());
                s += &format!(
                    "- {} «{t}»: {} → {}, {} m de largo, {} m de alto\n",
                    w.id.0,
                    p(w.start),
                    p(w.end),
                    m(w.length()),
                    m(w.height)
                );
            }
        }
        "forjados" => {
            for x in model.slabs().filter(|x| on(x.level)) {
                let t = model
                    .slab_type(x.slab_type)
                    .map_or("?", |t| t.name.as_str());
                let pts: Vec<String> = x.outline.iter().map(|q| p(*q)).collect();
                s += &format!(
                    "- {} «{t}»: {} m²; {}\n",
                    x.id.0,
                    m(x.area()),
                    pts.join(" ")
                );
            }
        }
        "huecos" => {
            for o in model.openings() {
                let Some(w) = model.wall(o.wall).filter(|w| on(w.level)) else {
                    continue;
                };
                let t = model.opening_type(o.opening_type);
                s += &format!(
                    "- {} «{}» en el muro {}: centro a {} m de su inicio, antepecho {} m\n",
                    o.id.0,
                    t.map_or("?", |t| t.name.as_str()),
                    w.id.0,
                    m(o.along),
                    m(o.sill)
                );
            }
        }
        "objetos" => {
            for o in model.objects().filter(|o| on(o.level)) {
                let t = model
                    .object_type(o.object_type)
                    .map_or("?", |t| t.name.as_str());
                s += &format!(
                    "- {} «{t}» en {}, giro {}°\n",
                    o.id.0,
                    p(o.position),
                    o.rotation.to_degrees().round()
                );
            }
        }
        "locales" => {
            for r in model.rooms().filter(|r| on(r.level)) {
                s += &format!(
                    "- {} {} «{}»: {} m²\n",
                    r.id.0,
                    r.number,
                    r.name,
                    m(archisim_core::signed_area(&r.outline).abs())
                );
            }
        }
        _ => return Err("La clase es muros, forjados, huecos, objetos o locales.".into()),
    }
    Ok(if s.is_empty() { "Ninguno.".into() } else { s })
}

fn add_wall(model: &mut Model, args: &Value) -> R {
    let items: Vec<_> = model
        .wall_types()
        .map(|t| (t.id, t.id.0, t.name.clone()))
        .collect();
    let wall_type = find(args.get("tipo"), &items, "tipo de muro")?;
    let level = level(model, args.get("planta"))?;
    let (start, end) = (point(args, "desde")?, point(args, "hasta")?);
    let id = model
        .add_wall(NewWall {
            wall_type,
            level,
            start,
            end,
            reference: ReferenceLine::Center,
            height: f(args, "altura").unwrap_or(3.0),
            base_offset: 0.0,
            bulge: 0.0,
            top: WallTop::Unconnected,
        })
        .map_err(|e| e.to_string())?;
    Ok(format!("Muro {} creado.", id.0))
}

fn add_slab(model: &mut Model, args: &Value) -> R {
    let items: Vec<_> = model
        .slab_types()
        .map(|t| (t.id, t.id.0, t.name.clone()))
        .collect();
    let slab_type = find(args.get("tipo"), &items, "tipo de forjado")?;
    let level = level(model, args.get("planta"))?;
    let outline: Vec<Point2> = args
        .get("contorno")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| point_of(Some(v))).collect())
        .unwrap_or_default();
    if outline.len() < 3 {
        return Err("El contorno necesita al menos tres esquinas [x, y].".into());
    }
    let mut outline = outline;
    if archisim_core::signed_area(&outline) < 0.0 {
        outline.reverse();
    }
    let id = model
        .add_slab(NewSlab {
            slab_type,
            level,
            outline,
            top_offset: f(args, "cota").unwrap_or(0.0),
        })
        .map_err(|e| e.to_string())?;
    Ok(format!("Forjado {} creado.", id.0))
}

fn add_opening(model: &mut Model, args: &Value) -> R {
    let wall = WallId(
        args.get("muro")
            .and_then(Value::as_u64)
            .ok_or("Falta el id del «muro».")?,
    );
    if model.wall(wall).is_none() {
        return Err(format!("No hay muro con id {}.", wall.0));
    }
    let items: Vec<_> = model
        .opening_types()
        .flat_map(|t| {
            [
                (t.id, t.id.0, t.name.clone()),
                (t.id, t.id.0, t.mark.clone()),
            ]
        })
        .collect();
    let opening_type = find(args.get("tipo"), &items, "tipo de puerta o ventana")?;
    let door = model
        .opening_type(opening_type)
        .is_some_and(|t| t.is_door());
    let id = model
        .add_opening(NewOpening {
            opening_type,
            wall,
            along: f(args, "a_lo_largo").ok_or("Falta «a_lo_largo».")?,
            sill: f(args, "antepecho").unwrap_or(if door { 0.0 } else { 0.9 }),
            opens_to: WallSide::Interior,
            hand: Hand::Left,
            setback: None,
        })
        .map_err(|e| e.to_string())?;
    Ok(format!("Hueco {} colocado.", id.0))
}

fn add_object(model: &mut Model, args: &Value) -> R {
    let items: Vec<_> = model
        .object_types()
        .map(|t| (t.id, t.id.0, t.name.clone()))
        .collect();
    let object_type = find(args.get("tipo"), &items, "tipo de objeto")?;
    let level = level(model, args.get("planta"))?;
    let id = model
        .add_object(NewObject {
            level,
            object_type,
            position: point(args, "en")?,
            rotation: f(args, "giro").unwrap_or(0.0).to_radians(),
            base_offset: 0.0,
        })
        .map_err(|e| e.to_string())?;
    Ok(format!("Objeto {} colocado.", id.0))
}

fn add_room(model: &mut Model, args: &Value) -> R {
    let level = level(model, args.get("planta"))?;
    let at = point(args, "en")?;
    let outline = archisim_geom::room::room_outline(
        model,
        level,
        at,
        archisim_geom::room::Contour::InteriorFace,
    )
    .map_err(|e| format!("No hay un recinto cerrado por muros ahí: {e}."))?;
    let number = model.next_room_number(level);
    let id = model
        .add_room(NewRoom {
            level,
            number,
            name: args
                .get("nombre")
                .and_then(Value::as_str)
                .unwrap_or("Local")
                .to_string(),
            outline: outline.clone(),
            holes: Vec::new(),
            label: at,
            bounded: true,
        })
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "Local {} creado: {} m².",
        id.0,
        m(archisim_core::signed_area(&outline).abs())
    ))
}

fn ids(args: &Value) -> Vec<u64> {
    args.get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default()
}

fn move_elements(model: &mut Model, args: &Value) -> R {
    let d = archisim_core::Vec2::new(f(args, "dx").unwrap_or(0.0), f(args, "dy").unwrap_or(0.0));
    let mut done = 0;
    for id in ids(args) {
        if let Some(w) = model.wall(WallId(id)).cloned() {
            model
                .stretch_wall(w.id, w.start + d, w.end + d)
                .map_err(|e| e.to_string())?;
        } else if let Some(x) = model.slab(SlabId(id)).cloned() {
            let outline = x.outline.iter().map(|q| *q + d).collect();
            model
                .set_slab_outline(x.id, outline)
                .map_err(|e| e.to_string())?;
        } else if model.object(ObjectId(id)).is_some() {
            model
                .edit_object(ObjectId(id), |o| o.position = o.position + d)
                .map_err(|e| e.to_string())?;
        } else if let Some(mut r) = model.room(RoomId(id)).cloned() {
            r.outline.iter_mut().for_each(|q| *q = *q + d);
            r.label = r.label + d;
            r.bounded = false;
            model.set_room(r).map_err(|e| e.to_string())?;
        } else {
            return Err(format!("No sé mover el elemento {id}."));
        }
        done += 1;
    }
    Ok(format!("{done} elementos movidos."))
}

fn remove(model: &mut Model, args: &Value) -> R {
    let mut done = 0;
    for id in ids(args) {
        let r = if model.wall(WallId(id)).is_some() {
            model.remove_wall(WallId(id)).map(|_| ())
        } else if model.slab(SlabId(id)).is_some() {
            model.remove_slab(SlabId(id)).map(|_| ())
        } else if model.opening(OpeningId(id)).is_some() {
            model.remove_opening(OpeningId(id)).map(|_| ())
        } else if model.object(ObjectId(id)).is_some() {
            model.remove_object(ObjectId(id)).map(|_| ())
        } else if model.room(RoomId(id)).is_some() {
            model.remove_room(RoomId(id)).map(|_| ())
        } else {
            return Err(format!("No hay elemento que borrar con id {id}."));
        };
        r.map_err(|e| e.to_string())?;
        done += 1;
    }
    Ok(format!("{done} elementos borrados."))
}

fn review(model: &Model) -> String {
    let mut s = String::new();
    for l in model.levels() {
        for i in archisim_geom::wall_issues::wall_issues(model, l.id) {
            s += &match i {
                archisim_geom::wall_issues::WallIssue::Overlap { a, b, length } => format!(
                    "- {}: los muros {} y {} se solapan {} m\n",
                    l.name,
                    a.0,
                    b.0,
                    m(length)
                ),
                archisim_geom::wall_issues::WallIssue::Gap {
                    wall,
                    start,
                    other,
                    gap,
                    ..
                } => format!(
                    "- {}: el {} del muro {} se queda a {} m del muro {} sin tocarlo\n",
                    l.name,
                    if start { "inicio" } else { "final" },
                    wall.0,
                    m(gap),
                    other.0
                ),
            };
        }
    }
    let report = archisim_cte::check(model);
    let failing: Vec<String> = report
        .items
        .iter()
        .filter(|i| i.status == archisim_cte::Status::Fails)
        .map(|i| {
            format!(
                "{} ({}): {}; {} frente a {}",
                i.text,
                i.rule,
                archisim_cte::subject_name(model, i.subject),
                i.value,
                i.required
            )
        })
        .collect();
    if s.is_empty() && failing.is_empty() {
        return "No he encontrado problemas en los muros ni incumplimientos del CTE.".into();
    }
    let mut out = String::new();
    if !s.is_empty() {
        out += "Muros:\n";
        out += &s;
    }
    if !failing.is_empty() {
        out += "No cumple el CTE:\n";
        for f in failing {
            out += &format!("- {f}\n");
        }
    }
    out
}

fn table(model: &Model, args: &Value) -> R {
    let code = args.get("clase").and_then(Value::as_str).unwrap_or("");
    let kind = ScheduleKind::from_code(code).ok_or_else(|| {
        let codes: Vec<&str> = ScheduleKind::ALL.iter().map(|k| k.code()).collect();
        format!("La clase es una de: {}.", codes.join(", "))
    })?;
    Ok(archisim_plan::schedules::table(model, kind, None).csv())
}

fn measurements(model: &Model) -> String {
    let mut s = String::new();
    for (code, title, items) in archisim_plan::schedules::measurements(model) {
        s += &format!("{code} {title}\n");
        for i in items {
            s += &format!("  {} ({}): {:.2}\n", i.summary, i.unit, i.total());
        }
    }
    s
}

fn export_ifc(model: &Model, args: &Value) -> R {
    let path = args
        .get("ruta")
        .and_then(Value::as_str)
        .ok_or("Falta la «ruta».")?;
    let text = archisim_ifc::export_ifc(model, &archisim_ifc::ExportOptions::default());
    std::fs::write(path, text).map_err(|e| format!("No se pudo escribir {path}: {e}."))?;
    Ok(format!("IFC escrito en {path}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_drawn_by_an_agent() {
        let mut m = archisim_library::new_project("Prueba");
        let r = call(&mut m, "resumen", &json!({}));
        assert!(!r.error && r.text.contains("Plantas"), "{}", r.text);
        let wall = m.wall_types().next().unwrap().name.clone();
        let level = m.levels()[0].name.clone();
        for (a, b) in [
            ([0.0, 0.0], [5.0, 0.0]),
            ([5.0, 0.0], [5.0, 4.0]),
            ([5.0, 4.0], [0.0, 4.0]),
            ([0.0, 4.0], [0.0, 0.0]),
        ] {
            let r = call(
                &mut m,
                "crear_muro",
                &json!({"tipo": wall, "planta": level, "desde": a, "hasta": b}),
            );
            assert!(!r.error, "{}", r.text);
        }
        assert_eq!(m.walls().count(), 4);
        let w = m.walls().next().unwrap().id.0;
        let door = m
            .opening_types()
            .find(|t| t.is_door())
            .unwrap()
            .name
            .clone();
        let r = call(
            &mut m,
            "colocar_hueco",
            &json!({"muro": w, "tipo": door, "a_lo_largo": 2.5}),
        );
        assert!(!r.error, "{}", r.text);
        let r = call(
            &mut m,
            "crear_local",
            &json!({"planta": level, "en": [2.0, 2.0], "nombre": "Salón"}),
        );
        assert!(!r.error, "{}", r.text);
        assert_eq!(m.rooms().count(), 1);
        // Wrong names say what there is.
        let r = call(
            &mut m,
            "crear_muro",
            &json!({"tipo": "zzz", "planta": level, "desde": [0, 0], "hasta": [1, 0]}),
        );
        assert!(r.error && r.text.contains("Hay:"), "{}", r.text);
        // Read: tables, the CTE, the review.
        for (tool, args) in [
            ("tabla", json!({"clase": "materials"})),
            ("comprobar_cte", json!({})),
            ("revisar", json!({})),
            ("mediciones", json!({})),
            ("elementos", json!({"clase": "muros"})),
            ("tipos", json!({"clase": "muro"})),
        ] {
            let r = call(&mut m, tool, &args);
            assert!(!r.error, "{tool}: {}", r.text);
        }
        // Every tool has a schema that is an object.
        for t in tools() {
            assert_eq!(t.schema["type"], "object", "{}", t.name);
        }
    }
}
