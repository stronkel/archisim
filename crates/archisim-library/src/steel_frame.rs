//! The steel frame of a whole project in one step: the wall, floor and
//! roof types whose structure layer is a cavity (insulation, boards,
//! timber) framed with one system, laid out as the photographs of light
//! steel framing show (a lattice of diagonals, crosses or boards), and the
//! concrete floors and roofs turned into framed ones if asked.

use archisim_core::{
    BlockKind, Bracing, FrameMaterial, Framing, HeaderKind, JoistKind, Layer, LayerFunction, Model,
    ModelError, PostKind, Sheathing, SlabFunction, TrussKind, WallFunction,
};

/// How the walls hold against the wind and the earthquake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SteelSystem {
    /// Diagonals from the corners and the jambs to the bottom track (where
    /// a pillar would stand), lattice headers and floors of V trusses,
    /// rims included: the walls of the photographs of light steel framing.
    #[default]
    Corners,
    /// Diagonals between the studs from row to row of blocking, lattice
    /// headers and lattice joists (celosía).
    Lattice,
    /// St Andrew's crosses of straps on both faces, box headers.
    Crosses,
    /// The boards brace the walls (OSB on the outside).
    Sheathed,
}

impl SteelSystem {
    pub const ALL: [SteelSystem; 4] = [
        SteelSystem::Corners,
        SteelSystem::Lattice,
        SteelSystem::Crosses,
        SteelSystem::Sheathed,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SteelSystem::Corners => {
                "Diagonales a las esquinas, dinteles y forjados en celosía de V"
            }
            SteelSystem::Lattice => "Celosía (diagonales, dinteles y viguetas en celosía)",
            SteelSystem::Crosses => "Cruces de San Andrés (flejes por las dos caras)",
            SteelSystem::Sheathed => "Arriostrado por tablero (OSB)",
        }
    }
}

/// What to frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteelOptions {
    pub system: SteelSystem,
    /// The exterior walls (façades, parapets).
    pub walls: bool,
    /// The interior walls.
    pub partitions: bool,
    pub floors: bool,
    pub roofs: bool,
    /// The floors and roofs of concrete made framed: their structure layer
    /// becomes the cavity of the joists (mineral wool), as deep as it was.
    pub convert_concrete: bool,
    /// Distance between studs and joists (m).
    pub spacing: f64,
}

impl Default for SteelOptions {
    fn default() -> Self {
        SteelOptions {
            system: SteelSystem::Lattice,
            walls: true,
            partitions: false,
            floors: true,
            roofs: true,
            convert_concrete: false,
            spacing: 0.6,
        }
    }
}

/// What was framed: the names of the types, and those left as they were
/// with the reason.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SteelReport {
    pub framed: Vec<String>,
    pub converted: Vec<String>,
    pub left: Vec<(String, String)>,
}

/// Whether a material can be the cavity of a frame (not masonry, concrete
/// or stone).
fn hollow(category: &str) -> bool {
    !matches!(
        category,
        "brick"
            | "concrete"
            | "masonry"
            | "stone"
            | "block"
            | "render"
            | "mortar"
            | "gravel"
            | "earth"
            | "ceramic"
            | "glass"
    )
}

fn layout_for(system: SteelSystem, f: &mut Framing, floor: bool) {
    let l = &mut f.layout;
    l.ends = PostKind::Box;
    l.tees = PostKind::Double;
    l.on_grid = true;
    l.jacks = 1;
    l.kings = 1;
    match system {
        SteelSystem::Corners => {
            l.bracing = Bracing::Corners;
            l.rows = 2;
            l.blocking = BlockKind::Noggin;
            l.header = HeaderKind::Truss;
            l.joists = JoistKind::Truss;
            l.truss = TrussKind::Warren;
            f.noggins = true;
        }
        SteelSystem::Lattice => {
            l.bracing = Bracing::Lattice;
            l.rows = 2;
            l.blocking = BlockKind::Noggin;
            l.header = HeaderKind::Truss;
            l.joists = JoistKind::Truss;
            l.truss = TrussKind::Warren;
            f.noggins = true;
        }
        SteelSystem::Crosses => {
            l.bracing = Bracing::BothFaces;
            l.rows = 1;
            l.blocking = BlockKind::Noggin;
            l.header = HeaderKind::Box;
            l.joists = JoistKind::Plain;
            l.truss = TrussKind::Howe;
            f.noggins = true;
        }
        SteelSystem::Sheathed => {
            l.bracing = Bracing::None;
            l.rows = 1;
            l.header = HeaderKind::Box;
            l.joists = JoistKind::Plain;
            l.truss = TrussKind::Fink;
            if !floor {
                f.sheathing = Some(Sheathing::osb());
            }
        }
    }
}

/// The insulation the joists of a converted floor lie in: the project's
/// mineral wool, or a new one.
fn wool(model: &mut Model) -> archisim_core::MaterialId {
    if let Some(m) = model
        .materials()
        .find(|m| m.category == "insulation" && m.name.to_lowercase().contains("lana"))
        .or_else(|| model.materials().find(|m| m.category == "insulation"))
    {
        return m.id;
    }
    model.add_material(
        "Lana mineral",
        "insulation",
        [214, 196, 120],
        archisim_core::CutPattern::Insulation,
    )
}

/// Frames the project's types as `o` says.
pub fn apply(model: &mut Model, o: &SteelOptions) -> Result<SteelReport, ModelError> {
    let mut report = SteelReport::default();
    let category = |m: &Model, layers: &[Layer]| -> Option<(usize, String)> {
        let k = Model::frame_layer(layers)?;
        let c = m
            .material(layers[k].material)
            .map_or(String::new(), |x| x.category.clone());
        Some((k, c))
    };
    let walls: Vec<_> = model
        .wall_types()
        .filter(|t| model.wall_type_users(t.id) > 0)
        .map(|t| (t.id, t.name.clone(), t.function, t.layers.clone()))
        .collect();
    for (id, name, function, layers) in walls {
        let wanted = match function {
            WallFunction::Exterior => o.walls,
            WallFunction::Interior => o.partitions,
        };
        if !wanted {
            continue;
        }
        let Some((k, cat)) = category(model, &layers) else {
            continue;
        };
        if model.type_framing(id.0).is_none() && !hollow(&cat) {
            report
                .left
                .push((name, "su capa de estructura es maciza".to_string()));
            continue;
        }
        let mut f = model
            .type_framing(id.0)
            .cloned()
            .unwrap_or_else(|| Framing::for_depth(FrameMaterial::Steel, layers[k].thickness));
        f.spacing = o.spacing;
        layout_for(o.system, &mut f, false);
        model.set_type_framing(id.0, Some(f))?;
        report.framed.push(name);
    }
    let slabs: Vec<_> = model
        .slab_types()
        .filter(|t| model.slab_type_users(t.id) > 0)
        .map(|t| (t.id, t.name.clone(), t.function, t.layers.clone()))
        .collect();
    for (id, name, function, layers) in slabs {
        let wanted = match function {
            SlabFunction::Floor => o.floors,
            SlabFunction::Roof => o.roofs,
            SlabFunction::BaseSlab | SlabFunction::Ceiling => false,
        };
        if !wanted {
            continue;
        }
        let Some((k, cat)) = category(model, &layers) else {
            continue;
        };
        let mut layers = layers;
        if model.type_framing(id.0).is_none() && !hollow(&cat) {
            if !o.convert_concrete {
                report.left.push((
                    name,
                    "su estructura es de hormigón (marca «Pasar a entramado» para cambiarla)"
                        .to_string(),
                ));
                continue;
            }
            // The concrete goes; its depth is the joists'.
            let w = wool(model);
            layers[k].material = w;
            layers[k].function = LayerFunction::Structure;
            let t = model
                .slab_type(id)
                .ok_or(ModelError::UnknownSlabType(id))?
                .clone();
            model.edit_slab_type(id, &t.name, t.function, layers.clone())?;
            report.converted.push(name.clone());
        }
        let mut f = model
            .type_framing(id.0)
            .cloned()
            .unwrap_or_else(|| Framing::for_depth(FrameMaterial::Steel, layers[k].thickness));
        f.spacing = o.spacing;
        layout_for(o.system, &mut f, true);
        model.set_type_framing(id.0, Some(f))?;
        report.framed.push(name);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use archisim_core::{CutPattern, NewSlab, NewWall, Point2, ReferenceLine};

    #[test]
    fn a_house_framed_in_one_step() {
        let mut m = Model::new("T");
        let lvl = m.add_level("PB", 0.0);
        let wool = m.add_material(
            "Lana mineral",
            "insulation",
            [200, 190, 120],
            CutPattern::Insulation,
        );
        let board = m.add_material("Placa", "plaster", [230, 230, 230], CutPattern::Solid);
        let concrete = m.add_material("Hormigón", "concrete", [180, 180, 180], CutPattern::Solid);
        let layer = |material, thickness, function| Layer {
            material,
            thickness,
            function,
        };
        let wt = m
            .add_wall_type(
                "Fachada",
                WallFunction::Exterior,
                vec![
                    layer(board, 0.0125, LayerFunction::Finish),
                    layer(wool, 0.09, LayerFunction::Structure),
                    layer(board, 0.0125, LayerFunction::Finish),
                ],
            )
            .unwrap();
        m.add_wall(NewWall {
            wall_type: wt,
            level: lvl,
            start: Point2::new(0.0, 0.0),
            end: Point2::new(6.0, 0.0),
            reference: ReferenceLine::Center,
            height: 3.0,
            base_offset: 0.0,
            bulge: 0.0,
            top: archisim_core::WallTop::Unconnected,
        })
        .unwrap();
        let st = m
            .add_slab_type(
                "Cubierta",
                SlabFunction::Roof,
                vec![layer(concrete, 0.25, LayerFunction::Structure)],
            )
            .unwrap();
        m.add_slab(NewSlab {
            slab_type: st,
            level: lvl,
            outline: vec![
                Point2::new(0.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 4.0),
                Point2::new(0.0, 4.0),
            ],
            top_offset: 3.0,
        })
        .unwrap();
        // Without converting, the concrete roof stays.
        let r = apply(&mut m, &SteelOptions::default()).unwrap();
        assert_eq!(r.framed, vec!["Fachada".to_string()]);
        assert_eq!(r.left.len(), 1);
        let f = m.type_framing(wt.0).unwrap();
        assert_eq!(f.layout.bracing, Bracing::Corners);
        assert_eq!(f.layout.header, HeaderKind::Truss);
        // Converted: its concrete is the joists' cavity, 25 cm deep.
        let o = SteelOptions {
            convert_concrete: true,
            system: SteelSystem::Crosses,
            ..Default::default()
        };
        let r = apply(&mut m, &o).unwrap();
        assert_eq!(r.converted, vec!["Cubierta".to_string()]);
        let t = m.slab_type(st).unwrap();
        assert_eq!(t.layers[0].material, wool);
        assert_eq!(
            m.type_framing(st.0).unwrap().layout.joists,
            JoistKind::Plain
        );
        assert_eq!(
            m.type_framing(wt.0).unwrap().layout.bracing,
            Bracing::BothFaces
        );
    }
}
