//! The second round of tools: types and materials, roofs, stairs, levels,
//! sections, dimensions and sheets.

use archisim_core::{
    CutPattern, Layer, LayerFunction, LevelId, Model, NewDimension, NewRoof, NewSection, NewSheet,
    NewStair, NewViewport, OpeningId, SectionKind, SlabId, StairDesign, StairUse, WallFunction,
    WallId, WallTop, WallTypeId,
};
use serde_json::{json, Value};

use crate::{f, find, level, m, point, point_of, R};

/// The JSON Schemas of these tools, as `(name, description, schema, changes)`.
pub(crate) fn tools() -> Vec<(&'static str, &'static str, Value, bool)> {
    let name_or_id = |d: &str| json!({"type": ["string", "integer"], "description": d});
    let point = |d: &str| json!({"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2, "description": d});
    let layer = json!({
        "type": "object",
        "properties": {
            "material": {"type": "string", "description": "Nombre del material; si no existe se crea"},
            "espesor": {"type": "number", "description": "Espesor en metros"},
            "funcion": {"type": "string", "enum": ["estructura", "soporte", "aislamiento", "camara", "membrana", "acabado"]},
        },
        "required": ["material", "espesor"],
    });
    vec![
        (
            "materiales",
            "Los materiales del proyecto, con su id y su clase.",
            json!({"type": "object", "properties": {}}),
            false,
        ),
        (
            "crear_tipo_muro",
            "Crea un tipo de muro capa a capa, de exterior a interior. Los materiales que no existan se crean. Da el id del tipo nuevo.",
            json!({
                "type": "object",
                "properties": {
                    "nombre": {"type": "string"},
                    "exterior": {"type": "boolean", "description": "Muro de fachada (true) o interior (false)"},
                    "capas": {"type": "array", "items": layer, "minItems": 1},
                },
                "required": ["nombre", "capas"],
            }),
            true,
        ),
        (
            "editar_tipo_muro",
            "Cambia las capas (de exterior a interior) o el nombre de un tipo de muro; todos los muros de ese tipo cambian.",
            json!({
                "type": "object",
                "properties": {
                    "tipo": name_or_id("Tipo de muro (id o nombre)"),
                    "nombre": {"type": "string"},
                    "capas": {"type": "array", "items": layer, "minItems": 1},
                },
                "required": ["tipo"],
            }),
            true,
        ),
        (
            "cambiar_tipo",
            "Cambia el tipo de unos muros, forjados o puertas y ventanas: por sus ids, o todos los de un tipo («de_tipo»). El tipo nuevo es de la misma clase.",
            json!({
                "type": "object",
                "properties": {
                    "ids": {"type": "array", "items": {"type": "integer"}},
                    "de_tipo": name_or_id("Cambiar todos los elementos de este tipo"),
                    "a_tipo": name_or_id("El tipo nuevo (id, nombre o marca)"),
                },
                "required": ["a_tipo"],
            }),
            true,
        ),
        (
            "crear_planta",
            "Añade una planta (nivel) a una cota en metros.",
            json!({
                "type": "object",
                "properties": {"nombre": {"type": "string"}, "cota": {"type": "number"}},
                "required": ["nombre", "cota"],
            }),
            true,
        ),
        (
            "crear_cubierta",
            "Crea una cubierta inclinada sobre un contorno: pendiente en grados en todos los lados (0 en un lado: hastial), vuelo del alero y altura de su arranque sobre la planta.",
            json!({
                "type": "object",
                "properties": {
                    "tipo": name_or_id("Tipo de cubierta o forjado (id o nombre); sin él, el primero que sirva"),
                    "planta": name_or_id("Planta"),
                    "contorno": {"type": "array", "items": point("Esquina [x, y]"), "minItems": 3},
                    "pendiente": {"type": "number", "description": "Grados (por defecto 30)"},
                    "pendientes": {"type": "array", "items": {"type": "number"}, "description": "Una por lado, en grados; 0 = hastial"},
                    "vuelo": {"type": "number", "description": "Alero en metros (por defecto 0,5)"},
                    "arranque": {"type": "number", "description": "Altura sobre la planta en metros (por defecto 3)"},
                },
                "required": ["planta", "contorno"],
            }),
            true,
        ),
        (
            "crear_escalera",
            "Crea una escalera recta de un tramo de «desde» (primer peldaño) a «hasta», que sube una altura (por defecto, hasta la planta siguiente).",
            json!({
                "type": "object",
                "properties": {
                    "planta": name_or_id("Planta donde arranca"),
                    "desde": point("Pie de la escalera [x, y]"),
                    "hasta": point("Llegada [x, y]"),
                    "ancho": {"type": "number", "description": "Metros (por defecto 1)"},
                    "altura": {"type": "number", "description": "Metros que sube"},
                },
                "required": ["planta", "desde", "hasta"],
            }),
            true,
        ),
        (
            "crear_seccion",
            "Crea una sección (o un alzado) entre dos puntos de la planta; mira a la izquierda de la línea, de «desde» a «hasta».",
            json!({
                "type": "object",
                "properties": {
                    "nombre": {"type": "string"},
                    "desde": point("[x, y]"),
                    "hasta": point("[x, y]"),
                    "alzado": {"type": "boolean"},
                    "profundidad": {"type": "number", "description": "Lo que ve más allá de la línea, m (por defecto 20)"},
                },
                "required": ["nombre", "desde", "hasta"],
            }),
            true,
        ),
        (
            "acotar",
            "Pone una cota en planta por unos puntos; mide en la dirección dada (por defecto, la de los dos primeros puntos) y su línea pasa por «linea». Las cotas sobre esquinas de muros o jambas siguen a lo que miden.",
            json!({
                "type": "object",
                "properties": {
                    "planta": name_or_id("Planta"),
                    "puntos": {"type": "array", "items": point("[x, y]"), "minItems": 2},
                    "direccion": point("Dirección [dx, dy]"),
                    "linea": point("Un punto por el que pasa la línea de cota"),
                },
                "required": ["planta", "puntos", "linea"],
            }),
            true,
        ),
        (
            "crear_plano",
            "Crea un plano (hoja) con la planta de cada nivel pedido o una sección, a una escala.",
            json!({
                "type": "object",
                "properties": {
                    "numero": {"type": "string", "description": "Por ejemplo A-01"},
                    "nombre": {"type": "string"},
                    "plantas": {"type": "array", "items": name_or_id("Planta")},
                    "secciones": {"type": "array", "items": name_or_id("Sección (nombre o id)")},
                    "escala": {"type": "number", "description": "Denominador: 50, 100… (por defecto 100)"},
                    "formato": {"type": "string", "enum": ["A3", "A2", "A1"], "description": "Por defecto A2"},
                },
                "required": ["numero", "nombre"],
            }),
            true,
        ),
    ]
}

/// Runs one of these tools; `None` if it is not one of them.
pub(crate) fn call(model: &mut Model, name: &str, args: &Value) -> Option<R> {
    Some(match name {
        "materiales" => Ok(materials(model)),
        "crear_tipo_muro" => new_wall_type(model, args),
        "editar_tipo_muro" => edit_wall_type(model, args),
        "cambiar_tipo" => change_type(model, args),
        "crear_planta" => {
            let name = args
                .get("nombre")
                .and_then(Value::as_str)
                .unwrap_or("Planta");
            let z = f(args, "cota").unwrap_or(0.0);
            let id = model.add_level(name, z);
            Ok(format!("Planta {} «{name}» a {} m.", id.0, m(z)))
        }
        "crear_cubierta" => roof(model, args),
        "crear_escalera" => stair(model, args),
        "crear_seccion" => section(model, args),
        "acotar" => dimension(model, args),
        "crear_plano" => sheet(model, args),
        _ => return None,
    })
}

fn materials(model: &Model) -> String {
    let mut s = String::new();
    for x in model.materials() {
        s += &format!("- {} «{}» ({})\n", x.id.0, x.name, x.category);
    }
    s
}

fn layer_function(v: Option<&str>, name: &str) -> LayerFunction {
    let text = v.unwrap_or("").to_lowercase();
    let n = name.to_lowercase();
    match text.as_str() {
        "estructura" => LayerFunction::Structure,
        "soporte" => LayerFunction::Substrate,
        "aislamiento" => LayerFunction::Insulation,
        "camara" | "cámara" => LayerFunction::AirGap,
        "membrana" => LayerFunction::Membrane,
        "acabado" => LayerFunction::Finish,
        _ if n.contains("lana")
            || n.contains("aisla")
            || n.contains("xps")
            || n.contains("eps") =>
        {
            LayerFunction::Insulation
        }
        _ if n.contains("cámara") || n.contains("camara") => LayerFunction::AirGap,
        _ if n.contains("barrera") || n.contains("lámina") || n.contains("membrana") => {
            LayerFunction::Membrane
        }
        _ if n.contains("ladrillo")
            || n.contains("hormigón")
            || n.contains("bloque")
            || n.contains("steel")
            || n.contains("madera") =>
        {
            LayerFunction::Structure
        }
        _ => LayerFunction::Finish,
    }
}

/// A material by name, made if there is none (with a cut pattern and a
/// class from its name).
fn material(model: &mut Model, name: &str) -> archisim_core::MaterialId {
    let low = name.trim().to_lowercase();
    if let Some(x) = model
        .materials()
        .find(|x| x.name.to_lowercase() == low)
        .or_else(|| {
            model
                .materials()
                .find(|x| x.name.to_lowercase().contains(&low))
        })
    {
        return x.id;
    }
    let (class, pattern, colour) =
        if low.contains("lana") || low.contains("aisla") || low.contains("xps") {
            ("insulation", CutPattern::Insulation, [240, 220, 120])
        } else if low.contains("hormig") {
            ("concrete", CutPattern::Cross, [190, 190, 190])
        } else if low.contains("ladrillo") || low.contains("bloque") {
            ("brick", CutPattern::Diagonal, [200, 120, 90])
        } else if low.contains("mortero") || low.contains("yeso") || low.contains("enlucido") {
            ("plaster", CutPattern::Dots, [235, 230, 220])
        } else if low.contains("cámara") || low.contains("camara") {
            ("air", CutPattern::Empty, [255, 255, 255])
        } else {
            ("generic", CutPattern::Solid, [210, 210, 210])
        };
    model.add_material(name.trim(), class, colour, pattern)
}

fn layers(model: &mut Model, args: &Value) -> Result<Vec<Layer>, String> {
    let list = args
        .get("capas")
        .and_then(Value::as_array)
        .ok_or("Faltan las «capas».")?;
    let mut out = Vec::new();
    for c in list {
        let name = c
            .get("material")
            .and_then(Value::as_str)
            .ok_or("Cada capa necesita su «material».")?;
        let thickness = c
            .get("espesor")
            .and_then(Value::as_f64)
            .ok_or("Cada capa necesita su «espesor» en metros.")?;
        if !(0.0001..=3.0).contains(&thickness) {
            return Err(format!(
                "Espesor raro en «{name}»: {thickness} m (¿en metros?)."
            ));
        }
        let function = layer_function(c.get("funcion").and_then(Value::as_str), name);
        out.push(Layer {
            material: material(model, name),
            thickness,
            function,
        });
    }
    Ok(out)
}

fn wall_type_of(model: &Model, v: Option<&Value>) -> Result<WallTypeId, String> {
    let items: Vec<_> = model
        .wall_types()
        .map(|t| (t.id, t.id.0, t.name.clone()))
        .collect();
    find(v, &items, "tipo de muro")
}

fn new_wall_type(model: &mut Model, args: &Value) -> R {
    let name = args
        .get("nombre")
        .and_then(Value::as_str)
        .unwrap_or("Muro nuevo")
        .to_string();
    let function = if args
        .get("exterior")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        WallFunction::Exterior
    } else {
        WallFunction::Interior
    };
    let layers = layers(model, args)?;
    let total: f64 = layers.iter().map(|l| l.thickness).sum();
    let id = model
        .add_wall_type(name.clone(), function, layers)
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "Tipo de muro {} «{name}» creado: {} cm.",
        id.0,
        (total * 100.0 * 10.0).round() / 10.0
    ))
}

fn edit_wall_type(model: &mut Model, args: &Value) -> R {
    let id = wall_type_of(model, args.get("tipo"))?;
    let t = model.wall_type(id).ok_or("No hay ese tipo.")?.clone();
    let name = args
        .get("nombre")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or(t.name.clone());
    let layers = if args.get("capas").is_some() {
        layers(model, args)?
    } else {
        t.layers.clone()
    };
    model
        .edit_wall_type(id, name.clone(), t.function, layers)
        .map_err(|e| e.to_string())?;
    let users = model.walls().filter(|w| w.wall_type == id).count();
    Ok(format!("Tipo «{name}» cambiado; lo usan {users} muros."))
}

fn change_type(model: &mut Model, args: &Value) -> R {
    let mut ids: Vec<u64> = args
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default();
    let target = args.get("a_tipo");
    // Whose type: walls, slabs or openings, from the ids or from «de_tipo».
    if let Some(from) = args.get("de_tipo").filter(|v| !v.is_null()) {
        if let Ok(t) = wall_type_of(model, Some(from)) {
            ids.extend(model.walls().filter(|w| w.wall_type == t).map(|w| w.id.0));
        } else {
            let slabs: Vec<_> = model
                .slab_types()
                .map(|t| (t.id, t.id.0, t.name.clone()))
                .collect();
            if let Ok(t) = find(Some(from), &slabs, "tipo de forjado") {
                ids.extend(model.slabs().filter(|x| x.slab_type == t).map(|x| x.id.0));
            } else {
                let ops: Vec<_> = model
                    .opening_types()
                    .flat_map(|t| {
                        [
                            (t.id, t.id.0, t.name.clone()),
                            (t.id, t.id.0, t.mark.clone()),
                        ]
                    })
                    .collect();
                let t = find(Some(from), &ops, "tipo")?;
                ids.extend(
                    model
                        .openings()
                        .filter(|o| o.opening_type == t)
                        .map(|o| o.id.0),
                );
            }
        }
    }
    if ids.is_empty() {
        return Err("No hay elementos que cambiar: da «ids» o «de_tipo».".into());
    }
    let mut done = 0;
    for id in ids {
        if model.wall(WallId(id)).is_some() {
            let t = wall_type_of(model, target)?;
            model
                .set_wall_type(WallId(id), t)
                .map_err(|e| e.to_string())?;
        } else if model.slab(SlabId(id)).is_some() {
            let items: Vec<_> = model
                .slab_types()
                .map(|t| (t.id, t.id.0, t.name.clone()))
                .collect();
            let t = find(target, &items, "tipo de forjado")?;
            model
                .set_slab_type(SlabId(id), t)
                .map_err(|e| e.to_string())?;
        } else if model.opening(OpeningId(id)).is_some() {
            let items: Vec<_> = model
                .opening_types()
                .flat_map(|t| {
                    [
                        (t.id, t.id.0, t.name.clone()),
                        (t.id, t.id.0, t.mark.clone()),
                    ]
                })
                .collect();
            let t = find(target, &items, "tipo de puerta o ventana")?;
            model
                .set_opening_type(OpeningId(id), t)
                .map_err(|e| e.to_string())?;
        } else {
            return Err(format!("El elemento {id} no es un muro, forjado ni hueco."));
        }
        done += 1;
    }
    Ok(format!("{done} elementos cambiados de tipo."))
}

fn outline(args: &Value, key: &str) -> Result<Vec<archisim_core::Point2>, String> {
    let mut pts: Vec<_> = args
        .get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| point_of(Some(v))).collect())
        .unwrap_or_default();
    if pts.len() < 3 {
        return Err(format!("«{key}» necesita al menos tres esquinas [x, y]."));
    }
    if archisim_core::signed_area(&pts) < 0.0 {
        pts.reverse();
    }
    Ok(pts)
}

fn roof(model: &mut Model, args: &Value) -> R {
    let level = level(model, args.get("planta"))?;
    let pts = outline(args, "contorno")?;
    let items: Vec<_> = model
        .slab_types()
        .map(|t| (t.id, t.id.0, t.name.clone()))
        .collect();
    let roof_type = match args.get("tipo").filter(|v| !v.is_null()) {
        Some(v) => find(Some(v), &items, "tipo de cubierta")?,
        None => {
            model
                .slab_types()
                .find(|t| t.name.to_lowercase().contains("cubierta"))
                .or_else(|| model.slab_types().next())
                .ok_or("No hay tipos de forjado.")?
                .id
        }
    };
    let slope = f(args, "pendiente").unwrap_or(30.0);
    let slopes: Vec<Option<f64>> = match args.get("pendientes").and_then(Value::as_array) {
        Some(a) => a
            .iter()
            .map(|v| {
                v.as_f64()
                    .filter(|d| *d > 0.01)
                    .map(|d| d.to_radians().tan())
            })
            .collect(),
        None => vec![Some(slope.to_radians().tan())],
    };
    let id = model
        .add_roof(NewRoof {
            roof_type,
            level,
            outline: pts,
            slopes,
            base_offset: f(args, "arranque").unwrap_or(3.0),
            overhang: f(args, "vuelo").unwrap_or(0.5),
        })
        .map_err(|e| e.to_string())?;
    Ok(format!("Cubierta {} creada.", id.0))
}

fn next_level_above(model: &Model, level: LevelId) -> Option<f64> {
    let z = model.level(level)?.elevation;
    model
        .levels()
        .into_iter()
        .map(|l| l.elevation - z)
        .filter(|d| *d > 0.5)
        .fold(None, |a: Option<f64>, d| Some(a.map_or(d, |a| a.min(d))))
}

fn stair(model: &mut Model, args: &Value) -> R {
    let level = level(model, args.get("planta"))?;
    let (a, b) = (point(args, "desde")?, point(args, "hasta")?);
    let height = f(args, "altura")
        .or_else(|| next_level_above(model, level))
        .unwrap_or(3.0);
    let material = model
        .materials()
        .find(|x| x.category == "concrete")
        .or_else(|| model.materials().next())
        .ok_or("No hay materiales.")?
        .id;
    let id = model
        .add_stair(NewStair {
            level,
            path: vec![a, b],
            width: f(args, "ancho").unwrap_or(1.0),
            going: 0.28,
            base_offset: 0.0,
            top: WallTop::Unconnected,
            height,
            waist: 0.15,
            material,
            usage: StairUse::default(),
            design: StairDesign::default(),
        })
        .map_err(|e| e.to_string())?;
    let s = model.stairs().find(|s| s.id == id);
    let note = s
        .map(|s| {
            s.issues()
                .into_iter()
                .map(|i| format!("{i:?}"))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(if note.is_empty() {
        format!("Escalera {} creada: sube {} m.", id.0, m(height))
    } else {
        format!("Escalera {} creada; avisos: {}.", id.0, note.join("; "))
    })
}

fn section(model: &mut Model, args: &Value) -> R {
    let elevation = args.get("alzado").and_then(Value::as_bool).unwrap_or(false);
    let name = args
        .get("nombre")
        .and_then(Value::as_str)
        .unwrap_or("A")
        .to_string();
    let id = model
        .add_section(NewSection {
            name: name.clone(),
            kind: if elevation {
                SectionKind::Elevation
            } else {
                SectionKind::Section
            },
            start: point(args, "desde")?,
            end: point(args, "hasta")?,
            depth: f(args, "profundidad").unwrap_or(20.0),
        })
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "{} «{name}» creada (id {}).",
        if elevation { "Alzado" } else { "Sección" },
        id.0
    ))
}

fn dimension(model: &mut Model, args: &Value) -> R {
    let level = level(model, args.get("planta"))?;
    let points: Vec<_> = args
        .get("puntos")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| point_of(Some(v))).collect())
        .unwrap_or_default();
    if points.len() < 2 {
        return Err("Hacen falta dos puntos o más.".into());
    }
    let direction = point_of(args.get("direccion")).unwrap_or(archisim_core::Point2::new(
        points[1].x - points[0].x,
        points[1].y - points[0].y,
    ));
    let id = model
        .add_dimension(NewDimension {
            level,
            points,
            direction,
            position: point(args, "linea")?,
            section: None,
        })
        .map_err(|e| e.to_string())?;
    let values: Vec<String> = model
        .dimension(id)
        .map(|d| d.values().iter().map(|v| m(*v)).collect())
        .unwrap_or_default();
    Ok(format!("Cota {} puesta: {} m.", id.0, values.join(" + ")))
}

fn sheet(model: &mut Model, args: &Value) -> R {
    let (w, h) = match args.get("formato").and_then(Value::as_str).unwrap_or("A2") {
        "A3" => (420.0, 297.0),
        "A1" => (841.0, 594.0),
        _ => (594.0, 420.0),
    };
    let sheet = model
        .add_sheet(NewSheet {
            number: args
                .get("numero")
                .and_then(Value::as_str)
                .unwrap_or("A-01")
                .to_string(),
            name: args
                .get("nombre")
                .and_then(Value::as_str)
                .unwrap_or("Plano")
                .to_string(),
            width: w,
            height: h,
        })
        .map_err(|e| e.to_string())?;
    let scale = f(args, "escala").unwrap_or(100.0);
    let mut views: Vec<(LevelId, Option<archisim_core::SectionId>)> = Vec::new();
    for v in args
        .get("plantas")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        views.push((level(model, Some(v))?, None));
    }
    let sections: Vec<_> = model
        .sections()
        .map(|s| (s.id, s.id.0, s.name.clone()))
        .collect();
    let base = model
        .levels()
        .first()
        .map(|l| l.id)
        .ok_or("No hay plantas.")?;
    for v in args
        .get("secciones")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        views.push((base, Some(find(Some(v), &sections, "sección")?)));
    }
    if views.is_empty() {
        views.push((base, None));
    }
    // Side by side across the sheet.
    let n = views.len() as f64;
    for (i, (level, section)) in views.into_iter().enumerate() {
        let x = w / 1000.0 * (i as f64 + 0.5) / n;
        model
            .add_viewport(NewViewport {
                sheet,
                level,
                section,
                axo: None,
                scale,
                cut_plane: 1.0,
                crop: None,
                centre: archisim_core::Point2::new(x, h / 2000.0 + 0.02),
            })
            .map_err(|e| e.to_string())?;
    }
    Ok(format!(
        "Plano {} creado con {} vistas a 1:{}.",
        sheet.0, n, scale
    ))
}
