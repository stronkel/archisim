//! A dwelling from a brief: its rooms and their areas laid out in bands —
//! the day rooms (living, dining, kitchen) along the main facade, the night
//! rooms (bedrooms, bathrooms) behind, a corridor between them — then
//! built: facade, partitions, doors, windows and rooms. Three options are
//! offered (bands one way or the other, rooms in either order) for the
//! architect, or the assistant, to look at and choose.

use archisim_core::{
    Hand, Model, NewOpening, NewRoom, NewWall, Point2, ReferenceLine, WallId, WallSide, WallTop,
    WallTypeId,
};
use serde_json::{json, Value};

use crate::{f, find, level, m, point_of, Picture, R};

pub(crate) fn tools() -> Vec<(&'static str, &'static str, Value, bool)> {
    let room = json!({
        "type": "object",
        "properties": {
            "nombre": {"type": "string", "description": "Salón-cocina, Dormitorio 1, Baño…"},
            "superficie": {"type": "number", "description": "m² útiles"},
        },
        "required": ["nombre", "superficie"],
    });
    let common = json!({
        "estancias": {"type": "array", "items": room, "minItems": 1},
        "planta": {"type": ["string", "integer"]},
        "origen": {"type": "array", "items": {"type": "number"}, "description": "Esquina suroeste [x, y] (por defecto 0, 0)"},
        "ancho": {"type": "number", "description": "Ancho de fachada, m; sin él, uno proporcionado"},
        "pasillo": {"type": "number", "description": "Ancho del pasillo, m (por defecto 1)"},
        "tipo_fachada": {"type": ["string", "integer"]},
        "tipo_tabique": {"type": ["string", "integer"]},
        "altura": {"type": "number", "description": "m (por defecto 2,7)"},
    });
    let mut propose = json!({"type": "object", "properties": common.clone(), "required": ["estancias", "planta"]});
    let mut build = propose.clone();
    build["properties"]["opcion"] =
        json!({"type": "integer", "description": "1, 2 o 3, de «proponer_distribucion»"});
    propose["properties"]
        .as_object_mut()
        .map(|o| o.remove("tipo_fachada"));
    vec![
        (
            "proponer_distribucion",
            "Propone tres distribuciones de una vivienda de una planta a partir de un programa de necesidades (estancias y superficies): zona de día a la fachada principal (la de abajo en planta), zona de noche detrás y pasillo entre ellas. Devuelve la planta de cada opción en imagen sin cambiar el proyecto. Elige una y constrúyela con «distribuir_vivienda».",
            propose,
            false,
        ),
        (
            "distribuir_vivienda",
            "Construye una de las distribuciones de «proponer_distribucion»: fachada, tabiques, puertas, ventanas, la puerta de entrada y los locales con su nombre.",
            build,
            true,
        ),
    ]
}

pub(crate) fn call(
    model: &mut Model,
    name: &str,
    args: &Value,
) -> Option<Result<(String, Vec<Picture>), String>> {
    Some(match name {
        "proponer_distribucion" => propose(model, args),
        "distribuir_vivienda" => {
            let option = args
                .get("opcion")
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .clamp(1, 3) as usize;
            plan(args, option).and_then(|p| build(model, args, &p).map(|t| (t, Vec::new())))
        }
        _ => return None,
    })
}

#[derive(Debug, Clone)]
struct Brief {
    name: String,
    area: f64,
    day: bool,
}

/// A room placed: its name and rectangle (x0, y0, x1, y1) in metres from
/// the house's south-west corner, by the axes of its walls.
#[derive(Debug, Clone)]
pub struct Placed {
    pub name: String,
    pub rect: (f64, f64, f64, f64),
    pub day: bool,
}

/// A layout: the outline (width × depth), the rooms, the corridor if any
/// (its y band) and which way the day rooms face.
#[derive(Debug, Clone)]
pub struct Layout {
    pub width: f64,
    pub depth: f64,
    pub rooms: Vec<Placed>,
    pub corridor: Option<(f64, f64)>,
    /// Day band along y = 0 (the main facade, at the bottom of the plan).
    pub day_south: bool,
}

fn is_day(name: &str) -> bool {
    let n = name.to_lowercase();
    ["salón", "salon", "estar", "comedor", "cocina"]
        .iter()
        .any(|k| n.contains(k))
}

fn briefs(args: &Value) -> Result<Vec<Brief>, String> {
    let list = args
        .get("estancias")
        .and_then(Value::as_array)
        .ok_or("Faltan las «estancias».")?;
    let mut out = Vec::new();
    for r in list {
        let name = r
            .get("nombre")
            .and_then(Value::as_str)
            .ok_or("Cada estancia necesita su «nombre».")?;
        let area = r
            .get("superficie")
            .and_then(Value::as_f64)
            .ok_or("Cada estancia necesita su «superficie».")?;
        if !(1.0..=200.0).contains(&area) {
            return Err(format!("Superficie rara para «{name}»: {area} m²."));
        }
        out.push(Brief {
            name: name.into(),
            area,
            day: is_day(name),
        });
    }
    Ok(out)
}

fn round(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

/// The layout of an option: 1, day band south and rooms as listed; 2, day
/// band north; 3, day band south with the rooms in the other order.
pub fn layout(rooms: &[(String, f64)], width: Option<f64>, corridor: f64, option: usize) -> Layout {
    let rooms: Vec<Brief> = rooms
        .iter()
        .map(|(n, a)| Brief {
            name: n.clone(),
            area: *a,
            day: is_day(n),
        })
        .collect();
    let mut day: Vec<&Brief> = rooms.iter().filter(|r| r.day).collect();
    let mut night: Vec<&Brief> = rooms.iter().filter(|r| !r.day).collect();
    if day.is_empty() {
        // A brief without day rooms: the largest room faces the street.
        let big = night
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.area.total_cmp(&b.1.area))
            .map(|x| x.0)
            .unwrap_or(0);
        day.push(night.remove(big));
    }
    if option == 3 {
        day.reverse();
        night.reverse();
    }
    let c = if night.len() >= 2 { corridor } else { 0.0 };
    let total: f64 = rooms.iter().map(|r| r.area).sum();
    // Depth ≈ 0,65 × width: 0,65·W² − c·W − A = 0.
    let w = width.unwrap_or_else(|| round((c + (c * c + 4.0 * 0.65 * total).sqrt()) / 1.3, 0.05));
    let a_day: f64 = day.iter().map(|r| r.area).sum();
    let a_night: f64 = night.iter().map(|r| r.area).sum();
    let (dd, dn) = (
        round(a_day / w, 0.05).max(2.5),
        if night.is_empty() {
            0.0
        } else {
            round(a_night / w, 0.05).max(2.5)
        },
    );
    let depth = dd + c + dn;
    let day_south = option != 2;
    let (day_y, night_y) = if day_south {
        (0.0, dd + c)
    } else {
        (dn + c, 0.0)
    };
    let mut placed = Vec::new();
    let band = |list: &[&Brief], y0: f64, d: f64, placed: &mut Vec<Placed>| {
        let total: f64 = list.iter().map(|r| r.area).sum();
        let mut x = 0.0;
        for (i, r) in list.iter().enumerate() {
            let x1 = if i + 1 == list.len() {
                w
            } else {
                round(x + w * r.area / total, 0.05)
            };
            placed.push(Placed {
                name: r.name.clone(),
                rect: (x, y0, x1, y0 + d),
                day: r.day,
            });
            x = x1;
        }
    };
    band(&day, day_y, dd, &mut placed);
    if !night.is_empty() {
        band(&night, night_y, dn, &mut placed);
    }
    let corridor = (c > 0.0).then_some(if day_south {
        (dd, dd + c)
    } else {
        (dn, dn + c)
    });
    Layout {
        width: w,
        depth,
        rooms: placed,
        corridor,
        day_south,
    }
}

fn plan(args: &Value, option: usize) -> Result<Layout, String> {
    let b = briefs(args)?;
    let rooms: Vec<(String, f64)> = b.iter().map(|r| (r.name.clone(), r.area)).collect();
    Ok(layout(
        &rooms,
        f(args, "ancho"),
        f(args, "pasillo").unwrap_or(1.0),
        option,
    ))
}

fn propose(model: &Model, args: &Value) -> Result<(String, Vec<Picture>), String> {
    let mut text = String::new();
    let mut pictures = Vec::new();
    for option in 1..=3 {
        let p = plan(args, option)?;
        let mut copy = model.clone();
        // Into an empty level of the copy, to see it alone.
        let l = copy.add_level(format!("Opción {option}"), 1000.0 + option as f64 * 10.0);
        let mut a = args.clone();
        a["planta"] = json!(l.0);
        build(&mut copy, &a, &p)?;
        let (_, pic) = crate::see::see(
            &copy,
            &json!({"vista": "planta", "planta": l.0, "escala": 100}),
        )?;
        pictures.push(pic);
        text += &format!(
            "Opción {option}: {} × {} m ({} m² construidos), zona de día al {}{}{}.\n",
            m(p.width),
            m(p.depth),
            m(p.width * p.depth),
            if p.day_south {
                "sur (abajo)"
            } else {
                "norte (arriba)"
            },
            if p.corridor.is_some() {
                ", con pasillo"
            } else {
                ", sin pasillo"
            },
            if option == 3 {
                ", estancias en el orden contrario"
            } else {
                ""
            },
        );
        for r in &p.rooms {
            let (x0, y0, x1, y1) = r.rect;
            text += &format!(
                "  - {}: {} × {} m entre ejes\n",
                r.name,
                m(x1 - x0),
                m(y1 - y0)
            );
        }
    }
    text += "Las imágenes van en el mismo orden. Construye la elegida con «distribuir_vivienda» y «opcion».";
    Ok((text, pictures))
}

fn wall_type(model: &Model, v: Option<&Value>, exterior: bool) -> Result<WallTypeId, String> {
    if let Some(v) = v.filter(|v| !v.is_null()) {
        let items: Vec<_> = model
            .wall_types()
            .map(|t| (t.id, t.id.0, t.name.clone()))
            .collect();
        return find(Some(v), &items, "tipo de muro");
    }
    let mut types: Vec<_> = model
        .wall_types()
        .filter(|t| (t.function == archisim_core::WallFunction::Exterior) == exterior)
        .collect();
    if types.is_empty() {
        types = model.wall_types().collect();
    }
    let pick = if exterior {
        types
            .iter()
            .max_by(|a, b| a.thickness().total_cmp(&b.thickness()))
    } else {
        types
            .iter()
            .min_by(|a, b| a.thickness().total_cmp(&b.thickness()))
    };
    pick.map(|t| t.id)
        .ok_or("El proyecto no tiene tipos de muro.".into())
}

/// Builds a layout: facade, partitions, doors, windows and rooms.
fn build(model: &mut Model, args: &Value, p: &Layout) -> R {
    let level = level(model, args.get("planta"))?;
    let o = point_of(args.get("origen")).unwrap_or(Point2::new(0.0, 0.0));
    let at = |x: f64, y: f64| Point2::new(o.x + x, o.y + y);
    let height = f(args, "altura").unwrap_or(2.7);
    let facade = wall_type(model, args.get("tipo_fachada"), true)?;
    let partition = wall_type(model, args.get("tipo_tabique"), false)?;
    let wall = |model: &mut Model, t: WallTypeId, a: Point2, b: Point2| -> Result<WallId, String> {
        model
            .add_wall(NewWall {
                wall_type: t,
                level,
                start: a,
                end: b,
                reference: ReferenceLine::Center,
                height,
                base_offset: 0.0,
                bulge: 0.0,
                top: WallTop::Unconnected,
            })
            .map_err(|e| e.to_string())
    };
    let (w, d) = (p.width, p.depth);
    // Facade, clockwise from the south-west corner: the exterior face of
    // a wall is on its left.
    let west = wall(model, facade, at(0.0, 0.0), at(0.0, d))?;
    let north = wall(model, facade, at(0.0, d), at(w, d))?;
    let east = wall(model, facade, at(w, d), at(w, 0.0))?;
    let south = wall(model, facade, at(w, 0.0), at(0.0, 0.0))?;
    let _ = east;
    // The lines between the bands, across the whole width.
    let mut bands: Vec<(f64, WallId)> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for r in &p.rooms {
        for y in [r.rect.1, r.rect.3] {
            if y > 0.01 && y < d - 0.01 && !ys.iter().any(|q| (q - y).abs() < 0.01) {
                ys.push(y);
            }
        }
    }
    if let Some((a, b)) = p.corridor {
        for y in [a, b] {
            if !ys.iter().any(|q| (q - y).abs() < 0.01) {
                ys.push(y);
            }
        }
    }
    ys.sort_by(f64::total_cmp);
    for y in ys {
        bands.push((y, wall(model, partition, at(0.0, y), at(w, y))?));
    }
    // Between the rooms of a band.
    for r in &p.rooms {
        let (_, y0, x1, y1) = r.rect;
        if x1 < w - 0.01 {
            wall(model, partition, at(x1, y0), at(x1, y1))?;
        }
    }
    let door_types: Vec<(archisim_core::OpeningTypeId, f64, String)> = model
        .opening_types()
        .filter(|t| t.is_door())
        .map(|t| (t.id, t.width, t.name.to_lowercase()))
        .collect();
    let window_types: Vec<(archisim_core::OpeningTypeId, f64)> = model
        .opening_types()
        .filter(|t| !t.is_door())
        .map(|t| (t.id, t.width))
        .collect();
    let nearest = |list: &[(archisim_core::OpeningTypeId, f64)], want: f64| {
        list.iter()
            .min_by(|a, b| (a.1 - want).abs().total_cmp(&(b.1 - want).abs()))
            .map(|x| x.0)
    };
    let doors: Vec<(archisim_core::OpeningTypeId, f64)> = door_types
        .iter()
        .filter(|t| !t.2.contains("garaje") && !t.2.contains("corredera"))
        .map(|t| (t.0, t.1))
        .collect();
    let mut placed = 0;
    let mut opening = |model: &mut Model,
                       wall: WallId,
                       along: f64,
                       t: Option<archisim_core::OpeningTypeId>,
                       sill: f64,
                       opens_to: WallSide| {
        if let Some(t) = t {
            if model
                .add_opening(NewOpening {
                    opening_type: t,
                    wall,
                    along,
                    sill,
                    opens_to,
                    hand: Hand::Left,
                    setback: None,
                })
                .is_ok()
            {
                placed += 1;
            }
        }
    };
    let band_at = |y: f64| {
        bands
            .iter()
            .find(|(q, _)| (q - y).abs() < 0.01)
            .map(|b| b.1)
    };
    for r in &p.rooms {
        let (x0, y0, x1, y1) = r.rect;
        let mid = (x0 + x1) / 2.0;
        let bath = {
            let n = r.name.to_lowercase();
            n.contains("baño") || n.contains("aseo")
        };
        // Its window on the facade it touches.
        let want = if bath {
            0.6
        } else if r.day {
            1.8
        } else {
            1.2
        };
        let wt = nearest(&window_types, want);
        let sill = if bath { 1.5 } else { 0.9 };
        if y0 < 0.01 {
            opening(model, south, w - mid, wt, sill, WallSide::Interior);
        } else if y1 > d - 0.01 {
            opening(model, north, mid, wt, sill, WallSide::Interior);
        }
        // Its door: to the corridor, or (no corridor) a night room's to
        // the day band.
        let to = match p.corridor {
            Some((a, b)) => {
                if (y1 - a).abs() < 0.01 {
                    Some(a)
                } else if (y0 - b).abs() < 0.01 {
                    Some(b)
                } else {
                    None
                }
            }
            None if !r.day => [y0, y1].into_iter().find(|y| *y > 0.01 && *y < d - 0.01),
            None => None,
        };
        if let Some(wall) = to.and_then(band_at) {
            let dt = nearest(&doors, if bath { 0.7 } else { 0.8 });
            // Off-centre in wide rooms, clear of the partitions.
            let along = if x1 - x0 > 2.4 { x0 + 0.7 } else { mid };
            // The band walls run west to east: their exterior side (left)
            // is north. The door opens into the room.
            let side = if to.is_some_and(|y| (y - y0).abs() < 0.01) {
                WallSide::Exterior
            } else {
                WallSide::Interior
            };
            opening(model, wall, along, dt, 0.0, side);
        }
    }
    // The entrance: at the west end of the corridor, or into the day band.
    let entrance = door_types
        .iter()
        .find(|t| t.2.contains("entrada") || t.2.contains("acorazada") || t.2.contains("exterior"))
        .map(|t| t.0)
        .or_else(|| nearest(&doors, 0.9));
    match p.corridor {
        Some((a, b)) => opening(
            model,
            west,
            d - (a + b) / 2.0,
            entrance,
            0.0,
            WallSide::Interior,
        ),
        None => {
            let r = p.rooms.iter().find(|r| r.day).map(|r| r.rect);
            if let Some((x0, y0, x1, _)) = r {
                if y0 < 0.01 {
                    opening(
                        model,
                        south,
                        w - x0 - ((x1 - x0) * 0.2).max(0.8),
                        entrance,
                        0.0,
                        WallSide::Interior,
                    );
                } else {
                    opening(
                        model,
                        north,
                        w - x0 - 0.8,
                        entrance,
                        0.0,
                        WallSide::Interior,
                    );
                }
            }
        }
    }
    // The rooms, by what the walls enclose.
    let mut named = 0;
    let mut rooms: Vec<(String, (f64, f64, f64, f64))> =
        p.rooms.iter().map(|r| (r.name.clone(), r.rect)).collect();
    if let Some((a, b)) = p.corridor {
        rooms.push(("Pasillo".into(), (0.0, a, w, b)));
    }
    for (name, (x0, y0, x1, y1)) in rooms {
        let inside = at((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        if let Ok(outline) = archisim_geom::room::room_outline(
            model,
            level,
            inside,
            archisim_geom::room::Contour::InteriorFace,
        ) {
            let number = model.next_room_number(level);
            if model
                .add_room(NewRoom {
                    level,
                    number,
                    name,
                    outline,
                    holes: Vec::new(),
                    label: inside,
                    bounded: true,
                })
                .is_ok()
            {
                named += 1;
            }
        }
    }
    Ok(format!(
        "Vivienda de {} × {} m construida: {} locales, {} puertas y ventanas. Revísala con «ver».",
        m(w),
        m(d),
        named,
        placed
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brief_laid_out_three_ways_and_built() {
        let brief = vec![
            ("Salón-cocina".to_string(), 32.0),
            ("Dormitorio principal".to_string(), 14.0),
            ("Dormitorio 2".to_string(), 10.0),
            ("Baño".to_string(), 5.0),
        ];
        for option in 1..=3 {
            let p = layout(&brief, None, 1.0, option);
            // The rooms fill the outline but the corridor.
            let sum: f64 = p
                .rooms
                .iter()
                .map(|r| (r.rect.2 - r.rect.0) * (r.rect.3 - r.rect.1))
                .sum();
            let corridor = p.corridor.map_or(0.0, |(a, b)| (b - a) * p.width);
            assert!(
                (sum + corridor - p.width * p.depth).abs() < 0.05,
                "{option}: {p:#?}"
            );
            assert!(p.depth / p.width > 0.4 && p.depth / p.width < 1.0, "{p:#?}");
        }
        let mut m = archisim_library::new_project("Prueba");
        let level = m.levels()[0].name.clone();
        let args = json!({
            "estancias": brief.iter().map(|(n, a)| json!({"nombre": n, "superficie": a})).collect::<Vec<_>>(),
            "planta": level,
        });
        let r = crate::call(&mut m, "proponer_distribucion", &args);
        assert!(!r.error, "{}", r.text);
        assert_eq!(r.images.len(), 3);
        assert_eq!(m.walls().count(), 0, "the proposal changes nothing");
        let mut a = args.clone();
        a["opcion"] = json!(1);
        let r = crate::call(&mut m, "distribuir_vivienda", &a);
        assert!(!r.error, "{}", r.text);
        // Four facade walls, the corridor's two and the partitions.
        assert!(m.walls().count() >= 8, "{}", m.walls().count());
        // Every room and the corridor, enclosed and named.
        assert_eq!(m.rooms().count(), 5, "{}", r.text);
        assert!(m.openings().count() >= 8, "{}", r.text);
        if let Ok(dir) = std::env::var("ARCHISIM_VER_OUT") {
            let (_, pic) = crate::see::see(&m, &json!({"vista": "planta", "escala": 50})).unwrap();
            std::fs::write(format!("{dir}/distribucion.png"), &pic.data).unwrap();
            let (_, pic) = crate::see::see(&m, &json!({"vista": "3d"})).unwrap();
            std::fs::write(format!("{dir}/distribucion-3d.png"), &pic.data).unwrap();
        }
    }
}
