//! Version 3 of the `.archisim` file layout and its conversion to and from
//! the core model.
//!
//! The structs here are the file format, not the model: they change only
//! with a new format version, while the core model is free to evolve. Every
//! number is in metres; every reference between elements uses the element's
//! `id`. Unknown fields are rejected so that typing mistakes in a
//! hand-edited file are reported instead of silently ignored.

use archisim_core as core;
use archisim_core::{GlobalId, Point2};
use serde::{Deserialize, Serialize};

use crate::FileError;

/// Plan coordinates `[x, y]` in metres.
type Xy = [f64; 2];

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectFile {
    pub format: String,
    pub version: u32,
    pub units: String,
    pub generator: String,
    pub project: Project,
    pub levels: Vec<Level>,
    pub materials: Vec<Material>,
    pub wall_types: Vec<WallType>,
    pub walls: Vec<Wall>,
    pub slab_types: Vec<SlabType>,
    pub slabs: Vec<Slab>,
    /// Family recipes used by the door and window types (version 3).
    pub families: Vec<Family>,
    pub opening_types: Vec<OpeningType>,
    pub openings: Vec<Opening>,
    /// Plan dimensions (version 2).
    pub dimensions: Vec<Dimension>,
    /// Level marks in plan (version 2).
    pub elevation_marks: Vec<ElevationMark>,
    /// Column and beam types (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub member_types: Vec<MemberType>,
    /// Columns (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<Column>,
    /// Beams (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beams: Vec<Beam>,
    /// Phases of the elements that are not new (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phases: Vec<PhaseOf>,
    /// Disciplines given to elements by hand (version 15).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disciplines: Vec<DisciplineOf>,
    /// Parameters of the project (version 13).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_parameters: Vec<UserParameter>,
    /// Values given to elements and types (version 13).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameter_values: Vec<ParameterValue>,
    /// Section and elevation lines (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    /// Setting-out grid lines (version 16).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grids: Vec<Grid>,
    /// Footings and tie beams (version 16).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footings: Vec<Footing>,
    /// Pitched roofs (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roofs: Vec<Roof>,
    /// Walls trimmed under a roof (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wall_roofs: Vec<WallRoof>,
    /// Stairs (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stairs: Vec<Stair>,
    /// Terrains (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terrains: Vec<Terrain>,
    /// Curtain wall types (version 8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curtain_types: Vec<CurtainType>,
    /// Curtain walls (version 7; with a type from version 8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curtain_walls: Vec<CurtainWall>,
    /// Loose railings (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub railings: Vec<Railing>,
    /// 3D models brought from other programs (version 24), before the
    /// object types that show them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub meshes: Vec<crate::meshes::Mesh>,
    /// Object types (version 7): a family with no wall and its values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub object_types: Vec<ObjectType>,
    /// Objects: furniture, sanitary ware, kitchen units (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objects: Vec<Object>,
    /// Module files kept in the project (version 17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub module_sources: Vec<ModuleSource>,
    /// Copies of the modules (version 17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modules: Vec<Module>,
    /// Volumes of the concept phase (version 18).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masses: Vec<Mass>,
    /// Loose edges of the concept phase (version 21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<Edge>,
    /// Paint on the faces of walls and volumes (version 21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_paints: Vec<FacePaint>,
    /// Painted zones of walls' faces (version 21).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paint_zones: Vec<PaintZoneOf>,
    /// Zones of the faces looking up or down of slabs, footings… (version
    /// 54): element, face, outline in plan and paint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub face_zones: Vec<FaceZoneOf>,
    /// How materials look in 3D: colour and texture (version 26).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub appearances: Vec<AppearanceOf>,
    /// Presentation styles of the views (version 22).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presentation_styles: Vec<PresentationStyleOf>,
    /// Prices of the budget's items (version 31).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prices: Vec<PriceOf>,
    /// Overheads, profit and VAT of the budget (version 34; absent: 13, 6
    /// and 21 %).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<Budget>,
    /// Saved plans, the looks of the levels' plans, view templates and
    /// reference planes (version 27).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan_views: Vec<crate::views::PlanViewOf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level_styles: Vec<crate::views::LevelStyleOf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub view_templates: Vec<crate::views::ViewTemplateOf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ref_planes: Vec<crate::views::RefPlaneOf>,
    /// Saved cameras of the 3D (version 72).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cameras: Vec<crate::views::CameraOf>,
    /// Title blocks and the sheets' default one (version 74).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_blocks: Vec<crate::views::TitleBlockOf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_title_block: Option<u64>,
    /// Plot area for the masses' figures, m² (version 18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_area: Option<f64>,
    /// Plots (version 19).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plots: Vec<Plot>,
    /// Roads (version 19).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roads: Vec<Road>,
    /// Roundabouts and squares (version 64).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roundabouts: Vec<RoundaboutOf>,
    /// Squares, islands, medians, car parks and gardens (version 117).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surfaces: Vec<SurfaceOf>,
    /// What is changed by hand of the nodes of the streets (version 113).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<NodeOf>,
    /// False ceilings (version 102).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ceilings: Vec<CeilingOf>,
    /// Modular boxes (version 103).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<BoxOf>,
    /// The limits the boxes keep (version 103); the defaults when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modular_site: Option<ModularSiteOf>,
    /// What this project is in the system's catalogue (version 104).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalogue: Option<CatalogueOf>,
    /// How the studio lays each material in boards (version 108).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub board_layouts: Vec<BoardLayoutOf>,
    /// Wall layers composed by hand (version 109).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub board_faces: Vec<BoardFaceOf>,
    /// Slab and ceiling layers composed by hand in plan (version 111).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub board_plans: Vec<BoardPlanOf>,
    /// Road markings (version 65).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markings: Vec<MarkingOf>,
    /// Pictures stuck on faces (version 68).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decals: Vec<DecalOf>,
    /// Plantings: plants along a line or over an area (version 25).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plantings: Vec<PlantingOf>,
    /// Pools built in the ground (version 42).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<PoolOf>,
    /// Lifts (version 59).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elevators: Vec<ElevatorOf>,
    /// Pipes and ducts (version 20).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Run>,
    /// Equipment, lights, sockets and switches (version 20).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<Device>,
    /// Drawing layers (version 7).
    pub draw_layers: Vec<crate::drafting::DrawLayer>,
    /// Lines, arcs, texts and hatches of the views (version 7).
    pub drafts: Vec<crate::drafting::Draft>,
    /// Line weights by scale (version 7; the defaults if missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphics: Option<crate::drafting::Graphics>,
    /// Project data for the title block (version 7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<crate::drafting::Info>,
    /// Drawing sheets and the views placed on them (version 7).
    #[serde(default)]
    pub sheets: Vec<crate::drafting::Sheet>,
    #[serde(default)]
    pub viewports: Vec<crate::drafting::Viewport>,
    /// Views only for drawing (version 48).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draft_views: Vec<crate::drafting::DraftView>,
    /// Underlays of the levels' plans (version 48).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub level_underlays: Vec<crate::drafting::LevelUnderlays>,
    /// The reinforcement of columns, beams, footings and slabs (version
    /// 50).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reinforcements: Vec<ReinforcementOf>,
    /// The framing of wall and slab types: steel and timber frame (version
    /// 80).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub framings: Vec<FramingOf>,
    /// The framing modifiers of single walls (version 128).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frame_edits: Vec<FrameEditsOf>,
    /// One-way and waffle floors, by slab type (version 84).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub floor_systems: Vec<FloorSystemOf>,
    /// The direction of the joists of slabs given by hand, `[slab,
    /// radians]` (version 84).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slab_joists: Vec<(u64, f64)>,
    /// The numbered materials and legends of sections and detail views,
    /// by the view's id (version 136).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detail_legends: Vec<DetailLegendOf>,
    /// Pad footings off their column, `[footing, [x, y]]` in the
    /// column's axes (version 84).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footing_offsets: Vec<(u64, [f64; 2])>,
    /// Pile caps (version 84).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footing_piles: Vec<PilesOf>,
    /// The structural actions: site data and loads placed by hand
    /// (version 81).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure: Option<StructureOf>,
    /// The circuits of electrical mechanisms given by hand, `[device,
    /// circuit]` (version 51; 0: on none).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub device_circuits: Vec<[u64; 2]>,
    /// The data of the electrical calculation besides the drawing
    /// (version 85).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub electrical: Option<ElectricalOf>,
    /// The data of the water calculation besides the drawing (version
    /// 86).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<WaterOf>,
    /// The data of the thermal calculations besides the drawing (version
    /// 89).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thermal: Option<ThermalOf>,
    /// The ventilation's system and draught zone (version 91).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ventilation: Option<VentilationOf>,
    /// The template the levels' plans follow (version 92).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_template: Option<u64>,
    /// The renewables' data, DB-HE 4 and HE 5 (version 93).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renewables: Option<RenewablesOf>,
    /// Rooms (IfcSpace) and tags of doors, windows, walls and rooms
    /// (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<crate::rooms::Room>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<crate::rooms::Tag>,
    /// Schedules placed on sheets (version 7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<crate::drafting::Table>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ObjectType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub family: u64,
    pub values: ParamValues,
    /// The 3D model it shows (version 24).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<u64>,
    /// A plan symbol from a DXF (version 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<SymbolOf>,
    /// More plan symbols, taken in turn by its objects (version 37).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more_symbols: Vec<SymbolOf>,
    /// The type of one object only, and the type it was made from
    /// (version 35).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<OwnOf>,
    /// Its own drawings for elevations (version 35).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elevation: Vec<ElevationOf>,
    /// Its picture for presentation plans (version 35).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_image: Option<PlanImageOf>,
}

/// A picture for presentation plans (version 35): PNG in base64.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlanImageOf {
    pub source: String,
    pub png: String,
    pub aspect: f64,
}

/// A drawing of an object type for elevations (version 35): a DXF's
/// items (`x` across from its middle, `y` up from its foot, 1 high) or a
/// PNG (base64) with its width over its height.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ElevationOf {
    pub source: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub side: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<SymbolItemOf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub png: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<f64>,
}

impl ElevationOf {
    pub(crate) fn out(f: &core::ElevationFigure) -> Self {
        match &f.art {
            core::ElevationArt::Lines(items) => ElevationOf {
                source: f.source.clone(),
                side: f.side,
                items: SymbolOf::out(&core::PlanSymbol {
                    source: String::new(),
                    fit: true,
                    items: items.clone(),
                    library: None,
                    stretch: None,
                })
                .items,
                png: None,
                aspect: None,
            },
            core::ElevationArt::Image { png, aspect } => ElevationOf {
                source: f.source.clone(),
                side: f.side,
                items: Vec::new(),
                png: Some(crate::meshes::encode(png)),
                aspect: Some(*aspect),
            },
        }
    }

    pub(crate) fn into_core(self, element: &str) -> Result<core::ElevationFigure, FileError> {
        let art = match self.png {
            Some(b64) => core::ElevationArt::Image {
                png: std::sync::Arc::new(crate::meshes::decode(&b64).ok_or_else(|| {
                    FileError::Value {
                        element: element.to_string(),
                        message: "elevation picture is not base64".into(),
                    }
                })?),
                aspect: self.aspect.unwrap_or(1.0),
            },
            None => core::ElevationArt::Lines(
                SymbolOf {
                    source: String::new(),
                    fit: true,
                    items: self.items,
                    library: None,
                    stretch: None,
                }
                .into_core(element)?
                .items,
            ),
        };
        Ok(core::ElevationFigure {
            source: self.source,
            side: self.side,
            art,
        })
    }
}

/// Whose own type it is (version 35).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnOf {
    pub object: u64,
    pub base: u64,
}

/// An object type's plan symbol (version 30): its source, whether it is
/// stretched to the type's size, and its pieces as drafting shapes.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolOf {
    pub source: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fit: bool,
    /// Its pieces; none when it is a drawing of the 2D library.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<SymbolItemOf>,
    /// A drawing of the 2D library by its code and quarter turns
    /// (version 132), made again from the library when opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// Its own size and the bands that stretch, along `x` and `y`
    /// (version 132): `[width, depth, x from, x to, y from, y to]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch: Option<[f64; 6]>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolItemOf {
    pub shape: crate::drafting::Shape,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
}

impl SymbolOf {
    pub(crate) fn out(s: &core::PlanSymbol) -> Self {
        // A drawing of the 2D library is saved by its code, when the
        // library still makes it.
        let by_code = s
            .library
            .as_deref()
            .is_some_and(|k| core::library_symbol(k, s.fit).is_some());
        SymbolOf {
            source: s.source.clone(),
            fit: s.fit,
            items: if by_code {
                Vec::new()
            } else {
                s.items
                    .iter()
                    .map(|i| SymbolItemOf {
                        shape: crate::drafting::Shape::out(&i.shape),
                        color: i.color.map(crate::drafting::hex),
                        weight: i.weight,
                    })
                    .collect()
            },
            library: s.library.clone(),
            stretch: if by_code {
                None
            } else {
                s.stretch
                    .map(|t| [t.size[0], t.size[1], t.x[0], t.x[1], t.y[0], t.y[1]])
            },
        }
    }

    pub(crate) fn into_core(self, element: &str) -> Result<core::PlanSymbol, FileError> {
        if self.items.is_empty() {
            if let Some(mut s) = self
                .library
                .as_deref()
                .and_then(|k| core::library_symbol(k, self.fit))
            {
                s.source = self.source;
                return Ok(s);
            }
        }
        let items = self
            .items
            .into_iter()
            .map(|i| {
                Ok(core::SymbolItem {
                    shape: i.shape.into_core(element)?,
                    color: i
                        .color
                        .map(|c| crate::drafting::parse_hex(element, &c))
                        .transpose()?,
                    weight: i.weight,
                })
            })
            .collect::<Result<Vec<_>, FileError>>()?;
        Ok(core::PlanSymbol {
            source: self.source,
            fit: self.fit,
            items,
            library: self.library,
            stretch: self.stretch.map(|t| core::SymbolStretch {
                size: [t[0], t[1]],
                x: [t[2], t[3]],
                y: [t[4], t[5]],
            }),
        })
    }
}

/// An object (version 7): its type, level, insertion point, turn
/// (radians, counter-clockwise) and height above the level.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Object {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub object_type: u64,
    pub level: u64,
    pub position: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub base_offset: f64,
    /// Its own instance values (version 23): how a tree's canopy is drawn…
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub values: ParamValues,
}

/// A railing (version 7): its line, foot, height, post spacing and
/// material.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Railing {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub path: Vec<Xy>,
    pub base_offset: f64,
    pub height: f64,
    pub post_spacing: f64,
    pub material: u64,
    /// Glass panels instead of bars: their material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glass: Option<u64>,
    /// Its type, an object type of the «Barandilla» family (version 43).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub railing_type: Option<u64>,
}

/// A curtain wall (version 8): its type, line, foot and top (as walls).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainWall {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub curtain_type: u64,
    pub level: u64,
    pub start: Xy,
    pub end: Xy,
    pub base_offset: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<WallTop>,
    /// Its doors (version 57).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub doors: Vec<CurtainDoor>,
}

/// A door in a curtain wall (version 57): the bay it takes and the door.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainDoor {
    pub guid: String,
    pub bay: usize,
    #[serde(rename = "type")]
    pub opening_type: u64,
    pub opens_to: Side,
    pub hand: Hand,
}

/// How the rest of a curtain wall's length or height is divided.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum CurtainRest {
    MaxSpacing(f64),
    Count(usize),
}

/// Fixed bays from the start, then the rest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainDivision {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<f64>,
    pub rest: CurtainRest,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainProfile {
    pub width: f64,
    pub depth: f64,
    pub material: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CurtainJoint {
    #[default]
    Mullions,
    Transoms,
}

fn is_default_joint(j: &CurtainJoint) -> bool {
    *j == CurtainJoint::Mullions
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainPanel {
    pub name: String,
    pub thickness: f64,
    pub material: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainCaps {
    pub width: f64,
    pub depth: f64,
    pub material: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainLouvres {
    pub depth: f64,
    pub thickness: f64,
    pub spacing: f64,
    pub offset: f64,
    pub material: u64,
}

/// A curtain wall type (version 8): its grid, frames, panels (with the
/// panel of each row from the base) and extras.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CurtainType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub columns: CurtainDivision,
    pub rows: CurtainDivision,
    pub border: CurtainProfile,
    pub mullion: CurtainProfile,
    pub transom: CurtainProfile,
    #[serde(default, skip_serializing_if = "is_default_joint")]
    pub joint: CurtainJoint,
    pub panels: Vec<CurtainPanel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_panels: Vec<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caps: Option<CurtainCaps>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub louvres: Option<CurtainLouvres>,
}

fn division_out(d: core::CurtainDivision) -> CurtainDivision {
    CurtainDivision {
        fixed: d.fixed,
        rest: match d.rest {
            core::CurtainRest::MaxSpacing(v) => CurtainRest::MaxSpacing(v),
            core::CurtainRest::Count(n) => CurtainRest::Count(n),
        },
    }
}

fn division_in(d: CurtainDivision) -> core::CurtainDivision {
    core::CurtainDivision {
        fixed: d.fixed,
        rest: match d.rest {
            CurtainRest::MaxSpacing(v) => core::CurtainRest::MaxSpacing(v),
            CurtainRest::Count(n) => core::CurtainRest::Count(n),
        },
    }
}

fn curtain_profile_out(p: core::CurtainProfile) -> CurtainProfile {
    CurtainProfile {
        width: p.width,
        depth: p.depth,
        material: p.material.0,
    }
}

fn curtain_profile_in(p: CurtainProfile) -> core::CurtainProfile {
    core::CurtainProfile {
        width: p.width,
        depth: p.depth,
        material: core::MaterialId(p.material),
    }
}

fn curtain_type_out(t: core::CurtainWallType) -> CurtainType {
    let d = t.design;
    CurtainType {
        id: t.id.0,
        guid: t.guid.to_string(),
        name: t.name,
        columns: division_out(d.columns),
        rows: division_out(d.rows),
        border: curtain_profile_out(d.border),
        mullion: curtain_profile_out(d.mullion),
        transom: curtain_profile_out(d.transom),
        joint: match d.joint {
            core::CurtainJoint::Mullions => CurtainJoint::Mullions,
            core::CurtainJoint::Transoms => CurtainJoint::Transoms,
        },
        panels: d
            .panels
            .into_iter()
            .map(|p| CurtainPanel {
                name: p.name,
                thickness: p.thickness,
                material: p.material.0,
            })
            .collect(),
        row_panels: d.row_panels,
        caps: d.caps.map(|c| CurtainCaps {
            width: c.width,
            depth: c.depth,
            material: c.material.0,
        }),
        louvres: d.louvres.map(|l| CurtainLouvres {
            depth: l.depth,
            thickness: l.thickness,
            spacing: l.spacing,
            offset: l.offset,
            material: l.material.0,
        }),
    }
}

fn curtain_type_in(t: CurtainType) -> Result<core::CurtainWallType, FileError> {
    Ok(core::CurtainWallType {
        id: core::CurtainTypeId(t.id),
        guid: GlobalId::parse(&t.guid).ok_or_else(|| FileError::Value {
            element: format!("curtain wall type {}", t.id),
            message: format!("«{}» is not a 22-character IFC GlobalId", t.guid),
        })?,
        name: t.name,
        design: core::CurtainDesign {
            columns: division_in(t.columns),
            rows: division_in(t.rows),
            border: curtain_profile_in(t.border),
            mullion: curtain_profile_in(t.mullion),
            transom: curtain_profile_in(t.transom),
            joint: match t.joint {
                CurtainJoint::Mullions => core::CurtainJoint::Mullions,
                CurtainJoint::Transoms => core::CurtainJoint::Transoms,
            },
            panels: t
                .panels
                .into_iter()
                .map(|p| core::CurtainPanel {
                    name: p.name,
                    thickness: p.thickness,
                    material: core::MaterialId(p.material),
                })
                .collect(),
            row_panels: t.row_panels,
            caps: t.caps.map(|c| core::CurtainCaps {
                width: c.width,
                depth: c.depth,
                material: core::MaterialId(c.material),
            }),
            louvres: t.louvres.map(|l| core::CurtainLouvres {
                depth: l.depth,
                thickness: l.thickness,
                spacing: l.spacing,
                offset: l.offset,
                material: core::MaterialId(l.material),
            }),
        },
    })
}

/// A terrain (version 7): survey points as `[x, y, z]` (z from project
/// zero), material, depth below the lowest point and contour interval.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Terrain {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub points: Vec<[f64; 3]>,
    pub material: u64,
    pub depth: f64,
    pub contour: f64,
    /// Contour lines drawn by hand, as point indices (optional).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Vec<usize>>,
    /// Areas painted over it (version 37, optional).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<TerrainPatch>,
    /// Its edge drawn by hand, `[x, y]` (version 45, optional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<Vec<[f64; 2]>>,
    /// Heights beside the survey points in plan (version 45).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_heights: bool,
    /// Slope arrows in plan (version 45).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub slope_arrows: bool,
    /// Cut and fill coloured in plan (version 101).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub show_earthworks: bool,
    /// Platforms (version 46, optional): `points` is the ground graded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pads: Vec<TerrainPad>,
    /// The ground as surveyed while there are platforms (version 46).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<Vec<[f64; 3]>>,
    /// Swell of the dug soil (version 133; without it, 1,25).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swell: Option<f64>,
    /// Compacted volume per volume in place of the fill (version 133;
    /// without it, 0,90).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compaction: Option<f64>,
}

/// A platform in a terrain (version 46): outline `[x, y]`, height and the
/// rise over run of its bank.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerrainPad {
    pub outline: Vec<[f64; 2]>,
    pub z: f64,
    pub slope: f64,
    /// Its name (version 101, optional).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// «platform», «building», «basement» or «ramp» (version 101; without
    /// it, «platform»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// A ramp (version 101): `[x, y]` where it is at `z`, its direction
    /// (degrees from +X) and its grade (m/m).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt: Option<PadTilt>,
    /// Held by retaining walls instead of a bank (version 133).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub walled: bool,
}

/// How a ramp is tilted (version 101).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PadTilt {
    pub from: [f64; 2],
    pub dir: f64,
    pub grade: f64,
}

/// An area of a terrain painted with another material (version 37): its
/// regions, each an outline and its holes, as `[x, y]`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerrainPatch {
    pub material: u64,
    pub regions: Vec<TerrainRegion>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerrainRegion {
    pub outline: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<[f64; 2]>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StairUse {
    General,
    Restricted,
}

/// A stair (version 7): its walking line, width, going aimed at, foot
/// and top (as walls), height, waist, material and use.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stair {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub path: Vec<Xy>,
    pub width: f64,
    pub going: f64,
    pub base_offset: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<WallTop>,
    pub waist: f64,
    pub material: u64,
    pub usage: StairUse,
    #[serde(default = "both", skip_serializing_if = "is_both")]
    pub railings: Railings,
    /// The railing type of its railings (version 44); none, the plain
    /// bars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub railing_type: Option<u64>,
    /// Form and build (version 33); a stair without it is one of flights
    /// and landings on a concrete slab, as all older ones are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<StairDesign>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StairForm {
    Landings,
    Winders,
    Spiral,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StairStructure {
    Slab,
    Stringers,
    Spine,
    Cantilever,
    Newel,
    LightFrame,
}

/// The form and build of a stair (version 33).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StairDesign {
    pub form: StairForm,
    /// Spiral: angle turned, radians, counter-clockwise if positive.
    #[serde(default)]
    pub sweep: f64,
    /// Spiral: radius of the newel or eye.
    pub core: f64,
    pub structure: StairStructure,
    pub closed_risers: bool,
    pub tread: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tread_material: Option<u64>,
    /// Width and depth of the stringers.
    pub stringer: [f64; 2],
    /// Landings split at 45° (version 38).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub split: bool,
    /// Spiral: angle of the landing at its head, radians (version 38).
    #[serde(default, skip_serializing_if = "is_nothing")]
    pub arrival: f64,
}

fn is_nothing(v: &f64) -> bool {
    *v == 0.0
}

impl StairDesign {
    fn of(d: &core::StairDesign) -> Option<StairDesign> {
        (*d != core::StairDesign::default()).then(|| StairDesign {
            form: match d.form {
                core::StairForm::Landings => StairForm::Landings,
                core::StairForm::Winders => StairForm::Winders,
                core::StairForm::Spiral => StairForm::Spiral,
            },
            sweep: d.sweep,
            core: d.core,
            structure: match d.structure {
                core::StairStructure::Slab => StairStructure::Slab,
                core::StairStructure::Stringers => StairStructure::Stringers,
                core::StairStructure::Spine => StairStructure::Spine,
                core::StairStructure::LightFrame => StairStructure::LightFrame,
                core::StairStructure::Cantilever => StairStructure::Cantilever,
                core::StairStructure::Newel => StairStructure::Newel,
            },
            closed_risers: d.closed_risers,
            tread: d.tread,
            tread_material: d.tread_material.map(|m| m.0),
            stringer: d.stringer,
            split: d.split,
            arrival: d.arrival,
        })
    }

    fn into_core(d: Option<&StairDesign>) -> core::StairDesign {
        let Some(d) = d else {
            return core::StairDesign::default();
        };
        core::StairDesign {
            form: match d.form {
                StairForm::Landings => core::StairForm::Landings,
                StairForm::Winders => core::StairForm::Winders,
                StairForm::Spiral => core::StairForm::Spiral,
            },
            sweep: d.sweep,
            core: d.core,
            structure: match d.structure {
                StairStructure::Slab => core::StairStructure::Slab,
                StairStructure::Stringers => core::StairStructure::Stringers,
                StairStructure::Spine => core::StairStructure::Spine,
                StairStructure::LightFrame => core::StairStructure::LightFrame,
                StairStructure::Cantilever => core::StairStructure::Cantilever,
                StairStructure::Newel => core::StairStructure::Newel,
            },
            closed_risers: d.closed_risers,
            tread: d.tread,
            tread_material: d.tread_material.map(core::MaterialId),
            stringer: d.stringer,
            split: d.split,
            arrival: d.arrival,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Railings {
    None,
    Left,
    Right,
    Both,
}

fn both() -> Railings {
    Railings::Both
}

fn is_both(r: &Railings) -> bool {
    *r == Railings::Both
}

/// A wall trimmed under a roof (version 7).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallRoof {
    pub wall: u64,
    pub roof: u64,
}

/// A pitched roof (version 7): its footprint, the pitch of each side
/// (`null`: a gable), the height of its top face at the footprint and the
/// overhang.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Roof {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub roof_type: u64,
    pub level: u64,
    pub outline: Vec<Xy>,
    pub slopes: Vec<Option<f64>>,
    pub base_offset: f64,
    pub overhang: f64,
    /// Dormers and roof windows (version 32).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dormers: Vec<Dormer>,
    /// Tiles and gutters (version 32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covering: Option<RoofCovering>,
    /// Dormers as ArchiSim 0.48 wrote them (its own version 32, set apart
    /// by [`crate::migrate`]): placed again, by their front's middle, as
    /// the dormers of the roof on opening; never written.
    #[serde(default, skip_serializing)]
    pub legacy_dormers: Vec<LegacyDormer>,
}

/// A dormer as ArchiSim 0.48 wrote it: the middle of its front in plan.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct LegacyDormer {
    pub position: Xy,
    pub width: f64,
    pub height: f64,
    /// `shed` or `gable`.
    pub kind: String,
    pub pitch: f64,
    pub wall_material: u64,
}

/// A dormer or roof window on a plane of a roof (version 32): the side
/// whose plane it stands on, its front's middle along that side (from the
/// side's midpoint) and up the slope.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Dormer {
    pub guid: String,
    pub kind: String,
    pub side: usize,
    pub along: f64,
    pub up: f64,
    pub width: f64,
    pub height: f64,
    pub pitch: f64,
    pub window_width: f64,
    pub window_height: f64,
    pub wall_material: u64,
    pub frame_material: u64,
    pub glass_material: u64,
}

/// What covers a roof (version 32).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RoofCovering {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tiles: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tile_material: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gutter: Option<Gutter>,
}

/// Gutters along a roof's eaves, with their downpipes (version 32).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gutter {
    pub shape: String,
    pub size: f64,
    pub material: u64,
    pub downpipe: f64,
    pub spacing: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SectionKind {
    Section,
    Elevation,
}

/// A section or elevation line (version 7): it looks to the left of
/// `start` → `end`, `depth` metres far.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Section {
    pub id: u64,
    pub name: String,
    pub kind: SectionKind,
    pub start: Xy,
    pub end: Xy,
    pub depth: f64,
    /// Draws its heights (version 10; absent: yes).
    #[serde(default = "yes_heights", skip_serializing_if = "is_yes")]
    pub heights: bool,
    /// What its view shows and how (version 74).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::drafting::Style>,
}

/// A setting-out grid line (version 16).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Grid {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub start: Xy,
    pub end: Xy,
}

/// A module file kept in the project (version 17): where it is, the
/// fingerprint of the file when it was loaded, and its content (a whole
/// `.archisim` file).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ModuleSource {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub stamp: String,
    pub content: serde_json::Value,
}

/// A pipe or duct (version 20).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Run {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub system: String,
    pub path: Vec<Xy>,
    pub elevation: f64,
    pub width: f64,
    pub height: f64,
    /// Fall along the path (version 34).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub slope: f64,
}

/// A device (version 20).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Device {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub kind: String,
    pub name: String,
    pub position: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    pub elevation: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    /// The type of a light point's fitting (version 55).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixture: Option<u64>,
}

/// A picture stuck on a face (version 68).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DecalOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    /// Its centre: x and y in plan, z over the level.
    pub centre: [f64; 3],
    pub normal: [f64; 3],
    /// Degrees.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    pub width: f64,
    pub source: String,
    /// The PNG, in base64.
    pub png: String,
    pub aspect: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<u64>,
}

/// The orthophoto (version 69): its PNG and the plan rectangle it covers.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrthophotoOf {
    pub source: String,
    /// The PNG, in base64.
    pub png: String,
    pub origin: [f64; 2],
    pub u: [f64; 2],
    pub v: [f64; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_roads: bool,
}

/// A road marking (version 65).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarkingOf {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub kind: String,
    pub path: Vec<Xy>,
    pub width: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub dash: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gap: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub depth: f64,
    pub material: u64,
}

/// A false ceiling (version 102).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CeilingOf {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub ceiling_type: u64,
    pub level: u64,
    pub outline: Vec<Xy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Xy>>,
    pub height: f64,
}

/// A modular box (version 103).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoxOf {
    pub id: u64,
    pub guid: String,
    pub mark: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    pub level: u64,
    pub origin: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub angle: f64,
    pub length: f64,
    pub width: f64,
    pub bottom: f64,
    pub height: f64,
    /// A, B, C and D: «free», «wall» or «open».
    pub sides: [String; 4],
    /// Its chassis (version 105); the usual one when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chassis: Option<ChassisOf>,
    /// Where it is (version 106): «design», «approved», «factory»,
    /// «transport» or «placed»; «design» when missing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage: String,
    /// The factory's station it is at.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub station: String,
    /// When it got to its stage, as written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage_date: String,
}

/// The steel chassis of a box (version 105): tubes as «120×100×4» in
/// millimetres.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChassisOf {
    pub edge: String,
    pub post: String,
    pub joist: String,
    /// The ceiling frame, the crown and the parapet's posts; the usual
    /// ones when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof_edge: Option<String>,
    pub roof_joist: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crown: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parapet_post: Option<String>,
    pub spacing: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parapet_spacing: Option<f64>,
    pub middle_beam: bool,
    pub roof_at: f64,
    /// «four» or «six».
    pub lift: String,
}

/// How a material is laid in boards (version 108).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoardLayoutOf {
    pub material: u64,
    pub width: f64,
    pub length: f64,
    pub upright: bool,
    /// «half», «zipper» or «lines».
    pub joints: String,
    /// The joint lines over the level, for «lines».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_material: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_up_to: Option<f64>,
    /// The frame beside each jamb, m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_side: Option<f64>,
    /// The open joint between pieces, m (version 109; before, 6 mm for
    /// joint lines and none for the rest).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<f64>,
}

/// A wall layer composed by hand (version 109).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoardFaceOf {
    pub wall: u64,
    pub layer: usize,
    /// Joint lines on the face: along the wall and up from the level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<[Xy; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<PieceMarkOf>,
    /// The open joint, m, if not its material's (version 110).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<f64>,
}

/// A slab's or a ceiling's layer composed by hand in plan (version 111):
/// one of `slab` or `ceiling`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoardPlanOf {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slab: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<u64>,
    pub layer: usize,
    /// Joint lines in plan, x and y.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joints: Vec<[Xy; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<PieceMarkOf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<f64>,
}

/// What a piece of a composed face takes, by a point inside it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PieceMarkOf {
    pub at: Xy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_site: bool,
}

/// A box type of the catalogue (version 104).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CatalogueOf {
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub revision: u32,
    /// «draft» or «approved».
    pub status: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub approved_on: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CatalogueOptionOf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CatalogueOptionOf {
    pub name: String,
    pub slot: String,
    pub choices: Vec<String>,
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// The limits the modular boxes keep (version 103).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ModularSiteOf {
    pub max_length: f64,
    pub max_width: f64,
    pub road_width: f64,
    pub road_height: f64,
    pub deck_height: f64,
    /// The crane's place (version 106).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crane: Option<Xy>,
    /// Its chart: its name and [radius, tonnes] rows; the usual one when
    /// missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crane_chart: Option<CraneChartOf>,
    /// Tonnes of rigging on the hook; 0,5 when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rigging: Option<f64>,
}

/// A crane's chart (version 106).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CraneChartOf {
    pub name: String,
    pub rows: Vec<[f64; 2]>,
}

/// What is changed of a node of the streets (version 113): its level and
/// `NodeSettings::encode` with the streets' ids.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NodeOf {
    pub level: u64,
    pub node: String,
}

/// An urban surface drawn by its outline (version 117): its kind, edge,
/// height, joints and bays in `settings` (`UrbanSurface::encode`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SurfaceOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub outline: Vec<Xy>,
    pub material: u64,
    pub edge_material: u64,
    pub settings: String,
}

/// A roundabout or a square where streets meet (version 64).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RoundaboutOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub centre: Xy,
    pub radius: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub island: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub apron: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub top_offset: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plaza: bool,
    pub island_finish: String,
    pub pavement: u64,
    pub kerb_material: u64,
    pub island_material: u64,
}

/// A plot (version 19).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Plot {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub outline: Vec<Xy>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub setback: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reference: String,
    /// Its zone's code (version 119).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub zone: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
}

/// A pool built in the ground (version 42): its outline is the inside
/// face of its shell.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PoolOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub outline: Vec<Xy>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub top_offset: f64,
    pub shallow: f64,
    pub deep: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub slope: f64,
    pub freeboard: f64,
    pub wall: f64,
    pub coping: f64,
    pub lining: u64,
    pub shell: u64,
    pub coping_material: u64,
    pub water: u64,
}

/// A lift (version 59): from its level to `top`, its shaft centred on
/// `position`, the doors on its turned `+y` side.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ElevatorOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub top: u64,
    pub position: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    pub shaft: [f64; 2],
    pub wall: f64,
    pub pit: f64,
    pub overrun: f64,
    pub car: [f64; 3],
    pub door: [f64; 2],
    pub load: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub car_at: Option<u64>,
    pub cut_slabs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<u64>,
}

/// A change of a road's section: `[at, transition, [[band, width]…]]`.
pub(crate) type ChangeOf = (f64, f64, Vec<(String, f64)>);

/// A road (version 19): its axis and cross-section.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Road {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub axis: Vec<Xy>,
    /// The section of before version 60: a carriageway, and on each side
    /// parking, kerb and sidewalk (read when `strips` is empty).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub carriageway: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub parking: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub kerb: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sidewalk: f64,
    /// Its strips across, from the left edge (version 60): `[band, width]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strips: Vec<(String, f64)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single_level: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parking_mode: Option<String>,
    /// `[left, from, to]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buildouts: Vec<(bool, f64, f64)>,
    /// `[at, width]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crossings: Vec<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planting_material: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bike_material: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marking_material: Option<u64>,
    /// Radius of the kerb at street corners (version 61; none: 4 m).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corner_radius: Option<f64>,
    /// Its longitudinal profile (version 61): `[at, z, curve]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profile: Vec<(f64, f64, f64)>,
    /// Where its strips change along it (version 62): `[at, transition,
    /// [[band, width]…]]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<ChangeOf>,
    pub kerb_height: f64,
    pub depth: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub top_offset: f64,
    pub pavement: u64,
    pub kerb_material: u64,
    pub sidewalk_material: u64,
    /// Laid in anarchy (version 114): no crossings, no ground shaped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub free: bool,
    /// Where it leads beyond the area of the surroundings (version 121).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub toward: String,
    /// Stretches with their own materials (version 116): `[from, to,
    /// pavement, kerb, sidewalk, planting]`, the materials by id or null.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skins: Vec<SkinOf>,
    /// Its pieces hidden by hand (version 118): `Road::encode_hidden`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hidden: String,
}

/// A stretch of a road with its own materials (version 116): from, to,
/// pavement, kerb, sidewalk and planting.
pub(crate) type SkinOf = (f64, f64, Option<u64>, Option<u64>, Option<u64>, Option<u64>);

/// A planting (version 25): its line, its rules and the objects it made.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantingOf {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub path: Vec<Xy>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub closed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub smooth: bool,
    /// `line` or `area`.
    pub arrangement: String,
    pub count: u32,
    pub species: Vec<u64>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size_variation: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shape_variation: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub spread: f64,
    pub seed: u64,
    pub members: Vec<u64>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub base_offset: f64,
}

/// Paint on a face of a wall (version 21).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FacePaint {
    pub element: u64,
    /// A wall's `exterior` or `interior`; a volume's `top`, `bottom` or
    /// `side 2` (the side on the edge from corner 2 to 3).
    pub face: String,
    pub material: u64,
}

/// A painted zone of a wall's face (version 21): its outline in metres
/// along the wall (x) and up from the level (y).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PaintZoneOf {
    pub wall: u64,
    pub side: String,
    pub outline: Vec<Xy>,
    pub material: u64,
}

/// A zone of a face looking up or down (version 54).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FaceZoneOf {
    pub element: u64,
    pub face: String,
    pub outline: Vec<Xy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<u64>,
}

/// How a material looks in 3D (version 26).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppearanceOf {
    pub material: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
    /// Grass and flowers growing on it (version 39).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growth: Option<GrowthOf>,
}

/// Grass and flowers growing on a material painted over the ground
/// (version 39): height (m), tufts per m², flower colours and flowers per
/// m².
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrowthOf {
    pub height: f64,
    pub density: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flowers: Vec<String>,
    #[serde(default, skip_serializing_if = "is_nothing")]
    pub bloom: f64,
}

/// Chamfered or rounded edges of a volume (version 26).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EdgeFinishOf {
    /// `chamfer` or `round`.
    pub kind: String,
    pub size: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vertical: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub top: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bottom: bool,
}

/// The price of an item of the measurements (version 31).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PriceOf {
    /// The item of the measurements: "muro:3", "acabado:0:Gres"…
    pub item: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    pub price: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bank: String,
    /// Its decomposition (version 34).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<PieceOf>,
}

/// A piece of a price's decomposition (version 34).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PieceOf {
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub kind: u8,
    pub quantity: f64,
    pub price: f64,
}

/// Overheads, profit and VAT (version 34).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Budget {
    pub overheads: f64,
    pub profit: f64,
    pub vat: f64,
}

impl PriceOf {
    fn out(item: &str, c: &core::PriceConcept) -> Self {
        PriceOf {
            item: item.to_string(),
            code: c.code.clone(),
            unit: c.unit.clone(),
            summary: c.summary.clone(),
            price: c.price,
            text: c.text.clone(),
            bank: c.bank.clone(),
            pieces: c
                .pieces
                .iter()
                .map(|p| PieceOf {
                    code: p.code.clone(),
                    unit: p.unit.clone(),
                    summary: p.summary.clone(),
                    kind: p.kind,
                    quantity: p.quantity,
                    price: p.price,
                })
                .collect(),
        }
    }

    fn into_core(self) -> (String, core::PriceConcept) {
        (
            self.item,
            core::PriceConcept {
                code: self.code,
                unit: self.unit,
                summary: self.summary,
                price: self.price,
                text: self.text,
                bank: self.bank,
                pieces: self
                    .pieces
                    .into_iter()
                    .map(|p| core::PricePiece {
                        code: p.code,
                        unit: p.unit,
                        summary: p.summary,
                        kind: p.kind,
                        quantity: p.quantity,
                        price: p.price,
                    })
                    .collect(),
            },
        )
    }
}

/// A presentation style (version 22).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PresentationStyleOf {
    pub id: u64,
    pub name: String,
    pub background: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palette: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poche: Option<String>,
    pub line_scale: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shadows: bool,
    /// Its own pens, fine and coarse (version 74).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pens: Option<[crate::drafting::Pens; 2]>,
    /// The accent colour and the categories it picks out (version 74).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accent_on: Vec<String>,
    /// The colours as pale washes (version 122).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub washes: bool,
    /// The cuts with the textures of their materials (version 124).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut_textures: bool,
    /// A soft shadow under the furniture in plan (version 126).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub object_shadows: bool,
}

impl PresentationStyleOf {
    pub(crate) fn out(s: &core::PresentationStyle) -> Self {
        use crate::drafting::hex;
        Self {
            id: s.id.0,
            name: s.name.clone(),
            background: hex(s.background),
            palette: s.palette.iter().map(|c| hex(*c)).collect(),
            poche: s.poche.map(hex),
            line_scale: s.line_scale,
            shadows: s.shadows,
            pens: s.pens.map(|p| {
                [
                    crate::drafting::Pens::out(&p.fine),
                    crate::drafting::Pens::out(&p.coarse),
                ]
            }),
            accent: s.accent.map(hex),
            accent_on: s.accent_on.iter().map(|c| c.code().to_string()).collect(),
            washes: s.washes,
            cut_textures: s.cut_textures,
            object_shadows: s.object_shadows,
        }
    }

    pub(crate) fn into_core(self) -> Result<core::PresentationStyle, FileError> {
        use crate::drafting::parse_hex;
        let element = format!("presentation style {}", self.id);
        Ok(core::PresentationStyle {
            id: core::PresentationStyleId(self.id),
            name: self.name,
            background: parse_hex(&element, &self.background)?,
            palette: self
                .palette
                .iter()
                .map(|c| parse_hex(&element, c))
                .collect::<Result<_, _>>()?,
            poche: self.poche.map(|c| parse_hex(&element, &c)).transpose()?,
            line_scale: self.line_scale,
            shadows: self.shadows,
            pens: self.pens.map(|[fine, coarse]| core::StylePens {
                fine: fine.into_core(),
                coarse: coarse.into_core(),
            }),
            accent: self.accent.map(|c| parse_hex(&element, &c)).transpose()?,
            accent_on: self
                .accent_on
                .iter()
                .filter_map(|c| core::Category::from_code(c))
                .collect(),
            washes: self.washes,
            cut_textures: self.cut_textures,
            object_shadows: self.object_shadows,
        })
    }
}

/// A loose edge of the concept phase (version 21).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edge {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub points: Vec<Xy>,
    /// The height of each point (an edge drawn up a face); none, flat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heights: Vec<f64>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub elevation: f64,
}

/// A volume of the concept phase (version 18).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mass {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub level: u64,
    pub shape: MassShapeOf,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub base_offset: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor_height: Option<f64>,
    pub material: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<MassBuildingOf>,
    /// Chamfered or rounded edges (version 26).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<EdgeFinishOf>,
    /// Twisted or bent (version 28).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deform: Option<DeformOf>,
    /// Dressed as a building of the surroundings (version 67).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dress: Option<DressOf>,
}

/// How a mass is dressed as a building of the surroundings (version 67).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DressOf {
    pub style: String,
    pub bay: f64,
    pub window_width: f64,
    pub window_height: f64,
    pub sill: f64,
    pub closure: String,
    pub balcony_depth: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shop: bool,
    pub roof: String,
    pub pitch: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub plinth: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cornice: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub patio: f64,
    /// The ridge turned a right angle (version 70).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ridge_turned: bool,
    /// Walls, trim, roof, joinery, glass and metal.
    pub materials: [u64; 6],
    /// Made as one of the world's buildings (version 72).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<WorldDressOf>,
}

/// A building of the surroundings made as one of the world's (version
/// 72): the number of its place, its typology and its variant.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorldDressOf {
    pub place: u8,
    pub typology: String,
    pub variant: u16,
    /// When it is from (version 73): 0 the place's old way, 1 today's.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub era: u8,
    /// Its state (version 73): 0 in use, 1 abandoned, 2 being built.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub state: u8,
    /// A facility's programme (version 77).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub programme: u8,
    /// The side that is its front, placed by hand (version 78).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<u8>,
    /// What it changes of its place's way (version 79): its roof (`flat`,
    /// `gable`, `hip`), its pitch in per cent and its ground floor a shop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<bool>,
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

impl DressOf {
    pub(crate) fn out(d: &core::Dress) -> Self {
        DressOf {
            style: d.style.code().into(),
            bay: d.bay,
            window_width: d.window_width,
            window_height: d.window_height,
            sill: d.sill,
            closure: d.closure.code().into(),
            balcony_depth: d.balcony_depth,
            shop: d.shop,
            roof: d.roof.code().into(),
            pitch: d.pitch,
            plinth: d.plinth,
            cornice: d.cornice,
            patio: d.patio,
            ridge_turned: d.ridge_turned,
            materials: d.materials.all().map(|m| m.0),
            world: d.world.map(|w| WorldDressOf {
                place: w.place,
                typology: w.typology.code().into(),
                variant: w.variant,
                era: w.era,
                state: w.state,
                programme: w.programme,
                front: w.front,
                roof: w.roof.map(|r| r.code().to_string()),
                pitch: w.pitch,
                shop: w.shop,
            }),
        }
    }

    pub(crate) fn into_core(self, element: &str) -> Result<core::Dress, FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: element.to_string(),
            message: format!("unknown building {what} \"{v}\""),
        };
        let [wall, trim, roof, joinery, glass, metal] = self.materials.map(core::MaterialId);
        Ok(core::Dress {
            style: core::BuildingStyle::from_code(&self.style)
                .ok_or_else(|| bad("style", &self.style))?,
            bay: self.bay,
            window_width: self.window_width,
            window_height: self.window_height,
            sill: self.sill,
            closure: core::Closure::from_code(&self.closure)
                .ok_or_else(|| bad("closure", &self.closure))?,
            balcony_depth: self.balcony_depth,
            shop: self.shop,
            roof: core::EnvRoof::from_code(&self.roof).ok_or_else(|| bad("roof", &self.roof))?,
            pitch: self.pitch,
            plinth: self.plinth,
            cornice: self.cornice,
            patio: self.patio,
            ridge_turned: self.ridge_turned,
            world: match self.world {
                Some(w) => Some(core::WorldDress {
                    place: w.place,
                    typology: core::WorldTypology::from_code(&w.typology)
                        .ok_or_else(|| bad("typology", &w.typology))?,
                    variant: w.variant,
                    era: w.era.min(1),
                    state: w.state.min(2),
                    programme: w
                        .programme
                        .min((archisim_core::world_programmes().len() - 1) as u8),
                    front: w.front,
                    roof: w.roof.as_deref().and_then(core::EnvRoof::from_code),
                    pitch: w.pitch,
                    shop: w.shop,
                }),
                None => None,
            },
            materials: core::DressMaterials {
                wall,
                trim,
                roof,
                joinery,
                glass,
                metal,
            },
        })
    }
}

/// A twist and a bend, in degrees (version 28).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeformOf {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub twist: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bend: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bend_direction: f64,
}

impl DeformOf {
    pub(crate) fn out(d: &core::Deform) -> Self {
        DeformOf {
            twist: d.twist.to_degrees(),
            bend: d.bend.to_degrees(),
            bend_direction: d.bend_direction.to_degrees(),
        }
    }

    pub(crate) fn into_core(self) -> core::Deform {
        core::Deform {
            twist: self.twist.to_radians(),
            bend: self.bend.to_radians(),
            bend_direction: self.bend_direction.to_radians(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
pub(crate) enum MassShapeOf {
    Prism {
        outline: Vec<Xy>,
    },
    Sweep {
        path: Vec<Xy>,
        width: f64,
        /// Any profile, across and up (version 28).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<Vec<Xy>>,
    },
    /// Round forms (version 26).
    Sphere {
        center: Xy,
        radius: f64,
    },
    Cylinder {
        center: Xy,
        radius: f64,
    },
    Cone {
        center: Xy,
        radius: f64,
        top_radius: f64,
    },
    /// A half-section: (distance from the axis, height) of each point.
    Revolution {
        center: Xy,
        profile: Vec<Xy>,
    },
    /// A closed solid (version 26): points `[x, y, z]` (`z` over the
    /// base), triangles by point, and the face of each triangle.
    Mesh {
        points: Vec<[f64; 3]>,
        triangles: Vec<[u32; 3]>,
        faces: Vec<u32>,
    },
}

impl MassShapeOf {
    pub(crate) fn out(shape: &core::MassShape) -> Self {
        use core::{MassShape, Primitive};
        match shape {
            MassShape::Prism(o) => MassShapeOf::Prism {
                outline: o.iter().copied().map(xy).collect(),
            },
            MassShape::Sweep {
                path,
                width,
                profile,
            } => MassShapeOf::Sweep {
                path: path.iter().copied().map(xy).collect(),
                width: *width,
                profile: profile
                    .as_ref()
                    .map(|p| p.iter().copied().map(xy).collect()),
            },
            MassShape::Primitive(Primitive::Sphere { center, radius }) => MassShapeOf::Sphere {
                center: xy(*center),
                radius: *radius,
            },
            MassShape::Primitive(Primitive::Cylinder { center, radius }) => MassShapeOf::Cylinder {
                center: xy(*center),
                radius: *radius,
            },
            MassShape::Primitive(Primitive::Cone {
                center,
                radius,
                top_radius,
            }) => MassShapeOf::Cone {
                center: xy(*center),
                radius: *radius,
                top_radius: *top_radius,
            },
            MassShape::Primitive(Primitive::Revolution { center, profile }) => {
                MassShapeOf::Revolution {
                    center: xy(*center),
                    profile: profile.iter().copied().map(xy).collect(),
                }
            }
            MassShape::Mesh(m) => MassShapeOf::Mesh {
                points: m.positions.clone(),
                triangles: m.triangles.clone(),
                faces: m.faces.clone(),
            },
        }
    }

    pub(crate) fn into_core(self) -> core::MassShape {
        use core::{MassShape, Primitive};
        let pt = |p: Xy| Point2::new(p[0], p[1]);
        match self {
            MassShapeOf::Prism { outline } => {
                MassShape::Prism(outline.into_iter().map(pt).collect())
            }
            MassShapeOf::Sweep {
                path,
                width,
                profile,
            } => MassShape::Sweep {
                path: path.into_iter().map(pt).collect(),
                width,
                profile: profile.map(|p| p.into_iter().map(pt).collect()),
            },
            MassShapeOf::Sphere { center, radius } => MassShape::Primitive(Primitive::Sphere {
                center: pt(center),
                radius,
            }),
            MassShapeOf::Cylinder { center, radius } => MassShape::Primitive(Primitive::Cylinder {
                center: pt(center),
                radius,
            }),
            MassShapeOf::Cone {
                center,
                radius,
                top_radius,
            } => MassShape::Primitive(Primitive::Cone {
                center: pt(center),
                radius,
                top_radius,
            }),
            MassShapeOf::Revolution { center, profile } => {
                MassShape::Primitive(Primitive::Revolution {
                    center: pt(center),
                    profile: profile.into_iter().map(pt).collect(),
                })
            }
            MassShapeOf::Mesh {
                points,
                triangles,
                faces,
            } => MassShape::Mesh(core::MassMesh {
                positions: points,
                triangles,
                faces,
            }),
        }
    }
}

impl EdgeFinishOf {
    pub(crate) fn out(f: &core::EdgeFinish) -> Self {
        Self {
            kind: match f.kind {
                core::EdgeKind::Chamfer => "chamfer",
                core::EdgeKind::Round => "round",
            }
            .into(),
            size: f.size,
            vertical: f.vertical,
            top: f.top,
            bottom: f.bottom,
        }
    }

    pub(crate) fn into_core(self, element: &str) -> Result<core::EdgeFinish, FileError> {
        let kind = match self.kind.as_str() {
            "chamfer" => core::EdgeKind::Chamfer,
            "round" => core::EdgeKind::Round,
            k => {
                return Err(FileError::Value {
                    element: element.into(),
                    message: format!("unknown edge finish «{k}»"),
                })
            }
        };
        Ok(core::EdgeFinish {
            kind,
            size: self.size,
            vertical: self.vertical,
            top: self.top,
            bottom: self.bottom,
        })
    }
}

/// The building a mass was turned into (version 18).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MassBuildingOf {
    pub wall_type: u64,
    pub ground_type: u64,
    pub floor_type: u64,
    pub roof_type: u64,
    pub elements: Vec<u64>,
    pub made_from: MassFrom,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MassFrom {
    pub outline: Vec<Xy>,
    pub base_offset: f64,
    pub height: f64,
}

/// A copy of a module (version 17).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Module {
    pub id: u64,
    pub guid: String,
    pub source: u64,
    pub level: u64,
    pub position: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mirror: bool,
    /// What the copy of a box type chose (version 104): option → type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<[String; 2]>,
}

/// A footing (version 16): `pad` at a point (under a column), `strip`
/// along a line (under a wall) or `tie_beam` between two points.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Footing {
    pub id: u64,
    pub guid: String,
    pub level: u64,
    pub kind: FootingKindOf,
    pub material: u64,
    pub width: f64,
    pub depth: f64,
    pub top_offset: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, tag = "shape", rename_all = "snake_case")]
pub(crate) enum FootingKindOf {
    Pad {
        position: Xy,
        length: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        rotation: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        column: Option<u64>,
    },
    Strip {
        start: Xy,
        end: Xy,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wall: Option<u64>,
    },
    TieBeam {
        start: Xy,
        end: Xy,
    },
}

fn footing_kind_out(k: core::FootingKind) -> FootingKindOf {
    match k {
        core::FootingKind::Pad {
            position,
            length,
            rotation,
            column,
        } => FootingKindOf::Pad {
            position: xy(position),
            length,
            rotation,
            column: column.map(|c| c.0),
        },
        core::FootingKind::Strip { start, end, wall } => FootingKindOf::Strip {
            start: xy(start),
            end: xy(end),
            wall: wall.map(|w| w.0),
        },
        core::FootingKind::TieBeam { start, end } => FootingKindOf::TieBeam {
            start: xy(start),
            end: xy(end),
        },
    }
}

fn point_of(p: Xy) -> Point2 {
    Point2::new(p[0], p[1])
}

fn footing_kind_in(k: &FootingKindOf) -> core::FootingKind {
    match *k {
        FootingKindOf::Pad {
            position,
            length,
            rotation,
            column,
        } => core::FootingKind::Pad {
            position: point_of(position),
            length,
            rotation,
            column: column.map(core::ColumnId),
        },
        FootingKindOf::Strip { start, end, wall } => core::FootingKind::Strip {
            start: point_of(start),
            end: point_of(end),
            wall: wall.map(core::WallId),
        },
        FootingKindOf::TieBeam { start, end } => core::FootingKind::TieBeam {
            start: point_of(start),
            end: point_of(end),
        },
    }
}

fn yes_heights() -> bool {
    true
}

fn is_yes(v: &bool) -> bool {
    *v
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Phase {
    New,
    Existing,
    Demolished,
}

/// The discipline given by hand to one element (version 15).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DisciplineOf {
    pub id: u64,
    pub discipline: Discipline,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Discipline {
    Architecture,
    Structure,
    Services,
    Site,
}

impl Discipline {
    fn out(d: core::ElementDiscipline) -> Self {
        match d {
            core::ElementDiscipline::Architecture => Discipline::Architecture,
            core::ElementDiscipline::Structure => Discipline::Structure,
            core::ElementDiscipline::Services => Discipline::Services,
            core::ElementDiscipline::Site => Discipline::Site,
        }
    }

    fn into_core(self) -> core::ElementDiscipline {
        match self {
            Discipline::Architecture => core::ElementDiscipline::Architecture,
            Discipline::Structure => core::ElementDiscipline::Structure,
            Discipline::Services => core::ElementDiscipline::Services,
            Discipline::Site => core::ElementDiscipline::Site,
        }
    }
}

/// A parameter of the project (version 13).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UserParameter {
    pub id: u64,
    pub guid: String,
    pub name: String,
    /// `text`, `number`, `integer`, `length`, `area`, `bool` or `choice`.
    pub kind: String,
    /// The options of a `choice`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// Its IFC property set.
    pub group: String,
    pub categories: Vec<String>,
    pub by_type: bool,
    /// Text, number or true/false.
    pub default: serde_json::Value,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// A value of a parameter given to an element or a type (version 13).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ParameterValue {
    /// The element or type, by id.
    pub element: u64,
    pub parameter: u64,
    pub value: serde_json::Value,
}

fn user_value_out(v: &core::Value) -> serde_json::Value {
    match v {
        core::Value::Text(t) => serde_json::Value::from(t.as_str()),
        core::Value::Bool(b) => serde_json::Value::from(*b),
        core::Value::Number(n) => serde_json::Value::from(*n),
        core::Value::Material(m) => serde_json::Value::from(*m),
    }
}

fn user_value_in(v: &serde_json::Value) -> Option<core::Value> {
    Some(match v {
        serde_json::Value::String(t) => core::Value::Text(t.clone()),
        serde_json::Value::Bool(b) => core::Value::Bool(*b),
        serde_json::Value::Number(n) => core::Value::Number(n.as_f64()?),
        _ => return None,
    })
}

/// The phase of one element, by its id (version 7).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PhaseOf {
    pub id: u64,
    pub phase: Phase,
}

/// A column or beam section (version 7), in metres.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, tag = "shape", rename_all = "snake_case")]
pub(crate) enum Profile {
    Rectangle {
        width: f64,
        depth: f64,
    },
    Circle {
        diameter: f64,
    },
    IShape {
        width: f64,
        depth: f64,
        web: f64,
        flange: f64,
    },
    UShape {
        width: f64,
        depth: f64,
        web: f64,
        flange: f64,
    },
    TShape {
        width: f64,
        depth: f64,
        web: f64,
        flange: f64,
    },
    LShape {
        width: f64,
        depth: f64,
        thickness: f64,
    },
    RectHollow {
        width: f64,
        depth: f64,
        wall: f64,
    },
    CircleHollow {
        diameter: f64,
        wall: f64,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MemberUsage {
    Column,
    Beam,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MemberType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub usage: MemberUsage,
    pub material: u64,
    pub profile: Profile,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Column {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub member_type: u64,
    pub level: u64,
    pub position: Xy,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: f64,
    pub base_offset: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<WallTop>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Beam {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub member_type: u64,
    pub level: u64,
    pub start: Xy,
    pub end: Xy,
    pub top_offset: f64,
}

fn profile_out(p: core::Profile) -> Profile {
    match p {
        core::Profile::Rectangle { width, depth } => Profile::Rectangle { width, depth },
        core::Profile::Circle { diameter } => Profile::Circle { diameter },
        core::Profile::IShape {
            width,
            depth,
            web,
            flange,
        } => Profile::IShape {
            width,
            depth,
            web,
            flange,
        },
        core::Profile::UShape {
            width,
            depth,
            web,
            flange,
        } => Profile::UShape {
            width,
            depth,
            web,
            flange,
        },
        core::Profile::TShape {
            width,
            depth,
            web,
            flange,
        } => Profile::TShape {
            width,
            depth,
            web,
            flange,
        },
        core::Profile::LShape {
            width,
            depth,
            thickness,
        } => Profile::LShape {
            width,
            depth,
            thickness,
        },
        core::Profile::RectHollow { width, depth, wall } => {
            Profile::RectHollow { width, depth, wall }
        }
        core::Profile::CircleHollow { diameter, wall } => Profile::CircleHollow { diameter, wall },
    }
}

fn profile_in(p: Profile) -> core::Profile {
    match p {
        Profile::Rectangle { width, depth } => core::Profile::Rectangle { width, depth },
        Profile::Circle { diameter } => core::Profile::Circle { diameter },
        Profile::IShape {
            width,
            depth,
            web,
            flange,
        } => core::Profile::IShape {
            width,
            depth,
            web,
            flange,
        },
        Profile::UShape {
            width,
            depth,
            web,
            flange,
        } => core::Profile::UShape {
            width,
            depth,
            web,
            flange,
        },
        Profile::TShape {
            width,
            depth,
            web,
            flange,
        } => core::Profile::TShape {
            width,
            depth,
            web,
            flange,
        },
        Profile::LShape {
            width,
            depth,
            thickness,
        } => core::Profile::LShape {
            width,
            depth,
            thickness,
        },
        Profile::RectHollow { width, depth, wall } => {
            core::Profile::RectHollow { width, depth, wall }
        }
        Profile::CircleHollow { diameter, wall } => core::Profile::CircleHollow { diameter, wall },
    }
}

fn top_out(top: core::WallTop) -> Option<WallTop> {
    match top {
        core::WallTop::Unconnected => None,
        core::WallTop::Level { level, offset } => Some(WallTop {
            level: level.0,
            offset,
        }),
    }
}

fn top_in(top: Option<WallTop>) -> core::WallTop {
    match top {
        None => core::WallTop::Unconnected,
        Some(t) => core::WallTop::Level {
            level: core::LevelId(t.level),
            offset: t.offset,
        },
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Dimension {
    pub id: u64,
    pub level: u64,
    pub points: Vec<Xy>,
    pub direction: Xy,
    pub position: Xy,
    /// What each point is tied to (`null`: free); absent when none is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors: Vec<Option<Anchor>>,
    /// Drawn in this section or elevation (version 134); absent in plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<u64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(crate) enum AnchorSide {
    Exterior,
    Axis,
    Interior,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case", tag = "kind")]
pub(crate) enum Anchor {
    WallEnd {
        wall: u64,
        start: bool,
        side: AnchorSide,
    },
    Jamb {
        opening: u64,
        end: bool,
        side: AnchorSide,
    },
    SlabCorner {
        slab: u64,
        index: usize,
    },
    LevelHeight {
        level: u64,
    },
    SlabFace {
        slab: u64,
        top: bool,
    },
    OpeningEdge {
        opening: u64,
        edge: OpeningEdge,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(crate) enum OpeningEdge {
    Sill,
    Head,
    Start,
    End,
}

impl Anchor {
    fn out(a: core::Anchor) -> Self {
        let side = |s: core::AnchorSide| match s {
            core::AnchorSide::Exterior => AnchorSide::Exterior,
            core::AnchorSide::Axis => AnchorSide::Axis,
            core::AnchorSide::Interior => AnchorSide::Interior,
        };
        match a {
            core::Anchor::WallEnd {
                wall,
                start,
                side: s,
            } => Anchor::WallEnd {
                wall: wall.0,
                start,
                side: side(s),
            },
            core::Anchor::Jamb {
                opening,
                end,
                side: s,
            } => Anchor::Jamb {
                opening: opening.0,
                end,
                side: side(s),
            },
            core::Anchor::SlabCorner { slab, index } => Anchor::SlabCorner {
                slab: slab.0,
                index,
            },
            core::Anchor::LevelHeight { level } => Anchor::LevelHeight { level: level.0 },
            core::Anchor::SlabFace { slab, top } => Anchor::SlabFace { slab: slab.0, top },
            core::Anchor::OpeningEdge { opening, edge } => Anchor::OpeningEdge {
                opening: opening.0,
                edge: match edge {
                    core::OpeningEdge::Sill => OpeningEdge::Sill,
                    core::OpeningEdge::Head => OpeningEdge::Head,
                    core::OpeningEdge::Start => OpeningEdge::Start,
                    core::OpeningEdge::End => OpeningEdge::End,
                },
            },
        }
    }

    fn into_core(self) -> core::Anchor {
        let side = |s: AnchorSide| match s {
            AnchorSide::Exterior => core::AnchorSide::Exterior,
            AnchorSide::Axis => core::AnchorSide::Axis,
            AnchorSide::Interior => core::AnchorSide::Interior,
        };
        match self {
            Anchor::WallEnd {
                wall,
                start,
                side: s,
            } => core::Anchor::WallEnd {
                wall: core::WallId(wall),
                start,
                side: side(s),
            },
            Anchor::Jamb {
                opening,
                end,
                side: s,
            } => core::Anchor::Jamb {
                opening: core::OpeningId(opening),
                end,
                side: side(s),
            },
            Anchor::SlabCorner { slab, index } => core::Anchor::SlabCorner {
                slab: core::SlabId(slab),
                index,
            },
            Anchor::LevelHeight { level } => core::Anchor::LevelHeight {
                level: core::LevelId(level),
            },
            Anchor::SlabFace { slab, top } => core::Anchor::SlabFace {
                slab: core::SlabId(slab),
                top,
            },
            Anchor::OpeningEdge { opening, edge } => core::Anchor::OpeningEdge {
                opening: core::OpeningId(opening),
                edge: match edge {
                    OpeningEdge::Sill => core::OpeningEdge::Sill,
                    OpeningEdge::Head => core::OpeningEdge::Head,
                    OpeningEdge::Start => core::OpeningEdge::Start,
                    OpeningEdge::End => core::OpeningEdge::End,
                },
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ElevationMark {
    pub id: u64,
    pub level: u64,
    pub point: Xy,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Project {
    pub name: String,
    pub guid: String,
    pub site_guid: String,
    pub building_guid: String,
    /// True north, degrees clockwise from the plan's up (version 7).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub true_north: f64,
    /// The sun of the shadows (version 22): day of the year and solar
    /// hour; absent: the spring equinox at 11.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<[f64; 2]>,
    /// Room uses offered in this project (version 9; `space_usages` in
    /// the version 7 and 8 files of phase 2); absent: the program's
    /// default list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub room_usages: Vec<String>,
    /// Where the project is on the map (version 11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub georeference: Option<Georeference>,
    /// The aerial picture on the ground (version 69).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orthophoto: Option<OrthophotoOf>,
    /// The area of the surroundings (version 120).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surroundings: Vec<Xy>,
    /// Use, accessibility and sprinklers for the code checks (version
    /// 12); absent: a dwelling, without either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Code>,
}

/// The building's settings for the code checks (version 12).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Code {
    /// `dwelling`, `public_residential`, `administrative`, `teaching`,
    /// `hospital`, `commercial`, `assembly` or `parking`.
    pub building_use: String,
    /// `none`, `routes` or `wheelchair_dwelling`.
    pub accessibility: String,
    #[serde(default)]
    pub sprinklers: bool,
}

/// Map coordinates of the ±0,00 (version 11).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Georeference {
    /// `EPSG:<code>`.
    pub crs: String,
    pub eastings: f64,
    pub northings: f64,
    pub height: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Level {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub elevation: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CutPattern {
    Solid,
    Diagonal,
    Cross,
    Insulation,
    Dots,
    Empty,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Material {
    pub id: u64,
    pub name: String,
    pub category: String,
    /// `#RRGGBB`.
    pub cut_color: String,
    pub cut_pattern: CutPattern,
    /// Intersection priority, 0–999 (version 7); by layer function if
    /// absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<u16>,
    /// Its texture where cut in a presentation «Con tramas» (version
    /// 124), by the hatch pattern's code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayerFunction {
    Structure,
    Substrate,
    Insulation,
    AirGap,
    Membrane,
    Finish,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layer {
    pub material: u64,
    pub thickness: f64,
    pub function: LayerFunction,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WallFunction {
    Exterior,
    Interior,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub function: WallFunction,
    /// From the exterior face to the interior face.
    pub layers: Vec<Layer>,
    /// Skirtings, bands, cornices and copings (version 29).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sweeps: Vec<WallSweepOf>,
    /// Which finish wraps round free ends (version 41). Absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_ends: Option<WrapOf>,
    /// Which finish wraps into the reveals of doors and windows (version
    /// 41). Absent: the exterior render of a façade whose first layer is a
    /// finish, as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_inserts: Option<WrapOf>,
    /// Which finish turns over the top (version 134). Absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_top: Option<WrapOf>,
    /// How many layers wrap on each side, [exterior, interior] (version
    /// 137). Absent: one each.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_layers: Option<[usize; 2]>,
    /// The bond of its exterior finish and its slab fronts (version 49).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facade: Option<FacadeOf>,
    /// Its batters and footing (version 100). Absent: upright faces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<WallSectionOf>,
}

/// A wall's section across (version 100): batters of the exterior and
/// interior faces, the layer that grows and the footing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallSectionOf {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub batter_ext: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub batter_int: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<usize>,
    /// `[toe exterior, toe interior, depth]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footing: Option<[f64; 3]>,
}

impl WallSectionOf {
    pub fn out(s: &core::WallSection) -> Self {
        WallSectionOf {
            batter_ext: s.batter_ext,
            batter_int: s.batter_int,
            layer: s.layer,
            footing: s.footing.map(|f| [f.toe_ext, f.toe_int, f.depth]),
        }
    }

    pub fn into_core(self) -> core::WallSection {
        core::WallSection {
            batter_ext: self.batter_ext,
            batter_int: self.batter_int,
            layer: self.layer,
            footing: self
                .footing
                .map(|[toe_ext, toe_int, depth]| core::WallFooting {
                    toe_ext,
                    toe_int,
                    depth,
                }),
        }
    }
}

/// The bond of a façade (version 49).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CoursingOf {
    pub system: String,
    /// Length, height and depth (header face) of the piece; the joint.
    pub piece: [f64; 3],
    pub joint: f64,
    pub bond: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint_material: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<u64>,
    /// `plain`, `headers`, `courses N` or `diamonds N`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub soldier_heads: bool,
}

impl CoursingOf {
    fn out(c: &core::Coursing) -> Self {
        CoursingOf {
            system: c.system.key().into(),
            piece: [c.length, c.height, c.depth],
            joint: c.joint,
            bond: c.bond.key().into(),
            joint_material: c.joint_material.map(|m| m.0),
            accent: c.accent.map(|m| m.0),
            pattern: match c.pattern {
                core::Pattern::Plain => None,
                core::Pattern::Headers => Some("headers".into()),
                core::Pattern::Courses(n) => Some(format!("courses {n}")),
                core::Pattern::Diamonds(n) => Some(format!("diamonds {n}")),
            },
            soldier_heads: c.soldier_heads,
        }
    }

    fn into_core(self) -> core::Coursing {
        let pattern = match self
            .pattern
            .as_deref()
            .map(|p| p.split_once(' ').unwrap_or((p, "")))
        {
            Some(("headers", _)) => core::Pattern::Headers,
            Some(("courses", n)) => core::Pattern::Courses(n.parse().unwrap_or(4)),
            Some(("diamonds", n)) => core::Pattern::Diamonds(n.parse().unwrap_or(3)),
            _ => core::Pattern::Plain,
        };
        core::Coursing {
            system: core::FacadeSystem::from_key(&self.system).unwrap_or_default(),
            length: self.piece[0],
            height: self.piece[1],
            depth: self.piece[2],
            joint: self.joint,
            bond: core::Bond::from_key(&self.bond).unwrap_or_default(),
            joint_material: self.joint_material.map(core::MaterialId),
            accent: self.accent.map(core::MaterialId),
            pattern,
            soldier_heads: self.soldier_heads,
        }
    }
}

/// The piece over the slab edges (version 49).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlabFrontOf {
    pub coursing: CoursingOf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<u64>,
    #[serde(default)]
    pub projection: f64,
    #[serde(default)]
    pub over: f64,
}

/// The façade of a wall type (version 49).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FacadeOf {
    pub coursing: CoursingOf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slab_front: Option<SlabFrontOf>,
}

impl FacadeOf {
    pub(crate) fn out(f: &core::Facade) -> Self {
        FacadeOf {
            coursing: CoursingOf::out(&f.coursing),
            slab_front: f.slab_front.as_ref().map(|s| SlabFrontOf {
                coursing: CoursingOf::out(&s.coursing),
                material: s.material.map(|m| m.0),
                projection: s.projection,
                over: s.over,
            }),
        }
    }

    pub(crate) fn into_core(self) -> core::Facade {
        core::Facade {
            coursing: self.coursing.into_core(),
            slab_front: self.slab_front.map(|s| core::SlabFront {
                coursing: s.coursing.into_core(),
                material: s.material.map(core::MaterialId),
                projection: s.projection,
                over: s.over,
            }),
        }
    }
}

/// Revit's «Envolver» of a wall type (version 41).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WrapOf {
    None,
    Exterior,
    Interior,
    Both,
}

impl WrapOf {
    fn out(w: core::Wrap) -> Self {
        match w {
            core::Wrap::None => WrapOf::None,
            core::Wrap::Exterior => WrapOf::Exterior,
            core::Wrap::Interior => WrapOf::Interior,
            core::Wrap::Both => WrapOf::Both,
        }
    }

    fn into_core(self) -> core::Wrap {
        match self {
            WrapOf::None => core::Wrap::None,
            WrapOf::Exterior => core::Wrap::Exterior,
            WrapOf::Interior => core::Wrap::Interior,
            WrapOf::Both => core::Wrap::Both,
        }
    }
}

/// An accessory of a wall type (version 29).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallSweepOf {
    pub kind: String,
    pub side: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_top: bool,
    pub profile: Vec<Xy>,
    pub material: u64,
}

impl WallSweepOf {
    pub(crate) fn out(s: &core::WallSweep) -> Self {
        WallSweepOf {
            kind: s.kind.code().into(),
            side: s.side.code().into(),
            offset: s.offset,
            from_top: s.from_top,
            profile: s.profile.iter().copied().map(xy).collect(),
            material: s.material.0,
        }
    }

    pub(crate) fn into_core(self, element: &str) -> Result<core::WallSweep, FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: element.to_string(),
            message: format!("unknown accessory {what} \"{v}\""),
        };
        Ok(core::WallSweep {
            kind: core::SweepKind::from_code(&self.kind)
                .ok_or_else(|| bad("accesorio", &self.kind))?,
            side: core::SweepSide::from_code(&self.side).ok_or_else(|| bad("lado", &self.side))?,
            offset: self.offset,
            from_top: self.from_top,
            profile: self
                .profile
                .into_iter()
                .map(|p| Point2::new(p[0], p[1]))
                .collect(),
            material: core::MaterialId(self.material),
        })
    }
}

/// The edge of a slab type (version 29).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlabEdgeOf {
    pub profile: Vec<Xy>,
    pub material: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ReferenceLine {
    Center,
    ExteriorFace,
    InteriorFace,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wall {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub wall_type: u64,
    pub level: u64,
    pub start: Xy,
    pub end: Xy,
    /// Curved walls (version 5): `tan(θ/4)` of the arc from `start` to
    /// `end`, positive counter-clockwise. Absent: a straight wall.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bulge: f64,
    pub reference: ReferenceLine,
    pub height: f64,
    pub base_offset: f64,
    /// Top constraint (version 4): up to a level. Absent: the wall has its
    /// own height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<WallTop>,
    /// Whether the start and the end may join other walls (version 40,
    /// Revit's «Permitir unión»). Absent: both may.
    #[serde(default = "both_join", skip_serializing_if = "joins_both")]
    pub allow_join: [bool; 2],
    /// Which ends run through at their corner, a butt join (version 131).
    /// Absent: neither (mitres).
    #[serde(default, skip_serializing_if = "neither_through")]
    pub through: [bool; 2],
    /// Its outline in elevation and holes, `[along, up]` (version 47).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<WallProfile>,
    /// Its own section across (version 100). Absent: its type's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<WallSectionOf>,
}

/// A wall's elevation profile (version 47): outline and holes as
/// `[x, z]`, `x` along the wall from its start and `z` above its base.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallProfile {
    pub outline: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<[f64; 2]>>,
}

fn both_join() -> [bool; 2] {
    [true, true]
}

fn joins_both(v: &[bool; 2]) -> bool {
    v[0] && v[1]
}

fn neither_through(v: &[bool; 2]) -> bool {
    !v[0] && !v[1]
}

/// A wall's top level and the offset from it (version 4).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WallTop {
    pub level: u64,
    pub offset: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SlabFunction {
    Floor,
    BaseSlab,
    Roof,
    /// A false ceiling's type (version 102).
    Ceiling,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlabType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub function: SlabFunction,
    /// From the top face down to the soffit.
    pub layers: Vec<Layer>,
    /// A cornice or an eave round its slabs (version 29).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<SlabEdgeOf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Slab {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub slab_type: u64,
    pub level: u64,
    pub outline: Vec<Xy>,
    pub top_offset: f64,
    /// Holes through the slab (version 6), each an outline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Xy>>,
    /// Inclined slabs (version 7): the slope arrow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slope: Option<SlabSlope>,
}

/// Slope arrow of an inclined slab: the top face rises `slope` metres per
/// metre from `from` towards `to`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlabSlope {
    pub from: Xy,
    pub to: Xy,
    pub slope: f64,
}

/// A family recipe, one text line per array item. `name` and `version`
/// repeat what the recipe says, for whoever reads the file.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Family {
    pub id: u64,
    pub name: String,
    pub version: u32,
    pub source: Vec<String>,
}

/// Parameter values by name: numbers (lengths in metres), `true`/`false`,
/// texts, and materials by their `id`.
pub(crate) type ParamValues = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpeningType {
    pub id: u64,
    pub guid: String,
    pub name: String,
    pub mark: String,
    pub description: String,
    pub family: u64,
    pub values: ParamValues,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Side {
    Exterior,
    Interior,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Hand {
    Left,
    Right,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Opening {
    pub id: u64,
    pub guid: String,
    #[serde(rename = "type")]
    pub opening_type: u64,
    pub wall: u64,
    pub along: f64,
    pub sill: f64,
    pub opens_to: Side,
    pub hand: Hand,
    /// `null` centres the frame in the wall.
    pub setback: Option<f64>,
    /// Instance parameters of the family, if it has any.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub values: ParamValues,
}

// ---- Model → file ------------------------------------------------------

fn xy(p: Point2) -> Xy {
    [p.x, p.y]
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn layers_out(layers: &[core::Layer]) -> Vec<Layer> {
    layers
        .iter()
        .map(|l| Layer {
            material: l.material.0,
            thickness: l.thickness,
            function: match l.function {
                core::LayerFunction::Structure => LayerFunction::Structure,
                core::LayerFunction::Substrate => LayerFunction::Substrate,
                core::LayerFunction::Insulation => LayerFunction::Insulation,
                core::LayerFunction::AirGap => LayerFunction::AirGap,
                core::LayerFunction::Membrane => LayerFunction::Membrane,
                core::LayerFunction::Finish => LayerFunction::Finish,
            },
        })
        .collect()
}

impl ProjectFile {
    pub fn from_model(model: &core::Model) -> Self {
        let p = model.to_parts();
        ProjectFile {
            format: crate::FORMAT.into(),
            version: crate::CURRENT_VERSION,
            units: crate::UNITS.into(),
            generator: format!("ArchiSim {}", env!("CARGO_PKG_VERSION")),
            project: Project {
                name: p.project_name,
                guid: p.project_guid.to_string(),
                site_guid: p.site_guid.to_string(),
                building_guid: p.building_guid.to_string(),
                true_north: p.true_north.to_degrees(),
                sun: (p.sun != core::Sun::default()).then_some([p.sun.day as f64, p.sun.hour]),
                room_usages: p.room_usages,
                georeference: p.georeference.map(|g| Georeference {
                    crs: g.crs,
                    eastings: g.eastings,
                    northings: g.northings,
                    height: g.height,
                }),
                orthophoto: p.orthophoto.as_ref().map(|o| OrthophotoOf {
                    source: o.image.source.clone(),
                    png: crate::meshes::encode(&o.image.png),
                    origin: o.origin,
                    u: o.u,
                    v: o.v,
                    on_roads: o.on_roads,
                }),
                surroundings: p.surroundings.iter().flatten().copied().map(xy).collect(),
                code: (p.code != core::CodeSettings::default()).then(|| Code {
                    building_use: p.code.building_use.code().into(),
                    accessibility: p.code.accessibility.code().into(),
                    sprinklers: p.code.sprinklers,
                }),
            },
            levels: p
                .levels
                .into_iter()
                .map(|l| Level {
                    id: l.id.0,
                    guid: l.guid.to_string(),
                    name: l.name,
                    elevation: l.elevation,
                })
                .collect(),
            materials: p
                .materials
                .into_iter()
                .map(|m| Material {
                    id: m.id.0,
                    name: m.name,
                    category: m.category,
                    cut_color: hex(m.cut_color),
                    priority: m.priority,
                    cut_pattern: match m.cut_pattern {
                        core::CutPattern::Solid => CutPattern::Solid,
                        core::CutPattern::Diagonal => CutPattern::Diagonal,
                        core::CutPattern::Cross => CutPattern::Cross,
                        core::CutPattern::Insulation => CutPattern::Insulation,
                        core::CutPattern::Dots => CutPattern::Dots,
                        core::CutPattern::Empty => CutPattern::Empty,
                    },
                    texture: m.texture.map(|t| t.code().to_string()),
                })
                .collect(),
            wall_types: p
                .wall_types
                .into_iter()
                .map(|t| WallType {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    layers: layers_out(&t.layers),
                    sweeps: t.sweeps.iter().map(WallSweepOf::out).collect(),
                    wrap_ends: (t.wrap_ends != core::Wrap::None).then(|| WrapOf::out(t.wrap_ends)),
                    wrap_top: (t.wrap_top != core::Wrap::None).then(|| WrapOf::out(t.wrap_top)),
                    wrap_layers: (t.wrap_layers != [1, 1]).then_some(t.wrap_layers),
                    wrap_inserts: (t.wrap_inserts
                        != core::Wrap::inserts_by_default(t.function, &t.layers))
                    .then(|| WrapOf::out(t.wrap_inserts)),
                    facade: t.facade.as_ref().map(FacadeOf::out),
                    section: t.section.as_ref().map(WallSectionOf::out),
                    name: t.name,
                    function: match t.function {
                        core::WallFunction::Exterior => WallFunction::Exterior,
                        core::WallFunction::Interior => WallFunction::Interior,
                    },
                })
                .collect(),
            walls: p
                .walls
                .into_iter()
                .map(|w| Wall {
                    id: w.id.0,
                    guid: w.guid.to_string(),
                    wall_type: w.wall_type.0,
                    level: w.level.0,
                    start: xy(w.start),
                    end: xy(w.end),
                    bulge: w.bulge,
                    reference: match w.reference {
                        core::ReferenceLine::Center => ReferenceLine::Center,
                        core::ReferenceLine::ExteriorFace => ReferenceLine::ExteriorFace,
                        core::ReferenceLine::InteriorFace => ReferenceLine::InteriorFace,
                    },
                    height: w.height,
                    base_offset: w.base_offset,
                    allow_join: w.allow_join,
                    through: w.through,
                    section: w.section.as_ref().map(WallSectionOf::out),
                    profile: w.profile.as_ref().map(|p| WallProfile {
                        outline: p.outline.iter().map(|q| [q.x, q.y]).collect(),
                        holes: p
                            .holes
                            .iter()
                            .map(|h| h.iter().map(|q| [q.x, q.y]).collect())
                            .collect(),
                    }),
                    top: match w.top {
                        core::WallTop::Unconnected => None,
                        core::WallTop::Level { level, offset } => Some(WallTop {
                            level: level.0,
                            offset,
                        }),
                    },
                })
                .collect(),
            slab_types: p
                .slab_types
                .into_iter()
                .map(|t| SlabType {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    layers: layers_out(&t.layers),
                    edge: t.edge.as_ref().map(|e| SlabEdgeOf {
                        profile: e.profile.iter().copied().map(xy).collect(),
                        material: e.material.0,
                    }),
                    name: t.name,
                    function: match t.function {
                        core::SlabFunction::Floor => SlabFunction::Floor,
                        core::SlabFunction::BaseSlab => SlabFunction::BaseSlab,
                        core::SlabFunction::Roof => SlabFunction::Roof,
                        core::SlabFunction::Ceiling => SlabFunction::Ceiling,
                    },
                })
                .collect(),
            slabs: p
                .slabs
                .into_iter()
                .map(|s| Slab {
                    id: s.id.0,
                    guid: s.guid.to_string(),
                    slab_type: s.slab_type.0,
                    level: s.level.0,
                    outline: s.outline.into_iter().map(xy).collect(),
                    top_offset: s.top_offset,
                    holes: s
                        .holes
                        .into_iter()
                        .map(|h| h.into_iter().map(xy).collect())
                        .collect(),
                    slope: s.slope.map(|a| SlabSlope {
                        from: xy(a.from),
                        to: xy(a.to),
                        slope: a.slope,
                    }),
                })
                .collect(),
            families: p
                .families
                .iter()
                .map(|f| Family {
                    id: f.id.0,
                    name: f.name().to_string(),
                    version: f.version(),
                    source: f.source.lines().map(str::to_string).collect(),
                })
                .collect(),
            opening_types: p
                .opening_types
                .into_iter()
                .map(|t| OpeningType {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    name: t.name,
                    mark: t.mark,
                    description: t.description,
                    family: t.family.0,
                    values: values_out(&t.values),
                })
                .collect(),
            openings: p
                .openings
                .into_iter()
                .map(|o| Opening {
                    id: o.id.0,
                    guid: o.guid.to_string(),
                    opening_type: o.opening_type.0,
                    wall: o.wall.0,
                    along: o.along,
                    sill: o.sill,
                    opens_to: match o.opens_to {
                        core::WallSide::Exterior => Side::Exterior,
                        core::WallSide::Interior => Side::Interior,
                    },
                    hand: match o.hand {
                        core::Hand::Left => Hand::Left,
                        core::Hand::Right => Hand::Right,
                    },
                    setback: o.setback,
                    values: values_out(&o.values),
                })
                .collect(),
            dimensions: p
                .dimensions
                .into_iter()
                .map(|d| Dimension {
                    id: d.id.0,
                    level: d.level.0,
                    points: d.points.into_iter().map(xy).collect(),
                    direction: xy(d.direction),
                    position: xy(d.position),
                    anchors: d.anchors.into_iter().map(|a| a.map(Anchor::out)).collect(),
                    section: d.section.map(|s| s.0),
                })
                .collect(),
            elevation_marks: p
                .elevation_marks
                .into_iter()
                .map(|m| ElevationMark {
                    id: m.id.0,
                    level: m.level.0,
                    point: xy(m.point),
                })
                .collect(),
            member_types: p
                .member_types
                .into_iter()
                .map(|t| MemberType {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    name: t.name,
                    usage: match t.usage {
                        core::MemberUsage::Column => MemberUsage::Column,
                        core::MemberUsage::Beam => MemberUsage::Beam,
                    },
                    material: t.material.0,
                    profile: profile_out(t.profile),
                })
                .collect(),
            columns: p
                .columns
                .into_iter()
                .map(|c| Column {
                    id: c.id.0,
                    guid: c.guid.to_string(),
                    member_type: c.member_type.0,
                    level: c.level.0,
                    position: xy(c.position),
                    rotation: c.rotation,
                    base_offset: c.base_offset,
                    height: c.height,
                    top: top_out(c.top),
                })
                .collect(),
            beams: p
                .beams
                .into_iter()
                .map(|b| Beam {
                    id: b.id.0,
                    guid: b.guid.to_string(),
                    member_type: b.member_type.0,
                    level: b.level.0,
                    start: xy(b.start),
                    end: xy(b.end),
                    top_offset: b.top_offset,
                })
                .collect(),
            user_parameters: p
                .user_parameters
                .iter()
                .map(|u| UserParameter {
                    id: u.id.0,
                    guid: u.guid.to_string(),
                    name: u.name.clone(),
                    kind: u.kind.code().to_string(),
                    options: match &u.kind {
                        core::UserKind::Choice(o) => o.clone(),
                        _ => Vec::new(),
                    },
                    group: u.group.clone(),
                    categories: u.categories.iter().map(|c| c.code().to_string()).collect(),
                    by_type: u.by_type,
                    default: user_value_out(&u.default),
                    description: u.description.clone(),
                })
                .collect(),
            parameter_values: p
                .parameter_values
                .iter()
                .map(|(element, param, v)| ParameterValue {
                    element: *element,
                    parameter: param.0,
                    value: user_value_out(v),
                })
                .collect(),
            phases: p
                .phases
                .into_iter()
                .map(|(id, ph)| PhaseOf {
                    id,
                    phase: match ph {
                        core::Phase::New => Phase::New,
                        core::Phase::Existing => Phase::Existing,
                        core::Phase::Demolished => Phase::Demolished,
                    },
                })
                .collect(),
            disciplines: p
                .disciplines
                .into_iter()
                .map(|(id, d)| DisciplineOf {
                    id,
                    discipline: Discipline::out(d),
                })
                .collect(),
            sections: p
                .sections
                .into_iter()
                .map(|s| Section {
                    id: s.id.0,
                    name: s.name,
                    kind: match s.kind {
                        core::SectionKind::Section => SectionKind::Section,
                        core::SectionKind::Elevation => SectionKind::Elevation,
                    },
                    start: xy(s.start),
                    end: xy(s.end),
                    depth: s.depth,
                    heights: s.heights,
                    style: (s.style != core::ViewStyle::default())
                        .then(|| crate::drafting::Style::out(&s.style)),
                })
                .collect(),
            grids: p
                .grids
                .into_iter()
                .map(|g| Grid {
                    id: g.id.0,
                    guid: g.guid.to_string(),
                    name: g.name,
                    start: xy(g.start),
                    end: xy(g.end),
                })
                .collect(),
            footings: p
                .footings
                .into_iter()
                .map(|f| Footing {
                    id: f.id.0,
                    guid: f.guid.to_string(),
                    level: f.level.0,
                    kind: footing_kind_out(f.kind),
                    material: f.material.0,
                    width: f.width,
                    depth: f.depth,
                    top_offset: f.top_offset,
                })
                .collect(),
            roofs: p
                .roofs
                .into_iter()
                .map(|r| Roof {
                    id: r.id.0,
                    guid: r.guid.to_string(),
                    roof_type: r.roof_type.0,
                    level: r.level.0,
                    outline: r.outline.into_iter().map(xy).collect(),
                    slopes: r.slopes,
                    base_offset: r.base_offset,
                    overhang: r.overhang,
                    dormers: r
                        .dormers
                        .into_iter()
                        .map(|d| Dormer {
                            guid: d.guid.to_string(),
                            kind: d.kind.code().into(),
                            side: d.side,
                            along: d.along,
                            up: d.up,
                            width: d.width,
                            height: d.height,
                            pitch: d.pitch,
                            window_width: d.window_width,
                            window_height: d.window_height,
                            wall_material: d.wall_material.0,
                            frame_material: d.frame_material.0,
                            glass_material: d.glass_material.0,
                        })
                        .collect(),
                    covering: (r.covering != core::RoofCovering::default()).then(|| RoofCovering {
                        tiles: r.covering.tiles.map(|t| t.code().into()),
                        tile_material: r.covering.tile_material.map(|m| m.0),
                        gutter: r.covering.gutter.map(|g| Gutter {
                            shape: g.shape.code().into(),
                            size: g.size,
                            material: g.material.0,
                            downpipe: g.downpipe,
                            spacing: g.spacing,
                        }),
                    }),
                    legacy_dormers: Vec::new(),
                })
                .collect(),
            terrains: p
                .terrains
                .into_iter()
                .map(|t| Terrain {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    level: t.level.0,
                    points: t.points.iter().map(|q| [q.at.x, q.at.y, q.z]).collect(),
                    material: t.material.0,
                    depth: t.depth,
                    contour: t.contour,
                    lines: t.lines,
                    outline: t
                        .outline
                        .as_ref()
                        .map(|o| o.iter().map(|q| [q.x, q.y]).collect()),
                    show_heights: t.show_heights,
                    slope_arrows: t.slope_arrows,
                    show_earthworks: t.show_earthworks,
                    pads: t
                        .pads
                        .iter()
                        .map(|p| TerrainPad {
                            outline: p.outline.iter().map(|q| [q.x, q.y]).collect(),
                            z: p.z,
                            slope: p.slope,
                            name: p.name.clone(),
                            kind: (p.kind != core::PadKind::Platform)
                                .then(|| p.kind.code().to_string()),
                            tilt: p.tilt.map(|t| PadTilt {
                                from: [t.from.x, t.from.y],
                                dir: t.dir.to_degrees(),
                                grade: t.grade,
                            }),
                            walled: p.walled,
                        })
                        .collect(),
                    ground: t
                        .ground
                        .as_ref()
                        .map(|g| g.iter().map(|q| [q.at.x, q.at.y, q.z]).collect()),
                    swell: ((t.swell - core::USUAL_SWELL).abs() > 1e-9).then_some(t.swell),
                    compaction: ((t.compaction - core::USUAL_COMPACTION).abs() > 1e-9)
                        .then_some(t.compaction),
                    patches: t
                        .patches
                        .into_iter()
                        .map(|p| TerrainPatch {
                            material: p.material.0,
                            regions: p
                                .regions
                                .into_iter()
                                .map(|(o, holes)| TerrainRegion {
                                    outline: o.iter().map(|q| [q.x, q.y]).collect(),
                                    holes: holes
                                        .iter()
                                        .map(|h| h.iter().map(|q| [q.x, q.y]).collect())
                                        .collect(),
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
            object_types: p
                .object_types
                .iter()
                .map(|t| ObjectType {
                    id: t.id.0,
                    guid: t.guid.to_string(),
                    name: t.name.clone(),
                    family: t.family.0,
                    values: values_out(&t.values),
                    mesh: t.mesh.map(|m| m.0),
                    symbol: t.symbol.as_ref().map(SymbolOf::out),
                    more_symbols: t.more_symbols.iter().map(SymbolOf::out).collect(),
                    own: t.own.map(|w| OwnOf {
                        object: w.object.0,
                        base: w.base.0,
                    }),
                    elevation: t.elevation.iter().map(ElevationOf::out).collect(),
                    plan_image: t.plan_image.as_ref().map(|i| PlanImageOf {
                        source: i.source.clone(),
                        png: crate::meshes::encode(&i.png),
                        aspect: i.aspect,
                    }),
                })
                .collect(),
            meshes: p.meshes.iter().map(crate::meshes::mesh_out).collect(),
            face_paints: p
                .face_paints
                .iter()
                .map(|(e, f, m)| FacePaint {
                    element: *e,
                    face: f.code(),
                    material: m.0,
                })
                .collect(),
            appearances: p
                .appearances
                .iter()
                .map(|(m, a)| AppearanceOf {
                    material: m.0,
                    color: a.color.map(crate::drafting::hex),
                    texture: a.texture.map(|t| t.code().to_string()),
                    scale: a.scale,
                    growth: a.growth.map(|g| GrowthOf {
                        height: g.height,
                        density: g.density,
                        flowers: g
                            .flower_colours()
                            .iter()
                            .map(|c| crate::drafting::hex(*c))
                            .collect(),
                        bloom: g.bloom,
                    }),
                })
                .collect(),
            presentation_styles: p
                .presentation_styles
                .iter()
                .map(PresentationStyleOf::out)
                .collect(),
            prices: p.prices.iter().map(|(k, c)| PriceOf::out(k, c)).collect(),
            budget: (p.budget != core::BudgetSettings::default()).then_some(Budget {
                overheads: p.budget.overheads,
                profit: p.budget.profit,
                vat: p.budget.vat,
            }),
            plan_views: p
                .plan_views
                .iter()
                .map(crate::views::PlanViewOf::out)
                .collect(),
            level_styles: p
                .level_styles
                .iter()
                .map(|(l, s)| crate::views::LevelStyleOf::out(*l, s))
                .collect(),
            view_templates: p
                .view_templates
                .iter()
                .map(crate::views::ViewTemplateOf::out)
                .collect(),
            ref_planes: p
                .ref_planes
                .iter()
                .map(crate::views::RefPlaneOf::out)
                .collect(),
            cameras: p.cameras.iter().map(crate::views::CameraOf::out).collect(),
            title_blocks: p
                .title_blocks
                .iter()
                .map(crate::views::TitleBlockOf::out)
                .collect(),
            default_title_block: p.default_title_block.map(|t| t.0),
            paint_zones: p
                .paint_zones
                .iter()
                .map(|z| PaintZoneOf {
                    wall: z.wall.0,
                    side: z.side.code().into(),
                    outline: z.outline.iter().copied().map(xy).collect(),
                    material: z.material.0,
                })
                .collect(),
            face_zones: p
                .face_zones
                .iter()
                .map(|z| FaceZoneOf {
                    element: z.element,
                    face: z.face.code(),
                    outline: z.outline.iter().copied().map(xy).collect(),
                    material: z.material.map(|m| m.0),
                })
                .collect(),
            edges: p
                .edges
                .iter()
                .map(|e| Edge {
                    id: e.id.0,
                    guid: e.guid.to_string(),
                    level: e.level.0,
                    points: e.points.iter().copied().map(xy).collect(),
                    heights: if e.heights.iter().all(|h| h.abs() < 1e-12) {
                        Vec::new()
                    } else {
                        e.heights.clone()
                    },
                    elevation: e.elevation,
                })
                .collect(),
            masses: p
                .masses
                .iter()
                .map(|m| Mass {
                    id: m.id.0,
                    guid: m.guid.to_string(),
                    name: m.name.clone(),
                    level: m.level.0,
                    shape: MassShapeOf::out(&m.shape),
                    finish: m.finish.as_ref().map(EdgeFinishOf::out),
                    deform: m.deform.as_ref().map(DeformOf::out),
                    dress: m.dress.as_ref().map(DressOf::out),
                    base_offset: m.base_offset,
                    height: m.height,
                    floor_height: m.floor_height,
                    material: m.material.0,
                    building: m.building.as_ref().map(|b| MassBuildingOf {
                        wall_type: b.wall_type.0,
                        ground_type: b.ground_type.0,
                        floor_type: b.floor_type.0,
                        roof_type: b.roof_type.0,
                        elements: b.elements.clone(),
                        made_from: MassFrom {
                            outline: b.made_from.0.iter().copied().map(xy).collect(),
                            base_offset: b.made_from.1,
                            height: b.made_from.2,
                        },
                    }),
                })
                .collect(),
            plot_area: p.plot_area,
            plots: p
                .plots
                .iter()
                .map(|x| Plot {
                    id: x.id.0,
                    guid: x.guid.to_string(),
                    name: x.name.clone(),
                    level: x.level.0,
                    outline: x.outline.iter().copied().map(xy).collect(),
                    setback: x.setback,
                    reference: x.reference.clone(),
                    zone: x.zone.map(|z| z.code().to_string()).unwrap_or_default(),
                    locked: x.locked,
                })
                .collect(),
            pools: p
                .pools
                .iter()
                .map(|x| PoolOf {
                    id: x.id.0,
                    guid: x.guid.to_string(),
                    name: x.name.clone(),
                    level: x.level.0,
                    outline: x.outline.iter().copied().map(xy).collect(),
                    top_offset: x.top_offset,
                    shallow: x.shallow,
                    deep: x.deep,
                    slope: x.slope,
                    freeboard: x.freeboard,
                    wall: x.wall,
                    coping: x.coping,
                    lining: x.lining.0,
                    shell: x.shell.0,
                    coping_material: x.coping_material.0,
                    water: x.water.0,
                })
                .collect(),
            elevators: p
                .elevators
                .iter()
                .map(|x| ElevatorOf {
                    id: x.id.0,
                    guid: x.guid.to_string(),
                    name: x.name.clone(),
                    level: x.level.0,
                    top: x.top.0,
                    position: xy(x.position),
                    rotation: x.rotation,
                    shaft: [x.shaft_w, x.shaft_d],
                    wall: x.wall,
                    pit: x.pit,
                    overrun: x.overrun,
                    car: [x.car_w, x.car_d, x.car_h],
                    door: [x.door_w, x.door_h],
                    load: x.load,
                    car_at: x.car_at.map(|l| l.0),
                    cut_slabs: x.cut_slabs,
                    material: x.material.map(|m| m.0),
                })
                .collect(),
            plantings: p
                .plantings
                .iter()
                .map(|x| PlantingOf {
                    id: x.id.0,
                    guid: x.guid.to_string(),
                    name: x.name.clone(),
                    level: x.level.0,
                    path: x.path.iter().copied().map(xy).collect(),
                    closed: x.closed,
                    smooth: x.smooth,
                    arrangement: match x.arrangement {
                        core::Arrangement::Line => "line".into(),
                        core::Arrangement::Area => "area".into(),
                    },
                    count: x.count,
                    species: x.species.iter().map(|t| t.0).collect(),
                    size_variation: x.size_variation,
                    shape_variation: x.shape_variation,
                    spread: x.spread,
                    seed: x.seed,
                    members: x.members.iter().map(|m| m.0).collect(),
                    base_offset: x.base_offset,
                })
                .collect(),
            decals: p
                .decals
                .iter()
                .map(|d| DecalOf {
                    id: d.id.0,
                    guid: d.guid.to_string(),
                    name: d.name.clone(),
                    level: d.level.0,
                    centre: d.centre,
                    normal: d.normal,
                    rotation: d.rotation.to_degrees(),
                    width: d.width,
                    source: d.image.source.clone(),
                    png: crate::meshes::encode(&d.image.png),
                    aspect: d.image.aspect,
                    host: d.host,
                })
                .collect(),
            markings: p
                .markings
                .iter()
                .map(|m| MarkingOf {
                    id: m.id.0,
                    guid: m.guid.to_string(),
                    level: m.level.0,
                    kind: m.kind.code().to_string(),
                    path: m.path.iter().copied().map(xy).collect(),
                    width: m.width,
                    dash: m.dash,
                    gap: m.gap,
                    depth: m.depth,
                    material: m.material.0,
                })
                .collect(),
            ceilings: p
                .ceilings
                .iter()
                .map(|c| CeilingOf {
                    id: c.id.0,
                    guid: c.guid.to_string(),
                    ceiling_type: c.ceiling_type.0,
                    level: c.level.0,
                    outline: c.outline.iter().map(|p| xy(*p)).collect(),
                    holes: c
                        .holes
                        .iter()
                        .map(|h| h.iter().map(|p| xy(*p)).collect())
                        .collect(),
                    height: c.height,
                })
                .collect(),
            boxes: p
                .boxes
                .iter()
                .map(|b| BoxOf {
                    id: b.id.0,
                    guid: b.guid.to_string(),
                    mark: b.mark.clone(),
                    kind: b.kind.clone(),
                    level: b.level.0,
                    origin: xy(b.origin),
                    angle: b.angle,
                    length: b.length,
                    width: b.width,
                    bottom: b.bottom,
                    height: b.height,
                    sides: b.sides.map(|x| x.code().to_string()),
                    chassis: (b.chassis != core::Chassis::default()).then(|| ChassisOf {
                        edge: b.chassis.edge.label(),
                        post: b.chassis.post.label(),
                        joist: b.chassis.joist.label(),
                        roof_edge: Some(b.chassis.roof_edge.label()),
                        roof_joist: b.chassis.roof_joist.label(),
                        crown: Some(b.chassis.crown.label()),
                        parapet_post: Some(b.chassis.parapet_post.label()),
                        spacing: b.chassis.spacing,
                        parapet_spacing: Some(b.chassis.parapet_spacing),
                        middle_beam: b.chassis.middle_beam,
                        roof_at: b.chassis.roof_at,
                        lift: b.chassis.lift.code().to_string(),
                    }),
                    stage: if b.progress.stage == core::BoxStage::Design {
                        String::new()
                    } else {
                        b.progress.stage.code().to_string()
                    },
                    station: b.progress.station.clone(),
                    stage_date: b.progress.date.clone(),
                })
                .collect(),
            modular_site: (p.modular_site != core::ModularSite::default()).then(|| {
                let m = &p.modular_site;
                let usual = core::ModularSite::default();
                ModularSiteOf {
                    max_length: m.max_length,
                    max_width: m.max_width,
                    road_width: m.road_width,
                    road_height: m.road_height,
                    deck_height: m.deck_height,
                    crane: m.crane.map(xy),
                    crane_chart: (m.crane_chart != usual.crane_chart).then(|| CraneChartOf {
                        name: m.crane_chart.name.clone(),
                        rows: m.crane_chart.rows.iter().map(|(r, c)| [*r, *c]).collect(),
                    }),
                    rigging: (m.rigging != usual.rigging).then_some(m.rigging),
                }
            }),
            board_layouts: p
                .board_layouts
                .iter()
                .map(|(m, l)| BoardLayoutOf {
                    material: m.0,
                    width: l.width,
                    length: l.length,
                    upright: l.upright,
                    joints: l.joints.code().to_string(),
                    lines: match &l.joints {
                        core::BoardJoints::Lines(v) => v.clone(),
                        _ => Vec::new(),
                    },
                    accent_material: l.accent.as_ref().map(|a| a.material.0),
                    accent_up_to: l.accent.as_ref().map(|a| a.up_to),
                    accent_side: l.accent.as_ref().map(|a| a.side).filter(|s| *s > 0.0),
                    joint: Some(l.joint),
                })
                .collect(),
            board_faces: p
                .board_faces
                .iter()
                .map(|f| BoardFaceOf {
                    wall: f.wall.0,
                    layer: f.layer,
                    joints: f.joints.iter().map(|(a, b)| [xy(*a), xy(*b)]).collect(),
                    pieces: f
                        .marks
                        .iter()
                        .map(|m| PieceMarkOf {
                            at: xy(m.at),
                            material: m.material.map(|x| x.0),
                            on_site: m.on_site,
                        })
                        .collect(),
                    joint: f.joint,
                })
                .collect(),
            board_plans: p
                .board_plans
                .iter()
                .map(|f| BoardPlanOf {
                    slab: match f.host {
                        core::PlanHost::Slab(s) => Some(s.0),
                        core::PlanHost::Ceiling(_) => None,
                    },
                    ceiling: match f.host {
                        core::PlanHost::Ceiling(c) => Some(c.0),
                        core::PlanHost::Slab(_) => None,
                    },
                    layer: f.layer,
                    joints: f.joints.iter().map(|(a, b)| [xy(*a), xy(*b)]).collect(),
                    pieces: f
                        .marks
                        .iter()
                        .map(|m| PieceMarkOf {
                            at: xy(m.at),
                            material: m.material.map(|x| x.0),
                            on_site: m.on_site,
                        })
                        .collect(),
                    joint: f.joint,
                })
                .collect(),
            catalogue: p.catalogue.as_ref().map(|c| CatalogueOf {
                code: c.code.clone(),
                name: c.name.clone(),
                revision: c.revision,
                status: c.status.code().to_string(),
                approved_on: c.approved_on.clone(),
                notes: c.notes.clone(),
                options: c
                    .options
                    .iter()
                    .map(|o| CatalogueOptionOf {
                        name: o.name.clone(),
                        slot: o.slot.clone(),
                        choices: o.choices.clone(),
                    })
                    .collect(),
            }),
            nodes: p
                .nodes
                .iter()
                .map(|n| NodeOf {
                    level: n.key.level.0,
                    node: n.encode(|r| r.0.to_string()),
                })
                .collect(),
            surfaces: p
                .surfaces
                .iter()
                .map(|x| SurfaceOf {
                    id: x.id.0,
                    guid: x.guid.to_string(),
                    name: x.name.clone(),
                    level: x.level.0,
                    outline: x.outline.iter().copied().map(xy).collect(),
                    material: x.material.0,
                    edge_material: x.edge_material.0,
                    settings: x.encode(),
                })
                .collect(),
            roundabouts: p
                .roundabouts
                .iter()
                .map(|c| RoundaboutOf {
                    id: c.id.0,
                    guid: c.guid.to_string(),
                    name: c.name.clone(),
                    level: c.level.0,
                    centre: xy(c.centre),
                    radius: c.radius,
                    island: c.island,
                    apron: c.apron,
                    top_offset: c.top_offset,
                    plaza: c.plaza,
                    island_finish: c.island_finish.code().to_string(),
                    pavement: c.pavement.0,
                    kerb_material: c.kerb_material.0,
                    island_material: c.island_material.0,
                })
                .collect(),
            roads: p
                .roads
                .iter()
                .map(|r| Road {
                    id: r.id.0,
                    guid: r.guid.to_string(),
                    name: r.name.clone(),
                    level: r.level.0,
                    axis: r.axis.iter().copied().map(xy).collect(),
                    carriageway: 0.0,
                    parking: 0.0,
                    kerb: 0.0,
                    sidewalk: 0.0,
                    strips: r
                        .section
                        .strips
                        .iter()
                        .map(|x| (x.band.code().to_string(), x.width))
                        .collect(),
                    single_level: r.section.single_level,
                    parking_mode: (r.section.parking != core::ParkingMode::Line)
                        .then(|| r.section.parking.code().to_string()),
                    buildouts: r
                        .section
                        .buildouts
                        .iter()
                        .map(|b| (b.left, b.from, b.to))
                        .collect(),
                    crossings: r
                        .section
                        .crossings
                        .iter()
                        .map(|c| (c.at, c.width))
                        .collect(),
                    planting_material: r.section.planting.map(|m| m.0),
                    bike_material: r.section.bike.map(|m| m.0),
                    marking_material: r.section.markings.map(|m| m.0),
                    corner_radius: ((r.section.corner_radius - core::CORNER_RADIUS).abs() > 1e-9)
                        .then_some(r.section.corner_radius),
                    profile: r.profile.iter().map(|p| (p.at, p.z, p.curve)).collect(),
                    changes: r
                        .changes
                        .iter()
                        .map(|c| {
                            (
                                c.at,
                                c.transition,
                                c.strips
                                    .iter()
                                    .map(|x| (x.band.code().to_string(), x.width))
                                    .collect(),
                            )
                        })
                        .collect(),
                    kerb_height: r.section.kerb_height,
                    depth: r.section.depth,
                    top_offset: r.top_offset,
                    pavement: r.pavement.0,
                    kerb_material: r.kerb_material.0,
                    sidewalk_material: r.sidewalk_material.0,
                    free: r.free,
                    toward: r.toward.clone(),
                    skins: r
                        .skins
                        .iter()
                        .map(|k| {
                            let m = |x: Option<core::MaterialId>| x.map(|m| m.0);
                            (
                                k.from,
                                k.to,
                                m(k.pavement),
                                m(k.kerb),
                                m(k.sidewalk),
                                m(k.planting),
                            )
                        })
                        .collect(),
                    hidden: r.encode_hidden(),
                })
                .collect(),
            runs: p
                .runs
                .iter()
                .map(|r| Run {
                    id: r.id.0,
                    guid: r.guid.to_string(),
                    level: r.level.0,
                    system: r.system.code().into(),
                    path: r.path.iter().copied().map(xy).collect(),
                    elevation: r.elevation,
                    width: r.width,
                    height: r.height,
                    slope: r.slope,
                })
                .collect(),
            devices: p
                .devices
                .iter()
                .map(|d| Device {
                    id: d.id.0,
                    guid: d.guid.to_string(),
                    level: d.level.0,
                    kind: d.kind.code().into(),
                    name: d.name.clone(),
                    position: xy(d.position),
                    rotation: d.rotation,
                    elevation: d.elevation,
                    width: d.width,
                    depth: d.depth,
                    height: d.height,
                    fixture: d.fixture.map(|t| t.0),
                })
                .collect(),
            module_sources: p
                .module_sources
                .iter()
                .map(|s| ModuleSource {
                    id: s.id.0,
                    name: s.name.clone(),
                    path: s.path.clone(),
                    stamp: s.stamp.clone(),
                    content: serde_json::from_str(&s.text).unwrap_or(serde_json::Value::Null),
                })
                .collect(),
            modules: p
                .modules
                .iter()
                .map(|m| Module {
                    id: m.id.0,
                    guid: m.guid.to_string(),
                    source: m.source.0,
                    level: m.level.0,
                    position: xy(m.position),
                    rotation: m.rotation,
                    mirror: m.mirror,
                    choices: m
                        .choices
                        .iter()
                        .map(|(a, b)| [a.clone(), b.clone()])
                        .collect(),
                })
                .collect(),
            objects: p
                .objects
                .iter()
                .map(|o| Object {
                    id: o.id.0,
                    guid: o.guid.to_string(),
                    object_type: o.object_type.0,
                    level: o.level.0,
                    position: xy(o.position),
                    rotation: o.rotation,
                    base_offset: o.base_offset,
                    values: values_out(&o.values),
                })
                .collect(),
            railings: p
                .railings
                .into_iter()
                .map(|r| Railing {
                    id: r.id.0,
                    guid: r.guid.to_string(),
                    level: r.level.0,
                    path: r.path.into_iter().map(xy).collect(),
                    base_offset: r.base_offset,
                    height: r.height,
                    post_spacing: r.post_spacing,
                    material: r.material.0,
                    glass: r.glass.map(|g| g.0),
                    railing_type: r.railing_type.map(|t| t.0),
                })
                .collect(),
            curtain_types: p.curtain_types.into_iter().map(curtain_type_out).collect(),
            curtain_walls: p
                .curtain_walls
                .into_iter()
                .map(|c| CurtainWall {
                    id: c.id.0,
                    guid: c.guid.to_string(),
                    curtain_type: c.curtain_type.0,
                    level: c.level.0,
                    start: xy(c.start),
                    end: xy(c.end),
                    base_offset: c.base_offset,
                    height: c.height,
                    top: top_out(c.top),
                    doors: c
                        .doors
                        .into_iter()
                        .map(|d| CurtainDoor {
                            guid: d.guid.to_string(),
                            bay: d.bay,
                            opening_type: d.opening_type.0,
                            opens_to: match d.opens_to {
                                core::WallSide::Exterior => Side::Exterior,
                                core::WallSide::Interior => Side::Interior,
                            },
                            hand: match d.hand {
                                core::Hand::Left => Hand::Left,
                                core::Hand::Right => Hand::Right,
                            },
                        })
                        .collect(),
                })
                .collect(),
            wall_roofs: p
                .wall_roofs
                .iter()
                .map(|(w, r)| WallRoof {
                    wall: w.0,
                    roof: r.0,
                })
                .collect(),
            stairs: p
                .stairs
                .into_iter()
                .map(|s| Stair {
                    id: s.id.0,
                    guid: s.guid.to_string(),
                    level: s.level.0,
                    path: s.path.into_iter().map(xy).collect(),
                    width: s.width,
                    going: s.going,
                    base_offset: s.base_offset,
                    height: s.height,
                    top: top_out(s.top),
                    waist: s.waist,
                    material: s.material.0,
                    usage: match s.usage {
                        core::StairUse::General => StairUse::General,
                        core::StairUse::Restricted => StairUse::Restricted,
                    },
                    railings: match s.railings {
                        core::Railings::None => Railings::None,
                        core::Railings::Left => Railings::Left,
                        core::Railings::Right => Railings::Right,
                        core::Railings::Both => Railings::Both,
                    },
                    railing_type: s.railing_type.map(|t| t.0),
                    design: StairDesign::of(&s.design),
                })
                .collect(),
            draw_layers: crate::drafting::layers_out(&p.draw_layers),
            drafts: crate::drafting::drafts_out(&p.drafts),
            graphics: (p.graphics != core::GraphicStandard::default())
                .then(|| crate::drafting::Graphics::out(&p.graphics)),
            info: crate::drafting::Info::out(&p.info),
            sheets: crate::drafting::sheets_out(&p.sheets),
            viewports: crate::drafting::viewports_out(&p.viewports),
            draft_views: crate::drafting::draft_views_out(&p.draft_views),
            reinforcements: p
                .reinforcements
                .iter()
                .map(|(id, r)| ReinforcementOf::out(*id, r))
                .collect(),
            framings: p
                .framings
                .iter()
                .map(|(id, f)| FramingOf::out(*id, f))
                .collect(),
            frame_edits: p
                .frame_edits
                .iter()
                .map(|(id, e)| FrameEditsOf {
                    wall: id.0,
                    added: e.added.clone(),
                    removed: e.removed.clone(),
                    cuts: e.cuts.clone(),
                    rows: e.rows.clone(),
                    splits: e.splits.clone(),
                    pieces: e
                        .pieces
                        .iter()
                        .map(|p| LoosePieceOf {
                            kind: p.kind.code().into(),
                            from: [p.from.0, p.from.1],
                            to: [p.to.0, p.to.1],
                        })
                        .collect(),
                    own: e.own,
                    bracing: e.bracing.map(|b| b.code().to_string()),
                })
                .collect(),
            floor_systems: p
                .floor_systems
                .iter()
                .map(|(id, f)| FloorSystemOf::out(*id, f))
                .collect(),
            slab_joists: p.slab_joists.iter().map(|(id, a)| (id.0, *a)).collect(),
            detail_legends: p
                .detail_legends
                .iter()
                .map(|(id, l)| DetailLegendOf::out(*id, l))
                .collect(),
            footing_offsets: p
                .footing_offsets
                .iter()
                .map(|(id, v)| (id.0, [v.x, v.y]))
                .collect(),
            footing_piles: p
                .footing_piles
                .iter()
                .map(|(id, pl)| PilesOf {
                    footing: id.0,
                    count: pl.count,
                    diameter: pl.diameter,
                    length: pl.length,
                    capacity: pl.capacity,
                })
                .collect(),
            structure: StructureOf::out(&p.structural_site, &p.structural_loads),
            device_circuits: p
                .device_circuits
                .iter()
                .map(|(d, n)| [d.0, u64::from(*n)])
                .collect(),
            electrical: ElectricalOf::out(&p.electrical_site),
            water: WaterOf::out(&p.water_site),
            thermal: ThermalOf::out(&p.thermal_site),
            ventilation: VentilationOf::out(&p.ventilation_site),
            renewables: RenewablesOf::out(&p.renewables_site),
            plan_template: p.plan_template.map(|t| t.0),
            level_underlays: crate::drafting::level_underlays_out(&p.level_underlays),
            rooms: crate::rooms::rooms_out(&p.rooms),
            tags: crate::rooms::tags_out(&p.tags),
            tables: crate::drafting::tables_out(&p.tables),
        }
    }

    // ---- File → model --------------------------------------------------

    pub fn into_model(self) -> Result<core::Model, FileError> {
        let legacy: Vec<(u64, Vec<LegacyDormer>)> = self
            .roofs
            .iter()
            .filter(|r| !r.legacy_dormers.is_empty())
            .map(|r| {
                let list = r
                    .legacy_dormers
                    .iter()
                    .map(|d| LegacyDormer {
                        position: d.position,
                        width: d.width,
                        height: d.height,
                        kind: d.kind.clone(),
                        pitch: d.pitch,
                        wall_material: d.wall_material,
                    })
                    .collect();
                (r.id, list)
            })
            .collect();
        let mut model = self.into_model_as_written()?;
        // ArchiSim 0.48's dormers, placed again where their fronts were:
        // one that no longer fits on its roof is left out.
        for (roof, list) in legacy {
            for d in list {
                let Some(kind) = core::DormerKind::from_code(&d.kind) else {
                    continue;
                };
                let roof = core::RoofId(roof);
                let Ok(i) =
                    model.add_dormer(roof, kind, core::Point2::new(d.position[0], d.position[1]))
                else {
                    continue;
                };
                let wall = core::MaterialId(d.wall_material);
                let has_wall = model.material(wall).is_some();
                let _ = model.edit_dormer(roof, i, |x| {
                    x.width = d.width;
                    x.height = d.height;
                    x.pitch = d.pitch;
                    if has_wall {
                        x.wall_material = wall;
                    }
                });
            }
        }
        Ok(model)
    }

    fn into_model_as_written(self) -> Result<core::Model, FileError> {
        if self.units != crate::UNITS {
            return Err(FileError::Units(self.units));
        }
        let guid = |element: &str, text: &str| {
            GlobalId::parse(text).ok_or_else(|| FileError::Value {
                element: element.to_string(),
                message: format!("«{text}» is not a 22-character IFC GlobalId"),
            })
        };
        let pt = |p: Xy| Point2::new(p[0], p[1]);

        let project = self.project;
        let mut parts = core::ModelParts {
            project_guid: guid("project", &project.guid)?,
            site_guid: guid("project site", &project.site_guid)?,
            building_guid: guid("project building", &project.building_guid)?,
            project_name: project.name,
            levels: Vec::new(),
            materials: Vec::new(),
            wall_types: Vec::new(),
            walls: Vec::new(),
            slab_types: Vec::new(),
            slabs: Vec::new(),
            families: Vec::new(),
            opening_types: Vec::new(),
            openings: Vec::new(),
            dimensions: Vec::new(),
            elevation_marks: Vec::new(),
            member_types: Vec::new(),
            columns: Vec::new(),
            beams: Vec::new(),
            user_parameters: self
                .user_parameters
                .iter()
                .map(|u| {
                    let bad = |message: String| FileError::Value {
                        element: format!("parameter {} «{}»", u.id, u.name),
                        message,
                    };
                    let kind = match u.kind.as_str() {
                        "text" => core::UserKind::Text,
                        "number" => core::UserKind::Number,
                        "integer" => core::UserKind::Integer,
                        "length" => core::UserKind::Length,
                        "area" => core::UserKind::Area,
                        "bool" => core::UserKind::Bool,
                        "choice" => core::UserKind::Choice(u.options.clone()),
                        other => return Err(bad(format!("unknown kind «{other}»"))),
                    };
                    let categories = u
                        .categories
                        .iter()
                        .map(|c| {
                            core::ParamCategory::from_code(c)
                                .ok_or_else(|| bad(format!("unknown category «{c}»")))
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(core::UserParameter {
                        id: core::UserParameterId(u.id),
                        guid: guid(&format!("parameter {}", u.id), &u.guid)?,
                        name: u.name.clone(),
                        kind,
                        group: u.group.clone(),
                        categories,
                        by_type: u.by_type,
                        default: user_value_in(&u.default).ok_or_else(|| {
                            bad("its default is not a text, number or yes/no".into())
                        })?,
                        description: u.description.clone(),
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            parameter_values: self
                .parameter_values
                .iter()
                .map(|v| {
                    user_value_in(&v.value)
                        .map(|x| (v.element, core::UserParameterId(v.parameter), x))
                        .ok_or_else(|| FileError::Value {
                            element: format!(
                                "value of parameter {} of element {}",
                                v.parameter, v.element
                            ),
                            message: "not a text, number or yes/no".into(),
                        })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            phases: self
                .phases
                .iter()
                .map(|p| {
                    (
                        p.id,
                        match p.phase {
                            Phase::New => core::Phase::New,
                            Phase::Existing => core::Phase::Existing,
                            Phase::Demolished => core::Phase::Demolished,
                        },
                    )
                })
                .collect(),
            disciplines: self
                .disciplines
                .iter()
                .map(|d| (d.id, d.discipline.into_core()))
                .collect(),
            sections: self
                .sections
                .iter()
                .map(|s| -> Result<core::SectionLine, FileError> {
                    Ok(core::SectionLine {
                        id: core::SectionId(s.id),
                        name: s.name.clone(),
                        kind: match s.kind {
                            SectionKind::Section => core::SectionKind::Section,
                            SectionKind::Elevation => core::SectionKind::Elevation,
                        },
                        start: pt(s.start),
                        end: pt(s.end),
                        depth: s.depth,
                        heights: s.heights,
                        style: s
                            .style
                            .clone()
                            .map(|st| st.into_core(&format!("section {}", s.id)))
                            .transpose()?
                            .unwrap_or_default(),
                    })
                })
                .collect::<Result<_, FileError>>()?,
            grids: self
                .grids
                .iter()
                .map(|g| {
                    Ok(core::GridLine {
                        id: core::GridId(g.id),
                        guid: guid(&format!("grid line {}", g.id), &g.guid)?,
                        name: g.name.clone(),
                        start: pt(g.start),
                        end: pt(g.end),
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            footings: self
                .footings
                .iter()
                .map(|f| {
                    Ok(core::Footing {
                        id: core::FootingId(f.id),
                        guid: guid(&format!("footing {}", f.id), &f.guid)?,
                        level: core::LevelId(f.level),
                        kind: footing_kind_in(&f.kind),
                        material: core::MaterialId(f.material),
                        width: f.width,
                        depth: f.depth,
                        top_offset: f.top_offset,
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            roofs: self
                .roofs
                .iter()
                .map(|r| {
                    Ok(core::Roof {
                        id: core::RoofId(r.id),
                        guid: guid(&format!("roof {}", r.id), &r.guid)?,
                        roof_type: core::SlabTypeId(r.roof_type),
                        level: core::LevelId(r.level),
                        outline: r.outline.iter().copied().map(pt).collect(),
                        slopes: r.slopes.clone(),
                        base_offset: r.base_offset,
                        overhang: r.overhang,
                        dormers: r
                            .dormers
                            .iter()
                            .map(|d| {
                                let what = format!("dormer of roof {}", r.id);
                                Ok(core::Dormer {
                                    guid: guid(&what, &d.guid)?,
                                    kind: core::DormerKind::from_code(&d.kind).ok_or_else(
                                        || FileError::Value {
                                            element: what.clone(),
                                            message: format!("unknown dormer kind {:?}", d.kind),
                                        },
                                    )?,
                                    side: d.side,
                                    along: d.along,
                                    up: d.up,
                                    width: d.width,
                                    height: d.height,
                                    pitch: d.pitch,
                                    window_width: d.window_width,
                                    window_height: d.window_height,
                                    wall_material: core::MaterialId(d.wall_material),
                                    frame_material: core::MaterialId(d.frame_material),
                                    glass_material: core::MaterialId(d.glass_material),
                                })
                            })
                            .collect::<Result<Vec<_>, FileError>>()?,
                        covering: match &r.covering {
                            None => core::RoofCovering::default(),
                            Some(c) => {
                                let what = format!("covering of roof {}", r.id);
                                let bad = |m: String| FileError::Value {
                                    element: what.clone(),
                                    message: m,
                                };
                                core::RoofCovering {
                                    tiles: match &c.tiles {
                                        None => None,
                                        Some(t) => {
                                            Some(core::TileKind::from_code(t).ok_or_else(|| {
                                                bad(format!("unknown tiles {t:?}"))
                                            })?)
                                        }
                                    },
                                    tile_material: c.tile_material.map(core::MaterialId),
                                    gutter: match &c.gutter {
                                        None => None,
                                        Some(g) => Some(core::Gutter {
                                            shape: core::GutterShape::from_code(&g.shape)
                                                .ok_or_else(|| {
                                                    bad(format!("unknown gutter {:?}", g.shape))
                                                })?,
                                            size: g.size,
                                            material: core::MaterialId(g.material),
                                            downpipe: g.downpipe,
                                            spacing: g.spacing,
                                        }),
                                    },
                                }
                            }
                        },
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            terrains: self
                .terrains
                .iter()
                .map(|t| {
                    Ok(core::Terrain {
                        id: core::TerrainId(t.id),
                        guid: guid(&format!("terrain {}", t.id), &t.guid)?,
                        level: core::LevelId(t.level),
                        points: t
                            .points
                            .iter()
                            .map(|q| core::SurveyPoint {
                                at: core::Point2::new(q[0], q[1]),
                                z: q[2],
                            })
                            .collect(),
                        material: core::MaterialId(t.material),
                        depth: t.depth,
                        contour: t.contour,
                        lines: t.lines.clone(),
                        outline: t
                            .outline
                            .as_ref()
                            .map(|o| o.iter().map(|q| core::Point2::new(q[0], q[1])).collect()),
                        show_heights: t.show_heights,
                        slope_arrows: t.slope_arrows,
                        show_earthworks: t.show_earthworks,
                        pads: t
                            .pads
                            .iter()
                            .map(|p| core::TerrainPad {
                                outline: p
                                    .outline
                                    .iter()
                                    .map(|q| core::Point2::new(q[0], q[1]))
                                    .collect(),
                                z: p.z,
                                slope: p.slope,
                                name: p.name.clone(),
                                kind: p
                                    .kind
                                    .as_deref()
                                    .map(core::PadKind::from_code)
                                    .unwrap_or_default(),
                                tilt: p.tilt.as_ref().map(|t| core::PadTilt {
                                    from: core::Point2::new(t.from[0], t.from[1]),
                                    dir: t.dir.to_radians(),
                                    grade: t.grade,
                                }),
                                walled: p.walled,
                            })
                            .collect(),
                        swell: t.swell.unwrap_or(core::USUAL_SWELL),
                        compaction: t.compaction.unwrap_or(core::USUAL_COMPACTION),
                        ground: t.ground.as_ref().map(|g| {
                            g.iter()
                                .map(|q| core::SurveyPoint {
                                    at: core::Point2::new(q[0], q[1]),
                                    z: q[2],
                                })
                                .collect()
                        }),
                        patches: t
                            .patches
                            .iter()
                            .map(|p| core::TerrainPatch {
                                material: core::MaterialId(p.material),
                                regions: p
                                    .regions
                                    .iter()
                                    .map(|r| {
                                        let pts = |v: &[[f64; 2]]| -> Vec<core::Point2> {
                                            v.iter()
                                                .map(|q| core::Point2::new(q[0], q[1]))
                                                .collect()
                                        };
                                        (pts(&r.outline), r.holes.iter().map(|h| pts(h)).collect())
                                    })
                                    .collect(),
                            })
                            .collect(),
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            curtain_types: self
                .curtain_types
                .iter()
                .cloned()
                .map(curtain_type_in)
                .collect::<Result<Vec<_>, FileError>>()?,
            curtain_walls: self
                .curtain_walls
                .iter()
                .map(|c| {
                    Ok(core::CurtainWall {
                        id: core::CurtainWallId(c.id),
                        guid: guid(&format!("curtain wall {}", c.id), &c.guid)?,
                        curtain_type: core::CurtainTypeId(c.curtain_type),
                        level: core::LevelId(c.level),
                        start: pt(c.start),
                        end: pt(c.end),
                        base_offset: c.base_offset,
                        top: top_in(c.top),
                        height: c.height,
                        doors: c
                            .doors
                            .iter()
                            .map(|d| {
                                Ok(core::CurtainDoor {
                                    guid: guid(&format!("curtain door {}", c.id), &d.guid)?,
                                    bay: d.bay,
                                    opening_type: core::OpeningTypeId(d.opening_type),
                                    opens_to: match d.opens_to {
                                        Side::Exterior => core::WallSide::Exterior,
                                        Side::Interior => core::WallSide::Interior,
                                    },
                                    hand: match d.hand {
                                        Hand::Left => core::Hand::Left,
                                        Hand::Right => core::Hand::Right,
                                    },
                                })
                            })
                            .collect::<Result<Vec<_>, FileError>>()?,
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            meshes: Vec::new(),
            object_types: Vec::new(),
            objects: Vec::new(),
            module_sources: Vec::new(),
            modules: Vec::new(),
            masses: Vec::new(),
            edges: Vec::new(),
            face_paints: Vec::new(),
            paint_zones: Vec::new(),
            face_zones: Vec::new(),
            appearances: Vec::new(),
            presentation_styles: Vec::new(),
            prices: self.prices.into_iter().map(PriceOf::into_core).collect(),
            budget: self.budget.map_or_else(core::BudgetSettings::default, |b| {
                core::BudgetSettings {
                    overheads: b.overheads,
                    profit: b.profit,
                    vat: b.vat,
                }
            }),
            plan_views: Vec::new(),
            level_styles: Vec::new(),
            view_templates: Vec::new(),
            ref_planes: Vec::new(),
            cameras: Vec::new(),
            title_blocks: Vec::new(),
            default_title_block: None,
            plot_area: None,
            plots: Vec::new(),
            roads: Vec::new(),
            roundabouts: Vec::new(),
            surfaces: Vec::new(),
            nodes: Vec::new(),
            ceilings: Vec::new(),
            boxes: Vec::new(),
            modular_site: core::ModularSite::default(),
            catalogue: None,
            board_layouts: Vec::new(),
            board_faces: Vec::new(),
            board_plans: Vec::new(),
            markings: Vec::new(),
            decals: Vec::new(),
            plantings: Vec::new(),
            pools: Vec::new(),
            elevators: Vec::new(),
            runs: Vec::new(),
            devices: Vec::new(),
            railings: self
                .railings
                .iter()
                .map(|r| {
                    Ok(core::Railing {
                        id: core::RailingId(r.id),
                        guid: guid(&format!("railing {}", r.id), &r.guid)?,
                        level: core::LevelId(r.level),
                        path: r.path.iter().copied().map(pt).collect(),
                        base_offset: r.base_offset,
                        height: r.height,
                        post_spacing: r.post_spacing,
                        material: core::MaterialId(r.material),
                        glass: r.glass.map(core::MaterialId),
                        railing_type: r.railing_type.map(core::ObjectTypeId),
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            true_north: project.true_north.to_radians(),
            sun: project
                .sun
                .map_or(core::Sun::default(), |[d, h]| core::Sun {
                    day: d.clamp(0.0, 400.0) as u16,
                    hour: h,
                }),
            room_usages: project.room_usages.clone(),
            georeference: project.georeference.as_ref().map(|g| core::Georeference {
                crs: g.crs.clone(),
                eastings: g.eastings,
                northings: g.northings,
                height: g.height,
            }),
            orthophoto: match &project.orthophoto {
                None => None,
                Some(o) => {
                    let png = crate::meshes::decode(&o.png)
                        .and_then(|b| core::decal_image(&o.source, b))
                        .ok_or_else(|| FileError::Value {
                            element: "orthophoto".into(),
                            message: "its picture is not a PNG in base64".into(),
                        })?;
                    Some(core::Orthophoto {
                        image: png,
                        origin: o.origin,
                        u: o.u,
                        v: o.v,
                        on_roads: o.on_roads,
                    })
                }
            },
            surroundings: (!project.surroundings.is_empty())
                .then(|| project.surroundings.iter().copied().map(pt).collect()),
            code: match &project.code {
                None => core::CodeSettings::default(),
                Some(c) => core::CodeSettings {
                    building_use: core::BuildingUse::from_code(&c.building_use).ok_or_else(
                        || FileError::Value {
                            element: "project".into(),
                            message: format!("unknown building use «{}»", c.building_use),
                        },
                    )?,
                    accessibility: core::Accessibility::from_code(&c.accessibility).ok_or_else(
                        || FileError::Value {
                            element: "project".into(),
                            message: format!("unknown accessibility «{}»", c.accessibility),
                        },
                    )?,
                    sprinklers: c.sprinklers,
                },
            },
            wall_roofs: self
                .wall_roofs
                .iter()
                .map(|x| (core::WallId(x.wall), core::RoofId(x.roof)))
                .collect(),
            stairs: self
                .stairs
                .iter()
                .map(|s| {
                    Ok(core::Stair {
                        id: core::StairId(s.id),
                        guid: guid(&format!("stair {}", s.id), &s.guid)?,
                        level: core::LevelId(s.level),
                        path: s.path.iter().copied().map(pt).collect(),
                        width: s.width,
                        going: s.going,
                        base_offset: s.base_offset,
                        top: top_in(s.top),
                        height: s.height,
                        waist: s.waist,
                        material: core::MaterialId(s.material),
                        usage: match s.usage {
                            StairUse::General => core::StairUse::General,
                            StairUse::Restricted => core::StairUse::Restricted,
                        },
                        railings: match s.railings {
                            Railings::None => core::Railings::None,
                            Railings::Left => core::Railings::Left,
                            Railings::Right => core::Railings::Right,
                            Railings::Both => core::Railings::Both,
                        },
                        railing_type: s.railing_type.map(core::ObjectTypeId),
                        design: StairDesign::into_core(s.design.as_ref()),
                    })
                })
                .collect::<Result<Vec<_>, FileError>>()?,
            draw_layers: crate::drafting::layers_in(self.draw_layers)?,
            drafts: crate::drafting::drafts_in(self.drafts)?,
            graphics: self
                .graphics
                .map(|g| g.into_core())
                .transpose()?
                .unwrap_or_default(),
            info: self.info.map(|i| i.into_core()).unwrap_or_default(),
            sheets: crate::drafting::sheets_in(self.sheets),
            viewports: crate::drafting::viewports_in(self.viewports)?,
            draft_views: crate::drafting::draft_views_in(self.draft_views)?,
            reinforcements: self
                .reinforcements
                .into_iter()
                .map(ReinforcementOf::into_core)
                .collect(),
            framings: self
                .framings
                .into_iter()
                .map(FramingOf::into_core)
                .collect::<Result<_, _>>()?,
            frame_edits: self
                .frame_edits
                .into_iter()
                .map(|e| {
                    let pieces = e
                        .pieces
                        .into_iter()
                        .map(|p| {
                            Ok(core::LoosePiece {
                                kind: core::LooseKind::from_code(&p.kind).ok_or_else(|| {
                                    FileError::Value {
                                        element: format!("framing of wall {}", e.wall),
                                        message: format!("piece «{}»", p.kind),
                                    }
                                })?,
                                from: (p.from[0], p.from[1]),
                                to: (p.to[0], p.to[1]),
                            })
                        })
                        .collect::<Result<Vec<_>, FileError>>()?;
                    let bracing = match &e.bracing {
                        None => None,
                        Some(code) => Some(core::Bracing::from_code(code).ok_or_else(|| {
                            FileError::Value {
                                element: format!("framing of wall {}", e.wall),
                                message: format!("bracing «{code}»"),
                            }
                        })?),
                    };
                    Ok((
                        core::WallId(e.wall),
                        core::FrameEdits {
                            added: e.added,
                            removed: e.removed,
                            cuts: e.cuts,
                            rows: e.rows,
                            splits: e.splits,
                            pieces,
                            own: e.own,
                            bracing,
                        },
                    ))
                })
                .collect::<Result<_, FileError>>()?,
            floor_systems: self
                .floor_systems
                .into_iter()
                .map(FloorSystemOf::into_core)
                .collect::<Result<_, _>>()?,
            slab_joists: self
                .slab_joists
                .into_iter()
                .map(|(id, a)| (core::SlabId(id), a))
                .collect(),
            detail_legends: self
                .detail_legends
                .into_iter()
                .map(DetailLegendOf::into_core)
                .collect(),
            footing_offsets: self
                .footing_offsets
                .into_iter()
                .map(|(id, [x, y])| (core::FootingId(id), core::Vec2::new(x, y)))
                .collect(),
            footing_piles: self
                .footing_piles
                .into_iter()
                .map(|p| {
                    (
                        core::FootingId(p.footing),
                        core::Piles {
                            count: p.count,
                            diameter: p.diameter,
                            length: p.length,
                            capacity: p.capacity,
                        },
                    )
                })
                .collect(),
            structural_site: match &self.structure {
                Some(st) => st.site()?,
                None => core::StructuralSite::default(),
            },
            structural_loads: match self.structure {
                Some(st) => st.loads()?,
                None => Vec::new(),
            },
            device_circuits: self
                .device_circuits
                .into_iter()
                .map(|[d, n]| (core::DeviceId(d), n.min(255) as u8))
                .collect(),
            electrical_site: match &self.electrical {
                Some(e) => e.site()?,
                None => core::ElectricalSite::default(),
            },
            water_site: match &self.water {
                Some(w) => w.site(),
                None => core::WaterSite::default(),
            },
            thermal_site: match &self.thermal {
                Some(t) => t.site()?,
                None => core::ThermalSite::default(),
            },
            plan_template: self.plan_template.map(core::ViewTemplateId),
            ventilation_site: match &self.ventilation {
                Some(v) => v.site()?,
                None => core::VentilationSite::default(),
            },
            renewables_site: match &self.renewables {
                Some(r) => r.site()?,
                None => core::RenewablesSite::default(),
            },
            level_underlays: crate::drafting::level_underlays_in(self.level_underlays)?,
            rooms: crate::rooms::rooms_in(self.rooms)?,
            tags: crate::rooms::tags_in(self.tags),
            tables: crate::drafting::tables_in(self.tables)?,
        };

        for l in self.levels {
            parts.levels.push(core::Level {
                id: core::LevelId(l.id),
                guid: guid(&format!("level {}", l.id), &l.guid)?,
                name: l.name,
                elevation: l.elevation,
            });
        }
        for m in self.materials {
            let cut_color = parse_hex(&m.cut_color).ok_or_else(|| FileError::Value {
                element: format!("material {}", m.id),
                message: format!("«{}» is not a colour like #E8C4B2", m.cut_color),
            })?;
            parts.materials.push(core::Material {
                id: core::MaterialId(m.id),
                name: m.name,
                category: m.category,
                cut_color,
                priority: m.priority,
                cut_pattern: match m.cut_pattern {
                    CutPattern::Solid => core::CutPattern::Solid,
                    CutPattern::Diagonal => core::CutPattern::Diagonal,
                    CutPattern::Cross => core::CutPattern::Cross,
                    CutPattern::Insulation => core::CutPattern::Insulation,
                    CutPattern::Dots => core::CutPattern::Dots,
                    CutPattern::Empty => core::CutPattern::Empty,
                },
                texture: m.texture.as_deref().and_then(core::HatchPattern::from_code),
            });
        }
        for t in self.wall_types {
            let element = format!("wall type {} «{}»", t.id, t.name);
            let sweeps = t
                .sweeps
                .into_iter()
                .map(|w| w.into_core(&element))
                .collect::<Result<Vec<_>, _>>()?;
            let function = match t.function {
                WallFunction::Exterior => core::WallFunction::Exterior,
                WallFunction::Interior => core::WallFunction::Interior,
            };
            let layers = layers_in(t.layers);
            parts.wall_types.push(core::WallType {
                sweeps,
                id: core::WallTypeId(t.id),
                guid: guid(&format!("wall type {}", t.id), &t.guid)?,
                name: t.name,
                function,
                wrap_ends: t.wrap_ends.map_or(core::Wrap::None, WrapOf::into_core),
                wrap_top: t.wrap_top.map_or(core::Wrap::None, WrapOf::into_core),
                wrap_layers: t.wrap_layers.map_or([1, 1], |[e, i]| [e.max(1), i.max(1)]),
                wrap_inserts: t.wrap_inserts.map_or_else(
                    || core::Wrap::inserts_by_default(function, &layers),
                    WrapOf::into_core,
                ),
                facade: t.facade.map(FacadeOf::into_core),
                section: t.section.map(WallSectionOf::into_core),
                layers,
            });
        }
        for w in self.walls {
            parts.walls.push(core::Wall {
                id: core::WallId(w.id),
                guid: guid(&format!("wall {}", w.id), &w.guid)?,
                wall_type: core::WallTypeId(w.wall_type),
                level: core::LevelId(w.level),
                start: pt(w.start),
                end: pt(w.end),
                bulge: w.bulge,
                reference: match w.reference {
                    ReferenceLine::Center => core::ReferenceLine::Center,
                    ReferenceLine::ExteriorFace => core::ReferenceLine::ExteriorFace,
                    ReferenceLine::InteriorFace => core::ReferenceLine::InteriorFace,
                },
                height: w.height,
                base_offset: w.base_offset,
                allow_join: w.allow_join,
                through: w.through,
                section: w.section.map(WallSectionOf::into_core),
                profile: w.profile.as_ref().map(|p| core::WallProfile {
                    outline: p
                        .outline
                        .iter()
                        .map(|q| core::Point2::new(q[0], q[1]))
                        .collect(),
                    holes: p
                        .holes
                        .iter()
                        .map(|h| h.iter().map(|q| core::Point2::new(q[0], q[1])).collect())
                        .collect(),
                }),
                top: match w.top {
                    None => core::WallTop::Unconnected,
                    Some(t) => core::WallTop::Level {
                        level: core::LevelId(t.level),
                        offset: t.offset,
                    },
                },
            });
        }
        for t in self.slab_types {
            parts.slab_types.push(core::SlabType {
                id: core::SlabTypeId(t.id),
                guid: guid(&format!("slab type {}", t.id), &t.guid)?,
                name: t.name,
                function: match t.function {
                    SlabFunction::Floor => core::SlabFunction::Floor,
                    SlabFunction::BaseSlab => core::SlabFunction::BaseSlab,
                    SlabFunction::Roof => core::SlabFunction::Roof,
                    SlabFunction::Ceiling => core::SlabFunction::Ceiling,
                },
                layers: layers_in(t.layers),
                edge: t.edge.map(|e| core::SlabEdge {
                    profile: e
                        .profile
                        .into_iter()
                        .map(|p| Point2::new(p[0], p[1]))
                        .collect(),
                    material: core::MaterialId(e.material),
                }),
            });
        }
        for s in self.slabs {
            parts.slabs.push(core::Slab {
                id: core::SlabId(s.id),
                guid: guid(&format!("slab {}", s.id), &s.guid)?,
                slab_type: core::SlabTypeId(s.slab_type),
                level: core::LevelId(s.level),
                outline: s.outline.into_iter().map(pt).collect(),
                top_offset: s.top_offset,
                holes: s
                    .holes
                    .into_iter()
                    .map(|h| h.into_iter().map(pt).collect())
                    .collect(),
                slope: s.slope.map(|a| core::SlabSlope {
                    from: pt(a.from),
                    to: pt(a.to),
                    slope: a.slope,
                }),
            });
        }
        for f in self.families {
            let element = format!("family {} «{}»", f.id, f.name);
            let mut text = f.source.join("\n");
            text.push('\n');
            let family =
                core::Family::new(core::FamilyId(f.id), text).map_err(|e| FileError::Value {
                    element: element.clone(),
                    message: e.to_string(),
                })?;
            if family.name() != f.name || family.version() != f.version {
                return Err(FileError::Value {
                    element,
                    message: format!(
                        "the recipe is «{}» version {}: «name» and «version» must match it",
                        family.name(),
                        family.version()
                    ),
                });
            }
            parts.families.push(family);
        }
        let mut type_family = std::collections::HashMap::new();
        for t in self.opening_types {
            let element = format!("door or window type {} «{}»", t.id, t.name);
            let family = parts.families.iter().find(|f| f.id.0 == t.family);
            let values = values_in(family, core::ParamScope::Type, t.values, &element)?;
            type_family.insert(t.id, family);
            parts.opening_types.push(core::OpeningType {
                id: core::OpeningTypeId(t.id),
                guid: guid(&element, &t.guid)?,
                name: t.name,
                mark: t.mark,
                description: t.description,
                family: core::FamilyId(t.family),
                values,
                // Worked out again from the family when the model is built.
                kind: core::OpeningKind::Door(core::DoorOperation::SingleSwing),
                width: 0.0,
                height: 0.0,
                frame_width: 0.0,
                frame_depth: 0.0,
                frame_material: core::MaterialId(0),
                panel_material: core::MaterialId(0),
                panels: Vec::new(),
                shape: Default::default(),
                frame_place: Default::default(),
            });
        }
        for o in self.openings {
            let element = format!("door or window {}", o.id);
            let family = type_family.get(&o.opening_type).copied().flatten();
            let values = values_in(family, core::ParamScope::Instance, o.values, &element)?;
            parts.openings.push(core::Opening {
                id: core::OpeningId(o.id),
                guid: guid(&format!("door or window {}", o.id), &o.guid)?,
                opening_type: core::OpeningTypeId(o.opening_type),
                wall: core::WallId(o.wall),
                along: o.along,
                sill: o.sill,
                opens_to: match o.opens_to {
                    Side::Exterior => core::WallSide::Exterior,
                    Side::Interior => core::WallSide::Interior,
                },
                hand: match o.hand {
                    Hand::Left => core::Hand::Left,
                    Hand::Right => core::Hand::Right,
                },
                setback: o.setback,
                values,
            });
        }

        for t in self.object_types {
            let element = format!("object type {} «{}»", t.id, t.name);
            let family = parts.families.iter().find(|f| f.id.0 == t.family);
            let values = values_in(family, core::ParamScope::Type, t.values, &element)?;
            parts.object_types.push(core::ObjectType {
                id: core::ObjectTypeId(t.id),
                guid: guid(&element, &t.guid)?,
                name: t.name,
                family: core::FamilyId(t.family),
                values,
                mesh: t.mesh.map(core::MeshId),
                symbol: t.symbol.map(|s| s.into_core(&element)).transpose()?,
                more_symbols: t
                    .more_symbols
                    .into_iter()
                    .map(|s| s.into_core(&element))
                    .collect::<Result<Vec<_>, _>>()?,
                own: t.own.map(|w| core::OwnType {
                    object: core::ObjectId(w.object),
                    base: core::ObjectTypeId(w.base),
                }),
                elevation: t
                    .elevation
                    .into_iter()
                    .map(|f| f.into_core(&element))
                    .collect::<Result<Vec<_>, FileError>>()?,
                plan_image: match t.plan_image {
                    None => None,
                    Some(i) => Some(core::PlanImage {
                        png: std::sync::Arc::new(crate::meshes::decode(&i.png).ok_or_else(
                            || FileError::Value {
                                element: element.clone(),
                                message: "plan picture is not base64".into(),
                            },
                        )?),
                        source: i.source,
                        aspect: i.aspect,
                    }),
                },
            });
        }
        for m in self.meshes {
            parts.meshes.push(crate::meshes::mesh_in(m)?);
        }
        for f in self.face_paints {
            let face = core::FaceRef::from_code(&f.face).ok_or_else(|| FileError::Value {
                element: format!("paint of element {}", f.element),
                message: format!("unknown face «{}»", f.face),
            })?;
            parts
                .face_paints
                .push((f.element, face, core::MaterialId(f.material)));
        }
        for st in self.presentation_styles {
            parts.presentation_styles.push(st.into_core()?);
        }
        for v in self.plan_views {
            parts.plan_views.push(v.into_core()?);
        }
        for l in self.level_styles {
            parts.level_styles.push(l.into_core()?);
        }
        for t in self.view_templates {
            parts.view_templates.push(t.into_core()?);
        }
        for r in self.ref_planes {
            parts.ref_planes.push(r.into_core());
        }
        for c in self.cameras {
            parts.cameras.push(c.into_core());
        }
        for t in self.title_blocks {
            parts.title_blocks.push(t.into_core()?);
        }
        parts.default_title_block = self.default_title_block.map(core::TitleBlockId);
        for a in self.appearances {
            let element = format!("appearance of material {}", a.material);
            let texture = match a.texture {
                Some(t) => {
                    Some(
                        core::TextureKind::from_code(&t).ok_or_else(|| FileError::Value {
                            element: element.clone(),
                            message: format!("unknown texture «{t}»"),
                        })?,
                    )
                }
                None => None,
            };
            let color = a
                .color
                .map(|c| crate::drafting::parse_hex(&element, &c))
                .transpose()?;
            let growth = match a.growth {
                Some(g) => {
                    let flowers = g
                        .flowers
                        .iter()
                        .map(|c| crate::drafting::parse_hex(&element, c))
                        .collect::<Result<Vec<_>, _>>()?;
                    Some(core::Growth::flowering(
                        g.height, g.density, &flowers, g.bloom,
                    ))
                }
                None => None,
            };
            parts.appearances.push((
                core::MaterialId(a.material),
                core::Appearance {
                    color,
                    texture,
                    scale: a.scale,
                    growth,
                },
            ));
        }
        for z in self.paint_zones {
            let side = core::FaceSide::from_code(&z.side).ok_or_else(|| FileError::Value {
                element: format!("painted zone of wall {}", z.wall),
                message: format!("unknown side «{}»", z.side),
            })?;
            parts.paint_zones.push(core::PaintZone {
                wall: core::WallId(z.wall),
                side,
                outline: z.outline.into_iter().map(pt).collect(),
                material: core::MaterialId(z.material),
            });
        }
        for z in self.face_zones {
            let face = core::FaceRef::from_code(&z.face).ok_or_else(|| FileError::Value {
                element: format!("zone of element {}", z.element),
                message: format!("unknown face «{}»", z.face),
            })?;
            parts.face_zones.push(core::FaceZone {
                element: z.element,
                face,
                outline: z.outline.into_iter().map(pt).collect(),
                material: z.material.map(core::MaterialId),
            });
        }
        for e in self.edges {
            let element = format!("edge {}", e.id);
            parts.edges.push(core::ConceptEdge {
                id: core::EdgeId(e.id),
                guid: guid(&element, &e.guid)?,
                level: core::LevelId(e.level),
                heights: if e.heights.is_empty() {
                    vec![0.0; e.points.len()]
                } else {
                    e.heights
                },
                points: e.points.into_iter().map(pt).collect(),
                elevation: e.elevation,
            });
        }
        for m in self.masses {
            let element = format!("mass {} «{}»", m.id, m.name);
            parts.masses.push(core::Mass {
                id: core::MassId(m.id),
                guid: guid(&element, &m.guid)?,
                name: m.name,
                level: core::LevelId(m.level),
                shape: m.shape.into_core(),
                finish: m.finish.map(|f| f.into_core(&element)).transpose()?,
                deform: m.deform.map(DeformOf::into_core),
                dress: m.dress.map(|d| d.into_core(&element)).transpose()?,
                base_offset: m.base_offset,
                height: m.height,
                floor_height: m.floor_height,
                material: core::MaterialId(m.material),
                building: m.building.map(|b| core::MassBuilding {
                    wall_type: core::WallTypeId(b.wall_type),
                    ground_type: core::SlabTypeId(b.ground_type),
                    floor_type: core::SlabTypeId(b.floor_type),
                    roof_type: core::SlabTypeId(b.roof_type),
                    elements: b.elements,
                    made_from: (
                        b.made_from.outline.into_iter().map(pt).collect(),
                        b.made_from.base_offset,
                        b.made_from.height,
                    ),
                }),
            });
        }
        parts.plot_area = self.plot_area;
        for x in self.plots {
            let element = format!("plot {} «{}»", x.id, x.name);
            parts.plots.push(core::Plot {
                id: core::PlotId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                outline: x.outline.into_iter().map(pt).collect(),
                setback: x.setback,
                reference: x.reference,
                zone: core::BlockZone::from_code(&x.zone),
                locked: x.locked,
            });
        }
        for x in self.pools {
            let element = format!("pool {} «{}»", x.id, x.name);
            parts.pools.push(core::Pool {
                id: core::PoolId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                outline: x.outline.into_iter().map(pt).collect(),
                top_offset: x.top_offset,
                shallow: x.shallow,
                deep: x.deep,
                slope: x.slope,
                freeboard: x.freeboard,
                wall: x.wall,
                coping: x.coping,
                lining: core::MaterialId(x.lining),
                shell: core::MaterialId(x.shell),
                coping_material: core::MaterialId(x.coping_material),
                water: core::MaterialId(x.water),
            });
        }
        for x in self.elevators {
            let element = format!("lift {} «{}»", x.id, x.name);
            parts.elevators.push(core::Elevator {
                id: core::ElevatorId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                top: core::LevelId(x.top),
                position: pt(x.position),
                rotation: x.rotation,
                shaft_w: x.shaft[0],
                shaft_d: x.shaft[1],
                wall: x.wall,
                pit: x.pit,
                overrun: x.overrun,
                car_w: x.car[0],
                car_d: x.car[1],
                car_h: x.car[2],
                door_w: x.door[0],
                door_h: x.door[1],
                load: x.load,
                car_at: x.car_at.map(core::LevelId),
                cut_slabs: x.cut_slabs,
                material: x.material.map(core::MaterialId),
            });
        }
        for r in self.runs {
            let element = format!("run {}", r.id);
            parts.runs.push(core::ServiceRun {
                id: core::RunId(r.id),
                guid: guid(&element, &r.guid)?,
                level: core::LevelId(r.level),
                system: core::ServiceSystem::from_code(&r.system).ok_or_else(|| {
                    FileError::Value {
                        element: element.clone(),
                        message: format!("«{}» is not a system", r.system),
                    }
                })?,
                path: r.path.into_iter().map(pt).collect(),
                elevation: r.elevation,
                width: r.width,
                height: r.height,
                slope: r.slope,
            });
        }
        for d in self.devices {
            let element = format!("device {} «{}»", d.id, d.name);
            parts.devices.push(core::ServiceDevice {
                id: core::DeviceId(d.id),
                guid: guid(&element, &d.guid)?,
                level: core::LevelId(d.level),
                kind: core::DeviceKind::from_code(&d.kind).ok_or_else(|| FileError::Value {
                    element: element.clone(),
                    message: format!("«{}» is not a kind of device", d.kind),
                })?,
                name: d.name,
                position: pt(d.position),
                rotation: d.rotation,
                elevation: d.elevation,
                width: d.width,
                depth: d.depth,
                height: d.height,
                fixture: d.fixture.map(core::ObjectTypeId),
            });
        }
        for x in self.plantings {
            let element = format!("planting {} «{}»", x.id, x.name);
            parts.plantings.push(core::Planting {
                id: core::PlantingId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                path: x.path.into_iter().map(pt).collect(),
                closed: x.closed,
                smooth: x.smooth,
                arrangement: match x.arrangement.as_str() {
                    "line" => core::Arrangement::Line,
                    "area" => core::Arrangement::Area,
                    other => {
                        return Err(FileError::Value {
                            element,
                            message: format!("«{other}» is not a way of planting"),
                        })
                    }
                },
                count: x.count,
                species: x.species.into_iter().map(core::ObjectTypeId).collect(),
                size_variation: x.size_variation,
                shape_variation: x.shape_variation,
                spread: x.spread,
                seed: x.seed,
                members: x.members.into_iter().map(core::ObjectId).collect(),
                base_offset: x.base_offset,
            });
        }
        for r in self.roads {
            let element = format!("road {} «{}»", r.id, r.name);
            parts.roads.push(core::Road {
                id: core::RoadId(r.id),
                guid: guid(&element, &r.guid)?,
                name: r.name,
                level: core::LevelId(r.level),
                axis: r.axis.into_iter().map(pt).collect(),
                section: {
                    let mut sec = if r.strips.is_empty() {
                        core::RoadSection::classic(r.carriageway, r.parking, r.kerb, r.sidewalk)
                    } else {
                        let mut strips = Vec::new();
                        for (band, width) in &r.strips {
                            strips.push(core::RoadStrip {
                                band: core::RoadBand::from_code(band).ok_or_else(|| {
                                    FileError::Value {
                                        element: element.clone(),
                                        message: format!("«{band}» is not a band of a road"),
                                    }
                                })?,
                                width: *width,
                            });
                        }
                        core::RoadSection::of(strips)
                    };
                    sec.kerb_height = r.kerb_height;
                    sec.depth = r.depth;
                    sec.single_level = r.single_level;
                    sec.parking = r
                        .parking_mode
                        .as_deref()
                        .and_then(core::ParkingMode::from_code)
                        .unwrap_or_default();
                    sec.buildouts = r
                        .buildouts
                        .iter()
                        .map(|&(left, from, to)| core::Buildout { left, from, to })
                        .collect();
                    sec.crossings = r
                        .crossings
                        .iter()
                        .map(|&(at, width)| core::Crossing { at, width })
                        .collect();
                    sec.planting = r.planting_material.map(core::MaterialId);
                    sec.bike = r.bike_material.map(core::MaterialId);
                    sec.markings = r.marking_material.map(core::MaterialId);
                    if let Some(c) = r.corner_radius {
                        sec.corner_radius = c;
                    }
                    sec
                },
                top_offset: r.top_offset,
                profile: r
                    .profile
                    .iter()
                    .map(|&(at, z, curve)| core::ProfilePoint { at, z, curve })
                    .collect(),
                changes: {
                    let mut out = Vec::new();
                    for (at, transition, strips) in &r.changes {
                        let mut list = Vec::new();
                        for (band, width) in strips {
                            list.push(core::RoadStrip {
                                band: core::RoadBand::from_code(band).ok_or_else(|| {
                                    FileError::Value {
                                        element: element.clone(),
                                        message: format!("«{band}» is not a band of a road"),
                                    }
                                })?,
                                width: *width,
                            });
                        }
                        out.push(core::SectionChange {
                            at: *at,
                            transition: *transition,
                            strips: list,
                        });
                    }
                    out
                },
                pavement: core::MaterialId(r.pavement),
                kerb_material: core::MaterialId(r.kerb_material),
                sidewalk_material: core::MaterialId(r.sidewalk_material),
                free: r.free,
                toward: r.toward,
                skins: r
                    .skins
                    .iter()
                    .map(|&(from, to, a, b, c, d)| core::RoadSkin {
                        from,
                        to,
                        pavement: a.map(core::MaterialId),
                        kerb: b.map(core::MaterialId),
                        sidewalk: c.map(core::MaterialId),
                        planting: d.map(core::MaterialId),
                    })
                    .collect(),
                hidden: core::Road::decode_hidden(&r.hidden).ok_or_else(|| FileError::Value {
                    element: format!("road {}", r.id),
                    message: format!("«{}» are not hidden pieces", r.hidden),
                })?,
            });
        }
        for x in self.decals {
            let element = format!("decal {} «{}»", x.id, x.name);
            let png = crate::meshes::decode(&x.png).ok_or_else(|| FileError::Value {
                element: element.clone(),
                message: "the decal's picture is not base64".into(),
            })?;
            parts.decals.push(core::Decal {
                id: core::DecalId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                centre: x.centre,
                normal: x.normal,
                rotation: x.rotation.to_radians(),
                width: x.width,
                image: core::DecalImage {
                    source: x.source,
                    png: std::sync::Arc::new(png),
                    aspect: x.aspect,
                },
                host: x.host,
            });
        }
        for x in self.markings {
            let element = format!("marking {}", x.id);
            parts.markings.push(core::Marking {
                id: core::MarkingId(x.id),
                guid: guid(&element, &x.guid)?,
                level: core::LevelId(x.level),
                kind: core::MarkingKind::from_code(&x.kind).ok_or_else(|| FileError::Value {
                    element: element.clone(),
                    message: format!("«{}» is not a road marking", x.kind),
                })?,
                path: x.path.into_iter().map(pt).collect(),
                width: x.width,
                dash: x.dash,
                gap: x.gap,
                depth: x.depth,
                material: core::MaterialId(x.material),
            });
        }
        for c in self.ceilings {
            let element = format!("false ceiling {}", c.id);
            parts.ceilings.push(core::Ceiling {
                id: core::CeilingId(c.id),
                guid: guid(&element, &c.guid)?,
                ceiling_type: core::SlabTypeId(c.ceiling_type),
                level: core::LevelId(c.level),
                outline: c.outline.into_iter().map(pt).collect(),
                holes: c
                    .holes
                    .into_iter()
                    .map(|h| h.into_iter().map(pt).collect())
                    .collect(),
                height: c.height,
            });
        }
        for b in self.boxes {
            let element = format!("box {} «{}»", b.id, b.mark);
            let mut sides = [core::SideState::Free; 4];
            for (i, code) in b.sides.iter().enumerate() {
                sides[i] = core::SideState::from_code(code).ok_or_else(|| FileError::Value {
                    element: element.clone(),
                    message: format!("unknown side «{code}»"),
                })?;
            }
            parts.boxes.push(core::ModularBox {
                id: core::BoxId(b.id),
                guid: guid(&element, &b.guid)?,
                mark: b.mark,
                kind: b.kind,
                level: core::LevelId(b.level),
                origin: pt(b.origin),
                angle: b.angle,
                length: b.length,
                width: b.width,
                bottom: b.bottom,
                height: b.height,
                sides,
                chassis: match b.chassis {
                    None => core::Chassis::default(),
                    Some(c) => {
                        let tube = |t: &str| {
                            core::BoxTube::parse(t).ok_or_else(|| FileError::Value {
                                element: element.clone(),
                                message: format!("tube «{t}»"),
                            })
                        };
                        let usual = core::Chassis::default();
                        let maybe = |t: &Option<String>, or: core::BoxTube| match t {
                            Some(t) => tube(t),
                            None => Ok(or),
                        };
                        core::Chassis {
                            edge: tube(&c.edge)?,
                            post: tube(&c.post)?,
                            joist: tube(&c.joist)?,
                            roof_edge: maybe(&c.roof_edge, usual.roof_edge)?,
                            roof_joist: tube(&c.roof_joist)?,
                            crown: maybe(&c.crown, usual.crown)?,
                            parapet_post: maybe(&c.parapet_post, usual.parapet_post)?,
                            spacing: c.spacing,
                            parapet_spacing: c.parapet_spacing.unwrap_or(usual.parapet_spacing),
                            middle_beam: c.middle_beam,
                            roof_at: c.roof_at,
                            lift: core::LiftPoints::from_code(&c.lift).ok_or_else(|| {
                                FileError::Value {
                                    element: element.clone(),
                                    message: format!("lifting «{}»", c.lift),
                                }
                            })?,
                        }
                    }
                },
                progress: core::BoxProgress {
                    stage: if b.stage.is_empty() {
                        core::BoxStage::Design
                    } else {
                        core::BoxStage::from_code(&b.stage).ok_or_else(|| FileError::Value {
                            element: element.clone(),
                            message: format!("unknown stage «{}»", b.stage),
                        })?
                    },
                    station: b.station,
                    date: b.stage_date,
                },
            });
        }
        for l in self.board_layouts {
            let joints = match l.joints.as_str() {
                "half" => core::BoardJoints::HalfBond,
                "zipper" => core::BoardJoints::Zipper,
                "lines" => core::BoardJoints::Lines(l.lines),
                other => {
                    return Err(FileError::Value {
                        element: "board layout".into(),
                        message: format!("unknown joints «{other}»"),
                    })
                }
            };
            parts.board_layouts.push((
                core::MaterialId(l.material),
                core::BoardLayout {
                    width: l.width,
                    length: l.length,
                    upright: l.upright,
                    joint: l
                        .joint
                        .unwrap_or(if l.joints == "lines" { 0.006 } else { 0.0 }),
                    joints,
                    accent: l.accent_material.map(|m| core::BoardAccent {
                        material: core::MaterialId(m),
                        up_to: l.accent_up_to.unwrap_or(2.5),
                        side: l.accent_side.unwrap_or(0.0),
                    }),
                },
            ));
        }
        for f in self.board_faces {
            let p = |a: Xy| Point2::new(a[0], a[1]);
            parts.board_faces.push(core::BoardFace {
                wall: core::WallId(f.wall),
                layer: f.layer,
                joints: f.joints.iter().map(|j| (p(j[0]), p(j[1]))).collect(),
                marks: f
                    .pieces
                    .iter()
                    .map(|m| core::PieceMark {
                        at: p(m.at),
                        material: m.material.map(core::MaterialId),
                        on_site: m.on_site,
                    })
                    .collect(),
                joint: f.joint,
            });
        }
        for f in self.board_plans {
            let p = |a: Xy| Point2::new(a[0], a[1]);
            let host = match (f.slab, f.ceiling) {
                (Some(s), None) => core::PlanHost::Slab(core::SlabId(s)),
                (None, Some(c)) => core::PlanHost::Ceiling(core::CeilingId(c)),
                _ => {
                    return Err(FileError::Value {
                        element: "composed layer in plan".into(),
                        message: "it needs one slab or one ceiling".into(),
                    })
                }
            };
            parts.board_plans.push(core::BoardPlan {
                host,
                layer: f.layer,
                joints: f.joints.iter().map(|j| (p(j[0]), p(j[1]))).collect(),
                marks: f
                    .pieces
                    .iter()
                    .map(|m| core::PieceMark {
                        at: p(m.at),
                        material: m.material.map(core::MaterialId),
                        on_site: m.on_site,
                    })
                    .collect(),
                joint: f.joint,
            });
        }
        if let Some(c) = self.catalogue {
            parts.catalogue = Some(core::CatalogueEntry {
                status: core::CatalogueStatus::from_code(&c.status).ok_or_else(|| {
                    FileError::Value {
                        element: "catalogue".into(),
                        message: format!("unknown status «{}»", c.status),
                    }
                })?,
                code: c.code,
                name: c.name,
                revision: c.revision,
                approved_on: c.approved_on,
                notes: c.notes,
                options: c
                    .options
                    .into_iter()
                    .map(|o| core::CatalogueOption {
                        name: o.name,
                        slot: o.slot,
                        choices: o.choices,
                    })
                    .collect(),
            });
        }
        if let Some(m) = self.modular_site {
            let usual = core::ModularSite::default();
            parts.modular_site = core::ModularSite {
                max_length: m.max_length,
                max_width: m.max_width,
                road_width: m.road_width,
                road_height: m.road_height,
                deck_height: m.deck_height,
                crane: m.crane.map(pt),
                crane_chart: m
                    .crane_chart
                    .map_or(usual.crane_chart, |c| core::CraneChart {
                        name: c.name,
                        rows: c.rows.iter().map(|r| (r[0], r[1])).collect(),
                    }),
                rigging: m.rigging.unwrap_or(usual.rigging),
            };
        }
        for n in self.nodes {
            let settings = core::NodeSettings::decode(&n.node, core::LevelId(n.level), |r| {
                r.parse().ok().map(core::RoadId)
            })
            .ok_or_else(|| FileError::Value {
                element: "node".into(),
                message: format!("«{}» is not a node", n.node),
            })?;
            parts.nodes.push(settings);
        }
        for x in self.surfaces {
            let element = format!("surface {} «{}»", x.id, x.name);
            let mut surface = core::UrbanSurface {
                id: core::SurfaceId(x.id),
                guid: guid(&element, &x.guid)?,
                name: x.name,
                level: core::LevelId(x.level),
                kind: core::SurfaceKind::Square,
                outline: x.outline.into_iter().map(pt).collect(),
                material: core::MaterialId(x.material),
                edge: core::SurfaceEdge::None,
                edge_width: 0.0,
                edge_material: core::MaterialId(x.edge_material),
                raise: 0.0,
                joints: 0.0,
                joint_angle: 0.0,
                bays: None,
                holes: Vec::new(),
                pattern: core::JointPattern::Grid,
            };
            surface
                .decode_into(&x.settings)
                .ok_or_else(|| FileError::Value {
                    element: element.clone(),
                    message: format!("«{}» are not a surface's settings", x.settings),
                })?;
            parts.surfaces.push(surface);
        }
        for c in self.roundabouts {
            let element = format!("roundabout {} «{}»", c.id, c.name);
            parts.roundabouts.push(core::Roundabout {
                id: core::RoundaboutId(c.id),
                guid: guid(&element, &c.guid)?,
                name: c.name,
                level: core::LevelId(c.level),
                centre: pt(c.centre),
                radius: c.radius,
                island: c.island,
                apron: c.apron,
                top_offset: c.top_offset,
                plaza: c.plaza,
                island_finish: core::IslandFinish::from_code(&c.island_finish).ok_or_else(
                    || FileError::Value {
                        element: element.clone(),
                        message: format!("«{}» is not an island's finish", c.island_finish),
                    },
                )?,
                pavement: core::MaterialId(c.pavement),
                kerb_material: core::MaterialId(c.kerb_material),
                island_material: core::MaterialId(c.island_material),
            });
        }
        for s in self.module_sources {
            let element = format!("module {} «{}»", s.id, s.name);
            let text: std::sync::Arc<str> = crate::pretty(&s.content).into();
            let model = crate::from_str(&text).map_err(|e| FileError::Value {
                element: element.clone(),
                message: format!("the module file inside does not open: {e}"),
            })?;
            parts.module_sources.push(core::ModuleSource {
                id: core::ModuleSourceId(s.id),
                name: s.name,
                path: s.path,
                text,
                stamp: s.stamp,
                model: std::sync::Arc::new(model),
            });
        }
        for m in self.modules {
            let element = format!("module copy {}", m.id);
            parts.modules.push(core::ModulePlacement {
                id: core::ModuleId(m.id),
                guid: guid(&element, &m.guid)?,
                source: core::ModuleSourceId(m.source),
                level: core::LevelId(m.level),
                position: pt(m.position),
                rotation: m.rotation,
                mirror: m.mirror,
                choices: m.choices.into_iter().map(|[a, b]| (a, b)).collect(),
            });
        }
        for o in self.objects {
            let element = format!("object {}", o.id);
            let family = parts
                .object_types
                .iter()
                .find(|t| t.id.0 == o.object_type)
                .and_then(|t| parts.families.iter().find(|f| f.id == t.family));
            let values = values_in(family, core::ParamScope::Instance, o.values, &element)?;
            parts.objects.push(core::Object {
                id: core::ObjectId(o.id),
                guid: guid(&element, &o.guid)?,
                level: core::LevelId(o.level),
                object_type: core::ObjectTypeId(o.object_type),
                position: pt(o.position),
                rotation: o.rotation,
                base_offset: o.base_offset,
                values,
            });
        }

        for d in self.dimensions {
            parts.dimensions.push(core::Dimension {
                id: core::DimensionId(d.id),
                level: core::LevelId(d.level),
                points: d.points.into_iter().map(pt).collect(),
                direction: pt(d.direction),
                position: pt(d.position),
                anchors: d
                    .anchors
                    .into_iter()
                    .map(|a| a.map(Anchor::into_core))
                    .collect(),
                section: d.section.map(core::SectionId),
            });
        }
        for m in self.elevation_marks {
            parts.elevation_marks.push(core::ElevationMark {
                id: core::ElevationMarkId(m.id),
                level: core::LevelId(m.level),
                point: pt(m.point),
            });
        }
        for t in self.member_types {
            parts.member_types.push(core::MemberType {
                id: core::MemberTypeId(t.id),
                guid: guid(&format!("member type {}", t.id), &t.guid)?,
                name: t.name,
                usage: match t.usage {
                    MemberUsage::Column => core::MemberUsage::Column,
                    MemberUsage::Beam => core::MemberUsage::Beam,
                },
                material: core::MaterialId(t.material),
                profile: profile_in(t.profile),
            });
        }
        for c in self.columns {
            parts.columns.push(core::Column {
                id: core::ColumnId(c.id),
                guid: guid(&format!("column {}", c.id), &c.guid)?,
                member_type: core::MemberTypeId(c.member_type),
                level: core::LevelId(c.level),
                position: pt(c.position),
                rotation: c.rotation,
                base_offset: c.base_offset,
                top: top_in(c.top),
                height: c.height,
            });
        }
        for b in self.beams {
            parts.beams.push(core::Beam {
                id: core::BeamId(b.id),
                guid: guid(&format!("beam {}", b.id), &b.guid)?,
                member_type: core::MemberTypeId(b.member_type),
                level: core::LevelId(b.level),
                start: pt(b.start),
                end: pt(b.end),
                top_offset: b.top_offset,
            });
        }
        core::Model::from_parts(parts).map_err(FileError::Model)
    }
}

/// Parameter values as written in the file: materials by their id.
fn values_out(values: &core::Values) -> ParamValues {
    values
        .iter()
        .map(|(k, v)| {
            let json = match v {
                core::Value::Number(n) => serde_json::Value::from(*n),
                core::Value::Bool(b) => serde_json::Value::from(*b),
                core::Value::Text(t) => serde_json::Value::from(t.clone()),
                core::Value::Material(m) => serde_json::Value::from(*m),
            };
            (k.clone(), json)
        })
        .collect()
}

/// Parameter values read from the file, typed by the family's parameters.
/// Values for parameters the family does not have are kept as they come,
/// for the model to report.
fn values_in(
    family: Option<&core::Family>,
    scope: core::ParamScope,
    json: ParamValues,
    element: &str,
) -> Result<core::Values, FileError> {
    let mut out = core::Values::new();
    for (name, v) in json {
        let kind = family
            .and_then(|f| f.def().param(&name))
            .filter(|p| p.scope == scope)
            .map(|p| p.kind.clone());
        let bad = |what: &str| FileError::Value {
            element: element.to_string(),
            message: format!("«{name}» must be {what}"),
        };
        let value = match (&kind, &v) {
            (Some(core::ParamKind::Material), serde_json::Value::Number(n)) => {
                core::Value::Material(n.as_u64().ok_or_else(|| bad("a material id"))?)
            }
            (Some(core::ParamKind::Material), _) => return Err(bad("a material id")),
            (_, serde_json::Value::Number(n)) => {
                core::Value::Number(n.as_f64().ok_or_else(|| bad("a number"))?)
            }
            (_, serde_json::Value::Bool(b)) => core::Value::Bool(*b),
            (_, serde_json::Value::String(t)) => core::Value::Text(t.clone()),
            _ => return Err(bad("a number, true/false or a text")),
        };
        out.insert(name, value);
    }
    Ok(out)
}

fn layers_in(layers: Vec<Layer>) -> Vec<core::Layer> {
    layers
        .into_iter()
        .map(|l| core::Layer {
            material: core::MaterialId(l.material),
            thickness: l.thickness,
            function: match l.function {
                LayerFunction::Structure => core::LayerFunction::Structure,
                LayerFunction::Substrate => core::LayerFunction::Substrate,
                LayerFunction::Insulation => core::LayerFunction::Insulation,
                LayerFunction::AirGap => core::LayerFunction::AirGap,
                LayerFunction::Membrane => core::LayerFunction::Membrane,
                LayerFunction::Finish => core::LayerFunction::Finish,
            },
        })
        .collect()
}

/// Parses `#RRGGBB` (case-insensitive).
fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours() {
        assert_eq!(hex([232, 196, 178]), "#E8C4B2");
        assert_eq!(parse_hex("#e8c4b2"), Some([232, 196, 178]));
        assert_eq!(parse_hex("E8C4B2"), None);
        assert_eq!(parse_hex("#E8C4B"), None);
        assert_eq!(parse_hex("#GGC4B2"), None);
        assert_eq!(parse_hex("#ÁÁÁ"), None);
    }
}

/// The piles under a pad footing (version 84).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PilesOf {
    pub footing: u64,
    pub count: u32,
    pub diameter: f64,
    pub length: f64,
    /// kN in service per pile; 0: the structural top.
    #[serde(default)]
    pub capacity: f64,
}

/// A one-way or waffle floor of a slab type (version 84).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FloorSystemOf {
    #[serde(rename = "type")]
    pub type_id: u64,
    /// `one_way` or `waffle`.
    pub kind: String,
    /// `precast` or `in_situ`.
    pub joist: String,
    /// `concrete`, `ceramic`, `polystyrene` or `recoverable`.
    pub infill: String,
    pub spacing: f64,
    pub rib: f64,
    pub depth: f64,
    pub topping: f64,
}

impl FloorSystemOf {
    fn out(id: core::SlabTypeId, f: &core::FloorSystem) -> Self {
        FloorSystemOf {
            type_id: id.0,
            kind: f.kind.code().into(),
            joist: f.joist.code().into(),
            infill: f.infill.code().into(),
            spacing: f.spacing,
            rib: f.rib,
            depth: f.depth,
            topping: f.topping,
        }
    }

    fn into_core(self) -> Result<(core::SlabTypeId, core::FloorSystem), FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: format!("floor system of type {}", self.type_id),
            message: format!("{what} «{v}»"),
        };
        Ok((
            core::SlabTypeId(self.type_id),
            core::FloorSystem {
                kind: core::FloorKind::from_code(&self.kind)
                    .ok_or_else(|| bad("kind", &self.kind))?,
                joist: core::Joist::from_code(&self.joist)
                    .ok_or_else(|| bad("joist", &self.joist))?,
                infill: core::Infill::from_code(&self.infill)
                    .ok_or_else(|| bad("infill", &self.infill))?,
                spacing: self.spacing,
                rib: self.rib,
                depth: self.depth,
                topping: self.topping,
            },
        ))
    }
}

/// The framing of a wall type or slab type (version 80).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FrameEditsOf {
    pub wall: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splits: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<LoosePieceOf>,
    /// Drawn by hand: only its pieces (version 138).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own: bool,
    /// Its own bracing (version 138): a `Bracing` code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bracing: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct LoosePieceOf {
    pub kind: String,
    pub from: [f64; 2],
    pub to: [f64; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FramingOf {
    /// The wall type or slab type framed.
    #[serde(rename = "type")]
    pub type_id: u64,
    /// `steel` or `timber`.
    pub material: String,
    pub stud: SectionOf,
    pub track: SectionOf,
    pub spacing: f64,
    #[serde(default)]
    pub noggins: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheathing: Option<SheathingOf>,
    /// How the studs are laid out (version 127); missing, as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<LayoutOf>,
}

/// How the studs of a frame are laid out (version 127): `family` `cu` or
/// `cc`, `studs` `single` or `btb`, `ends` and `tees` `none`, `single`,
/// `double`, `box` or `triple`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayoutOf {
    pub family: String,
    pub studs: String,
    pub ends: String,
    pub tees: String,
    #[serde(default)]
    pub flipped: bool,
    #[serde(default)]
    pub on_grid: bool,
    #[serde(default = "one_u8")]
    pub rows: u8,
    #[serde(default = "noggin_code")]
    pub blocking: String,
    #[serde(default = "none_code")]
    pub bracing: String,
    #[serde(default = "box_code")]
    pub header: String,
    #[serde(default = "one_u8")]
    pub jacks: u8,
    #[serde(default = "one_u8")]
    pub kings: u8,
    #[serde(default)]
    pub gap: f64,
    #[serde(default = "tie_code")]
    pub truss: String,
    #[serde(default = "plain_code")]
    pub joists: String,
    #[serde(default)]
    pub knees: bool,
}

fn tie_code() -> String {
    "tie".into()
}
fn plain_code() -> String {
    "plain".into()
}
fn one_u8() -> u8 {
    1
}
fn noggin_code() -> String {
    "noggin".into()
}
fn none_code() -> String {
    "none".into()
}
fn box_code() -> String {
    "box".into()
}

impl LayoutOf {
    fn out(l: &core::FrameLayout) -> Option<Self> {
        (*l != core::FrameLayout::default()).then(|| LayoutOf {
            family: l.family.code().into(),
            studs: l.studs.code().into(),
            ends: l.ends.code().into(),
            tees: l.tees.code().into(),
            flipped: l.flipped,
            on_grid: l.on_grid,
            rows: l.rows,
            blocking: l.blocking.code().into(),
            bracing: l.bracing.code().into(),
            header: l.header.code().into(),
            jacks: l.jacks,
            kings: l.kings,
            gap: l.gap,
            truss: l.truss.code().into(),
            joists: l.joists.code().into(),
            knees: l.knees,
        })
    }

    fn into_core(self, type_id: u64) -> Result<core::FrameLayout, FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: format!("framing of type {type_id}"),
            message: format!("{what} «{v}»"),
        };
        Ok(core::FrameLayout {
            family: core::TrackFamily::from_code(&self.family)
                .ok_or_else(|| bad("family", &self.family))?,
            studs: core::StudMode::from_code(&self.studs)
                .ok_or_else(|| bad("studs", &self.studs))?,
            ends: core::PostKind::from_code(&self.ends).ok_or_else(|| bad("ends", &self.ends))?,
            tees: core::PostKind::from_code(&self.tees).ok_or_else(|| bad("tees", &self.tees))?,
            flipped: self.flipped,
            on_grid: self.on_grid,
            rows: self.rows,
            blocking: core::BlockKind::from_code(&self.blocking)
                .ok_or_else(|| bad("blocking", &self.blocking))?,
            bracing: core::Bracing::from_code(&self.bracing)
                .ok_or_else(|| bad("bracing", &self.bracing))?,
            header: core::HeaderKind::from_code(&self.header)
                .ok_or_else(|| bad("header", &self.header))?,
            jacks: self.jacks,
            kings: self.kings,
            gap: self.gap,
            truss: core::TrussKind::from_code(&self.truss)
                .ok_or_else(|| bad("truss", &self.truss))?,
            joists: core::JoistKind::from_code(&self.joists)
                .ok_or_else(|| bad("joists", &self.joists))?,
            knees: self.knees,
        })
    }
}

/// A section of a frame, m (`lip` and `thickness` 0 for timber).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SectionOf {
    pub name: String,
    pub depth: f64,
    pub width: f64,
    #[serde(default)]
    pub lip: f64,
    #[serde(default)]
    pub thickness: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SheathingOf {
    pub name: String,
    pub thickness: f64,
    pub board: [f64; 2],
}

impl SectionOf {
    fn out(s: &core::FrameSection) -> Self {
        SectionOf {
            name: s.name.clone(),
            depth: s.depth,
            width: s.width,
            lip: s.lip,
            thickness: s.thickness,
        }
    }

    fn into_core(self) -> core::FrameSection {
        core::FrameSection {
            name: self.name,
            depth: self.depth,
            width: self.width,
            lip: self.lip,
            thickness: self.thickness,
        }
    }
}

impl FramingOf {
    fn out(id: u64, f: &core::Framing) -> Self {
        FramingOf {
            type_id: id,
            material: f.material.code().into(),
            stud: SectionOf::out(&f.stud),
            track: SectionOf::out(&f.track),
            spacing: f.spacing,
            noggins: f.noggins,
            sheathing: f.sheathing.as_ref().map(|s| SheathingOf {
                name: s.name.clone(),
                thickness: s.thickness,
                board: [s.board.0, s.board.1],
            }),
            layout: LayoutOf::out(&f.layout),
        }
    }

    fn into_core(self) -> Result<(u64, core::Framing), FileError> {
        let material =
            core::FrameMaterial::from_code(&self.material).ok_or_else(|| FileError::Value {
                element: format!("framing of type {}", self.type_id),
                message: format!("material «{}»", self.material),
            })?;
        let layout = match self.layout {
            Some(l) => l.into_core(self.type_id)?,
            None => core::FrameLayout::default(),
        };
        Ok((
            self.type_id,
            core::Framing {
                layout,
                material,
                stud: self.stud.into_core(),
                track: self.track.into_core(),
                spacing: self.spacing,
                noggins: self.noggins,
                sheathing: self.sheathing.map(|s| core::Sheathing {
                    name: s.name,
                    thickness: s.thickness,
                    board: (s.board[0], s.board[1]),
                }),
            },
        ))
    }
}

/// The reinforcement of an element (version 50): `kind` `column`, `beam`,
/// `footing` or `slab`; bars as `[count, diameter]`, spaced bars as
/// `[diameter, spacing]` (metres).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReinforcementOf {
    pub element: u64,
    pub kind: String,
    pub cover: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bars: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ties: Option<[f64; 2]>,
    /// Ties closer at the ends: `[spacing, length]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dense: Option<[f64; 2]>,
    /// A beam's bottom and top bars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_bars: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_bars: Option<[f64; 2]>,
    /// A footing's or slab's meshes: `[[d, s], [d, s]]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_mesh: Option<[[f64; 2]; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_mesh: Option<[[f64; 2]; 2]>,
}

impl ReinforcementOf {
    fn out(element: u64, r: &core::Reinforcement) -> Self {
        let counted = |c: &core::Counted| [c.count as f64, c.diameter];
        let spaced = |s: &core::Spaced| [s.diameter, s.spacing];
        let mesh = |m: &[core::Spaced; 2]| [spaced(&m[0]), spaced(&m[1])];
        let mut out = ReinforcementOf {
            element,
            kind: String::new(),
            cover: r.cover(),
            bars: None,
            ties: None,
            dense: None,
            bottom_bars: None,
            top_bars: None,
            bottom_mesh: None,
            top_mesh: None,
        };
        match r {
            core::Reinforcement::Column {
                bars, ties, dense, ..
            } => {
                out.kind = "column".into();
                out.bars = Some(counted(bars));
                out.ties = Some(spaced(ties));
                out.dense = dense.map(|(s, l)| [s, l]);
            }
            core::Reinforcement::Beam {
                bottom,
                top,
                stirrups,
                ..
            } => {
                out.kind = "beam".into();
                out.bottom_bars = Some(counted(bottom));
                out.top_bars = Some(counted(top));
                out.ties = Some(spaced(stirrups));
            }
            core::Reinforcement::Footing { bottom, top, .. }
            | core::Reinforcement::Slab { bottom, top, .. } => {
                out.kind = if matches!(r, core::Reinforcement::Footing { .. }) {
                    "footing".into()
                } else {
                    "slab".into()
                };
                out.bottom_mesh = Some(mesh(bottom));
                out.top_mesh = top.as_ref().map(mesh);
            }
        }
        out
    }

    fn into_core(self) -> (u64, core::Reinforcement) {
        let counted = |c: Option<[f64; 2]>| {
            let c = c.unwrap_or([1.0, 0.012]);
            core::Counted::new(c[0].max(0.0).round() as u32, c[1])
        };
        let spaced = |s: [f64; 2]| core::Spaced::new(s[0], s[1]);
        let mesh = |m: [[f64; 2]; 2]| [spaced(m[0]), spaced(m[1])];
        let ties = spaced(self.ties.unwrap_or([0.008, 0.15]));
        let bottom = mesh(self.bottom_mesh.unwrap_or([[0.012, 0.2]; 2]));
        let top = self.top_mesh.map(mesh);
        let r = match self.kind.as_str() {
            "column" => core::Reinforcement::Column {
                cover: self.cover,
                bars: counted(self.bars),
                ties,
                dense: self.dense.map(|d| (d[0], d[1])),
            },
            "beam" => core::Reinforcement::Beam {
                cover: self.cover,
                bottom: counted(self.bottom_bars),
                top: counted(self.top_bars),
                stirrups: ties,
            },
            "footing" => core::Reinforcement::Footing {
                cover: self.cover,
                bottom,
                top,
            },
            _ => core::Reinforcement::Slab {
                cover: self.cover,
                bottom,
                top,
            },
        };
        (self.element, r)
    }
}

/// The structural actions of the project (version 81; the ground and
/// the materials, version 82).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StructureOf {
    pub snow_zone: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude: Option<f64>,
    pub wind_zone: String,
    pub roughness: u8,
    #[serde(default)]
    pub seismic_ab: f64,
    #[serde(default = "one")]
    pub seismic_k: f64,
    #[serde(default = "soil")]
    pub soil: f64,
    #[serde(default = "normal")]
    pub importance: String,
    #[serde(default = "bearing")]
    pub bearing: f64,
    /// Version 82: the ground for basement walls and the materials.
    #[serde(default = "friction")]
    pub soil_friction: f64,
    #[serde(default = "soil_weight")]
    pub soil_weight: f64,
    #[serde(default = "fck")]
    pub concrete_fck: f64,
    #[serde(default = "fyk")]
    pub rebar_fyk: f64,
    #[serde(default = "steel_fy")]
    pub steel_fy: f64,
    #[serde(default = "timber")]
    pub timber: String,
    #[serde(default = "masonry_fk")]
    pub masonry_fk: f64,
    /// Version 83: rigid ends of the steel beams.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub steel_rigid: bool,
    /// Version 84: a single-family house (R 30).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single_house: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loads: Vec<LoadOf>,
}

fn friction() -> f64 {
    30.0
}
fn soil_weight() -> f64 {
    18.0
}
fn fck() -> f64 {
    25.0
}
fn fyk() -> f64 {
    500.0
}
fn steel_fy() -> f64 {
    275.0
}
fn timber() -> String {
    "C24".into()
}
fn masonry_fk() -> f64 {
    4.0
}

fn one() -> f64 {
    1.0
}
fn soil() -> f64 {
    1.3
}
fn normal() -> String {
    "normal".into()
}
fn bearing() -> f64 {
    200.0
}

/// A load placed by hand: `point` (one point), `line` (two) or `area`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LoadOf {
    pub id: u64,
    pub name: String,
    pub level: u64,
    #[serde(default)]
    pub height: f64,
    pub shape: String,
    pub points: Vec<[f64; 2]>,
    pub case: String,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<[f64; 2]>,
}

impl StructureOf {
    /// `None` when there is nothing but the defaults.
    fn out(site: &core::StructuralSite, loads: &[core::StructuralLoad]) -> Option<Self> {
        if *site == core::StructuralSite::default() && loads.is_empty() {
            return None;
        }
        Some(StructureOf {
            snow_zone: site.snow_zone,
            altitude: site.altitude,
            wind_zone: site.wind_zone.code().into(),
            roughness: site.roughness,
            seismic_ab: site.seismic_ab,
            seismic_k: site.seismic_k,
            soil: site.soil,
            importance: site.importance.code().into(),
            bearing: site.bearing,
            soil_friction: site.soil_friction,
            soil_weight: site.soil_weight,
            concrete_fck: site.materials.concrete_fck,
            rebar_fyk: site.materials.rebar_fyk,
            steel_fy: site.materials.steel_fy,
            timber: site.materials.timber.code().into(),
            masonry_fk: site.materials.masonry_fk,
            steel_rigid: site.materials.steel_rigid,
            single_house: site.single_house,
            loads: loads
                .iter()
                .map(|l| {
                    let (shape, pts) = match &l.shape {
                        core::LoadShape::Point { at } => ("point", vec![*at]),
                        core::LoadShape::Line { start, end } => ("line", vec![*start, *end]),
                        core::LoadShape::Area { outline } => ("area", outline.clone()),
                    };
                    LoadOf {
                        id: l.id,
                        name: l.name.clone(),
                        level: l.level.0,
                        height: l.height,
                        shape: shape.into(),
                        points: pts.iter().map(|p| [p.x, p.y]).collect(),
                        case: l.case.code().into(),
                        value: l.value,
                        direction: l.direction.map(|d| [d.x, d.y]),
                    }
                })
                .collect(),
        })
    }

    fn site(&self) -> Result<core::StructuralSite, FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: "structure".into(),
            message: format!("{what} «{v}»"),
        };
        Ok(core::StructuralSite {
            snow_zone: self.snow_zone,
            altitude: self.altitude,
            wind_zone: core::WindZone::from_code(&self.wind_zone)
                .ok_or_else(|| bad("wind zone", &self.wind_zone))?,
            roughness: self.roughness,
            seismic_ab: self.seismic_ab,
            seismic_k: self.seismic_k,
            soil: self.soil,
            importance: core::Importance::from_code(&self.importance)
                .ok_or_else(|| bad("importance", &self.importance))?,
            bearing: self.bearing,
            soil_friction: self.soil_friction,
            soil_weight: self.soil_weight,
            materials: core::StructuralMaterials {
                concrete_fck: self.concrete_fck,
                rebar_fyk: self.rebar_fyk,
                steel_fy: self.steel_fy,
                timber: core::TimberClass::from_code(&self.timber)
                    .ok_or_else(|| bad("timber class", &self.timber))?,
                masonry_fk: self.masonry_fk,
                steel_rigid: self.steel_rigid,
            },
            single_house: self.single_house,
        })
    }

    fn loads(self) -> Result<Vec<core::StructuralLoad>, FileError> {
        self.loads
            .into_iter()
            .map(|l| {
                let bad = |message: String| FileError::Value {
                    element: format!("structural load {}", l.id),
                    message,
                };
                let pts: Vec<Point2> = l.points.iter().map(|p| Point2::new(p[0], p[1])).collect();
                let shape = match (l.shape.as_str(), pts.len()) {
                    ("point", 1) => core::LoadShape::Point { at: pts[0] },
                    ("line", 2) => core::LoadShape::Line {
                        start: pts[0],
                        end: pts[1],
                    },
                    ("area", n) if n >= 3 => core::LoadShape::Area { outline: pts },
                    (s, n) => return Err(bad(format!("shape «{s}» with {n} points"))),
                };
                Ok(core::StructuralLoad {
                    id: l.id,
                    name: l.name,
                    level: core::LevelId(l.level),
                    height: l.height,
                    shape,
                    case: core::LoadCase::from_code(&l.case)
                        .ok_or_else(|| bad(format!("case «{}»", l.case)))?,
                    value: l.value,
                    direction: l.direction.map(|d| core::Vec2::new(d[0], d[1])),
                })
            })
            .collect()
    }
}

/// The data of the thermal calculations besides the drawing (version 89).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalOf {
    /// «alpha», «a» … «e».
    pub winter: String,
    pub summer: u8,
    pub winter_air: f64,
    pub summer_air: f64,
    pub heated: f64,
    pub cooled: f64,
    pub window_u: f64,
    pub door_u: f64,
    pub glass_g: f64,
    /// `[material id, W/mK]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conductivity: Vec<(u64, f64)>,
    /// `[«junction/insulation», W/mK]` (version 96).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub psi: Vec<(String, f64)>,
    #[serde(default = "default_ground_conductivity")]
    pub ground_conductivity: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<EdgeInsulationOf>,
    #[serde(default = "default_shaded_g")]
    pub shaded_g: f64,
    #[serde(default = "default_frame_fraction")]
    pub frame_fraction: f64,
    #[serde(default = "default_air_class")]
    pub air_class: u8,
    /// `[window type id, class]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub air_classes: Vec<(u64, u8)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n50: Option<f64>,
    #[serde(default = "default_opaque_air")]
    pub opaque_air: f64,
    #[serde(default = "default_hygrometry")]
    pub hygrometry: u8,
}

fn default_ground_conductivity() -> f64 {
    core::ThermalSite::default().ground_conductivity
}
fn default_shaded_g() -> f64 {
    core::ThermalSite::default().shaded_g
}
fn default_frame_fraction() -> f64 {
    core::ThermalSite::default().frame_fraction
}
fn default_air_class() -> u8 {
    core::ThermalSite::default().air_class
}
fn default_opaque_air() -> f64 {
    core::ThermalSite::default().opaque_air
}
fn default_hygrometry() -> u8 {
    core::ThermalSite::default().hygrometry
}

/// Insulation along the edge of the ground slab (version 96).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeInsulationOf {
    pub vertical: bool,
    pub size: f64,
    pub resistance: f64,
    pub thickness: f64,
}

impl ThermalOf {
    fn out(site: &core::ThermalSite) -> Option<Self> {
        if *site == core::ThermalSite::default() {
            return None;
        }
        Some(ThermalOf {
            winter: site.winter.code().into(),
            summer: site.summer,
            winter_air: site.winter_air,
            summer_air: site.summer_air,
            heated: site.heated,
            cooled: site.cooled,
            window_u: site.window_u,
            door_u: site.door_u,
            glass_g: site.glass_g,
            conductivity: site.conductivity.iter().map(|(m, v)| (m.0, *v)).collect(),
            psi: site.psi.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            ground_conductivity: site.ground_conductivity,
            edge: site.edge.map(|e| EdgeInsulationOf {
                vertical: e.vertical,
                size: e.size,
                resistance: e.resistance,
                thickness: e.thickness,
            }),
            shaded_g: site.shaded_g,
            frame_fraction: site.frame_fraction,
            air_class: site.air_class,
            air_classes: site.air_classes.iter().map(|(t, c)| (t.0, *c)).collect(),
            n50: site.n50,
            opaque_air: site.opaque_air,
            hygrometry: site.hygrometry,
        })
    }

    fn site(&self) -> Result<core::ThermalSite, FileError> {
        Ok(core::ThermalSite {
            winter: core::WinterZone::from_code(&self.winter).ok_or_else(|| FileError::Value {
                element: "thermal".into(),
                message: format!("climate zone «{}»", self.winter),
            })?,
            summer: self.summer,
            winter_air: self.winter_air,
            summer_air: self.summer_air,
            heated: self.heated,
            cooled: self.cooled,
            window_u: self.window_u,
            door_u: self.door_u,
            glass_g: self.glass_g,
            conductivity: self
                .conductivity
                .iter()
                .map(|(m, v)| (core::MaterialId(*m), *v))
                .collect(),
            psi: self.psi.iter().cloned().collect(),
            ground_conductivity: self.ground_conductivity,
            edge: self.edge.as_ref().map(|e| core::EdgeInsulation {
                vertical: e.vertical,
                size: e.size,
                resistance: e.resistance,
                thickness: e.thickness,
            }),
            shaded_g: self.shaded_g,
            frame_fraction: self.frame_fraction,
            air_class: self.air_class,
            air_classes: self
                .air_classes
                .iter()
                .map(|(t, c)| (core::OpeningTypeId(*t), *c))
                .collect(),
            n50: self.n50,
            opaque_air: self.opaque_air,
            hygrometry: self.hygrometry,
        })
    }
}

/// The renewables' data besides the drawing (version 93).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewablesOf {
    pub new_building: bool,
    /// By its name in the Anejo G of HE 4.
    pub province: String,
    /// Metres above the provincial capital.
    pub above_capital: f64,
    /// «heat_pump», «solar», «other» or «none».
    pub acs_source: String,
    pub scop: f64,
    pub fraction: f64,
    pub storage_temp: f64,
    pub panel_kwp_m2: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built_area: Option<f64>,
    /// Litres a day at 60 °C, given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acs_demand: Option<f64>,
    /// The store's litres, given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tank_volume: Option<f64>,
    /// The collectors' η0 and a1 (W/m²K), for the f-Chart (version 95).
    #[serde(default = "default_eta0")]
    pub collector_eta0: f64,
    #[serde(default = "default_k1")]
    pub collector_k1: f64,
    /// The site's mean daily horizontal irradiation of each month, kWh/m²,
    /// and its air temperature by day, °C (version 95).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub irradiation: Option<[f64; 12]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambient: Option<[f64; 12]>,
}

fn default_eta0() -> f64 {
    core::RenewablesSite::default().collector_eta0
}

fn default_k1() -> f64 {
    core::RenewablesSite::default().collector_k1
}

impl RenewablesOf {
    fn out(site: &core::RenewablesSite) -> Option<Self> {
        if *site == core::RenewablesSite::default() {
            return None;
        }
        Some(RenewablesOf {
            new_building: site.new_building,
            province: site.province.clone(),
            above_capital: site.above_capital,
            acs_source: site.acs_source.code().into(),
            scop: site.scop,
            fraction: site.fraction,
            storage_temp: site.storage_temp,
            panel_kwp_m2: site.panel_kwp_m2,
            built_area: site.built_area,
            acs_demand: site.acs_demand,
            tank_volume: site.tank_volume,
            collector_eta0: site.collector_eta0,
            collector_k1: site.collector_k1,
            irradiation: site.irradiation,
            ambient: site.ambient,
        })
    }

    fn site(&self) -> Result<core::RenewablesSite, FileError> {
        Ok(core::RenewablesSite {
            new_building: self.new_building,
            province: self.province.clone(),
            above_capital: self.above_capital,
            acs_source: core::AcsSource::from_code(&self.acs_source).ok_or_else(|| {
                FileError::Value {
                    element: "renewables".into(),
                    message: format!("source «{}»", self.acs_source),
                }
            })?,
            scop: self.scop,
            fraction: self.fraction,
            storage_temp: self.storage_temp,
            panel_kwp_m2: self.panel_kwp_m2,
            built_area: self.built_area,
            acs_demand: self.acs_demand,
            tank_volume: self.tank_volume,
            collector_eta0: self.collector_eta0,
            collector_k1: self.collector_k1,
            irradiation: self.irradiation,
            ambient: self.ambient,
        })
    }
}

/// The ventilation's data besides the drawing (version 91).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VentilationOf {
    /// «mechanical» or «hybrid».
    pub system: String,
    /// «W», «X», «Y» or «Z» (HS 3, table 4.4).
    pub zone: String,
    /// The garages: «auto», «natural» or «mechanical» (version 99).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub garage: Option<String>,
    /// The outdoor air's class, 1 to 3 (RITE; version 99).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oda: Option<u8>,
    /// The RITE's main ducts' air speed, m/s (version 99).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duct_speed: Option<f64>,
    /// The indoor air class set by hand: [room, class] (version 99).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ida: Vec<[u64; 2]>,
}

impl VentilationOf {
    fn out(site: &core::VentilationSite) -> Option<Self> {
        if *site == core::VentilationSite::default() {
            return None;
        }
        Some(VentilationOf {
            system: site.system.code().into(),
            zone: site.zone.code().into(),
            garage: (site.garage != core::GarageVent::default()).then(|| site.garage.code().into()),
            oda: (site.oda != core::DEFAULT_ODA).then_some(site.oda),
            duct_speed: (site.duct_speed != core::DEFAULT_DUCT_SPEED).then_some(site.duct_speed),
            ida: site.ida.iter().map(|(r, c)| [r.0, u64::from(*c)]).collect(),
        })
    }

    fn site(&self) -> Result<core::VentilationSite, FileError> {
        let bad = |what: &str, v: &str| FileError::Value {
            element: "ventilation".into(),
            message: format!("{what} «{v}»"),
        };
        Ok(core::VentilationSite {
            system: core::VentSystem::from_code(&self.system)
                .ok_or_else(|| bad("system", &self.system))?,
            zone: core::DraftZone::from_code(&self.zone).ok_or_else(|| bad("zone", &self.zone))?,
            garage: match &self.garage {
                Some(g) => core::GarageVent::from_code(g).ok_or_else(|| bad("garage", g))?,
                None => core::GarageVent::default(),
            },
            oda: self.oda.unwrap_or(core::DEFAULT_ODA).clamp(1, 3),
            duct_speed: self
                .duct_speed
                .filter(|v| v.is_finite() && *v > 0.5)
                .unwrap_or(core::DEFAULT_DUCT_SPEED),
            ida: self
                .ida
                .iter()
                .map(|[r, c]| (core::RoomId(*r), (*c).clamp(1, 4) as u8))
                .collect(),
        })
    }
}

/// The data of the water calculation besides the drawing (version 86).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterOf {
    /// At the meter, kPa.
    pub pressure: f64,
    /// «multilayer», «pex», «ppr» or «copper».
    pub material: String,
    /// The rainfall intensity, mm/h (version 87; 100 before).
    #[serde(default = "hundred")]
    pub rain_intensity: f64,
    /// Losses at the meter and the heater, kPa (version 87; 0 before).
    #[serde(default)]
    pub meter_loss: f64,
    #[serde(default)]
    pub heater_loss: f64,
    /// The traps' water seal, metres (version 97; 0,05 before).
    #[serde(default = "trap_seal")]
    pub trap_seal: f64,
    /// «auto», «walked» or «not_walked» (version 97).
    #[serde(default = "auto_text")]
    pub roof_access: String,
}

fn hundred() -> f64 {
    100.0
}

fn trap_seal() -> f64 {
    0.05
}

fn auto_text() -> String {
    "auto".into()
}

impl WaterOf {
    fn out(site: &core::WaterSite) -> Option<Self> {
        if *site == core::WaterSite::default() {
            return None;
        }
        Some(WaterOf {
            pressure: site.pressure,
            material: site.material.code().into(),
            rain_intensity: site.rain_intensity,
            meter_loss: site.meter_loss,
            heater_loss: site.heater_loss,
            trap_seal: site.trap_seal,
            roof_access: site.roof_access.code().into(),
        })
    }

    fn site(&self) -> core::WaterSite {
        core::WaterSite {
            pressure: self.pressure,
            material: core::PipeMaterial::from_code(&self.material).unwrap_or_default(),
            rain_intensity: self.rain_intensity,
            meter_loss: self.meter_loss,
            heater_loss: self.heater_loss,
            trap_seal: self.trap_seal,
            roof_access: core::RoofAccess::from_code(&self.roof_access).unwrap_or_default(),
        }
    }
}

/// The data of the electrical calculation besides the drawing (version
/// 85).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricalOf {
    /// «auto», «basic» or «high».
    pub grade: String,
    pub feeder_length: f64,
    pub single_user: bool,
    /// «auto», «single» or «three» (version 98).
    #[serde(default = "auto_text")]
    pub supply: String,
    #[serde(default)]
    pub partly_centralised: bool,
    #[serde(default = "default_general_length")]
    pub general_length: f64,
    /// kA; 0: from the line to the transformer.
    #[serde(default)]
    pub supply_fault: f64,
    #[serde(default = "default_network_length")]
    pub network_length: f64,
    #[serde(default = "default_breaking_capacity")]
    pub breaking_capacity: f64,
    /// «B», «C» or «D».
    #[serde(default = "default_curve")]
    pub curve: String,
}

fn default_general_length() -> f64 {
    core::ElectricalSite::default().general_length
}

fn default_network_length() -> f64 {
    core::ElectricalSite::default().network_length
}

fn default_breaking_capacity() -> f64 {
    core::ElectricalSite::default().breaking_capacity
}

fn default_curve() -> String {
    "C".into()
}

impl ElectricalOf {
    fn out(site: &core::ElectricalSite) -> Option<Self> {
        if *site == core::ElectricalSite::default() {
            return None;
        }
        Some(ElectricalOf {
            grade: site.grade.code().into(),
            feeder_length: site.feeder_length,
            single_user: site.single_user,
            supply: site.supply.code().into(),
            partly_centralised: site.partly_centralised,
            general_length: site.general_length,
            supply_fault: site.supply_fault,
            network_length: site.network_length,
            breaking_capacity: site.breaking_capacity,
            curve: site.curve.name().into(),
        })
    }

    fn site(&self) -> Result<core::ElectricalSite, FileError> {
        Ok(core::ElectricalSite {
            grade: core::Electrification::from_code(&self.grade).unwrap_or_default(),
            feeder_length: self.feeder_length,
            single_user: self.single_user,
            supply: core::Supply::from_code(&self.supply).unwrap_or_default(),
            partly_centralised: self.partly_centralised,
            general_length: self.general_length,
            supply_fault: self.supply_fault,
            network_length: self.network_length,
            breaking_capacity: self.breaking_capacity,
            curve: core::TripCurve::from_code(&self.curve).unwrap_or_default(),
        })
    }
}

/// A view's numbered materials and legend (version 136).
#[derive(Debug, Serialize, Deserialize)]
pub struct DetailLegendOf {
    pub view: u64,
    #[serde(default)]
    pub marks: Vec<DetailMarkOf>,
    #[serde(default = "legend_shape")]
    pub shape: String,
    #[serde(default = "legend_size")]
    pub size: f64,
    #[serde(default = "legend_text")]
    pub text_size: f64,
    /// "right", "left", "above", "below" or "at".
    #[serde(default = "legend_place")]
    pub place: String,
    /// Where it is put, with `place` "at".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 2]>,
    #[serde(default)]
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DetailMarkOf {
    pub number: u32,
    pub material: u64,
    #[serde(default)]
    pub text: String,
    pub anchor: [f64; 2],
    pub label: [f64; 2],
}

fn legend_shape() -> String {
    "circle".into()
}
fn legend_size() -> f64 {
    2.0
}
fn legend_text() -> f64 {
    2.5
}
fn legend_place() -> String {
    "right".into()
}

impl DetailLegendOf {
    fn out(view: u64, l: &core::DetailLegend) -> Self {
        let (place, at) = match l.place {
            core::LegendPlace::Right => ("right", None),
            core::LegendPlace::Left => ("left", None),
            core::LegendPlace::Above => ("above", None),
            core::LegendPlace::Below => ("below", None),
            core::LegendPlace::At(p) => ("at", Some([p.x, p.y])),
        };
        DetailLegendOf {
            view,
            marks: l
                .marks
                .iter()
                .map(|m| DetailMarkOf {
                    number: m.number,
                    material: m.material.0,
                    text: m.text.clone(),
                    anchor: [m.anchor.x, m.anchor.y],
                    label: [m.label.x, m.label.y],
                })
                .collect(),
            shape: l.shape.key().into(),
            size: l.size,
            text_size: l.text_size,
            place: place.into(),
            at,
            title: l.title.clone(),
        }
    }

    fn into_core(self) -> (u64, core::DetailLegend) {
        let p = |a: [f64; 2]| core::Point2::new(a[0], a[1]);
        let place = match (self.place.as_str(), self.at) {
            ("left", _) => core::LegendPlace::Left,
            ("above", _) => core::LegendPlace::Above,
            ("below", _) => core::LegendPlace::Below,
            ("at", Some(a)) => core::LegendPlace::At(p(a)),
            _ => core::LegendPlace::Right,
        };
        (
            self.view,
            core::DetailLegend {
                marks: self
                    .marks
                    .into_iter()
                    .map(|m| core::DetailMark {
                        number: m.number,
                        material: core::MaterialId(m.material),
                        text: m.text,
                        anchor: p(m.anchor),
                        label: p(m.label),
                    })
                    .collect(),
                shape: core::MarkShape::from_key(&self.shape),
                size: self.size,
                text_size: self.text_size,
                place,
                title: self.title,
            },
        )
    }
}
