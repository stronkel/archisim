//! Not the code, but the model: walls one over the other and ends left
//! just short of a wall (`archisim_geom::wall_issues`), what stays after
//! much editing and leaves cracks in the 3D, the IFC and the measurements.

use archisim_core::Model;
use archisim_geom::wall_issues::{wall_issues, WallIssue};

use crate::{Item, Report, Section, Status, Subject};

fn cm(m: f64) -> String {
    format!("{:.0} cm", m * 100.0)
}

pub fn check(model: &Model, report: &mut Report) {
    for level in model.levels() {
        for issue in wall_issues(model, level.id) {
            let (wall, text, value) = match &issue {
                WallIssue::Overlap { a, b, length } => (
                    *a,
                    format!(
                        "Dos muros uno sobre otro ({} y {}): borra uno o acórtalo.",
                        mark(model, *a),
                        mark(model, *b)
                    ),
                    format!("{:.2} m", length),
                ),
                WallIssue::Gap {
                    wall, other, gap, ..
                } => (
                    *wall,
                    format!(
                        "El extremo {} se queda a {} {}: estíralo hasta él para que se unan.",
                        of_wall(model, *wall),
                        cm(*gap),
                        of_wall(model, *other)
                    ),
                    cm(*gap),
                ),
            };
            report.items.push(Item {
                section: Section::Walls,
                status: Status::Warning,
                subject: Subject::Wall(wall),
                level: Some(level.id),
                rule: "Encuentros de muros",
                text,
                value,
                required: match issue {
                    WallIssue::Overlap { .. } => "sin solape".into(),
                    WallIssue::Gap { .. } => "unidos".into(),
                },
                route: Vec::new(),
            });
        }
    }
}

/// «del muro Fachada 30 de 3,20 m».
fn of_wall(model: &Model, id: archisim_core::WallId) -> String {
    format!("de{}", &mark(model, id)[1..]).replacen("deel ", "del ", 1)
}

/// «el muro Fachada 30 de 3,20 m»: its type and length, to find it.
fn mark(model: &Model, id: archisim_core::WallId) -> String {
    model.wall(id).map_or_else(
        || "un muro".into(),
        |w| {
            let t = model.wall_type(w.wall_type).map_or("", |t| t.name.as_str());
            format!(
                "el muro «{t}» de {} m",
                format!("{:.2}", w.length()).replace('.', ",")
            )
        },
    )
}
