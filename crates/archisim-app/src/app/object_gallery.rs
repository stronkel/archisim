//! The gallery of objects, as ArchiCAD's library: categories (Mobiliario,
//! Sanitarios, Entorno, Gente, Vehículos) with their folders (Camas,
//! Vegetación…), a picture of each type in plan, and a search box. It
//! offers the project's object types and those of ArchiSim's library the
//! project does not have yet; choosing one of these loads it.

use archisim_core::ObjectTypeId;
use eframe::egui::{self, Id, Ui, Vec2};

use super::theme::Palette;
use super::thumbs::Thumb;
use super::ArchiSimApp;
use crate::units::fmt_mm;

/// Part of the library a tool offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectScope {
    /// Trees, shrubs and hedges, with people and vehicles.
    Vegetation,
    /// Street furniture.
    Street,
    /// Rocks, logs and stumps.
    Nature,
}

impl ObjectScope {
    /// The part of the library of a gallery category, if it is one.
    pub fn of_category(category: &str) -> Option<Self> {
        [
            ObjectScope::Vegetation,
            ObjectScope::Street,
            ObjectScope::Nature,
        ]
        .into_iter()
        .find(|s| s.categories().contains(&category))
    }

    /// The gallery categories it shows, the first open.
    pub fn categories(self) -> &'static [&'static str] {
        match self {
            ObjectScope::Vegetation => &["Entorno", "Gente", "Vehículos"],
            ObjectScope::Street => &["Mobiliario urbano"],
            ObjectScope::Nature => &["Elementos naturales"],
        }
    }

    /// The type the tool starts with.
    pub fn first(self) -> &'static str {
        match self {
            ObjectScope::Vegetation => "Olivo",
            ObjectScope::Street => "Farola 4,5 m",
            ObjectScope::Nature => "Roca angulosa 80",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ObjectScope::Vegetation => "Vegetación",
            ObjectScope::Street => "Mobiliario urbano",
            ObjectScope::Nature => "Rocas y elementos naturales",
        }
    }
}

/// What is chosen in the gallery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectPick {
    Project(ObjectTypeId),
    /// A type of the library, by its name.
    Library(&'static str),
    /// A type of a file of the library folder: file and type.
    Folder(usize, usize),
    /// A 3D model file of the library folder, by its index.
    FolderModel(usize),
}

/// The object types of the library folder, loaded into a model of their
/// own for their pictures.
pub struct FolderObjects {
    read: web_time::Instant,
    lib: crate::editor::library::Library,
    model: archisim_core::Model,
    /// File, type in it, the type in `model`, its `GlobalId`.
    types: Vec<(usize, usize, ObjectTypeId, String)>,
    /// 3D model files (OBJ, glTF, DAE) of the folder, each brought into a
    /// model of its own.
    models: Vec<FolderModel>,
}

/// A 3D model file of the library folder.
#[derive(Clone)]
pub struct FolderModel {
    pub path: std::path::PathBuf,
    pub kind: archisim_library::imported::ModelKind,
    /// How it is brought in: who made it (a design piece) and how much
    /// of it is kept.
    pub options: archisim_library::imported::ImportOptions,
    pub model: std::sync::Arc<archisim_core::Model>,
    pub object_type: ObjectTypeId,
}

/// Models already read from the library folder, by file and the time it
/// was changed: a folder is looked at again every half minute, a model
/// read once.
type ModelCache = std::sync::Mutex<
    std::collections::HashMap<std::path::PathBuf, (std::time::SystemTime, Option<FolderModel>)>,
>;

fn model_cache() -> &'static ModelCache {
    static CACHE: std::sync::OnceLock<ModelCache> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// The 3D model files under `dir` (four folders deep at most).
fn model_files(dir: &std::path::Path, depth: usize, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() && depth < 4 {
            model_files(&p, depth + 1, out);
        } else if archisim_mesh::is_model_file(&p) {
            out.push(p);
        }
    }
}

/// The kind of a model by the folders it is in and its name.
pub fn kind_of(path: &std::path::Path) -> archisim_library::imported::ModelKind {
    let words: String = path
        .iter()
        .rev()
        .take(4)
        .map(|c| c.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    archisim_library::imported::ModelKind::from_folder(&words)
}

/// What the library says of a model file: its name, kind and how it is
/// brought in. A design piece has a file next to it with who made it
/// (`<name>.json`, written when it was imported); a file in
/// «Diseño/<Fabricante>/» without one is taken as that manufacturer's.
pub fn folder_model_info(
    path: &std::path::Path,
) -> (
    String,
    archisim_library::imported::ModelKind,
    archisim_library::imported::ImportOptions,
) {
    use archisim_library::imported::{ImportOptions, Maker, DEFAULT_DETAIL, DETAILS};
    let mut name = path
        .file_stem()
        .map(|s| s.to_string_lossy().replace(['_', '-'], " "))
        .unwrap_or_default();
    let mut kind = kind_of(path);
    let mut options = ImportOptions::default();
    let side = path.with_extension("json");
    if let Some((maker, n, k)) = std::fs::read_to_string(&side)
        .ok()
        .and_then(|t| Maker::from_json(&t))
    {
        if let Some(n) = n {
            name = n;
        }
        if let Some(k) = k {
            kind = k;
        }
        if !maker.is_empty() {
            options.maker = Some(maker);
        }
    } else {
        let parts: Vec<String> = path
            .iter()
            .map(|c| c.to_string_lossy().into_owned())
            .collect();
        if let Some(i) = parts.iter().rposition(|p| p == "Diseño") {
            if i + 2 < parts.len() {
                options.maker = Some(Maker {
                    manufacturer: parts[i + 1].clone(),
                    product: name.clone(),
                    ..Default::default()
                });
            }
        }
    }
    if options.maker.is_some() {
        options.detail = DETAILS[DEFAULT_DETAIL].1;
    }
    (name, kind, options)
}

/// A model of the folder, read now or taken from the cache.
fn folder_model(path: &std::path::Path) -> Option<FolderModel> {
    let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    if let Some((t, m)) = model_cache().lock().ok()?.get(path) {
        if *t == changed {
            return m.clone();
        }
    }
    let (name, kind, options) = folder_model_info(path);
    let made = archisim_mesh::read_file(path, Default::default())
        .ok()
        .and_then(|mesh| {
            let mut model = archisim_core::Model::new("Modelo de la biblioteca");
            model.add_level("Planta baja", 0.0);
            let source = path.file_name()?.to_string_lossy().into_owned();
            let r = archisim_library::imported::import_mesh_with(
                &mut model, mesh, &name, &source, kind, &options,
            )
            .ok()?;
            Some(FolderModel {
                path: path.to_path_buf(),
                kind,
                options,
                model: std::sync::Arc::new(model),
                object_type: r.object_type,
            })
        });
    if let Ok(mut c) = model_cache().lock() {
        c.insert(path.to_path_buf(), (changed, made.clone()));
    }
    made
}

impl FolderObjects {
    fn read() -> Self {
        let lib = crate::editor::library::scan(&crate::editor::library::library_dir());
        let mut model = archisim_core::Model::new("Carpeta de la biblioteca");
        model.add_level("Planta baja", 0.0);
        let mut types = Vec::new();
        for (fi, f) in lib.files.iter().enumerate() {
            for (ti, t) in f.types.iter().enumerate() {
                let loaded = model.load_catalog_type(
                    &f.text,
                    t,
                    &f.materials,
                    archisim_core::OnConflict::Rename,
                );
                if let Ok(l) = loaded {
                    if let archisim_core::FamilyTypeRef::Object(id) = l.type_ref() {
                        types.push((fi, ti, id, t.guid.clone()));
                    }
                }
            }
        }
        let mut files = Vec::new();
        model_files(&lib.dir, 0, &mut files);
        let models = files.iter().filter_map(|p| folder_model(p)).collect();
        Self {
            read: web_time::Instant::now(),
            lib,
            model,
            types,
            models,
        }
    }
}

/// The gallery's categories: their name and the family categories in
/// them.
const CATEGORIES: [(&str, &[&str]); 9] = [
    ("Mobiliario", &["furniture", "kitchen"]),
    ("Sanitarios", &["sanitary"]),
    ("Entorno", &["site"]),
    ("Mobiliario urbano", &["street"]),
    ("Elementos naturales", &["nature"]),
    ("Gente", &["people"]),
    ("Vehículos", &["vehicle"]),
    ("Fachada", &["facade"]),
    // Its types are told by their family, not by its category.
    (archisim_library::symbols2d::CATEGORY, &[]),
];

/// The gallery category of a family category.
pub fn category_name(family_category: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(_, cs)| cs.contains(&family_category))
        .map_or("Mobiliario", |(n, _)| n)
}

/// Width by depth, to the centimetre.
fn size_note(lo: [f64; 2], hi: [f64; 2]) -> String {
    let cm = |v: f64| (v * 100.0).round() / 100.0;
    format!(
        "{} × {}",
        fmt_mm(cm(hi[0] - lo[0])),
        crate::units::fmt_len(cm(hi[1] - lo[1]))
    )
}

/// «Cassina · diseño de Le Corbusier, 1928»: who made a design piece.
pub fn maker_note(m: &archisim_library::imported::Maker) -> String {
    let mut s = m.manufacturer.clone();
    if !m.designer.is_empty() {
        if !s.is_empty() {
            s.push_str(" · ");
        }
        s.push_str(&format!("diseño de {}", m.designer));
        if !m.year.is_empty() {
            s.push_str(&format!(", {}", m.year));
        }
    }
    s
}

/// Where a type's plan picture is drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Src {
    Project(ObjectTypeId),
    /// A type of ArchiSim's catalogue, in the library model.
    Catalogue(&'static str),
    /// A plant ArchiSim grows.
    Flora(&'static str),
    /// A drawing of the 2D library, by its name.
    Symbol(&'static str),
    /// A type of the library folder, in its model.
    Folder(ObjectTypeId),
    /// A 3D model file of the library folder.
    FolderModel(usize),
}

/// One type the gallery offers.
#[derive(Debug, Clone)]
pub(super) struct Item {
    pub pick: ObjectPick,
    /// It has a plan drawing of its own (a DXF symbol): its picture is
    /// its plan, not its 3D.
    pub own_plan: bool,
    pub name: String,
    note: String,
    pub category: &'static str,
    pub folder: String,
    /// The family it is made from (empty for a plant or a model).
    pub family: String,
    /// Its plan picture: where from and its key among the pictures.
    src: Src,
    thumb_key: String,
}

/// What the kept list of the gallery was made from: when any changes, it
/// is made again.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ItemsKey {
    revision: u64,
    sig: String,
    scope: Option<ObjectScope>,
    folder_read: Option<web_time::Instant>,
}

/// Which category and folder the gallery shows (`None`: all).
#[derive(Debug, Clone, Default)]
struct Place {
    category: Option<&'static str>,
    folder: Option<String>,
}

/// Lowercase without accents, for the search: «sofa» finds «Sofá».
fn plain(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}

/// Whether an item answers a search: every word of it, in its name, its
/// folder or its note.
fn matches(item: &Item, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let hay = plain(&format!(
        "{} {} {} {}",
        item.name, item.folder, item.category, item.note
    ));
    words.iter().all(|w| hay.contains(w.as_str()))
}

/// Size of the gallery's cards (the picture is square, the name under it).
const CARD_PIC: f32 = 112.0;
const CARD_TEXT: f32 = 34.0;
const CARD_GAP: f32 = 8.0;
const GALLERY_WIDTH: f32 = 600.0;
const GALLERY_HEIGHT: f32 = 620.0;

impl ArchiSimApp {
    /// The model with the whole library, for the pictures of the types the
    /// project does not have yet.
    fn library_model(&mut self) -> &archisim_core::Model {
        self.object_library
            .get_or_insert_with(|| archisim_library::new_project("Biblioteca"))
    }

    /// Every object type the gallery offers, for the Maqueta's catalog
    /// (not narrowed to the tool's part of the library).
    pub(super) fn object_items_pub(&mut self) -> std::rc::Rc<Vec<Item>> {
        let scoped = std::mem::replace(&mut self.scoped_card, false);
        let items = self.object_items();
        self.scoped_card = scoped;
        items
    }

    /// The gallery's list, kept while the project, its materials, the
    /// tool's part of the library and the library folder stay as they
    /// are: making it is the slow part, and it was made every frame.
    fn object_items(&mut self) -> std::rc::Rc<Vec<Item>> {
        if self.folder_objects.is_none() {
            self.folder_objects = Some(FolderObjects::read());
        }
        let key = ItemsKey {
            revision: self.ed.revision(),
            sig: self.picture_signature(false),
            scope: self.object_scope.filter(|_| self.scoped_card),
            folder_read: self.folder_objects.as_ref().map(|f| f.read),
        };
        if let Some((k, items)) = &self.object_items_kept {
            if *k == key {
                return items.clone();
            }
        }
        let items = std::rc::Rc::new(self.make_object_items(&key));
        self.object_items_kept = Some((key, items.clone()));
        items
    }

    /// Reads the library folder again if it was read a while ago (when
    /// the gallery opens, not while it is shown).
    fn refresh_folder_objects(&mut self) {
        if self
            .folder_objects
            .as_ref()
            .is_none_or(|f| f.read.elapsed() > std::time::Duration::from_secs(30))
        {
            self.folder_objects = Some(FolderObjects::read());
        }
    }

    fn make_object_items(&mut self, key: &ItemsKey) -> Vec<Item> {
        let sig = &key.sig;
        let mut items = Vec::new();
        let have: std::collections::HashSet<String> = self
            .ed
            .model()
            .object_types()
            .map(|t| t.name.clone())
            .collect();
        // The project's types.
        {
            let model = self.ed.model();
            // (Railing types are chosen with the railing, not placed.)
            for t in model
                .object_types()
                .filter(|t| t.own.is_none() && !model.is_railing_type(t.id))
            {
                let def = model.family(t.family).map(|f| f.def());
                let (category, folder) = def.map_or(("Mobiliario", String::new()), |d| {
                    // A drawing of the 2D library (of its own family, or a
                    // bed of the library that is a bed in 3D), in its room.
                    let drawing = archisim_library::symbols2d::find(&t.name);
                    if drawing.is_some() || archisim_library::symbols2d::is_symbol_family(&d.name) {
                        let room = drawing.map_or(String::new(), |s| s.room.to_string());
                        (archisim_library::symbols2d::CATEGORY, room)
                    } else {
                        (category_name(&d.category), d.folder.clone())
                    }
                });
                let size = model
                    .object_type_box(t.id)
                    .map(|(lo, hi)| size_note(lo, hi))
                    .unwrap_or_default();
                let family = def.map_or(String::new(), |d| d.name.clone());
                // Its own plan drawing changes the picture too.
                let drawn = t
                    .symbol
                    .as_ref()
                    .map(|x| (x.source.clone(), x.items.len(), x.fit));
                let note = match archisim_library::imported::maker_of(model, t.id) {
                    Some(mk) => format!("{size} · {}", maker_note(&mk)),
                    None => format!("{size} · {family}"),
                };
                items.push(Item {
                    pick: ObjectPick::Project(t.id),
                    own_plan: t.symbol.is_some(),
                    name: t.name.clone(),
                    note,
                    category,
                    folder,
                    thumb_key: format!("object:{family}:{:?}:{drawn:?}:{sig}", t.values),
                    family,
                    src: Src::Project(t.id),
                });
            }
        }
        // The library's, not in the project.
        let missing: Vec<&'static str> = archisim_library::OBJECT_CATALOGUE
            .iter()
            .map(|e| e.0)
            .filter(|n| !have.contains(*n))
            .collect();
        if !missing.is_empty() {
            self.library_model();
            let lib = self.object_library.as_ref().expect("just made");
            let by_name: std::collections::HashMap<&str, ObjectTypeId> = lib
                .object_types()
                .map(|t| (t.name.as_str(), t.id))
                .collect();
            for name in missing {
                let Some(t) = by_name.get(name).and_then(|id| lib.object_type(*id)) else {
                    continue;
                };
                let def = lib.family(t.family).map(|f| f.def());
                let (category, folder, family) = def
                    .map_or(("Mobiliario", String::new(), String::new()), |d| {
                        (category_name(&d.category), d.folder.clone(), d.name.clone())
                    });
                let size = lib
                    .object_type_box(t.id)
                    .map(|(lo, hi)| size_note(lo, hi))
                    .unwrap_or_default();
                items.push(Item {
                    pick: ObjectPick::Library(name),
                    own_plan: t.symbol.is_some(),
                    name: name.to_string(),
                    note: format!("{size} · {family} · biblioteca"),
                    category,
                    folder,
                    family,
                    src: Src::Catalogue(name),
                    thumb_key: format!("objlib:{name}"),
                });
            }
        }
        // The plants ArchiSim grows, not in the project.
        {
            let lib = self
                .flora_library
                .get_or_insert_with(
                    || std::sync::Arc::new(archisim_library::flora::flora_library()),
                )
                .clone();
            let by_name: std::collections::HashMap<&str, ObjectTypeId> = lib
                .object_types()
                .map(|t| (t.name.as_str(), t.id))
                .collect();
            for e in archisim_library::flora::FLORA_CATALOGUE {
                if have.contains(e.name) {
                    continue;
                }
                let Some(t) = by_name.get(e.name).and_then(|id| lib.object_type(*id)) else {
                    continue;
                };
                let size = lib
                    .object_type_box(t.id)
                    .map(|(lo, hi)| size_note(lo, hi))
                    .unwrap_or_default();
                items.push(Item {
                    pick: ObjectPick::Library(e.name),
                    own_plan: false,
                    name: e.name.to_string(),
                    note: format!("{size} · planta generada · {}", e.group),
                    category: "Entorno",
                    folder: e.group.to_string(),
                    family: String::new(),
                    src: Src::Flora(e.name),
                    thumb_key: format!("flora:{}", e.name),
                });
            }
        }
        // The 2D library's drawings, not in the project (their size is
        // the drawing's: the model with all of them is made only for the
        // pictures, when one is first shown).
        for s in archisim_library::symbols2d::symbols() {
            if have.contains(&s.name) {
                continue;
            }
            let size = size_note([0.0, 0.0], [s.width, s.depth]);
            items.push(Item {
                pick: ObjectPick::Library(s.name.as_str()),
                own_plan: true,
                name: s.name.clone(),
                note: format!("{size} · Biblioteca 2D · {}", s.id),
                category: archisim_library::symbols2d::CATEGORY,
                folder: s.room.to_string(),
                family: String::new(),
                src: Src::Symbol(s.name.as_str()),
                thumb_key: format!("sym2d:{}", s.id),
            });
        }
        // The library folder's, not in the project (by their GlobalId).
        {
            let project = self.ed.model();
            let guids: std::collections::HashSet<String> =
                project.object_types().map(|t| t.guid.to_string()).collect();
            let names: std::collections::HashSet<String> =
                items.iter().map(|i| i.name.clone()).collect();
            let fo = self.folder_objects.as_ref().expect("read above");
            for (_, _, id, guid) in &fo.types {
                let Some(t) = fo.model.object_type(*id) else {
                    continue;
                };
                if fo.model.is_railing_type(*id) {
                    continue;
                }
                if guids.contains(guid) || names.contains(&t.name) {
                    continue;
                }
                let def = fo.model.family(t.family).map(|f| f.def());
                let (category, folder, family) = def
                    .map_or(("Mobiliario", String::new(), String::new()), |d| {
                        (category_name(&d.category), d.folder.clone(), d.name.clone())
                    });
                let size = fo
                    .model
                    .object_type_box(t.id)
                    .map(|(lo, hi)| size_note(lo, hi))
                    .unwrap_or_default();
                let (fi, ti) = fo
                    .types
                    .iter()
                    .find(|e| e.2 == *id)
                    .map(|e| (e.0, e.1))
                    .expect("its own entry");
                items.push(Item {
                    pick: ObjectPick::Folder(fi, ti),
                    own_plan: t.symbol.is_some(),
                    name: t.name.clone(),
                    note: format!("{size} · {family} · biblioteca del estudio"),
                    category,
                    folder,
                    family,
                    src: Src::Folder(*id),
                    thumb_key: format!("objdir:{guid}:{sig}"),
                });
            }
        }
        // The folder's 3D models, not in the project (by their name).
        {
            let fo = self.folder_objects.as_ref().expect("read above");
            for (i, fm) in fo.models.iter().enumerate() {
                let Some(t) = fm.model.object_type(fm.object_type) else {
                    continue;
                };
                if have.contains(&t.name) {
                    continue;
                }
                let def = fm.model.family(t.family).map(|f| f.def());
                let category = def.map_or("Mobiliario", |d| category_name(&d.category));
                let size = fm
                    .model
                    .object_type_box(t.id)
                    .map(|(lo, hi)| size_note(lo, hi))
                    .unwrap_or_default();
                let file = fm
                    .path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let (note, folder) = match &fm.options.maker {
                    Some(mk) => (format!("{size} · {}", maker_note(mk)), "Diseño"),
                    None => (
                        format!("{size} · modelo 3D ({file}) · biblioteca del estudio"),
                        "Modelos 3D",
                    ),
                };
                items.push(Item {
                    pick: ObjectPick::FolderModel(i),
                    own_plan: false,
                    name: t.name.clone(),
                    note,
                    category,
                    folder: folder.into(),
                    family: String::new(),
                    src: Src::FolderModel(i),
                    thumb_key: format!("objmesh:{}:{sig}", fm.path.display()),
                });
            }
        }
        if let Some(scope) = key.scope {
            items.retain(|i| scope.categories().contains(&i.category));
        }
        items
    }

    /// The plan picture of an item of the gallery: made when it is first
    /// shown, a few each frame (the rest come in the next frames).
    pub(super) fn item_thumb(&mut self, ctx: &egui::Context, item: &Item) -> Option<Thumb> {
        let key = item.thumb_key.clone();
        if let Some(t) = self.thumbs.peek(&key) {
            return Some(t);
        }
        match item.src {
            Src::Project(id) => {
                let model = self.ed.model();
                let t = model.object_type(id)?;
                self.thumbs
                    .get_soon(ctx, key, || crate::type_preview::object_model(model, t))
            }
            Src::Catalogue(name) => {
                self.library_model();
                let lib = self.object_library.as_ref()?;
                self.thumbs.get_soon(ctx, key, || {
                    let t = lib.object_types().find(|t| t.name == name)?;
                    crate::type_preview::object_model(lib, t)
                })
            }
            Src::Flora(name) => {
                let lib = self.flora_library.clone()?;
                self.thumbs.get_soon(ctx, key, || {
                    let t = lib.object_types().find(|t| t.name == name)?;
                    crate::type_preview::object_model(&lib, t)
                })
            }
            Src::Symbol(name) => {
                let lib = self
                    .symbol_library
                    .get_or_insert_with(|| {
                        std::sync::Arc::new(archisim_library::symbols2d::symbol_library())
                    })
                    .clone();
                self.thumbs.get_soon(ctx, key, || {
                    let t = lib.object_types().find(|t| t.name == name)?;
                    crate::type_preview::object_model(&lib, t)
                })
            }
            Src::Folder(id) => {
                let fo = self.folder_objects.as_ref()?;
                let t = fo.model.object_type(id)?;
                let m = &fo.model;
                self.thumbs
                    .get_soon(ctx, key, || crate::type_preview::object_model(m, t))
            }
            Src::FolderModel(i) => {
                let fm = self.folder_objects.as_ref()?.models.get(i)?;
                let t = fm.model.object_type(fm.object_type)?;
                let m = &fm.model;
                self.thumbs
                    .get_soon(ctx, key, || crate::type_preview::object_model(m, t))
            }
        }
    }

    /// The picture of a card: in 3D when it can be drawn so, its plan when
    /// it has a drawing of its own (or while its 3D is not made yet).
    fn card_picture(&mut self, ctx: &egui::Context, item: &Item) -> Option<Thumb> {
        if !item.own_plan {
            if let Some(t) =
                self.card_thumb_3d(ctx, super::maquette_ui::CatalogAct::Object(item.pick))
            {
                return Some(t);
            }
        }
        self.item_thumb(ctx, item)
    }

    /// The gallery category of a project's object type.
    pub(super) fn object_type_category(&self, t: ObjectTypeId) -> Option<&'static str> {
        let m = self.ed.model();
        let ty = m.object_type(t)?;
        Some(category_name(&m.family(ty.family)?.def().category))
    }

    /// The object tool with part of the library: its first type, unless
    /// the one chosen is already of it.
    pub(super) fn objects_pick(&mut self, scope: ObjectScope) {
        self.object_scope = Some(scope);
        let fits = self
            .object_settings
            .object_type
            .and_then(|t| self.object_type_category(t))
            .is_some_and(|c| scope.categories().contains(&c));
        if !fits {
            let name = scope.first();
            let have = self
                .ed
                .model()
                .object_types()
                .find(|t| t.name == name)
                .map(|t| t.id);
            let t = match have {
                Some(t) => Some(t),
                None => self.object_pick_type(ObjectPick::Library(name)),
            };
            if t.is_some() {
                self.object_settings.object_type = t;
            }
        }
        self.set_tool(super::Tool::Object);
    }

    /// The object type card: the picture of the current type and its name;
    /// a click opens the gallery. Returns what is chosen in it.
    pub(super) fn object_card(
        &mut self,
        ui: &mut Ui,
        salt: &str,
        current: Option<ObjectTypeId>,
    ) -> Option<ObjectPick> {
        let ctx = ui.ctx().clone();
        let items = self.object_items();
        let p = Palette::current(&ctx);
        let cur = items
            .iter()
            .find(|i| current.is_some_and(|c| i.pick == ObjectPick::Project(c)));
        self.thumbs3d.begin();
        let picture = cur.and_then(|c| self.card_picture(&ctx, c));
        let width = ui.available_width();
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, 132.0 + 44.0), egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let open = Id::unique(("object-gallery-open", salt));
        let painter = ui.painter_at(rect);
        let hot = resp.hovered() || ui.ctx().data(|d| d.get_temp::<bool>(open).unwrap_or(false));
        painter.rect(
            rect,
            egui::CornerRadius::same(10),
            p.raised,
            egui::Stroke::new(1.0, if hot { p.accent } else { p.line }),
            egui::StrokeKind::Inside,
        );
        let pic =
            egui::Rect::from_min_size(rect.min + Vec2::splat(8.0), Vec2::new(width - 16.0, 124.0));
        painter.rect_filled(pic, egui::CornerRadius::same(6), egui::Color32::WHITE);
        if let Some(t) = picture {
            let size = t.fit(pic.size() - Vec2::splat(10.0));
            painter.image(
                t.tex,
                egui::Rect::from_center_size(pic.center(), size),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        let name = cur.map_or("Elegir objeto…".to_string(), |c| c.name.clone());
        let sub = cur.map_or(String::new(), |c| {
            if c.folder.is_empty() {
                c.category.to_string()
            } else {
                format!("{} · {}", c.category, c.folder)
            }
        });
        let left = rect.left() + 10.0;
        let text_w = width - 36.0;
        let name_g = painter.layout(name, crate::app::widgets::strong_font(12.5), p.text, text_w);
        painter.galley(egui::pos2(left, pic.bottom() + 7.0), name_g, p.text);
        let sub_g = painter.layout_no_wrap(sub, egui::FontId::proportional(10.5), p.muted);
        painter.galley(egui::pos2(left, rect.bottom() - 17.0), sub_g, p.muted);
        // The chevron that says it opens.
        let c = egui::pos2(rect.right() - 16.0, pic.bottom() + 20.0);
        painter.line(
            vec![
                c + Vec2::new(-4.0, -2.0),
                c + Vec2::new(0.0, 2.0),
                c + Vec2::new(4.0, -2.0),
            ],
            egui::Stroke::new(1.5, if hot { p.accent } else { p.muted }),
        );
        let resp = match cur {
            Some(c) => resp.on_hover_text(&c.note),
            None => resp,
        };
        let picked = self.object_gallery(ui, &resp, salt, current, &items);
        if self.thumbs3d.pending {
            ctx.request_repaint();
        }
        picked
    }

    /// The gallery that opens from the card, as a library of assets: a
    /// search box, the categories as pills (and the folders of the one
    /// chosen), and the pictures in a grid with their names. Only the
    /// cards in sight are drawn, and their pictures come a few a frame.
    fn object_gallery(
        &mut self,
        ui: &mut Ui,
        button: &egui::Response,
        salt: &str,
        current: Option<ObjectTypeId>,
        items: &[Item],
    ) -> Option<ObjectPick> {
        let p = Palette::current(ui.ctx());
        let place_id = Id::unique(("object-gallery-place", salt));
        let search_id = Id::unique(("object-gallery-search", salt));
        let open_id = Id::unique(("object-gallery-open", salt));
        let was_open = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
        let mut picked = None;
        let mut is_open = false;
        // Beside the card and from the top of the window: all the height
        // there is for the pictures.
        let top = ui.ctx().content_rect().top() + 52.0;
        egui::Popup::menu(button)
            .at_position(egui::pos2(button.rect.right() + 8.0, top))
            .align(egui::RectAlign::BOTTOM_START)
            .width(GALLERY_WIDTH)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                is_open = true;
                if !was_open {
                    // Opening: the folder may have new types.
                    ui.ctx().data_mut(|d| d.remove::<Place>(place_id));
                }
                // It opens where the current type is (a tree among the
                // trees), or at the first category of the tool's part of
                // the library.
                let here = items
                    .iter()
                    .find(|i| current.is_some_and(|c| i.pick == ObjectPick::Project(c)));
                let opening = match here {
                    Some(i) => Place {
                        category: Some(i.category),
                        folder: None,
                    },
                    None => Place {
                        category: self
                            .object_scope
                            .filter(|_| self.scoped_card)
                            .map(|s| s.categories()[0]),
                        folder: None,
                    },
                };
                let mut place: Place = ui.ctx().data(|d| d.get_temp(place_id)).unwrap_or(opening);
                let mut query: String =
                    ui.ctx().data(|d| d.get_temp(search_id)).unwrap_or_default();
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut query)
                        .hint_text(format!("Buscar entre {} objetos…", items.len()))
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(10, 6)),
                );
                if !was_open {
                    search.request_focus();
                }
                let words: Vec<String> =
                    plain(&query).split_whitespace().map(String::from).collect();
                let searching = !words.is_empty();
                // Categories: with a search, those with results.
                let found: Vec<&Item> = items.iter().filter(|i| matches(i, &words)).collect();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    let all = place.category.is_none();
                    if super::hatch_ui::pill(ui, &format!("Todo  {}", found.len()), all).clicked() {
                        place = Place::default();
                    }
                    for (cat, _) in CATEGORIES {
                        let n = found.iter().filter(|i| i.category == cat).count();
                        if n == 0 {
                            continue;
                        }
                        let on = place.category == Some(cat);
                        if super::hatch_ui::pill(ui, &format!("{cat}  {n}"), on).clicked() {
                            place = Place {
                                category: if on { None } else { Some(cat) },
                                folder: None,
                            };
                        }
                    }
                });
                // The folders of the category chosen, lighter.
                if let Some(cat) = place.category {
                    let mut folders: Vec<&str> = found
                        .iter()
                        .filter(|i| i.category == cat && !i.folder.is_empty())
                        .map(|i| i.folder.as_str())
                        .collect();
                    folders.sort_unstable_by_key(|f| plain(f));
                    folders.dedup();
                    if folders.len() > 1 {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(12.0, 2.0);
                            ui.spacing_mut().interact_size.y = 15.0;
                            for f in folders {
                                let on = place.folder.as_deref() == Some(f);
                                let text = egui::RichText::new(f).size(11.5).color(if on {
                                    p.accent
                                } else {
                                    p.muted
                                });
                                let r = ui.add(
                                    egui::Label::new(if on { text.strong() } else { text })
                                        .wrap_mode(egui::TextWrapMode::Extend)
                                        .sense(egui::Sense::click()),
                                );
                                let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                                if r.clicked() {
                                    place.folder = if on { None } else { Some(f.to_string()) };
                                }
                            }
                        });
                    }
                }
                ui.add_space(2.0);
                let shown: Vec<&Item> = found
                    .into_iter()
                    .filter(|i| place.category.is_none_or(|c| i.category == c))
                    .filter(|i| place.folder.as_ref().is_none_or(|f| &i.folder == f))
                    .collect();
                // Enter takes the first one found.
                if searching && search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    picked = shown.first().map(|i| i.pick);
                }
                if shown.is_empty() {
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Nada coincide con la búsqueda").color(p.muted),
                        );
                    });
                    ui.add_space(30.0);
                }
                let width = ui.available_width();
                let columns =
                    (((width + CARD_GAP) / (CARD_PIC + CARD_GAP)).floor() as usize).max(2);
                let card_w = (width - CARD_GAP * (columns - 1) as f32) / columns as f32;
                let row_h = card_w.min(CARD_PIC + 20.0) + CARD_TEXT;
                let rows = shown.len().div_ceil(columns);
                let room = ui.ctx().content_rect().bottom() - ui.cursor().top() - 28.0;
                let height = room
                    .clamp(200.0, GALLERY_HEIGHT)
                    .min(rows as f32 * row_h + 4.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, rows, |ui, range| {
                        ui.spacing_mut().item_spacing = Vec2::new(CARD_GAP, CARD_GAP);
                        for r in range {
                            ui.horizontal(|ui| {
                                for item in shown.iter().skip(r * columns).take(columns) {
                                    let thumb = self.card_picture(ui.ctx(), item);
                                    let selected = current
                                        .is_some_and(|c| item.pick == ObjectPick::Project(c));
                                    if gallery_card(
                                        ui,
                                        card_w,
                                        row_h - CARD_GAP,
                                        item,
                                        thumb,
                                        selected,
                                    )
                                    .clicked()
                                    {
                                        picked = Some(item.pick);
                                    }
                                }
                            });
                        }
                    });
                ui.ctx().data_mut(|d| {
                    d.insert_temp(place_id, place);
                    d.insert_temp(search_id, query);
                });
                if picked.is_some() {
                    ui.ctx().data_mut(|d| d.remove::<String>(search_id));
                    ui.close();
                }
            });
        if is_open && !was_open {
            self.refresh_folder_objects();
        }
        ui.ctx()
            .data_mut(|d| d.insert_temp(open_id, is_open && picked.is_none()));
        picked
    }

    /// The project's type for what was chosen in the gallery (a library
    /// type is loaded into the project).
    pub(super) fn object_pick_type(&mut self, pick: ObjectPick) -> Option<ObjectTypeId> {
        match pick {
            ObjectPick::Project(t) => Some(t),
            ObjectPick::Folder(fi, ti) => {
                let file = self.folder_objects.as_ref()?.lib.files.get(fi)?.clone();
                let name = file
                    .types
                    .get(ti)
                    .map(|t| t.name.clone())
                    .unwrap_or_default();
                match self
                    .ed
                    .load_library_type(&file, ti, archisim_core::OnConflict::Rename)
                {
                    Ok(l) => {
                        self.say(format!("«{name}» cargado de la biblioteca en el proyecto."));
                        match l.type_ref() {
                            archisim_core::FamilyTypeRef::Object(t) => Some(t),
                            _ => None,
                        }
                    }
                    Err(e) => {
                        self.complain(format!("No se puede cargar «{name}»: {e}."));
                        None
                    }
                }
            }
            ObjectPick::FolderModel(i) => {
                let fm = self.folder_objects.as_ref()?.models.get(i)?.clone();
                let name = fm
                    .model
                    .object_type(fm.object_type)
                    .map(|t| t.name.clone())
                    .unwrap_or_default();
                let source = fm
                    .path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let mesh = match archisim_mesh::read_file(&fm.path, Default::default()) {
                    Ok(m) => m,
                    Err(e) => {
                        self.complain(format!("No se puede leer «{source}»: {e}."));
                        return None;
                    }
                };
                match self
                    .ed
                    .import_mesh_with(mesh, &name, &source, fm.kind, &fm.options)
                {
                    Ok(r) => {
                        self.say(format!(
                            "«{name}» (modelo 3D) cargado de la biblioteca en el proyecto."
                        ));
                        Some(r.object_type)
                    }
                    Err(e) => {
                        self.complain(format!("No se puede cargar «{name}»: {e}."));
                        None
                    }
                }
            }
            ObjectPick::Library(name) => match self.ed.library_object_type(name) {
                Ok(t) => {
                    self.say(format!("«{name}» cargado de la biblioteca en el proyecto."));
                    Some(t)
                }
                Err(e) => {
                    self.complain(format!("No se puede cargar «{name}»: {e}."));
                    None
                }
            },
        }
    }
}

/// A card of the gallery: the picture on white, the name under it and its
/// folder in grey; a thin line only when hovered or chosen.
fn gallery_card(
    ui: &mut Ui,
    width: f32,
    height: f32,
    item: &Item,
    thumb: Option<Thumb>,
    selected: bool,
) -> egui::Response {
    let p = Palette::current(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
    let resp = resp
        .on_hover_text(format!("{}\n{}", item.name, item.note))
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let painter = ui.painter();
    let pic = egui::Rect::from_min_size(rect.min, Vec2::new(width, height - CARD_TEXT));
    painter.rect_filled(pic, egui::CornerRadius::same(8), egui::Color32::WHITE);
    if selected || resp.hovered() {
        painter.rect_stroke(
            pic,
            egui::CornerRadius::same(8),
            egui::Stroke::new(
                if selected { 1.5 } else { 1.0 },
                if selected { p.accent } else { p.muted },
            ),
            egui::StrokeKind::Inside,
        );
    } else {
        painter.rect_stroke(
            pic,
            egui::CornerRadius::same(8),
            egui::Stroke::new(1.0, p.line),
            egui::StrokeKind::Inside,
        );
    }
    match thumb {
        Some(t) => {
            let size = t.fit(pic.size() - Vec2::splat(14.0));
            painter.image(
                t.tex,
                egui::Rect::from_center_size(pic.center(), size),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        None => {
            // Still to come: a faint square where it will be.
            painter.rect_filled(
                egui::Rect::from_center_size(pic.center(), Vec2::splat(18.0)),
                egui::CornerRadius::same(3),
                p.line,
            );
        }
    }
    let text = |s: &str, font: egui::FontId, color: egui::Color32, top: f32| {
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping {
                max_width: width - 2.0,
                max_rows: 1,
                break_anywhere: true,
                overflow_character: Some('…'),
            },
            ..egui::text::LayoutJob::single_section(
                s.to_owned(),
                egui::TextFormat::simple(font, color),
            )
        };
        let g = painter.layout_job(job);
        painter.galley(egui::pos2(rect.left() + 1.0, top), g, color);
    };
    text(
        &item.name,
        crate::app::widgets::strong_font(11.5),
        if selected { p.accent } else { p.text },
        pic.bottom() + 5.0,
    );
    let sub = if item.folder.is_empty() {
        item.category
    } else {
        item.folder.as_str()
    };
    text(
        sub,
        egui::FontId::proportional(10.0),
        p.muted,
        pic.bottom() + 20.0,
    );
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_ignores_accents_and_takes_every_word() {
        assert_eq!(plain("Sofá Árbol"), "sofa arbol");
        let item = Item {
            pick: ObjectPick::Library("Sofá de 3 plazas"),
            own_plan: false,
            name: "Sofá de 3 plazas".into(),
            note: "2,10 × 0,90 · Sofá".into(),
            category: "Mobiliario",
            folder: "Sofás y sillones".into(),
            family: String::new(),
            src: Src::Catalogue("Sofá de 3 plazas"),
            thumb_key: String::new(),
        };
        let words = |q: &str| {
            plain(q)
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert!(matches(&item, &words("sofa")));
        assert!(matches(&item, &words("SOFA 3 mobiliario")));
        assert!(!matches(&item, &words("sofa cama")));
        assert!(matches(&item, &words("")));
    }
}
