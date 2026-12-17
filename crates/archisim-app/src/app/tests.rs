//! The whole window driven without a screen: mouse and keyboard events go
//! in, the model comes out. This is how an architect would draw, click by
//! click.

use super::*;
use crate::dim_tool::DimMode;
use archisim_core::SlabFunction;
use archisim_geom::{wall_geometry, EndCut};
use eframe::egui::{Event, Modifiers, PointerButton, RawInput};

/// The test window: a common laptop screen, with room for the toolbox,
/// the properties, the navigator and the drawing.
const SCREEN: (f32, f32) = (1600.0, 1000.0);

struct Harness {
    ctx: egui::Context,
    app: ArchiSimApp,
    time: f64,
    pos: Pos2,
    modifiers: Modifiers,
    events: Vec<Event>,
}

impl Harness {
    fn new(ed: Editor) -> Self {
        crate::view3d::gpu_tests::ci_notes();
        let mut h = Self {
            ctx: egui::Context::default(),
            app: ArchiSimApp::new(ed),
            time: 0.0,
            pos: Pos2::new(640.0, 400.0),
            modifiers: Modifiers::NONE,
            events: Vec::new(),
        };
        // The drawing tests were written with ArchiCAD's keys (M, F… at
        // once); the AutoCAD command line has its own tests.
        h.app.keys_autocad = false;
        h.app.keys_revit = false;
        h.frame();
        h.frame();
        h
    }

    fn frame(&mut self) {
        // The keys typed on the keypad, as `raw_input_hook` does.
        let mut events = std::mem::take(&mut self.app.keypad_queue);
        events.append(&mut self.events);
        self.events = events;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(SCREEN.0, SCREEN.1),
            )),
            time: Some(self.time),
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        let app = &mut self.app;
        let mut output = crate::profile::time("todo el fotograma", || {
            self.ctx.run_ui(input, |ui| {
                crate::profile::time("show", || app.show(ui));
                app.touch_overlays(ui.ctx());
            })
        });
        output.textures_delta.clear();
        self.time += 0.05;
    }

    /// A frame `seconds` later (for what happens now and then: looking at
    /// the shared folder of a team).
    fn frame_after(&mut self, seconds: f64) {
        self.time += seconds;
        self.frame();
    }

    fn screen(&self, p: Point2) -> Pos2 {
        self.app.view.to_screen(self.app.canvas, p)
    }

    fn move_to(&mut self, p: Point2) {
        self.pos = self.screen(p);
        self.events.push(Event::PointerMoved(self.pos));
        self.frame();
    }

    fn button(&mut self, button: PointerButton, pressed: bool) {
        self.events.push(Event::PointerButton {
            pos: self.pos,
            button,
            pressed,
            modifiers: self.modifiers,
        });
        self.frame();
    }

    fn click_at(&mut self, p: Point2) {
        self.move_to(p);
        self.button(PointerButton::Primary, true);
        self.button(PointerButton::Primary, false);
        // Never mistaken for a double click.
        self.time += 1.0;
        self.frame();
    }

    /// A click at a point of the screen (a label, an arrow).
    fn click_screen(&mut self, pos: Pos2) {
        self.pos = pos;
        self.events.push(Event::PointerMoved(pos));
        self.frame();
        self.button(PointerButton::Primary, true);
        self.button(PointerButton::Primary, false);
        self.time += 1.0;
        self.frame();
    }

    fn drag(&mut self, from: Point2, to: Point2) {
        self.move_to(from);
        self.button(PointerButton::Primary, true);
        for i in 1..=5 {
            let t = i as f64 / 5.0;
            self.move_to(from + (to - from) * t);
        }
        self.button(PointerButton::Primary, false);
        self.frame();
    }

    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.events.push(Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: self.modifiers,
            });
        }
        self.frame();
    }

    fn type_text(&mut self, text: &str) {
        self.events.push(Event::Text(text.into()));
        self.frame();
    }

    fn set_modifiers(&mut self, m: Modifiers) {
        self.modifiers = m;
        self.events.push(Event::ModifiersChanged(m));
        self.frame();
    }

    fn model(&self) -> &Model {
        self.app.ed.model()
    }
}

fn p(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

/// Draws a 12 × 9 m house outline with the wall tool, like the demo house:
/// clockwise along the exterior faces, the north wall by typing its length.
fn draw_outline(h: &mut Harness) {
    h.type_text("m");
    h.key(Key::M);
    assert_eq!(h.app.tool, Tool::Wall);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(0.0, 9.0));
    // North wall: cursor roughly east, Shift for a straight line, 12 m typed.
    h.set_modifiers(Modifiers::SHIFT);
    h.move_to(p(5.0, 9.3));
    h.type_text("12000");
    assert_eq!(h.app.wall_tool.typed, "12000");
    h.key(Key::Enter);
    h.set_modifiers(Modifiers::NONE);
    h.click_at(p(12.0, 0.0));
    // Back on the first point: the outline closes and the chain ends.
    h.click_at(p(0.002, -0.003));
}

/// Inside the outline drawn by [`draw_outline`]: a ground slab by its four
/// exterior corners, a door in the south façade and a window in the north
/// one.
fn furnish(h: &mut Harness) {
    h.key(Key::Escape);
    h.type_text("f");
    assert_eq!(h.app.tool, Tool::Slab);
    for c in [p(0.0, 0.0), p(0.0, 9.0), p(12.0, 9.0), p(12.0, 0.0)] {
        // A little off: the corners snap.
        h.click_at(c + Point2::new(0.03, -0.02));
    }
    h.click_at(p(0.02, 0.01));
    assert!(!h.app.slab_tool.is_drawing(), "{:?}", h.app.message);

    // Door: on the south façade (drawn east → west), cursor on the room side.
    h.type_text("p");
    assert_eq!(h.app.tool, Tool::Door);
    h.click_at(p(3.0, 0.2));
    // Window: on the north façade, 3 m from the west corner.
    h.type_text("v");
    assert_eq!(h.app.tool, Tool::Window);
    h.click_at(p(3.0, 8.8));
}

/// W10: the drawing over the whole window, the bars and palettes floating
/// on it. The view is fitted where the cards leave it free, a wall is drawn
/// there as always, and the pointer over a card is not over the plan.
/// W6: the start screen is a window of its own, with its sections; each
/// draws, and Esc leaves it for the program.
#[test]
fn the_start_screen_is_a_window_of_its_own() {
    let mut h = Harness::new(Editor::new_project());
    h.app.start.open = true;
    for s in [
        start_ui::StartSection::Home,
        start_ui::StartSection::Templates,
        start_ui::StartSection::Learn,
        start_ui::StartSection::Families,
        start_ui::StartSection::Questions,
        start_ui::StartSection::News,
    ] {
        h.app.start.section = s;
        h.frame();
        assert!(h.app.start.open);
    }
    h.key(Key::Escape);
    h.frame();
    assert!(!h.app.start.open);
    assert!(guides::GUIDES.iter().all(|g| !g.what.is_empty()));
}

/// W9: several projects open at once. Opening another keeps the first in
/// its tab; a wall and its door copied in one are pasted in the other with
/// their types, and the first comes back with its views as they were.
#[test]
fn projects_open_side_by_side_and_paste_into_each_other() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let walls = h.model().walls().count();
    assert_eq!(walls, 4);
    let first_name = h.model().project_name.clone();
    // A second project: the first stays open.
    h.app.run_pending(Pending::New);
    h.frame();
    assert_eq!(h.app.projects.len(), 2);
    assert_eq!(h.model().walls().count(), 0);
    let second = h.app.project_here();
    // Back to the first; copy one wall.
    h.app.switch_project(1 - second);
    h.frame();
    assert_eq!(h.model().project_name, first_name);
    assert_eq!(h.model().walls().count(), 4);
    let w = h.model().walls().next().unwrap().id;
    let wall_type = h.model().wall(w).unwrap().wall_type;
    let type_name = h.model().wall_type(wall_type).unwrap().name.clone();
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.app.copy_selection(false);
    // Pasted in the second, where it was, with its type.
    h.app.switch_project(second);
    h.frame();
    h.app.paste_at(None);
    h.frame();
    let m = h.model();
    assert_eq!(m.walls().count(), 1);
    let pasted = m.walls().next().unwrap();
    assert_eq!(m.wall_type(pasted.wall_type).unwrap().name, type_name);
    assert_eq!(h.app.ed.selection.len(), 1);
    // Closing it (it has changes: it asks) leaves the first one shown.
    h.app.close_project(h.app.project_here());
    assert!(matches!(h.app.pending, Some(Pending::CloseProject)));
    h.app.run_pending(Pending::CloseProject);
    h.app.pending = None;
    assert_eq!(h.app.projects.len(), 1);
    assert_eq!(h.model().walls().count(), 4);
}

/// What is not a building's (2D lines, dimensions, pipes, roads) also goes
/// from one open project to another, with its materials; and a project in
/// team stays shared while another one is shown.
#[test]
fn drawings_services_and_roads_go_to_another_project() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let (line, run, road, dim) = {
        let m = &mut h.app.ed;
        let line = m
            .transact("Línea", |m| {
                m.add_draft(archisim_core::NewDraft {
                    view: archisim_core::ViewRef::Level(level),
                    layer: archisim_core::LAYER_ZERO,
                    shape: archisim_core::Shape::Line {
                        a: p(0.0, 0.0),
                        b: p(3.0, 0.0),
                    },
                    color: None,
                    weight: None,
                    line: None,
                })
            })
            .unwrap();
        let run = m
            .transact("Tubería", |m| {
                m.add_run(archisim_core::NewRun {
                    level,
                    system: archisim_core::ServiceSystem::ColdWater,
                    path: vec![p(0.0, 1.0), p(4.0, 1.0)],
                    elevation: 0.3,
                    width: 0.025,
                    height: 0.025,
                    slope: 0.0,
                })
            })
            .unwrap();
        let asphalt = m.model().materials().next().unwrap().id;
        let road = m
            .transact("Calle", |m| {
                m.add_road(archisim_core::NewRoad {
                    name: "Calle".into(),
                    level,
                    axis: vec![p(0.0, 10.0), p(30.0, 10.0)],
                    section: archisim_core::RoadSection::default(),
                    top_offset: 0.0,
                    profile: Vec::new(),
                    changes: Vec::new(),
                    pavement: asphalt,
                    kerb_material: asphalt,
                    sidewalk_material: asphalt,
                })
            })
            .unwrap();
        let dim = m
            .transact("Cota", |m| {
                m.add_dimension(archisim_core::NewDimension {
                    level,
                    points: vec![p(0.0, 0.0), p(3.0, 0.0)],
                    direction: p(1.0, 0.0),
                    position: p(0.0, -1.0),
                    section: None,
                })
            })
            .unwrap();
        (line, run, road, dim)
    };
    let pavement = h.model().road(road).unwrap().pavement;
    let pavement_name = h.model().material(pavement).unwrap().name.clone();
    h.app.ed.selection = [
        Element::Draft(line),
        Element::Run(run),
        Element::Road(road),
        Element::Dimension(dim),
    ]
    .into_iter()
    .collect();
    h.app.copy_selection(false);
    // The first, shared in a team folder.
    let dir = std::env::temp_dir().join(format!("archisim-equipo-pegar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    h.app.start_team(&dir, "Antonio", true);
    assert!(h.app.team.is_some());
    let shared = h.app.project_here();
    // A second project: the first stays open, and shared.
    h.app.run_pending(Pending::New);
    h.frame();
    assert!(h.app.team.is_none());
    let second = h.app.project_here();
    h.app.paste_at(Some(p(100.0, 50.0)));
    h.frame();
    let m = h.model();
    assert_eq!(m.drafts().count(), 1, "the line");
    assert_eq!(m.runs().count(), 1);
    assert_eq!(m.roads().count(), 1);
    assert_eq!(m.dimensions().count(), 1);
    assert_eq!(h.app.ed.selection.len(), 4);
    // Moved with them, round the point asked for.
    let pasted = m.roads().next().unwrap();
    assert!(pasted.axis[0].x > 70.0, "{:?}", pasted.axis);
    assert_eq!(m.material(pasted.pavement).unwrap().name, pavement_name);
    // Back to the first: still in its team.
    h.app.switch_project(shared);
    h.frame();
    assert!(h.app.team.is_some(), "the first is still shared");
    h.app.switch_project(second);
    h.frame();
    assert!(h.app.team.is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn floating_panels_leave_the_drawing_whole() {
    let mut h = Harness::new(Editor::new_project());
    h.app.prefs.floating_panels = true;
    h.app.fit_requested = true;
    for _ in 0..4 {
        h.frame();
    }
    let free = h.app.free_area.expect("the cards leave a part free");
    let canvas = h.app.canvas;
    assert_eq!(canvas.width(), SCREEN.0, "the plan takes the whole window");
    assert!(free.width() > 300.0 && free.height() > 200.0, "{free:?}");
    assert!(free.min.x > canvas.min.x + 200.0 && free.max.x < canvas.max.x - 200.0);
    // The model is framed in the free part.
    let c = h.screen(p(5.0, 5.0));
    assert!(free.contains(c), "{c:?} outside {free:?}");
    draw_outline(&mut h);
    assert_eq!(h.model().walls().count(), 4);
    // Over the navigator, on the right, the plan has no cursor.
    h.pos = Pos2::new(SCREEN.0 - 60.0, 500.0);
    h.events.push(Event::PointerMoved(h.pos));
    h.frame();
    h.frame();
    assert!(h.app.cursor.is_none(), "{:?}", h.app.cursor);
    // Side by side again: nothing floats.
    h.app.prefs.floating_panels = false;
    h.frame();
    assert!(h.app.free_area.is_none());
}

#[test]
fn slab_door_and_window_tools() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    let m = h.model();
    let slab = m.slabs().next().expect("a slab");
    assert_eq!(slab.area(), 108.0);
    assert_eq!(
        m.slab_type(slab.slab_type).unwrap().function,
        SlabFunction::BaseSlab
    );
    let (doors, windows): (Vec<_>, Vec<_>) = m
        .openings()
        .partition(|o| m.opening_type(o.opening_type).unwrap().is_door());
    assert_eq!((doors.len(), windows.len()), (1, 1), "{:?}", h.app.message);
    let door = doors[0];
    let south = m.walls().nth(3).unwrap();
    assert_eq!(door.wall, south.id);
    // The south wall runs from x = 12 to x = 0: 3 m from the west corner is
    // 9 m from its start.
    assert!((door.along - 9.0).abs() < 1e-9, "{}", door.along);
    assert_eq!((door.sill, door.opens_to), (0.0, WallSide::Interior));
    let window = windows[0];
    assert_eq!(window.wall, m.walls().nth(1).unwrap().id);
    assert!((window.along - 3.0).abs() < 1e-9);
    assert_eq!(window.sill, 0.9);
    assert_eq!(h.app.ed.undo_label(), Some("Colocar ventana"));

    // A second window on top of the first is refused and explained.
    let before = h.model().openings().count();
    h.click_at(p(3.2, 8.8));
    assert_eq!(h.model().openings().count(), before);
    let msg = h.app.message.clone().unwrap();
    assert!(msg.error && msg.text.contains("solaparía"), "{msg:?}");

    // Escape goes back to the arrow.
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
}

/// The gallery of types keeps its width while it is open (with folders,
/// its tiles once widened it at every frame, without end).
#[test]
fn type_gallery_keeps_its_width() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let wall = h.model().walls().next().unwrap().id;
    h.app.ed.selection.insert(Element::Wall(wall));
    h.frame();
    h.frame();
    let button: Rect = h
        .ctx
        .data(|d| d.get_temp(egui::Id::unique("test-type-button")))
        .expect("the type card is shown");
    h.click_screen(button.center());
    let width = |h: &Harness| -> f32 {
        h.ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::unique("test-type-gallery")))
            .expect("the gallery is open")
            .width()
    };
    h.frame();
    let first = width(&h);
    for _ in 0..30 {
        h.frame();
    }
    let last = width(&h);
    assert!((last - first).abs() < 1.0, "{first} → {last}");
    assert!(last < SCREEN.0 / 2.0, "{last}");
}

/// Windows centred on the free stretch of a façade, from its end and
/// spread out with equal piers, chosen on the tool's bar; the spread ones
/// go in one step to undo.
#[test]
fn windows_centred_from_an_end_and_spread() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("v");
    assert_eq!(h.app.tool, Tool::Window);
    let names: Vec<_> = h.app.method_states().into_iter().map(|m| m.0).collect();
    assert_eq!(
        names,
        ["Libre", "Por el centro", "Desde un extremo", "Repartidas"]
    );
    // North façade: x 0 to 12 on its outer face; inside it runs clear
    // between the side walls' inner faces.
    let north = h.model().walls().nth(1).unwrap().id;
    let t = h
        .model()
        .wall_type(h.model().wall(north).unwrap().wall_type)
        .unwrap()
        .thickness();
    h.app.choose_method("Por el centro");
    h.frame();
    h.click_at(p(2.0, 8.8));
    let o = h.model().openings().last().unwrap().clone();
    assert!((o.along - 6.0).abs() < 1e-3, "{}", o.along);
    // From the end: its jamb at 30 cm from the inner face of the east
    // wall (the end nearest the cursor).
    h.app.choose_method("Desde un extremo");
    h.frame();
    h.click_at(p(11.0, 8.8));
    let o = h.model().openings().last().unwrap().clone();
    let w = h.model().opening_type(o.opening_type).unwrap().width;
    assert!(
        (o.along - (12.0 - t - 0.3 - w / 2.0)).abs() < 1e-3,
        "{}",
        o.along
    );
    // Three spread on the south façade, in one step.
    h.app.choose_method("Repartidas");
    h.app.place_count = 3;
    h.app.window_settings.place = crate::opening_tool::OpeningPlace::Spread(3);
    let before = h.model().openings().count();
    h.frame();
    h.click_at(p(6.0, 0.2));
    assert_eq!(
        h.model().openings().count(),
        before + 3,
        "{:?}",
        h.app.message
    );
    let south = h.model().walls().nth(3).unwrap().id;
    let mut alongs: Vec<f64> = h.model().openings_in_wall(south).map(|o| o.along).collect();
    alongs.sort_by(f64::total_cmp);
    // Equal piers: the middle one in the middle.
    assert!((alongs[1] - 6.0).abs() < 1e-3, "{alongs:?}");
    assert!((alongs[0] + alongs[2] - 12.0).abs() < 2e-3, "{alongs:?}");
    assert_eq!(h.app.ed.undo_label(), Some("Colocar 3 ventanas repartidas"));
    h.app.ed.undo();
    assert_eq!(h.model().openings().count(), before);
}

#[test]
fn slab_outline_with_typed_lengths_and_escape() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("f");
    h.click_at(p(0.0, 0.0));
    h.set_modifiers(Modifiers::SHIFT);
    h.move_to(p(2.0, 0.1));
    h.type_text("4000");
    h.key(Key::Enter);
    h.move_to(p(4.1, 2.0));
    h.type_text("3000");
    h.key(Key::Enter);
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(h.app.slab_tool.corners().len(), 3);
    // A wrong corner, taken back with Escape.
    h.click_at(p(7.0, 7.0));
    h.key(Key::Escape);
    assert_eq!(h.app.slab_tool.corners().len(), 3);
    h.click_at(p(0.0, 3.0));
    // Enter closes it.
    h.key(Key::Enter);
    let m = h.model();
    assert_eq!(m.slabs().count(), 1, "{:?}", h.app.message);
    assert_eq!(m.slabs().next().unwrap().area(), 12.0);
}

#[test]
fn draws_a_closed_outline_with_mitred_corners() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let m = h.model();
    let walls: Vec<_> = m.walls().cloned().collect();
    assert_eq!(walls.len(), 4, "{:?}", h.app.message);
    let corners = [p(0.0, 0.0), p(0.0, 9.0), p(12.0, 9.0), p(12.0, 0.0)];
    for (i, w) in walls.iter().enumerate() {
        assert!(
            w.start.approx_eq(corners[i]),
            "wall {i} starts at {:?}",
            w.start
        );
        assert!(
            w.end.approx_eq(corners[(i + 1) % 4]),
            "wall {i} ends at {:?}",
            w.end
        );
        assert_eq!(w.reference, ReferenceLine::ExteriorFace);
        assert_eq!(w.height, 3.0);
        // Every corner is joined with a mitre at both ends.
        let g = wall_geometry(m, w.id).unwrap();
        assert!(matches!(g.start_cut, EndCut::Along(_)));
        assert!(matches!(g.end_cut, EndCut::Along(_)));
    }
    // Coordinates are exact, not 11.99999.
    assert_eq!(walls[1].end, p(12.0, 9.0));
    assert!(!h.app.wall_tool.is_drawing());
    assert_eq!(h.app.ed.undo_label(), Some("Crear muro"));
    assert!(h.app.ed.is_modified());
}

#[test]
fn partitions_snap_to_wall_faces_and_selection_edits() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let partition = h
        .model()
        .wall_types()
        .find(|t| t.name.starts_with("Tabique"))
        .unwrap()
        .id;
    h.app.wall_settings.wall_type = partition;
    h.app.wall_settings.reference = ReferenceLine::Center;
    // Near the interior faces of the south and north walls (26.5 cm in).
    h.click_at(p(6.0, 0.29));
    h.click_at(p(6.0, 8.71));
    h.key(Key::Escape);
    assert!(!h.app.wall_tool.is_drawing());
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);

    let m = h.model();
    let w = m.walls().last().unwrap().clone();
    assert_eq!(w.wall_type, partition);
    assert!((w.start.y - 0.265).abs() < 1e-9, "{:?}", w.start);
    assert!((w.end.y - 8.735).abs() < 1e-9, "{:?}", w.end);

    // Click on it, delete it, undo.
    h.click_at(p(6.02, 4.5));
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Wall(w.id)]
    );
    h.key(Key::Delete);
    assert!(h.model().wall(w.id).is_none());
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);
    assert!(h.model().wall(w.id).is_some());

    // A selection window around the whole house takes the five walls.
    h.drag(p(-1.0, -1.0), p(13.0, 10.0));
    assert_eq!(h.app.ed.selection.len(), 5);
    // Changing the height of all of them is one step.
    let walls: Vec<_> = h.model().walls().map(|w| w.id).collect();
    h.app.ed.set_walls_height(&walls, 2.8).unwrap();
    assert!(h.model().walls().all(|w| w.height == 2.8));
    h.frame();
}

#[test]
fn view_navigation_and_unsaved_changes() {
    let mut h = Harness::new(Editor::new_project());
    let zoom = h.app.view.zoom;
    h.move_to(p(3.0, 3.0));
    h.events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: Vec2::new(0.0, 120.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    for _ in 0..10 {
        h.frame();
    }
    assert!(h.app.view.zoom > zoom, "the wheel zooms in");
    // The point under the cursor stays put.
    let under = h.app.view.to_model(h.app.canvas, h.pos);
    assert!(under.distance(p(3.0, 3.0)) < 0.05, "{under:?}");

    // Ctrl+N on a modified project opens the new one beside it (W9): the
    // first stays open in its tab, with its changes.
    draw_outline(&mut h);
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::N);
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(h.app.pending, None);
    assert_eq!(h.model().walls().count(), 0);
    assert!(!h.app.ed.is_modified());
    assert_eq!(h.app.projects.len(), 2);
    // Closing the modified one asks.
    let first = 1 - h.app.project_here();
    h.app.close_project(first);
    assert_eq!(h.app.pending, Some(Pending::CloseProject));
    assert_eq!(h.model().walls().count(), 4);
}

/// Draws the outline, saves it, opens it again and exports the IFC. With
/// `ARCHISIM_TEST_OUT` set, leaves `sesion.archisim` and `sesion.ifc` there
/// for IfcOpenShell to validate.
#[test]
fn drawn_project_saves_and_exports() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.app.ed.rename_project("Sesión de prueba").unwrap();
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-app-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    let path = h.app.ed.save(Some(&dir.join("sesion.archisim"))).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.model(), h.model());
    reopened
        .export_ifc(&dir.join("sesion.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("sesion.ifc")).unwrap();
    assert_eq!(ifc.matches("IFCWALL(").count(), 4);
    assert_eq!(ifc.matches("IFCSLAB(").count(), 1);
    assert_eq!(ifc.matches("IFCDOOR(").count(), 1);
    assert_eq!(ifc.matches("IFCWINDOW(").count(), 1);
    assert!(ifc.contains("Fachada doble hoja 26,5"));
    // The plan drawn on screen is up to date and not empty.
    h.frame();
    assert!(h.app.plan.shown().is_some());

    // Importing that IFC gives back the same building, as a new project
    // that still has to be saved.
    let mut h2 = Harness::new(Editor::new_project());
    h2.app.import_path(&dir.join("sesion.ifc"));
    h2.frame();
    let diffs = archisim_ifc::differences(reopened.model(), h2.model());
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
    assert!(h2.app.ed.is_modified());
    assert_eq!(h2.app.ed.display_name(), "sesion.ifc (importado)");
    assert!(h2.app.import_report.is_some());
    assert!(!h2.app.message.as_ref().unwrap().error);
}

/// An IFC written by another program, imported from the File menu path:
/// the report window opens, and the tools get the ArchiSim types when the
/// file has none of some kind.
#[test]
fn imports_an_ifc_file_from_another_program() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../archisim-ifc/tests/fixtures/ifcopenshell_ifc2x3_mm.ifc");
    let mut h = Harness::new(Editor::new_project());
    h.app.import_path(&fixture);
    h.frame();
    assert_eq!(h.model().walls().count(), 5);
    assert_eq!(h.model().project_name, "Casa de prueba");
    let report = h.app.import_report.clone().unwrap();
    assert!(report.contains("pilares"), "{report}");
    // The file brings door, window, wall and slab types: no template.
    assert!(!report.contains("plantilla"), "{report}");
    assert!(h
        .model()
        .wall_types()
        .all(|t| !t.name.starts_with("Fachada doble")));
    // Closing the report.
    h.app.import_report = None;
    h.frame();
    // A file that is not IFC is refused with a message.
    let bad = std::env::temp_dir().join(format!("archisim-no-ifc-{}.ifc", std::process::id()));
    std::fs::write(&bad, "esto no es un IFC").unwrap();
    h.app.import_path(&bad);
    assert!(h.app.message.as_ref().unwrap().error);
    assert_eq!(h.model().walls().count(), 5, "the project stays as it was");
    let _ = std::fs::remove_file(bad);
}

/// Runs `length_field` alone through a few frames of keyboard input and
/// returns what it reported in each.
fn drive_length_field(steps: Vec<Vec<Event>>) -> Vec<Option<f64>> {
    let ctx = egui::Context::default();
    let id = Id::unique("test-length");
    let mut out = Vec::new();
    for (i, events) in std::iter::once(Vec::new()).chain(steps).enumerate() {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 200.0))),
            time: Some(i as f64 * 0.1),
            events,
            ..Default::default()
        };
        let mut got = None;
        let mut o = ctx.run_ui(input, |ui| {
            if i == 0 {
                ui.memory_mut(|m| m.request_focus(id));
            }
            got = length_field(ui, id, 3.0, 80.0);
        });
        o.textures_delta.clear();
        out.push(got);
    }
    out
}

fn key_event(key: Key) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .collect()
}

#[test]
fn length_fields_commit_on_enter_and_cancel_on_escape() {
    let erase: Vec<Event> = (0..4).flat_map(|_| key_event(Key::Backspace)).collect();
    let typed = |t: &str| vec![Event::Text(t.into())];
    // Nothing is reported while typing; Enter reports the value once.
    let got = drive_length_field(vec![
        Vec::new(),
        erase.clone(),
        typed("2,7m"),
        key_event(Key::Enter),
        Vec::new(),
    ]);
    assert_eq!(got, vec![None, None, None, None, Some(2.7), None]);
    // Escape throws the typing away.
    let got = drive_length_field(vec![
        Vec::new(),
        erase,
        typed("2500"),
        key_event(Key::Escape),
        Vec::new(),
    ]);
    assert!(got.iter().all(Option::is_none), "{got:?}");
}

#[test]
fn the_3d_view_shows_the_model_and_selects_by_clicking() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    // With the arrow (a tool would draw in the 3D view).
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.key(Key::F3);
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    h.frame();
    h.frame();
    let v = &h.app.v3d;
    assert!(!v.fit_requested, "framed on first sight");
    // Click on the top of the north wall, seen from the default view.
    let size = v.canvas.size();
    let vp = v.camera.view_proj(size.x / size.y);
    let target = glam::Vec3::new(6.0, 9.0 - 0.13, 3.0);
    let ndc = vp.project_point3(target);
    let pos = v.canvas.min + Vec2::new((ndc.x + 1.0) / 2.0 * size.x, (1.0 - ndc.y) / 2.0 * size.y);
    let north = h.model().walls().nth(1).unwrap().id;
    h.pos = pos;
    h.events.push(Event::PointerMoved(pos));
    h.frame();
    h.button(PointerButton::Primary, true);
    h.button(PointerButton::Primary, false);
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Wall(north)]
    );
    // The right button held turns the camera; nothing moves and the
    // selection stays.
    let yaw = h.app.v3d.camera.yaw;
    let before = h.model().wall(north).unwrap().start;
    h.button(PointerButton::Secondary, true);
    for i in 1..=5 {
        h.pos = pos + Vec2::new(20.0 * i as f32, 0.0);
        h.events.push(Event::PointerMoved(h.pos));
        h.frame();
    }
    h.button(PointerButton::Secondary, false);
    assert!(h.app.v3d.camera.yaw < yaw, "turned");
    assert_eq!(h.app.ed.selection.len(), 1);
    assert_eq!(h.model().wall(north).unwrap().start, before);
    assert!(
        h.app.context_menu.is_none(),
        "a held right button is no click"
    );
    // A single right click on it opens its menu; Escape closes it.
    let size = h.app.v3d.canvas.size();
    let vp = h.app.v3d.camera.view_proj(size.x / size.y);
    let ndc = vp.project_point3(target);
    let pos = h.app.v3d.canvas.min
        + Vec2::new((ndc.x + 1.0) / 2.0 * size.x, (1.0 - ndc.y) / 2.0 * size.y);
    h.pos = pos;
    h.events.push(Event::PointerMoved(pos));
    h.frame();
    h.button(PointerButton::Secondary, true);
    h.button(PointerButton::Secondary, false);
    h.frame();
    assert_eq!(
        h.app.context_menu.as_ref().and_then(|m| m.element),
        Some(Element::Wall(north))
    );
    h.key(Key::Escape);
    assert!(h.app.context_menu.is_none());
    // The left button dragged on it moves it over its plane.
    h.time += 1.0;
    h.button(PointerButton::Primary, true);
    for i in 1..=6 {
        h.pos = pos + Vec2::new(0.0, 6.0 * i as f32);
        h.events.push(Event::PointerMoved(h.pos));
        h.frame();
    }
    h.button(PointerButton::Primary, false);
    h.frame();
    let after = h.model().wall(north).unwrap().start;
    assert!(after.distance(before) > 0.05, "{before:?} {after:?}");
    h.app.ed.undo();
    assert_eq!(h.model().wall(north).unwrap().start, before);
    // From an empty corner, a window of selection: from left to right it
    // takes what is wholly inside (the whole view: everything).
    let canvas = h.app.v3d.canvas;
    h.app.ed.selection.clear();
    h.pos = canvas.min + Vec2::new(2.0, 2.0);
    h.events.push(Event::PointerMoved(h.pos));
    h.frame();
    if h.app.element_at_3d(canvas, h.pos).is_none() {
        h.button(PointerButton::Primary, true);
        for i in 1..=6 {
            h.pos = canvas.min
                + (canvas.size() - Vec2::splat(4.0)) * (i as f32 / 6.0)
                + Vec2::splat(2.0);
            h.events.push(Event::PointerMoved(h.pos));
            h.frame();
        }
        h.button(PointerButton::Primary, false);
        h.frame();
        assert!(h.app.ed.selection.len() >= 2, "{:?}", h.app.ed.selection);
        h.app.ed.selection = [Element::Wall(north)].into_iter().collect();
    }
    // Supr deletes from the 3D view too; a tool key takes the tool there
    // (it draws in the 3D view, R14).
    h.key(Key::Delete);
    assert!(h.model().wall(north).is_none());
    h.type_text("m");
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    assert_eq!(h.app.tool, Tool::Wall);
}

/// Presses the left button at `from`, moves to `to` in a few steps (so it
/// counts as a drag) and leaves the button down.
fn press_and_move(h: &mut Harness, from: Point2, to: Point2) {
    h.move_to(from);
    h.button(PointerButton::Primary, true);
    for i in 1..=4 {
        let t = i as f64 / 4.0;
        h.move_to(from + (to - from) * t);
    }
}

#[test]
fn moves_copies_and_stretches_with_the_mouse() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    let walls: Vec<_> = h.model().walls().map(|w| w.id).collect();
    let (west, north, east) = (walls[0], walls[1], walls[2]);
    let close = |a: Point2, b: Point2| a.distance(b) < 1e-6;

    // Select the north façade and drag it 1000 mm north, typed, with Shift
    // for a straight move.
    h.click_at(p(6.0, 8.87));
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Wall(north)]
    );
    h.set_modifiers(Modifiers::SHIFT);
    press_and_move(&mut h, p(6.0, 8.87), p(6.05, 9.6));
    assert!(h.app.drag.is_some(), "dragging the selected wall");
    h.type_text("1000");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let m = h.model();
    assert!(
        close(m.wall(north).unwrap().start, p(0.0, 10.0)),
        "{:?} {:?}",
        m.wall(north).unwrap(),
        h.app.message
    );
    // The west and east façades followed: the corners are still closed.
    assert!(close(m.wall(west).unwrap().end, p(0.0, 10.0)));
    assert!(close(m.wall(east).unwrap().start, p(12.0, 10.0)));
    // The window went with its wall.
    assert_eq!(h.app.ed.undo_label(), Some("Mover"));
    assert_eq!(h.app.ed.selection.len(), 1);

    // Ctrl + drag copies it (with its window) 3000 mm further north.
    let (walls_before, openings_before) = (m.walls().count(), m.openings().count());
    h.set_modifiers(Modifiers::COMMAND | Modifiers::SHIFT);
    press_and_move(&mut h, p(6.0, 9.87), p(6.0, 11.0));
    h.type_text("3000");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let m = h.model();
    assert_eq!(m.walls().count(), walls_before + 1, "{:?}", h.app.message);
    assert_eq!(m.openings().count(), openings_before + 1);
    assert_eq!(h.app.ed.undo_label(), Some("Copiar"));
    // The copy is selected and lies 3 m north of the original.
    let copy = match h
        .app
        .ed
        .selection
        .iter()
        .find(|e| matches!(e, Element::Wall(_)))
    {
        Some(Element::Wall(id)) => *id,
        _ => panic!("the copy is selected"),
    };
    assert!(close(m.wall(copy).unwrap().start, p(0.0, 13.0)));
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);

    // Stretch: select the east façade and pull its north end (the corner
    // at (12, 10)) 2000 mm east. Alone it would leave the north wall where
    // it is; with Ctrl the corner goes, and the north wall stretches too.
    h.key(Key::Escape);
    h.click_at(p(11.87, 5.0));
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Wall(east)]
    );
    h.set_modifiers(Modifiers::SHIFT | Modifiers::COMMAND);
    press_and_move(&mut h, p(12.0, 10.0), p(13.0, 10.02));
    assert!(
        matches!(
            h.app.drag.as_ref().map(|d| d.grip),
            Some(Grip::WallEnd { .. })
        ),
        "grabbed by the end"
    );
    h.type_text("2000");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let m = h.model();
    assert!(
        close(m.wall(east).unwrap().start, p(14.0, 10.0)),
        "{:?}",
        h.app.message
    );
    assert!(close(m.wall(north).unwrap().end, p(14.0, 10.0)));
    assert_eq!(h.app.ed.undo_label(), Some("Estirar muro"));

    // Escape cancels a drag: nothing changes.
    let before = h.model().clone();
    press_and_move(&mut h, p(14.0, 10.0), p(15.0, 11.0));
    assert!(h.app.drag.is_some());
    h.key(Key::Escape);
    h.button(PointerButton::Primary, false);
    assert_eq!(h.model(), &before);

    // Slab: select it by its edge and move the south edge 500 mm south by
    // dragging the diamond in its middle.
    h.key(Key::Escape);
    let slab = h.model().slabs().next().unwrap().id;
    h.app.ed.selection = [Element::Slab(slab)].into_iter().collect();
    h.frame();
    h.set_modifiers(Modifiers::SHIFT);
    // Clear of the south wall's points, which are taken from 18 points.
    press_and_move(&mut h, p(6.0, 0.0), p(6.0, -0.8));
    assert!(matches!(
        h.app.drag.as_ref().map(|d| d.grip),
        Some(Grip::SlabEdge { .. })
    ));
    h.type_text("500");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let s = h.model().slab(slab).unwrap();
    assert!(
        s.outline
            .iter()
            .filter(|q| (q.y + 0.5).abs() < 1e-6)
            .count()
            == 2,
        "{:?} {:?}",
        s.outline,
        h.app.message
    );
    assert_eq!(h.app.ed.undo_label(), Some("Desplazar arista de forjado"));

    // A drag outside the selection is still a selection window.
    h.app.ed.selection.clear();
    h.drag(p(-1.0, -1.0), p(1.0, 11.0));
    assert!(h.app.drag.is_none());
    assert_eq!(h.app.ed.selection.len(), 1, "the west wall");

    // The edited house still exports; with `ARCHISIM_TEST_OUT` set it is
    // left there as `edicion.ifc` for IfcOpenShell to validate.
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-drag-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    h.app
        .ed
        .export_ifc(&dir.join("edicion.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("edicion.ifc")).unwrap();
    assert_eq!(ifc.matches("IFCWALL(").count(), 4);
    assert_eq!(ifc.matches("IFCWINDOW(").count(), 1);
}

#[test]
fn magic_wand_slabs() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("f");
    assert_eq!(h.app.tool, Tool::Slab);
    // The whole building at its exterior faces.
    h.app.slab_settings.wand = true;
    h.app.slab_settings.contour = Contour::ExteriorFace;
    h.click_at(p(6.0, 4.5));
    let m = h.model();
    assert_eq!(m.slabs().count(), 1, "{:?}", h.app.message);
    assert!((m.slabs().last().unwrap().area() - 108.0).abs() < 1e-9);
    assert!(h.app.message.as_ref().unwrap().text.contains("varita"));
    // The room inside the 26,5 cm façades.
    h.app.slab_settings.contour = Contour::InteriorFace;
    h.click_at(p(6.0, 4.5));
    let inner = (12.0 - 0.53) * (9.0 - 0.53);
    assert!((h.model().slabs().last().unwrap().area() - inner).abs() < 1e-6);
    // Clicking on a wall explains why not.
    let count = h.model().slabs().count();
    h.click_at(p(0.1, 4.5));
    assert_eq!(h.model().slabs().count(), count);
    assert!(h.app.message.as_ref().unwrap().error);
    // In polygon mode, Space + click uses the wand too.
    h.app.slab_settings.wand = false;
    h.app.slab_settings.contour = Contour::WallAxis;
    h.events.push(Event::Key {
        key: Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.frame();
    h.click_at(p(6.0, 4.5));
    h.key(Key::Space);
    let axis = (12.0 - 0.265) * (9.0 - 0.265);
    assert_eq!(h.model().slabs().count(), count + 1, "{:?}", h.app.message);
    assert!((h.model().slabs().last().unwrap().area() - axis).abs() < 1e-6);
    assert!(!h.app.slab_tool.is_drawing());
}

#[test]
fn dimensions_and_level_marks_with_the_mouse() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.key(Key::Escape);
    h.type_text("c");
    assert_eq!(h.app.tool, Tool::Dimension);

    // Linear chain along the south façade: three corners and points
    // snapped, Enter, then the line 1 m below.
    h.click_at(p(0.01, 0.02));
    h.click_at(p(6.0, -0.02));
    h.click_at(p(11.98, 0.01));
    h.key(Key::Enter);
    assert!(h.app.dim_tool.is_placing());
    h.click_at(p(6.0, -1.0));
    let m = h.model();
    assert_eq!(m.dimensions().count(), 1, "{:?}", h.app.message);
    let d = m.dimensions().next().unwrap().clone();
    assert_eq!(d.direction, p(1.0, 0.0));
    let total: f64 = d.values().iter().sum();
    assert!((total - 12.0).abs() < 1e-9, "{:?}", d.values());
    assert_eq!(h.app.ed.undo_label(), Some("Acotar"));

    // The openings of the north façade, from outside.
    h.app.dim_settings.mode = DimMode::WallOpenings;
    h.click_at(p(6.0, 9.05));
    assert!(h.app.dim_tool.is_placing(), "{:?}", h.app.message);
    h.click_at(p(6.0, 10.0));
    let chain = h.model().dimensions().last().unwrap().clone();
    // Both ends of the façade and the jambs of the window.
    assert_eq!(chain.points.len(), 4, "{:?}", chain.points);

    // A level mark on the slab.
    h.app.dim_settings.mode = DimMode::LevelMark;
    h.click_at(p(4.0, 4.0));
    assert_eq!(h.model().elevation_marks().count(), 1);
    assert!(h.app.message.as_ref().unwrap().text.contains("±0,00"));

    // The plan draws them.
    let svg = archisim_plan::render_plan(h.model(), h.app.ed.level, &Default::default());
    assert_eq!(svg.matches("class=\"dimension\"").count(), 2);
    assert_eq!(svg.matches("class=\"level-mark\"").count(), 1);

    // Select the first dimension by clicking on its line and move the line.
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.click_at(p(3.0, -0.97));
    let id = d.id;
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Dimension(id)]
    );
    h.set_modifiers(Modifiers::SHIFT);
    press_and_move(&mut h, p(3.0, -0.97), p(3.0, -1.6));
    h.type_text("500");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let moved = h.model().dimension(id).unwrap();
    assert!((moved.line_offset() - d.line_offset() + 0.5).abs() < 1e-6);
    assert_eq!(moved.points, d.points);
    // Delete it.
    h.key(Key::Delete);
    assert!(h.model().dimension(id).is_none());
}

#[test]
fn levels_are_managed_from_the_dialog() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let ground = h.app.ed.level;
    let before = h.model().levels().len();
    // Add a floor above: it becomes the active level.
    let first = h.app.ed.add_level("Planta primera", 3.2).unwrap();
    assert_eq!(h.app.ed.level, first);
    assert_eq!(h.model().levels().len(), before + 1);
    h.app.show_levels = true;
    h.frame();
    h.app.ed.rename_level(first, "Planta 1ª").unwrap();
    h.app.ed.set_level_elevation(first, 3.3).unwrap();
    assert_eq!(h.model().level(first).unwrap().elevation, 3.3);
    // Deleting the ground floor with walls asks first.
    h.app.level_to_delete = Some(ground);
    h.frame();
    assert!(h.app.level_to_delete.is_some(), "waits for an answer");
    h.app.level_to_delete = None;
    h.app.ed.remove_level(ground).unwrap();
    assert_eq!(h.model().walls().count(), 0);
    assert_eq!(h.app.ed.undo_label(), Some("Borrar planta"));
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(h.model().walls().count(), 4);
    // The new floor still exports as a storey.
    let dir = std::env::temp_dir().join(format!("archisim-levels-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    h.app
        .ed
        .export_ifc(&dir.join("plantas.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("plantas.ifc")).unwrap();
    assert!(ifc.contains("Planta 1"), "storey name");
    let _ = std::fs::remove_dir_all(dir);
}

/// The types and materials dialog on the drawn house: every tab is drawn
/// with its preview, types are duplicated and edited, the walls follow,
/// what does not fit is refused, and the result saves and exports. Its IFC
/// goes to `ARCHISIM_TEST_OUT` like the session of `drawn_project_saves_and_exports`.
#[test]
fn drawn_project_with_edited_types() {
    use super::types_ui::Action;
    use archisim_core::{CutPattern, LayerFunction};

    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.key(Key::Escape);
    let wall = h.model().walls().next().unwrap().clone();
    let facade = h.model().wall_type(wall.wall_type).unwrap().clone();

    // «Editar tipo…» from the wall's properties opens the dialog on it.
    h.app.edit_type(TypesTab::Walls, facade.id.0);
    assert!(h.app.types.open);
    for tab in [
        TypesTab::Walls,
        TypesTab::Slabs,
        TypesTab::Doors,
        TypesTab::Windows,
        TypesTab::Materials,
    ] {
        h.app.types.tab = tab;
        // Every preview the list offers is drawn: plan, section, elevation
        // and 3D (without a graphics card, a notice in its place).
        for (view, _, _) in super::types_ui::views(tab) {
            h.app.types.view = *view;
            h.frame();
            h.frame();
            let shown = h.app.types.shown.clone();
            let prefix = match view {
                super::types_ui::PreviewView::Plan => "plan:",
                super::types_ui::PreviewView::Section => "section:",
                super::types_ui::PreviewView::Elevation => "elevation:",
                super::types_ui::PreviewView::ThreeD => "3d:",
            };
            assert!(shown.starts_with(prefix), "{tab:?} {view:?}: {shown}");
            let opening = matches!(tab, TypesTab::Doors | TypesTab::Windows);
            assert_eq!(shown.contains("ot:"), opening, "{tab:?} {view:?}");
        }
    }

    // Duplicate the façade, thicken its insulation to 8 cm and use it.
    h.app.apply_type_action(Action::DuplicateWall(facade.id));
    let copy = h.app.types.wall.unwrap();
    assert_ne!(copy, facade.id);
    let mut layers = facade.layers.clone();
    let insulation = layers
        .iter()
        .position(|l| l.function == LayerFunction::Insulation)
        .unwrap();
    layers[insulation].thickness = 0.08;
    h.app.apply_type_action(Action::EditWall(
        copy,
        "Fachada doble hoja 29,5".into(),
        facade.function,
        layers,
    ));
    let walls: Vec<_> = h.model().walls().map(|w| w.id).collect();
    h.app.ed.set_walls_type(&walls, copy).unwrap();
    assert!((h.model().wall_type(copy).unwrap().thickness() - 0.295).abs() < 1e-9);
    h.app.types.tab = TypesTab::Walls;
    h.frame();

    // A layer in a new material, hatched like concrete.
    let brick = facade.layers[1].material;
    h.app.apply_type_action(Action::DuplicateMaterial(brick));
    let new_mat = h.app.types.material.unwrap();
    h.app.apply_type_action(Action::EditMaterial(
        new_mat,
        "Bloque de hormigón".into(),
        "block".into(),
        [190, 190, 185],
        CutPattern::Cross,
    ));
    let mut layers = h.model().wall_type(copy).unwrap().layers.clone();
    layers[1].material = new_mat;
    h.app.apply_type_action(Action::EditWall(
        copy,
        "Fachada doble hoja 29,5".into(),
        facade.function,
        layers,
    ));
    assert_eq!(
        h.model().material_users(new_mat),
        vec!["Fachada doble hoja 29,5".to_string()]
    );
    // In use: refused, and the dialog says why.
    h.app.apply_type_action(Action::RemoveMaterial(new_mat));
    assert!(h.app.message.as_ref().unwrap().error);
    assert!(h.model().material(new_mat).is_some());

    // The placed door's type: 10 cm wider fits; a 40 cm deep frame does not.
    let door = h
        .model()
        .openings()
        .find(|o| h.model().opening_type(o.opening_type).unwrap().is_door())
        .unwrap()
        .clone();
    let dt = h.model().opening_type(door.opening_type).unwrap().clone();
    h.app.apply_type_action(Action::EditOpeningValue(
        dt.id,
        "width".into(),
        archisim_core::Value::Number(dt.width + 0.1),
    ));
    assert!(
        !h.app.message.as_ref().unwrap().error,
        "{:?}",
        h.app.message
    );
    assert!((h.model().opening_type(dt.id).unwrap().width - dt.width - 0.1).abs() < 1e-9);
    assert_eq!(h.model().opening(door.id).unwrap().along, door.along);
    h.app.apply_type_action(Action::EditOpeningValue(
        dt.id,
        "frame_depth".into(),
        archisim_core::Value::Number(0.4),
    ));
    assert!(h.app.message.as_ref().unwrap().text.contains("marco"));
    assert_eq!(
        h.model().opening_type(dt.id).unwrap().frame_depth,
        dt.frame_depth
    );

    // The wall tool uses the copy; undoing back past the duplicate makes it
    // fall back to an existing type.
    h.app.wall_settings.wall_type = copy;
    let saved_model = h.model().clone();
    let mut redo = 0;
    while h.model().wall_type(copy).is_some() {
        h.app.ed.undo();
        redo += 1;
    }
    h.frame();
    assert!(h.model().wall_type(h.app.wall_settings.wall_type).is_some());
    for _ in 0..redo {
        h.app.ed.redo();
    }
    assert_eq!(h.model(), &saved_model);

    // Save, reopen, export: the IFC carries the new type and material, and
    // imports back the same.
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-types-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    let path = h.app.ed.save(Some(&dir.join("tipos.archisim"))).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.model(), h.model());
    reopened
        .export_ifc(&dir.join("tipos.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("tipos.ifc")).unwrap();
    assert!(ifc.contains("Fachada doble hoja 29,5"));
    assert!(ifc.contains("Bloque de hormig"));
    assert!(ifc.contains("0.295"), "wall width in the IFC");
    let mut h2 = Harness::new(Editor::new_project());
    h2.app.import_path(&dir.join("tipos.ifc"));
    let diffs = archisim_ifc::differences(reopened.model(), h2.model());
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
}

/// A file dropped on the window, as the windowing system hands it over.
#[derive(Debug)]
struct TestDrop(PathBuf);

impl egui::DroppedFile for TestDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Files dropped on the window (and, on macOS, opened from the Finder) are
/// opened like from the File menu: a project replaces the open one, an IFC
/// is imported, anything else is refused, and unsaved changes ask first.
#[test]
fn opens_files_dropped_on_the_window() {
    let dir = std::env::temp_dir().join(format!("archisim-drop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut demo = Editor::new_project();
    demo.rename_project("Soltado").unwrap();
    let project = demo.save(Some(&dir.join("soltado.archisim"))).unwrap();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../archisim-ifc/tests/fixtures/ifcopenshell_ifc2x3_mm.ifc");

    let mut h = Harness::new(Editor::new_project());
    let drop = |h: &mut Harness, path: PathBuf| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(SCREEN.0, SCREEN.1),
            )),
            time: Some(h.time),
            dropped_files: vec![std::sync::Arc::new(TestDrop(path))],
            ..Default::default()
        };
        let app = &mut h.app;
        let mut output = h.ctx.run_ui(input, |ui| app.show(ui));
        output.textures_delta.clear();
        h.time += 0.05;
    };
    drop(&mut h, project.clone());
    assert_eq!(h.model().project_name, "Soltado");
    drop(&mut h, fixture.clone());
    assert!(h.app.import_report.is_some());
    assert!(h.model().walls().count() > 0);
    // A PDF is not opened.
    drop(&mut h, dir.join("plano.pdf"));
    assert!(h.app.message.as_ref().unwrap().error);
    // With changes, the project stays open in its tab (W9) and the file
    // opens beside it.
    h.app.ed.rename_project("Con cambios").unwrap();
    drop(&mut h, project);
    assert!(h.app.pending.is_none());
    assert_eq!(h.model().project_name, "Soltado");
    assert!(h
        .app
        .projects
        .iter()
        .flatten()
        .any(|p| p.ed.model().project_name == "Con cambios"));
    let _ = std::fs::remove_dir_all(dir);
}

/// Views open in tabs, each with its own level, framing and scale; F2 and
/// F3 go to the plan and the 3D view; a level added opens in a tab of its
/// own and closes with it.
#[test]
fn view_tabs_keep_their_level_framing_and_scale() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let ground = h.app.ed.level;
    assert_eq!(h.app.tabs.len(), 1);
    // The plan is drawn at the scale of its tab.
    h.frame();
    assert_eq!(h.app.plan.shown().unwrap().0.scale, 50.0);
    h.app.set_scale(100.0);
    h.frame();
    assert_eq!(h.app.plan.shown().unwrap().0.scale, 100.0);
    assert_eq!(h.app.tabs[0].kind, TabKind::Plan(ground));

    // A level added becomes current, in a new tab beside.
    let first = h.app.ed.add_level("Planta primera", 3.0).unwrap();
    h.frame();
    assert_eq!(h.app.tabs.len(), 2);
    assert_eq!(h.app.tabs[h.app.active_tab].kind, TabKind::Plan(first));
    assert_eq!(h.app.ed.level, first);
    assert_eq!(h.app.plan_scale, 50.0, "a new tab starts at 1:50");
    h.app.view.center = Point2::new(40.0, 40.0);

    // Back to the ground floor: its own framing and scale.
    h.app.activate_tab(0);
    h.frame();
    assert_eq!(h.app.ed.level, ground);
    assert_eq!(h.app.plan_scale, 100.0);
    assert_ne!(h.app.view.center, Point2::new(40.0, 40.0));
    h.app.activate_tab(1);
    assert_eq!(h.app.view.center, Point2::new(40.0, 40.0));
    assert_eq!(h.app.ed.level, first);

    // F3 opens the 3D view in a tab; F2 goes back to the last plan.
    h.key(Key::F3);
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    assert_eq!(h.app.tabs.len(), 3);
    h.key(Key::F2);
    assert_eq!(h.app.mode, ViewMode::Plan);
    assert_eq!(h.app.ed.level, first);
    // A tool key from the 3D view draws there (R14).
    h.key(Key::F3);
    h.type_text("m");
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Wall));
    h.key(Key::Escape);
    h.key(Key::F2);
    // Ctrl+Tab goes round the tabs.
    let before = h.app.active_tab;
    h.set_modifiers(Modifiers::CTRL);
    h.key(Key::Tab);
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(h.app.active_tab, (before + 1) % 3);

    // Closing the 3D tab; the last tab cannot be closed.
    let three_d = h
        .app
        .tabs
        .iter()
        .position(|t| t.kind == TabKind::ThreeD)
        .unwrap();
    h.app.close_tab(three_d);
    h.frame();
    assert_eq!(h.app.tabs.len(), 2);
    assert_eq!(h.app.mode, ViewMode::Plan);

    // Deleting the first floor closes its tab and shows the ground floor.
    h.app.activate_tab(
        h.app
            .tabs
            .iter()
            .position(|t| t.kind == TabKind::Plan(first))
            .unwrap(),
    );
    h.app.ed.remove_level(first).unwrap();
    h.frame();
    assert_eq!(h.app.tabs.len(), 1);
    assert_eq!(h.app.ed.level, ground);
    assert_eq!(h.app.plan_scale, 100.0);
    h.app.close_tab(0);
    assert_eq!(h.app.tabs.len(), 1, "the last tab stays");
    // Drawing still works where the canvas is now.
    assert_eq!(h.model().walls().count(), 4);
}

/// Keys and tiles of the toolbox: N is the level mark, C the dimension;
/// tools still to come say when they arrive and change nothing.
#[test]
fn toolbox_keys_and_tools_to_come() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("n");
    assert_eq!(h.app.tool, Tool::Dimension);
    assert_eq!(h.app.dim_settings.mode, DimMode::LevelMark);
    h.key(Key::Escape);
    h.type_text("c");
    assert_eq!(h.app.tool, Tool::Dimension);
    assert_eq!(h.app.dim_settings.mode, DimMode::Linear);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.app.pick(super::toolbox::Pick::Later("el punto 2.5"));
    assert_eq!(h.app.tool, Tool::Arrow);
    assert!(h.app.message.as_ref().unwrap().text.contains("2.5"));
    // The hidden properties and navigator still leave a working plan.
    h.app.show_properties = false;
    h.app.show_navigator = false;
    h.frame();
    h.frame();
    draw_outline(&mut h);
    assert_eq!(h.model().walls().count(), 4);
}

/// The disciplines: a tool key brings the discipline of its tool (M is
/// always the wall, I the column), the rail changes the tiles, and the
/// command search finds a tool by its name and takes it with Intro.
#[test]
fn disciplines_keys_and_command_search() {
    use super::toolbox::Discipline;
    let mut h = Harness::new(Editor::new_project());
    assert_eq!(h.app.discipline, Discipline::Architecture);
    h.type_text("i");
    assert_eq!(h.app.tool, Tool::Column);
    assert_eq!(h.app.discipline, Discipline::Structure);
    // The slab is in Structure too: it stays there.
    h.type_text("f");
    assert_eq!(h.app.tool, Tool::Slab);
    assert_eq!(h.app.discipline, Discipline::Structure);
    // The level mark is in the bottom bar, for every discipline: N keeps
    // the discipline (§12.2).
    h.type_text("n");
    assert_eq!(h.app.discipline, Discipline::Structure);
    h.key(Key::Escape);
    h.key(Key::Escape);
    // The search: Ctrl+Espacio, «viga», Intro.
    h.set_modifiers(Modifiers::CTRL);
    h.key(Key::Space);
    h.set_modifiers(Modifiers::NONE);
    assert!(h.app.command_search.is_some());
    h.frame();
    h.type_text("viga");
    assert_eq!(h.app.command_search.as_ref().unwrap().0, "viga");
    h.key(Key::Enter);
    assert!(h.app.command_search.is_none());
    assert_eq!(h.app.tool, Tool::Beam);
    assert_eq!(h.app.discipline, Discipline::Structure);
    // Orders that are not tiles are found too, and Esc closes the search
    // without taking anything.
    h.key(Key::Escape);
    h.app.open_command_search();
    h.frame();
    h.type_text("zapata");
    h.key(Key::Escape);
    assert!(h.app.command_search.is_none());
    assert_eq!(h.app.tool, Tool::Arrow);
    // Every discipline draws its tiles; Properties keep working below.
    for d in Discipline::ALL {
        h.app.discipline = d;
        h.frame();
    }
    h.app.nav_tab = super::navigator::NavTab::Model;
    h.frame();
    h.app.discipline = Discipline::Architecture;
    draw_outline(&mut h);
    assert_eq!(h.model().walls().count(), 4);
}

/// The Maqueta never greys a discipline: entering it with Structure or
/// Services active, or taking a structure tool inside it, keeps the whole
/// building in colour (it has no control to change the discipline).
#[test]
fn the_maquette_is_never_greyed_by_discipline() {
    use super::toolbox::Discipline;
    use archisim_core::{DisciplineFocus, ElementDiscipline};
    let mut h = Harness::new(Editor::new_project());
    h.app.set_discipline(Discipline::Structure);
    assert_eq!(
        h.app.screen_focus(),
        DisciplineFocus::Only(ElementDiscipline::Structure)
    );
    h.app.set_maquette(true);
    h.frame();
    assert_eq!(h.app.screen_focus(), DisciplineFocus::None);
    h.app.set_discipline(Discipline::Services);
    h.frame();
    assert_eq!(h.app.screen_focus(), DisciplineFocus::None);
    // Back in Técnica, the discipline greys again.
    h.app.set_maquette(false);
    assert_eq!(
        h.app.screen_focus(),
        DisciplineFocus::Only(ElementDiscipline::Services)
    );
}

/// Working in Structure greys the rest of the plan; a discipline hidden
/// in the navigator leaves the views; one locked cannot be selected; an
/// element can be given another discipline in Properties.
#[test]
fn disciplines_grey_hide_and_lock() {
    use super::toolbox::Discipline;
    use archisim_core::{DisciplineFocus, ElementDiscipline};
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    assert_eq!(h.app.view_style.focus, DisciplineFocus::None);
    h.app.set_discipline(Discipline::Structure);
    h.frame();
    assert_eq!(
        h.app.view_style.focus,
        DisciplineFocus::Only(ElementDiscipline::Structure)
    );
    h.app.set_discipline(Discipline::Concept);
    assert_eq!(h.app.view_style.focus, DisciplineFocus::Volumes);
    h.app.set_discipline(Discipline::Architecture);
    assert_eq!(h.app.view_style.focus, DisciplineFocus::None);
    // Attenuation off: the discipline does not change the view.
    h.app.attenuate = false;
    h.app.set_discipline(Discipline::Structure);
    assert_eq!(h.app.view_style.focus, DisciplineFocus::None);
    h.app.attenuate = true;
    h.app.set_discipline(Discipline::Architecture);
    // The walls of the template's façade: architecture (brick), so the
    // eye of Architecture hides them in every tab.
    let w = h.model().walls().next().unwrap().id;
    assert_eq!(
        h.model().discipline(w.0),
        Some(ElementDiscipline::Architecture)
    );
    h.app
        .toggle_hidden_discipline(ElementDiscipline::Architecture);
    assert!(h
        .app
        .view_style
        .hidden_disciplines
        .contains(&ElementDiscipline::Architecture));
    h.frame();
    h.app
        .toggle_hidden_discipline(ElementDiscipline::Architecture);
    // Locked: a click selects nothing of it.
    h.app
        .locked_disciplines
        .insert(ElementDiscipline::Architecture);
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.frame();
    assert!(h.app.ed.selection.is_empty());
    h.app.locked_disciplines.clear();
    // By hand: a bearing brick wall.
    h.app
        .ed
        .set_discipline(&[w.0], Some(ElementDiscipline::Structure))
        .unwrap();
    assert_eq!(
        h.model().discipline(w.0),
        Some(ElementDiscipline::Structure)
    );
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.frame();
    h.app.ed.undo();
    assert_eq!(
        h.model().discipline(w.0),
        Some(ElementDiscipline::Architecture)
    );
}

/// The command line is hidden until an order is typed; the step of a
/// running order is in the contextual bar, and the bar's methods change
/// how the tool draws.
#[test]
fn command_line_hidden_and_contextual_bar() {
    let mut h = Harness::new(Editor::new_project());
    assert!(!h.app.command_line_shown());
    h.app.keys_autocad = true;
    h.type_text("l");
    assert_eq!(h.app.cmdline.buffer, "l", "written beside the cursor");
    assert!(!h.app.command_line_shown());
    h.key(Key::Enter);
    assert_eq!(h.app.tool, Tool::Cad);
    assert!(
        h.app.cad_prompt().is_some(),
        "its step is in the contextual bar"
    );
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.app.pin_command_line = true;
    assert!(h.app.command_line_shown());
    h.app.pin_command_line = false;
    h.app.keys_autocad = false;
    // Methods: the wall in a rectangle; the slab with the wand.
    h.type_text("m");
    h.app.choose_method("Rectángulo");
    assert_eq!(h.app.wall_tool.mode, crate::wall_tool::WallMode::Rectangle);
    let states = h.app.method_states();
    assert!(states.contains(&("Rectángulo", true, true)));
    // Spline and Elegir línea are there for walls; Polígono, faint.
    assert!(states.contains(&("Spline", true, false)));
    assert!(
        states.contains(&("Polígono", false, false)),
        "faint, not gone"
    );
    h.frame();
    h.type_text("f");
    h.app.choose_method("Varita");
    assert!(h.app.slab_settings.wand);
    h.app.choose_method("Polígono");
    assert!(!h.app.slab_settings.wand);
    h.frame();
    h.key(Key::Escape);
    // Nothing selected: «Modificar» in grey; a wall selected, its orders.
    h.type_text("m");
    h.app.choose_method("Recta");
    assert_eq!(
        h.app.wall_tool.mode,
        crate::wall_tool::WallMode::Chain,
        "Recta goes on in a chain while Cadena is on"
    );
    h.key(Key::Escape);
    draw_outline(&mut h);
    h.key(Key::Escape);
    let w = h.model().walls().next().unwrap().id;
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.frame();
    assert_eq!(
        super::context_bar::selection_label(&h.app.ed.selection),
        "Muro (1)"
    );
}

/// Snaps switched off in the bottom bar are not offered while drawing.
#[test]
fn snaps_follow_the_bottom_bar() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("m");
    h.move_to(p(0.04, 8.97));
    let kind = h.app.cursor.unwrap().kind;
    assert!(
        matches!(kind, SnapKind::Endpoint | SnapKind::Corner),
        "{kind:?}"
    );
    h.app.snap_filter.points = false;
    h.app.snap_filter.edges = false;
    h.app.snap_filter.midpoints = false;
    h.move_to(p(0.041, 8.971));
    assert_eq!(h.app.cursor.unwrap().kind, SnapKind::Free);
    // Without tracking, a point near the horizontal is not pulled onto it.
    h.app.snap_filter = SnapFilter::default();
    h.click_at(p(3.0, 3.0));
    h.move_to(p(8.0, 3.05));
    assert_eq!(h.app.cursor.unwrap().kind, SnapKind::Tracked);
    h.app.snap_filter.tracking = false;
    h.move_to(p(8.0, 3.051));
    assert_ne!(h.app.cursor.unwrap().kind, SnapKind::Tracked);
}

/// The properties palette draws every state: a tool, each kind of
/// element, several, nothing (the view, in plan and in 3D), in both
/// themes, and the type selector changes the type of the selection.
#[test]
fn properties_palette_shows_every_state() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.key(Key::Escape);
    // Annotations to show too.
    h.type_text("n");
    h.click_at(p(6.0, 4.0));
    h.key(Key::Escape);
    for dark in [false, true] {
        h.app.dark = dark;
        theme::apply(&h.ctx, dark);
        for key in ["m", "f", "p", "v", "c", "n"] {
            h.type_text(key);
            h.frame();
            h.key(Key::Escape);
        }
        // The type pictures of walls, slabs, doors and windows were drawn
        // (one per type of the template) and are kept.
        // (Types of the same layers share a picture: the façades of
        // brick in several bonds.)
        let walls: std::collections::HashSet<String> = h
            .model()
            .wall_types()
            .map(|t| format!("{:?}", t.layers))
            .collect();
        // Slab types too: a one-way floor draws as the solid one of its
        // layers. (Those of false ceilings are listed by the Techo tool.)
        let slabs: std::collections::HashSet<String> = h
            .model()
            .slab_types()
            .filter(|t| t.function != SlabFunction::Ceiling)
            .map(|t| format!("{:?}", t.layers))
            .collect();
        let types = walls.len() + slabs.len() + h.model().opening_types().count();
        assert!(h.app.thumbs.count() >= types, "{}", h.app.thumbs.count());
        let m = h.model();
        let all: Vec<Element> = crate::pick::elements_on_level(m, h.app.ed.level);
        for e in &all {
            h.app.ed.selection = [*e].into_iter().collect();
            h.frame();
        }
        h.app.ed.selection = all.iter().copied().collect();
        h.frame();
        let walls: Vec<Element> = all
            .iter()
            .copied()
            .filter(|e| matches!(e, Element::Wall(_)))
            .collect();
        h.app.ed.selection = walls.iter().copied().collect();
        h.frame();
        h.app.ed.selection.clear();
        h.frame();
        h.key(Key::F3);
        h.frame();
        h.key(Key::F2);
    }
    // Same-type selection from the palette's helper, as the button does.
    let west = Element::Wall(h.model().walls().next().unwrap().id);
    let t = crate::pick::type_of(h.model(), west).unwrap();
    assert_eq!(
        crate::pick::of_type_on_level(h.model(), h.app.ed.level, t).len(),
        4
    );
}

/// Walls drawn with "Planta superior" go up to the level above (free 3 m
/// when there is none) and follow it when its elevation changes; the
/// palette shows them; undo puts them back.
#[test]
fn walls_drawn_up_to_the_floor_above_follow_it() {
    use archisim_core::WallTop;
    let mut h = Harness::new(Editor::new_project());
    // A single level: nothing above, the walls get their own 3 m.
    draw_outline(&mut h);
    assert!(h
        .model()
        .walls()
        .all(|w| w.top == WallTop::Unconnected && w.height == 3.0));
    let ground = h.app.ed.level;
    let first = h.app.ed.add_level("Planta primera", 3.2).unwrap();
    h.frame();
    h.app.activate_tab(0);
    h.frame();
    assert_eq!(h.app.ed.level, ground);

    // Up to the floor above, 30 cm under it (the slab).
    h.app.wall_settings.top_offset = -0.3;
    h.key(Key::Escape);
    h.type_text("m");
    h.frame();
    h.click_at(p(3.0, 3.0));
    h.click_at(p(3.0, 6.0));
    h.key(Key::Escape);
    let w = h.model().walls().last().unwrap().clone();
    assert_eq!(
        w.top,
        WallTop::Level {
            level: first,
            offset: -0.3
        }
    );
    assert!((w.height - 2.9).abs() < 1e-9, "{}", w.height);

    // The floor above goes up 30 cm: the wall follows, the free ones not.
    h.app.ed.set_level_elevation(first, 3.5).unwrap();
    assert!((h.model().wall(w.id).unwrap().height - 3.2).abs() < 1e-9);
    assert_eq!(
        h.model().walls().filter(|x| x.height == 3.0).count(),
        4,
        "the outline keeps its own height"
    );
    // The palette shows the tied wall, alone and with the others.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Wall(w.id)].into_iter().collect();
    h.frame();
    h.app.ed.selection = h.model().walls().map(|w| Element::Wall(w.id)).collect();
    h.frame();
    // Freed, it keeps its height; undo ties it again.
    h.app
        .ed
        .set_walls_top(&[w.id], WallTop::Unconnected)
        .unwrap();
    assert!((h.model().wall(w.id).unwrap().height - 3.2).abs() < 1e-9);
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);
    assert!((h.model().wall(w.id).unwrap().height - 2.9).abs() < 1e-9);
}

/// Walls come out square without Shift, unless the cursor leaves the axis
/// clearly, and a partition drawn to a face ends square on it.
#[test]
fn walls_are_square_by_default() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    h.click_at(p(0.0, 0.0));
    // 4° off the horizontal: straight.
    h.move_to(p(4.0, 0.28));
    assert_eq!(h.app.cursor.unwrap().kind, SnapKind::Tracked);
    assert!(is_tracking_line(p(0.0, 0.0), h.app.cursor.unwrap().point));
    h.click_at(p(4.0, 0.28));
    // 2° off the vertical: straight.
    h.click_at(p(4.1, 3.0));
    // 37°: the wall follows the cursor (inclined on purpose).
    h.click_at(p(6.0, 4.5));
    h.key(Key::Escape);
    let ends: Vec<(Point2, Point2)> = h.model().walls().map(|w| (w.start, w.end)).collect();
    assert_eq!(
        ends,
        vec![
            (p(0.0, 0.0), p(4.0, 0.0)),
            (p(4.0, 0.0), p(4.0, 3.0)),
            (p(4.0, 3.0), p(6.0, 4.5)),
        ]
    );
    // The last wall drawn stays selected, with its temporary dimensions.
    let last = h.model().walls().last().unwrap().id;
    assert_eq!(
        h.app.ed.selection,
        [Element::Wall(last)].into_iter().collect()
    );
    assert!(!h.app.shown_temp_dims().is_empty());
}

/// Revit's temporary dimensions and flip controls on a door: click the
/// blue value, type, Enter; Space and the arrows turn it.
#[test]
fn temporary_dimensions_place_and_turn_a_door() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    // The window just placed is selected, with its dimensions.
    let window = h.model().openings().last().unwrap().id;
    assert_eq!(
        h.app.ed.selection,
        [Element::Opening(window)].into_iter().collect()
    );
    assert_eq!(h.app.shown_temp_dims().len(), 2);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    let door = h.model().openings().next().unwrap().id;
    h.app.ed.selection = [Element::Opening(door)].into_iter().collect();
    h.frame();
    let dims = h.app.shown_temp_dims();
    assert_eq!(dims.len(), 2, "{dims:?}");

    // Click the value of the first one and type 500.
    let label = h.app.temp_layout(h.app.canvas, &dims[0]).4;
    h.click_screen(label.center());
    assert!(h.app.temp_edit.is_some(), "{:?}", h.app.message);
    h.frame();
    h.type_text("500");
    h.key(Key::Enter);
    h.frame();
    assert!(h.app.temp_edit.is_none());
    let after = h.app.shown_temp_dims();
    assert!(
        after
            .iter()
            .any(|d| d.target == dims[0].target && (d.value - 0.5).abs() < 1e-9),
        "{after:?} {:?}",
        h.app.message
    );
    assert_eq!(h.app.ed.undo_label(), Some("Mover"));
    // Esc while typing leaves it as it was.
    let label = h.app.temp_layout(h.app.canvas, &after[1]).4;
    let before = h.model().clone();
    h.click_screen(label.center());
    h.frame();
    h.type_text("900");
    h.key(Key::Escape);
    h.frame();
    assert!(h.app.temp_edit.is_none());
    assert_eq!(h.model(), &before);
    assert!(
        h.app.ed.selection.contains(&Element::Opening(door)),
        "Esc closes the field only"
    );

    // Space: the hinges go to the other jamb, then the leaf to the other
    // side… four times round.
    let o = h.model().opening(door).unwrap().clone();
    h.key(Key::Space);
    let turned = h.model().opening(door).unwrap().clone();
    assert_eq!(
        (turned.opens_to, turned.hand),
        crate::flip::next(o.opens_to, o.hand)
    );
    for _ in 0..3 {
        h.key(Key::Space);
    }
    let back = h.model().opening(door).unwrap();
    assert_eq!((back.opens_to, back.hand), (o.opens_to, o.hand));

    // The arrows: across the wall and along it.
    let controls = h.app.flip_controls(h.app.canvas);
    assert_eq!(controls.len(), 2);
    let side = controls
        .iter()
        .find(|c| c.1 == temp_ui::FlipControl::Side)
        .unwrap()
        .0;
    h.click_screen(side);
    let flipped = h.model().opening(door).unwrap().clone();
    assert_ne!(flipped.opens_to, o.opens_to, "{:?}", h.app.message);
    assert_eq!(
        crate::flip::hinge_at_start(flipped.opens_to, flipped.hand),
        crate::flip::hinge_at_start(o.opens_to, o.hand),
        "the hinges stay on their jamb"
    );
    // Still selected: the arrows act again.
    assert!(h.app.ed.selection.contains(&Element::Opening(door)));
    let hand = h
        .app
        .flip_controls(h.app.canvas)
        .iter()
        .find(|c| c.1 == temp_ui::FlipControl::Hand)
        .unwrap()
        .0;
    h.click_screen(hand);
    assert_ne!(h.model().opening(door).unwrap().hand, flipped.hand);

    // A wall selected: Space flips it; its dimensions are its length and
    // the clear distance to the façade opposite.
    let west = h.model().walls().next().unwrap().clone();
    h.app.ed.selection = [Element::Wall(west.id)].into_iter().collect();
    h.frame();
    let dims = h.app.shown_temp_dims();
    assert!(
        dims.iter().any(|d| (d.value - 9.0).abs() < 1e-9),
        "{dims:?}"
    );
    h.key(Key::Space);
    assert_eq!(h.model().wall(west.id).unwrap().start, west.end);
}

/// A wall or slab goes to another level from its properties; the plan of
/// a level shows the walls of other levels its cut plane crosses, and the
/// level below in grey, which snaps.
#[test]
fn elements_change_level_and_other_levels_show() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    let ground = h.app.ed.level;
    let walls: Vec<_> = h.model().walls().map(|w| w.id).collect();
    let first = h.app.ed.add_level("Planta primera", 3.0).unwrap();
    h.frame();
    assert_eq!(h.app.ed.level, first);
    // The ground floor walls (3 m) end under the cut plane of the first
    // floor: they show as its reference, and their corners snap.
    assert_eq!(h.app.other_walls.len(), 4);
    h.type_text("m");
    h.move_to(p(0.03, 0.02));
    assert_eq!(h.app.cursor.unwrap().point, p(0.0, 0.0));
    h.key(Key::Escape);
    h.key(Key::Escape);
    // Without the reference, nothing of the ground floor.
    h.app.show_underlay = false;
    h.frame();
    assert!(h.app.other_walls.is_empty());
    // A ground-floor wall 5 m high is cut by the first floor's plane: it is
    // shown (and snaps) anyway.
    h.app.ed.set_walls_height(&walls[..1], 5.0).unwrap();
    h.frame();
    assert_eq!(h.app.other_walls, vec![walls[0]]);
    let svg = archisim_plan::render_plan(h.model(), first, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("<path"), "the cut wall is drawn");

    // Move the other three walls up to the first floor in one step.
    let three: Vec<Element> = walls[1..].iter().map(|w| Element::Wall(*w)).collect();
    h.app.ed.set_elements_level(&three, first).unwrap();
    assert_eq!(h.app.ed.undo_label(), Some("Cambiar de planta"));
    assert!(walls[1..]
        .iter()
        .all(|w| h.model().wall(*w).unwrap().level == first));
    assert_eq!(h.model().wall(walls[0]).unwrap().level, ground);
    // From the first floor, back down: they leave the selection.
    h.app.ed.selection = three.iter().copied().collect();
    let n = h.app.ed.set_elements_level(&three, ground).unwrap();
    assert_eq!(n, 3);
    assert!(h.app.ed.selection.is_empty());
    h.frame();
}

/// The geometry methods of the wall and slab tools, click by click: a
/// rectangle of walls, a circle, an arc, a rectangle by its typed size and
/// a rectangular slab; then a curved wall bent with its handle, and a door
/// in a curved wall. With `ARCHISIM_TEST_OUT` set, leaves
/// `modos.archisim` and `modos.ifc` there.
#[test]
fn construction_modes_by_clicks() {
    use crate::slab_tool::SlabMode;
    use crate::wall_tool::WallMode;
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    assert_eq!(h.app.tool, Tool::Wall);

    // Rectangle: two opposite corners, four walls closed at the corners.
    h.app.wall_tool.set_mode(WallMode::Rectangle);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(5.0, 4.0));
    assert_eq!(h.model().walls().count(), 4, "{:?}", h.app.message);
    assert_eq!(h.app.ed.undo_label(), Some("Crear muros"));
    assert!(!h.app.wall_tool.is_drawing());
    for w in h.model().walls() {
        let g = wall_geometry(h.model(), w.id).unwrap();
        assert!(g.start_cut.is_mitre() && g.end_cut.is_mitre());
    }
    let ring: Vec<Point2> = h.model().walls().map(|w| w.start).collect();
    assert!(archisim_core::signed_area(&ring) < 0.0, "clockwise");

    // Circle: centre and a point of the drawn line.
    h.app.wall_tool.set_mode(WallMode::Circle);
    h.click_at(p(9.0, 3.0));
    h.click_at(p(11.0, 3.0));
    let curved: Vec<archisim_core::Wall> = h
        .model()
        .walls()
        .filter(|w| w.is_curved())
        .cloned()
        .collect();
    assert_eq!(curved.len(), 2, "{:?}", h.app.message);
    for w in &curved {
        let a = w.arc().unwrap();
        assert!(a.centre.approx_eq(p(9.0, 3.0)));
        assert!((a.radius - 2.0).abs() < 1e-9);
    }
    let msg = h.app.message.clone().unwrap();
    assert!(msg.text.contains("radio 2000"), "{msg:?}");

    // Arc: start, end and a point it passes through; Escape ends it.
    h.app.wall_tool.set_mode(WallMode::Arc);
    h.click_at(p(0.0, 7.0));
    h.click_at(p(5.0, 7.0));
    h.click_at(p(2.5, 8.5));
    h.key(Key::Escape);
    let arc_wall = h
        .model()
        .walls()
        .find(|w| w.is_curved() && w.start.approx_eq(p(0.0, 7.0)))
        .cloned()
        .expect("the arc");
    assert!(arc_wall.midpoint().distance(p(2.5, 8.5)) < 1e-6);

    // Rectangle by its typed size, towards the cursor.
    h.app.wall_tool.set_mode(WallMode::Rectangle);
    h.click_at(p(6.5, 6.5));
    h.move_to(p(8.0, 8.0));
    h.type_text("3000x2000");
    h.key(Key::Enter);
    assert_eq!(h.model().walls().count(), 11, "{:?}", h.app.message);
    assert!(h
        .model()
        .walls()
        .any(|w| w.end.approx_eq(p(9.5, 8.5)) || w.start.approx_eq(p(9.5, 8.5))));

    // A rectangular slab on the first rectangle.
    h.key(Key::Escape);
    h.type_text("f");
    h.app.slab_tool.set_mode(SlabMode::Rectangle);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(5.0, 4.0));
    let slab = h.model().slabs().next().expect("a slab");
    assert!((slab.area() - 20.0).abs() < 1e-9);

    // Bending the arc with its handle at the middle.
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.click_at(p(2.5, 8.5));
    assert!(h.app.ed.selection.contains(&Element::Wall(arc_wall.id)));
    h.drag(p(2.5, 8.5), p(2.5, 9.5));
    let bent = h.model().wall(arc_wall.id).unwrap().clone();
    assert!(
        bent.midpoint().distance(p(2.5, 9.5)) < 0.02,
        "{:?} {:?}",
        bent.midpoint(),
        h.app.message
    );
    assert_eq!(h.app.ed.undo_label(), Some("Curvar muro"));
    assert_eq!((bent.start, bent.end), (arc_wall.start, arc_wall.end));

    // A door goes in a curved wall too, straight and square to the wall
    // at its centre.
    h.type_text("p");
    let before = h.model().openings().count();
    h.click_at(p(9.0, 5.0));
    assert_eq!(
        h.model().openings().count(),
        before + 1,
        "{:?}",
        h.app.message
    );
    let door = h
        .model()
        .openings()
        .find(|o| h.model().wall(o.wall).is_some_and(|w| w.is_curved()))
        .expect("a door in a curved wall")
        .clone();
    let g = archisim_geom::opening_geometry(h.model(), door.id).unwrap();
    let wall = h.model().wall(door.wall).unwrap();
    let arc = wall.arc().unwrap();
    // Its centre on the arc (moved in by half the sagitta), its frame
    // along the tangent there.
    let mid = (g.t0 + g.t1) / 2.0;
    let f = mid / arc.length();
    assert!((g.origin + g.u * mid).distance(arc.point(f, 0.0)) < 0.05);
    assert!((g.u.dot(arc.tangent(f)) - 1.0).abs() < 1e-9);
    h.key(Key::Escape);

    // Saved, opened and exported as it is; the IFC comes back the same.
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-modos-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    let path = h.app.ed.save(Some(&dir.join("modos.archisim"))).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.model(), h.model());
    reopened
        .export_ifc(&dir.join("modos.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("modos.ifc")).unwrap();
    assert_eq!(ifc.matches("IFCTRIMMEDCURVE(").count(), 3);
    let back = archisim_ifc::import_ifc(&ifc).unwrap();
    let diffs = archisim_ifc::differences(reopened.model(), &back.model);
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
    // The plan draws.
    h.frame();
    assert!(h.app.plan.shown().is_some());
}

/// A stair hole cut through a slab with the slab tool, the slab moved with
/// its hole, the hole closed again from Properties; and a void ("hueco")
/// placed with the window tool.
#[test]
fn slab_holes_and_voids_by_clicks() {
    use crate::slab_tool::SlabMode;
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("f");
    h.app.slab_tool.set_mode(SlabMode::Rectangle);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(12.0, 9.0));
    let slab = h.model().slabs().next().unwrap().id;
    // The hole: same tool, «Hueco» ticked.
    h.app.slab_settings.hole = true;
    h.click_at(p(2.0, 2.0));
    h.click_at(p(3.0, 5.0));
    let s = h.model().slab(slab).unwrap().clone();
    assert_eq!(s.holes.len(), 1, "{:?}", h.app.message);
    assert!((s.area() - (108.0 - 3.0)).abs() < 1e-9);
    assert_eq!(h.app.ed.undo_label(), Some("Hueco en forjado"));
    // Across the edge of the slab: refused.
    h.click_at(p(11.5, 2.0));
    h.click_at(p(12.5, 3.0));
    let msg = h.app.message.clone().unwrap();
    assert!(
        msg.error && msg.text.contains("dentro de un forjado"),
        "{msg:?}"
    );
    h.app.slab_settings.hole = false;
    h.key(Key::Escape);
    h.key(Key::Escape);
    // A click in the hole selects nothing; on the slab, the slab.
    h.click_at(p(2.5, 3.5));
    assert!(!h.app.ed.selection.contains(&Element::Slab(slab)));
    h.click_at(p(6.5, 7.0));
    assert!(h.app.ed.selection.contains(&Element::Slab(slab)));
    // Moving the slab takes its hole along.
    h.drag(p(6.5, 7.0), p(6.5, 8.0));
    let moved = h.model().slab(slab).unwrap().clone();
    assert!(
        (moved.holes[0][0].y - s.holes[0][0].y - 1.0).abs() < 1e-9,
        "{:?}",
        h.app.message
    );
    h.app.ed.undo();
    // Closing it again.
    h.app.ed.remove_slab_hole(slab, 0).unwrap();
    assert!(h.model().slab(slab).unwrap().holes.is_empty());

    // A void in the north façade, with the window tool.
    let void = h
        .model()
        .opening_types()
        .find(|t| t.is_void())
        .expect("the template has a void")
        .id;
    h.type_text("v");
    h.app.window_settings.opening_type = void;
    h.app.window_settings.sill = 0.0;
    h.click_at(p(6.0, 8.8));
    let o = h
        .model()
        .openings()
        .find(|o| o.opening_type == void)
        .cloned()
        .expect("a void");
    assert!((o.along - 6.0).abs() < 1e-9 && o.sill == 0.0, "{o:?}");
    // It exports as an opening alone, and comes back the same.
    let ifc = archisim_ifc::export_ifc(h.model(), &Default::default());
    assert!(ifc.contains("'ArchiSim_Void'"));
    let back = archisim_ifc::import_ifc(&ifc).unwrap();
    let diffs = archisim_ifc::differences(h.model(), &back.model);
    assert!(diffs.is_empty(), "{}", diffs.join("\n"));
}

/// Columns and beams with the mouse (2.5): `i` places columns that reach
/// the level above, `g` chains beams hanging from it; Space turns a
/// column; the type's section is edited in place; and they move, copy
/// and delete like the rest.
#[test]
fn column_and_beam_tools() {
    let mut ed = Editor::new_project();
    let pb = ed.level;
    ed.add_level("Planta 1", 3.0).unwrap();
    ed.level = pb;
    let mut h = Harness::new(ed);
    h.type_text("i");
    assert_eq!(h.app.tool, Tool::Column);
    h.click_at(p(0.0, 0.0));
    // Space turns the next one a quarter.
    h.key(Key::Space);
    h.click_at(p(5.0, 0.0));
    assert_eq!(h.model().columns().count(), 2, "{:?}", h.app.message);
    let cols: Vec<_> = h.model().columns().cloned().collect();
    // Snapped to the project origin, up to the floor above.
    assert_eq!(cols[0].position, p(0.0, 0.0));
    assert!((cols[0].height - 3.0).abs() < 1e-9);
    assert!((cols[1].rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);

    h.key(Key::Escape);
    h.type_text("g");
    assert_eq!(h.app.tool, Tool::Beam);
    // From centre to centre of the columns (they snap), then on.
    h.click_at(p(0.02, 0.01));
    h.click_at(p(4.99, -0.02));
    h.click_at(p(5.0, 4.0));
    h.key(Key::Escape);
    let m = h.model();
    assert_eq!(m.beams().count(), 2, "{:?}", h.app.message);
    let b = m.beams().next().unwrap();
    assert_eq!((b.start, b.end), (p(0.0, 0.0), p(5.0, 0.0)));
    // Drawn on the ground floor, it belongs to the floor it carries.
    assert_eq!(m.level(b.level).unwrap().name, "Planta 1");

    // Select the first column and move it 1 m north.
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    let first = cols[0].id;
    h.click_at(p(0.05, 0.05));
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Column(first)]
    );
    h.drag(p(0.05, 0.05), p(0.0, 1.0));
    assert_eq!(h.model().column(first).unwrap().position, p(0.0, 1.0));
    // Space turns it.
    h.key(Key::Space);
    assert!(h.model().column(first).unwrap().rotation.abs() > 1.0);
    // Delete.
    h.key(Key::Delete);
    assert_eq!(h.model().columns().count(), 1);
    // The plan draws the remaining column cut and the beams dashed.
    let svg = archisim_plan::render_plan(h.model(), pb, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("cut-column-"), "{svg}");
}

/// The witness end of a temporary dimension dragged to another point (the
/// project origin): the dimension measures to it, and typing a value
/// places the door from there.
#[test]
fn temporary_dimension_witness_dragged_to_the_origin() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    h.key(Key::Escape);
    let door = h.model().openings().next().unwrap().id;
    h.app.ed.selection = [Element::Opening(door)].into_iter().collect();
    h.frame();
    let dims = h.app.shown_temp_dims();
    // The one towards the west (x = 0).
    let d = *dims
        .iter()
        .find(|d| d.a.x < d.b.x)
        .expect("a dimension to the west");
    h.drag(d.a, p(0.0, 0.0));
    let after = h.app.shown_temp_dims();
    let moved = after.iter().find(|x| x.slot == d.slot).unwrap();
    assert!(moved.a.x.abs() < 1e-9, "{moved:?} {:?}", h.app.message);
    // Its own end to the door's centre.
    let o = h.model().opening(door).unwrap().clone();
    let w = h.model().wall(o.wall).unwrap().clone();
    let u = (w.end - w.start).normalized().unwrap();
    let mid = w.start + u * o.along;
    let own = Point2::new(mid.x, moved.b.y);
    h.drag(moved.b, own);
    let after = h.app.shown_temp_dims();
    let moved = *after.iter().find(|x| x.slot == d.slot).unwrap();
    assert!((moved.value - mid.x).abs() < 1e-6, "{moved:?}");
    // Type 2000: the door's centre 2 m from the origin.
    let label = h.app.temp_layout(h.app.canvas, &moved).4;
    h.click_screen(label.center());
    h.frame();
    h.type_text("2000");
    h.key(Key::Enter);
    h.frame();
    let o = h.model().opening(door).unwrap().clone();
    let w = h.model().wall(o.wall).unwrap().clone();
    let u = (w.end - w.start).normalized().unwrap();
    assert!(((w.start + u * o.along).x - 2.0).abs() < 1e-6);
}

/// Rooms (2.9): `z`, a click inside the outline makes the room with its
/// usable area; the next one gets the next number; clicking its stamp
/// selects it; its stamp can be dragged; and it is deleted like the rest.
#[test]
fn room_tool() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("z");
    assert_eq!(h.app.tool, Tool::Zone);
    h.click_at(p(6.0, 4.5));
    let m = h.model();
    assert_eq!(m.rooms().count(), 1, "{:?}", h.app.message);
    let s = m.rooms().next().unwrap().clone();
    assert!((s.area() - (12.0 - 0.53) * (9.0 - 0.53)).abs() < 1e-6);
    assert_eq!(s.number, "1");
    // A second one in the same room is refused.
    h.click_at(p(3.0, 3.0));
    assert_eq!(h.model().rooms().count(), 1);
    // By hand, a rectangle (a part of the room): number 2.
    h.app.room_settings.wand = false;
    h.app.zone_tool.set_mode(SlabMode::Rectangle);
    h.click_at(p(1.0, 1.0));
    h.click_at(p(4.0, 3.0));
    assert_eq!(h.model().rooms().count(), 2, "{:?}", h.app.message);
    assert!(h.model().rooms().any(|s| s.number == "2"));
    // Select the first by its stamp, drag the stamp.
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    let at = s.label;
    h.click_at(at);
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Room(s.id)]
    );
    h.drag(at, at + Point2::new(1.0, 1.0));
    let moved = h.model().room(s.id).unwrap().label;
    assert!(
        moved.distance(at + Point2::new(1.0, 1.0)) < 0.02,
        "{moved:?}"
    );
    h.key(Key::Delete);
    assert_eq!(h.model().rooms().count(), 1);
}

/// Phases of a refurbishment: walls drawn "as existing", one set to be
/// demolished in Properties, and the plan of each phase.
#[test]
fn phases_of_a_refurbishment() {
    let mut h = Harness::new(Editor::new_project());
    h.app.ed.set_draw_phase(archisim_core::Phase::Existing);
    draw_outline(&mut h);
    h.app.ed.set_draw_phase(archisim_core::Phase::New);
    let m = h.model();
    assert!(m
        .walls()
        .all(|w| m.phase(w.id.0) == archisim_core::Phase::Existing));
    // A new partition.
    h.key(Key::Escape);
    h.type_text("m");
    h.click_at(p(6.0, 0.265));
    h.click_at(p(6.0, 8.735));
    h.key(Key::Escape);
    h.key(Key::Escape);
    let partition = h.model().walls().last().unwrap().id;
    assert_eq!(h.model().phase(partition.0), archisim_core::Phase::New);
    // The north façade to be demolished.
    let north = h.model().walls().nth(1).unwrap().id;
    h.app.ed.selection = [Element::Wall(north)].into_iter().collect();
    assert_eq!(
        h.app
            .ed
            .set_phase(&[Element::Wall(north)], archisim_core::Phase::Demolished),
        Ok(1)
    );
    let level = h.app.ed.level;
    let plan = |view| {
        archisim_plan::render_plan(
            h.model(),
            level,
            &archisim_plan::PlanOptions {
                phase_view: view,
                ..Default::default()
            },
        )
    };
    use archisim_plan::phases::PhaseView;
    let yellow = "rgb(246,214,40)";
    let red = "rgb(222,74,60)";
    assert!(plan(PhaseView::Demolition).contains(yellow));
    assert!(!plan(PhaseView::Demolition).contains(red));
    assert!(plan(PhaseView::Proposed).contains(red));
    assert!(!plan(PhaseView::Proposed).contains(yellow));
    assert!(!plan(PhaseView::All).contains(red));
    // Undo keeps the drawing phase setting.
    h.app.ed.set_draw_phase(archisim_core::Phase::Existing);
    h.app.ed.undo();
    assert_eq!(h.app.ed.draw_phase(), archisim_core::Phase::Existing);
}

/// Sections and elevations: the section tool (S) draws a line with two
/// clicks; a double click on its mark opens its view in a tab, drawn from
/// the model; the elevations are made from the toolbox; deleting a section
/// closes its tab.
#[test]
fn sections_and_elevations() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("s");
    assert_eq!(h.app.tool, Tool::Section);
    h.click_at(p(-0.8, 4.0));
    h.click_at(p(12.8, 4.0));
    let m = h.model();
    assert_eq!(m.sections().count(), 1, "{:?}", h.app.message);
    let sec = m.sections().next().unwrap().clone();
    assert_eq!(sec.title(), "Sección A");
    assert_eq!(sec.looks(), Some(Point2::new(0.0, 1.0)));
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    // Its view: double click on the line.
    let on_line = p(3.0, 4.0);
    h.click_at(on_line);
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Section(sec.id)]
    );
    h.button(PointerButton::Primary, true);
    h.button(PointerButton::Primary, false);
    h.button(PointerButton::Primary, true);
    h.button(PointerButton::Primary, false);
    h.frame();
    assert_eq!(h.app.mode, ViewMode::Section);
    assert_eq!(h.app.active_section(), Some(sec.id));
    h.frame();
    assert!(h.app.section_cache.is_some(), "drawn");
    // Zoomed: the new picture is made aside, the old one shown meanwhile,
    // until it is ready.
    let rect = h.app.canvas;
    let saved = h.app.view;
    h.app.at_once = std::time::Duration::ZERO;
    let busy = |h: &Harness| {
        h.app
            .section_cache
            .as_ref()
            .is_some_and(|c| c.picture.busy())
    };
    h.app.view.zoom_at(rect, rect.center(), 1.3);
    h.frame();
    assert!(busy(&h), "drawn aside");
    for _ in 0..200 {
        if !busy(&h) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame();
    }
    assert!(!busy(&h), "the new picture arrived");
    // Moved a little: the picture made covers it, nothing is drawn.
    h.app.view.pan(egui::Vec2::new(40.0, 20.0));
    h.frame();
    assert!(!busy(&h), "within the margin");
    // The model changes: its drawing is worked out aside, the one before
    // shown meanwhile.
    let before = h.app.section_cache.as_ref().unwrap().revision;
    let w = h.app.ed.model().walls().next().unwrap().id;
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.key(Key::Delete);
    for _ in 0..300 {
        if h.app.section_cache.as_ref().unwrap().revision != before && !busy(&h) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame();
    }
    assert_ne!(h.app.section_cache.as_ref().unwrap().revision, before);
    h.app.ed.undo();
    h.app.at_once = std::time::Duration::from_secs(3600);
    h.app.view = saved;
    h.frame();
    // Elements are selected in the section (R5): the west wall where it is
    // cut, the north wall seen beyond; Esc clears.
    h.click_at(p(0.8, 1.5));
    let picked: Vec<Element> = h.app.ed.selection.iter().copied().collect();
    let [Element::Wall(west)] = picked.as_slice() else {
        panic!("{picked:?}");
    };
    assert!(h.model().wall(*west).unwrap().start.x.abs() < 0.2);
    h.click_at(p(6.8, 1.5));
    let picked: Vec<Element> = h.app.ed.selection.iter().copied().collect();
    let [Element::Wall(north)] = picked.as_slice() else {
        panic!("{picked:?}");
    };
    assert_ne!(north, west);
    h.set_modifiers(Modifiers::SHIFT);
    h.click_at(p(0.8, 1.5));
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(h.app.ed.selection.len(), 2);
    h.key(Key::Escape);
    assert!(h.app.ed.selection.is_empty());
    h.click_at(p(0.8, 1.5));
    h.click_at(p(6.8, 4.5));
    assert!(h.app.ed.selection.is_empty());
    // Back to the plan, flip it from Properties' editor and drag an end.
    h.key(Key::F2);
    assert_eq!(h.app.mode, ViewMode::Plan);
    h.app.ed.flip_section(sec.id).unwrap();
    assert_eq!(
        h.model().section(sec.id).unwrap().looks(),
        Some(Point2::new(0.0, -1.0))
    );
    // The four elevations.
    h.app.pick(super::toolbox::Pick::Action(
        super::toolbox::Action::Elevations,
    ));
    assert_eq!(h.model().sections().count(), 5, "{:?}", h.app.message);
    h.app.pick(super::toolbox::Pick::Action(
        super::toolbox::Action::Elevations,
    ));
    assert_eq!(h.model().sections().count(), 5);
    // Deleting the section closes its tab.
    let tabs = h.app.tabs.len();
    h.app.ed.selection = [Element::Section(sec.id)].into_iter().collect();
    h.key(Key::Delete);
    h.frame();
    assert_eq!(h.model().sections().count(), 4);
    assert_eq!(h.app.tabs.len(), tabs - 1);
    // Saved and opened again with the project.
    let text = archisim_file::to_string(h.model());
    let back = archisim_file::from_str(&text).unwrap();
    assert_eq!(back.sections().count(), 4);
}

/// An inclined slab: switched on in Properties (through the editor), its
/// arrow dragged in plan to turn it, and the level mark on it follows.
#[test]
fn inclined_slab_with_its_arrow() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("f");
    h.app.slab_settings.wand = true;
    h.app.slab_settings.contour = Contour::InteriorFace;
    h.click_at(p(6.0, 4.5));
    let slab = h.model().slabs().last().unwrap().clone();
    h.key(Key::Escape);
    h.key(Key::Escape);
    let a = super::properties::default_slope(&slab, Point2::new(1.0, 0.0), 0.05);
    h.app.ed.set_slab_slope(slab.id, Some(a)).unwrap();
    let s = h.model().slab(slab.id).unwrap().clone();
    let (lo, hi) = s.top_range();
    assert!((hi - lo - 0.05 * (12.0 - 0.53)).abs() < 1e-6, "{lo} {hi}");
    // Select it by its edge and drag the head of the arrow to the north.
    h.app.ed.selection = [Element::Slab(slab.id)].into_iter().collect();
    h.frame();
    let to = a.to;
    let north = Point2::new(a.from.x, a.from.y + 3.0);
    h.drag(to, north);
    let turned = h.model().slab(slab.id).unwrap().slope.unwrap();
    assert!(
        turned.to.distance(north) < 0.05,
        "{turned:?} {:?}",
        h.app.message
    );
    assert!((turned.slope - 0.05).abs() < 1e-12);
    // Undo, and level again.
    h.app.ed.undo();
    assert_eq!(h.model().slab(slab.id).unwrap().slope.unwrap().to, to);
    h.app.ed.set_slab_slope(slab.id, None).unwrap();
    assert!(h.model().slab(slab.id).unwrap().slope.is_none());
}

/// The roof tool (T): a click inside the building makes a hip roof over
/// the outer faces of its walls, on the level above; Properties turn it
/// into a gable roof; it is selected, moved and deleted like the rest.
#[test]
fn roof_tool() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let pb = h.app.ed.level;
    let top = h.app.ed.add_level("Cubierta", 3.0).unwrap();
    h.app.ed.level = pb;
    h.frame();
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("t");
    assert_eq!(h.app.tool, Tool::Roof);
    h.click_at(p(6.0, 4.5));
    let m = h.model();
    assert_eq!(m.roofs().count(), 1, "{:?}", h.app.message);
    let r = m.roofs().next().unwrap().clone();
    assert_eq!(r.level, top);
    assert_eq!(r.planes().len(), 4);
    // Over the outer faces of the 12 × 9 outline, 50 cm of eaves.
    assert!((archisim_core::signed_area(&r.eaves()) - 13.0 * 10.0).abs() < 1e-6);
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Roof(r.id)]
    );
    h.app
        .ed
        .set_roof_kind(r.id, crate::editor::RoofKind::Gable, 0.3)
        .unwrap();
    assert_eq!(h.model().roof(r.id).unwrap().planes().len(), 2);
    // The walls under it go up to it: the gables come by themselves.
    assert_eq!(h.app.ed.trim_walls_under(r.id), Ok(4));
    let gable = h
        .model()
        .walls()
        .map(|w| h.model().wall_top_z(w))
        .fold(f64::MIN, f64::max);
    assert!(gable > 3.0, "{gable}");
    // It shows in the plan of its level and in 3D.
    let svg = archisim_plan::render_plan(h.model(), top, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("class=\"roof\""));
    assert!(archisim_geom::solid::model_solids(h.model())
        .iter()
        .any(|s| s.owner == archisim_geom::solid::SolidOwner::Roof(r.id)));
    // Deleted with Supr.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Roof(r.id)].into_iter().collect();
    h.key(Key::Delete);
    assert_eq!(h.model().roofs().count(), 0);
    // The trims go with it.
    assert!(h
        .model()
        .walls()
        .all(|w| h.model().wall_roof(w.id).is_none()));
}

/// The stair tool (E): the walking line by clicks, Enter to finish; up to
/// the level above, checked against the code; its points dragged.
#[test]
fn stair_tool() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let pb = h.app.ed.level;
    h.app.ed.add_level("Planta 1", 2.97).unwrap();
    h.app.ed.level = pb;
    h.frame();
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("e");
    assert_eq!(h.app.tool, Tool::Stair);
    // Any walking line. An L: 2,8 m up, then 2 m to the right, inside the
    // room.
    h.app.stair_settings.preset = archisim_core::StairPreset::Free;
    h.click_at(p(1.0, 1.0));
    h.click_at(p(1.0, 4.3));
    h.click_at(p(3.8, 4.3));
    h.key(Key::Enter);
    let m = h.model();
    assert_eq!(m.stairs().count(), 1, "{:?}", h.app.message);
    let s = m.stairs().next().unwrap().clone();
    assert_eq!(s.path.len(), 3);
    let l = s.layout();
    assert_eq!(l.flights.len(), 2);
    assert_eq!(l.landings.len(), 1);
    assert!((s.height - 2.97).abs() < 1e-9);
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Stair(s.id)]
    );
    // Drawn in plan, and in 3D.
    let svg = archisim_plan::render_plan(h.model(), pb, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("class=\"stair\""));
    // Its head dragged further: longer second flight.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Stair(s.id)].into_iter().collect();
    h.frame();
    h.drag(p(3.8, 4.3), p(4.6, 4.3));
    let moved = h.model().stair(s.id).unwrap().path[2];
    assert!(
        moved.distance(p(4.6, 4.3)) < 0.05,
        "{moved:?} {:?}",
        h.app.message
    );
    h.key(Key::Delete);
    assert_eq!(h.model().stairs().count(), 0);
}

/// Ready-made stairs: a U with a landing from two clicks (Space turns it
/// the other way while drawing), as long as the height asks; a spiral
/// round its newel.
#[test]
fn ready_made_stairs() {
    let mut h = Harness::new(Editor::new_project());
    let pb = h.app.ed.level;
    h.app.ed.add_level("Planta 1", 2.97).unwrap();
    h.app.ed.level = pb;
    h.frame();
    h.type_text("e");
    assert_eq!(h.app.tool, Tool::Stair);
    h.app.stair_settings.preset = archisim_core::StairPreset::UShape;
    h.click_at(p(0.0, 0.0));
    h.move_to(p(0.0, 2.0));
    h.key(Key::Space);
    assert!(!h.app.stair_settings.left);
    h.click_at(p(0.0, 2.0));
    let m = h.model();
    assert_eq!(m.stairs().count(), 1, "{:?}", h.app.message);
    let s = m.stairs().next().unwrap().clone();
    let l = s.layout();
    assert_eq!(l.risers(), 17);
    assert_eq!(l.landings.len(), 1);
    // Up the y axis, then back on its right (x > 0).
    assert!(s.path[1].y > 1.0 && s.path[2].x > 0.5, "{:?}", s.path);
    // A spiral.
    h.app.stair_settings.preset = archisim_core::StairPreset::Spiral;
    h.app.stair_settings.structure = archisim_core::StairStructure::Newel;
    h.click_at(p(6.0, 0.0));
    h.click_at(p(7.0, 0.0));
    let spiral = h
        .model()
        .stairs()
        .find(|x| x.design.form == archisim_core::StairForm::Spiral)
        .cloned()
        .expect("spiral");
    assert_eq!(spiral.layout().risers(), 17);
    let svg = archisim_plan::render_plan(h.model(), pb, &archisim_plan::PlanOptions::default());
    assert_eq!(svg.matches("class=\"stair\"").count(), 2);
}

/// The terrain tool (R): points with their heights, Enter to make the
/// terrain; the true north in the project's properties.
#[test]
fn terrain_tool_and_north() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("r");
    assert_eq!(h.app.tool, Tool::Terrain);
    for (x, y, z) in [
        (-1.0, -1.0, -0.4),
        (13.0, -1.0, -0.6),
        (13.0, 10.0, 0.2),
        (-1.0, 10.0, 0.1),
    ] {
        h.app.terrain_settings.z = z;
        h.click_at(p(x, y));
    }
    assert_eq!(h.app.terrain_points.len(), 4);
    h.key(Key::Enter);
    let m = h.model();
    assert_eq!(m.terrains().count(), 1, "{:?}", h.app.message);
    let t = m.terrains().next().unwrap();
    assert_eq!(t.points.len(), 4);
    assert!(!t.contours().is_empty());
    h.app.ed.set_true_north(20.0).unwrap();
    let ifc = archisim_ifc::export_ifc(
        h.model(),
        &archisim_ifc::ExportOptions {
            file_name: "t.ifc".into(),
            author: "t".into(),
            organization: String::new(),
            timestamp: None,
            schema: Default::default(),
        },
    );
    assert!(ifc.contains("IFCGEOGRAPHICELEMENT"));
    assert!(ifc.contains("IFCDIRECTION((0.34202"));
}

/// A built-in wardrobe (E10) of the library between the two walls of
/// the outline's corner: Properties show «Empotrado», fitting it takes
/// the room between the faces and adds a door, and its 3D is made.
#[test]
fn built_in_wardrobe_fits() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    let level = h.app.ed.level;
    let r = h.app.ed.transact("Armario", |m| {
        let t = archisim_library::add_object_entry(m, "Armario empotrado 180")?;
        m.add_object(archisim_core::NewObject {
            level,
            object_type: t,
            position: p(3.0, 0.2),
            rotation: 0.0,
            base_offset: 0.0,
        })
    });
    let id = r.expect("placed");
    h.app.ed.selection = [Element::Object(id)].into_iter().collect();
    h.frame();
    let (left, right) = h.model().room_between_walls(id).unwrap();
    // The west wall's inner face is near x = 0,3; no wall to the east
    // within 8 m but the east one at 12 m: only the west.
    assert!(left.is_some(), "{left:?} {right:?}");
    let (mesh, parts) = h.model().object_prop(id).expect("its 3D");
    assert!(!mesh.parts.is_empty() && !parts.is_empty());
}

/// A wall's elevation profile (E3): the window opens over the wall, a
/// corner dragged and a round hole added; applied, the wall keeps it,
/// the plan opens where the cut plane misses it and Undo takes it away.
#[test]
fn wall_profile_window() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    let w = h.model().walls().next().unwrap().clone();
    h.app.ed.selection = [Element::Wall(w.id)].into_iter().collect();
    h.frame();
    let mut edit = super::wall_profile_ui::ProfileEdit::new(&w);
    assert_eq!(edit.profile.outline.len(), 4);
    // The top end corner down to 0,9 m: the wall ends sloping, so a cut
    // plane at 1,10 m misses its last stretch.
    edit.move_corner(0, 2, Point2::new(w.length() + 0.004, 0.903), 0.05);
    assert_eq!(edit.profile.outline[2], Point2::new(w.length(), 0.9));
    edit.add_hole(true);
    assert_eq!(edit.profile.holes.len(), 1);
    edit.insert_corner(0, 3, Point2::new(0.0, 1.5));
    edit.remove_corner(0, 4);
    h.app.profile_edit = Some(edit.clone());
    h.frame();
    assert!(h.app.profile_edit.is_some(), "the window stays open");
    let r = h.app.ed.transact("Perfil del muro", |m| {
        m.set_wall_profile(w.id, Some(edit.profile.clone()))
    });
    assert!(r.is_ok(), "{r:?}");
    let back = h.model().wall(w.id).unwrap();
    assert_eq!(back.profile.as_ref().unwrap().holes.len(), 1);
    let level = back.level;
    let svg = archisim_plan::render_plan(h.model(), level, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("<path"));
    // Saved with the project.
    let again = archisim_file::from_str(&archisim_file::to_string(h.model())).unwrap();
    assert_eq!(again.wall(w.id).unwrap().profile, back.profile);
    h.app.ed.undo();
    assert!(h.model().wall(w.id).unwrap().profile.is_none());
}

/// Platforms under the building (E8): with a terrain sloping across the
/// house, «Explanar bajo el edificio» digs one under its ground slab; the
/// Properties show the cut and fill, and Undo brings the survey back.
#[test]
fn terrain_platforms_under_the_house() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    furnish(&mut h);
    let level = h.app.ed.level;
    let earth = h.model().materials().next().unwrap().id;
    let sp = |x: f64, y: f64, z: f64| archisim_core::SurveyPoint { at: p(x, y), z };
    let r = h.app.ed.transact("Terreno", |m| {
        m.add_terrain(archisim_core::NewTerrain {
            level,
            points: vec![
                sp(-8.0, -8.0, -0.8),
                sp(20.0, -8.0, -0.8),
                sp(20.0, 17.0, 1.2),
                sp(-8.0, 17.0, 1.2),
            ],
            material: earth,
            depth: 2.0,
            contour: 0.25,
            lines: Vec::new(),
        })
        .map(|_| ())
    });
    assert!(r.is_ok(), "{r:?}");
    let t = h.model().terrains().next().expect("terrain").clone();
    h.app.ed.selection = [Element::Terrain(t.id)].into_iter().collect();
    h.frame();
    assert_eq!(h.app.terrain_earthworks(t.id), (0.0, 0.0));
    let pads = h
        .model()
        .building_pads(t.id, archisim_core::PAD_MARGIN, archisim_core::PAD_SLOPE);
    assert_eq!(pads.len(), 1, "the ground slab");
    let r = h
        .app
        .ed
        .edit_terrain("Explanaciones", t.id, |t| t.set_pads(pads));
    assert!(r.is_ok(), "{r:?}");
    h.frame();
    let (cut, fill) = h.app.terrain_earthworks(t.id);
    // The whole house sits below the ground: all dug.
    assert!(cut > 50.0 && fill < 0.01, "{cut} {fill}");
    let graded = h.model().terrain(t.id).unwrap();
    let z = graded.height_at(p(6.0, 4.5)).unwrap();
    assert!((z - graded.pads[0].z).abs() < 1e-6, "{z}");
    let chapters = archisim_plan::schedules::measurements(h.model());
    assert!(chapters.iter().any(|c| c.1 == "Movimiento de tierras"));
    h.app.ed.undo();
    let back = h.model().terrain(t.id).unwrap();
    assert!(back.pads.is_empty());
    assert_eq!(back.points.len(), t.points.len());
}

/// Platforms and ramps drawn by hand (bloque Terreno): with the terrain
/// tool, a rectangle at the ground's height where it starts and a ramp
/// between two written heights; their cut and fill at once; with the
/// arrow, a click inside picks the platform, its corner is dragged by its
/// grip (the ground graded again) and Delete takes it away.
#[test]
fn platforms_and_ramps_drawn_by_hand() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let earth = h.model().materials().next().unwrap().id;
    let sp = |x: f64, y: f64| archisim_core::SurveyPoint {
        at: p(x, y),
        z: y / 10.0,
    };
    let mut points = Vec::new();
    for i in 0..=4 {
        for j in 0..=3 {
            points.push(sp(i as f64 * 10.0, j as f64 * 10.0));
        }
    }
    let r = h.app.ed.transact("Terreno", |m| {
        m.add_terrain(archisim_core::NewTerrain {
            level,
            points,
            material: earth,
            depth: 2.0,
            contour: 0.5,
            lines: Vec::new(),
        })
        .map(|_| ())
    });
    assert!(r.is_ok(), "{r:?}");
    let tid = h.model().terrains().next().unwrap().id;
    h.type_text("r");
    assert_eq!(h.app.tool, Tool::Terrain);
    // A platform: two corners; its height the ground's at the first (+0,10).
    h.app.terrain_settings.pad = true;
    h.app.terrain_settings.pad_rect = true;
    h.click_at(p(1.0, 1.0));
    assert_eq!(h.app.terrain_line.len(), 1, "{:?}", h.app.message);
    h.click_at(p(5.0, 6.0));
    let t = h.model().terrain(tid).unwrap().clone();
    assert_eq!(t.pads.len(), 1, "{:?}", h.app.message);
    assert!((t.pads[0].z - 0.1).abs() < 1e-6, "{}", t.pads[0].z);
    assert_eq!(t.pads[0].kind, archisim_core::PadKind::Platform);
    let (cut, fill) = h.app.terrain_earthworks(tid);
    assert!(cut > 1.0 && fill < 0.1, "{cut} {fill}");
    assert_eq!(h.app.terrain_pad_pick, Some(0));
    // A ramp from +0,20 to +0,90 along its axis, 2 m wide.
    h.app.terrain_settings.pad = false;
    h.app.terrain_settings.ramp = true;
    h.app.terrain_settings.ramp_width = 2.0;
    h.app.terrain_settings.pad_z = Some(0.2);
    h.app.terrain_settings.ramp_end = Some(0.9);
    h.click_at(p(8.5, 0.5));
    h.click_at(p(8.5, 7.5));
    let t = h.model().terrain(tid).unwrap().clone();
    assert_eq!(t.pads.len(), 2);
    let ramp = &t.pads[1];
    assert_eq!(ramp.kind, archisim_core::PadKind::Ramp);
    let (a, b, len) = ramp.ramp_ends().unwrap();
    assert!((a - 0.2).abs() < 1e-9 && (b - 0.9).abs() < 1e-9 && (len - 7.0).abs() < 1e-9);
    let z = t.height_at(p(8.5, 4.0)).unwrap();
    assert!((z - 0.55).abs() < 0.02, "{z}");
    h.frame();
    // With the arrow: inside the platform picks it.
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.app.ed.selection = [Element::Terrain(tid)].into_iter().collect();
    h.click_at(p(2.5, 3.0));
    assert_eq!(h.app.terrain_pad_pick, Some(0), "{:?}", h.app.message);
    h.frame();
    // Its corner dragged: bigger, the ground graded again.
    h.drag(p(5.0, 6.0), p(6.0, 6.0));
    let t = h.model().terrain(tid).unwrap().clone();
    assert!(
        t.pads[0].outline.iter().any(|q| q.approx_eq(p(6.0, 6.0))),
        "{:?} {:?}",
        t.pads[0].outline,
        h.app.message
    );
    let z = t.height_at(p(5.2, 4.0)).unwrap();
    assert!((z - 0.1).abs() < 1e-6, "{z}");
    // Supr takes it away, and only it.
    h.app.ed.selection = [Element::Terrain(tid)].into_iter().collect();
    h.click_at(p(2.5, 3.0));
    h.key(Key::Delete);
    let t = h.model().terrain(tid).unwrap();
    assert_eq!(t.pads.len(), 1);
    assert_eq!(t.pads[0].kind, archisim_core::PadKind::Ramp);
    // The contour of the ramp in sketch mode.
    let sk = crate::sketch::Sketch::of(h.model(), crate::sketch::SketchTarget::TerrainPad(tid, 0))
        .unwrap();
    assert_eq!(sk.loops[0].len(), 4);
}

/// The terrain in plan (R4): contour lines drawn at a height make the
/// terrain; clicks on its points give them the height written; with the
/// arrow, a point or a whole line is picked and given a height at once,
/// and Delete takes the picked points away.
#[test]
fn terrain_lines_and_picked_points() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("r");
    assert_eq!(h.app.tool, Tool::Terrain);
    h.app.terrain_settings.line = true;
    // Two contour lines: 0 m to the south, +1 m to the north.
    h.app.terrain_settings.z = 0.0;
    h.click_at(p(0.0, 0.0));
    h.click_at(p(10.0, 0.0));
    h.key(Key::Enter);
    assert!(h.model().terrains().next().is_none());
    assert_eq!(h.app.terrain_lines.len(), 1);
    h.app.terrain_settings.z = 1.0;
    h.click_at(p(0.0, 8.0));
    h.click_at(p(10.0, 8.0));
    h.key(Key::Enter);
    let t = h.model().terrains().next().expect("terrain").clone();
    assert_eq!(t.lines.len(), 2);
    // Points every metre at most: 11 on each line.
    assert_eq!(t.points.len(), 22);
    assert!((t.height_at(p(5.0, 4.0)).unwrap() - 0.5).abs() < 1e-9);
    // A third line goes into it; a point click on a point sets its height.
    h.app.terrain_settings.z = 0.5;
    h.click_at(p(0.0, 4.0));
    h.click_at(p(10.0, 4.0));
    h.key(Key::Enter);
    h.app.terrain_settings.line = false;
    h.app.terrain_settings.z = 2.0;
    h.click_at(p(10.0, 8.0));
    let t = h.model().terrains().next().unwrap().clone();
    assert_eq!(t.lines.len(), 3);
    assert_eq!(t.points.len(), 33);
    let corner = t.points.iter().position(|q| q.at == p(10.0, 8.0)).unwrap();
    assert_eq!(t.points[corner].z, 2.0);
    // With the arrow: click the middle line, all its points are picked.
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.app.ed.selection = [Element::Terrain(t.id)].into_iter().collect();
    h.click_at(p(5.5, 4.0));
    assert_eq!(h.app.terrain_pick.len(), 11, "{:?}", h.app.message);
    assert!(h.app.ed.selection.contains(&Element::Terrain(t.id)));
    // A click on one point picks only it.
    h.click_at(p(0.0, 0.0));
    assert_eq!(h.app.terrain_pick.len(), 1);
    // Delete takes the picked point, not the terrain.
    h.key(Key::Delete);
    let t = h.model().terrains().next().expect("still there").clone();
    assert_eq!(t.points.len(), 32);
    assert_eq!(t.lines[0].len(), 10);
    // Away from points and lines, the click selects as usual.
    h.click_at(p(50.0, 50.0));
    assert!(h.app.terrain_pick.is_empty());
    // The lines are saved with the project.
    let back = archisim_file::from_str(&archisim_file::to_string(h.model())).unwrap();
    assert_eq!(back.terrains().next().unwrap().lines, t.lines);
}

#[test]
fn curtain_wall_tool() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("u");
    assert_eq!(h.app.tool, Tool::CurtainWall);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(4.8, 0.0));
    let m = h.model();
    assert_eq!(m.curtain_walls().count(), 1, "{:?}", h.app.message);
    let c = m.curtain_walls().next().unwrap().clone();
    assert!((c.length() - 4.8).abs() < 1e-9);
    assert_eq!(h.app.ed.selection.len(), 1);
    // Its ends can be stretched, and it goes to the 3D and the IFC.
    let solids = archisim_geom::solid::model_solids(h.model());
    assert_eq!(solids.len(), 2);
    let ifc = archisim_ifc::export_ifc(
        h.model(),
        &archisim_ifc::ExportOptions {
            file_name: "t.ifc".into(),
            author: "t".into(),
            organization: String::new(),
            timestamp: None,
            schema: Default::default(),
        },
    );
    assert!(ifc.contains("IFCCURTAINWALL"));
    assert!(ifc.contains(".CURTAIN_PANEL."));
    h.key(Key::Escape);
    h.key(Key::Delete);
    assert_eq!(h.model().curtain_walls().count(), 0);
}

#[test]
fn railing_tool() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("b");
    assert_eq!(h.app.tool, Tool::Railing);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(4.0, 0.0));
    h.click_at(p(4.0, 3.0));
    h.key(Key::Enter);
    let m = h.model();
    assert_eq!(m.railings().count(), 1, "{:?}", h.app.message);
    let r = m.railings().next().unwrap().clone();
    assert_eq!(r.path.len(), 3);
    assert!((r.height - 1.1).abs() < 1e-9);
    let ifc = archisim_ifc::export_ifc(
        h.model(),
        &archisim_ifc::ExportOptions {
            file_name: "t.ifc".into(),
            author: "t".into(),
            organization: String::new(),
            timestamp: None,
            schema: Default::default(),
        },
    );
    assert!(ifc.contains(".GUARDRAIL."));
    h.key(Key::Escape);
    h.key(Key::Delete);
    assert_eq!(h.model().railings().count(), 0);
}

#[test]
fn object_tool() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("o");
    assert_eq!(h.app.tool, Tool::Object);
    h.key(Key::Space);
    h.click_at(p(2.0, 2.0));
    let m = h.model();
    assert_eq!(m.objects().count(), 1, "{:?}", h.app.message);
    let o = m.objects().next().unwrap().clone();
    assert!((o.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!(o.position.distance(archisim_core::Point2::new(2.0, 2.0)) < 0.05);
    // In the plan, the family's symbol; in the IFC, furniture.
    let svg = archisim_plan::render_plan(
        h.model(),
        h.app.ed.level,
        &archisim_plan::PlanOptions::default(),
    );
    assert!(svg.contains(r#"<g id="objects">"#));
    let ifc = archisim_ifc::export_ifc(
        h.model(),
        &archisim_ifc::ExportOptions {
            file_name: "t.ifc".into(),
            author: "t".into(),
            organization: String::new(),
            timestamp: None,
            schema: Default::default(),
        },
    );
    assert!(ifc.contains("IFCFURNITURE(") || ifc.contains("IFCSANITARYTERMINAL("));
    h.key(Key::Escape);
    h.key(Key::Delete);
    assert_eq!(h.model().objects().count(), 0);
}

/// Alignment guides: closing a house, the last corner lines up with the
/// first one without any wall there to snap to.
#[test]
fn alignment_guides_close_the_outline() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    h.click_at(p(2.0, 2.0));
    h.click_at(p(12.0, 2.0));
    h.click_at(p(12.0, 10.0));
    // Going west along y = 10, near x = 2: the vertical through the first
    // corner catches it.
    h.move_to(p(2.04, 10.02));
    let c = h.app.cursor.unwrap();
    assert_eq!(c.kind, SnapKind::Aligned, "{c:?}");
    assert_eq!(c.point, p(2.0, 10.0));
    assert_eq!(h.app.guides.len(), 1);
    // With tracking off in the bottom bar, no guides.
    h.app.snap_filter.tracking = false;
    h.move_to(p(2.04, 10.02));
    assert!(h.app.guides.is_empty());
}

/// The intersection priorities window (R7): it opens from the project's
/// properties, lists the materials of the layers; a priority set on one
/// and "Todas según la función de la capa" in one undoable step.
#[test]
fn intersection_priorities_window() {
    let mut h = Harness::new(Editor::new_project());
    h.app.show_priorities = true;
    h.frame();
    assert!(h.app.show_priorities);
    // The template's façade layers that pass the slab edges come with a
    // priority of their own (W3).
    let count = |h: &Harness| {
        h.model()
            .materials()
            .filter(|m| m.priority.is_some())
            .count()
    };
    let before = count(&h);
    let ids: Vec<_> = h
        .model()
        .materials()
        .filter(|m| m.priority.is_none())
        .map(|m| m.id)
        .take(2)
        .collect();
    for id in &ids {
        h.app.ed.set_material_priority(*id, Some(950)).unwrap();
    }
    h.frame();
    assert_eq!(count(&h), before + 2);
    h.app.ed.reset_material_priorities().unwrap();
    assert!(h.model().materials().all(|m| m.priority.is_none()));
    h.app.ed.undo();
    assert_eq!(count(&h), before + 2);
    h.frame();
}

/// The 2D library: its drawings are in the gallery, by rooms, and one
/// chosen is placed with its plan symbol and mask; any furniture type can
/// take one of its drawings as its plan symbol.
#[test]
fn the_2d_library_is_in_the_gallery_and_the_types() {
    use super::object_gallery::ObjectPick;
    use archisim_library::symbols2d;
    let mut h = Harness::new(Editor::new_project());
    let items = h.app.object_items_pub();
    let drawn: Vec<_> = items
        .iter()
        .filter(|i| i.category == symbols2d::CATEGORY)
        .collect();
    assert_eq!(drawn.len(), symbols2d::symbols().len());
    assert!(drawn.iter().any(|i| i.folder == "Comedor"));
    let bed = symbols2d::symbols()
        .iter()
        .find(|s| s.id == "5A-01")
        .unwrap();
    let t = h
        .app
        .object_pick_type(ObjectPick::Library(bed.name.as_str()))
        .expect("loaded");
    let ty = h.model().object_type(t).unwrap();
    assert!(ty.symbol.is_some());
    let level = h.app.ed.level;
    h.app
        .ed
        .transact("Cama", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    let svg = archisim_plan::render_plan(h.model(), level, &Default::default());
    assert!(
        svg.contains("#ffffff") || svg.contains("#FFFFFF"),
        "the mask is drawn"
    );
    // Back in the gallery, it is the project's, still in its room.
    let items = h.app.object_items_pub();
    let mine = items
        .iter()
        .find(|i| i.pick == ObjectPick::Project(t))
        .unwrap();
    assert_eq!(mine.category, symbols2d::CATEGORY);
    assert_eq!(mine.folder, bed.room);
    // A bed of the library takes a drawing of the 2D library.
    let other = h
        .app
        .object_pick_type(ObjectPick::Library("Cama doble 150×200"))
        .or_else(|| {
            h.model()
                .object_types()
                .find(|x| x.symbol.is_none())
                .map(|x| x.id)
        })
        .unwrap();
    h.app.pick_from_builtin(other);
    let picker = h.app.symbol_picker.as_ref().expect("open");
    assert!(picker.sets.len() >= 11);
    h.app.use_library_symbol(picker.shown, 0);
    assert!(h.model().object_type(other).unwrap().symbol.is_some());
}

/// The object gallery (R8): the library's types the project lacks are
/// offered and loaded when chosen (one undoable step); trees and people
/// placed with the tool stand on the terrain under them.
#[test]
fn object_gallery_loads_from_the_library() {
    use super::object_gallery::ObjectPick;
    // A project with no objects, as an imported one.
    let mut model = archisim_core::Model::new("sin objetos");
    model.add_level("PB", 0.0);
    model.add_material(
        "Tierra",
        "earth",
        [150, 120, 90],
        archisim_core::CutPattern::Dots,
    );
    let mut h = Harness::new(Editor::with_model(model, None));
    assert_eq!(h.model().object_types().count(), 0);
    let t = h
        .app
        .object_pick_type(ObjectPick::Library("Árbol de hoja caduca 6 m"))
        .expect("loaded");
    assert_eq!(h.model().object_types().count(), 1);
    assert!(h.model().materials().any(|m| m.name == "Vegetación"));
    // Choosing it again does not load it twice.
    assert_eq!(
        h.app
            .object_pick_type(ObjectPick::Library("Árbol de hoja caduca 6 m")),
        Some(t)
    );
    assert_eq!(h.model().object_types().count(), 1);
    h.app.ed.undo();
    assert_eq!(h.model().object_types().count(), 0);
    let t = h
        .app
        .object_pick_type(ObjectPick::Library("Árbol de hoja caduca 6 m"))
        .unwrap();
    // A sloping terrain: the tree stands on it.
    let sp = |x: f64, y: f64, z: f64| archisim_core::SurveyPoint { at: p(x, y), z };
    h.app
        .ed
        .add_terrain(
            &crate::editor::TerrainSettings::default(),
            vec![sp(0.0, 0.0, 0.0), sp(20.0, 0.0, 2.0), sp(0.0, 20.0, 0.0)],
            Vec::new(),
        )
        .unwrap();
    h.app.object_settings.object_type = Some(t);
    let o = h
        .app
        .ed
        .add_object(&h.app.object_settings, p(5.0, 5.0))
        .unwrap();
    assert!((h.model().object(o).unwrap().base_offset - 0.5).abs() < 1e-9);
    // The gallery and its card draw with the tool.
    h.type_text("o");
    h.frame();
}

/// Importing a topographic survey (R9): a DXF in UTM coordinates with
/// points, contour lines, a breakline, height labels and a building at
/// height 0. The survey's layers are chosen (not the building's), it is
/// centred on the origin, with its heights from the chosen ±0,00.
#[test]
fn survey_import_from_dxf() {
    let path = std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../archisim-dxf/tests/fixtures/levantamiento_r12.dxf"
    ));
    let mut h = Harness::new(Editor::new_project());
    h.app.open_survey(&path);
    let s = h.app.survey_import.as_mut().expect("window open");
    let on: Vec<&str> = s
        .layers
        .iter()
        .filter(|(_, on)| *on)
        .map(|(l, _)| l.name.as_str())
        .collect();
    assert_eq!(on, ["CURVAS", "PUNTOS", "RUPTURA"]);
    assert_eq!(s.contour, 1.0);
    // The lowest point is at 637,8: the ±0,00 at 637.
    assert_eq!(s.datum, 637.0);
    s.datum = 640.0;
    h.frame();
    let s = h.app.survey_import.take().unwrap();
    h.app.finish_survey(&s, None);
    let t = h.model().terrains().next().expect("terrain").clone();
    assert_eq!(t.lines.len(), 4);
    assert_eq!(t.contour, 1.0);
    // Centred: the top of the hill (645) at the origin, 5 m over ±0,00.
    let top = t.height_at(p(0.0, 0.0)).unwrap();
    assert!((top - 5.0).abs() < 0.05, "{top}");
    assert!(t
        .points
        .iter()
        .all(|q| q.at.x.abs() < 60.0 && q.at.y.abs() < 60.0));
    // One undoable step.
    h.app.ed.undo();
    assert!(h.model().terrains().next().is_none());
    // A DWG is not read: it says how to make a DXF of it.
    let dwg = std::env::temp_dir().join("archisim-test.dwg");
    std::fs::write(&dwg, b"AC1032").unwrap();
    h.app.open_survey(&dwg);
    assert!(h.app.survey_import.is_none());
    assert!(h.app.message.as_ref().unwrap().text.contains("DXF"));
}

/// One roof over an L-shaped house (R10): the magic wand takes the outer
/// faces of the walls; six planes with a valley; dragging where planes
/// meet changes their pitches.
#[test]
fn l_shaped_roof_and_its_valleys() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    for q in [
        p(0.0, 0.0),
        p(10.0, 0.0),
        p(10.0, 4.0),
        p(4.0, 4.0),
        p(4.0, 10.0),
        p(0.0, 10.0),
        p(0.0, 0.0),
    ] {
        h.click_at(q);
    }
    h.key(Key::Escape);
    let pb = h.app.ed.level;
    h.app.ed.add_level("Cubierta", 3.0).unwrap();
    h.app.ed.level = pb;
    h.frame();
    h.key(Key::Escape);
    h.type_text("t");
    assert_eq!(h.app.tool, Tool::Roof);
    h.click_at(p(2.0, 2.0));
    let r = h.model().roofs().next().expect("roof").clone();
    assert!(!r.is_convex());
    assert_eq!(r.planes().len(), 6, "{:?}", h.app.message);
    // The valley meets the ridges inside.
    let nodes = r.nodes();
    assert!(nodes.iter().any(|(_, sides)| sides.len() >= 3));
    let (at, sides) = nodes[0].clone();
    let before: Vec<Option<f64>> = sides.iter().map(|&i| r.slopes[i]).collect();
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Roof(r.id)].into_iter().collect();
    h.frame();
    h.drag(at, at + archisim_core::Vec2::new(0.4, 0.0));
    let after = h.model().roof(r.id).unwrap().clone();
    let now: Vec<Option<f64>> = sides.iter().map(|&i| after.slopes[i]).collect();
    assert_ne!(before, now, "{:?}", h.app.message);
    assert!(after
        .nodes()
        .iter()
        .any(|(q, _)| q.distance(at + archisim_core::Vec2::new(0.4, 0.0)) < 1e-6));
    // In plan, 3D and the IFC.
    let solids = archisim_geom::solid::model_solids(h.model());
    assert!(
        solids
            .iter()
            .filter(|s| s.owner == archisim_geom::solid::SolidOwner::Roof(r.id))
            .count()
            >= 6
    );
}

/// Curtain wall types (R11): the tool draws with a type of the library;
/// the types window opens on the selected wall's type with its length and
/// height as the sample, shows it in every view, and a change to the type
/// (an opaque spandrel row, caps) is one undoable step every wall of the
/// type follows.
#[test]
fn curtain_wall_types_window() {
    use super::curtain_types_ui::CurtainView;
    use archisim_core::{CurtainCaps, CurtainDivision, CurtainPieceKind, CurtainRest};
    let mut h = Harness::new(Editor::new_project());
    h.app.set_tool(Tool::CurtainWall);
    h.frame();
    h.click_at(Point2::new(0.0, 0.0));
    h.click_at(Point2::new(4.8, 0.0));
    let id = h.model().curtain_walls().next().expect("drawn").id;
    let t = h.model().curtain_wall(id).unwrap().curtain_type;
    assert_eq!(
        h.model().curtain_type(t).unwrap().name,
        "Montante y travesaño 120 × 150"
    );
    h.app.set_tool(Tool::Arrow);
    h.app.ed.selection = [Element::CurtainWall(id)].into_iter().collect();
    h.frame();
    h.app.open_curtain_types(Some(t), Some((4.8, 2.7)));
    for view in [
        CurtainView::Elevation,
        CurtainView::Plan,
        CurtainView::Section,
        CurtainView::ThreeD,
    ] {
        h.app.curtain_types.view = view;
        h.frame();
    }
    assert!(h.app.curtain_types.open);
    assert_eq!(h.app.curtain_types.selected, Some(t));
    // A spandrel row and caps.
    let opaque = h
        .model()
        .materials()
        .find(|m| m.name == "Panel sándwich lacado")
        .unwrap()
        .id;
    let mut d = h.model().curtain_type(t).unwrap().design.clone();
    d.rows = CurtainDivision {
        fixed: vec![0.9],
        rest: CurtainRest::MaxSpacing(2.0),
    };
    d.panels.push(archisim_core::CurtainPanel {
        name: "Antepecho".into(),
        thickness: 0.05,
        material: opaque,
    });
    d.row_panels = vec![1, 0];
    d.caps = Some(CurtainCaps {
        width: 0.06,
        depth: 0.02,
        material: d.mullion.material,
    });
    let name = h.model().curtain_type(t).unwrap().name.clone();
    h.app
        .ed
        .edit_curtain_type("Antepecho", t, &name, d)
        .unwrap();
    h.app.curtain_types.view = CurtainView::Elevation;
    h.frame();
    let pieces = h.model().curtain_wall_pieces(id);
    assert!(pieces.iter().any(|p| p.kind == CurtainPieceKind::Panel(1)));
    assert!(pieces.iter().any(|p| p.kind == CurtainPieceKind::Cap));
    h.app.ed.undo();
    h.frame();
    let pieces = h.model().curtain_wall_pieces(id);
    assert!(!pieces.iter().any(|p| p.kind == CurtainPieceKind::Cap));
    // A type in use cannot be deleted; a duplicate can.
    assert!(h.app.ed.remove_curtain_type(t).is_err());
    let copy = h.app.ed.duplicate_curtain_type(t).unwrap();
    h.app.curtain_types.selected = Some(copy);
    h.frame();
    h.app.ed.remove_curtain_type(copy).unwrap();
    h.frame();
    assert_eq!(h.app.curtain_types.selected, Some(t));
    if let Ok(dir) = std::env::var("ARCHISIM_TEST_OUT") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        archisim_file::save(h.model(), dir.join("muro_cortina.archisim")).unwrap();
    }
}

// ---- 2D drafting with the command line (AutoCAD) -----------------------

/// Types a command or value and presses Enter, as in AutoCAD.
fn command(h: &mut Harness, text: &str) {
    h.type_text(text);
    h.key(Key::Enter);
}

fn drafts(h: &Harness) -> Vec<archisim_core::Draft> {
    h.model().drafts().cloned().collect()
}

/// Lines and dimensions drawn on a section stay on it: a line with LINEA,
/// a dimension with the dimension tool (its points snapped to the walls
/// cut), and the window seen in it widened by its jamb.
#[test]
fn lines_and_dimensions_on_a_section() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("s");
    h.click_at(p(-0.8, 4.0));
    h.click_at(p(12.8, 4.0));
    let sec = h.model().sections().next().unwrap().id;
    h.key(Key::Escape);
    h.app.open_view(super::tabs::TabKind::Section(sec));
    h.frame();
    h.frame();
    assert_eq!(h.app.mode, ViewMode::Section);
    assert!(h.app.section_cache.is_some());
    h.app.keys_autocad = true;
    command(&mut h, "l");
    assert_eq!(
        h.app.tool,
        Tool::Cad,
        "{:?} {:?} {:?}",
        h.app.mode,
        h.app.cmdline.history,
        h.app.cmdline.buffer
    );
    command(&mut h, "0;3500");
    command(&mut h, "5000;3500");
    h.key(Key::Escape);
    let lines: Vec<_> = drafts(&h);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].view, archisim_core::ViewRef::Section(sec));
    // A dimension: two points and its line.
    h.app.keys_autocad = false;
    h.app.set_tool(Tool::Dimension);
    h.click_at(p(1.0, 0.0));
    h.click_at(p(4.0, 0.0));
    h.app.dim_tool.enough();
    h.click_at(p(2.0, -1.0));
    let m = h.model();
    let dims: Vec<_> = m.dimensions_in_section(sec).collect();
    assert_eq!(dims.len(), 1, "{:?}", h.app.message);
    assert_eq!(m.dimensions_on_level(h.app.ed.level).count(), 0);
    // Saved and read back, and drawn in the section's picture.
    let back = archisim_file::from_str(&archisim_file::to_string(m)).unwrap();
    assert_eq!(back.dimensions_in_section(sec).count(), 1);
    assert_eq!(
        back.drafts_in(archisim_core::ViewRef::Section(sec)).count(),
        1
    );
    let s = back.section(sec).unwrap();
    let svg = archisim_plan::section::render_section(
        &back,
        &archisim_plan::section::section_drawing(&back, s),
        &archisim_plan::PlanOptions::default(),
    );
    assert!(svg.contains("data-cat=\"drafting\""));
    // The section goes, and what was drawn on it.
    let mut m = back;
    m.remove_section(sec).unwrap();
    assert_eq!(m.drafts().count(), 0);
    assert_eq!(m.dimensions().count(), 0);
}

/// A dimension drawn on a section follows the window it measures: its
/// sill and head, and its jambs.
#[test]
fn section_dimensions_follow_what_they_measure() {
    use archisim_core::{Anchor, NewDimension, NewOpening, OpeningEdge, WallSide};
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    let m = h.model().clone();
    // The north wall (y = 9) and a window in it.
    let wall = m
        .walls()
        .find(|w| (w.start.y - 9.0).abs() < 0.01 && (w.end.y - 9.0).abs() < 0.01)
        .unwrap()
        .id;
    let window = m.opening_types().find(|t| !t.is_door()).unwrap().id;
    let o = h
        .app
        .ed
        .transact("Ventana", |m| {
            m.add_opening(NewOpening {
                opening_type: window,
                wall,
                along: 6.0,
                sill: 0.9,
                opens_to: WallSide::Interior,
                hand: archisim_core::Hand::Left,
                setback: None,
            })
        })
        .unwrap();
    h.type_text("s");
    h.click_at(p(-0.8, 4.0));
    h.click_at(p(12.8, 4.0));
    let sec = h.model().sections().next().unwrap().id;
    h.key(Key::Escape);
    let (a, b, sill, head) = {
        let m = h.model();
        let g = archisim_geom::opening_geometry(m, o).unwrap();
        (
            g.point(g.t0, 0.0).x + 0.8,
            g.point(g.t1, 0.0).x + 0.8,
            g.sill,
            g.head,
        )
    };
    let level = h.model().wall(wall).unwrap().level;
    let elev = h.model().level(level).unwrap().elevation;
    // Its height (sill to head) and its width (jamb to jamb).
    let (up, across) = h
        .app
        .ed
        .transact("Cotas", |m| {
            let up = m.add_dimension(NewDimension {
                level,
                points: vec![p(a, elev + sill), p(a, elev + head)],
                direction: p(0.0, 1.0),
                position: p(a - 0.5, 0.0),
                section: Some(sec),
            })?;
            let across = m.add_dimension(NewDimension {
                level,
                points: vec![p(a, elev + head), p(b, elev + head)],
                direction: p(1.0, 0.0),
                position: p(0.0, elev + head + 0.4),
                section: Some(sec),
            })?;
            Ok((up, across))
        })
        .unwrap();
    let anchors = &h.model().dimension(up).unwrap().anchors;
    assert_eq!(
        anchors,
        &vec![
            Some(Anchor::OpeningEdge {
                opening: o,
                edge: OpeningEdge::Sill
            }),
            Some(Anchor::OpeningEdge {
                opening: o,
                edge: OpeningEdge::Head
            }),
        ]
    );
    // The window goes up 30 cm and along 1 m: the dimensions go with it.
    h.app
        .ed
        .transact("Mover", |m| m.move_opening(o, 7.0, 1.2))
        .unwrap();
    let m = h.model();
    let v = m.dimension(up).unwrap().values();
    assert!((v[0] - (head - sill)).abs() < 1e-6, "{v:?}");
    assert!((m.dimension(up).unwrap().points[0].y - (elev + 1.2)).abs() < 1e-6);
    let x = m
        .dimension(across)
        .unwrap()
        .points
        .iter()
        .map(|q| q.x)
        .fold(f64::INFINITY, f64::min);
    assert!((x - (a + 1.0)).abs() < 1e-6, "{x} {a}");
    // Saved and read back with their anchors.
    let back = archisim_file::from_str(&archisim_file::to_string(m)).unwrap();
    assert_eq!(back.dimension(up).unwrap().anchors.len(), 2);
}

#[test]
fn lines_rectangles_and_typed_coordinates() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    // LINEA with a click, relative and polar coordinates, and Cerrar.
    command(&mut h, "l");
    assert_eq!(h.app.tool, Tool::Cad);
    h.click_at(p(0.0, 0.0));
    command(&mut h, "@3000,0");
    command(&mut h, "@2000<90");
    command(&mut h, "c");
    let d = drafts(&h);
    assert_eq!(d.len(), 3, "{d:?}");
    assert_eq!(h.app.tool, Tool::Arrow);
    assert!(d
        .iter()
        .any(|x| matches!(x.shape, archisim_core::Shape::Line { a, b }
        if a.approx_eq(p(3.0, 0.0)) && b.approx_eq(p(3.0, 2.0)))));
    // Enter on an empty line repeats LINEA; Esc keeps what was drawn.
    h.key(Key::Enter);
    assert_eq!(h.app.cad.as_ref().map(|c| c.name()), Some("LINEA"));
    command(&mut h, "10000;0");
    command(&mut h, "12000;0");
    h.key(Key::Escape);
    assert_eq!(drafts(&h).len(), 4);
    assert!(h.app.cad.is_none());
    // A rectangle by its size.
    command(&mut h, "rec");
    command(&mut h, "0;5000");
    command(&mut h, "@4000,3000");
    let rect = drafts(&h).last().unwrap().shape.clone();
    assert!((archisim_draft::area(&rect).unwrap() - 12.0).abs() < 1e-9);
    // An unknown command is said, nothing changes.
    command(&mut h, "zzz");
    assert!(h.app.cmdline.history.last().unwrap().1);
    // M + Enter takes the wall tool.
    command(&mut h, "m");
    assert_eq!(h.app.tool, Tool::Wall);
    h.key(Key::Escape);
    // Undo removes the rectangle.
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);
    assert_eq!(drafts(&h).len(), 4);
}

/// ArchiCAD's vertices: a double click on an edge of a selected fill or
/// line adds a vertex there, which drags like any other; a click on it
/// picks it and Supr takes it away (not the whole fill).
/// A 3D model from SketchUp (COLLADA, in inches) and a chair from a
/// catalogue (OBJ with its texture) brought in with File → Importar modelo
/// 3D: the dialog reads them, the object tool takes the new type, a click
/// places it; the 3D view shows its triangles with the colours of its
/// vertices, the plan its outline, and the trees of the library keep their
/// own drawing in a technical view.
#[test]
fn imported_models_are_placed_and_drawn() {
    let mut h = Harness::new(Editor::new_project());
    let fixtures =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../archisim-mesh/tests/fixtures");
    let level = h.app.ed.level;
    // Dropped on the window: the dialog, with what it read.
    h.app.open_files(vec![fixtures.join("arbol.dae")]);
    let imp = h.app.mesh_import.as_ref().expect("the dialog");
    assert_eq!(imp.name, "arbol");
    let mesh = &imp.read.as_ref().unwrap().mesh;
    let (lo, hi) = mesh.bounds();
    assert!((hi[2] - lo[2] - 4.0).abs() < 1e-3, "inches read as such");
    h.app.mesh_import.as_mut().unwrap().kind = archisim_library::imported::ModelKind::Vegetation;
    h.frame();
    h.app.import_mesh_now();
    assert_eq!(h.app.tool, Tool::Object);
    let t = h.app.object_settings.object_type.unwrap();
    assert!(h.model().object_type(t).unwrap().mesh.is_some());
    h.click_at(p(3.0, 3.0));
    let o = h.model().objects().next().expect("placed").id;
    // In 3D: the model's own triangles, coloured vertex by vertex.
    let solids = archisim_geom::solid::object_solids(h.model(), o);
    let tris: usize = solids.iter().map(|s| s.triangles.len()).sum();
    assert!(tris > 300, "{tris}");
    let scene = crate::view3d::scene::Scene::build(h.model(), &BTreeSet::new());
    assert!(scene.triangle_count() >= tris);
    // In plan: its outline (the canopy, about 2.5 m across), drawn with
    // its colour as the trees are.
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(svg.contains("fill-opacity"));
    let outline = h.model().object_outline(o);
    assert!((outline[0].distance(outline[1]) - 2.5).abs() < 0.05);
    // In the IFC: its triangles, once in the type.
    let ifc = archisim_ifc::export_ifc(h.model(), &Default::default());
    assert_eq!(ifc.matches("IFCREPRESENTATIONMAP(").count(), 1);
    assert!(ifc.contains("IFCTRIANGULATEDFACESET("));
    // Saved and opened, the model comes back.
    let text = archisim_file::to_string(h.model());
    let back = archisim_file::from_str(&text).unwrap();
    assert_eq!(back.meshes().count(), 1);
    // The chair with its texture: wood colours at its vertices.
    h.key(Key::Escape);
    h.app.open_files(vec![fixtures.join("silla.obj")]);
    h.app.import_mesh_now();
    let chair = h.app.object_settings.object_type.unwrap();
    let m = h.model();
    let mesh = m.mesh(m.object_type(chair).unwrap().mesh.unwrap()).unwrap();
    let c = mesh.levels[0].colors[0];
    assert!(c[0] > c[2] + 40, "{c:?}");
    assert_eq!(
        m.family(m.object_type(chair).unwrap().family)
            .unwrap()
            .def()
            .category,
        "furniture"
    );
}

/// A model of volumes from SketchUp dropped on the window and brought as
/// volumes of the concept phase: the two blocks are ordinary volumes (one
/// placed with a click, pushed up with Empujar and turned into a
/// building), the L-shaped house with its gabled roofs a solid whose
/// roofs keep their tile.
#[test]
fn sketchup_volumes_become_concept_volumes() {
    let mut h = Harness::new(Editor::new_project());
    let dae = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../archisim-mesh/tests/fixtures/volumenes.dae");
    h.app.open_files(vec![dae]);
    let imp = h.app.mesh_import.as_mut().expect("the dialog");
    assert!(!imp.as_volume);
    imp.as_volume = true;
    imp.at_click = true;
    imp.name = "Bloques".into();
    imp.reread();
    h.frame();
    h.app.import_mesh_now();
    assert!(h.app.mesh_import.is_none());
    let drop = h.app.concept_drop.clone().expect("waiting for the click");
    assert_eq!(drop.masses.len(), 3);
    assert_eq!(h.app.ed.selection.len(), 3);
    // Its middle: the model is 28 × 34 m from (0, 0).
    assert!(drop.from.distance(p(14.0, 17.0)) < 1e-3, "{:?}", drop.from);
    let canvas = h.app.canvas;
    h.app.view.fit(canvas, p(-10.0, -10.0), p(90.0, 90.0), 20.0);
    h.frame();
    h.click_at(p(64.0, 67.0));
    assert!(h.app.concept_drop.is_none());
    let m = h.model();
    let a = m.mass(drop.masses[0]).unwrap();
    let archisim_core::MassShape::Prism(outline) = &a.shape else {
        panic!("a prism");
    };
    let min_x = outline.iter().map(|q| q.x).fold(f64::INFINITY, f64::min);
    assert!((min_x - 50.0).abs() < 1e-3, "{min_x}");
    let house = m.mass(drop.masses[2]).unwrap();
    assert!(matches!(house.shape, archisim_core::MassShape::Mesh(_)));
    assert!(m.face_paints().any(|(e, _, _)| e == house.id.0));
    // Empujar: the first block from 9 to 12 m, clicking on it and 3 m up.
    let id = a.id;
    h.app.set_tool(Tool::PushPull);
    h.click_at(p(56.0, 55.0));
    h.click_at(p(56.0, 58.0));
    assert!((h.model().mass(id).unwrap().height - 12.0).abs() < 0.05);
    // A side face pushed out 2 m: the contour grows.
    let before = archisim_core::signed_area(&h.model().mass(id).unwrap().outline());
    h.app.ed.push_mass_face(id, 2, 2.0).unwrap();
    let after = archisim_core::signed_area(&h.model().mass(id).unwrap().outline());
    assert!(after > before + 15.0, "{before} → {after}");
    assert!(matches!(
        h.model().mass(id).unwrap().shape,
        archisim_core::MassShape::Prism(_)
    ));
    // And a building: walls, slabs and roof.
    let n = h.app.ed.masses_to_buildings(&[id]).unwrap();
    assert!(n >= 6, "{n}");
    assert!(h.model().walls().count() >= 4);
    let ifc = archisim_ifc::export_ifc(h.model(), &Default::default());
    assert!(ifc.contains("IFCWALL"));
    // Undone: the building, the push, the side, the push, the place, the
    // volumes.
    for _ in 0..6 {
        h.app.ed.undo();
    }
    assert_eq!(h.model().masses().count(), 0);
}

/// A design piece as its manufacturer hands it out: the download's .zip
/// dropped on the window. The dialog takes the FBX inside (with its
/// texture next to it in the zip), says what else it brings, turns it
/// round and asks who made it; the type keeps it, its family goes to the
/// «Diseño» folder, and the IFC carries it in the standard manufacturer
/// property set.
#[test]
fn a_design_piece_from_its_manufacturers_zip() {
    let mut h = Harness::new(Editor::new_project());
    let zip = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../archisim-mesh/tests/fixtures/butaca.zip");
    h.app.open_files(vec![zip]);
    let imp = h.app.mesh_import.as_mut().expect("the dialog");
    let l = imp.read.as_ref().unwrap();
    assert_eq!(l.entry.as_deref(), Some("Butaca Ejemplo/FBX/butaca.fbx"));
    assert_eq!(l.models.len(), 2);
    let (lo, hi) = l.mesh.bounds();
    imp.name = "Butaca Uno".into();
    imp.turns = 1;
    imp.design = true;
    imp.maker.manufacturer = "Muebles Ejemplo".into();
    imp.maker.designer = "Ana Pérez".into();
    imp.maker.year = "1958".into();
    h.frame();
    h.app.import_mesh_now();
    for _ in 0..50 {
        if h.app.mesh_import.is_none() {
            break;
        }
        h.frame();
    }
    assert!(h.app.mesh_import.is_none(), "brought in");
    let t = h
        .app
        .object_settings
        .object_type
        .expect("the object tool takes it");
    let m = h.model();
    let maker = archisim_library::imported::maker_of(m, t).expect("who made it");
    assert_eq!(maker.manufacturer, "Muebles Ejemplo");
    let ty = m.object_type(t).unwrap();
    assert_eq!(m.family(ty.family).unwrap().def().folder, "Diseño");
    // Turned a quarter: its width is the file's depth.
    let (blo, bhi) = m.object_type_box(t).unwrap();
    assert!(((bhi[0] - blo[0]) - (hi[1] - lo[1]) as f64).abs() < 0.02);
    h.click_at(p(2.0, 2.0));
    assert_eq!(h.model().objects().count(), 1);
    let ifc = archisim_ifc::export_ifc(h.model(), &Default::default());
    assert!(ifc.contains("'Pset_ManufacturerTypeInformation'"));
    assert!(ifc.contains("IFCLABEL('Muebles Ejemplo')"));
    assert!(
        ifc.contains("'ArchiSim_Design'"),
        "the designer and the year"
    );
}

#[test]
fn vertices_added_dragged_and_removed() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    command(&mut h, "rellrect");
    command(&mut h, "0;0");
    command(&mut h, "4000;3000");
    let fill = drafts(&h)[0].clone();
    let area = |h: &Harness| archisim_draft::area(&drafts(h)[0].shape).unwrap();
    assert!((area(&h) - 12.0).abs() < 1e-9);
    h.key(Key::Escape);
    h.click_at(p(2.0, 1.0));
    assert!(h.app.ed.selection.contains(&Element::Draft(fill.id)));
    // Double click on the top edge: a fifth corner, the area unchanged.
    h.move_to(p(2.0, 3.0));
    for _ in 0..2 {
        h.button(PointerButton::Primary, true);
        h.button(PointerButton::Primary, false);
    }
    h.frame();
    let corners = |h: &Harness| match &drafts(h)[0].shape {
        archisim_core::Shape::Hatch(x) => x.loops[0].points.len(),
        _ => 0,
    };
    assert_eq!(corners(&h), 5);
    assert!((area(&h) - 12.0).abs() < 1e-9);
    // Dragged up a metre: a gable, two square metres more.
    h.time += 1.0;
    h.drag(p(2.0, 3.0), p(2.0, 4.0));
    assert!((area(&h) - 14.0).abs() < 1e-6, "{}", area(&h));
    // Picked with a click and taken away with Supr: back to the rectangle,
    // still there and still selected.
    h.click_at(p(2.0, 4.0));
    assert!(h.app.vertex.is_some());
    h.key(Key::Delete);
    assert_eq!(drafts(&h).len(), 1);
    assert_eq!(corners(&h), 4);
    assert!((area(&h) - 12.0).abs() < 1e-9);
    // With no vertex picked, Supr deletes the fill as before.
    h.click_at(p(2.0, 1.0));
    h.key(Key::Delete);
    assert!(drafts(&h).is_empty());
}

#[test]
fn offset_trim_hatch_and_move() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    command(&mut h, "rec");
    command(&mut h, "0;0");
    command(&mut h, "4000;3000");
    // EQUIDIST 500 outwards.
    command(&mut h, "eq");
    command(&mut h, "500");
    h.click_at(p(2.0, 0.0));
    h.click_at(p(2.0, -2.0));
    h.key(Key::Enter);
    let d = drafts(&h);
    assert_eq!(d.len(), 2);
    assert!((archisim_draft::area(&d[1].shape).unwrap() - 20.0).abs() < 1e-9);
    // A line across both, trimmed between them on the right.
    command(&mut h, "l");
    command(&mut h, "-2000;1500");
    command(&mut h, "6000;1500");
    h.key(Key::Enter);
    command(&mut h, "rr");
    h.click_at(p(4.25, 1.5));
    h.key(Key::Enter);
    let line = drafts(&h)
        .into_iter()
        .filter(|x| matches!(x.shape, archisim_core::Shape::Line { .. }))
        .count();
    // Cut in two: left part and right part.
    assert_eq!(line, 2);
    // A hatch with a click inside the inner rectangle (it has the line
    // pieces through it: the lower half).
    command(&mut h, "sb");
    h.click_at(p(1.0, 1.0));
    h.key(Key::Enter);
    let hatch = drafts(&h)
        .into_iter()
        .find(|x| matches!(x.shape, archisim_core::Shape::Hatch(_)))
        .expect("a hatch");
    let a = archisim_draft::area(&hatch.shape).unwrap();
    assert!((a - 6.0).abs() < 1e-6, "{a}");
    // Move everything 1 m right: window from right to left (crossing).
    h.drag(p(7.0, 4.0), p(-1.5, -1.0));
    assert_eq!(h.app.ed.selection.len(), drafts(&h).len());
    command(&mut h, "d");
    h.click_at(p(0.0, 0.0));
    command(&mut h, "@1000,0");
    assert!(h.app.ed.selection.is_empty());
    let moved = drafts(&h)
        .into_iter()
        .find(|x| matches!(x.shape, archisim_core::Shape::Hatch(_)))
        .unwrap();
    let (lo, _) = archisim_draft::bounds(&moved.shape, 0.05);
    assert!((lo.x - 1.0).abs() < 1e-9, "{lo:?}");
}

#[test]
fn texts_layers_and_drafting_properties() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    // A layer for texts, made current.
    let textos = h
        .app
        .ed
        .add_draw_layer(archisim_core::DrawLayer::new(
            "Textos",
            [0, 0, 200],
            0.25,
            archisim_core::LineStyle::Continuous,
        ))
        .unwrap();
    h.app.cad_settings.layer = textos;
    command(&mut h, "tx");
    h.click_at(p(1.0, 1.0));
    command(&mut h, "3,5");
    h.key(Key::Enter);
    assert_eq!(h.app.cad_want(), Some(crate::cad::Want::Text));
    h.frame();
    h.app
        .cad_feed(crate::cad::Input::Value("Salón\n25,40 m²".into()));
    h.key(Key::Escape);
    let t = drafts(&h).pop().expect("a text");
    assert_eq!(t.layer, textos);
    let archisim_core::Shape::Text(text) = &t.shape else {
        panic!()
    };
    assert_eq!(text.height, 3.5);
    assert_eq!(text.content.lines().count(), 2);
    // Selected, the palette shows it; the dialog of layers opens with CAPA.
    h.app.ed.selection = [Element::Draft(t.id)].into_iter().collect();
    h.frame();
    command(&mut h, "capa");
    assert!(h.app.show_layers);
    h.frame();
    // Hidden layer: its texts are not picked.
    let mut l = h.model().draw_layer(textos).unwrap().clone();
    l.visible = false;
    h.app.ed.set_draw_layer(l).unwrap();
    h.app.ed.selection.clear();
    assert!(crate::pick::elements_on_level(h.model(), h.app.ed.level)
        .iter()
        .all(|e| !matches!(e, Element::Draft(_))));
    // Every command starts and is left with Esc without trouble.
    for (name, _) in crate::cad::ALIASES {
        if let crate::cad::Launch::Command(c) = crate::cad::launch(name).unwrap() {
            h.app.start_command(c);
            h.move_to(p(2.0, 2.0));
            h.frame();
            h.key(Key::Escape);
            assert!(h.app.cad.is_none(), "{c}");
        }
    }
}

#[test]
fn sheets_views_and_drafting_on_paper() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.app.keys_autocad = true;
    let level = h.app.ed.level;
    // A new sheet opens in its tab, as paper fitted to the window.
    h.app.new_sheet();
    h.frame();
    h.frame();
    let sheet = h.model().sheets()[0].id;
    assert_eq!(h.app.mode, ViewMode::Sheet(sheet));
    assert_eq!(h.model().sheets()[0].number, "A-01");
    let paper = h.screen(p(0.841, 0.594)) - h.screen(p(0.0, 0.0));
    assert!(paper.x > 500.0, "{paper:?}");
    // A view of the level at 1:100, then moved by dragging it.
    let v = h
        .app
        .ed
        .add_viewport(archisim_core::NewViewport {
            sheet,
            level,
            section: None,
            axo: None,
            scale: 100.0,
            cut_plane: 1.0,
            crop: None,
            centre: p(0.3, 0.3),
        })
        .unwrap();
    h.frame();
    h.drag(p(0.3, 0.3), p(0.35, 0.32));
    let c = h.model().viewport(v).unwrap().centre;
    assert!(c.distance(p(0.35, 0.32)) < 0.002, "{c:?}");
    assert_eq!(h.app.sheet_sel, Some(super::sheet_ui::Placed::View(v)));
    // A line drawn on the paper belongs to the sheet, in paper metres.
    command(&mut h, "l");
    assert_eq!(h.app.mode, ViewMode::Sheet(sheet));
    h.click_at(p(0.62, 0.40));
    command(&mut h, "@100,0");
    h.key(Key::Escape);
    let line = drafts(&h).pop().expect("a line");
    assert_eq!(line.view, archisim_core::ViewRef::Sheet(sheet));
    let archisim_core::Shape::Line { a, b } = line.shape else {
        panic!("{:?}", line.shape)
    };
    assert!((b.x - a.x - 0.1).abs() < 1e-9, "{a:?} {b:?}");
    // Picked on the sheet and deleted with Supr.
    h.click_at(p(0.67, 0.40));
    assert_eq!(
        h.app.ed.selection.iter().next(),
        Some(&Element::Draft(line.id))
    );
    h.key(Key::Delete);
    assert!(h.model().draft(line.id).is_none());
    // Supr on a selected view takes it off the sheet; double click on it
    // opens its plan.
    h.click_at(p(0.35, 0.32));
    assert_eq!(h.app.sheet_sel, Some(super::sheet_ui::Placed::View(v)));
    h.move_to(p(0.35, 0.32));
    h.button(PointerButton::Primary, true);
    h.button(PointerButton::Primary, false);
    h.button(PointerButton::Primary, true);
    h.button(PointerButton::Primary, false);
    h.frame();
    assert_eq!(h.app.mode, ViewMode::Plan);
    assert_eq!(h.app.ed.level, level);
    // Back to the sheet from its tab; its framing was kept.
    h.app.open_view(TabKind::Sheet(sheet));
    h.frame();
    h.click_at(p(0.35, 0.32));
    h.key(Key::Delete);
    assert!(h.model().viewport(v).is_none());
    // Deleting the sheet closes its tab.
    h.app.ed.remove_sheet(sheet).unwrap();
    h.frame();
    h.frame();
    assert_eq!(h.app.mode, ViewMode::Plan);
    assert!(h.app.tabs.iter().all(|t| t.kind != TabKind::Sheet(sheet)));
}

#[test]
fn dxf_out_and_back_in_and_pdf_of_the_sheets() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.keys_autocad = true;
    command(&mut h, "l");
    h.click_at(p(0.0, 0.0));
    command(&mut h, "@4000,0");
    h.key(Key::Escape);
    let dir = std::env::temp_dir().join(format!("archisim-dxf-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dxf = dir.join("planta.dxf");
    let options = h.app.plan_export_options(50.0);
    h.app.ed.export_plan(&dxf, &options).unwrap();
    // Into a sheet: the line comes back at paper size (4 m → 4000 mm of
    // paper would be huge, but it is what the DXF says).
    h.app.new_sheet();
    h.frame();
    let sheet = h.model().sheets()[0].id;
    h.app.import_dxf_from(&dxf);
    h.app.confirm_dxf_import();
    // The line; the north arrow of the plan comes on its own layer.
    let on_sheet: Vec<_> = h
        .model()
        .drafts_in(archisim_core::ViewRef::Sheet(sheet))
        .filter(|d| {
            h.model()
                .draw_layer(d.layer)
                .is_none_or(|l| l.name != "A-NORTE")
        })
        .cloned()
        .collect();
    assert_eq!(
        on_sheet.len(),
        1,
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Importar DXF «planta.dxf»"));
    // Every sheet in one PDF.
    let pdf = dir.join("planos.pdf");
    h.app.ed.export_sheets(&pdf, &[sheet]).unwrap();
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn angular_radius_and_arc_dimensions() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.keys_autocad = true;
    for second in ["@4000,0", "@0,3000"] {
        command(&mut h, "l");
        h.click_at(p(0.0, 0.0));
        command(&mut h, second);
        h.key(Key::Escape);
    }
    command(&mut h, "dan");
    h.click_at(p(2.0, 0.0));
    h.click_at(p(0.0, 1.5));
    h.click_at(p(1.0, 1.0));
    let dims: Vec<archisim_core::Measure> = drafts(&h)
        .iter()
        .filter_map(|d| match d.shape {
            archisim_core::Shape::Dim(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(dims.len(), 1, "{:?}", h.app.cmdline.history);
    assert_eq!(archisim_draft::dims::label(&dims[0]), "90°");
    // A circle of 1,25 m: its radius and diameter.
    command(&mut h, "c");
    h.click_at(p(8.0, 2.0));
    command(&mut h, "1250");
    for (cmd, text) in [("dra", "R 1,25"), ("ddi", "Ø 2,50")] {
        command(&mut h, cmd);
        h.click_at(p(9.25, 2.0));
        h.click_at(p(10.5, 3.0));
        let last = drafts(&h).pop().unwrap();
        let archisim_core::Shape::Dim(m) = last.shape else {
            panic!("{:?}", last.shape)
        };
        assert_eq!(archisim_draft::dims::label(&m), text);
    }
    // Scaled ×2, the diameter dimension reads twice as much.
    let id = drafts(&h).pop().unwrap().id;
    h.app.ed.selection = [Element::Draft(id)].into_iter().collect();
    command(&mut h, "es");
    command(&mut h, "8000;2000");
    command(&mut h, "2");
    let archisim_core::Shape::Dim(m) = h.model().draft(id).unwrap().shape else {
        panic!()
    };
    assert_eq!(archisim_draft::dims::label(&m), "Ø 5,00");
}

#[test]
fn rooms_follow_walls_and_tags_follow_doors() {
    let (m, lvl, _) = crate::pick::tests::room();
    let mut h = Harness::new(Editor::with_model(m, None));
    h.app.ed.level = lvl;
    h.frame();
    h.app.keys_autocad = true;
    command(&mut h, "loc");
    h.click_at(p(3.0, 2.0));
    h.key(Key::Escape);
    let r = h.model().rooms().next().cloned().expect("a room");
    assert_eq!(r.number, "1");
    assert!(r.bounded);
    let before = r.area();
    assert!(before > 15.0 && before < 24.0, "{before}");
    // Every door and window tagged at once.
    command(&mut h, "eti");
    command(&mut h, "t");
    assert_eq!(h.model().tags().count(), 1);
    // The door slides half a metre: its tag goes with it.
    let tag_before = h.model().tags().next().unwrap().at;
    let door = h.model().openings().next().unwrap().clone();
    h.app
        .ed
        .move_opening(door.id, door.along + 0.5, door.sill)
        .unwrap();
    let tag_after = h.model().tags().next().unwrap().at;
    assert!(
        (tag_after.distance(tag_before) - 0.5).abs() < 1e-9,
        "{tag_before:?} → {tag_after:?}"
    );
    // The east wall moves out a metre: the room grows with it.
    let east = h
        .model()
        .walls()
        .find(|w| w.start.x > 5.9 && w.end.x > 5.9)
        .unwrap()
        .id;
    h.app.ed.selection = [Element::Wall(east)].into_iter().collect();
    let drag = crate::drag::Drag {
        grip: crate::drag::Grip::Body,
        from: p(6.0, 2.0),
        to: p(7.0, 2.0),
        variant: false,
    };
    h.app.ed.drag(&drag).unwrap();
    let after = h.model().room(r.id).unwrap().area();
    assert!(after > before + 3.0, "{before} → {after}");
    // The door goes: its tag too.
    let door = h.model().openings().next().unwrap().id;
    h.app.ed.selection = [Element::Opening(door)].into_iter().collect();
    h.app.ed.delete_selection().unwrap();
    assert_eq!(h.model().tags().count(), 0);
    // Picked by its stamp, its name changed in the palette.
    h.app.ed.selection.clear();
    h.click_at(r.label);
    assert_eq!(h.app.ed.selection.iter().next(), Some(&Element::Room(r.id)));
    let mut renamed = h.model().room(r.id).unwrap().clone();
    renamed.name = "Salón".into();
    h.app.ed.set_room(renamed, "Cambiar local").unwrap();
    h.frame();
    // In the IFC, as a space with its quantities.
    let ifc = archisim_ifc::export_ifc(h.model(), &Default::default());
    assert!(ifc.contains("IFCSPACE("), "no space");
    assert!(ifc.contains("'Salón'") || ifc.contains("Sal\\X2\\00F3\\X0\\n"));
    assert!(ifc.contains("'Qto_SpaceBaseQuantities'"));
}

#[test]
fn schedules_on_sheets_and_bc3() {
    let (m, lvl, _) = crate::pick::tests::room();
    let mut h = Harness::new(Editor::with_model(m, None));
    h.app.ed.level = lvl;
    h.frame();
    h.app.new_sheet();
    h.frame();
    let sheet = h.model().sheets()[0].id;
    // Dropped from the navigator onto the sheet shown.
    use super::sheet_drop::Drop;
    h.app.place_dropped(
        Drop::Table(archisim_core::ScheduleKind::Walls),
        "Muros",
        p(0.1, 0.5),
    );
    h.frame();
    let t = h.model().tables_on(sheet).next().unwrap().id;
    assert_eq!(h.model().table(t).unwrap().at, p(0.1, 0.5));
    let table =
        archisim_plan::schedules::table(h.model(), archisim_core::ScheduleKind::Walls, None);
    assert_eq!(table.rows.len(), 1);
    // Dragged by its middle.
    let (lo, hi) = super::sheet_ui::table_rect(h.model(), h.model().table(t).unwrap());
    let mid = (lo + hi) * 0.5;
    h.drag(mid, mid + p(0.05, -0.02));
    let at = h.model().table(t).unwrap().at;
    assert!(at.distance(p(0.15, 0.48)) < 0.002, "{at:?}");
    assert_eq!(h.app.sheet_sel, Some(super::sheet_ui::Placed::Table(t)));
    h.key(Key::Delete);
    assert!(h.model().table(t).is_none());
    // A plan at the scale of its tab, and the 3D view as an axonometric.
    h.app.place_dropped(Drop::Level(lvl), "Planta", p(0.2, 0.2));
    let plan = h.model().viewports_on(sheet).next().unwrap().clone();
    assert_eq!(plan.scale, h.app.tabs[0].scale);
    assert!(plan.axo.is_none());
    h.app
        .place_dropped(Drop::ThreeD, "La vista 3D", p(0.4, 0.2));
    let axo = h
        .model()
        .viewports_on(sheet)
        .find(|v| v.axo.is_some())
        .unwrap()
        .clone();
    // At a scale that fits the paper.
    assert!([50.0, 100.0, 200.0, 250.0, 500.0, 1000.0].contains(&axo.scale));
    assert!(axo.crop.is_some());
    h.frame();
    let svg = archisim_plan::sheet::render_sheet(h.model(), sheet, &Default::default());
    assert!(svg.contains("class=\"axo\""));
    assert_eq!(
        archisim_plan::sheet::viewport_title(h.model(), &axo),
        "VISTA 3D"
    );
    // Schedules and measurements in tabs of their own.
    use super::tabs::{SchedTab, TabKind};
    h.app.pick(super::toolbox::Pick::Action(
        super::toolbox::Action::Takeoff,
    ));
    h.frame();
    assert_eq!(h.app.mode, ViewMode::Schedule);
    assert_eq!(
        h.app.tabs[h.app.active_tab].kind,
        TabKind::Schedule(SchedTab::Takeoff)
    );
    h.app.open_view(TabKind::Schedule(SchedTab::Kind(
        archisim_core::ScheduleKind::Walls,
    )));
    h.frame();
    assert_eq!(h.app.tab_title(h.app.tabs[h.app.active_tab].kind), "Muros");
    // The budget.
    let dir = std::env::temp_dir().join(format!("archisim-bc3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    h.app.ed.export_bc3(&dir.join("m.bc3")).unwrap();
    let text = std::fs::read(dir.join("m.bc3")).unwrap();
    assert!(text.starts_with(b"~V|ArchiSim|FIEBDC-3/2016"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn escape_then_a_new_command_in_the_same_instant() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.keys_autocad = true;
    command(&mut h, "l");
    h.click_at(p(0.0, 0.0));
    // Esc and «c» arrive together: the line ends and CIRCULO starts.
    h.events.push(Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.events.push(Event::Text("c".into()));
    h.frame();
    h.key(Key::Enter);
    assert_eq!(h.app.cad.as_ref().map(|c| c.name()), Some("CIRCULO"));
}

/// Sections and elevations on sheets: placed from the sheet's panel with
/// their crop worked out once, drawn on the sheet, opened with a double
/// click; and exported on their own to PDF, DXF and SVG.
#[test]
fn sections_on_sheets_and_exported() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("s");
    h.click_at(p(-0.8, 4.0));
    h.click_at(p(12.8, 4.0));
    h.key(Key::Escape);
    let sec = h.model().sections().next().unwrap().id;
    h.app.new_sheet();
    h.frame();
    let sheet = h.model().sheets()[0].id;
    let v = h
        .app
        .place_view(
            sheet,
            super::sheet_ui::ViewChoice::Section(sec),
            100.0,
            Point2::new(0.2, 0.2),
        )
        .unwrap();
    let vp = h.model().viewport(v).unwrap().clone();
    assert_eq!(vp.section, Some(sec));
    let (lo, hi) = vp.crop.expect("a section view gets its crop");
    // The 12 m of the outline, and the level labels on the right.
    assert!(hi.x - lo.x > 12.0, "{lo:?} {hi:?}");
    assert_eq!(
        archisim_plan::sheet::viewport_title(h.model(), &vp),
        "SECCIÓN A"
    );
    let svg = archisim_plan::sheet::render_sheet(h.model(), sheet, &Default::default());
    assert!(
        svg.contains("id=\"cut\""),
        "the section is drawn on the sheet"
    );
    h.frame();
    // Exported on its own.
    let dir = std::env::temp_dir().join(format!("archisim-sec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let options = h.app.section_export_options(50.0);
    for ext in ["pdf", "dxf", "svg"] {
        let path = dir.join(format!("seccion.{ext}"));
        h.app.ed.export_section(&path, sec, &options).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        match ext {
            "pdf" => assert!(bytes.starts_with(b"%PDF")),
            "dxf" => assert!(String::from_utf8_lossy(&bytes).contains("AC1021")),
            _ => assert!(String::from_utf8_lossy(&bytes).contains("<svg")),
        }
    }
    // Deleting the section takes its view off the sheet.
    h.app.ed.selection = [Element::Section(sec)].into_iter().collect();
    h.app.ed.delete_selection().unwrap();
    assert_eq!(h.model().viewports().count(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The project's properties show where it is on the map; set, the IFC
/// carries it.
#[test]
fn georeference_in_the_project() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app
        .ed
        .set_georeference(Some(archisim_core::Georeference {
            crs: "EPSG:25829".into(),
            eastings: 680_000.0,
            northings: 4_119_000.0,
            height: 3.0,
        }))
        .unwrap();
    // Nothing selected: the project's properties, with the map group.
    h.app.ed.selection.clear();
    h.frame();
    h.frame();
    let dir = std::env::temp_dir().join(format!("archisim-geo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("geo.ifc");
    h.app
        .ed
        .export_ifc(&path, archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("IFCMAPCONVERSION("));
    h.app.ed.undo();
    assert!(h.model().georeference().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The library window: a door type saved from the project into a library
/// folder, loaded into another project, and the question when the project
/// has the same type with other values.
#[test]
fn library_window_loads_types() {
    use crate::editor::library::{save_type, scan};
    use archisim_core::{FamilyTypeRef, OnConflict};
    let dir = std::env::temp_dir().join(format!("archisim-libui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let a = Harness::new(Editor::new_project());
    let t = a.model().opening_types().find(|t| t.is_door()).unwrap().id;
    let (entry, version) = a.app.ed.catalog_entry(FamilyTypeRef::Opening(t)).unwrap();
    save_type(&scan(&dir), &entry, version).unwrap();
    let guid = a.model().opening_type(t).unwrap().guid.clone();
    // Another project: the window lists it and loads it.
    let mut b = Harness::new(Editor::new_project());
    b.app.library.set(scan(&dir));
    b.app.library.open = true;
    b.frame();
    // Every project's types have their own GlobalIds: this is a new one,
    // with a free name; loading it again changes nothing.
    let before = b.model().opening_types().count() + 1;
    b.app.load_from_library(0, 0, OnConflict::Ask);
    assert_eq!(b.model().opening_types().count(), before);
    b.app.load_from_library(0, 0, OnConflict::Ask);
    assert_eq!(b.model().opening_types().count(), before);
    // Changed in the project: the window asks.
    let bt = b
        .model()
        .opening_types()
        .find(|x| x.guid == guid)
        .unwrap()
        .id;
    b.app
        .ed
        .transact("w", |m| {
            let ty = m.opening_type(bt).unwrap().clone();
            let mut v = ty.values.clone();
            v.insert("width".into(), archisim_core::Value::Number(1.234));
            m.edit_family_type(bt, ty.family, v)
        })
        .unwrap();
    b.app.load_from_library(0, 0, OnConflict::Ask);
    assert_eq!(b.app.library.conflict(), Some((0, 0)));
    b.frame();
    b.app.load_from_library(0, 0, OnConflict::Rename);
    assert_eq!(b.model().opening_types().count(), before + 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The structural calculation window: it shows the actions of the site
/// and changes them in one undoable step.
#[test]
fn calc_window_shows_the_actions() {
    let mut h = Harness::new(Editor::new_project());
    h.app.calc.open = true;
    h.frame();
    let mut site = *h.app.ed.model().structural_site();
    site.snow_zone = 1;
    site.altitude = Some(800.0);
    h.app.ed.set_structural_site(site).unwrap();
    assert_eq!(
        h.app.ed.undo_label(),
        Some("Emplazamiento de la estructura")
    );
    h.frame();
    let model = h.app.ed.shown();
    let text = archisim_struct::structure_report(&model);
    // Zone 1 at 800 m: 1,2 kN/m².
    assert!(text.contains("sk = 1,20"), "{text}");
}

/// The code check window: the building's use is set there (one undoable
/// step), and a clic on a result selects its element in its plan.
#[test]
fn cte_window_checks_the_model() {
    use archisim_cte::{Status, Subject};
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let room = h
        .app
        .ed
        .transact("r", |m| {
            m.add_room(archisim_core::NewRoom {
                level,
                number: "1".into(),
                name: "Oficina".into(),
                outline: vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(6.0, 0.0),
                    Point2::new(6.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
                holes: Vec::new(),
                label: Point2::new(3.0, 2.0),
                bounded: false,
            })
        })
        .unwrap();
    h.app
        .ed
        .set_code_settings(archisim_core::CodeSettings {
            building_use: archisim_core::BuildingUse::Administrative,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(h.app.ed.undo_label(), Some("Uso del edificio (CTE)"));
    h.app.cte.open = true;
    h.frame();
    // A room with no door: it cannot be left.
    let report = h.app.cte.current(&h.app.ed);
    let fail = report
        .items
        .iter()
        .find(|i| i.status == Status::Fails && i.subject == Subject::Room(room))
        .expect("no way out")
        .clone();
    h.app.cte_pick(&fail);
    assert!(h.app.ed.selection.contains(&Element::Room(room)));
    h.frame();
    // Its occupancy, fixed in its properties.
    let mut r = h.model().room(room).unwrap().clone();
    r.occupancy = Some(0.0);
    h.app.ed.set_room(r, "o").unwrap();
    let report = h.app.cte.current(&h.app.ed);
    assert_eq!(report.levels[0].people, 0);
}

/// Grid lines by two clicks, named 1, 2… and A, B…; a pad where it is
/// clicked, a strip under the wall clicked, and the rest of the walls
/// founded at once from the contextual bar.
#[test]
fn grids_and_footings_are_drawn() {
    use archisim_core::FootingKind;
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("x");
    assert_eq!(h.app.tool, Tool::Grid);
    h.click_at(p(-1.0, -1.5));
    h.click_at(p(-1.0, 10.5));
    h.click_at(p(-2.0, 4.5));
    h.click_at(p(14.0, 4.5));
    let names: Vec<String> = h.model().grids().map(|g| g.name.clone()).collect();
    assert_eq!(names, ["1", "A"]);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    h.type_text("a");
    assert_eq!(h.app.tool, Tool::Footing);
    h.click_at(p(6.0, 4.5));
    assert!(matches!(
        h.model().footings().next().unwrap().kind,
        FootingKind::Pad { column: None, .. }
    ));
    h.app.choose_method("Corrida");
    h.click_at(p(6.0, 0.0));
    let strips = |h: &Harness| {
        h.model()
            .footings()
            .filter(|f| matches!(f.kind, FootingKind::Strip { wall: Some(_), .. }))
            .count()
    };
    assert_eq!(strips(&h), 1);
    // The same wall again: refused.
    h.click_at(p(7.0, 0.0));
    assert_eq!(strips(&h), 1);
    h.app.choose_method("Cimentar planta");
    assert_eq!(strips(&h), 4);
    // A tie beam by two points, chained.
    h.app.choose_method("Viga de atado");
    // Away from the bottom of the drawing, where the notice of Cimentar
    // planta is.
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-6.0, -8.0), p(18.0, 12.0), 0.0);
    h.click_at(p(3.0, -3.0));
    h.click_at(p(9.0, -3.0));
    h.key(Key::Escape);
    assert_eq!(h.model().footings().count(), 6);
    // Selected, it shows its properties; moved, it goes.
    h.key(Key::Escape);
    h.click_at(p(6.0, -3.0));
    assert!(matches!(
        h.app.ed.selection.iter().next(),
        Some(Element::Footing(_))
    ));
    h.frame();
}

/// A masterplan: the house drawn here saved as a project, loaded as a
/// module and placed three times (turned, and mirrored); the copies are
/// drawn and exported but are not elements of the masterplan; one is
/// selected by clicking inside it. With `ARCHISIM_TEST_OUT` set, leaves
/// `vivienda.archisim`, `masterplan.archisim` and `masterplan.ifc` there.
#[test]
fn masterplan_places_modules() {
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-modules-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    let mut house = Harness::new(Editor::new_project());
    draw_outline(&mut house);
    furnish(&mut house);
    let house_path = house
        .app
        .ed
        .save(Some(&dir.join("vivienda.archisim")))
        .unwrap();

    let mut h = Harness::new(Editor::new_project());
    h.app.ed.path = Some(dir.join("masterplan.archisim"));
    h.app.load_module_from(&house_path);
    assert_eq!(h.app.tool, Tool::Module);
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-15.0, -15.0), p(65.0, 25.0), 0.0);
    h.click_at(p(0.0, 0.0));
    // Space: the next one turned a quarter.
    h.key(Key::Space);
    h.click_at(p(30.0, 0.0));
    h.app.module_tool.rotation = 0.0;
    h.app.module_tool.mirror = true;
    h.click_at(p(50.0, 0.0));
    assert_eq!(h.model().modules().count(), 3);
    assert_eq!(h.model().walls().count(), 0);
    assert_eq!(h.app.ed.shown().walls().count(), 12);
    assert_eq!(h.app.ed.shown().openings().count(), 6);
    h.frame();
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    // Inside the first copy: the copy is selected, with its properties.
    h.click_at(p(6.0, 4.5));
    assert!(matches!(
        h.app.ed.selection.iter().next(),
        Some(Element::Module(_))
    ));
    h.frame();
    let path = h
        .app
        .ed
        .save(Some(&dir.join("masterplan.archisim")))
        .unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.model(), h.model());
    reopened
        .export_ifc(&dir.join("masterplan.ifc"), archisim_ifc::Schema::Ifc4x3)
        .unwrap();
    let ifc = std::fs::read_to_string(dir.join("masterplan.ifc")).unwrap();
    assert_eq!(ifc.matches("IFCWALL(").count(), 12);
    assert_eq!(ifc.matches("IFCDOOR(").count(), 3);
    // Deleted, the copy goes; the module stays, to place it again.
    h.key(Key::Delete);
    assert_eq!(h.model().modules().count(), 2);
    assert_eq!(h.model().module_sources().count(), 1);
}

/// Concepto: a rectangle face pushed up with the mouse, a mass by floors
/// typed, a parallel contour on top, a band along a path, a guide, a
/// material, and the mass turned into a building.
#[test]
fn concept_volumes_are_drawn_pushed_and_converted() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::{Action, Discipline, Pick};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -12.0), p(30.0, 16.0), 0.0);
    h.app.set_discipline(Discipline::Concept);
    // Arista, with the rectangle of the contextual bar: a face at once.
    h.app.pick(Pick::Concept(ConceptPick::Line));
    assert_eq!(h.app.tool, Tool::Mass);
    h.app.choose_method("Rectángulo");
    h.click_at(p(0.0, 0.0));
    h.click_at(p(10.0, 8.0));
    let face = h.model().masses().next().unwrap().id;
    assert!(h.model().mass(face).unwrap().is_face());
    // Empujar: taken, the mouse 4 m up the plan, clicked.
    h.app.pick(Pick::Concept(ConceptPick::Push));
    h.click_at(p(5.0, 4.0));
    h.move_to(p(5.0, 8.0));
    h.frame();
    h.click_at(p(5.0, 8.0));
    assert!((h.model().mass(face).unwrap().height - 4.0).abs() < 1e-6);
    // Masa: four corners, then pushed to 9 m typed (whole floors).
    h.app.pick(Pick::Concept(ConceptPick::Mass));
    for c in [
        p(14.0, 0.0),
        p(24.0, 0.0),
        p(24.0, 10.0),
        p(14.0, 10.0),
        p(14.0, 0.0),
    ] {
        h.click_at(c);
    }
    let mass = h
        .model()
        .masses()
        .find(|m| m.floor_height.is_some())
        .unwrap()
        .id;
    assert_eq!(h.model().mass(mass).unwrap().floors(), 3);
    h.app.pick(Pick::Concept(ConceptPick::Push));
    h.click_at(p(19.0, 5.0));
    h.type_text("12000");
    h.key(Key::Enter);
    assert_eq!(h.model().mass(mass).unwrap().floors(), 4);
    // Equidistancia: 1 m inside, on top.
    h.app.pick(Pick::Concept(ConceptPick::Offset));
    h.click_at(p(19.0, 5.0));
    h.type_text("-1000");
    h.key(Key::Enter);
    assert_eq!(h.model().masses().count(), 3);
    // Seguir: a band along two segments.
    h.app.pick(Pick::Concept(ConceptPick::Follow));
    h.click_at(p(0.0, -4.0));
    h.click_at(p(10.0, -4.0));
    h.click_at(p(10.0, -8.0));
    h.key(Key::Enter);
    assert!(h
        .model()
        .masses()
        .any(|m| matches!(m.shape, archisim_core::MassShape::Sweep { .. })));
    // Cinta: a guide.
    h.app.pick(Pick::Concept(ConceptPick::Tape));
    h.click_at(p(0.0, 12.0));
    h.click_at(p(24.0, 12.0));
    assert_eq!(h.model().drafts().count(), 1);
    // Pintar.
    let brick = h.model().materials().last().unwrap().id;
    h.app.mass_settings.material = brick;
    h.app.pick(Pick::Concept(ConceptPick::Paint));
    h.click_at(p(2.0, 2.0));
    // In plan, its top face (R19: one face, not the whole volume).
    assert_eq!(
        h.model().face_paint(face.0, archisim_core::FaceRef::Top),
        Some(brick)
    );
    h.frame();
    // Convertir: the mass selected becomes walls, slabs and a roof.
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Mass(mass)].into_iter().collect();
    h.frame();
    h.app.pick(Pick::Action(Action::Convert));
    assert_eq!(h.model().walls().count(), 16);
    assert_eq!(h.model().levels().len(), 5);
    assert!(!h.model().mass(mass).unwrap().building_outdated());
    h.frame();
    // The 3D draws the volumes.
    assert!(archisim_geom::solid::model_solids(h.model())
        .iter()
        .any(|s| matches!(s.owner, archisim_geom::solid::SolidOwner::Mass(_))));
}

/// Urbanismo: a plot by its corners and a road by its axis, with their
/// figures; a mass on the plot takes the plot's area and is checked
/// against its setback.
#[test]
fn plots_and_roads_are_drawn() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::{Discipline, Pick};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -20.0), p(50.0, 30.0), 0.0);
    h.app.set_discipline(Discipline::Site);
    h.type_text("y");
    assert_eq!(h.app.tool, Tool::Plot);
    for c in [
        p(0.0, 0.0),
        p(40.0, 0.0),
        p(40.0, 25.0),
        p(0.0, 25.0),
        p(0.0, 0.0),
    ] {
        h.click_at(c);
    }
    let plot = h.model().plots().next().unwrap();
    assert!((plot.area() - 1000.0).abs() < 1e-6);
    assert!((plot.setback - 3.0).abs() < 1e-9);
    h.frame();
    h.key(Key::Escape);
    h.type_text("w");
    assert_eq!(h.app.tool, Tool::Road);
    h.click_at(p(-5.0, -10.0));
    h.click_at(p(45.0, -10.0));
    h.key(Key::Enter);
    let road = h.model().roads().next().unwrap();
    assert!((road.length() - 50.0).abs() < 1e-6);
    // Sidewalk, kerb, parking, two lanes, parking, kerb, sidewalk (H6).
    assert_eq!(road.bands().len(), 8);
    h.frame();
    // A mass on the plot: its figures use the plot's area; one that
    // reaches the boundary leaves the setback.
    h.key(Key::Escape);
    // Closer, so the mass's corners, 1 m off the plot's edges, are not
    // taken onto them.
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(0.0, 0.0), p(22.0, 12.0), 0.0);
    h.app.pick(Pick::Concept(ConceptPick::Mass));
    for c in [
        p(1.0, 1.0),
        p(21.0, 1.0),
        p(21.0, 11.0),
        p(1.0, 11.0),
        p(1.0, 1.0),
    ] {
        h.click_at(c);
    }
    let m = h.model().masses().next().unwrap().clone();
    let f = m.figures(h.model().plot_area());
    assert!((f.plot_ratio.unwrap() - 0.6).abs() < 1e-9);
    assert_eq!(
        h.app.mass_setback(&m.outline()),
        Some("Se sale del retranqueo")
    );
    h.app.ed.selection = [Element::Mass(m.id)].into_iter().collect();
    h.frame();
    // Plot and road selected show their properties.
    h.app.ed.selection = [Element::Road(road_id(&h))].into_iter().collect();
    h.frame();
}

/// A pool by the edge of its water (paquete 8d): built with the usual
/// measurements and the palette's materials, its slope along the first
/// side; selected, its corner is dragged and it is moved; a terrain under
/// it is cut.
#[test]
fn pools_are_drawn_and_dig_the_ground() {
    use super::toolbox::{Discipline, Pick};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -10.0), p(20.0, 15.0), 0.0);
    h.app.set_discipline(Discipline::Site);
    h.app.pick(Pick::Tool(Tool::Pool));
    assert_eq!(h.app.tool, Tool::Pool);
    for c in [
        p(0.0, 0.0),
        p(8.0, 0.0),
        p(8.0, 4.0),
        p(0.0, 4.0),
        p(0.0, 0.0),
    ] {
        h.click_at(c);
    }
    let pool = h.model().pools().next().unwrap().clone();
    assert!((pool.area() - 32.0).abs() < 1e-6);
    assert!(pool.slope.abs() < 1e-9);
    assert!((pool.water_volume() - 48.0).abs() < 1e-6);
    let lining = h.model().material(pool.lining).unwrap().name.clone();
    assert_eq!(lining, "Gresite azul");
    assert_eq!(
        h.app.ed.selection.iter().next(),
        Some(&Element::Pool(pool.id))
    );
    h.frame();
    // Its properties show; its corner is dragged out.
    let hs = crate::drag::hotspots(h.model(), &h.app.ed.selection);
    assert_eq!(hs.len(), 4);
    let sel = h.app.ed.selection.clone();
    let r = h.app.ed.transact("Esquina", |m| {
        crate::drag::apply(
            m,
            &sel,
            &crate::drag::Drag {
                grip: crate::drag::Grip::PoolCorner {
                    pool: pool.id,
                    index: 2,
                },
                from: p(8.0, 4.0),
                to: p(9.0, 4.0),
                variant: false,
            },
        )
        .map(drop)
    });
    assert!(r.is_ok(), "{r:?}");
    let area = h.model().pool(pool.id).unwrap().area();
    assert!((area - 34.0).abs() < 1e-6, "{area}");
    // The plan draws it.
    h.frame();
}

/// Streets by type (H6): an avenue with planting strips, parking in
/// battery, build-outs and a crossing; trees planted in its strips.
#[test]
fn streets_by_type_with_trees() {
    use archisim_core::{Buildout, Crossing, ParkingMode, RoadBand};
    let mut h = Harness::new(Editor::new_project());
    let mut sec = archisim_core::road_presets()
        .into_iter()
        .find(|(n, _)| n.contains("Avenida"))
        .map(|(_, s)| s)
        .expect("an avenue preset");
    assert!(sec.strips.iter().any(|s| s.band == RoadBand::Planting));
    sec.parking = ParkingMode::Battery;
    sec.crossings.push(Crossing {
        at: 20.0,
        width: 4.0,
    });
    sec.buildouts.push(Buildout {
        left: true,
        from: 16.0,
        to: 24.0,
    });
    h.app.road_settings.section = sec;
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -30.0), p(70.0, 30.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    assert_eq!(h.app.tool, Tool::Road);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(60.0, 0.0));
    h.key(Key::Enter);
    let id = road_id(&h);
    let r = h.model().road(id).unwrap().clone();
    assert_eq!(r.section.crossings.len(), 1);
    h.app.ed.selection = [Element::Road(id)].into_iter().collect();
    h.frame();
    let n = h
        .app
        .ed
        .transact("Árboles", |m| {
            super::urban_ui::plant_road_trees(m, id, "Naranjo")
        })
        .unwrap();
    assert!(n >= 1, "{n}");
    assert!(h.model().plantings().count() >= 1);
    h.frame();
}

/// Bringing the surroundings (H7): cartography files dropped on the
/// window open their dialog; brought, the project gets masses, plots,
/// streets, trees and a terrain in one undo step.
#[test]
fn surroundings_from_cartography() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../archisim-carto/tests/fixtures");
    let files: Vec<std::path::PathBuf> = ["pueblo-catastro.gml", "pueblo.osm", "pueblo-mdt05.asc"]
        .iter()
        .map(|f| dir.join(f))
        .collect();
    let mut h = Harness::new(Editor::new_project());
    h.app.open_files(files);
    assert!(h.app.carto_import.is_some());
    h.frame();
    let c = h.app.carto_import.take().unwrap();
    assert_eq!(c.files.len(), 3);
    let r = h
        .app
        .ed
        .transact("Traer el entorno", |m| {
            archisim_library::carto::import_carto(m, &c.files, &c.options)
        })
        .unwrap();
    assert!(r.georeferenced);
    assert!(
        r.buildings > 20 && r.plots > 20 && r.roads >= 6 && r.trees > 10,
        "{r:?}"
    );
    assert_eq!(h.model().terrains().count(), 1);
    h.frame();
    h.app.ed.undo();
    assert_eq!(h.model().masses().count(), 0);
    assert!(h.model().georeference().is_none());
}

/// «Descargar el entorno»: the addresses for a georeferenced project are
/// asked one after the other (here answered with the sample files) and,
/// when they end, «Traer el entorno» opens with what arrived and says
/// what did not.
#[test]
fn surroundings_downloaded() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../archisim-carto/tests/fixtures");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
    let (gml, osm, asc) = (
        read("pueblo-catastro.gml"),
        read("pueblo.osm"),
        read("pueblo-mdt05.asc"),
    );
    // The project placed where the sample is.
    let mut placed = archisim_core::Model::new("T");
    placed.add_level("Planta baja", 0.0);
    archisim_library::carto::import_carto(
        &mut placed,
        &[("c.gml".into(), gml.clone())],
        &Default::default(),
    )
    .unwrap();
    let mut h = Harness::new(Editor::new_project());
    h.app
        .ed
        .transact("Emplazamiento", |m| {
            m.set_georeference(placed.georeference().cloned())
        })
        .unwrap();
    h.app.open_carto_download();
    h.frame();
    let opts = h.app.carto_download.as_ref().unwrap().options.clone();
    let requests = archisim_library::download::plan(h.model(), &opts).unwrap();
    let progress = std::sync::Mutex::new(super::carto_download_ui::Progress::default());
    super::carto_download_ui::run(&requests, &progress, |url, _form| {
        if url.contains("wfsBU") || url.contains("wfsCP") {
            Ok(gml.clone().into_bytes())
        } else if url.contains("overpass-api") {
            Err("el servicio responde 502 busy".into())
        } else if url.contains("pnoa") {
            Ok(green_png())
        } else if url.contains("xyz-mdt") {
            // Tiles of heights: all at 12,5 m.
            Ok(height_png(12.5))
        } else if url.contains("kumi") {
            // Overpass's other server, when the first is busy.
            Ok(osm.clone().into_bytes())
        } else {
            // The terrain, as the WCS sends it: in several parts.
            Ok(
                format!("--b\r\nContent-Type: application/asc\r\n\r\n{asc}\r\n--b--\r\n")
                    .into_bytes(),
            )
        }
    });
    let mut p = progress.into_inner().unwrap();
    assert!(p.finished && p.failures.is_empty(), "{:?}", p.failures);
    assert_eq!(p.done, requests.len());
    // One address that fails is told, not fatal.
    p.failures
        .push(("IGN".into(), "no responde".into(), "https://…".into()));
    h.app.carto_download.as_mut().unwrap().job =
        Some(std::sync::Arc::new(std::sync::Mutex::new(p)));
    h.frame();
    assert!(h.app.carto_download.is_none());
    let c = h.app.carto_import.take().expect("«Traer el entorno» opens");
    assert_eq!(c.notes.len(), 1);
    // Every answer but the picture and the tiles is a file; the tiles make
    // one terrain grid, the picture the orthophoto.
    let tiles = requests.iter().filter(|r| r.tile.is_some()).count();
    assert!(tiles >= 1);
    assert_eq!(c.files.len(), requests.len() - 1 - tiles + 1);
    assert!(c.orthophoto.is_some());
    let r = h
        .app
        .ed
        .transact("Traer el entorno", |m| {
            archisim_library::carto::import_carto(m, &c.files, &c.options)
        })
        .unwrap();
    assert!(!r.georeferenced);
    // The same buildings came in several files: each is brought once.
    let once = {
        let mut m = archisim_core::Model::new("T");
        m.add_level("Planta baja", 0.0);
        m.set_georeference(placed.georeference().cloned()).unwrap();
        archisim_library::carto::import_carto(&mut m, &[("c.gml".into(), gml.clone())], &c.options)
            .unwrap()
            .buildings
    };
    assert_eq!(r.buildings, once, "{r:?}");
    assert!(r.roads > 0 && r.trees > 0, "{r:?}");
    assert_eq!(h.model().terrains().count(), 1);
    let (name, png, bbox) = c.orthophoto.clone().unwrap();
    h.app
        .ed
        .transact("Ortofoto", |m| {
            archisim_library::carto::place_orthophoto(m, &name, png, bbox)
        })
        .unwrap();
    let o = h.model().orthophoto().unwrap();
    assert!((o.size().0 - 2.0 * c.options.radius).abs() < 1e-6);
    // In 3D, a picture over the ground.
    let solids = archisim_geom::solid::model_solids(h.model());
    assert!(solids
        .iter()
        .any(|s| s.owner == archisim_geom::solid::SolidOwner::Orthophoto));
}

/// A tile of heights of the IGN all at `h` metres.
/// Made-up answers of the geocoders, in their shape.
fn sample_geocoder(url: &str, _form: Option<&str>) -> Result<Vec<u8>, String> {
    if url.contains("/candidates?") {
        Ok(br#"[{"id":"1","province":"HUELVA","muni":"PUNTA UMBR\u00cdA","type":"portal","address":"ANCHA","tip_via":"CALLE","lat":37.1801,"lng":-6.9662,"portalNumber":12},
                {"id":"2","province":"HUELVA","muni":"HUELVA","type":"portal","address":"ANCHA","tip_via":"CALLE","lat":37.2610,"lng":-6.9480,"portalNumber":12}]"#
            .to_vec())
    } else if url.contains("pnoa") {
        Ok(green_png())
    } else {
        Err("no se llega al servicio".into())
    }
}

fn wait_for_search(h: &mut Harness) {
    for _ in 0..200 {
        h.frame();
        if h.app.carto_download.as_ref().unwrap().search.is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the search did not end");
}

#[test]
fn surroundings_found_by_address() {
    let mut h = Harness::new(Editor::new_project());
    assert!(h.model().georeference().is_none());
    h.app.open_carto_download();
    {
        let d = h.app.carto_download.as_mut().unwrap();
        d.fetch = sample_geocoder;
        // A cadastral reference one character short is said at once.
        d.query = "1234567AB1234".into();
        d.start_search();
        assert!(d.search.is_none());
        assert!(d.search_error.as_deref().unwrap().contains("14"));
        d.query = "Calle Ancha 12".into();
        d.start_search();
    }
    wait_for_search(&mut h);
    let d = h.app.carto_download.as_mut().unwrap();
    assert!(d.search_error.is_none(), "{:?}", d.search_error);
    assert_eq!(d.results.len(), 2);
    assert_eq!(d.results[0].municipality, "Punta Umbría (Huelva)");
    // Two places: nothing chosen until one is.
    assert!(d.chosen.is_none());
    d.choose(0);
    h.frame();
    // The project takes a georeference with its origin at the place.
    h.app.apply_chosen_place().unwrap();
    let g = h.model().georeference().cloned().unwrap();
    assert_eq!(g.crs, "EPSG:25829");
    let at = archisim_library::geocode::plan_point(h.model(), 37.1801, -6.9662).unwrap();
    assert!(at.x.abs() < 1.0 && at.y.abs() < 1.0, "{at:?}");
    let opts = h.app.carto_download.as_ref().unwrap().options.clone();
    assert!(opts.level_to_ground);
    assert!(archisim_library::download::plan(h.model(), &opts).is_ok());
    // One step of Deshacer.
    h.app.ed.undo();
    assert!(h.model().georeference().is_none());

    // A georeferenced project: round the place (it does not move) or
    // round its origin.
    h.app.ed.redo();
    let d = h.app.carto_download.as_mut().unwrap();
    d.choose(1);
    assert!(d.around_place);
    h.frame();
    h.app.apply_chosen_place().unwrap();
    assert_eq!(h.model().georeference(), Some(&g));
    let opts = h.app.carto_download.as_ref().unwrap().options.clone();
    assert!(!opts.level_to_ground);
    // Huelva is some 9 km north of Punta Umbría.
    assert!(
        (opts.centre.y - 9_000.0).abs() < 300.0 && opts.centre.x.abs() < 2_000.0,
        "{:?}",
        opts.centre
    );
    h.app.carto_download.as_mut().unwrap().around_place = false;
    h.frame();
    h.app.apply_chosen_place().unwrap();
    let opts = h.app.carto_download.as_ref().unwrap().options.clone();
    assert_eq!(opts.centre, archisim_core::Point2::new(0.0, 0.0));

    // No network: said, nothing broken.
    let d = h.app.carto_download.as_mut().unwrap();
    d.fetch = |_, _| Err("no se llega al servicio (Dns Failed)".into());
    d.query = "Plaza Mayor, Ningunsitio".into();
    d.start_search();
    wait_for_search(&mut h);
    let d = h.app.carto_download.as_ref().unwrap();
    assert!(d
        .search_error
        .as_deref()
        .unwrap()
        .contains("Comprueba la conexión"));
    assert!(d.results.is_empty());
}

fn height_png(h: f64) -> Vec<u8> {
    let v = ((h + 10_000.0) / 0.1).round() as u32;
    let px = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, 4, 4);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&px.repeat(16)).unwrap();
    }
    out
}

/// A PNG of 4 × 4 green pixels.
fn green_png() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, 4, 4);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&[60, 140, 50].repeat(16)).unwrap();
    }
    out
}

/// Two roads drawn across each other make a crossing with rounded
/// corners (U1); a road given a profile is drawn with its grades, and
/// its properties (with «Rasante») show.
#[test]
fn roads_cross_and_climb() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-40.0, -40.0), p(40.0, 40.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-30.0, 0.0), p(30.0, 0.0)), (p(0.0, -30.0), p(0.0, 30.0))] {
        h.type_text("w");
        assert_eq!(h.app.tool, Tool::Road);
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    assert_eq!(h.model().roads().count(), 2);
    let level = h.model().roads().next().unwrap().level;
    let js = archisim_geom::crossroads::junctions(h.model(), level);
    assert_eq!(js.len(), 1);
    assert_eq!(js[0].arms.len(), 4);
    h.frame();
    let id = h.model().roads().last().unwrap().id;
    let r = h.app.ed.transact("Rasante", |m| {
        m.edit_road(id, |r| {
            r.profile = vec![
                archisim_core::ProfilePoint {
                    at: 0.0,
                    z: 0.0,
                    curve: 0.0,
                },
                archisim_core::ProfilePoint {
                    at: 60.0,
                    z: 1.8,
                    curve: 0.0,
                },
            ]
        })
    });
    assert!(r.is_ok(), "{r:?}");
    assert!(h.model().road(id).unwrap().sloped());
    h.app.ed.selection = [Element::Road(id)].into_iter().collect();
    h.frame();
    // A change of section along it (U2): the sidewalks widen from 40 m.
    let r = h.app.ed.transact("Cambio", |m| {
        m.edit_road(id, |r| {
            let mut wide = r.section.strips.clone();
            for x in wide
                .iter_mut()
                .filter(|x| x.band == archisim_core::RoadBand::Sidewalk)
            {
                x.width = 4.0;
            }
            r.changes = vec![archisim_core::SectionChange {
                at: 40.0,
                transition: 8.0,
                strips: wide,
            }];
        })
    });
    assert!(r.is_ok(), "{r:?}");
    let road = h.model().road(id).unwrap().clone();
    assert!(road.section_at(50.0).width() > road.section_at(10.0).width() + 2.9);
    h.frame();
}

fn road_id(h: &Harness) -> archisim_core::RoadId {
    h.model().roads().next().unwrap().id
}

/// Spline: curved walls through clicked points and a slab with a free
/// edge. Elegir línea: a room on a closed polyline of the 2D drawing, a
/// railing along a line. The length and angle fields place the next point.
#[test]
fn splines_picked_lines_and_typed_points() {
    use super::methods_ui::DrawMethod;
    use archisim_core::{NewDraft, Polyline, Shape as DShape, ViewRef};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -5.0), p(30.0, 25.0), 0.0);
    // Walls along a spline: two curved walls.
    h.type_text("m");
    assert_eq!(h.app.tool, Tool::Wall);
    h.app.set_draw_method(DrawMethod::Spline);
    for c in [p(0.0, 0.0), p(5.0, 3.0), p(10.0, 0.0)] {
        h.click_at(c);
    }
    h.key(Key::Enter);
    assert_eq!(h.model().walls().count(), 2);
    assert!(h.model().walls().all(|w| w.bulge.abs() > 1e-6));
    // A slab with a free edge (closed spline).
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("f");
    h.app.set_draw_method(DrawMethod::Spline);
    for c in [p(14.0, 0.0), p(24.0, 0.0), p(24.0, 8.0), p(14.0, 8.0)] {
        h.click_at(c);
    }
    h.key(Key::Enter);
    let slab = h.model().slabs().next().unwrap();
    assert!(slab.outline.len() >= 24);
    // A closed polyline of the drawing becomes a room; a line a railing.
    let level = h.app.ed.level;
    h.app
        .ed
        .transact("Dibujo", |m| {
            let layer = m.draw_layers()[0].id;
            m.add_draft(NewDraft::new(
                ViewRef::Level(level),
                layer,
                DShape::Polyline(Polyline {
                    points: vec![p(0.0, 10.0), p(8.0, 10.0), p(8.0, 16.0), p(0.0, 16.0)],
                    bulges: vec![0.0; 4],
                    closed: true,
                    width: 0.0,
                }),
            ))?;
            m.add_draft(NewDraft::new(
                ViewRef::Level(level),
                layer,
                DShape::Line {
                    a: p(12.0, 12.0),
                    b: p(22.0, 12.0),
                },
            ))
            .map(drop)
        })
        .unwrap();
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("z");
    assert_eq!(h.app.tool, Tool::Zone);
    h.app.room_settings.wand = false;
    h.app.set_draw_method(DrawMethod::PickLine);
    h.click_at(p(4.0, 10.0));
    assert_eq!(h.model().rooms().count(), 1);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("b");
    assert_eq!(h.app.tool, Tool::Railing);
    h.app.set_draw_method(DrawMethod::PickLine);
    h.click_at(p(17.0, 12.0));
    assert_eq!(h.model().railings().count(), 1);
    // The length and angle fields: a wall of exactly 4 m at 90°.
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("m");
    h.click_at(p(0.0, 20.0));
    h.app.point_at(p(0.0, 24.0));
    h.key(Key::Escape);
    assert!(h
        .model()
        .walls()
        .any(|w| w.start.approx_eq(p(0.0, 20.0)) && w.end.approx_eq(p(0.0, 24.0))));
    h.frame();
}

/// Instalaciones: a cold water pipe and a supply duct drawn by their
/// points, a light and a socket placed with a click; moved, copied,
/// deleted, and written to the IFC as segments of their systems.
#[test]
fn services_are_drawn() {
    use super::toolbox::{Discipline, Pick};
    use archisim_core::{DeviceKind, ServiceSystem};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-2.0, -2.0), p(12.0, 10.0), 0.0);
    h.app.set_discipline(Discipline::Services);
    h.app.pick(Pick::Tool(Tool::Pipe));
    assert_eq!(h.app.tool, Tool::Pipe);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(6.0, 0.0));
    h.click_at(p(6.0, 4.0));
    h.key(Key::Enter);
    let pipe = h.model().runs().next().unwrap().clone();
    assert_eq!(pipe.system, ServiceSystem::ColdWater);
    assert!((pipe.length() - 10.0).abs() < 1e-6);
    assert!((pipe.height - pipe.width).abs() < 1e-12);
    h.frame();
    h.key(Key::Escape);
    h.app.pick(Pick::Tool(Tool::Duct));
    h.app.service_settings.duct_system = ServiceSystem::ExhaustAir;
    h.click_at(p(0.0, 8.0));
    h.click_at(p(10.0, 8.0));
    h.key(Key::Enter);
    let duct = h.model().runs().find(|r| r.is_duct()).unwrap().clone();
    assert_eq!(duct.system, ServiceSystem::ExhaustAir);
    assert!((duct.elevation - 2.6).abs() < 1e-9);
    h.frame();
    h.key(Key::Escape);
    h.app.pick(Pick::Device(DeviceKind::Light));
    assert_eq!(h.app.tool, Tool::Device);
    h.click_at(p(3.0, 3.0));
    h.app.pick(Pick::Device(DeviceKind::Socket));
    h.key(Key::Space);
    h.click_at(p(9.0, 0.0));
    let light = h
        .model()
        .devices()
        .find(|d| d.kind == DeviceKind::Light)
        .unwrap()
        .clone();
    assert!((light.elevation - 2.6).abs() < 1e-9);
    let socket = h
        .model()
        .devices()
        .find(|d| d.kind == DeviceKind::Socket)
        .unwrap()
        .clone();
    assert!((socket.elevation - 0.3).abs() < 1e-9);
    assert!((socket.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    h.frame();
    // Selected, they show their properties and are picked in the plan.
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(
        crate::pick::pick(h.model(), h.app.ed.level, p(3.0, 0.0), 0.05),
        Some(Element::Run(pipe.id))
    );
    for e in [
        Element::Run(pipe.id),
        Element::Run(duct.id),
        Element::Device(light.id),
    ] {
        h.app.ed.selection = [e].into_iter().collect();
        h.frame();
    }
    // Moved and copied as everything else.
    let t = archisim_draft::Transform::translate(archisim_core::Vec2::new(1.0, 0.0));
    let sel: std::collections::BTreeSet<Element> =
        [Element::Run(pipe.id), Element::Device(light.id)]
            .into_iter()
            .collect();
    let mut moved = h.model().clone();
    crate::xform::transform(&mut moved, &sel, &t, false).unwrap();
    assert!((moved.run(pipe.id).unwrap().path[0].x - 1.0).abs() < 1e-9);
    let r = h
        .app
        .ed
        .transact("Copiar", |m| crate::xform::transform(m, &sel, &t, true));
    assert_eq!(r.unwrap().len(), 2);
    assert_eq!(h.model().runs().count(), 3);
    assert_eq!(h.model().devices().count(), 3);
    // The IFC carries them in their systems, and reads them back.
    let ifc = archisim_ifc::export_ifc(h.model(), &archisim_ifc::ExportOptions::default());
    for class in [
        "IFCPIPESEGMENT(",
        "IFCDUCTSEGMENT(",
        "IFCLIGHTFIXTURE(",
        "IFCOUTLET(",
        "IFCDISTRIBUTIONSYSTEM(",
    ] {
        assert!(ifc.contains(class), "{class}");
    }
    let back = archisim_ifc::import_ifc(&ifc).unwrap();
    assert_eq!(back.model.runs().count(), 3, "{:?}", back.report);
    assert_eq!(back.model.devices().count(), 3);
    assert!(archisim_ifc::differences(h.model(), &back.model).is_empty());
    // Deleted with Supr.
    h.app.ed.selection = [Element::Device(socket.id)].into_iter().collect();
    h.key(Key::Delete);
    assert_eq!(h.model().devices().count(), 2);
}

/// Arista (R12): lines of the model that stay open, and close into a face
/// on their first point or with the edges already there; Spline open by
/// default (R16) and in the 2D drawing; the drawing orders of the bottom
/// bar show their variants in the contextual bar (R15).
#[test]
fn concept_edges_close_into_faces() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::{Discipline, Pick};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -12.0), p(30.0, 16.0), 0.0);
    h.app.set_discipline(Discipline::Concept);
    h.app.pick(Pick::Concept(ConceptPick::Line));
    assert_eq!(h.app.method_states()[0].0, "Línea");
    // An open line: an edge, not a face.
    h.click_at(p(0.0, 0.0));
    h.click_at(p(6.0, 0.0));
    h.click_at(p(6.0, 4.0));
    h.key(Key::Enter);
    assert_eq!(h.model().edges().count(), 1);
    assert_eq!(h.model().masses().count(), 0);
    // A second line from its end back to its start: the edges close a
    // face, and go.
    h.click_at(p(6.0, 4.0));
    h.click_at(p(0.0, 4.0));
    h.click_at(p(0.0, 0.0));
    h.key(Key::Enter);
    assert_eq!(h.model().edges().count(), 0);
    let face = h.model().masses().next().unwrap();
    assert!(face.is_face());
    assert!((archisim_core::signed_area(&face.outline()).abs() - 24.0).abs() < 1e-6);
    // Back on its first point: a face at once.
    h.click_at(p(10.0, 0.0));
    h.click_at(p(14.0, 0.0));
    h.click_at(p(14.0, 3.0));
    h.click_at(p(10.0, 0.0));
    assert_eq!(h.model().masses().count(), 2);
    h.frame();
    // Spline: open by default, an edge; on its first point, a face.
    h.app.choose_method("Spline");
    h.click_at(p(0.0, 8.0));
    h.click_at(p(4.0, 10.0));
    h.click_at(p(8.0, 8.0));
    h.key(Key::Enter);
    assert_eq!(h.model().edges().count(), 1);
    h.app.choose_method("Spline");
    h.click_at(p(12.0, 8.0));
    h.click_at(p(16.0, 10.0));
    h.click_at(p(20.0, 8.0));
    h.click_at(p(12.0, 8.0));
    assert_eq!(h.model().masses().count(), 3);
    // An edge selected shows its properties; deleted with Supr.
    h.key(Key::Escape);
    h.key(Key::Escape);
    let edge = h.model().edges().next().unwrap().id;
    h.app.ed.selection = [Element::Edge(edge)].into_iter().collect();
    h.frame();
    h.key(Key::Delete);
    assert_eq!(h.model().edges().count(), 0);
    // The 2D Spline of the bottom bar: a polyline of arcs through the
    // points; while it runs, its variants are in the contextual bar.
    h.app.keys_autocad = true;
    h.app.pick(Pick::Command("SPLINE"));
    assert_eq!(h.app.tool, Tool::Cad);
    h.frame();
    h.click_at(p(0.0, -6.0));
    h.click_at(p(5.0, -4.0));
    h.click_at(p(10.0, -6.0));
    h.key(Key::Enter);
    let d = h.model().drafts().last().unwrap();
    match &d.shape {
        archisim_core::Shape::Polyline(pl) => {
            assert!(!pl.closed);
            // Through the three points, with many in between.
            assert!(pl.points.len() > 10);
            for q in [p(0.0, -6.0), p(5.0, -4.0), p(10.0, -6.0)] {
                assert!(pl.points.iter().any(|x| x.distance(q) < 1e-6));
            }
        }
        other => panic!("{other:?}"),
    }
}

/// Where a model point is on the screen, in the 3D view.
fn screen_3d(h: &Harness, x: f64, y: f64, z: f64) -> Pos2 {
    let r = h.app.v3d.canvas;
    let s = h
        .app
        .v3d
        .camera
        .project_to_screen(
            glam::Vec3::new(x as f32, y as f32, z as f32),
            glam::Vec2::new(r.width(), r.height()),
        )
        .unwrap();
    Pos2::new(r.min.x + s.x, r.min.y + s.y)
}

/// R14: the tools work in the 3D view. A wall drawn by two clicks on the
/// ground; a face by its rectangle, pushed up with the mouse; a column
/// placed; Esc takes the arrow back without leaving the 3D view.
#[test]
fn tools_work_in_the_3d_view() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::Pick;
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.key(Key::F3);
    h.frame();
    h.frame();
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    // Looking down steeply, so the ground inside is not behind the walls.
    h.app.v3d.camera.pitch = 1.35;
    h.frame();
    let walls = h.model().walls().count();
    // A wall inside the outline, from (3, 3) to (9, 3), on the level.
    h.type_text("m");
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Wall));
    h.app.wall_tool.set_mode(crate::wall_tool::WallMode::Single);
    let a = screen_3d(&h, 3.0, 3.0, 0.0);
    let b = screen_3d(&h, 9.0, 3.0, 0.0);
    assert_eq!(super::ghost3d::ghost_triangles(&h.app), 0);
    h.click_screen(a);
    // R21: before the second click, the wall is seen in 3D as it will be.
    h.pos = b;
    h.events.push(Event::PointerMoved(b));
    h.frame();
    assert!(super::ghost3d::ghost_triangles(&h.app) >= 12);
    h.click_screen(b);
    assert_eq!(h.model().walls().count(), walls + 1);
    let w = h.model().walls().last().unwrap().clone();
    // A window over that wall is seen before it is placed, too.
    h.type_text("v");
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Window));
    let on = screen_3d(&h, 6.0, 3.0, 1.0);
    h.pos = on;
    h.events.push(Event::PointerMoved(on));
    h.frame();
    assert!(h.app.placement.is_some());
    assert!(super::ghost3d::ghost_triangles(&h.app) > 0);
    h.key(Key::Escape);
    let near = |q: Point2, x: f64, y: f64| (q.x - x).abs() < 0.1 && (q.y - y).abs() < 0.1;
    assert!(
        (near(w.start, 3.0, 3.0) && near(w.end, 9.0, 3.0))
            || (near(w.end, 3.0, 3.0) && near(w.start, 9.0, 3.0)),
        "{:?} {:?}",
        w.start,
        w.end
    );
    // A face, by its rectangle, then pushed up.
    h.app.pick(Pick::Concept(ConceptPick::Line));
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    h.app.choose_method("Rectángulo");
    h.click_screen(screen_3d(&h, 1.0, 5.0, 0.0));
    h.click_screen(screen_3d(&h, 4.0, 8.0, 0.0));
    let face = h.model().masses().next().unwrap().id;
    assert!(h.model().mass(face).unwrap().is_face());
    h.app.pick(Pick::Concept(ConceptPick::Push));
    h.click_screen(screen_3d(&h, 2.5, 6.5, 0.0));
    assert!(h.app.concept.push.is_some());
    // Up the screen: higher.
    let up = screen_3d(&h, 2.5, 6.5, 3.0);
    h.pos = up;
    h.events.push(Event::PointerMoved(up));
    h.frame();
    h.click_screen(up);
    let height = h.model().mass(face).unwrap().height;
    assert!((height - 3.0).abs() < 0.3, "{height}");
    // A column on the level.
    let columns = h.model().columns().count();
    h.type_text("i");
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Column));
    h.click_screen(screen_3d(&h, 8.0, 6.0, 0.0));
    assert_eq!(h.model().columns().count(), columns + 1);
    h.key(Key::Escape);
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Arrow));
}

/// R14, R18–R20: Pintar paints the face clicked: a side of a wall (in
/// plan, by the side clicked; in 3D, the face seen), one face of a volume,
/// or the zone of a façade between edges drawn up it in 3D; Quitar
/// pintura takes it off. The 3D shows the paint on that face only.
#[test]
fn faces_are_painted() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::Pick;
    use archisim_core::{FaceRef, FaceSide};
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    // (Not a green wall's, whose leaves would stand in front of the face.)
    let brick = h
        .model()
        .materials()
        .filter(|m| m.category != "vegetation")
        .last()
        .unwrap()
        .id;
    h.app.mass_settings.material = brick;
    h.app.pick(Pick::Concept(ConceptPick::Paint));
    // In plan: the west wall, clicked just east of its line.
    let west = h.model().walls().next().unwrap().clone();
    let mid = west.point_at(0.5, 0.0);
    h.click_at(mid + archisim_core::Vec2::new(0.1, 0.0));
    let painted: Vec<_> = h.model().face_paints().collect();
    assert_eq!(painted.len(), 1, "{painted:?}");
    let (e, face, m) = painted[0];
    assert_eq!((e, m), (west.id.0, brick));
    let inside = (west.end - west.start).cross(archisim_core::Vec2::new(0.1, 0.0)) > 0.0;
    let side = if inside {
        FaceSide::Exterior
    } else {
        FaceSide::Interior
    };
    assert_eq!(face, FaceRef::Wall(side));
    // The 3D shows the brick on that side only.
    let model = h.model().clone();
    let colour = model.material(brick).unwrap().cut_color;
    let mut painted_tris = 0;
    let mut plain = 0;
    for s in archisim_geom::solid::model_solids(&model)
        .iter()
        .filter(|s| s.owner == archisim_geom::solid::SolidOwner::Wall(west.id))
    {
        for t in &s.triangles {
            match archisim_geom::solid::painted_color(&model, s, t) {
                Some(c) => {
                    assert_eq!(c, colour);
                    painted_tris += 1;
                }
                None => plain += 1,
            }
        }
    }
    assert!(painted_tris > 0 && plain > painted_tris);
    // Quitar pintura, in plan, on the same side.
    h.app.paint_erase = true;
    h.click_at(mid + archisim_core::Vec2::new(0.1, 0.0));
    assert_eq!(h.model().face_paints().count(), 0);
    h.app.paint_erase = false;

    // In the 3D view, from the south: the south wall's outer face.
    h.key(Key::F3);
    h.frame();
    h.frame();
    assert_eq!((h.app.mode, h.app.tool), (ViewMode::ThreeD, Tool::Paint));
    h.app.v3d.camera.yaw = -1.3;
    h.app.v3d.camera.pitch = 0.35;
    h.frame();
    h.click_screen(screen_3d(&h, 6.0, -0.01, 1.5));
    let south = h
        .model()
        .walls()
        .find(|w| w.start.y.abs() < 1e-6 && w.end.y.abs() < 1e-6)
        .unwrap()
        .clone();
    assert_eq!(
        h.model()
            .face_paint(south.id.0, FaceRef::Wall(FaceSide::Exterior)),
        Some(brick)
    );
    // An edge drawn up the south façade, at x = 4: Arista, two clicks with
    // Mayús for the vertical.
    h.app.pick(Pick::Concept(ConceptPick::Line));
    h.click_screen(screen_3d(&h, 4.0, -0.001, 0.05));
    h.set_modifiers(Modifiers::SHIFT);
    let top = screen_3d(&h, 4.0, -0.001, 2.95);
    h.pos = top;
    h.events.push(Event::PointerMoved(top));
    h.frame();
    h.click_screen(top);
    h.set_modifiers(Modifiers::NONE);
    h.key(Key::Enter);
    let edge = h.model().edges().next().unwrap().clone();
    assert!(!edge.is_flat(), "{edge:?}");
    assert!((edge.points[0].x - 4.0).abs() < 0.05);
    // Painting west of it paints only that zone, in a second material.
    let stone = h.model().materials().find(|m| m.id != brick).unwrap().id;
    h.app.mass_settings.material = stone;
    h.app.pick(Pick::Concept(ConceptPick::Paint));
    h.click_screen(screen_3d(&h, 9.0, -0.01, 1.5));
    let zones: Vec<_> = h.model().paint_zones().cloned().collect();
    assert_eq!(zones.len(), 1, "{zones:?}");
    let area = archisim_core::signed_area(&zones[0].outline).abs();
    assert!(area > 1.0 && area < south.length() * south.height, "{area}");
    assert!(!archisim_geom::solid::paint_zone_triangles(h.model()).is_empty());
    // A volume: only its top is painted.
    h.key(Key::F2);
    let settings = crate::editor::MassSettings::new(h.model());
    let mass = h
        .app
        .ed
        .add_mass_outline(
            &settings,
            vec![p(2.0, 2.0), p(5.0, 2.0), p(5.0, 5.0), p(2.0, 5.0)],
        )
        .unwrap();
    assert_eq!(h.app.tool, Tool::Paint);
    h.click_at(p(3.5, 3.5));
    assert_eq!(
        h.model().face_paint(mass.0, FaceRef::Top),
        Some(stone),
        "{:?} {:?}",
        h.app.message.as_ref().map(|m| &m.text),
        h.app.mode
    );
    assert_ne!(h.model().mass(mass).unwrap().material, stone);
}

/// P1: a presentation style on the active plan (walls solid in its
/// colour, its paper) and a room's floor drawn with a pattern; the
/// «Estilos de presentación» window shows and edits them.
#[test]
fn presentation_styles_and_floor_fills() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    let bosque = h
        .model()
        .presentation_styles()
        .find(|s| s.name == "Bosque")
        .unwrap()
        .clone();
    h.app.view_style.presentation = Some(bosque.id);
    let level = h.app.ed.level;
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    let [r, g, b] = bosque.poche.unwrap();
    assert!(
        svg.contains(&format!("#{r:02x}{g:02x}{b:02x}")),
        "solid walls"
    );
    let [r, g, b] = bosque.background;
    assert!(
        svg.contains(&format!("#{r:02x}{g:02x}{b:02x}")),
        "the paper"
    );
    h.frame();
    // The window, with the style chosen, draws and edits it.
    h.app.presentation.open = true;
    h.app.presentation.selected = Some(bosque.id);
    h.frame();
    h.frame();
    let id = h
        .app
        .ed
        .add_presentation_style(archisim_core::PresentationStyle::new("Bosque"))
        .unwrap();
    assert_eq!(h.model().presentation_style(id).unwrap().name, "Bosque 2");
    h.frame();
    // A room with a wooden floor.
    let room = h
        .app
        .ed
        .transact("Local", |m| {
            m.add_room(archisim_core::NewRoom {
                level,
                number: "1".into(),
                name: "Salón".into(),
                outline: vec![p(1.0, 1.0), p(5.0, 1.0), p(5.0, 4.0), p(1.0, 4.0)],
                holes: Vec::new(),
                label: p(3.0, 2.5),
                bounded: false,
            })
        })
        .unwrap();
    let mut r = h.model().room(room).unwrap().clone();
    r.floor_fill = Some(archisim_core::FloorFill {
        pattern: archisim_core::HatchPattern::Stone,
        color: [90, 90, 90],
        background: Some([210, 205, 195]),
        scale: 1.0,
        angle: 0.0,
        origin: None,
    });
    h.app.ed.set_room(r, "Pavimento").unwrap();
    h.app.ed.selection = [Element::Room(room)].into_iter().collect();
    h.frame();
    // The working plan leaves the floor patterns out; a presentation
    // style draws them.
    h.app.view_style.presentation = None;
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(!svg.contains("floor-fills"));
    h.app.view_style.presentation = Some(id);
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(svg.contains("floor-fills"));
    assert!(svg.contains("#d2cdc3"));
    h.app.view_style.presentation = None;
    // P2: trees drawn as see-through canopies in a presentation view, each
    // its own; in the technical one too since v0.36 (their own drawing by
    // default), unless the type says «según el estilo».
    h.app
        .ed
        .transact("Árboles", |m| {
            let t = archisim_library::add_object_entry(m, "Árbol en flor 5 m")?;
            let mut v = m.object_type(t).unwrap().values.clone();
            v.insert(
                "plan_drawing".into(),
                archisim_core::Value::Text("según el estilo".into()),
            );
            m.set_object_type_values(t, v)?;
            for x in [20.0, 30.0] {
                m.add_object(archisim_core::NewObject {
                    level,
                    object_type: t,
                    position: p(x, 3.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                })?;
            }
            Ok(())
        })
        .unwrap();
    let technical = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(!technical.contains("fill-opacity"));
    let ad5 = h
        .model()
        .presentation_styles()
        .find(|s| s.name == "Blanco y negro")
        .unwrap()
        .id;
    h.app.view_style.presentation = Some(ad5);
    let shown = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(shown.contains("fill-opacity"), "see-through canopies");
    assert!(shown.contains("#e2a0b6"), "the blossom's colour");
    let ids: Vec<_> = h.model().objects().map(|o| o.id).collect();
    let canopy = |id| match &h
        .model()
        .object_presentation_symbol(id, 50.0)
        .unwrap()
        .unwrap()[0]
    {
        archisim_core::Mark::Polygon { points, .. } => points.clone(),
        other => panic!("{other:?}"),
    };
    assert_ne!(canopy(ids[0]), canopy(ids[1]), "each tree its own canopy");
    h.frame();
}

/// P3–P4: a presentation board of the level (title, plan, 3D view,
/// areas and the sun's path) in the view's style, with shadows; it goes
/// out as PNG.
#[test]
fn presentation_boards() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    let bosque = h
        .model()
        .presentation_styles()
        .find(|s| s.name == "Bosque")
        .unwrap()
        .clone();
    assert!(bosque.shadows);
    h.app.view_style.presentation = Some(bosque.id);
    h.frame();
    let sheets = h.model().sheets().len();
    h.app.new_presentation_sheet();
    h.frame();
    assert_eq!(h.model().sheets().len(), sheets + 1);
    let sheet = (*h.model().sheets().last().unwrap()).clone();
    assert_eq!(sheet.presentation, Some(bosque.id));
    assert_eq!(h.app.mode, ViewMode::Sheet(sheet.id));
    let views: Vec<_> = h.model().viewports_on(sheet.id).collect();
    assert!(views.len() >= 2, "plan and 3D");
    assert!(views
        .iter()
        .all(|v| v.style.presentation == Some(bosque.id)));
    assert!(h
        .model()
        .drafts_in(archisim_core::ViewRef::Sheet(sheet.id))
        .any(|d| matches!(&d.shape, archisim_core::Shape::Text(t) if t.content == "N")));
    let svg = archisim_plan::sheet::render_sheet(
        h.model(),
        sheet.id,
        &archisim_plan::sheet::SheetOptions::default(),
    );
    let [r, g, b] = bosque.background;
    assert!(
        svg.contains(&format!("rgb({r},{g},{b})")),
        "the sheet's paper"
    );
    assert!(svg.contains("fill-opacity"), "shadows");
    // As an image.
    let dir = std::env::temp_dir().join(format!("archisim-png-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("lamina.png");
    h.app.ed.export_sheets(&png, &[sheet.id]).unwrap();
    let bytes = std::fs::read(&png).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    // A3 at 200 dpi.
    assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 3307);
    let _ = std::fs::remove_dir_all(&dir);
    // The sun is the project's: day and hour.
    h.app
        .ed
        .set_sun(archisim_core::Sun {
            day: 355,
            hour: 12.0,
        })
        .unwrap();
    assert_eq!(h.model().sun().day, 355);
}

/// Antonio's review of the P block: Vegetación and Mobiliario urbano open
/// on their own part of the library; a tree's canopy is chosen tree by
/// tree; fills are drawn directly (rectangle, polygon, circle…) with
/// their opacity.
#[test]
fn vegetation_street_furniture_and_direct_fills() {
    use super::object_gallery::ObjectScope;
    use super::toolbox::Pick;
    let mut h = Harness::new(Editor::new_project());
    // Vegetación: the object tool with a tree, not furniture.
    h.app.pick(Pick::Objects(ObjectScope::Vegetation));
    h.frame();
    assert_eq!(h.app.tool, Tool::Object);
    let t = h.app.object_settings.object_type.unwrap();
    // A plant grown by ArchiSim (v0.37): an olive tree.
    assert_eq!(h.model().object_type(t).unwrap().name, "Olivo");
    h.click_at(p(2.0, 2.0));
    let tree = h.model().objects().last().unwrap().id;
    // Mobiliario urbano: a street lamp.
    h.app.pick(Pick::Objects(ObjectScope::Street));
    h.frame();
    let t = h.app.object_settings.object_type.unwrap();
    assert_eq!(h.model().object_type(t).unwrap().name, "Farola 4,5 m");
    assert_eq!(h.app.object_type_category(t), Some("Mobiliario urbano"));
    h.click_at(p(6.0, 2.0));
    assert_eq!(h.model().objects().count(), 2);
    // The tree drawn its own way, in a technical plan too.
    let own: archisim_core::Values = [
        (
            "drawing".to_string(),
            archisim_core::Value::Text("presentación".into()),
        ),
        (
            "style_own".to_string(),
            archisim_core::Value::Text("acuarela".into()),
        ),
        (
            "opacity_own".to_string(),
            archisim_core::Value::Number(0.35),
        ),
    ]
    .into_iter()
    .collect();
    h.app.ed.set_object_values(tree, own).unwrap();
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Object(tree)].into_iter().collect();
    h.frame();
    let level = h.app.ed.level;
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(svg.contains("fill-opacity"), "washes");
    h.key(Key::Escape);
    h.key(Key::Escape);
    // A fill drawn as a rectangle, half see-through, in one go.
    h.app.keys_autocad = true;
    h.app.cad_settings.hatch_pattern = archisim_core::HatchPattern::Stone;
    h.app.cad_settings.hatch_opacity = 0.5;
    h.app.start_command("RELLRECT");
    h.click_at(p(10.0, 0.0));
    h.click_at(p(14.0, 3.0));
    h.frame();
    let fill = h
        .model()
        .drafts()
        .find_map(|d| match &d.shape {
            archisim_core::Shape::Hatch(x) => Some(x.clone()),
            _ => None,
        })
        .expect("a fill");
    assert_eq!(fill.pattern, archisim_core::HatchPattern::Stone);
    assert!((fill.opacity - 0.5).abs() < 1e-9);
    assert!((archisim_core::signed_area(&fill.loops[0].points).abs() - 12.0).abs() < 1e-6);
    // A polygon fill: three clicks and Enter.
    h.app.start_command("RELLPOLIG");
    h.click_at(p(10.0, 5.0));
    h.click_at(p(14.0, 5.0));
    h.click_at(p(12.0, 8.0));
    h.key(Key::Enter);
    h.frame();
    let fills = h
        .model()
        .drafts()
        .filter(|d| matches!(d.shape, archisim_core::Shape::Hatch(_)))
        .count();
    assert_eq!(fills, 2);
    let svg = archisim_plan::render_plan(h.model(), level, &h.app.plan_export_options(50.0));
    assert!(svg.contains("fill-opacity=\"0.5\""));
}

/// Urbanismo → Vegetación places a plant grown by ArchiSim (an olive by
/// default); «Otra planta» grows another; Plantación plants along a line
/// drawn with clicks and inside an outline, and changing the planting
/// makes its plants again; the vivero opens and shows a species.
#[test]
fn plants_and_plantings() {
    use super::object_gallery::ObjectScope;
    use super::toolbox::{Discipline, Pick};
    use archisim_core::Arrangement;
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -20.0), p(60.0, 30.0), 0.0);
    h.app.set_discipline(Discipline::Site);
    h.app.pick(Pick::Objects(ObjectScope::Vegetation));
    assert_eq!(h.app.tool, Tool::Object);
    let olive = h.app.object_settings.object_type.unwrap();
    assert_eq!(h.model().object_type(olive).unwrap().name, "Olivo");
    assert!(h.model().type_grows(olive));
    h.click_at(p(5.0, 5.0));
    let tree = h
        .model()
        .objects()
        .find(|o| o.object_type == olive)
        .unwrap()
        .id;
    // Its plan and 3D come from the plant grown.
    assert!(h.model().object_plant(tree).is_some());
    assert!(archisim_geom::solid::object_solids(h.model(), tree).len() >= 2);
    let before = h.model().plant_look(tree).unwrap().seed;
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Object(tree)].into_iter().collect();
    h.frame();
    // Another plant of the same species.
    let mut v = h.model().object(tree).unwrap().values.clone();
    v.insert("plant_seed".into(), archisim_core::Value::Number(4242.0));
    h.app.ed.set_object_values(tree, v).unwrap();
    assert_ne!(h.model().plant_look(tree).unwrap().seed, before);

    // A planting along a line: twelve plants, seen before planting.
    h.key(Key::Escape);
    h.app.set_tool(Tool::Planting);
    h.app.planting_settings.count = 12;
    h.click_at(p(0.0, -10.0));
    h.click_at(p(20.0, -14.0));
    h.move_to(p(40.0, -10.0));
    h.click_at(p(40.0, -10.0));
    h.key(Key::Enter);
    let pl = h.model().plantings().next().unwrap().clone();
    assert_eq!(pl.members.len(), 12);
    assert_eq!(pl.arrangement, Arrangement::Line);
    assert!(h.app.ed.selection.contains(&Element::Planting(pl.id)));
    h.frame();
    // Fewer plants, more irregular: made again.
    h.app
        .ed
        .transact("t", |m| {
            m.edit_planting(pl.id, |x| {
                x.count = 5;
                x.spread = 0.8;
            })
        })
        .unwrap();
    assert_eq!(h.model().planting(pl.id).unwrap().members.len(), 5);
    assert_eq!(
        h.model()
            .objects()
            .filter(|o| h.model().planting_of(o.id) == Some(pl.id))
            .count(),
        5
    );
    // Moving the planting moves its plants.
    let first = h.model().planting(pl.id).unwrap().members[0];
    let at = h.model().object(first).unwrap().position;
    h.app.ed.selection = [Element::Planting(pl.id)].into_iter().collect();
    h.app
        .ed
        .transact("mover", |m| {
            crate::xform::transform(
                m,
                &[Element::Planting(pl.id)].into_iter().collect(),
                &archisim_draft::Transform::translate(p(0.0, 30.0)),
                false,
            )
        })
        .unwrap();
    let first = h.model().planting(pl.id).unwrap().members[0];
    let moved = h.model().object(first).unwrap().position;
    assert!((moved.y - at.y - 30.0).abs() < 1e-6, "{at:?} {moved:?}");
    // Deleting it deletes its plants.
    let n = h.model().objects().count();
    h.app
        .ed
        .transact("borrar", |m| m.remove_planting(pl.id).map(drop))
        .unwrap();
    assert_eq!(h.model().objects().count(), n - 5);

    // Inside an outline.
    h.app.set_tool(Tool::Planting);
    h.app.planting_settings.arrangement = Arrangement::Area;
    h.app.planting_settings.count = 20;
    h.app.planting_settings.smooth = false;
    for c in [p(30.0, 0.0), p(50.0, 0.0), p(50.0, 15.0), p(30.0, 15.0)] {
        h.click_at(c);
    }
    h.key(Key::Enter);
    let area = h.model().plantings().next().unwrap().clone();
    assert!(area.closed);
    assert_eq!(area.members.len(), 20);
    for m in &area.members {
        let q = h.model().object(*m).unwrap().position;
        assert!(
            q.x > 29.9 && q.x < 50.1 && q.y > -0.1 && q.y < 15.1,
            "{q:?}"
        );
    }
    // Saved and opened again: the same planting and plants.
    let text = archisim_file::to_string(h.model());
    let back = archisim_file::from_str(&text).unwrap();
    assert_eq!(back.plantings().count(), 1);
    assert_eq!(back.objects().count(), h.model().objects().count());

    // The vivero.
    h.app.open_vivero(Some(olive), Default::default());
    h.frame();
    h.frame();
    assert!(h.app.vivero.open);
    h.app
        .ed
        .set_object_type_value(
            olive,
            "crown_shape",
            archisim_core::Value::Text("columnar".into()),
        )
        .unwrap();
    h.frame();
}

/// Two people on one shared folder, each with their own window: what one
/// reserves the other can't touch, new walls are their author's, and both
/// end up with the same project after publishing and receiving.
#[test]
fn team_work_in_a_shared_folder() {
    let dir = std::env::temp_dir().join(format!("archisim-equipo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let wall_at = |h: &mut Harness, a: Point2, b: Point2| {
        h.key(Key::Escape);
        h.app.set_tool(Tool::Wall);
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Escape);
        h.key(Key::Escape);
    };

    // Antonio draws a wall and shares the project.
    let mut a = Harness::new(Editor::new_project());
    let canvas = a.app.canvas;
    a.app
        .view
        .fit_exact(canvas, p(-5.0, -5.0), p(25.0, 15.0), 0.0);
    wall_at(&mut a, p(0.0, 0.0), p(10.0, 0.0));
    let w1 = a.model().walls().next().unwrap().id;
    a.app.start_team(&dir, "Antonio", true);
    assert!(a.app.team.is_some(), "{:?}", a.app.message);
    assert!(dir.join(archisim_team::TEAM_FILE).is_file());
    a.app.team_reserve(&[w1.0]);
    a.frame();

    // Ana opens it: she has the wall, but can't delete Antonio's.
    let mut b = Harness::new(Editor::new_project());
    b.app
        .view
        .fit_exact(canvas, p(-5.0, -5.0), p(25.0, 15.0), 0.0);
    b.app.start_team(&dir, "Ana", false);
    assert!(b.app.team.is_some(), "{:?}", b.app.message);
    assert!(b.model().wall(w1).is_some());
    // The Equipo window opens on joining; out of the way of the clicks.
    b.app.team_ui.open = false;
    a.app.team_ui.open = false;
    for h in [&mut a, &mut b] {
        h.frame();
        h.app
            .view
            .fit_exact(canvas, p(-5.0, -5.0), p(25.0, 15.0), 0.0);
    }
    b.frame();
    b.frame_after(4.0);
    b.app.ed.selection = [Element::Wall(w1)].into_iter().collect();
    b.frame();
    b.key(Key::Delete);
    assert!(
        b.model().wall(w1).is_some(),
        "Antonio's wall is still there"
    );
    assert!(
        b.app
            .message
            .as_ref()
            .is_some_and(|m| m.error && m.text.contains("Antonio")),
        "{:?}",
        b.app.message
    );
    // She draws her own wall: it is hers.
    wall_at(&mut b, p(0.0, 8.0), p(10.0, 8.0));
    let w2 = b
        .model()
        .walls()
        .map(|w| w.id)
        .find(|w| *w != w1)
        .unwrap_or_else(|| panic!("{:?} {:?}", b.app.message, b.app.tool));
    b.frame();
    let team = b.app.team.as_ref().unwrap();
    assert!(team.session.me.owns_id(w2.0));
    assert!(team
        .session
        .reserved_by()
        .get("ana")
        .is_some_and(|s| s.contains(&w2.0)));
    b.app.team_ui.note = "Muro norte".into();
    b.app.team_sync(true);
    assert!(
        b.app.message.as_ref().is_some_and(|m| !m.error),
        "{:?}",
        b.app.message
    );

    // Antonio receives it, draws another wall and publishes.
    a.frame_after(4.0);
    assert_eq!(a.app.team.as_ref().unwrap().session.unreceived(), 1);
    a.app.team_sync(false);
    assert!(a.model().wall(w2).is_some());
    // He can't move Ana's wall either.
    let before = a.model().wall(w2).unwrap().start;
    let r = a.app.ed.transact("Mover", |m| {
        m.move_wall(w2, Point2::new(0.0, 9.0), Point2::new(10.0, 9.0))
    });
    assert!(r.is_err());
    assert_eq!(a.model().wall(w2).unwrap().start, before);
    wall_at(&mut a, p(10.0, 0.0), p(10.0, 8.0));
    a.frame();
    assert_eq!(a.model().walls().count(), 3);
    a.app.team_sync(true);
    b.app.team_sync(false);
    assert_eq!(
        archisim_team::doc_of(a.model()),
        archisim_team::doc_of(b.model())
    );
    // The window, the strip in Properties and the reservations in plan.
    b.app.team_ui.open = true;
    b.app.ed.selection = [Element::Wall(w1)].into_iter().collect();
    b.frame();
    b.frame();
    b.app.team_ui.open = false;
    // Ana asks for the wall; Antonio gets the request and releases it.
    b.app
        .team_send("antonio", "¿Me dejas el muro sur?", &[w1.0]);
    a.frame_after(4.0);
    assert_eq!(a.app.team.as_ref().unwrap().session.unread(), 1);
    assert!(a.app.team_release(Some(&[w1.0])));
    b.frame_after(4.0);
    b.app.team_reserve(&[w1.0]);
    b.key(Key::Delete);
    assert!(b.model().wall(w1).is_none(), "now it is hers to delete");
    // Saving keeps her working copy in the folder.
    b.app.save(false);
    assert!(dir.join("trabajo").join("ana.archisim").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Formas: a cylinder and a sphere drawn by clicks, a block, and the
/// operations offered with several volumes selected.
#[test]
fn round_forms_drawn_and_combined() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::Pick;
    use crate::editor::MassMode;
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -5.0), p(25.0, 15.0), 0.0);
    h.app.pick(Pick::Concept(ConceptPick::Form));
    assert_eq!(h.app.tool, Tool::Mass);
    assert_eq!(h.app.mass_settings.mode, MassMode::Cylinder);
    h.click_at(p(5.0, 5.0));
    h.click_at(p(7.0, 5.0));
    let cyl = h.model().masses().next().unwrap().id;
    assert!(matches!(
        h.model().mass(cyl).unwrap().shape,
        archisim_core::MassShape::Primitive(archisim_core::Primitive::Cylinder { .. })
    ));
    h.app.set_mass_mode(MassMode::Sphere);
    h.click_at(p(15.0, 5.0));
    h.click_at(p(16.0, 5.0));
    assert_eq!(h.model().masses().count(), 2);
    // A revolution: the axis, then the profile laid flat.
    h.app.set_mass_mode(MassMode::Revolution);
    h.click_at(p(20.0, 0.0));
    h.click_at(p(21.0, 0.0));
    h.click_at(p(21.5, 2.0));
    h.click_at(p(21.5, 2.0));
    assert_eq!(h.model().masses().count(), 3);
    // Both round forms selected: the operations show; joined, one solid.
    h.key(Key::Escape);
    let ids: Vec<_> = h.model().masses().map(|m| m.id).collect();
    h.app.ed.selection = [Element::Mass(ids[0]), Element::Mass(ids[1])]
        .into_iter()
        .collect();
    h.frame();
    h.frame();
    h.app
        .ed
        .combine_masses(ids[0], &[ids[1]], archisim_geom::csg::Op::Union)
        .unwrap();
    assert_eq!(h.model().masses().count(), 2);
    h.app.ed.selection = [Element::Mass(ids[0])].into_iter().collect();
    h.frame();
    h.app.mode = ViewMode::ThreeD;
    h.frame();
    h.frame();
}

/// The onboarding missions, done by clicking the control each step rings:
/// the first wall, doors and windows, a slab, the 3D, a level and a sheet.
/// Each step moves on by itself and the missions done are kept.
#[test]
fn onboarding_missions_by_clicks() {
    use super::missions_ui::marked;
    let mut h = Harness::new(Editor::new_project());
    let click_mark = |h: &mut Harness, key: &str| {
        h.frame();
        let r = marked(&h.ctx, key).unwrap_or_else(|| panic!("no control marked «{key}»"));
        h.click_screen(r.center());
    };
    let step = |h: &Harness| h.app.missions.progress.as_ref().map(|p| p.step);
    let target = |h: &Harness| {
        h.app
            .missions
            .progress
            .as_ref()
            .and_then(|p| p.current())
            .map(|s| s.target)
    };
    // The first wall: Arquitectura is already chosen, so it starts at the
    // tile.
    h.app.start_mission(0);
    h.frame();
    assert_eq!(target(&h), Some("tile:Muro"));
    click_mark(&mut h, "tile:Muro");
    assert_eq!(h.app.tool, Tool::Wall);
    assert_eq!(target(&h), Some("method:Rectángulo"));
    click_mark(&mut h, "method:Rectángulo");
    assert_eq!(step(&h), Some(3));
    h.click_at(p(0.0, 0.0));
    h.click_at(p(8.0, 6.0));
    assert_eq!(h.model().walls().count(), 4);
    assert!(h.app.missions.progress.as_ref().unwrap().finished());
    assert_eq!(h.app.prefs.missions_done, ["muro"]);
    // Doors and windows.
    h.app.start_mission(1);
    click_mark(&mut h, "tile:Puerta");
    h.click_at(p(4.0, 0.0));
    click_mark(&mut h, "tile:Ventana");
    h.click_at(p(4.0, 6.0));
    assert!(
        h.app.missions.progress.as_ref().unwrap().finished(),
        "{:?}",
        step(&h)
    );
    // A slab with the wand.
    h.app.start_mission(2);
    click_mark(&mut h, "tile:Forjado");
    click_mark(&mut h, "method:Varita");
    h.click_at(p(3.0, 3.0));
    assert_eq!(h.model().slabs().count(), 1);
    assert!(h.app.missions.progress.as_ref().unwrap().finished());
    // The 3D, from the Project tab of the navigator, and back.
    h.key(Key::Escape);
    h.app.nav_tab = super::navigator::NavTab::Model;
    h.app.start_mission(3);
    click_mark(&mut h, "seg:Proyecto");
    click_mark(&mut h, "nav:Vista 3D");
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    click_mark(&mut h, "tab:plan");
    assert!(h.app.missions.progress.as_ref().unwrap().finished());
    // A level above, opened from the navigator.
    h.app.start_mission(4);
    click_mark(&mut h, "button:Plantas…");
    assert!(h.app.show_levels);
    click_mark(&mut h, "button:Añadir planta encima");
    assert_eq!(h.model().levels().len(), 2);
    h.app.show_levels = false;
    click_mark(&mut h, "nav:planta-alta");
    assert!(
        h.app.missions.progress.as_ref().unwrap().finished(),
        "{:?}",
        step(&h)
    );
    // A sheet, with the ground floor dropped on it.
    h.app.start_mission(5);
    click_mark(&mut h, "button:+ Nuevo plano");
    assert_eq!(step(&h), Some(1));
    let ground = h.model().levels()[0].id;
    h.app.place_dropped(
        super::sheet_drop::Drop::Level(ground),
        "Planta baja",
        p(0.3, 0.3),
    );
    h.frame();
    assert!(h.app.missions.progress.as_ref().unwrap().finished());
    assert_eq!(
        h.app.prefs.missions_done.len(),
        crate::missions::MISSIONS.len()
    );
    // The card offers no next one; closing it ends the missions.
    h.app.missions.progress = None;
    h.frame();
    // A bigger text grows the whole window.
    h.app.prefs.text_size = crate::prefs::TextSize::Large;
    h.frame();
    h.frame();
    assert!((h.ctx.zoom_factor() - 1.2).abs() < 1e-3);
}

/// A road drawn by the edge of its sidewalk (chosen in the bar under the
/// tabs), its axis edited afterwards by dragging, adding and removing
/// points; a selected tree changes only among trees.
#[test]
fn roads_by_their_edge_edited_after_and_trees_among_trees() {
    use super::missions_ui::marked;
    use super::urban_ui::RoadReference;
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -30.0), p(60.0, 20.0), 0.0);
    h.type_text("w");
    assert_eq!(h.app.tool, Tool::Road);
    h.frame();
    let left = marked(&h.ctx, "reference:0").expect("reference buttons in the bar");
    h.click_screen(left.center());
    assert_eq!(h.app.road_settings.reference, RoadReference::LeftEdge);
    h.click_at(p(0.0, 0.0));
    h.move_to(p(40.0, 0.0));
    h.click_at(p(40.0, 0.0));
    h.key(Key::Enter);
    let r = h.model().roads().next().unwrap().clone();
    let half = r.section.width() / 2.0;
    // Drawn left to right along its left edge: the road lies below.
    assert!((r.axis[0].y + half).abs() < 1e-6, "{:?}", r.axis);
    assert!((r.length() - 40.0).abs() < 1e-6);
    // Edited after: the first point of the axis dragged.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Road(r.id)].into_iter().collect();
    h.frame();
    let a0 = r.axis[0];
    h.drag(a0, a0 + archisim_core::Vec2::new(0.0, -5.0));
    let axis = h.model().road(r.id).unwrap().axis.clone();
    assert!((axis[0].y - (a0.y - 5.0)).abs() < 1e-6, "{axis:?}");
    // The street eases back to its line by its other end (plasticity,
    // 0.108): it bends, its far end where it was.
    assert!(axis.last().unwrap().distance(r.axis[1]) < 1e-6);
    let n = axis.len();
    assert!(n > 2);
    // A double click on the axis adds a point; picked, Supr takes it away.
    let mid = h.model().road(r.id).unwrap().axis_at(30.0).0;
    h.move_to(mid);
    for _ in 0..2 {
        h.button(PointerButton::Primary, true);
        h.button(PointerButton::Primary, false);
    }
    h.time += 1.0;
    h.frame();
    assert_eq!(h.model().road(r.id).unwrap().axis.len(), n + 1);
    h.key(Key::Delete);
    assert_eq!(h.model().road(r.id).unwrap().axis.len(), n);
    assert!(h.model().road(r.id).is_some(), "the road stays");
    // A tree: its gallery keeps to vegetation, people and vehicles.
    h.key(Key::Escape);
    h.app.pick(super::toolbox::Pick::Objects(
        super::object_gallery::ObjectScope::Vegetation,
    ));
    h.click_at(p(10.0, 10.0));
    let tree = h.model().objects().next().unwrap().id;
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Object(tree)].into_iter().collect();
    h.frame();
    let t = h.model().object(tree).unwrap().object_type;
    assert_eq!(h.app.object_type_category(t), Some("Entorno"));
    assert_eq!(
        super::object_gallery::ObjectScope::of_category("Entorno"),
        Some(super::object_gallery::ObjectScope::Vegetation)
    );
    assert_eq!(
        super::object_gallery::ObjectScope::of_category("Mobiliario"),
        None
    );
}

/// Block 2 of Antonio's review: a level's look kept in the model (and
/// undone), a saved ceiling plan, a reference plane walls snap to, the
/// window «Visibilidad y gráficos» and the AD5 template.
#[test]
fn views_graphics_and_reference_planes() {
    use archisim_core::{Category, GraphicOverride, LayerLines, PlanKind};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-2.0, -2.0), p(14.0, 10.0), 0.0);
    let level = h.app.ed.level;
    // Walls white with their cavity only: kept with the level's plan.
    let mut style = h.app.view_style.clone();
    style.set_graphics(
        Category::Walls,
        GraphicOverride {
            cut_fill: Some([255, 255, 255]),
            patterns: false,
            layer_lines: LayerLines::Cavity,
            ..Default::default()
        },
    );
    h.app.view_style = style;
    h.frame();
    h.frame();
    assert_eq!(
        h.model()
            .level_style(level)
            .graphics(Category::Walls)
            .layer_lines,
        LayerLines::Cavity
    );
    // Undone, the view goes back too.
    h.app.ed.undo();
    h.frame();
    h.frame();
    assert!(h.app.view_style.overrides.is_empty());
    // The AD5 template from the starter library.
    let ad5 = h
        .model()
        .view_templates()
        .find(|t| t.name == "Blanco y negro")
        .map(|t| t.id)
        .expect("«Blanco y negro» template");
    h.app.apply_template(Some(ad5));
    h.frame();
    h.frame();
    assert_eq!(
        h.model()
            .level_style(level)
            .graphics(Category::Slabs)
            .surface_fill,
        Some([255, 255, 255])
    );
    // The window opens and draws every category.
    h.app.views.vg_open = true;
    h.frame();
    h.frame();
    h.app.views.vg_open = false;
    // A ceiling plan, saved and shown in its own tab.
    h.app.duplicate_view(PlanKind::Ceiling);
    h.frame();
    let id = h.app.active_saved().expect("a saved view");
    assert!(h.app.active_ceiling());
    assert_eq!(
        h.model().plan_view(id).unwrap().name,
        "Planta baja — techos"
    );
    // Its own scale, kept in the model.
    h.app.set_scale(100.0);
    h.frame();
    h.frame();
    assert_eq!(h.model().plan_view(id).unwrap().scale, 100.0);
    // Back to the level's own plan: its scale was 1:50.
    h.app.open_view(super::tabs::TabKind::Plan(level));
    h.frame();
    assert!(h.app.active_saved().is_none());
    // A reference plane, drawn with its tool.
    h.app.set_tool(Tool::RefPlane);
    h.click_at(p(4.0, -1.0));
    h.click_at(p(4.0, 9.0));
    assert_eq!(h.model().ref_planes().count(), 1);
    h.key(Key::Escape);
    h.key(Key::Escape);
    // A wall started near it starts on it.
    h.type_text("m");
    h.click_at(p(4.03, 2.0));
    h.click_at(p(10.0, 2.0));
    h.key(Key::Escape);
    let w = h.model().walls().next().expect("a wall");
    assert!((w.start.x - 4.0).abs() < 1e-6, "{:?}", w.start);
    // The sans lettering and the technical one both draw.
    h.app
        .ed
        .transact("Letra", |m| {
            m.graphics.font = archisim_core::TextFont::Technical;
            Ok(())
        })
        .unwrap();
    h.frame();
}

/// Bloque 3 de la revisión del 22/10/2026: before the click, the plan
/// shows the real drawing of what would be placed (a door in its cut
/// wall), and while dragging, what moves where it goes; the start screen
/// keeps the files opened and saved, the last first.
#[test]
fn plan_shows_what_is_placed_or_dragged() {
    let mut h = Harness::new(Editor::new_project());
    assert!(
        !h.app.start.open,
        "the tests start without the start screen"
    );
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.move_to(p(6.0, 4.0));
    assert!(super::ghost3d::plan_ghost_region(&h.app).is_none());
    // A door over the south façade.
    h.type_text("p");
    assert_eq!(h.app.tool, Tool::Door);
    h.move_to(p(6.0, 0.2));
    let (lo, hi) = super::ghost3d::plan_ghost_region(&h.app).expect("the door's ghost");
    assert!(
        lo.x < 5.5 && hi.x > 6.5 && lo.y < 0.0 && hi.y > 0.2,
        "{lo:?} {hi:?}"
    );
    assert!(super::ghost3d::plan_ghost_drawn(&h.app));
    h.click_at(p(6.0, 0.2));
    assert_eq!(h.model().openings().count(), 1);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.move_to(p(6.0, 4.0));
    assert!(super::ghost3d::plan_ghost_region(&h.app).is_none());
    // Dragging the door along its wall: the ghost covers where it was and
    // where it goes.
    h.click_at(p(6.0, 0.0));
    let door = h.model().openings().next().unwrap().id;
    assert!(h.app.ed.selection.contains(&Element::Opening(door)));
    h.move_to(p(6.0, 0.0));
    h.button(PointerButton::Primary, true);
    for x in [6.5, 7.5, 8.5, 9.0] {
        h.move_to(p(x, 0.0));
    }
    let (lo, hi) = super::ghost3d::plan_ghost_region(&h.app).expect("the drag's ghost");
    assert!(lo.x < 5.6 && hi.x > 9.4, "{lo:?} {hi:?}");
    h.button(PointerButton::Primary, false);
    h.frame();
    assert!(super::ghost3d::plan_ghost_region(&h.app).is_none());
    // The recent files.
    let mut recent = Vec::new();
    for f in ["/a.archisim", "/b.ifc", "/a.archisim"] {
        super::start_ui::remember(&mut recent, std::path::Path::new(f));
    }
    assert_eq!(recent, ["/a.archisim", "/b.ifc"]);
}

/// Bloque 4 de la revisión del 22/10/2026: a side of a volume pushed out
/// in plan (it stays a contour), its top divided and one part pushed up,
/// the volume twisted with a typed angle, a band with a tube's profile,
/// edges rounded from the contextual bar; all saved and opened again.
#[test]
fn concept_faces_divided_pushed_twisted_and_profiles() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::{Discipline, Pick};
    use archisim_core::MassShape;
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -12.0), p(30.0, 16.0), 0.0);
    h.app.set_discipline(Discipline::Concept);
    h.app.pick(Pick::Concept(ConceptPick::Line));
    h.app.choose_method("Rectángulo");
    h.click_at(p(0.0, 0.0));
    h.click_at(p(10.0, 8.0));
    let id = h.model().masses().next().unwrap().id;
    h.app.pick(Pick::Concept(ConceptPick::Push));
    h.click_at(p(5.0, 4.0));
    h.move_to(p(5.0, 8.0));
    h.click_at(p(5.0, 8.0));
    assert!((h.model().mass(id).unwrap().height - 4.0).abs() < 1e-6);
    // The east side, taken by its edge and pulled 2 m out.
    h.click_at(p(10.0, 4.0));
    assert!(h.app.concept.face_push.is_some(), "{:?}", h.app.message);
    h.move_to(p(12.0, 4.0));
    h.click_at(p(12.0, 4.0));
    let m = h.model().mass(id).unwrap();
    assert!(matches!(m.shape, MassShape::Prism(_)));
    assert!((archisim_core::signed_area(&m.outline()) - 96.0).abs() < 1e-6);
    // Dividir: a line across the top at x = 3.
    h.app.pick(Pick::Concept(ConceptPick::Divide));
    assert_eq!(h.app.tool, Tool::DivideFace);
    h.click_at(p(3.0, 1.0));
    h.click_at(p(3.0, 7.0));
    let m = h.model().mass(id).unwrap();
    let MassShape::Mesh(mesh) = &m.shape else {
        panic!("a solid now: {:?}", h.app.message);
    };
    assert_eq!(mesh.face_ids().len(), 7);
    // The eastern part pushed up 1 m.
    h.app.pick(Pick::Concept(ConceptPick::Push));
    h.click_at(p(8.0, 4.0));
    assert!(h.app.concept.face_push.is_some());
    h.move_to(p(8.0, 5.0));
    h.click_at(p(8.0, 5.0));
    assert!((h.model().mass(id).unwrap().height - 5.0).abs() < 1e-6);
    // Deformar: 45° typed.
    h.app.pick(Pick::Concept(ConceptPick::Deform));
    h.click_at(p(5.0, 4.0));
    h.type_text("45");
    h.key(Key::Enter);
    let d = h.model().mass(id).unwrap().deform.expect("twisted");
    assert!((d.twist.to_degrees() - 45.0).abs() < 1e-6);
    // Seguir with a tube.
    h.app.pick(Pick::Concept(ConceptPick::Follow));
    h.app.mass_settings.profile = crate::editor::SweepProfile::Preset(0);
    h.click_at(p(0.0, -4.0));
    h.click_at(p(10.0, -4.0));
    h.click_at(p(10.0, -8.0));
    h.key(Key::Enter);
    assert!(h.model().masses().any(|m| matches!(
        &m.shape,
        MassShape::Sweep {
            profile: Some(_),
            ..
        }
    )));
    // A face pushed into a volume, its edges rounded.
    h.app.pick(Pick::Concept(ConceptPick::Line));
    h.app.choose_method("Rectángulo");
    h.click_at(p(16.0, 0.0));
    h.click_at(p(22.0, 6.0));
    let block = h.model().masses().last().unwrap().id;
    h.app
        .ed
        .edit_mass("Altura", block, |x| x.height = 3.0)
        .unwrap();
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Mass(block)].into_iter().collect();
    h.app.round_selected_edges();
    assert!(h.model().mass(block).unwrap().finish.is_some());
    // Saved and opened, the same.
    let dir = std::env::temp_dir().join(format!("archisim-sculpt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = h.app.ed.save(Some(&dir.join("formas.archisim"))).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.model(), h.model());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Bloque 5: a wardrobe stretched by its handles in the 3D view, wider
/// and taller; its drawers and handles come from its family.
#[test]
fn objects_are_stretched_in_the_3d_view() {
    use super::grips3d::SizeKey;
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let t = h
        .model()
        .object_types()
        .find(|t| t.name == "Armario 120")
        .expect("the library's wardrobe")
        .id;
    let id = h
        .app
        .ed
        .transact("Armario", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Object(id)].into_iter().collect();
    h.key(Key::F3);
    h.frame();
    h.frame();
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    let handles = h.app.object_handles_3d();
    // Width (both sides), depth, height and the ring's knob.
    assert_eq!(handles.len(), 5, "{handles:?}");
    let drag = |h: &mut Harness, key: SizeKey, to: glam::DVec3| {
        let at = h
            .app
            .object_handles_3d()
            .into_iter()
            .find(|x| x.1 == key)
            .unwrap()
            .2;
        // Taken by its arrow, just outside the object.
        let canvas = h.app.v3d.canvas;
        let (base, dir) = h.app.handle_on_screen(canvas, key, at).unwrap();
        let from = base + dir * super::grips3d::ARROW_GRAB;
        let end = from + (screen_3d(h, to.x, to.y, to.z) - screen_3d(h, at.x, at.y, at.z));
        h.pos = from;
        h.events.push(Event::PointerMoved(from));
        h.frame();
        h.button(PointerButton::Primary, true);
        for k in 1..=6 {
            let q = from + (end - from) * (k as f32 / 6.0);
            h.pos = q;
            h.events.push(Event::PointerMoved(q));
            h.frame();
        }
        // While dragged, the object is drawn as it will be, before the
        // model changes.
        let before = h.app.ed.revision();
        assert!(h.app.v3d.has_overlay(), "no live preview");
        h.button(PointerButton::Primary, false);
        h.frame();
        assert!(!h.app.v3d.has_overlay());
        assert_ne!(h.app.ed.revision(), before);
        at
    };
    // The right side 0,6 m further: 0,6 m wider, the left side where it
    // was.
    let left = h
        .app
        .object_handles_3d()
        .into_iter()
        .find(|x| x.1 == SizeKey::Width(false))
        .unwrap()
        .2;
    let at = h
        .app
        .object_handles_3d()
        .into_iter()
        .find(|x| x.1 == SizeKey::Width(true))
        .unwrap()
        .2;
    drag(
        &mut h,
        SizeKey::Width(true),
        at + glam::DVec3::new(0.6, 0.0, 0.0),
    );
    let ty = h
        .model()
        .object_type(h.model().object(id).unwrap().object_type)
        .unwrap();
    let width = match ty.values.get("width") {
        Some(archisim_core::Value::Number(v)) => *v,
        other => panic!("{other:?}"),
    };
    assert!((width - 1.8).abs() < 0.03, "{width} {:?}", h.app.message);
    let left_now = h
        .app
        .object_handles_3d()
        .into_iter()
        .find(|x| x.1 == SizeKey::Width(false))
        .unwrap()
        .2;
    assert!(left_now.distance(left) < 0.02, "{left:?} {left_now:?}");
    // Its doors follow (the family's `stretch`): four of 45 cm, not two
    // of 90.
    assert_eq!(
        ty.values.get("doors"),
        Some(&archisim_core::Value::Number(4.0))
    );
    // The top 0,2 m up.
    let at = h
        .app
        .object_handles_3d()
        .into_iter()
        .find(|x| x.1 == SizeKey::Height)
        .unwrap()
        .2;
    drag(
        &mut h,
        SizeKey::Height,
        at + glam::DVec3::new(0.0, 0.0, 0.2),
    );
    let ty = h
        .model()
        .object_type(h.model().object(id).unwrap().object_type)
        .unwrap();
    let height = match ty.values.get("height") {
        Some(archisim_core::Value::Number(v)) => *v,
        other => panic!("{other:?}"),
    };
    assert!((height - 2.6).abs() < 0.03, "{height}");
}

/// The card's swatches give one piece of one object a colour of the cosy
/// palette: the other objects of its type keep theirs.
#[test]
fn swatches_paint_one_piece_of_one_object() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let t = h
        .model()
        .object_types()
        .find(|t| t.name == "Sofá de 3 plazas")
        .unwrap()
        .id;
    let mut ids = Vec::new();
    for x in [1.0, 4.0] {
        ids.push(
            h.app
                .ed
                .transact("Sofá", |m| {
                    m.add_object(archisim_core::NewObject {
                        level,
                        object_type: t,
                        position: p(x, 2.0),
                        rotation: 0.0,
                        base_offset: 0.0,
                    })
                })
                .unwrap(),
        );
    }
    // The upholstery is offered the palette's fabrics.
    let upholstery = h
        .app
        .object_materials(ids[0])
        .into_iter()
        .find(|m| m.0 == "mat")
        .expect("upholstery");
    let rec = super::cards::recommended(h.model(), "mat", archisim_core::MaterialId(upholstery.2));
    assert!(rec.iter().any(|c| c.name == "Terciopelo mostaza"));
    h.app
        .ed
        .paint_object_piece(ids[0], "mat", "Terciopelo mostaza")
        .unwrap();
    let m = h.model();
    let mat_of = |id| {
        let ty = m.object_type(m.object(id).unwrap().object_type).unwrap();
        match ty.values.get("mat") {
            Some(archisim_core::Value::Material(x)) => m
                .material(archisim_core::MaterialId(*x))
                .unwrap()
                .name
                .clone(),
            _ => String::new(),
        }
    };
    assert_eq!(mat_of(ids[0]), "Terciopelo mostaza");
    assert_ne!(mat_of(ids[1]), "Terciopelo mostaza");
    // One step back undoes it.
    h.app.ed.undo();
    assert_eq!(h.model().object(ids[0]).unwrap().object_type, t);
}

/// In the Maqueta, W A S D walk the camera along the ground and Q E move
/// it down and up; the letters do not start tools there.
#[test]
fn maquette_walks_with_wasd() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    assert!(h.app.maquette);
    h.frame();
    let hold = |h: &mut Harness, key: Key, frames: usize| {
        h.events.push(Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        });
        h.events
            .push(Event::Text(format!("{key:?}").to_lowercase()));
        for _ in 0..frames {
            h.frame();
        }
        h.events.push(Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Default::default(),
        });
        h.frame();
    };
    let before = h.app.v3d.camera;
    hold(&mut h, Key::W, 10);
    let moved = h.app.v3d.camera.target - before.target;
    assert!(moved.length() > 0.1, "{moved:?}");
    assert!(moved.z.abs() < 1e-6);
    assert!(moved.dot(before.forward()) > 0.0);
    assert_eq!(h.app.tool, Tool::Arrow);
    let z = h.app.v3d.camera.target.z;
    hold(&mut h, Key::E, 10);
    assert!(h.app.v3d.camera.target.z > z);
    hold(&mut h, Key::Q, 20);
    assert!(h.app.v3d.camera.target.z < z);
    assert_eq!(h.app.tool, Tool::Arrow);
}

/// In Técnica, W A S D fly with the right button held over the 3D view
/// (`docs/INTERFAZ.md` §12.5); let go, the letters are orders again. The
/// right button turns about what is under the cursor, and the view keeps
/// near the model.
#[test]
fn technical_3d_flies_with_the_right_button() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.key(Key::F3);
    h.frame();
    h.frame();
    let canvas = h.app.v3d.canvas;
    h.pos = canvas.center();
    h.events.push(Event::PointerMoved(h.pos));
    h.frame();
    let hold = |h: &mut Harness, key: Key, frames: usize| {
        h.events.push(Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        });
        h.events
            .push(Event::Text(format!("{key:?}").to_lowercase()));
        for _ in 0..frames {
            h.frame();
        }
        h.events.push(Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Default::default(),
        });
        h.frame();
    };
    let before = h.app.v3d.camera;
    h.button(PointerButton::Secondary, true);
    hold(&mut h, Key::W, 10);
    h.button(PointerButton::Secondary, false);
    let moved = h.app.v3d.camera.target - before.target;
    assert!(moved.length() > 0.1, "{moved:?}");
    assert!(moved.dot(before.forward()) > 0.0);
    assert_eq!(h.app.tool, Tool::Arrow, "the letters flew, no tool");
    // Without the button, M is the wall again.
    h.type_text("m");
    assert_eq!(h.app.tool, Tool::Wall);
    // The wheel never takes the view far from the model.
    h.key(Key::Escape);
    for _ in 0..60 {
        h.events.push(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        h.frame();
    }
    assert!(
        h.app.v3d.camera.distance < 200.0,
        "{}",
        h.app.v3d.camera.distance
    );
}

/// After choosing in the catalog (a card keeps the keyboard focus), Esc
/// still leaves the tool in the Maqueta's 3D view.
#[test]
fn escape_works_after_clicking_a_card() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    assert!(h.app.maquette);
    h.frame();
    h.app.catalog_take(super::maquette_ui::CatalogAct::Object(
        super::object_gallery::ObjectPick::Library("Sofá de 3 plazas"),
    ));
    assert_eq!(h.app.tool, Tool::Object, "{:?}", h.app.message);
    // The card just clicked has the focus.
    h.ctx
        .memory_mut(|m| m.request_focus(egui::Id::unique("a card")));
    h.frame();
    let mid = h.app.v3d.canvas.center();
    h.pos = mid;
    h.events.push(Event::PointerMoved(mid));
    h.frame();
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
}

/// The ring on the floor turns an object to any angle: in steps of 15°
/// while dragged, with the object drawn turned before it is let go, about
/// its middle.
#[test]
fn objects_turn_with_the_ring_in_3d() {
    use super::grips3d::SizeKey;
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let t = h
        .model()
        .object_types()
        .find(|t| t.name == "Armario 120")
        .expect("the library's wardrobe")
        .id;
    let id = h
        .app
        .ed
        .transact("Armario", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Object(id)].into_iter().collect();
    h.key(Key::F3);
    h.frame();
    h.frame();
    let (c, r, a0) = h.app.turn_ring(id).unwrap();
    // Close up on it, the ring in view.
    let canvas = h.app.v3d.canvas;
    h.app.v3d.camera.fit(
        glam::Vec3::new(0.0, 0.0, 0.0),
        glam::Vec3::new(4.0, 4.0, 2.5),
        canvas.width() / canvas.height(),
    );
    h.frame();
    let knob = h
        .app
        .object_handles_3d()
        .into_iter()
        .find(|x| x.1 == SizeKey::Turn)
        .expect("a turn knob")
        .2;
    // Along the ring to 37° further: 30° once snapped.
    let from = screen_3d(&h, knob.x, knob.y, knob.z);
    h.pos = from;
    h.events.push(Event::PointerMoved(from));
    h.frame();
    h.button(PointerButton::Primary, true);
    for k in 1..=8 {
        let a = a0 + (37.0_f64).to_radians() * k as f64 / 8.0;
        let q = c + glam::DVec3::new(r * a.cos(), r * a.sin(), 0.0);
        let q = screen_3d(&h, q.x, q.y, q.z);
        h.pos = q;
        h.events.push(Event::PointerMoved(q));
        h.frame();
    }
    assert!(
        h.app.v3d.has_overlay(),
        "not drawn turned while dragged: {:?} {from:?} {:?}",
        h.app.object_grip,
        h.app.v3d.canvas
    );
    assert!(h.model().object(id).unwrap().rotation.abs() < 1e-9);
    h.button(PointerButton::Primary, false);
    h.frame();
    let rot = h.model().object(id).unwrap().rotation;
    assert!(
        (rot.to_degrees() - 30.0).abs() < 0.5,
        "{}",
        rot.to_degrees()
    );
    // It turns about its middle (the middle of the ring), not about its
    // insertion point at the back.
    let m = crate::drag::object_middle(h.model(), id).unwrap();
    assert!(
        (m.x - c.x).abs() < 1e-6 && (m.y - c.y).abs() < 1e-6,
        "{m:?} {c:?}"
    );
}

/// Bloque 6: a tree's type takes its plan symbol from a DXF, stretched to
/// the tree's size, and the plan draws it instead of the family's.
#[test]
fn object_types_take_plan_symbols_from_dxf() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let t = h
        .model()
        .object_types()
        .find(|t| t.name.starts_with("Árbol"))
        .expect("a tree in the library")
        .id;
    let id = h
        .app
        .ed
        .transact("Árbol", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(3.0, 3.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    let before =
        archisim_plan::render_plan(h.model(), level, &archisim_plan::PlanOptions::default());
    let dir = std::env::temp_dir().join(format!("archisim-symbol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pino.dxf");
    std::fs::write(
        &path,
        "0\nSECTION\n2\nENTITIES\n0\nCIRCLE\n8\nCOPA\n62\n3\n10\n500\n20\n500\n30\n0\n40\n2000\n\
0\nLINE\n8\nCOPA\n10\n-1500\n20\n500\n30\n0\n11\n2500\n21\n500\n31\n0\n0\nENDSEC\n0\nEOF\n",
    )
    .unwrap();
    // (A tree of the library is drawn with its drawing of the 2D library.)
    let had = h.model().object_type(t).and_then(|x| x.symbol.clone());
    h.app.set_symbol_from(t, &path);
    let sym = h
        .model()
        .object_type(t)
        .and_then(|x| x.symbol.clone())
        .unwrap_or_else(|| panic!("{:?}", h.app.message));
    assert!(sym.fit, "vegetation is stretched to its size");
    assert_eq!(sym.items.len(), 2);
    let after =
        archisim_plan::render_plan(h.model(), level, &archisim_plan::PlanOptions::default());
    assert_ne!(before, after);
    // Saved and opened, the same; undone, the family's again.
    let file = h.app.ed.save(Some(&dir.join("s.archisim"))).unwrap();
    assert_eq!(Editor::open(&file).unwrap().model(), h.model());
    h.app.ed.undo();
    assert_eq!(h.model().object_type(t).unwrap().symbol, had);
    let _ = id;
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn render_makes_a_picture_from_the_camera() {
    let mut h = Harness::new(Editor::new_project());
    h.app.render.quality = super::render_ui::RenderQuality::Draft;
    h.app.start_render();
    assert!(h.app.render.busy());
    let start = std::time::Instant::now();
    while h.app.render.busy() && start.elapsed().as_secs() < 120 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        h.frame();
    }
    let img = h.app.render.image.as_ref().expect("a picture");
    assert_eq!(img.width, 800);
    assert_eq!(img.rgb.len(), img.width * img.height * 3);
    assert!(h.app.render.open);
}

#[test]
fn budget_takes_a_price_from_a_bank() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let wt = h.app.ed.model().wall_types().next().unwrap().id;
    h.app
        .ed
        .transact("m", |m| {
            m.add_wall(archisim_core::NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let dir = std::env::temp_dir().join(format!("archisim-bank-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("banco.bc3");
    std::fs::write(
        &path,
        "~V|x|FIEBDC-3/2016|Banco|1|ANSI|\r\n~C|B##||Banco de prueba|0|010126|0|\r\n\
         ~D|B##|FFQ010\\1\\1\\|\r\n~C|FFQ010|m2|Hoja de ladrillo|20,5|010126|0|\r\n\
         ~T|FFQ010|Hoja de partición de ladrillo hueco doble.|\r\n",
    )
    .unwrap();
    h.app.open_price_bank(&path);
    let bank = h.app.budget.bank.as_ref().unwrap();
    assert_eq!(bank.name, "Banco de prueba");
    let c = bank.search("ladrillo", Some("m2"), 5)[0].clone();
    let key = archisim_plan::schedules::measurements(h.app.ed.model())
        .into_iter()
        .find(|c| c.0 == "01")
        .unwrap()
        .2[0]
        .key
        .clone();
    h.app.set_item_price(
        &key,
        Some(archisim_core::PriceConcept {
            code: c.code,
            unit: c.unit,
            summary: c.summary,
            price: c.price,
            text: c.text,
            bank: "Banco de prueba".into(),
            pieces: Vec::new(),
        }),
    );
    assert_eq!(h.app.ed.undo_label(), Some("Precio de partida"));
    assert!((h.app.ed.model().price_of(&key).unwrap().price - 20.5).abs() < 1e-9);
    // The tab draws it (4 × 2,5 m² at 20,50 €).
    h.app.open_view(super::tabs::TabKind::Schedule(
        super::tabs::SchedTab::Takeoff,
    ));
    h.frame();
    h.frame();
    let out = dir.join("p.bc3");
    h.app.ed.export_bc3(&out).unwrap();
    let text: String = std::fs::read(&out)
        .unwrap()
        .iter()
        .map(|b| *b as char)
        .collect();
    assert!(
        text.contains("~C|FFQ010|m2|Hoja de ladrillo|20.5|"),
        "{text}"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// Dormers (bloque K): with the roof tool's «Buhardilla» method a click on
/// a plane puts a gabled dormer there, looking down the slope; «Ventana de
/// cubierta» a roof window; they are selected and deleted on their own,
/// the roof's covering adds tiles and gutters, and undo takes it all back.
#[test]
fn dormers_with_the_roof_tool() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    let pb = h.app.ed.level;
    h.app.ed.add_level("Cubierta", 3.0).unwrap();
    h.app.ed.level = pb;
    h.frame();
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("t");
    h.click_at(p(6.0, 4.5));
    let r = h.model().roofs().next().unwrap().id;
    h.app
        .ed
        .set_roof_kind(r, crate::editor::RoofKind::Gable, 0.55)
        .unwrap();
    // A point 60 cm up each sloping plane, in the middle of its side.
    let spots: Vec<Point2> = {
        let roof = h.model().roof(r).unwrap();
        let n = roof.outline.len();
        (0..n)
            .filter(|i| roof.slopes[*i].is_some())
            .map(|i| {
                let (a, b) = (roof.outline[i], roof.outline[(i + 1) % n]);
                let u = (b - a).normalized().unwrap();
                a + (b - a) * 0.5 + u.perp_left() * 0.6
            })
            .collect()
    };
    assert_eq!(spots.len(), 2);
    h.app.choose_method("Buhardilla");
    assert_eq!(
        h.app.roof_settings.dormer,
        Some(archisim_core::DormerKind::Gable)
    );
    let before = h.model().roofs().count();
    h.click_at(spots[0]);
    let roof = h.model().roof(r).unwrap().clone();
    assert_eq!(roof.dormers.len(), 1, "{:?}", h.app.message);
    assert_eq!(h.model().roofs().count(), before, "no new roof");
    assert!(roof.dormer_shape(&roof.dormers[0]).is_some());
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Dormer(r, 0)]
    );
    // Dragged along the roof with the arrow: it stays on its plane.
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Dormer(r, 0)].into_iter().collect();
    h.frame();
    let at = |h: &Harness| {
        let roof = h.model().roof(r).unwrap();
        roof.dormer_frame(&roof.dormers[0]).unwrap().origin
    };
    let before_drag = at(&h);
    h.drag(
        spots[0] + archisim_core::Vec2::new(0.0, 0.6),
        spots[0] + archisim_core::Vec2::new(1.5, 0.6),
    );
    assert!(
        at(&h).distance(before_drag + archisim_core::Vec2::new(1.5, 0.0)) < 0.05,
        "{:?} → {:?} {:?}",
        before_drag,
        at(&h),
        h.app.message
    );
    h.type_text("t");
    // A roof window on the other plane, a little to the side.
    h.app.choose_method("Ventana de cubierta");
    h.click_at(spots[1] + archisim_core::Vec2::new(-2.0, 0.0));
    assert_eq!(
        h.model().roof(r).unwrap().dormers.len(),
        2,
        "{:?}",
        h.app.message
    );
    // In 3D: the dormers are their own solids and the roof has their holes.
    let solids = archisim_geom::solid::model_solids(h.model());
    assert!(solids
        .iter()
        .any(|s| s.owner == archisim_geom::solid::SolidOwner::Dormer(r, 0)));
    // Tiles and gutters.
    let gutter = h.model().default_gutter();
    h.app
        .ed
        .set_roof_covering(
            r,
            archisim_core::RoofCovering {
                tiles: Some(archisim_core::TileKind::Mixed),
                tile_material: None,
                gutter,
            },
        )
        .unwrap();
    assert!(!archisim_geom::roof_parts::tile_solids(h.model(), r).is_empty());
    // The roof window goes alone with Supr.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Dormer(r, 1)].into_iter().collect();
    h.key(Key::Delete);
    assert_eq!(h.model().roof(r).unwrap().dormers.len(), 1);
    assert_eq!(h.model().roofs().count(), 1);
    h.app.ed.undo();
    assert_eq!(h.model().roof(r).unwrap().dormers.len(), 2);
}

/// The Maqueta (docs/MAQUETA.md): Tab enters it, in the 3D view, with the
/// walls cut away and the grid; the catalog's «Habitación» draws four
/// walls with their floor and room; the eyedropper and the card's quarter
/// turn and copy work on what is selected; Tab goes back with the same
/// selection.
#[test]
fn maquette_environment() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    assert!(h.app.maquette);
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    assert_eq!(h.app.v3d.cutaway, super::view3d_ui::Cutaway::Front);
    assert!(h.app.ground_grid);
    // The cut: 1.20 m over the level, the walls in front at 30 cm; no
    // section box.
    let cut = h.app.v3d.cut_rule().unwrap();
    assert!((cut.top - 1.2).abs() < 1e-6);
    assert!((cut.front.unwrap().low - 0.3).abs() < 1e-6);
    assert!(h.app.v3d.clip_box().is_none());
    h.frame();
    // A room from the catalog, drawn in the plan.
    h.app.catalog_take(super::maquette_ui::CatalogAct::Room);
    assert_eq!(h.app.tool, Tool::Wall);
    assert!(h.app.room_walls);
    h.frame();
    h.key(Key::F4);
    assert!(!h.app.maquette);
    assert_eq!(h.app.mode, ViewMode::Plan);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(5.0, 4.0));
    let m = h.model();
    assert_eq!(m.walls().count(), 4, "{:?}", h.app.message);
    assert_eq!(m.slabs().count(), 1, "{:?}", h.app.message);
    assert_eq!(m.rooms().count(), 1, "{:?}", h.app.message);
    // One Undo takes the whole room back, and Redo brings it again.
    assert_eq!(h.app.ed.undo_label(), Some("Habitación"));
    h.app.ed.undo();
    assert_eq!(h.model().walls().count(), 0);
    assert_eq!(h.model().slabs().count(), 0);
    assert_eq!(h.model().rooms().count(), 0);
    h.app.ed.redo();
    assert_eq!(h.model().rooms().count(), 1);
    // A sofa from the catalog (loaded from the library), placed; the
    // card turns and copies it.
    {
        h.app.catalog_take(super::maquette_ui::CatalogAct::Object(
            super::object_gallery::ObjectPick::Library("Sofá de 3 plazas"),
        ));
        assert_eq!(h.app.tool, Tool::Object, "{:?}", h.app.message);
        let t = h.app.object_settings.object_type.unwrap();
        h.click_at(p(2.5, 2.0));
        let o = h.model().objects().next().map(|o| (o.id, o.rotation));
        let (id, rot) = o.expect("a sofa placed");
        h.key(Key::Escape);
        h.app.ed.selection = [Element::Object(id)].into_iter().collect();
        h.app.eyedropper(Element::Object(id));
        assert_eq!(h.app.tool, Tool::Object);
        assert_eq!(h.app.object_settings.object_type, Some(t));
        h.key(Key::Escape);
        h.app.ed.selection = [Element::Object(id)].into_iter().collect();
        h.app.card_turn_pub();
        let turned = h.model().object(id).unwrap().rotation;
        assert!((turned - rot - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        h.app.card_duplicate_pub();
        assert_eq!(h.model().objects().count(), 2);
    }
}

/// In the Maqueta, a room drawn in the 3D view by two clicks on the
/// ground: four walls, their floor and their room.
/// A sofa dragged in 3D near a corner: its back against one wall and its
/// side pulled to the other, with its clear distances to the walls shown
/// while it moves (C3).
#[test]
fn moved_in_3d_into_a_corner_with_clearances() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    h.frame();
    h.app.v3d.cutaway = super::view3d_ui::Cutaway::Low;
    h.app.v3d.camera.pitch = 1.3;
    h.app.v3d.camera.target = glam::Vec3::new(3.0, 2.0, 0.0);
    h.app.v3d.camera.distance = 14.0;
    h.frame();
    h.app.catalog_take(super::maquette_ui::CatalogAct::Room);
    h.frame();
    for q in [screen_3d(&h, 0.0, 0.0, 0.0), screen_3d(&h, 6.0, 4.0, 0.0)] {
        h.pos = q;
        h.events.push(Event::PointerMoved(q));
        h.frame();
        h.click_screen(q);
        h.frame();
    }
    h.key(Key::Escape);
    let level = h.app.ed.level;
    let sofa_type = h.app.ed.library_object_type("Sofá de 3 plazas").unwrap();
    let sofa = h
        .app
        .ed
        .transact("Sofá", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: sofa_type,
                position: p(3.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.frame();
    let faces = crate::wall_faces::faces(h.model(), level, &Default::default());
    // Dragged by its seat towards the north-west corner, its side a few
    // centimetres short of the north wall.
    let from = screen_3d(&h, 3.0, 2.5, 0.3);
    let to = screen_3d(&h, 0.55, 3.15, 0.3);
    h.pos = from;
    h.events.push(Event::PointerMoved(from));
    h.frame();
    h.button(PointerButton::Primary, true);
    for k in 1..=8 {
        let q = from + (to - from) * (k as f32 / 8.0);
        h.pos = q;
        h.events.push(Event::PointerMoved(q));
        h.frame();
    }
    assert!(
        !h.app.move_clear.is_empty(),
        "no clear distances while moved"
    );
    h.button(PointerButton::Primary, false);
    h.frame();
    assert!(h.app.move_clear.is_empty());
    let outline = h.model().object_outline(sofa);
    let top = outline.iter().map(|q| q.y).fold(f64::MIN, f64::max);
    let west = outline.iter().map(|q| q.x).fold(f64::MAX, f64::min);
    // Its side on the north wall's inner face, its back on the west one.
    let on = |horizontal: bool, v: f64| {
        faces.iter().any(|f| {
            let (a, b) = (f.a, f.b);
            if horizontal {
                (a.y - b.y).abs() < 1e-9 && (a.y - v).abs() < 2e-3
            } else {
                (a.x - b.x).abs() < 1e-9 && (a.x - v).abs() < 2e-3
            }
        })
    };
    assert!(
        on(true, top),
        "side not on the north wall: {top} {outline:?}"
    );
    assert!(on(false, west), "back not on the west wall: {west}");
}

/// MQ4: a Concepto volume selected in 3D has arrows and a ring; dragging
/// the arrow on top raises it, the one on a side pushes that side out.
#[test]
fn concept_volume_arrows_in_3d() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    h.frame();
    h.app.v3d.camera.pitch = 0.5;
    h.app.v3d.camera.yaw = -2.2;
    h.app.v3d.camera.target = glam::Vec3::new(2.0, 1.5, 1.5);
    h.app.v3d.camera.distance = 16.0;
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let id = h
        .app
        .ed
        .transact("Volumen", |m| {
            m.add_mass(archisim_core::NewMass {
                name: "Volumen 1".into(),
                level,
                shape: archisim_core::MassShape::Prism(vec![
                    p(0.0, 0.0),
                    p(4.0, 0.0),
                    p(4.0, 3.0),
                    p(0.0, 3.0),
                ]),
                base_offset: 0.0,
                height: 3.0,
                floor_height: None,
                material: mat,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Mass(id)].into_iter().collect();
    h.frame();
    let handles = h.app.mass_handles_3d();
    assert_eq!(handles.len(), 7, "four sides, top, corner and ring");
    let rect = h.app.v3d.canvas;
    let grab = |h: &Harness, key| {
        let (_, k, at) = h
            .app
            .mass_handles_3d()
            .into_iter()
            .find(|x| x.1 == key)
            .unwrap();
        h.app.mass_grab_point(rect, k, at).unwrap()
    };
    let drag = |h: &mut Harness, from: Pos2, to: Pos2| {
        h.pos = from;
        h.events.push(Event::PointerMoved(from));
        h.frame();
        h.button(PointerButton::Primary, true);
        for k in 1..=8 {
            let q = from + (to - from) * (k as f32 / 8.0);
            h.pos = q;
            h.events.push(Event::PointerMoved(q));
            h.frame();
        }
        h.button(PointerButton::Primary, false);
        h.frame();
    };
    // Up: taller.
    let from = grab(&h, super::mass_grips3d::MassKey::Height);
    drag(&mut h, from, from + egui::vec2(0.0, -60.0));
    let tall = h.model().mass(id).unwrap().height;
    assert!(tall > 3.5, "{tall} {:?}", h.app.message);
    // The east side out: wider, the west side where it was.
    let from = grab(&h, super::mass_grips3d::MassKey::Side(0, true));
    let east = screen_3d(&h, 6.0, 1.5, tall / 2.0);
    let dir = (east - screen_3d(&h, 4.0, 1.5, tall / 2.0)).normalized();
    drag(&mut h, from, from + dir * 40.0);
    let (lo, hi, _, _) = super::mass_grips3d::mass_box(h.model(), id).unwrap();
    assert!(hi[0] > 4.3 && lo[0].abs() < 1e-9, "{lo:?} {hi:?}");
    assert_eq!(h.app.ed.undo_label(), Some("Empujar lado del volumen"));
}

/// MQ3: the Exterior brushes, dragged over the plan. Raising makes a
/// terrain where there is none and lifts it; the stroke is one step to
/// undo; lawn paints over it; plants are scattered on it.
#[test]
fn exterior_brushes() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.take_brush(crate::brush::BrushMode::Raise);
    assert_eq!(h.app.tool, Tool::Brush);
    h.app.brush.radius = 3.0;
    h.app.brush.strength = 0.3;
    h.drag(p(0.0, 0.0), p(4.0, 0.0));
    let t = h.model().terrains().next().expect("a terrain made").clone();
    let top = t.height_at(p(2.0, 0.0)).unwrap();
    assert!(top > 0.25, "{top}");
    assert_eq!(h.app.ed.undo_label(), Some("Subir terreno"));
    h.app.ed.undo();
    assert!(h.model().terrains().next().is_none(), "one step");
    h.app.ed.redo();
    // Lawn.
    h.app.take_brush(crate::brush::BrushMode::Paint);
    h.drag(p(-2.0, 2.0), p(3.0, 2.0));
    let t = h.model().terrains().next().unwrap().clone();
    let lawn: f64 = t.patches.iter().map(|p| p.area()).sum();
    assert!(lawn > 25.0, "{lawn}");
    assert_eq!(h.app.ed.undo_label(), Some("Pintar césped"));
    // Plants, standing on the ground.
    h.app.take_brush(crate::brush::BrushMode::Scatter);
    h.app.brush.strength = 3.0;
    h.frame();
    let before = h.model().objects().count();
    h.drag(p(1.0, 3.0), p(5.0, 3.0));
    let made: Vec<_> = h.model().objects().skip(before).cloned().collect();
    assert!(made.len() >= 2, "{} {:?}", made.len(), h.app.message);
    assert_eq!(h.app.ed.undo_label(), Some("Esparcir"));
    let ground = h.model().terrains().next().unwrap().clone();
    for o in &made {
        let z = ground.height_at(o.position).unwrap();
        assert!((o.base_offset - z).abs() < 1e-6);
    }
}

/// The brush in Técnica (C8): one tool from Urbanismo, painting a meadow
/// with flowers with a square head (its grass and flowers grow in 3D),
/// rubbing out a stroke of it, and scattering rocks of two variants.
#[test]
fn the_brush_in_tecnica() {
    use crate::brush::{BrushHead, BrushMode};
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.pick(super::toolbox::Pick::Tool(Tool::Brush));
    h.frame();
    assert_eq!(h.app.tool, Tool::Brush);
    h.app.set_brush_mode(BrushMode::Paint);
    h.app.brush.head = BrushHead::Square;
    h.app.brush.radius = 1.0;
    h.app.brush.cover = archisim_library::ground::GROUND_COVERS
        .iter()
        .position(|c| c.name == "Flores silvestres")
        .unwrap();
    h.drag(p(0.0, 0.0), p(6.0, 0.0));
    let t = h.model().terrains().next().unwrap().clone();
    let area: f64 = t.patches.iter().map(|p| p.area()).sum();
    // A band 2 m wide from -1 to 7: 16 m².
    assert!((area - 16.0).abs() < 0.5, "{area}");
    assert_eq!(h.app.ed.undo_label(), Some("Pintar flores silvestres"));
    let meadow = t.patches[0].material;
    assert!(h.model().appearance(meadow).growth.is_some());
    let grass = archisim_geom::growth::growth_solids(h.model(), t.id);
    assert_eq!(grass.len(), 1);
    assert!(grass[0].triangles.len() > 500);
    assert!(archisim_geom::solid::model_solids(h.model())
        .iter()
        .any(|s| matches!(s.owner, archisim_geom::solid::SolidOwner::Growth(_))));
    // Rubbed out across the middle.
    h.app.set_brush_mode(BrushMode::Erase);
    h.app.brush.head = BrushHead::Round;
    h.app.brush.radius = 0.5;
    h.drag(p(3.0, -2.0), p(3.0, 2.0));
    let t = h.model().terrains().next().unwrap().clone();
    let left: f64 = t.patches.iter().map(|p| p.area()).sum();
    assert!(left < area - 1.5 && left > area - 2.6, "{left}");
    // Rocks of two variants, scattered in turn.
    let rock = h
        .app
        .ed
        .transact("Roca", |m| {
            archisim_library::add_object_entry(m, "Roca angulosa 80")
        })
        .unwrap();
    h.app
        .ed
        .transact("Roca", |m| {
            archisim_library::add_object_entry(m, "Roca angulosa 80 (2)")
        })
        .unwrap();
    h.app.set_brush_mode(BrushMode::Scatter);
    h.app.brush.species = Some(rock);
    h.app.brush.strength = 6.0;
    let before: std::collections::HashSet<_> = h.model().objects().map(|o| o.id).collect();
    h.drag(p(0.0, 5.0), p(6.0, 5.0));
    let kinds: std::collections::HashSet<_> = h
        .model()
        .objects()
        .filter(|o| !before.contains(&o.id))
        .map(|o| o.object_type)
        .collect();
    assert!(kinds.len() >= 2, "variants in turn: {kinds:?}");
    let model3d = |t| {
        h.model()
            .object_type(t)
            .unwrap()
            .values
            .get("model3d")
            .cloned()
    };
    assert!(kinds.iter().all(|t| model3d(*t) == model3d(rock)));
}

/// Placing as in Paralives: in the Maqueta a sofa dragged near a wall
/// goes against it facing the room, as it is drawn while dragged; a vase
/// placed over the table rests on it.
#[test]
fn maquette_places_like_paralives() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    h.frame();
    h.app.v3d.cutaway = super::view3d_ui::Cutaway::Low;
    h.app.v3d.camera.pitch = 1.3;
    h.app.v3d.camera.target = glam::Vec3::new(3.0, 2.0, 0.0);
    h.app.v3d.camera.distance = 14.0;
    h.frame();
    // A room of 6 × 4 and a sofa in its middle.
    h.app.catalog_take(super::maquette_ui::CatalogAct::Room);
    h.frame();
    for q in [screen_3d(&h, 0.0, 0.0, 0.0), screen_3d(&h, 6.0, 4.0, 0.0)] {
        h.pos = q;
        h.events.push(Event::PointerMoved(q));
        h.frame();
        h.click_screen(q);
        h.frame();
    }
    h.key(Key::Escape);
    let level = h.app.ed.level;
    let sofa_type = h.app.ed.library_object_type("Sofá de 3 plazas").unwrap();
    let sofa = h
        .app
        .ed
        .transact("Sofá", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: sofa_type,
                position: p(3.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.frame();
    // Dragged by its seat towards the west wall.
    let from = screen_3d(&h, 3.0, 2.5, 0.3);
    let to = screen_3d(&h, 0.55, 2.5, 0.3);
    h.pos = from;
    h.events.push(Event::PointerMoved(from));
    h.frame();
    h.button(PointerButton::Primary, true);
    for k in 1..=8 {
        let q = from + (to - from) * (k as f32 / 8.0);
        h.pos = q;
        h.events.push(Event::PointerMoved(q));
        h.frame();
    }
    assert!(h.app.v3d.has_overlay(), "not drawn while dragged");
    h.button(PointerButton::Primary, false);
    h.frame();
    let o = h.model().object(sofa).unwrap().clone();
    let forward = archisim_core::Vec2::new(-o.rotation.sin(), o.rotation.cos());
    assert!((forward.x - 1.0).abs() < 1e-6, "{o:?} {:?}", h.app.message);
    assert!(o.position.x < 0.4, "{o:?}");
    // A vase over a table, placed from the catalog: on the table.
    let table_type = h
        .app
        .ed
        .library_object_type("Mesa de comedor 160×90")
        .unwrap();
    h.app
        .ed
        .transact("Mesa", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: table_type,
                position: p(4.0, 1.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.app.catalog_take(super::maquette_ui::CatalogAct::Object(
        super::object_gallery::ObjectPick::Library("Jarrón con ramas"),
    ));
    h.frame();
    let at = screen_3d(&h, 4.0, 1.45, 0.75);
    h.pos = at;
    h.events.push(Event::PointerMoved(at));
    h.frame();
    h.click_screen(at);
    h.frame();
    let vase = h
        .model()
        .objects()
        .find(|o| {
            h.model()
                .object_type(o.object_type)
                .is_some_and(|t| t.name == "Jarrón con ramas")
        })
        .cloned()
        .expect("a vase");
    assert!(
        (vase.base_offset - 0.75).abs() < 0.03,
        "{vase:?} {:?}",
        h.app.message
    );
}

#[test]
fn maquette_room_in_3d() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    h.frame();
    h.app.v3d.camera.pitch = 1.2;
    h.app.v3d.camera.target = glam::Vec3::new(3.0, 2.0, 0.0);
    h.app.v3d.camera.distance = 20.0;
    h.frame();
    h.app.catalog_take(super::maquette_ui::CatalogAct::Room);
    h.frame();
    let a = screen_3d(&h, 0.0, 0.0, 0.0);
    let b = screen_3d(&h, 5.0, 4.0, 0.0);
    h.click_screen(a);
    h.pos = b;
    h.events.push(Event::PointerMoved(b));
    h.frame();
    h.click_screen(b);
    h.frame();
    let m = h.model();
    assert_eq!(m.walls().count(), 4, "{:?}", h.app.message);
    assert_eq!(m.slabs().count(), 1, "{:?}", h.app.message);
}

/// Concepto de interfaz del 24/10/2026: a single right click on a wall
/// opens its menu; what it hides goes from the views (not from the
/// project), and what it copies is pasted where the menu was opened.
#[test]
fn right_click_menu_in_the_plan() {
    use super::context_menu::MenuAct;
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    assert_eq!(h.app.tool, Tool::Arrow);
    let walls = h.model().walls().count();
    // A right click on the west wall.
    h.move_to(p(-0.1, 4.5));
    h.button(PointerButton::Secondary, true);
    h.button(PointerButton::Secondary, false);
    h.frame();
    let menu = h.app.context_menu.clone().expect("the menu is open");
    let Some(Element::Wall(west)) = menu.element else {
        panic!("{:?}", menu.element);
    };
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![Element::Wall(west)]
    );
    // Ocultar: out of what the views draw, still in the project.
    h.app.context_menu = None;
    h.app.menu_act(MenuAct::Hide, &menu);
    assert!(h.app.ed.shown().wall(west).is_none());
    assert!(h.model().wall(west).is_some());
    assert!(h.app.ed.selection.is_empty());
    h.app.menu_act(MenuAct::ShowAll, &menu);
    assert!(h.app.ed.shown().wall(west).is_some());
    // Aislar: only it is drawn.
    h.app.ed.selection = [Element::Wall(west)].into_iter().collect();
    h.app.menu_act(MenuAct::Isolate, &menu);
    assert_eq!(h.app.ed.shown().walls().count(), 1);
    h.app.menu_act(MenuAct::ShowAll, &menu);
    // Copiar and Pegar where the cursor is: a copy with its middle there.
    h.app.ed.selection = [Element::Wall(west)].into_iter().collect();
    h.app.menu_act(MenuAct::Copy, &menu);
    let at = super::context_menu::ContextMenu::at_for_tests(p(20.0, 4.5));
    h.app.menu_act(MenuAct::Paste, &at);
    assert_eq!(h.model().walls().count(), walls + 1);
    let copy = h.model().walls().last().unwrap();
    let mid = Point2::new(
        (copy.start.x + copy.end.x) / 2.0,
        (copy.start.y + copy.end.y) / 2.0,
    );
    assert!(
        (mid.y - 4.5).abs() < 0.2 && mid.x > 19.5 && mid.x < 20.5,
        "{mid:?}"
    );
    // Cortar and Pegar: it moves (no copy is left behind).
    let id = copy.id;
    h.app.ed.selection = [Element::Wall(id)].into_iter().collect();
    h.app.menu_act(MenuAct::Cut, &menu);
    let at = super::context_menu::ContextMenu::at_for_tests(p(25.0, 4.5));
    h.app.menu_act(MenuAct::Paste, &at);
    assert_eq!(h.model().walls().count(), walls + 1);
    assert!(h.app.clipboard.is_none());
}

/// The bar of the Maqueta: the materials of a sofa are its swatches, and a
/// colour picked there changes only this sofa.
#[test]
fn maquette_object_bar_changes_materials() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.catalog_take(super::maquette_ui::CatalogAct::Object(
        super::object_gallery::ObjectPick::Library("Sofá de 3 plazas"),
    ));
    h.click_at(p(2.5, 2.0));
    h.click_at(p(6.5, 2.0));
    let ids: Vec<_> = h.model().objects().map(|o| o.id).collect();
    assert_eq!(ids.len(), 2, "{:?}", h.app.message);
    let mats = h.app.object_materials(ids[0]);
    assert!(!mats.is_empty(), "a sofa has materials");
    let (key, _, now, _) = mats[0].clone();
    let other = h
        .model()
        .materials()
        .map(|m| m.id.0)
        .find(|m| *m != now)
        .unwrap();
    h.app
        .ed
        .transact("Cambiar material", |m| {
            crate::drag::set_object_value(m, ids[0], &key, archisim_core::Value::Material(other))
        })
        .unwrap();
    assert_eq!(h.app.object_materials(ids[0])[0].2, other);
    assert_eq!(
        h.app.object_materials(ids[1])[0].2,
        now,
        "the other sofa keeps its own"
    );
}

/// Collections: the Maqueta's catalog shows the pieces in the style
/// chosen, places them so, and «Aplicar» puts the selection in it (one
/// step back undoes it).
#[test]
fn collections_restyle_the_catalog_and_the_selection() {
    let mut h = Harness::new(Editor::new_project());
    h.app.set_maquette(true);
    let japandi = archisim_library::collections::collection("Japandi").unwrap();
    h.app.collection = Some(japandi);
    let ctx = egui::Context::default();
    let cards = h.app.catalog_cards_pub(
        &ctx,
        super::maquette_ui::CatalogGroup::Furnish,
        "Dormitorio",
    );
    assert!(
        cards.contains(&"Cama de lamas 160".to_string()),
        "{cards:?}"
    );
    // Taking a card loads the piece in the collection.
    h.app.take_collected("Cama doble 150×200");
    let t = h.app.object_settings.object_type.unwrap();
    assert_eq!(
        h.model().object_type(t).unwrap().name,
        "Cama doble 150×200 · Japandi"
    );
    // The garden has its theme.
    let garden = h.app.catalog_cards_pub(
        &ctx,
        super::maquette_ui::CatalogGroup::Outside,
        "Jardín y terraza",
    );
    assert!(
        garden.contains(&"Pérgola de madera 3×3".to_string()),
        "{garden:?}"
    );
    // Applied to a sofa placed as it is in the library.
    let level = h.app.ed.level;
    let sofa = h
        .model()
        .object_types()
        .find(|t| t.name == "Sofá acogedor de 3 plazas")
        .unwrap()
        .id;
    let id = h
        .app
        .ed
        .transact("Sofá", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: sofa,
                position: p(1.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Object(id)].into_iter().collect();
    h.app.apply_collection_to_selection();
    let now = h.model().object(id).unwrap().object_type;
    assert_eq!(
        h.model().object_type(now).unwrap().name,
        "Sofá acogedor de 3 plazas · Japandi"
    );
    h.app.ed.undo();
    assert_eq!(h.model().object(id).unwrap().object_type, sofa);
    // And back to no collection.
    h.app.ed.redo();
    h.app.collection = None;
    h.app.apply_collection_to_selection();
    assert_eq!(h.model().object(id).unwrap().object_type, sofa);
}

/// The modular kitchen in the Maqueta: the catalog's Cocina theme has its
/// kinds (Bajos, Altos, Columnas…); modules placed side by side make a
/// row, and a choice of the bar goes to one module or to the whole row.
#[test]
fn kitchen_modules_in_a_row() {
    let mut h = Harness::new(Editor::new_project());
    h.app.set_maquette(true);
    h.frame();
    let ctx = h.ctx.clone();
    let names = h
        .app
        .catalog_cards_pub(&ctx, super::maquette_ui::CatalogGroup::Furnish, "Cocina");
    assert!(names.iter().any(|n| n == "Bajo fregadero 80"), "{names:?}");
    let kinds = h
        .app
        .catalog_kinds_pub(&ctx, super::maquette_ui::CatalogGroup::Furnish, "Cocina");
    for k in ["Bajos", "Altos", "Columnas", "Campanas"] {
        assert!(kinds.iter().any(|x| x == k), "{kinds:?}");
    }
    // Three modules, side by side against an imaginary wall.
    let level = h.app.ed.level;
    let mut ids = Vec::new();
    let mut x = 0.0;
    for name in ["Bajo cajonera 60", "Bajo fregadero 80", "Bajo cajonera 40"] {
        let id = h
            .app
            .ed
            .transact("Módulo", |m| {
                let t = archisim_library::add_object_entry(m, name)?;
                let (lo, hi) = m.object_type_box_3d(t).unwrap();
                let w = hi[0] - lo[0];
                let id = m.add_object(archisim_core::NewObject {
                    level,
                    object_type: t,
                    position: p(x + w / 2.0, 0.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                })?;
                Ok((id, w))
            })
            .unwrap();
        x += id.1;
        ids.push(id.0);
    }
    // One apart: not in the row.
    let alone = h
        .app
        .ed
        .transact("Módulo", |m| {
            let t = archisim_library::add_object_entry(m, "Bajo cajonera 60")?;
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(5.0, 0.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    let row = h.app.row_of(ids[1]);
    assert_eq!(row.len(), 3, "{row:?}");
    assert!(!row.contains(&alone));
    // The rustic model to the whole row; the one apart keeps the nordic.
    h.app.ed.selection = [Element::Object(ids[0])].into_iter().collect();
    h.app.bar_set_value_pub(
        "model3d",
        archisim_core::Value::Text("Rústica".into()),
        true,
    );
    let style = |h: &Harness, id| {
        let m = h.model();
        let t = m.object_type(m.object(id).unwrap().object_type).unwrap();
        t.values.get("model3d").cloned()
    };
    for id in &ids {
        assert_eq!(
            style(&h, *id),
            Some(archisim_core::Value::Text("Rústica".into()))
        );
    }
    assert_eq!(
        style(&h, alone),
        Some(archisim_core::Value::Text("Nórdico cálido".into()))
    );
    // And the drawers of only one.
    h.app
        .bar_set_value_pub("drawers", archisim_core::Value::Number(2.0), false);
    let m = h.model();
    let n = |id| match m
        .object_type(m.object(id).unwrap().object_type)
        .unwrap()
        .values
        .get("drawers")
    {
        Some(archisim_core::Value::Number(n)) => *n,
        _ => -1.0,
    };
    assert_eq!(n(ids[0]), 2.0);
    assert_eq!(n(ids[2]), 3.0);
}

/// Tab over a grid line lying on a wall: the arrow takes the wall first
/// (the grid does not hide it); Tab goes on to the grid line, a click
/// selects it; Shift+Tab goes back. Elsewhere Tab still switches to the
/// Maqueta.
#[test]
fn tab_goes_through_what_overlaps() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.app
        .ed
        .transact("eje", |m| {
            m.add_grid(archisim_core::NewGrid {
                name: "A".into(),
                start: p(-2.0, 0.0),
                end: p(14.0, 0.0),
            })
        })
        .unwrap();
    assert_eq!(h.app.tool, Tool::Arrow);
    h.move_to(p(6.0, 0.0));
    h.frame();
    let first = h.app.hover;
    assert!(
        matches!(first, Some(Element::Wall(_))),
        "{first:?} {:?}",
        h.app.under_cursor
    );
    assert!(h.app.under_cursor.len() >= 2);
    h.key(Key::Tab);
    assert!(!h.app.maquette, "Tab over two elements does not switch");
    h.frame();
    assert!(
        matches!(h.app.hover, Some(Element::Grid(_))),
        "{:?}",
        h.app.hover
    );
    h.click_at(p(6.0, 0.0));
    assert_eq!(h.app.ed.selection.len(), 1);
    assert!(matches!(
        h.app.ed.selection.iter().next(),
        Some(Element::Grid(_))
    ));
    // Back with Shift+Tab.
    h.set_modifiers(Modifiers::SHIFT);
    h.key(Key::Tab);
    h.set_modifiers(Modifiers::NONE);
    h.frame();
    assert!(
        matches!(h.app.hover, Some(Element::Wall(_))),
        "{:?}",
        h.app.hover
    );
    // Moving away forgets it.
    h.move_to(p(6.0, 4.5));
    h.frame();
    assert!(h.app.tab_pick.is_none());
}

/// A base kitchen module dragged in plan near another goes to touch it,
/// as when it is placed: one worktop over both.
#[test]
fn modules_dragged_in_plan_join() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let add = |h: &mut Harness, x: f64| {
        h.app
            .ed
            .transact("Módulo", |m| {
                let t = archisim_library::add_object_entry(m, "Bajo cajonera 60")?;
                m.add_object(archisim_core::NewObject {
                    level,
                    object_type: t,
                    position: p(x, 0.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                })
            })
            .unwrap()
    };
    let a = add(&mut h, 0.3);
    let b = add(&mut h, 3.0);
    h.app.fit_requested = true;
    h.frame();
    h.frame();
    assert!(h.model().worktop_run_of(a).is_none());
    h.click_at(p(3.0, 0.3));
    assert!(h.app.ed.selection.contains(&Element::Object(b)));
    // Dropped 15 cm short of the first one's end.
    h.drag(p(3.0, 0.3), p(1.05, 0.3));
    let at = h.model().object(b).unwrap().position;
    assert!((at.x - 0.9).abs() < 1e-6 && at.y.abs() < 1e-6, "{at:?}");
    let run = h.model().worktop_run_of(a).expect("one worktop");
    assert_eq!(run.members, vec![a, b]);
    // The worktop's colour on one goes to the whole run, in one step:
    // still one worktop.
    h.app
        .ed
        .paint_object_piece_rgb(b, "top", [30, 30, 30])
        .unwrap();
    let run = h.model().worktop_run_of(a).expect("still one worktop");
    assert_eq!(h.model().surface_color(run.material), [30, 30, 30]);
    h.app.ed.undo();
    assert_ne!(
        h.model()
            .surface_color(h.model().worktop_run_of(a).unwrap().material),
        [30, 30, 30]
    );
}

/// A DXF that is a library of trees (one block each): importing it opens
/// the choice, each drawing seen as the plan draws it; the one clicked
/// goes to the type, and the type's pictures show it.
#[test]
fn a_tree_is_chosen_from_a_library_dxf() {
    let mut h = Harness::new(Editor::new_project());
    let t = h
        .model()
        .object_types()
        .find(|t| t.name.starts_with("Árbol"))
        .expect("a tree in the library")
        .id;
    let block = |name: &str, r: f64| {
        format!("0\nBLOCK\n8\n0\n2\n{name}\n70\n0\n10\n0\n20\n0\n30\n0\n0\nCIRCLE\n8\n0\n10\n0\n20\n0\n30\n0\n40\n{r}\n0\nLINE\n8\n0\n10\n-{r}\n20\n0\n30\n0\n11\n{r}\n21\n0\n31\n0\n0\nENDBLK\n8\n0\n")
    };
    let insert =
        |name: &str, x: f64| format!("0\nINSERT\n8\nARBOLES\n2\n{name}\n10\n{x}\n20\n0\n30\n0\n");
    let dxf = format!(
        "0\nSECTION\n2\nBLOCKS\n{}{}{}0\nENDSEC\n0\nSECTION\n2\nENTITIES\n{}{}{}0\nENDSEC\n0\nEOF\n",
        block("Uno", 500.0),
        block("Dos", 450.0),
        block("Tres", 520.0),
        insert("Uno", 0.0),
        insert("Dos", 1500.0),
        insert("Tres", 3000.0),
    );
    let dir = std::env::temp_dir().join(format!("archisim-symlib-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("arboles.dxf");
    std::fs::write(&path, dxf).unwrap();
    // (The library's trees come with a drawing of the 2D library: this one
    // without it.)
    h.app
        .ed
        .transact("Sin dibujo", |m| m.set_object_type_symbol(t, None))
        .unwrap();
    h.app.set_symbol_from(t, &path);
    // Not yet: first, the choice.
    assert!(h.model().object_type(t).unwrap().symbol.is_none());
    let picker = h.app.symbol_picker.as_ref().expect("the choice is open");
    assert_eq!(picker.sets[0].symbols.len(), 3);
    assert!(picker.fit);
    // Shown: its pictures are made, a few each frame.
    for _ in 0..4 {
        h.frame();
    }
    assert!(h.app.thumbs.count() >= 3, "{}", h.app.thumbs.count());
    h.app.use_library_symbol(0, 1);
    assert!(h.app.symbol_picker.is_none());
    let sym = h.model().object_type(t).unwrap().symbol.clone().unwrap();
    assert_eq!(sym.source, "arboles.dxf · 2");
    // The type's preview draws it: its plan is not the family's.
    let ty = h.model().object_type(t).unwrap().clone();
    let (with, level) = crate::type_preview::object_model(h.model(), &ty).unwrap();
    assert!(with
        .object_type(with.objects().next().unwrap().object_type)
        .unwrap()
        .symbol
        .is_some());
    let mut bare = ty.clone();
    bare.symbol = None;
    let (without, _) = crate::type_preview::object_model(h.model(), &bare).unwrap();
    let options = archisim_plan::PlanOptions::default();
    assert_ne!(
        archisim_plan::render_plan(&with, level, &options),
        archisim_plan::render_plan(&without, without.levels()[0].id, &options)
    );
    // Several drawings of the species: each tree takes one of them.
    h.app.set_symbol_from(t, &path);
    if let Some(p) = h.app.symbol_picker.as_mut() {
        p.many = true;
    }
    h.app.use_library_symbols(&[(0, 0), (0, 2)]);
    let ty = h.model().object_type(t).unwrap().clone();
    assert_eq!(ty.symbol.as_ref().unwrap().source, "arboles.dxf · 1");
    assert_eq!(ty.more_symbols.len(), 1);
    let level = h.app.ed.level;
    let ids: Vec<_> = (0..12)
        .map(|i| {
            h.app
                .ed
                .transact("Árbol", |m| {
                    m.add_object(archisim_core::NewObject {
                        level,
                        object_type: t,
                        position: p(i as f64 * 3.0, 20.0),
                        rotation: 0.0,
                        base_offset: 0.0,
                    })
                })
                .unwrap()
        })
        .collect();
    let sources: std::collections::BTreeSet<String> = ids
        .iter()
        .map(|id| h.model().object_symbol(*id).unwrap().source.clone())
        .collect();
    assert_eq!(sources.len(), 2, "both drawings used: {sources:?}");
    // A drawing for elevations from the same sheet, seen from the front.
    h.app.add_elevation_from(t, &path, false);
    let picker = h.app.symbol_picker.as_ref().expect("the choice is open");
    assert_eq!(
        picker.purpose,
        super::symbol_pick::PickFor::Elevation { side: false }
    );
    assert!(!picker.fit);
    h.app.use_library_symbol(0, 1);
    let ty = h.model().object_type(t).unwrap().clone();
    assert_eq!(ty.elevation.len(), 1);
    assert!(!ty.elevation[0].side);
    assert!(matches!(
        ty.elevation[0].art,
        archisim_core::ElevationArt::Lines(_)
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A straight wall drawn through the model, with the first wall type.
fn add_test_wall(h: &mut Harness, a: Point2, b: Point2) -> archisim_core::WallId {
    let level = h.app.ed.level;
    let wt = h.app.ed.model().wall_types().next().unwrap().id;
    h.app
        .ed
        .transact("Muro", |m| {
            m.add_wall(archisim_core::NewWall {
                wall_type: wt,
                level,
                start: a,
                end: b,
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap()
}

/// Revit's «Recortar/extender para formar esquina»: two walls that do not
/// meet are extended to their corner; two that cross are cut back to it,
/// each keeping the part where it was picked.
#[test]
fn walls_are_trimmed_and_extended_to_a_corner() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let a = add_test_wall(&mut h, p(0.0, 0.0), p(4.0, 0.0));
    let b = add_test_wall(&mut h, p(5.0, 1.0), p(5.0, 4.0));
    command(&mut h, "esq");
    h.click_at(p(2.0, 0.0));
    h.click_at(p(5.0, 3.0));
    let m = h.model();
    assert!(m.wall(a).unwrap().end.approx_eq(p(5.0, 0.0)));
    assert!(m.wall(b).unwrap().start.approx_eq(p(5.0, 0.0)));
    assert!(m.wall(b).unwrap().end.approx_eq(p(5.0, 4.0)));
    // Still running: two crossing walls, cut back to their corner.
    let c = add_test_wall(&mut h, p(0.0, 8.0), p(6.0, 8.0));
    let d = add_test_wall(&mut h, p(4.0, 6.0), p(4.0, 11.0));
    h.click_at(p(1.0, 8.0));
    h.click_at(p(4.0, 10.0));
    h.key(Key::Enter);
    let m = h.model();
    assert!(m.wall(c).unwrap().start.approx_eq(p(0.0, 8.0)));
    assert!(m.wall(c).unwrap().end.approx_eq(p(4.0, 8.0)));
    assert!(m.wall(d).unwrap().start.approx_eq(p(4.0, 8.0)));
    assert!(m.wall(d).unwrap().end.approx_eq(p(4.0, 11.0)));
}

/// «Recortar/extender varios elementos»: every wall picked goes to the
/// location line of the limit wall, short ones extended and long ones cut.
#[test]
fn walls_are_trimmed_and_extended_to_a_limit() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let limit = add_test_wall(&mut h, p(0.0, 5.0), p(8.0, 5.0));
    let short = add_test_wall(&mut h, p(1.0, 0.0), p(1.0, 3.0));
    let long = add_test_wall(&mut h, p(3.0, 0.0), p(3.0, 7.0));
    command(&mut h, "lim");
    h.click_at(p(6.0, 5.0));
    h.click_at(p(1.0, 1.0));
    h.click_at(p(3.0, 1.0));
    h.key(Key::Enter);
    let m = h.model();
    assert!(m.wall(short).unwrap().end.approx_eq(p(1.0, 5.0)));
    assert!(m.wall(long).unwrap().end.approx_eq(p(3.0, 5.0)));
    assert!(m.wall(limit).unwrap().start.approx_eq(p(0.0, 5.0)));
}

/// Revit's «Alinear»: the face of one wall brought onto the face of
/// another, parallel to it.
#[test]
fn a_wall_face_is_aligned_to_another() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let r = add_test_wall(&mut h, p(0.0, 0.0), p(6.0, 0.0));
    let w = add_test_wall(&mut h, p(0.0, 3.0), p(6.0, 3.0));
    let t = {
        let m = h.model();
        m.wall_type(m.wall(r).unwrap().wall_type)
            .unwrap()
            .thickness()
    };
    command(&mut h, "alc");
    // The north face of the first wall, then the south face of the other.
    h.click_at(p(3.0, t / 2.0 - 0.01));
    h.click_at(p(3.0, 3.0 - t / 2.0 + 0.01));
    h.key(Key::Enter);
    let y = h.model().wall(w).unwrap().start.y;
    assert!((y - t).abs() < 1e-6, "{y} {t}");
}

/// Objects mirrored with SIMETRIA go to the mirrored place, facing the
/// mirrored way; in plan they give their corners as snap points.
#[test]
fn objects_mirror_and_snap_to_their_corners() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let t = h
        .model()
        .object_types()
        .find(|t| t.name == "Armario 120")
        .expect("the library's wardrobe")
        .id;
    let id = h
        .app
        .ed
        .transact("Armario", |m| {
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    // A corner of its box is a snap point.
    let corner = h.model().object_outline(id)[0];
    let s = crate::snap::snap_filtered(
        h.model(),
        level,
        corner + archisim_core::Vec2::new(0.02, 0.01),
        0.1,
        &[],
        &Default::default(),
        crate::snap::SnapFilter::default(),
        &[],
    );
    assert!(s.point.approx_eq(corner), "{s:?}");
    // Mirrored across x = 5: the middle goes from x to 10 − x and the
    // front, facing +y, still faces +y.
    let before = crate::drag::object_middle(h.model(), id).unwrap();
    let mut m = h.model().clone();
    let sel = [Element::Object(id)].into_iter().collect();
    crate::xform::transform(
        &mut m,
        &sel,
        &archisim_draft::Transform::mirror(p(5.0, 0.0), p(5.0, 1.0)),
        false,
    )
    .unwrap();
    let after = crate::drag::object_middle(&m, id).unwrap();
    assert!(after.approx_eq(p(10.0 - before.x, before.y)), "{after:?}");
    let r = m.object(id).unwrap().rotation;
    assert!(r.sin().abs() < 1e-9 && r.cos() > 0.0, "{r}");
}

/// Revit's «Reflejar - elegir eje» (MM): with a wall selected, one click on
/// another wall takes its line as the axis and leaves the mirrored copy;
/// «Reflejar - dibujar eje» (DM) takes two points.
#[test]
fn mirror_picks_a_line_as_axis_and_copies() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let w = add_test_wall(&mut h, p(1.0, 0.0), p(1.0, 3.0));
    let _axis = add_test_wall(&mut h, p(4.0, -2.0), p(4.0, 6.0));
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    command(&mut h, "mm");
    h.click_at(p(4.0, 5.0));
    let m = h.model();
    assert_eq!(m.walls().count(), 3, "the original stays");
    assert!(m.wall(w).unwrap().start.approx_eq(p(1.0, 0.0)));
    let xs: Vec<f64> = m.walls().map(|x| x.start.x).collect();
    assert!(xs.iter().any(|x| (x - 7.0).abs() < 1e-9), "{xs:?}");
    // DM: an axis drawn with two points (y = 4.5), the original kept.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    command(&mut h, "dm");
    h.click_at(p(0.0, 4.5));
    h.click_at(p(2.0, 4.5));
    let m = h.model();
    assert_eq!(m.walls().count(), 4);
    assert!(m
        .walls()
        .any(|x| (x.start.y - 9.0).abs() < 1e-9 || (x.end.y - 9.0).abs() < 1e-9));
}

/// A corner made with Esquina is undone with Ctrl+Z even while the order
/// is still running and a button of the bar keeps the keyboard focus, and
/// with U typed in the command line.
#[test]
fn a_corner_is_undone_while_the_order_runs() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let a = add_test_wall(&mut h, p(0.0, 0.0), p(4.0, 0.0));
    let b = add_test_wall(&mut h, p(5.0, 1.0), p(5.0, 4.0));
    command(&mut h, "esq");
    h.click_at(p(2.0, 0.0));
    h.click_at(p(5.0, 3.0));
    assert!(h.model().wall(a).unwrap().end.approx_eq(p(5.0, 0.0)));
    // A button of the bar with the keyboard focus, as after clicking it.
    h.ctx
        .memory_mut(|m| m.request_focus(eframe::egui::Id::unique("boton-esquina")));
    h.set_modifiers(Modifiers::COMMAND);
    h.key(Key::Z);
    h.set_modifiers(Modifiers::NONE);
    assert!(h.model().wall(a).unwrap().end.approx_eq(p(4.0, 0.0)));
    assert!(h.model().wall(b).unwrap().start.approx_eq(p(5.0, 1.0)));
    // Again, and undone with U, the order still running.
    h.click_at(p(2.0, 0.0));
    h.click_at(p(5.0, 3.0));
    assert!(h.model().wall(a).unwrap().end.approx_eq(p(5.0, 0.0)));
    command(&mut h, "u");
    assert!(h.model().wall(a).unwrap().end.approx_eq(p(4.0, 0.0)));
    assert!(h.app.cad_prompt().is_some(), "Esquina goes on");
}

/// Revit's «No permitir unión»: two walls meeting in an L stay mitred
/// until one end may not join; then both ends are square and moving one
/// wall leaves the other where it is. The right-click menu offers it near
/// the end.
#[test]
fn a_wall_end_that_may_not_join() {
    let mut h = Harness::new(Editor::new_project());
    let a = add_test_wall(&mut h, p(0.0, 0.0), p(4.0, 0.0));
    let b = add_test_wall(&mut h, p(4.0, 0.0), p(4.0, 3.0));
    let cut = |h: &Harness, id| archisim_geom::wall_geometry(h.model(), id).unwrap();
    assert!(cut(&h, a).end_cut.is_mitre());
    let near = super::context_menu::wall_end_near(h.model(), a, p(3.6, 0.1));
    assert_eq!(near, Some((false, true)));
    h.app
        .ed
        .transact("Unión", |m| m.set_wall_join(a, false, false))
        .unwrap();
    assert!(matches!(cut(&h, a).end_cut, archisim_geom::EndCut::Square));
    assert!(matches!(
        cut(&h, b).start_cut,
        archisim_geom::EndCut::Square
    ));
    // Moving the first wall north: the second one does not follow.
    let sel = [Element::Wall(a)].into_iter().collect();
    let mut m = h.model().clone();
    crate::drag::move_selection(&mut m, &sel, archisim_core::Vec2::new(0.0, 1.0)).unwrap();
    assert!(m.wall(b).unwrap().start.approx_eq(p(4.0, 0.0)));
}

/// Revit's keys: two letters start the tool at once, without Enter; in
/// the middle of an order waiting for a pick, they start the new one.
#[test]
fn revit_shortcuts_start_tools_at_once() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_revit = true;
    h.type_text("wa");
    h.frame();
    assert_eq!(h.app.tool, Tool::Wall);
    h.key(Key::Escape);
    h.key(Key::Escape);
    h.type_text("tr");
    h.frame();
    assert_eq!(
        h.app.cad_prompt().map(|p| p.want),
        Some(crate::cad::Want::Pick)
    );
    h.type_text("al");
    h.frame();
    assert!(h
        .app
        .cad_prompt()
        .is_some_and(|p| p.text.contains("referencia")));
    h.key(Key::Escape);
    h.type_text("ks");
    h.frame();
    assert!(h.app.show_shortcuts);
    // Cycling the key styles: Revit → AutoCAD → ArchiCAD → Revit.
    h.app.cycle_keys();
    assert!(!h.app.keys_revit && h.app.keys_autocad);
    h.app.cycle_keys();
    assert!(!h.app.keys_revit && !h.app.keys_autocad);
    h.app.cycle_keys();
    assert!(h.app.keys_revit);
}

/// G2: the contour of a slab in sketch mode, as Revit's: the slab hides
/// and its edges come back as loose lines on the layer «Boceto»; lines
/// taken away and drawn go into the slab only on Intro (Aceptar), in one
/// step that can be undone; open lines are refused with their ends
/// marked; Cancelar leaves everything as it was.
#[test]
fn a_slab_contour_is_sketched_and_finished() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let slab_type = ed.model().slab_types().next().unwrap().id;
    let id = ed
        .transact("Forjado", |m| {
            m.add_slab(archisim_core::NewSlab {
                slab_type,
                level,
                outline: vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(6.0, 0.0),
                    Point2::new(6.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
                top_offset: 0.0,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.fit_requested = true;
    h.frame();
    let before_label = h.app.ed.undo_label().map(str::to_string);
    h.app.start_sketch(crate::sketch::SketchTarget::Slab(id));
    h.frame();
    let view = archisim_core::ViewRef::Level(level);
    let lines = |h: &Harness| -> Vec<archisim_core::Draft> {
        let layer = h.model().draw_layer_by_name("Boceto").map(|l| l.id);
        h.model()
            .drafts_in(view)
            .filter(|d| Some(d.layer) == layer)
            .cloned()
            .collect()
    };
    assert_eq!(lines(&h).len(), 4);
    assert!(h.app.ed.hidden().contains(&Element::Slab(id)));
    // The east edge taken away: open, refused, its ends marked.
    let east = lines(&h)
        .into_iter()
        .find(|d| match d.shape {
            archisim_core::Shape::Line { a, b } => a.x > 5.9 && b.x > 5.9,
            _ => false,
        })
        .unwrap()
        .id;
    h.app
        .ed
        .transact("Borrar", |m| m.remove_draft(east).map(|_| ()))
        .unwrap();
    h.key(Key::Enter);
    assert!(h.app.sketch.is_some());
    assert_eq!(h.app.sketch.as_ref().unwrap().open_ends.len(), 2);
    // A bump 1 m further east, drawn as three lines.
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    h.app
        .ed
        .transact("Líneas", |m| {
            for (a, b) in [
                ((6.0, 0.0), (7.0, 0.0)),
                ((7.0, 0.0), (7.0, 4.0)),
                ((7.0, 4.0), (6.0, 4.0)),
            ] {
                m.add_draft(archisim_core::NewDraft::new(
                    view,
                    layer,
                    archisim_core::Shape::Line {
                        a: Point2::new(a.0, a.1),
                        b: Point2::new(b.0, b.1),
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(h.app.ed.model().slab(id).unwrap().outline.len(), 4);
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    let outline = h.app.ed.model().slab(id).unwrap().outline.clone();
    assert!(
        outline.iter().any(|p| (p.x - 7.0).abs() < 1e-6),
        "{outline:?}"
    );
    assert!(lines(&h).is_empty(), "the sketch lines go");
    assert!(!h.app.ed.hidden().contains(&Element::Slab(id)));
    // One step: undone, the slab and nothing else as before.
    assert_eq!(h.app.ed.undo_label(), Some("Editar contorno"));
    h.app.ed.undo();
    assert_eq!(h.app.ed.model().slab(id).unwrap().outline.len(), 4);
    assert_eq!(h.app.ed.undo_label().map(str::to_string), before_label);
    h.app.ed.redo();
    // Cancelar: nothing changes, not even the history.
    h.app.start_sketch(crate::sketch::SketchTarget::Slab(id));
    h.frame();
    let any = lines(&h)[0].id;
    h.app
        .ed
        .transact("Borrar", |m| m.remove_draft(any).map(|_| ()))
        .unwrap();
    h.app.cancel_sketch();
    assert!(h.app.sketch.is_none());
    assert_eq!(h.app.ed.model().slab(id).unwrap().outline, outline);
    assert!(lines(&h).is_empty());
    assert_eq!(h.app.ed.undo_label(), Some("Editar contorno"));
}

/// E3: a wall's properties show «Caras y división»; the band painted and
/// the split made from there are one step each.
#[test]
fn a_wall_is_split_and_banded_from_its_properties() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wall_type = ed.model().wall_types().next().unwrap().id;
    let wall = ed
        .transact("Muro", |m| {
            m.add_wall(archisim_core::NewWall {
                wall_type,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(6.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.ed.selection.insert(Element::Wall(wall));
    h.frame();
    h.frame();
    // The band: a skirting 1 m high inside.
    let material = h.app.ed.model().materials().next().unwrap().id;
    h.app.wall_band.material = Some(material);
    let r = h.app.ed.transact("Pintar franja", |m| {
        m.set_paint_zone(
            wall,
            archisim_core::FaceSide::Interior,
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 1.0),
                Point2::new(0.0, 1.0),
            ],
            Some(material),
        )
    });
    assert!(r.is_ok());
    let n = h
        .app
        .ed
        .transact("Dividir muro", |m| m.split_wall(wall, 2.0))
        .unwrap();
    h.frame();
    assert_eq!(h.app.ed.model().walls().count(), 2);
    assert_eq!(
        h.app
            .ed
            .model()
            .paint_zones()
            .filter(|z| z.wall == n)
            .count(),
        1
    );
    h.app.ed.undo();
    assert_eq!(h.app.ed.model().walls().count(), 1);
}

/// E2: a tree's own choices of how it is drawn in plan show as cards
/// drawn in plan, one picture each; its type's too.
#[test]
fn plan_choices_show_as_plan_pictures() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let id = h
        .app
        .ed
        .transact("Árbol", |m| {
            let t = archisim_library::add_object_entry(m, "Árbol en flor 5 m")?;
            m.add_object(archisim_core::NewObject {
                level,
                object_type: t,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Object(id)].into_iter().collect();
    h.frame();
    h.frame();
    let o = h.model().object(id).unwrap().clone();
    let t = h.model().object_type(o.object_type).unwrap().clone();
    let own = h.model().object_values(id);
    let family = h.model().family(t.family).unwrap().def().clone();
    let shape = family
        .params_of(archisim_core::family::ParamScope::Instance)
        .find(|p| p.name == "shape_own" || p.name == "style_own")
        .expect("a choice of the canopy")
        .clone();
    let archisim_core::ParamKind::Choice(options) = &shape.kind else {
        panic!("a choice");
    };
    let ctx = h.ctx.clone();
    let pics: Vec<_> = options
        .iter()
        .take(4)
        .map(|o| {
            h.app
                .object_instance_option_thumb(&ctx, &t, &own, &shape.name, o)
                .expect("drawn")
                .tex
        })
        .collect();
    let distinct: std::collections::BTreeSet<_> = pics.iter().map(|t| format!("{t:?}")).collect();
    assert_eq!(distinct.len(), pics.len(), "one picture each");
    // The type's drawing in plan as cards drawn in plan too.
    assert!(h
        .app
        .object_option_thumb(&ctx, &t, "plan_drawing", "técnico")
        .is_some());
}

/// E7: a view only for drawing from the navigator; a line drawn in it
/// with the AutoCAD command, a DXF imported into it, the plan under it
/// as an underlay, and the view placed on a sheet at its scale.
#[test]
fn views_for_drawing() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    // A line in the plan, exported as a DXF to import later.
    h.app.keys_autocad = true;
    command(&mut h, "l");
    h.click_at(p(0.0, 0.0));
    command(&mut h, "@4000,0");
    h.key(Key::Escape);
    let dir = std::env::temp_dir().join(format!("archisim-e7-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dxf = dir.join("detalle.dxf");
    let options = h.app.plan_export_options(50.0);
    h.app.ed.export_plan(&dxf, &options).unwrap();
    let level = h.app.ed.level;
    h.app.new_drafting_view();
    h.frame();
    let dv = h.model().draft_views()[0].id;
    assert_eq!(h.app.mode, ViewMode::Drafting(dv));
    assert_eq!(h.app.active_view(), archisim_core::ViewRef::Drafting(dv));
    assert!((h.app.active_k() - 0.02).abs() < 1e-12, "1:20");
    // A circle drawn with the command, in the view for drawing.
    command(&mut h, "c");
    h.click_at(p(0.5, 0.5));
    command(&mut h, "200");
    h.frame();
    let mine = |h: &Harness| {
        h.model()
            .drafts_in(archisim_core::ViewRef::Drafting(dv))
            .count()
    };
    assert_eq!(mine(&h), 1, "{:?}", h.app.message.as_ref().map(|m| &m.text));
    // The DXF into it.
    h.app.import_dxf_from(&dxf);
    h.app.confirm_dxf_import();
    assert!(mine(&h) >= 2);
    // The plan under it.
    let mut v = h.model().draft_view(dv).unwrap().clone();
    v.underlays.push(archisim_core::Underlay::of(
        archisim_core::UnderlaySource::Level(level),
    ));
    h.app
        .ed
        .transact("Calco", |m| m.set_drafting_view(v))
        .unwrap();
    h.frame();
    // On a sheet, at 1:20.
    h.app.new_sheet();
    h.frame();
    let sheet = h.model().sheets()[0].id;
    h.app.place_dropped(
        super::sheet_drop::Drop::Drafting(dv),
        "Detalle 1",
        p(0.3, 0.2),
    );
    let vp = h
        .model()
        .viewports_on(sheet)
        .next()
        .expect("placed")
        .clone();
    assert_eq!(vp.drafting, Some(dv));
    assert_eq!(vp.scale, 20.0);
    // Saved with the project.
    let back = archisim_file::from_str(&archisim_file::to_string(h.model())).unwrap();
    assert_eq!(back.draft_views().len(), 1);
    assert_eq!(back.draft_view(dv).unwrap().underlays.len(), 1);
    std::fs::remove_dir_all(&dir).ok();
}

/// G1: a DXF of trees drawn in metres that says nothing of its units comes
/// in at its real size, each block a group picked whole; and the tile
/// «Armado» arms a column with one click.
#[test]
fn dxf_blocks_as_groups_and_the_rebar_tile() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let dir = std::env::temp_dir().join(format!("archisim-g1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dxf = dir.join("arboles.dxf");
    std::fs::write(
        &dxf,
        "0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n2\nARBOL\n10\n0\n20\n0\n\
0\nCIRCLE\n8\n0\n10\n0\n20\n0\n40\n2.5\n\
0\nCIRCLE\n8\n0\n10\n0\n20\n0\n40\n0.2\n\
0\nENDBLK\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nINSERT\n8\nARBOLES\n2\nARBOL\n10\n0\n20\n0\n\
0\nINSERT\n8\nARBOLES\n2\nARBOL\n10\n8\n20\n0\n\
0\nENDSEC\n0\nEOF\n",
    )
    .unwrap();
    h.app.new_drafting_view();
    h.frame();
    let dv = h.model().draft_views()[0].id;
    h.app.import_dxf_from(&dxf);
    // It waits, guessing metres.
    assert_eq!(h.app.dxf_import.as_ref().map(|i| i.unit), Some(1.0));
    h.frame();
    h.app.confirm_dxf_import();
    let drafts: Vec<_> = h
        .model()
        .drafts_in(archisim_core::ViewRef::Drafting(dv))
        .cloned()
        .collect();
    assert_eq!(drafts.len(), 4);
    let big = drafts
        .iter()
        .find(|d| matches!(d.shape, archisim_core::Shape::Circle { radius, .. } if (radius - 2.5).abs() < 1e-9))
        .expect("a crown 2.5 m across");
    let group = big.group.as_ref().expect("in a group").id;
    // A click on one circle picks its whole tree.
    h.app.ed.selection = [Element::Draft(big.id)].into_iter().collect();
    h.frame();
    let members: Vec<_> = h
        .model()
        .draft_group(group)
        .map(|d| Element::Draft(d.id))
        .collect();
    assert_eq!(members.len(), 2);
    assert!(members.iter().all(|m| h.app.ed.selection.contains(m)));
    assert_eq!(h.app.ed.selection.len(), 2, "only its own tree");
    // Copied, the copy is a tree of its own.
    let sel = h.app.ed.selection.clone();
    h.app
        .ed
        .transact("Copiar", |m| {
            crate::xform::transform(
                m,
                &sel,
                &archisim_draft::Transform::translate(archisim_core::Vec2::new(0.0, 10.0)),
                true,
            )
            .map(|_| ())
        })
        .unwrap();
    let groups: std::collections::BTreeSet<u64> = h
        .model()
        .drafts()
        .filter_map(|d| d.group.as_ref().map(|g| g.id))
        .collect();
    assert_eq!(groups.len(), 3);
    std::fs::remove_dir_all(&dir).ok();

    // The tile «Armado».
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let level = h.app.ed.level;
    let ty = h.model().member_types().next().unwrap().id;
    let c = h
        .app
        .ed
        .transact("Pilar", |m| {
            m.add_column(archisim_core::NewColumn {
                member_type: ty,
                level,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
                top: archisim_core::WallTop::Unconnected,
                height: 3.0,
            })
        })
        .unwrap();
    h.app.start_rebar_pick();
    h.frame();
    h.click_at(p(2.0, 2.0));
    h.frame();
    assert!(
        h.model().reinforcement(c.0).is_some(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert!(h.app.ed.selection.contains(&Element::Column(c)));
    assert!(h.app.rebar_pick, "it goes on until Esc");
}

/// G3: Pintar on a slab's top from the plan, its top divided with a zone
/// in sketch mode, the zone painted apart; and the faces of a column told
/// apart in 3D.
#[test]
fn faces_of_slabs_are_painted_and_divided() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let slab_type = ed.model().slab_types().next().unwrap().id;
    let id = ed
        .transact("Forjado", |m| {
            m.add_slab(archisim_core::NewSlab {
                slab_type,
                level,
                outline: vec![p(0.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(0.0, 4.0)],
                top_offset: 0.0,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.fit_requested = true;
    h.frame();
    let mats: Vec<_> = h.model().materials().map(|m| m.id).take(2).collect();
    h.app.concept_pick(super::concept_ui::ConceptPick::Paint);
    h.app.mass_settings.material = mats[0];
    h.app.paint_click(p(3.0, 2.0));
    assert_eq!(
        h.model().face_paint(id.0, archisim_core::FaceRef::Top),
        Some(mats[0]),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    // Divided: a square drawn on its top in sketch mode.
    h.app.set_tool(Tool::Arrow);
    h.app.start_sketch(crate::sketch::SketchTarget::Zones(
        Element::Slab(id),
        archisim_core::FaceRef::Top,
    ));
    h.frame();
    assert!(
        !h.app.ed.hidden().contains(&Element::Slab(id)),
        "the slab stays in sight"
    );
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let view = archisim_core::ViewRef::Level(level);
    h.app
        .ed
        .transact("Líneas", |m| {
            let c = [p(1.0, 1.0), p(3.0, 1.0), p(3.0, 3.0), p(1.0, 3.0)];
            for i in 0..4 {
                m.add_draft(archisim_core::NewDraft::new(
                    view,
                    layer,
                    archisim_core::Shape::Line {
                        a: c[i],
                        b: c[(i + 1) % 4],
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Dividir cara"));
    assert_eq!(h.model().face_zones().count(), 1);
    // Painted apart: inside the zone, the zone; outside, the whole top.
    h.app.concept_pick(super::concept_ui::ConceptPick::Paint);
    h.app.mass_settings.material = mats[1];
    h.app.paint_click(p(2.0, 2.0));
    let z = h.model().face_zones().next().unwrap().clone();
    assert_eq!(z.material, Some(mats[1]));
    assert_eq!(
        h.model().face_paint(id.0, archisim_core::FaceRef::Top),
        Some(mats[0])
    );
    // It is drawn in 3D over the top, and in plan.
    let solids = archisim_geom::solid::model_solids(h.model());
    let tris = archisim_geom::solid::face_zone_triangles(h.model(), &solids);
    assert_eq!(tris.len(), 2, "a square in two triangles");
    for (_, t, _) in &tris {
        for v in t {
            assert!(
                v[0] > 0.99 && v[0] < 3.01 && v[1] > 0.99 && v[1] < 3.01,
                "{t:?}"
            );
        }
    }
    let svg = archisim_plan::render_plan(h.model(), level, &archisim_plan::PlanOptions::default());
    assert!(svg.contains("face-zone"));
    // Divided again with nothing: the zone goes.
    h.app.set_tool(Tool::Arrow);
    h.app.start_sketch(crate::sketch::SketchTarget::Zones(
        Element::Slab(id),
        archisim_core::FaceRef::Top,
    ));
    h.frame();
    let lines: Vec<_> = h
        .model()
        .drafts_in(view)
        .filter(|d| d.layer == layer)
        .map(|d| d.id)
        .collect();
    assert_eq!(lines.len(), 4, "the zone comes back as lines");
    h.app
        .ed
        .transact("Borrar", |m| {
            for l in &lines {
                m.remove_draft(*l)?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert_eq!(h.model().face_zones().count(), 0);
    // A column's sides are told apart by the way they look.
    use archisim_geom::solid::{face_of, SolidOwner};
    let col = archisim_core::ColumnId(1);
    let f = |n: [f64; 3]| face_of(h.model(), SolidOwner::Column(col), [0.0, 0.0, 1.0], n);
    assert_eq!(f([0.0, 0.0, 1.0]), Some(archisim_core::FaceRef::Top));
    assert_ne!(f([1.0, 0.0, 0.0]), f([0.0, 1.0, 0.0]));
}

/// A wall's side divided and its profile edited in elevation (sketch mode
/// on a view of its own, G2/G3): the lines drawn there become zones of the
/// face, which Pintar paints apart, and the wall's profile.
#[test]
fn wall_faces_and_profiles_are_sketched_in_elevation() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wt = ed.model().wall_types().next().unwrap().id;
    let w = ed
        .transact("Muro", |m| {
            m.add_wall(archisim_core::NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    let draw = |h: &mut Harness, c: [Point2; 4]| {
        let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
        let ViewMode::Drafting(v) = h.app.mode else {
            panic!("the sketch is drawn on a view of its own");
        };
        h.app
            .ed
            .transact("Líneas", |m| {
                for i in 0..4 {
                    m.add_draft(archisim_core::NewDraft::new(
                        archisim_core::ViewRef::Drafting(v),
                        layer,
                        archisim_core::Shape::Line {
                            a: c[i],
                            b: c[(i + 1) % 4],
                        },
                    ))?;
                }
                Ok(())
            })
            .unwrap();
    };
    // The exterior side: a band at the bottom, drawn as seen from outside
    // (the wall's start on the right).
    h.app.start_sketch(crate::sketch::SketchTarget::WallFace(
        w,
        archisim_core::FaceSide::Exterior,
    ));
    h.frame();
    assert!(h
        .model()
        .draw_layer_by_name("Boceto · referencia")
        .is_some());
    draw(&mut h, [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]);
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Dividir cara"));
    assert!(h.model().draft_views().is_empty(), "its view is gone");
    let z = h.model().paint_zones().next().unwrap().clone();
    // Mirrored back: from 3 to 4 m along the wall.
    let xs: Vec<f64> = z.outline.iter().map(|q| q.x).collect();
    assert!(xs.iter().all(|x| *x > 2.99 && *x < 4.01), "{:?}", z.outline);
    // Its profile: a gable drawn over it.
    h.app
        .start_sketch(crate::sketch::SketchTarget::WallProfile(w));
    h.frame();
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("in elevation");
    };
    h.app
        .ed
        .transact("Hastial", |m| {
            let old: Vec<_> = m
                .drafts_in(archisim_core::ViewRef::Drafting(v))
                .filter(|d| d.layer == layer)
                .map(|d| d.id)
                .collect();
            for id in old {
                m.remove_draft(id)?;
            }
            let c = [
                p(0.0, 0.0),
                p(4.0, 0.0),
                p(4.0, 2.5),
                p(2.0, 3.5),
                p(0.0, 2.5),
            ];
            for i in 0..5 {
                m.add_draft(archisim_core::NewDraft::new(
                    archisim_core::ViewRef::Drafting(v),
                    layer,
                    archisim_core::Shape::Line {
                        a: c[i],
                        b: c[(i + 1) % 5],
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Editar perfil"));
    let wall = h.model().wall(w).unwrap();
    assert!(wall.profile.is_some());
    assert!((wall.height - 3.5).abs() < 1e-9);
    assert!(matches!(h.app.mode, ViewMode::Plan));
}

/// «Dividir cara» started in 3D: the face is divided in elevation, on a
/// view of its own, and back in the 3D at the end (not in a plan); Pintar
/// then paints the zone clicked, and the 3D draws it in its colour.
#[test]
fn a_face_divided_in_3d_goes_back_to_3d_and_paints() {
    use super::concept_ui::ConceptPick;
    use super::toolbox::Pick;
    use archisim_core::FaceSide;
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wt = ed.model().wall_types().next().unwrap().id;
    let w = ed
        .transact("Muro", |m| {
            m.add_wall(archisim_core::NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(6.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 3.0,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    h.key(Key::F3);
    h.frame();
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    // From the north: the wall's exterior face (on its left, +y).
    h.app.v3d.camera.target = glam::Vec3::new(3.0, 0.0, 1.5);
    h.app.v3d.camera.yaw = 1.57;
    h.app.v3d.camera.pitch = 0.2;
    h.app.v3d.camera.distance = 12.0;
    h.frame();
    h.app.pick(Pick::Concept(ConceptPick::Paint));
    h.app.divide_face_pick = true;
    h.frame();
    h.click_screen(screen_3d(&h, 3.0, 0.2, 1.5));
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("the face is divided in elevation: {:?}", h.app.mode);
    };
    let st = h.app.sketch.as_ref().expect("in sketch mode");
    assert!(matches!(
        st.sketch.target,
        crate::sketch::SketchTarget::WallFace(x, FaceSide::Exterior) if x == w
    ));
    // A rectangle in the middle of the face (from 2 to 4 m, up to 2 m).
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    h.app
        .ed
        .transact("Líneas", |m| {
            let c = [p(2.0, 0.5), p(4.0, 0.5), p(4.0, 2.5), p(2.0, 2.5)];
            for i in 0..4 {
                m.add_draft(archisim_core::NewDraft::new(
                    archisim_core::ViewRef::Drafting(v),
                    layer,
                    archisim_core::Shape::Line {
                        a: c[i],
                        b: c[(i + 1) % 4],
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(
        h.app.mode,
        ViewMode::ThreeD,
        "back in the 3D it started from"
    );
    assert_eq!(h.model().paint_zones().count(), 1);
    // Painted in another material: the zone takes it, and the 3D draws it.
    let other = h
        .model()
        .materials()
        .filter(|m| m.category != "vegetation")
        .last()
        .unwrap()
        .clone();
    h.app.mass_settings.material = other.id;
    h.app.pick(Pick::Concept(ConceptPick::Paint));
    h.frame();
    h.click_screen(screen_3d(&h, 3.0, 0.2, 1.5));
    let zones: Vec<_> = h.model().paint_zones().cloned().collect();
    assert_eq!(zones.len(), 1, "{zones:?}");
    assert_eq!(zones[0].material, other.id);
    let tris = archisim_geom::solid::paint_zone_triangles(h.model());
    assert!(
        !tris.is_empty()
            && tris
                .iter()
                .all(|t| t.2 == h.model().surface_color(other.id)),
        "{:?} {zones:?}",
        tris.first()
    );
}

/// A side of a column divided in its own elevation (a face standing up):
/// the zone sketched there is painted on that side in 3D, a hair out of
/// it. And the treads of a stair are painted all at once, by material.
#[test]
fn sides_of_columns_are_divided_and_stairs_painted() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let ty = ed.model().member_types().next().unwrap().id;
    let c = ed
        .transact("Pilar", |m| {
            m.add_column(archisim_core::NewColumn {
                member_type: ty,
                level,
                position: p(2.0, 2.0),
                rotation: 0.0,
                base_offset: 0.0,
                top: archisim_core::WallTop::Unconnected,
                height: 3.0,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    // A side of it, standing up.
    let side = (0..archisim_core::MEMBER_SIDES)
        .map(archisim_core::FaceRef::Side)
        .find(|f| archisim_geom::solid::face_frame(h.model(), c.0, *f, None).is_some())
        .expect("a side");
    let frame = archisim_geom::solid::face_frame(h.model(), c.0, side, None).unwrap();
    assert!(frame.vertical.is_some());
    let (lo, hi) = frame.extent().unwrap();
    assert!((hi.y - lo.y - 3.0).abs() < 0.05, "{lo:?} {hi:?}");
    h.app
        .start_sketch(crate::sketch::SketchTarget::Zones(Element::Column(c), side));
    h.frame();
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("a side is sketched in elevation");
    };
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let (x0, x1) = (lo.x + 0.02, hi.x - 0.02);
    let q = [p(x0, 0.0), p(x1, 0.0), p(x1, 1.0), p(x0, 1.0)];
    h.app
        .ed
        .transact("Zócalo", |m| {
            for i in 0..4 {
                m.add_draft(archisim_core::NewDraft::new(
                    archisim_core::ViewRef::Drafting(v),
                    layer,
                    archisim_core::Shape::Line {
                        a: q[i],
                        b: q[(i + 1) % 4],
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    let z = h.model().face_zones().next().unwrap().clone();
    assert_eq!(z.face, side);
    let mat = h.model().materials().next().unwrap().id;
    h.app
        .ed
        .transact("Pintar", |m| {
            m.set_face_zone(c.0, side, z.outline.clone(), Some(mat))
        })
        .unwrap();
    let solids = archisim_geom::solid::model_solids(h.model());
    let zones = archisim_geom::solid::face_zone_solids(h.model(), &solids);
    let tris: Vec<_> = zones.iter().flat_map(|s| s.triangles.iter()).collect();
    assert!(!tris.is_empty());
    // On the side, below 1 m.
    for t in &tris {
        for p in t.iter() {
            assert!(p[2] <= 1.0 + 1e-6 && p[2] >= -1e-6, "{p:?}");
            let q = frame.to_face(*p);
            assert!(q.x >= lo.x - 0.01 && q.x <= hi.x + 0.01, "{q:?}");
        }
    }
    // A stair's pieces of one material, painted all at once.
    let mut st = crate::editor::default_stair_settings(h.model());
    st.preset = archisim_core::StairPreset::Straight;
    let (path, design) = st
        .preset_on(
            h.model(),
            level,
            p(6.0, 0.0),
            archisim_core::Vec2::new(0.0, 1.0),
        )
        .unwrap();
    let s = h
        .app
        .ed
        .transact("Escalera", |m| {
            m.add_stair(archisim_core::NewStair {
                level,
                path,
                width: st.width,
                going: st.going,
                base_offset: 0.0,
                top: archisim_core::WallTop::Unconnected,
                height: st.height,
                waist: st.waist,
                material: st.material,
                usage: archisim_core::StairUse::Restricted,
                design,
            })
        })
        .unwrap();
    let solids =
        archisim_geom::solid::piece_solids(h.model(), archisim_geom::solid::SolidOwner::Stair(s));
    let piece = solids[0].material;
    h.app
        .ed
        .transact("Pintar", |m| {
            m.set_face_paint(s.0, archisim_core::FaceRef::Material(piece.0), Some(mat))
        })
        .unwrap();
    let painted =
        archisim_geom::solid::painted_material(h.model(), &solids[0], &solids[0].triangles[0]);
    assert_eq!(painted, Some(mat));
}

/// Ascensores (H4): the tool places a lift by the centre of its shaft
/// with Espacio turning it; its properties show and it is picked on every
/// level it stops at; moved, rotated and deleted as everything else.
#[test]
fn lifts_are_placed() {
    use super::toolbox::Pick;
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-2.0, -2.0), p(12.0, 10.0), 0.0);
    let pb = h.app.ed.level;
    let p1 = h
        .app
        .ed
        .transact("Planta", |m| {
            Ok::<_, archisim_core::ModelError>(m.add_level("P1", 3.2))
        })
        .unwrap();
    h.app.pick(Pick::Tool(Tool::Elevator));
    assert_eq!(h.app.tool, Tool::Elevator);
    h.frame();
    h.key(Key::Space);
    h.click_at(p(4.0, 4.0));
    let lift = h.model().elevators().next().unwrap().clone();
    assert_eq!(lift.level, pb);
    let mut levels = h.model().levels();
    levels.sort_by(|a, b| a.elevation.total_cmp(&b.elevation));
    assert_eq!(Some(lift.top), levels.last().map(|l| l.id));
    assert!(h.model().elevator_stops(lift.id).contains(&p1));
    assert!((lift.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!(lift.position.distance(p(4.0, 4.0)) < 1e-6);
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Elevator(lift.id)].into_iter().collect();
    h.frame();
    assert_eq!(
        crate::pick::pick(h.model(), p1, p(4.0, 4.0), 0.05),
        Some(Element::Elevator(lift.id))
    );
    let t = archisim_draft::Transform::translate(archisim_core::Vec2::new(1.0, 0.0));
    let sel: std::collections::BTreeSet<Element> =
        [Element::Elevator(lift.id)].into_iter().collect();
    let mut moved = h.model().clone();
    crate::xform::transform(&mut moved, &sel, &t, false).unwrap();
    assert!((moved.elevator(lift.id).unwrap().position.x - 5.0).abs() < 1e-9);
    h.key(Key::Delete);
    assert_eq!(h.model().elevators().count(), 0);
}

/// A roundabout put with a click near a crossing (U3): it goes to the
/// crossing, the roads are cut at its circle, and it can be picked and
/// moved; its properties are drawn.
#[test]
fn a_roundabout_on_a_crossing() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-50.0, 0.0), p(50.0, 0.0)), (p(0.0, -50.0), p(0.0, 50.0))] {
        h.type_text("w");
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    h.app.set_tool(Tool::Roundabout);
    h.frame();
    h.click_at(p(3.0, -2.0));
    assert_eq!(h.model().roundabouts().count(), 1);
    let c = h.model().roundabouts().next().unwrap().clone();
    assert!(c.centre.distance(p(0.0, 0.0)) < 1e-6, "{:?}", c.centre);
    let js = archisim_geom::crossroads::junctions(h.model(), c.level);
    assert_eq!(js.len(), 1);
    assert_eq!(js[0].ring, Some(c.id));
    assert_eq!(js[0].arms.len(), 4);
    // Selected, with its properties; then moved.
    assert!(h.app.ed.selection.contains(&Element::Roundabout(c.id)));
    h.key(Key::Escape);
    h.frame();
    h.app.ed.selection = [Element::Roundabout(c.id)].into_iter().collect();
    h.frame();
    let r = h.app.ed.transact("Plaza", |m| {
        m.edit_roundabout(c.id, |x| {
            x.plaza = true;
            x.island = 2.0;
            x.apron = 0.0;
        })
    });
    assert!(r.is_ok(), "{r:?}");
    h.frame();
    let sel = h.app.ed.selection.clone();
    let r = h.app.ed.transact("Mover", |m| {
        crate::drag::move_selection(m, &sel, p(5.0, 0.0))
    });
    assert!(r.is_ok(), "{r:?}");
    let now = h.model().roundabout(c.id).unwrap().centre;
    assert!(now.distance(p(5.0, 0.0)) < 1e-6, "{now:?}");
}

/// The Node tool (N1): a click near a crossing picks its node and the
/// properties are drawn; a change of kind, corner and setback is kept by
/// the node's key, undone in one step, and lost when a street goes.
#[test]
fn nodes_with_the_tool() {
    use archisim_core::{ArmSettings, CornerSettings, CornerShape, NodeKind, NodeSettings};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-50.0, 0.0), p(50.0, 0.0)), (p(0.0, -50.0), p(0.0, 50.0))] {
        h.type_text("w");
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    h.app.set_tool(Tool::Node);
    h.frame();
    h.click_at(p(2.0, -1.0));
    let level = h.app.ed.level;
    let key = super::node_ui::first_node(h.model(), level).unwrap();
    assert_eq!(h.app.node_pick.as_ref(), Some(&key));
    h.frame();
    let j = archisim_geom::crossroads::node_junction(h.model(), &key).unwrap();
    let arm = archisim_geom::crossroads::Junction::arm_ref(&j.arms[0]);
    let mut n = NodeSettings::new(key.clone());
    n.kind = Some(NodeKind::Raised);
    n.set_arm(
        arm,
        ArmSettings {
            setback: Some(12.0),
            ..Default::default()
        },
    );
    n.set_corner(
        arm,
        CornerSettings {
            radius: Some(5.0),
            shape: Some(CornerShape::Chamfer),
            ..Default::default()
        },
    );
    let r = h.app.ed.transact("Nudo", |m| m.set_node(n.clone()));
    assert!(r.is_ok(), "{r:?}");
    h.frame();
    assert_eq!(h.model().node(&key), Some(&n));
    let j = archisim_geom::crossroads::node_junction(h.model(), &key).unwrap();
    assert_eq!(j.kind, NodeKind::Raised);
    assert!(!j.ramps.is_empty());
    assert!(j.plate.len() >= 3);
    // Undone in one step.
    h.app.ed.undo();
    assert!(h.model().node(&key).is_none());
    h.app.ed.redo();
    assert!(h.model().node(&key).is_some());
    // The setback by its handle: dragging the end of an arm out.
    let j = archisim_geom::crossroads::node_junction(h.model(), &key).unwrap();
    let a = j.arms[1].clone();
    let end = a.origin + a.dir * a.cut;
    h.drag(end, end + a.dir * 6.0);
    let got = h
        .model()
        .node(&key)
        .unwrap()
        .arm(archisim_geom::crossroads::Junction::arm_ref(&a))
        .setback
        .unwrap();
    assert!((got - (a.cut + 6.0)).abs() < 0.05, "{got} {}", a.cut);
    // A corner's handle: dragged out along its bisector, a larger radius.
    let j = archisim_geom::crossroads::node_junction(h.model(), &key).unwrap();
    let (c0, c1) = (j.arms[1].clone(), j.arms[2].clone());
    let (apex, bis, half) = archisim_geom::crossroads::corner_frame(&c0, &c1).unwrap();
    let r0 = h
        .model()
        .node(&key)
        .unwrap()
        .corner(archisim_geom::crossroads::Junction::arm_ref(&c0))
        .radius
        .unwrap_or(4.0);
    let from = archisim_geom::crossroads::corner_middle(apex, bis, half, r0);
    let to = archisim_geom::crossroads::corner_middle(apex, bis, half, 9.0);
    h.drag(from, to);
    let got = h
        .model()
        .node(&key)
        .unwrap()
        .corner(archisim_geom::crossroads::Junction::arm_ref(&c0))
        .radius
        .unwrap();
    assert!((got - 9.0).abs() < 0.1, "{got}");
    // The free end of a street: picked, and made a dead end.
    h.click_at(p(49.0, 0.0));
    let end_key = h.app.node_pick.clone().unwrap();
    assert_eq!(end_key.roads.len(), 1);
    h.frame();
    let mut n = NodeSettings::new(end_key.clone());
    n.kind = Some(NodeKind::DeadEnd);
    let r = h.app.ed.transact("Nudo", |m| m.set_node(n.clone()));
    assert!(r.is_ok(), "{r:?}");
    h.frame();
    assert!(
        archisim_geom::crossroads::node_junction(h.model(), &end_key)
            .is_some_and(|j| j.kind == NodeKind::DeadEnd)
    );
    h.click_at(p(2.0, -1.0));
    // A street deleted: the node goes with it.
    let road = key.road_ids().next().unwrap();
    let r = h.app.ed.transact("Borrar", |m| m.remove_road(road));
    assert!(r.is_ok(), "{r:?}");
    assert!(h.model().node(&key).is_none());
}

/// Drawing streets without rules and with precision (N2): in anarchy a
/// street crosses another without a junction; a curve typed by its radius
/// and turn is tangent to the stretch before; a street gets a uniform
/// grade and a parallel one; a node becomes a roundabout.
#[test]
fn hide_pieces_and_let_a_zebra_go() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    h.click_at(p(-50.0, 0.0));
    h.click_at(p(50.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    let road = h.model().roads().next().unwrap().id;
    // Markings and a zebra at its middle.
    let mat = h.model().road(road).unwrap().pavement;
    let r = h.app.ed.transact("Paso", |m| {
        m.edit_road(road, |x| {
            x.section.markings = Some(mat);
            x.section.crossings.push(archisim_core::Crossing {
                at: 50.0,
                width: 4.0,
            });
        })
    });
    assert!(r.is_ok());
    let before = h.model().road(road).unwrap().visible_markings(&[]);
    // A dash of the lane line, west of the zebra.
    let dash = before
        .iter()
        .map(|m| archisim_core::middle_of(m))
        .find(|c| c.y.abs() < 0.2 && c.x < -10.0 && c.x > -25.0)
        .expect("a dash");
    h.app.act(super::toolbox::Action::HidePieces);
    assert!(h.app.piece_pick.is_some());
    h.click_at(dash);
    let after = h.model().road(road).unwrap().visible_markings(&[]);
    assert_eq!(after.len(), before.len() - 1);
    // The zebra let go: a marking, selected.
    h.app.act(super::toolbox::Action::DetachCrossing);
    h.click_at(p(0.5, 1.0));
    // The street keeps its lowered kerbs; the bars are the marking's now.
    assert_eq!(h.model().road(road).unwrap().section.crossings.len(), 1);
    assert!(h.model().road(road).unwrap().visible_markings(&[]).len() < after.len());
    assert_eq!(h.model().markings().count(), 1);
    assert!(matches!(
        h.app.ed.selection.iter().next(),
        Some(Element::Marking(_))
    ));
    // The street's properties show the pieces hidden.
    h.app.ed.selection = [Element::Road(road)].into_iter().collect();
    h.frame();
    let r = h
        .app
        .ed
        .transact("Mostrar", |m| m.show_pieces(road).map(|_| ()));
    assert!(r.is_ok());
    assert!(h.model().road(road).unwrap().hidden.is_empty());
    // A window over the dashes west of the zebra hides them all at once.
    h.app.ed.selection.clear();
    h.app.act(super::toolbox::Action::HidePieces);
    let shown = h.model().road(road).unwrap().visible_markings(&[]).len();
    h.drag(p(-30.0, -0.6), p(-8.0, 0.6));
    let hidden = h.model().road(road).unwrap().hidden.len();
    assert!(hidden >= 2, "{hidden}");
    assert_eq!(
        h.model().road(road).unwrap().visible_markings(&[]).len(),
        shown - hidden
    );
    // One of them, clicked again (faint), comes back.
    let gone = h.model().road(road).unwrap().hidden_shapes(&[]);
    let back = archisim_core::middle_of(&gone[0].1);
    h.click_at(back);
    assert_eq!(h.model().road(road).unwrap().hidden.len(), hidden - 1);
    h.app.ed.undo();
    h.app.ed.undo();
    assert!(h.model().road(road).unwrap().hidden.is_empty());
}

/// The remates of N4 to N7: a node's arrow and sign let go, a zone for
/// «Sustituir todos» drawn freely or taken from a plot, and the zone painted
/// over several plots with a brush.
#[test]
fn arrows_signs_free_zones_and_the_zone_brush() {
    use archisim_geom::crossroads::{self, Junction};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-50.0, 0.0), p(50.0, 0.0)), (p(0.0, -50.0), p(0.0, 50.0))] {
        h.type_text("w");
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    let level = h.app.ed.level;
    // The east arm: a stop and its lane only straight on (an arrow).
    let j = crossroads::junctions(h.model(), level).remove(0);
    let key = j.key.clone().unwrap();
    let east = j.arms.iter().find(|a| a.dir.x > 0.9).unwrap();
    let mut n = archisim_core::NodeSettings::new(key.clone());
    n.set_arm(
        Junction::arm_ref(east),
        archisim_core::ArmSettings {
            sign: Some(archisim_core::ArmSign::Stop),
            turns: Some(vec![archisim_core::Turns::STRAIGHT]),
            ..Default::default()
        },
    );
    assert!(h.app.ed.transact("Nudo", |m| m.set_node(n)).is_ok());
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(!j.arrows.is_empty() && !j.signs.is_empty());
    let arrow = j.arrows[0].clone();
    let post = j.signs[0].0;
    // Let the arrow go: a marking of its own; the node paints it no more.
    h.app.act(super::toolbox::Action::DetachCrossing);
    let mid = arrow.path[0] + (arrow.path[1] - arrow.path[0]) * 2.5;
    h.click_at(mid);
    assert_eq!(h.model().markings().count(), 1);
    let j2 = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(j2.arrows.len() < j.arrows.len());
    // And the sign: an object «Señal de tráfico» where it was.
    h.app.act(super::toolbox::Action::DetachCrossing);
    h.click_at(post);
    let o = h
        .model()
        .objects()
        .find(|o| o.position.distance(post) < 1e-6)
        .expect("the sign, as an object");
    let t = h.model().object_type(o.object_type).unwrap();
    assert!(t.name.starts_with("Stop"), "{}", t.name);
    let j3 = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(j3.signs.is_empty());
    // Two plots east of the crossing.
    let plots: Vec<_> = (0..2)
        .map(|i| {
            let x0 = 12.0 + i as f64 * 12.0;
            let mut id = None;
            let r = h.app.ed.transact("Parcela", |m| {
                id = Some(m.add_plot(archisim_core::NewPlot {
                    name: format!("P{i}"),
                    level,
                    outline: vec![
                        p(x0, 10.0),
                        p(x0 + 10.0, 10.0),
                        p(x0 + 10.0, 30.0),
                        p(x0, 30.0),
                    ],
                    setback: 0.0,
                    reference: String::new(),
                })?);
                Ok::<(), archisim_core::ModelError>(())
            });
            assert!(r.is_ok());
            id.unwrap()
        })
        .collect();
    // «Sustituir todos» in a free outline, and in a plot.
    h.app.act(super::toolbox::Action::Replace);
    h.frame();
    h.app.replace.picking = Some(super::replace_ui::AreaPick::Free(Vec::new()));
    for q in [p(-30.0, -5.0), p(-20.0, -5.0), p(-25.0, 5.0)] {
        h.click_at(q);
    }
    h.key(Key::Enter);
    assert!(h.app.replace.picking.is_none());
    assert_eq!(h.app.replace.area.as_ref().map(|a| a.len()), Some(3));
    h.app.replace.picking = Some(super::replace_ui::AreaPick::Plot);
    h.click_at(p(17.0, 20.0));
    let a = h.app.replace.area.clone().unwrap();
    assert!((archisim_core::signed_area(&a).abs() - 200.0).abs() < 1e-6);
    h.frame();
    h.app.replace.open = false;
    // The zone brush over both plots.
    h.app.blocks.zone = archisim_core::BlockZone::OldTown;
    h.app.blocks.brush = true;
    h.app.blocks.brush_radius = 4.0;
    h.drag(p(17.0, 20.0), p(29.0, 20.0));
    for id in &plots {
        assert_eq!(
            h.model().plot(*id).unwrap().zone,
            Some(archisim_core::BlockZone::OldTown)
        );
    }
    h.key(Key::Escape);
    assert!(!h.app.blocks.brush);
    // The 3D view: a click with «Ocultar piezas» hides what is under it.
    h.frame();
}

/// The remates of N8 and N2: the outline of the surroundings drawn on the
/// plan, and the angle drawn while a street goes on from another.
#[test]
fn surroundings_outline_and_trace_dims() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.app.carto_download = Some(super::carto_download_ui::CartoDownload::default());
    h.frame();
    h.app.start_carto_outline(true);
    for q in [p(-40.0, -40.0), p(40.0, -40.0), p(40.0, 40.0)] {
        h.click_at(q);
    }
    h.move_to(p(-40.0, 40.0));
    h.frame();
    h.click_at(p(-40.0, 40.0));
    h.click_at(p(-40.0, -40.0));
    assert!(h.app.carto_outline_pick.is_none());
    let o = &h.app.carto_download.as_ref().unwrap().options;
    assert_eq!(o.outline.as_ref().map(|x| x.len()), Some(4));
    assert!(o.contains(p(30.0, 30.0)) && !o.contains(p(50.0, 0.0)));
    assert!(o.reach() > 50.0);
    h.app.carto_download = None;
    // A street, and another going on from its end, turning: the angle is
    // drawn while it is traced.
    h.type_text("w");
    h.click_at(p(-50.0, 0.0));
    h.click_at(p(0.0, 0.0));
    h.move_to(p(30.0, 30.0));
    h.frame();
    h.key(Key::Enter);
    h.key(Key::Escape);
}

#[test]
fn surfaces_drawn_by_their_outline() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    // A street east–west to snap to.
    h.type_text("w");
    h.click_at(p(-50.0, 0.0));
    h.click_at(p(50.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    // A car park north of it, by its corners.
    h.app.act(super::toolbox::Action::Surface(
        archisim_core::SurfaceKind::Parking,
    ));
    assert_eq!(h.app.tool, Tool::Plot);
    h.frame();
    for q in [p(-20.0, 15.0), p(20.0, 15.0), p(20.0, 35.0), p(-20.0, 35.0)] {
        h.click_at(q);
    }
    h.click_at(p(-20.0, 15.0));
    let s = h.model().surfaces().next().expect("a car park").clone();
    assert_eq!(s.kind, archisim_core::SurfaceKind::Parking);
    assert!(s.bay_count() > 20, "{}", s.bay_count());
    // No plot was made.
    assert_eq!(h.model().plots().count(), 0);
    // Its properties, and a change of edge.
    h.app.set_tool(Tool::Arrow);
    h.app.ed.selection = [Element::Surface(s.id)].into_iter().collect();
    h.frame();
    let r = h.app.ed.transact("Borde", |m| {
        m.edit_surface(s.id, |x| x.edge = archisim_core::SurfaceEdge::Kerb)
    });
    assert!(r.is_ok());
    // Copied 50 m away: the same settings.
    let r = h.app.ed.transact("Copia", |m| {
        crate::drag::copy(
            m,
            &[Element::Surface(s.id)].into_iter().collect(),
            p(0.0, -50.0),
        )
        .map(|_| ())
    });
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(h.model().surfaces().count(), 2);
    assert!(h
        .model()
        .surfaces()
        .all(|x| x.edge == archisim_core::SurfaceEdge::Kerb && x.bays.is_some()));
    // The 3D has it.
    let solids = archisim_geom::urban_surfaces::surface_solids(h.model(), s.id);
    assert!(solids.len() >= 3);
    h.frame();
}

#[test]
fn stretches_and_replace_all() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    h.click_at(p(-50.0, 0.0));
    h.click_at(p(50.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    let road = h.model().roads().next().unwrap().id;
    // A stretch of its own: the properties draw it.
    let other = h
        .model()
        .materials()
        .map(|m| m.id)
        .find(|m| *m != h.model().road(road).unwrap().pavement)
        .unwrap();
    let mut k = archisim_core::RoadSkin::new(20.0, 40.0);
    k.pavement = Some(other);
    let r = h
        .app
        .ed
        .transact("Tramo", |m| m.set_road_skins(road, vec![k]));
    assert!(r.is_ok(), "{r:?}");
    h.app.ed.selection = [Element::Road(road)].into_iter().collect();
    h.frame();
    // «Sustituir todos»: open it, pick an area on the plan.
    h.app.act(super::toolbox::Action::Replace);
    assert!(h.app.replace.open);
    h.frame();
    h.app.replace.picking = Some(super::replace_ui::AreaPick::Rect);
    h.click_at(p(-45.0, -20.0));
    h.click_at(p(-35.0, 20.0));
    assert!(h.app.replace.picking.is_none());
    let scope = h.app.replace.scope(h.app.ed.level).unwrap();
    let pave = h.model().road(road).unwrap().pavement;
    let r = h.app.ed.transact("Sustituir", |m| {
        m.replace_road_material(pave, other, &scope).map(|_| ())
    });
    assert!(r.is_ok(), "{r:?}");
    let rr = h.model().road(road).unwrap();
    assert_eq!(rr.skins.len(), 2);
    assert_eq!(rr.materials_at(10.0).0, other);
    assert_eq!(rr.materials_at(80.0).0, pave);
    // The window with the materials page.
    h.app.replace.what = super::replace_ui::ReplaceWhat::Materials;
    h.frame();
}

#[test]
fn lanes_and_islands_with_the_node_tool() {
    use archisim_geom::crossroads::{self, Junction};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-50.0, 0.0), p(50.0, 0.0)), (p(0.0, -50.0), p(0.0, 50.0))] {
        h.type_text("w");
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    h.app.set_tool(Tool::Node);
    h.frame();
    h.click_at(p(2.0, -1.0));
    let key = h.app.node_pick.clone().expect("a node");
    h.frame();
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert_eq!(j.lanes.len(), 12);
    // Connect by hand: the lane coming in from the east only to the north.
    let east = j.arms.iter().find(|a| a.dir.x > 0.9).unwrap().clone();
    let north = j.arms.iter().find(|a| a.dir.y > 0.9).unwrap().clone();
    h.app.node_mode = super::node_ui::NodeMode::Link(None);
    h.frame();
    h.click_at(crossroads::lane_end(&east, east.lanes_in[0]));
    assert!(matches!(
        h.app.node_mode,
        super::node_ui::NodeMode::Link(Some(_))
    ));
    // It had three worked out; clicking the north one takes it away.
    h.click_at(crossroads::lane_end(&north, north.lanes_out[0]));
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    let from_east: Vec<_> = j
        .lanes
        .iter()
        .filter(|c| c.from == Junction::arm_ref(&east))
        .collect();
    assert_eq!(from_east.len(), 2, "two left of the three");
    assert!(from_east.iter().all(|c| c.by_hand));
    assert!(from_east
        .iter()
        .all(|c| c.to.road != north.road || c.to.forward != north.forward));
    // Its lane gets arrows now (changed by hand).
    assert!(j.arm_paint.iter().any(|(r, _)| *r == east.road));
    h.key(Key::Enter);
    assert_eq!(h.app.node_mode, super::node_ui::NodeMode::Pick);
    // A painted island in the south-east corner.
    h.app.node_mode =
        super::node_ui::NodeMode::Island(Vec::new(), archisim_core::IslandPaint::Chevrons);
    for q in [p(9.0, -9.0), p(14.0, -9.0), p(11.5, -14.0)] {
        h.click_at(q);
    }
    h.key(Key::Enter);
    let n = h.model().node(&key).unwrap();
    assert_eq!(n.islands.len(), 1);
    assert_eq!(n.links.len(), 2);
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(j.marks.len() > 3, "the island's border and its hatching");
    // The properties draw the groups Carriles and Isletas pintadas.
    h.frame();
    // One step of Undo takes the island away.
    h.app.ed.undo();
    assert!(h.model().node(&key).unwrap().islands.is_empty());
    // The turns of a lane, from the model.
    let mut n = h.model().node(&key).cloned().unwrap();
    n.set_arm(
        Junction::arm_ref(&north),
        archisim_core::ArmSettings {
            turns: Some(vec![archisim_core::Turns::STRAIGHT]),
            stop_back: Some(2.0),
            ..Default::default()
        },
    );
    let r = h.app.ed.transact("Giros", |m| m.set_node(n));
    assert!(r.is_ok());
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert_eq!(
        j.lanes
            .iter()
            .filter(|c| c.from == Junction::arm_ref(&north))
            .count(),
        1
    );
    // The plan draws it all.
    h.app.set_tool(Tool::Arrow);
    h.frame();
}

/// The remates of the tool Nudo: a lane left without a way out when its
/// last connection is taken away, the centre dragged without moving the
/// streets, an island's corner dragged, an arm flattened and a dead end in
/// hammerhead from the properties.
#[test]
fn node_centre_no_exit_and_island_corners() {
    use archisim_geom::crossroads::{self, Junction};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    for (a, b) in [(p(-50.0, 0.0), p(50.0, 0.0)), (p(0.0, -50.0), p(0.0, 50.0))] {
        h.type_text("w");
        h.click_at(a);
        h.click_at(b);
        h.key(Key::Enter);
        h.key(Key::Escape);
    }
    h.app.set_tool(Tool::Node);
    h.frame();
    h.click_at(p(2.0, -1.0));
    let key = h.app.node_pick.clone().expect("a node");
    h.frame();
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    let east = j.arms.iter().find(|a| a.dir.x > 0.9).unwrap().clone();
    let er = Junction::arm_ref(&east);
    let outs: Vec<_> = j
        .lanes
        .iter()
        .filter(|c| c.from == er)
        .map(|c| {
            let b = j
                .arms
                .iter()
                .find(|a| Junction::arm_ref(a) == c.to)
                .unwrap();
            crossroads::lane_end(b, b.lanes_out[c.to_lane])
        })
        .collect();
    assert_eq!(outs.len(), 3);
    // Take each of its three connections away.
    for q in outs {
        h.app.node_mode = super::node_ui::NodeMode::Link(None);
        h.click_at(crossroads::lane_end(&east, east.lanes_in[0]));
        h.click_at(q);
    }
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(
        j.lanes.iter().all(|c| c.from != er),
        "no way out by the east lane"
    );
    h.app.node_mode = super::node_ui::NodeMode::Pick;
    // Its centre dragged 3 m south: the streets stay, the north arm ends
    // later.
    let north_cut = j.arms.iter().find(|a| a.dir.y > 0.9).unwrap().cut;
    h.frame();
    h.drag(j.centre, j.centre + archisim_core::Vec2::new(0.0, -3.0));
    let j = crossroads::node_junction(h.model(), &key).unwrap();
    assert!((j.centre.y + 3.0).abs() < 0.1, "{:?}", j.centre);
    let cut = j.arms.iter().find(|a| a.dir.y > 0.9).unwrap().cut;
    assert!(cut > north_cut + 2.5, "{cut} {north_cut}");
    assert!(h.model().roads().all(|r| r.axis.len() == 2));
    // An island, and one of its corners dragged.
    h.app.node_mode =
        super::node_ui::NodeMode::Island(Vec::new(), archisim_core::IslandPaint::Fill);
    for q in [p(9.0, -9.0), p(14.0, -9.0), p(11.5, -14.0)] {
        h.click_at(q);
    }
    h.key(Key::Enter);
    h.frame();
    h.drag(p(14.0, -9.0), p(16.0, -8.0));
    let (o, u) = crossroads::node_frame(&j.arms, j.at);
    let n = h.model().node(&key).unwrap().clone();
    let moved = n.islands[0]
        .points
        .iter()
        .map(|q| o + u * q.x + u.perp_left() * q.y)
        .any(|q| q.distance(p(16.0, -8.0)) < 0.3);
    assert!(moved, "{:?}", n.islands[0].points);
    // The properties draw the new rows; then a flattened arm.
    h.frame();
    let mut n = n;
    let mut s = n.arm(er);
    s.flatten = Some(6.0);
    n.set_arm(er, s);
    assert!(h.app.ed.transact("Aplanar", |m| m.set_node(n)).is_ok());
    let j2 = crossroads::node_junction(h.model(), &key).unwrap();
    assert!(j2.flattened.iter().any(|f| (*f - 6.0).abs() < 1e-9));
    // The 3D view draws the node with its handles and lanes.
    h.app.mode = ViewMode::ThreeD;
    h.frame();
    h.app.mode = ViewMode::Plan;
    h.app.set_tool(Tool::Arrow);
    h.frame();
}

#[test]
fn streets_without_rules_and_with_precision() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-80.0, -80.0), p(80.0, 80.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    // A street east–west.
    h.type_text("w");
    h.click_at(p(-60.0, 0.0));
    h.click_at(p(60.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    let first = h.model().roads().next().unwrap().id;
    // Another across it, in anarchy: no crossing.
    h.type_text("w");
    h.app.road_settings.anarchy = true;
    h.click_at(p(0.0, -60.0));
    h.click_at(p(0.0, 60.0));
    // Then a curve typed: 20 m of radius, a quarter turn to the left.
    h.app.road_settings.radius = 20.0;
    h.app.road_settings.turn = 90.0;
    let a = *h.app.road_points.first().unwrap();
    let (id, end) = h.app.road_chain.unwrap();
    let dir = archisim_core::road_end_direction(h.model(), id, end).unwrap();
    let arc = archisim_core::arc_stretch(a, dir, 20.0, std::f64::consts::FRAC_PI_2, 2.0);
    let tip = *arc.last().unwrap();
    h.app.road_typed_arc = Some(arc);
    h.app.road_click(tip);
    h.app.road_typed_arc = None;
    h.key(Key::Enter);
    h.key(Key::Escape);
    let level = h.app.ed.level;
    let free: Vec<_> = h.model().roads().filter(|r| r.free).collect();
    assert!(!free.is_empty());
    assert!(free
        .iter()
        .any(|r| r.axis.iter().any(|q| q.distance(tip) < 1e-6)));
    // The free street meets nothing.
    let js = archisim_geom::crossroads::junctions(h.model(), level);
    assert!(
        js.iter().all(|j| j.arms.iter().all(|x| x.road == first)),
        "{}",
        js.len()
    );
    // A uniform grade on the first street and a parallel one 25 m north.
    let r = h.app.ed.transact("Pendiente", |m| {
        m.road_uniform_grade(first, 0.0, 120.0, Some((0.0, 6.0)))
    });
    assert!(r.is_ok(), "{r:?}");
    assert!((h.model().road(first).unwrap().top_at(60.0) - 3.0).abs() < 1e-9);
    let r = h
        .app
        .ed
        .transact("Paralela", |m| m.parallel_road(first, 25.0));
    assert!(r.is_ok(), "{r:?}");
    // The properties of the street draw its group «Trazado».
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Road(first)].into_iter().collect();
    h.frame();
    // The two ends of a grade picked on the plan: from 10 m to 70 m of
    // the street, which starts at x = -60.
    h.app.road_grade_pick = Some((first, None));
    h.click_at(p(-50.0, 0.0));
    assert!(matches!(h.app.road_grade_pick, Some((_, Some(_)))));
    // Between the two clicks, the stretch is drawn on the plan (N2).
    h.move_to(p(0.0, 0.0));
    h.frame();
    h.click_at(p(10.0, 0.0));
    assert!(h.app.road_grade_pick.is_none());
    let form = h
        .ctx
        .data(|d| {
            d.get_temp::<super::urban_ui::LayoutForm>(egui::Id::unique(("road-layout", first)))
        })
        .unwrap();
    assert!(
        (form.from - 10.0).abs() < 0.5 && (form.to - 70.0).abs() < 0.5,
        "{} {}",
        form.from,
        form.to
    );
    let top = h.model().road(first).unwrap().top_at(10.0);
    assert!((form.z_from - top).abs() < 1e-9);
    // A crossing made a roundabout: a third street north–south, not free.
    h.app.road_settings.anarchy = false;
    let mat = h.model().materials().next().unwrap().id;
    let r = h.app.ed.transact("Calle", |m| {
        m.add_road(archisim_core::NewRoad {
            name: "Norte".into(),
            level,
            axis: vec![p(-50.0, -60.0), p(-50.0, 60.0)],
            section: archisim_core::RoadSection::default(),
            top_offset: 0.0,
            profile: Vec::new(),
            changes: Vec::new(),
            pavement: mat,
            kerb_material: mat,
            sidewalk_material: mat,
        })
    });
    assert!(r.is_ok(), "{r:?}");
    let j = archisim_geom::crossroads::node_at(h.model(), level, p(-50.0, 0.0), 5.0).unwrap();
    let rings = h.model().roundabouts().count();
    h.app.roundabout_at_node(j.at, &j.arms);
    assert_eq!(h.model().roundabouts().count(), rings + 1);
    let c = h.model().roundabouts().last().unwrap().clone();
    assert!(c.centre.distance(j.at) < 1e-6);
    assert!(c.radius >= 15.0);
}

/// Road markings with the tool (U4): a zebra across a road becomes the
/// road's crossing (with its lowered kerbs), an arrow turns with its
/// lane, a dashed line is drawn by its points; markings can be picked.
#[test]
fn markings_with_the_tool() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-30.0, -30.0), p(30.0, 30.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    h.click_at(p(-25.0, 0.0));
    h.click_at(p(25.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    let road = h.model().roads().next().unwrap().id;
    h.app.set_tool(Tool::Marking);
    h.app.marking_settings =
        super::marking_ui::MarkingSettings::of(archisim_core::MarkingKind::Zebra);
    h.frame();
    h.click_at(p(10.0, -4.0));
    h.click_at(p(10.0, 4.0));
    let r = h.model().road(road).unwrap();
    assert_eq!(r.section.crossings.len(), 1);
    assert!(
        (r.section.crossings[0].at - 35.0).abs() < 0.5,
        "{:?}",
        r.section.crossings
    );
    assert!(r
        .pieces()
        .iter()
        .any(|p| p.lowered == archisim_core::Lowered::Flush));
    assert_eq!(h.model().markings().count(), 0);
    // An arrow in the lane to the right of the axis goes forward.
    h.app.marking_settings =
        super::marking_ui::MarkingSettings::of(archisim_core::MarkingKind::ArrowStraight);
    h.frame();
    h.click_at(p(-10.0, -1.5));
    let a = h.model().markings().next().unwrap().clone();
    assert!((a.path[1] - a.path[0]).x > 0.9, "{:?}", a.path);
    // On the other side, back.
    h.click_at(p(-10.0, 1.5));
    let b = h.model().markings().last().unwrap().clone();
    assert!((b.path[1] - b.path[0]).x < -0.9, "{:?}", b.path);
    // A dashed line by its points.
    h.app.marking_settings =
        super::marking_ui::MarkingSettings::of(archisim_core::MarkingKind::Dashed);
    h.frame();
    h.click_at(p(-20.0, 2.0));
    h.click_at(p(0.0, 2.0));
    h.key(Key::Enter);
    assert_eq!(h.model().markings().count(), 3);
    let line = h.model().markings().last().unwrap().clone();
    assert_eq!(line.kind, archisim_core::MarkingKind::Dashed);
    h.app.ed.selection = [Element::Marking(line.id)].into_iter().collect();
    h.frame();
}

/// A network under the street with the Redes tile (U5): the pipe tool on
/// a sewer at its depth, its manholes and connections, its properties.
#[test]
fn a_sewer_under_the_street() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -30.0), p(90.0, 30.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.frame();
    h.app.pick(super::toolbox::Pick::Network);
    assert_eq!(h.app.tool, Tool::Pipe);
    assert_eq!(
        h.app.service_settings.pipe_system,
        archisim_core::ServiceSystem::Sewer
    );
    h.click_at(p(0.0, 0.0));
    assert_eq!(h.app.tool, Tool::Pipe);
    assert_eq!(h.app.run_points.len(), 1);
    h.click_at(p(40.0, 0.0));
    assert_eq!(h.app.run_points.len(), 2);
    h.key(Key::Enter);
    let run = h
        .model()
        .runs()
        .next()
        .unwrap_or_else(|| panic!("{:?}", h.app.message.as_ref().map(|m| m.text.clone())))
        .clone();
    assert_eq!(run.system, archisim_core::ServiceSystem::Sewer);
    assert!(run.elevation < -1.0 && run.slope > 0.0, "{run:?}");
    let r = h
        .app
        .ed
        .transact("Pozos", |m| m.add_manholes(run.id).map(drop));
    assert!(r.is_ok());
    assert_eq!(
        h.model()
            .devices()
            .filter(|d| d.kind == archisim_core::DeviceKind::Manhole)
            .count(),
        2
    );
    h.app.ed.selection = [Element::Run(run.id)].into_iter().collect();
    h.frame();
    assert!(archisim_plan::profile::run_profile_svg(h.model(), run.id).is_some());
}

/// U6: the tile «Edificio del entorno» fills a plot with a click; two
/// buildings change style at once, and in a row they share a party wall.
#[test]
fn buildings_of_the_surroundings() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -10.0), p(40.0, 30.0), 0.0);
    let level = h.app.ed.level;
    for x in [0.0, 8.0] {
        let r = h.app.ed.transact("Parcela", |m| {
            m.add_plot(archisim_core::NewPlot {
                name: "Parcela".into(),
                level,
                outline: vec![p(x, 0.0), p(x + 8.0, 0.0), p(x + 8.0, 15.0), p(x, 15.0)],
                setback: 0.0,
                reference: String::new(),
            })
            .map(drop)
        });
        assert!(r.is_ok());
    }
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.frame();
    h.app.pick(super::toolbox::Pick::EnvBuilding);
    assert_eq!(h.app.tool, Tool::Mass);
    assert_eq!(
        h.app.mass_settings.style,
        Some(archisim_core::BuildingStyle::Andalusian)
    );
    h.frame();
    h.click_at(p(4.0, 7.0));
    h.click_at(p(12.0, 7.0));
    let ids: Vec<_> = h.model().env_buildings().map(|b| b.id).collect();
    assert_eq!(
        ids.len(),
        2,
        "{:?}",
        h.app.message.as_ref().map(|m| m.text.clone())
    );
    assert_eq!(h.model().mass(ids[0]).unwrap().floors(), 2);
    assert_eq!(
        h.model().party_sides(ids[0]),
        vec![false, true, false, false]
    );
    // Both selected: one style for the two.
    h.app.ed.selection = ids.iter().map(|i| Element::Mass(*i)).collect();
    h.frame();
    let r = h.app.ed.transact("Estilo", |m| {
        m.restyle_masses(&ids, archisim_core::BuildingStyle::Ensanche)
            .map(drop)
    });
    assert!(r.is_ok());
    h.frame();
    assert!(h
        .model()
        .env_buildings()
        .all(|b| b.dress.unwrap().style == archisim_core::BuildingStyle::Ensanche));
}

/// U8: the tool «Pegatina» sticks a PNG on the face of a wall picked in
/// plan, facing out of it, at the height of the tool.
#[test]
fn a_decal_on_a_wall() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-5.0, -5.0), p(15.0, 5.0), 0.0);
    h.app.wall_settings.reference = ReferenceLine::Center;
    let s = h.app.wall_settings;
    h.app.ed.add_wall(&s, p(0.0, 0.0), p(10.0, 0.0)).unwrap();
    // A 2 × 1 picture, red.
    let mut png = Vec::new();
    {
        let mut e = png::Encoder::new(&mut png, 2, 1);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&[200, 20, 20, 255, 200, 20, 20, 255])
            .unwrap();
    }
    h.app.decal_settings.image = archisim_core::decal_image("cartel.png", png);
    h.app.decal_settings.width = 2.0;
    h.app
        .set_discipline(super::toolbox::Discipline::Architecture);
    h.frame();
    h.app.pick(super::toolbox::Pick::Tool(Tool::Decal));
    assert_eq!(h.app.tool, Tool::Decal);
    h.frame();
    let face = h
        .model()
        .walls()
        .next()
        .and_then(|w| h.model().wall_type(w.wall_type))
        .map(|t| t.thickness() / 2.0)
        .unwrap_or(0.1);
    h.click_at(p(5.0, -face - 0.1));
    let d = h
        .model()
        .decals()
        .next()
        .unwrap_or_else(|| panic!("{:?}", h.app.message.as_ref().map(|m| m.text.clone())))
        .clone();
    assert!(d.normal[1] < -0.99, "{:?}", d.normal);
    assert!((d.centre[2] - 1.6).abs() < 1e-9);
    assert!((d.height() - 1.0).abs() < 1e-9);
    assert!(h.app.ed.selection.contains(&Element::Decal(d.id)));
    h.frame();
    // In 3D, its squares with the picture's colour.
    let colours = archisim_geom::decals::decal_colors(h.model(), d.id).unwrap();
    assert!(colours.iter().all(|c| c[0] == [200, 20, 20]));
    // The wall moves 3 m north: the decal goes with it.
    let wall = h.model().walls().next().unwrap().id;
    let r = h
        .app
        .ed
        .transact("Mover", |m| m.move_wall(wall, p(0.0, 3.0), p(10.0, 3.0)));
    assert!(r.is_ok());
    let moved = h.model().decal(d.id).unwrap();
    assert!((moved.centre[1] - d.centre[1] - 3.0).abs() < 1e-9);
    assert_eq!(moved.host, d.host);
}

/// U2: a street's axis edited in sketch mode, as an open line: one more
/// stretch drawn at its end and accepted in one step.
#[test]
fn a_street_axis_in_sketch_mode() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let mat = ed.model().materials().next().unwrap().id;
    let id = ed
        .transact("Vial", |m| {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis: vec![p(0.0, 0.0), p(30.0, 0.0)],
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.fit_requested = true;
    h.frame();
    h.app.start_sketch(crate::sketch::SketchTarget::Road(id));
    h.frame();
    let view = archisim_core::ViewRef::Level(level);
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let count = |h: &Harness| {
        h.model()
            .drafts_in(view)
            .filter(|d| d.layer == layer)
            .count()
    };
    // Open: one line for one stretch, none back to the start.
    assert_eq!(count(&h), 1);
    assert!(h.app.ed.hidden().contains(&Element::Road(id)));
    h.app
        .ed
        .transact("Línea", |m| {
            m.add_draft(archisim_core::NewDraft::new(
                view,
                layer,
                archisim_core::Shape::Line {
                    a: p(30.0, 0.0),
                    b: p(40.0, 20.0),
                },
            ))
            .map(drop)
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    let axis = h.model().road(id).unwrap().axis.clone();
    assert_eq!(axis.len(), 3, "{axis:?}");
    assert!(axis[2].distance(p(40.0, 20.0)) < 1e-9);
    assert_eq!(count(&h), 0);
    assert_eq!(h.app.ed.undo_label(), Some("Editar el eje"));
}

/// U2: a street's kerbs and façade lines in sketch mode: the left façade
/// line pushed back 2 m in the middle becomes changes of section with
/// their transitions; the carriageway stays.
#[test]
fn a_street_widened_in_sketch_mode() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let mat = ed.model().materials().next().unwrap().id;
    let id = ed
        .transact("Vial", |m| {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis: vec![p(0.0, 0.0), p(100.0, 0.0)],
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.fit_requested = true;
    h.frame();
    h.app.ed.selection = [Element::Road(id)].into_iter().collect();
    h.frame();
    h.app
        .start_sketch(crate::sketch::SketchTarget::RoadEdges(id));
    h.frame();
    let view = archisim_core::ViewRef::Level(level);
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let lines: Vec<archisim_core::Draft> = h
        .model()
        .drafts_in(view)
        .filter(|d| d.layer == layer)
        .cloned()
        .collect();
    // Four lines: two kerbs and two façade lines.
    assert_eq!(lines.len(), 4);
    let f = h.model().road(id).unwrap().edges().left_facade[0].y;
    let facade = lines
        .iter()
        .find(|d| matches!(d.shape, archisim_core::Shape::Line { a, .. } if (a.y - f).abs() < 1e-9))
        .unwrap()
        .id;
    h.app
        .ed
        .transact("Retranqueo", |m| {
            m.remove_draft(facade)?;
            let pts = [
                p(0.0, f),
                p(30.0, f),
                p(40.0, f + 2.0),
                p(60.0, f + 2.0),
                p(70.0, f),
                p(100.0, f),
            ];
            for w in pts.windows(2) {
                m.add_draft(archisim_core::NewDraft::new(
                    view,
                    layer,
                    archisim_core::Shape::Line { a: w[0], b: w[1] },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    let r = h.model().road(id).unwrap().clone();
    assert!(!r.changes.is_empty());
    let w0 = r.section.strips[0].width;
    assert!((r.strips_at(50.0)[0].width - (w0 + 2.0)).abs() < 0.011);
    assert_eq!(h.app.ed.undo_label(), Some("Editar bordillos y fachadas"));
}

/// The Maqueta has the same bars as Técnica (V5, `docs/INTERFAZ.md`
/// §12.7): «Entregar» above and «Vista · Anotar · Ayudas» below; its rail
/// holds the rooms, and a room's catalog is in the column beside it.
#[test]
fn maquette_has_the_same_bars_and_rooms_in_the_rail() {
    use super::missions_ui::marked;
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.key(Key::F4);
    h.frame();
    h.frame();
    assert!(h.app.maquette);
    let ctx = h.ctx.clone();
    // The rooms of the rail, top to bottom.
    let rooms: Vec<Rect> = super::maquette_ui::ROOMS
        .iter()
        .map(|r| marked(&ctx, &format!("room:{}", r.name)).unwrap_or_else(|| panic!("{}", r.name)))
        .collect();
    assert!(rooms.windows(2).all(|w| w[0].top() < w[1].top()));
    // The kitchen: its catalog in the column, with its kinds.
    let kitchen = marked(&ctx, "room:Cocina").unwrap();
    h.click_screen(kitchen.center());
    assert_eq!(
        h.app.catalog_group,
        super::maquette_ui::CatalogGroup::Furnish
    );
    assert_eq!(h.app.catalog_theme, "Cocina");
    // Outside: its themes as chips; the first one shown.
    let outside = marked(&ctx, "room:Exterior").unwrap();
    h.click_screen(outside.center());
    assert_eq!(
        h.app.catalog_group,
        super::maquette_ui::CatalogGroup::Outside
    );
    assert_eq!(h.app.catalog_theme, "Jardín y terraza");
    // The cards are beside the rail, left of the 3D view.
    let card = marked(&ctx, "card:Pincel");
    if let Some(c) = card {
        assert!(c.right() < h.app.v3d.canvas.left());
    }
    for r in &rooms {
        assert!(r.right() < h.app.v3d.canvas.left());
    }
    // The same bars as Técnica: «Entregar» above, «Anotar» below.
    let deliver = marked(&ctx, "bar:Entregar").expect("Entregar in the Maqueta");
    let notes = marked(&ctx, "bar:Anotar").expect("Anotar in the Maqueta");
    assert!(deliver.bottom() < h.app.v3d.canvas.top());
    assert!(notes.top() > h.app.v3d.canvas.bottom());
}

/// Presentación: the Cámara tile keeps the 3D view's point of view in the
/// project, the navigator brings it back, and Recorrido walks at eye
/// height (W A S D level, Esc back to where the view was).
#[test]
fn saved_cameras_and_the_walk() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    h.app.open_view(super::tabs::TabKind::ThreeD);
    h.frame();
    h.app.v3d.camera.target = glam::Vec3::new(3.0, 2.0, 0.0);
    h.app.v3d.camera.yaw = 0.7;
    h.app.v3d.camera.pitch = 0.4;
    h.app.v3d.camera.distance = 18.0;
    let before = h.app.v3d.camera;
    h.app.save_camera();
    let saved: Vec<_> = h.model().cameras().cloned().collect();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "Cámara 1");
    // Somewhere else, and back to it.
    h.app.v3d.camera.target = glam::Vec3::new(-10.0, 5.0, 1.0);
    h.app.go_to_camera(saved[0].id);
    assert!((h.app.v3d.camera.target - before.target).length() < 1e-5);
    assert!((h.app.v3d.camera.distance - before.distance).abs() < 1e-5);
    // It is kept in the file.
    let text = archisim_file::to_string(h.model());
    let back = archisim_file::from_str(&text).unwrap();
    assert_eq!(back.cameras().count(), 1);
    // The walk: the eyes at 1.60 m, looking level.
    h.app.toggle_walk();
    assert_eq!(h.app.v3d.walk_eye, Some(super::camera_ui::EYE_HEIGHT));
    assert!((h.app.v3d.camera.eye().z - super::camera_ui::EYE_HEIGHT).abs() < 1e-4);
    assert!(h.app.v3d.camera.pitch.abs() < 1e-6);
    let start = h.app.v3d.camera.eye();
    // W held for a few frames: forwards, at the same height.
    for _ in 0..5 {
        h.events.push(Event::Key {
            key: Key::W,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        h.time += 0.1;
        h.frame();
    }
    h.events.push(Event::Key {
        key: Key::W,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.frame();
    let now = h.app.v3d.camera.eye();
    assert!((now - start).length() > 0.05, "walked: {start} → {now}");
    assert!((now.z - start.z).abs() < 1e-4);
    // Esc: back to the view before the walk.
    h.key(Key::Escape);
    assert!(h.app.v3d.walk_eye.is_none());
    assert!((h.app.v3d.camera.target - before.target).length() < 1e-4);
    assert!(h.app.ed.selection.is_empty());
}

/// Buildings of the world put by hand, as in CityRT (tanda 16): with a
/// click by a street the building stands with its front on the street's
/// edge, looking at it; away from streets, where Space turned it; with two
/// clicks, its front from one end to the other.
#[test]
fn buildings_of_the_world_put_with_a_click() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-80.0, -80.0), p(80.0, 80.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    h.click_at(p(-70.0, 0.0));
    h.click_at(p(70.0, 0.0));
    h.key(Key::Enter);
    h.key(Key::Escape);
    h.app.set_tool(Tool::World);
    h.frame();
    // A town hall, by the street, north of it.
    let pick = archisim_core::WorldPick {
        place: 0,
        typology: archisim_core::WorldTypology::Facility,
        programme: 0,
    };
    h.app.world_settings.take(pick);
    h.app.world_settings.placed = true;
    h.frame();
    h.click_at(p(10.0, 14.0));
    let mass = h.model().masses().last().unwrap().clone();
    let w = mass.dress.unwrap().world.unwrap();
    assert_eq!(w.typology, archisim_core::WorldTypology::Facility);
    assert_eq!(w.front, Some(0));
    let archisim_core::MassShape::Prism(poly) = &mass.shape else {
        panic!()
    };
    // Its front on the street's edge (north of the axis), the rest behind.
    let edge = h.model().roads().next().unwrap().extent_at(10.0).0;
    assert!(
        (poly[0].y - edge).abs() < 1e-6 && (poly[1].y - edge).abs() < 1e-6,
        "{poly:?}"
    );
    assert!(poly.iter().all(|q| q.y >= edge - 1e-6));
    assert!(h.app.ed.selection.contains(&Element::Mass(mass.id)));
    // The front on its street.
    assert!(h.model().street_sides(mass.id)[0]);
    // Away from the street, turned a quarter with Space.
    h.app.world_settings.take(archisim_core::WorldPick {
        place: 0,
        typology: archisim_core::WorldTypology::House,
        programme: 0,
    });
    h.frame();
    h.key(Key::Space);
    h.click_at(p(-40.0, -60.0));
    let house = h.model().masses().last().unwrap().clone();
    let archisim_core::MassShape::Prism(q) = &house.shape else {
        panic!()
    };
    // Turned a quarter: its front looks to +x.
    assert!((q[0].x - q[1].x).abs() < 1e-6, "{q:?}");
    // With two clicks, the front from one end to the other.
    h.app.world_settings.two_clicks = true;
    h.frame();
    h.click_at(p(20.0, -50.0));
    h.click_at(p(40.0, -50.0));
    let last = h.model().masses().last().unwrap().clone();
    let archisim_core::MassShape::Prism(r) = &last.shape else {
        panic!()
    };
    assert!((r[0].distance(r[1]) - 20.0).abs() < 1e-6, "{r:?}");
    assert_eq!(h.model().masses().count(), 3);
}

/// Streets laid stretch by stretch: each click lays one that goes on
/// from the last; a stretch started on another street's side joins it.
#[test]
fn streets_laid_stretch_by_stretch() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-20.0, -40.0), p(80.0, 60.0), 0.0);
    h.type_text("w");
    assert_eq!(h.app.tool, Tool::Road);
    assert!(h.app.road_settings.draw.by_stretches());
    h.app.road_settings.draw = super::urban_ui::RoadDraw::Straight;
    h.click_at(p(0.0, 0.0));
    h.move_to(p(40.0, 0.0));
    h.click_at(p(40.0, 0.0));
    // The first stretch is there already.
    assert_eq!(h.model().roads().count(), 1);
    h.move_to(p(40.0, 30.0));
    h.click_at(p(40.0, 30.0));
    let r = h.model().roads().next().unwrap().clone();
    assert_eq!(r.axis.len(), 3, "{:?}", r.axis);
    assert!((r.length() - 70.0).abs() < 1e-6);
    h.key(Key::Enter);
    assert!(h.app.road_points.is_empty());
    // A new street from the side of the first: its start on its axis.
    h.click_at(p(20.0, 1.0));
    h.move_to(p(20.0, -30.0));
    h.click_at(p(20.0, -30.0));
    h.key(Key::Enter);
    assert_eq!(h.model().roads().count(), 2);
    let b = h.model().roads().find(|x| x.id != r.id).unwrap();
    assert!(b.axis[0].y.abs() < 1e-6, "{:?}", b.axis);
    // A curved stretch: a pull and an end.
    h.app.road_settings.draw = super::urban_ui::RoadDraw::Curve;
    h.click_at(p(0.0, 40.0));
    h.click_at(p(30.0, 40.0));
    h.move_to(p(30.0, 55.0));
    h.click_at(p(30.0, 55.0));
    let c = h
        .model()
        .roads()
        .find(|x| x.axis.len() > 4)
        .expect("a curved street");
    assert!(c.length() > 33.0);
    h.key(Key::Enter);
    // Smooth: the second stretch leaves the first along its direction.
    h.app.road_settings.draw = super::urban_ui::RoadDraw::Smooth;
    h.click_at(p(-10.0, 50.0));
    h.click_at(p(10.0, 50.0));
    h.click_at(p(25.0, 60.0));
    h.key(Key::Enter);
    let d = h
        .model()
        .roads()
        .find(|x| {
            x.axis
                .first()
                .is_some_and(|q| q.distance(p(-10.0, 50.0)) < 1e-6)
        })
        .expect("the smooth street");
    let n = d.axis.len();
    assert!(n > 4, "{:?}", d.axis);
    // No kink where the stretches meet: the turn there is small.
    let turn = |i: usize| {
        let u = (d.axis[i] - d.axis[i - 1]).normalized().unwrap();
        let v = (d.axis[i + 1] - d.axis[i]).normalized().unwrap();
        u.dot(v)
    };
    assert!(turn(1) > 0.95, "{}", turn(1));
}

/// Pipes that join what they touch (instalaciones, segunda vuelta): a
/// drain from the WC ends on the downpipe by itself and falls towards it;
/// the branches of the other appliances are drawn by themselves; a cold
/// water pipe goes up a floor with PageUp, by a riser.
#[test]
fn pipes_join_appliances_risers_and_floors() {
    use archisim_core::{DeviceKind, NewDevice, ServiceSystem};
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-2.0, -2.0), p(8.0, 6.0), 0.0);
    let level = h.app.ed.level;
    let wc = h
        .model()
        .object_types()
        .find(|t| t.name == "Inodoro suspendido")
        .expect("the library's WC")
        .id;
    let basin = h
        .model()
        .object_types()
        .find(|t| t.name.starts_with("Lavabo"))
        .expect("a washbasin")
        .id;
    let (w, d, hh, _) = DeviceKind::Downpipe.defaults();
    h.app
        .ed
        .transact("Baño", |m| {
            for (t, x) in [(wc, 2.0), (basin, 4.0)] {
                m.add_object(archisim_core::NewObject {
                    level,
                    object_type: t,
                    position: p(x, 2.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                })?;
            }
            m.add_device(NewDevice {
                level,
                kind: DeviceKind::Downpipe,
                name: "Bajante".into(),
                position: p(0.0, 0.0),
                rotation: 0.0,
                elevation: 0.0,
                width: w,
                depth: d,
                height: hh,
            })
        })
        .unwrap();
    h.frame();
    h.app.service_settings.pipe_system = ServiceSystem::Drainage;
    h.app.service_settings.pipe_size = 0.11;
    h.app.set_tool(Tool::Pipe);
    let wc_point = h
        .model()
        .appliances_on(level)
        .into_iter()
        .find(|a| a.kind == archisim_core::Appliance::Wc)
        .unwrap()
        .point;
    // Near the WC and near the downpipe: the second click ends the pipe.
    h.click_at(wc_point + archisim_core::Vec2::new(0.02, 0.0));
    h.click_at(p(0.03, 0.02));
    h.frame();
    let run = h.model().runs().next().expect("the drain").clone();
    assert!(h.app.run_points.is_empty());
    assert!(run.path[0].approx_eq(wc_point), "{run:?}");
    assert!(run.path.last().unwrap().approx_eq(p(0.0, 0.0)));
    assert!((run.slope - 0.02).abs() < 1e-9);
    // The washbasin's branch, by itself.
    h.app.route_appliances();
    let drains = h
        .model()
        .runs()
        .filter(|r| r.system == ServiceSystem::Drainage)
        .count();
    assert_eq!(drains, 2);
    // A cold water pipe up a floor.
    h.app.set_tool(Tool::Arrow);
    let upper = h
        .app
        .ed
        .transact("Planta", |m| Ok(m.add_level("Planta 1", 3.0)))
        .unwrap();
    h.frame();
    h.app.service_settings.pipe_system = ServiceSystem::ColdWater;
    h.app.service_settings.pipe_size = 0.025;
    h.app.set_tool(Tool::Pipe);
    h.click_at(p(6.0, 0.0));
    h.click_at(p(6.0, 3.0));
    h.key(Key::PageUp);
    assert_eq!(h.app.ed.level, upper);
    assert_eq!(h.app.run_points.len(), 1);
    assert!(h
        .model()
        .devices()
        .any(|d| d.kind == DeviceKind::Riser && d.position.approx_eq(p(6.0, 3.0))));
    assert_eq!(
        h.model()
            .runs()
            .filter(|r| r.system == ServiceSystem::ColdWater)
            .count(),
        1
    );
}

/// The electrical calculation window: with a board and some mechanisms
/// it works out the installation, and its data change in one step.
#[test]
fn electrical_window_works_out_the_board() {
    use archisim_core::{DeviceKind, NewDevice};
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    h.app
        .ed
        .transact("Mecanismos", |m| {
            for (kind, x) in [
                (DeviceKind::Panel, 0.0),
                (DeviceKind::Light, 3.0),
                (DeviceKind::Socket, 5.0),
            ] {
                let (w, d, hh, z) = kind.defaults();
                m.add_device(NewDevice {
                    level,
                    kind,
                    name: kind.name().into(),
                    position: p(x, 1.0),
                    rotation: 0.0,
                    elevation: z,
                    width: w,
                    depth: d,
                    height: hh,
                })?;
            }
            Ok(())
        })
        .unwrap();
    h.app.electrical.open = true;
    h.frame();
    let mut site = *h.app.ed.model().electrical_site();
    site.feeder_length = 30.0;
    h.app
        .ed
        .transact("Datos de la instalación eléctrica", |m| {
            m.set_electrical_site(site)
        })
        .unwrap();
    h.frame();
    let model = h.app.ed.shown();
    let text = archisim_mep::electrical::report(&model);
    assert!(text.contains("30,0 m"), "{text}");
    assert_eq!(archisim_plan::single_line::pages(&model).len(), 1);
    let cte = archisim_cte::check(&model);
    assert!(cte.items.iter().any(|i| i.rule == "ITC-BT-15"));
    assert!(cte
        .items
        .iter()
        .any(|i| i.rule == "ITC-BT-22, poder de corte"));
    // Three phase, chosen in the window.
    site.supply = archisim_core::Supply::Three;
    site.supply_fault = 15.0;
    h.app
        .ed
        .transact("Datos de la instalación eléctrica", |m| {
            m.set_electrical_site(site)
        })
        .unwrap();
    h.frame();
    let text = archisim_mep::electrical::report(&h.app.ed.shown());
    assert!(text.contains("trifásica 3×400/230 V"), "{text}");
    assert!(text.contains("4P"), "{text}");
}

/// A dialog stays where it opened: clicking inside it, on the other half
/// of the window from where it was called, does not move it.
#[test]
fn a_dialog_does_not_jump_when_clicked() {
    let mut h = Harness::new(Editor::new_project());
    // Opened from the left of the window.
    h.click_screen(Pos2::new(300.0, 200.0));
    h.app.calc.open = true;
    h.frame();
    h.frame();
    let id = egui::Id::unique(Some("Cálculo de la estructura"));
    let before = h.ctx.memory(|m| m.area_rect(id)).unwrap_or_else(|| {
        let layers: Vec<String> = h.ctx.memory(|m| {
            m.areas()
                .visible_layer_ids()
                .iter()
                .map(|l| format!("{:?}", l.id))
                .collect()
        });
        panic!("no dialog: {layers:?} open {}", h.app.calc.open)
    });
    // Clicks inside it, on its right part (the right half of the window).
    for x in [
        before.right() - 30.0,
        before.center().x,
        before.left() + 40.0,
    ] {
        let at = Pos2::new(x, before.top() + 12.0);
        h.click_screen(at);
        h.frame();
        let now = h.ctx.memory(|m| m.area_rect(id)).expect("the dialog");
        assert!(
            (now.min - before.min).length() < 1.0,
            "the dialog moved from {before:?} to {now:?}"
        );
    }
}

/// «Arreglar lo que no cumple» in the structural calculation: a beam far
/// too long for its section and its columns get what they need, worked
/// out in another thread and made in one step that Deshacer undoes.
#[test]
fn the_calculation_fixes_what_fails() {
    use archisim_core::{NewBeam, NewColumn, WallTop};
    let mut h = Harness::new(Editor::new_project());
    let l0 = h.app.ed.level;
    h.app
        .ed
        .transact("pórtico", |m| {
            let l1 = m.add_level("Planta 1", 3.0);
            let column = m
                .member_types()
                .find(|t| t.usage == archisim_core::MemberUsage::Column)
                .unwrap()
                .id;
            let beam = m
                .member_types()
                .find(|t| t.usage == archisim_core::MemberUsage::Beam)
                .unwrap()
                .id;
            for x in [0.0, 9.0] {
                m.add_column(NewColumn {
                    member_type: column,
                    level: l0,
                    position: Point2::new(x, 0.0),
                    rotation: 0.0,
                    base_offset: 0.0,
                    top: WallTop::Unconnected,
                    height: 3.0,
                })?;
            }
            m.add_beam(NewBeam {
                member_type: beam,
                level: l1,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(9.0, 0.0),
                top_offset: 0.0,
            })?;
            let floor = m
                .slab_types()
                .find(|t| t.name.contains("orjado"))
                .unwrap()
                .id;
            m.add_slab(archisim_core::NewSlab {
                slab_type: floor,
                level: l1,
                outline: vec![
                    Point2::new(0.0, -2.0),
                    Point2::new(9.0, -2.0),
                    Point2::new(9.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
                top_offset: 0.0,
            })?;
            Ok(())
        })
        .unwrap();
    let fails = |m: &Model| {
        let a = archisim_struct::analysis::analyse(m);
        archisim_struct::all_checks(m, &a)
            .iter()
            .filter(|c| c.status == archisim_struct::lightframe::Status::Fail)
            .count()
    };
    assert!(fails(h.app.ed.model()) > 0);
    h.app.calc.open = true;
    let ctx = h.ctx.clone();
    h.app.start_calc_fix(&ctx);
    let start = std::time::Instant::now();
    while !h.app.calc_fix_ready() {
        assert!(start.elapsed().as_secs() < 300, "the fix never came");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    h.frame();
    h.app.apply_calc_fix();
    assert_eq!(h.app.ed.undo_label(), Some("Arreglar la estructura"));
    assert_eq!(fails(h.app.ed.model()), 0);
}

/// The ribbon (Revit's «Modificar»): the same panels in the same order
/// whatever is in hand, and after them those of the tool, the sketch or the
/// selection; the options bar's Cadena; Crear similar; folded, it still
/// works.
#[test]
fn ribbon_panels_follow_what_is_in_hand() {
    let mut h = Harness::new(Editor::new_project());
    let titles = |h: &Harness| -> Vec<String> {
        h.app.ribbon_panels().into_iter().map(|p| p.title).collect()
    };
    let fixed = [
        "Seleccionar",
        "Portapapeles",
        "Geometría",
        "Modificar",
        "Vista",
        "Medir",
        "Crear",
    ];
    assert_eq!(titles(&h), fixed);
    h.frame();
    // A wall in hand: the panel Dibujar after them, with Cadena in the
    // options bar.
    h.type_text("m");
    assert_eq!(titles(&h)[..7], fixed);
    assert_eq!(titles(&h)[7], "Dibujar");
    h.frame();
    h.app.wall_chain = false;
    h.app.choose_method("Rectángulo");
    h.app.choose_method("Recta");
    assert_eq!(h.app.wall_tool.mode, crate::wall_tool::WallMode::Single);
    h.app.wall_chain = true;
    h.app.choose_method("Recta");
    h.key(Key::Escape);
    draw_outline(&mut h);
    h.key(Key::Escape);
    // A window in hand: Colocación.
    h.type_text("v");
    assert_eq!(titles(&h).last().map(String::as_str), Some("Colocación"));
    h.frame();
    h.key(Key::Escape);
    // A wall selected: its own panel, with Editar perfil and its faces;
    // Crear similar takes the wall tool with its type.
    let w = h.model().walls().next().unwrap();
    let (wid, wtype) = (w.id, w.wall_type);
    h.app.ed.selection = [Element::Wall(wid)].into_iter().collect();
    h.frame();
    let panels = h.app.ribbon_panels();
    // (Its layers of boards, if it has any, come after, in «Despiece a
    // mano».)
    let last = panels
        .iter()
        .rev()
        .find(|p| p.title != "Despiece a mano")
        .unwrap();
    assert_eq!(last.title, "Muro");
    assert!(last.contextual);
    let names: Vec<&str> = last.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Editar perfil",
            "Dividir cara exterior",
            "Dividir cara interior"
        ]
    );
    let modify = panels.iter().find(|p| p.title == "Modificar").unwrap();
    assert!(
        modify
            .items
            .iter()
            .find(|i| i.name == "Mover")
            .unwrap()
            .enabled
    );
    assert!(h.app.click_ribbon("Crear similar"));
    assert_eq!(h.app.tool, Tool::Wall);
    assert_eq!(h.app.wall_settings.wall_type, wtype);
    h.frame();
    h.key(Key::Escape);
    // Modificar again: Mover starts the order and shows it on.
    h.app.ed.selection = [Element::Wall(wid)].into_iter().collect();
    assert!(h.app.click_ribbon("Mover"));
    assert_eq!(h.app.cad.as_ref().map(|c| c.name()), Some("DESPLAZA"));
    let modify = h
        .app
        .ribbon_panels()
        .into_iter()
        .find(|p| p.title == "Modificar")
        .unwrap();
    assert!(modify.items.iter().find(|i| i.name == "Mover").unwrap().on);
    h.frame();
    h.key(Key::Escape);
    // The arrow is on the rail, not in the ribbon again; the drawings have
    // their colours, Aceptar green and Cancelar red in a sketch.
    assert!(!h.app.click_ribbon("Modificar"));
    assert!(h
        .app
        .ribbon_panels()
        .iter()
        .flat_map(|p| &p.items)
        .all(|i| i.tint.is_some()));
    h.frame();
    // Folded, the ribbon still draws and works.
    h.app.prefs.ribbon_compact = true;
    h.frame();
    h.app.prefs.ribbon_compact = false;
    h.frame();
}

/// A slab's contour in sketch mode: Modo (Aceptar, Cancelar) and Dibujar
/// in the ribbon, the sketch's orders in Modificar, and Cancelar leaves it
/// as it was.
#[test]
fn sketch_in_the_ribbon() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.type_text("f");
    h.app.choose_method("Varita");
    h.click_at(p(6.0, 4.0));
    h.key(Key::Escape);
    let slab = h.model().slabs().next().expect("a slab").id;
    h.app.ed.selection = [Element::Slab(slab)].into_iter().collect();
    h.frame();
    assert!(h.app.click_ribbon("Editar contorno"));
    assert!(h.app.sketch.is_some());
    h.frame();
    let panels = h.app.ribbon_panels();
    let titles: Vec<&str> = panels.iter().map(|p| p.title.as_str()).collect();
    assert_eq!(&titles[titles.len() - 2..], ["Modo", "Dibujar"]);
    let modify = panels.iter().find(|p| p.title == "Modificar").unwrap();
    assert!(modify.items.iter().any(|i| i.name == "Esquina"));
    assert!(h.app.sketch_texts().is_some());
    let mode = panels.iter().find(|p| p.title == "Modo").unwrap();
    assert_ne!(mode.items[0].tint, mode.items[1].tint);
    // Elegir línea, as Revit: a wall's whole face becomes a sketch line,
    // and the next face picked meets it at the corner.
    let ids = |h: &Harness| -> std::collections::BTreeSet<_> {
        h.model().drafts().map(|d| d.id).collect()
    };
    let before = ids(&h);
    assert!(h.app.click_ribbon("Elegir línea"));
    assert!(h.app.sketch_picking());
    let model = h.model().clone();
    let walls: Vec<_> = model.walls().collect();
    let south = *walls
        .iter()
        .filter(|w| (w.start.y - w.end.y).abs() < 1e-6)
        .min_by(|a, b| a.start.y.total_cmp(&b.start.y))
        .expect("a south wall");
    let east = *walls
        .iter()
        .filter(|w| (w.start.x - w.end.x).abs() < 1e-6)
        .max_by(|a, b| a.start.x.total_cmp(&b.start.x))
        .expect("an east wall");
    let face = |w: &archisim_core::Wall| {
        let t = model.wall_type(w.wall_type).unwrap().thickness();
        let (_, int) = w.face_offsets(t);
        w.point_at(0.5, int)
    };
    h.click_at(face(south));
    h.click_at(face(east));
    let new: Vec<_> = h
        .model()
        .drafts()
        .filter(|d| !before.contains(&d.id))
        .map(|d| d.shape.clone())
        .collect();
    assert_eq!(new.len(), 2, "two faces, two sketch lines: {new:?}");
    let ends = |s: &archisim_core::Shape| match s {
        archisim_core::Shape::Line { a, b } => [*a, *b],
        other => panic!("a line, not {other:?}"),
    };
    let (e0, e1) = (ends(&new[0]), ends(&new[1]));
    assert!(
        e0.iter().any(|p| e1.iter().any(|q| p.approx_eq(*q))),
        "the two faces meet at their corner: {e0:?} {e1:?}"
    );
    h.key(Key::Escape);
    assert!(!h.app.sketch_picking());
    assert!(h.app.click_ribbon("Cancelar"));
    assert!(h.app.sketch.is_none());
    h.frame();
}

/// The water supply window: it works out the networks and gives every pipe
/// the diameter of the calculation in one step.
#[test]
fn the_water_window_sizes_the_pipes() {
    use archisim_core::{DeviceKind, NewDevice, NewObject, NewRun, ServiceSystem};
    let mut h = Harness::new(Editor::new_project());
    let l = h.app.ed.level;
    let main = h
        .app
        .ed
        .transact("baño", |m| {
            for (name, x) in [
                ("Inodoro", 1.0),
                ("Lavabo 60", 2.5),
                ("Plato de ducha 90×90", 4.0),
            ] {
                let t = archisim_library::add_object_entry(m, name)?;
                m.add_object(NewObject {
                    level: l,
                    object_type: t,
                    position: Point2::new(x, 0.6),
                    rotation: 0.0,
                    base_offset: 0.0,
                })?;
            }
            m.add_device(NewDevice {
                level: l,
                kind: DeviceKind::WaterMeter,
                name: "Contador".into(),
                position: Point2::new(-2.0, 0.0),
                rotation: 0.0,
                elevation: 0.3,
                width: 0.3,
                depth: 0.2,
                height: 0.4,
            })?;
            let points: Vec<Point2> = m.appliances_on(l).iter().map(|a| a.point).collect();
            let run = |m: &mut Model, path: Vec<Point2>| {
                m.add_run(NewRun {
                    level: l,
                    system: ServiceSystem::ColdWater,
                    path,
                    elevation: 0.3,
                    width: 0.016,
                    height: 0.016,
                    slope: 0.0,
                })
            };
            let main = run(m, vec![Point2::new(-2.0, 0.0), Point2::new(5.0, 0.0)])?;
            for p in points {
                run(m, vec![Point2::new(p.x, 0.0), p])?;
            }
            Ok(main)
        })
        .unwrap();
    h.app.water.open = true;
    h.frame();
    assert!(h.app.apply_water_sizes() > 0);
    assert_eq!(
        h.app.ed.undo_label(),
        Some("Diámetros del cálculo de fontanería")
    );
    let width = h.model().runs().find(|r| r.id == main).unwrap().width;
    assert!(width >= 0.020, "{width}");
    // Nothing more to change.
    assert_eq!(h.app.apply_water_sizes(), 0);
    // The diagrams: the vertical one and the ground floor's.
    let pages = archisim_plan::water_schematic::pages(&h.app.ed.shown());
    assert_eq!(pages.len(), 2);
}

#[test]
fn the_drain_window_sizes_the_drains() {
    use archisim_core::{NewObject, NewRun, ServiceSystem};
    let mut h = Harness::new(Editor::new_project());
    let l = h.app.ed.level;
    let (main, branches) = h
        .app
        .ed
        .transact("baño", |m| {
            for (name, x) in [("Inodoro", 1.0), ("Lavabo 60", 2.5)] {
                let t = archisim_library::add_object_entry(m, name)?;
                m.add_object(NewObject {
                    level: l,
                    object_type: t,
                    position: Point2::new(x, 0.6),
                    rotation: 0.0,
                    base_offset: 0.0,
                })?;
            }
            let ps: Vec<Point2> = m.appliances_on(l).iter().map(|a| a.point).collect();
            let main = m.add_run(NewRun {
                level: l,
                system: ServiceSystem::Drainage,
                path: vec![Point2::new(4.0, 0.0), Point2::new(-2.0, 0.0)],
                elevation: -0.3,
                width: 0.05,
                height: 0.05,
                slope: 0.02,
            })?;
            let mut branches = Vec::new();
            for p in ps {
                branches.push(m.add_run(NewRun {
                    level: l,
                    system: ServiceSystem::Drainage,
                    path: vec![p, Point2::new(p.x, 0.0)],
                    elevation: -0.2,
                    width: 0.04,
                    height: 0.04,
                    slope: 0.02,
                })?);
            }
            Ok((main, branches))
        })
        .unwrap();
    // The WC drains through Ø40 and the collector is Ø50: both grow.
    let n = h.app.apply_drain_sizes();
    assert!(n >= 2, "{n}");
    let m = h.app.ed.model();
    assert!(m.runs().find(|r| r.id == main).unwrap().width >= 0.110 - 1e-9);
    assert!(branches
        .iter()
        .any(|b| m.runs().find(|r| r.id == *b).unwrap().width >= 0.110 - 1e-9));
    assert_eq!(h.app.apply_drain_sizes(), 0);
    let pages = archisim_plan::water_schematic::drainage_pages(&h.app.ed.shown());
    assert_eq!(pages.len(), 2);
    h.app.drain.open = true;
    h.frame();
}

#[test]
fn the_ventilation_window_sizes_the_inlets() {
    use archisim_core::DeviceKind;
    let mut m = archisim_core::Model::new("Piso");
    let l0 = m.add_level("Planta baja", 0.0);
    let l1 = m.add_level("Cubierta", 3.0);
    let lib = archisim_library::add_library(&mut m).unwrap();
    archisim_mep::ventilation::example_flat(
        &mut m,
        l0,
        l1,
        lib.partition,
        lib.facade,
        lib.interior_door,
    );
    let mut h = Harness::new(Editor::with_model(m, None));
    // The second bedroom's inlet is short; it grows, and once.
    let n = h.app.apply_ventilation_sizes();
    assert!(n >= 1, "{n}");
    assert!(h
        .app
        .ed
        .model()
        .devices()
        .filter(|d| d.kind == DeviceKind::AirInlet)
        .all(|d| d.width > 0.1 + 1e-9));
    assert_eq!(h.app.apply_ventilation_sizes(), 0);
    h.app.ventilation.open = true;
    h.frame();
}

#[test]
fn the_climate_window_changes_the_zone() {
    let mut m = archisim_core::Model::new("Piso");
    let l0 = m.add_level("Planta baja", 0.0);
    let l1 = m.add_level("Cubierta", 3.0);
    let lib = archisim_library::add_library(&mut m).unwrap();
    archisim_mep::ventilation::example_flat(
        &mut m,
        l0,
        l1,
        lib.partition,
        lib.facade,
        lib.interior_door,
    );
    let mut h = Harness::new(Editor::with_model(m, None));
    h.app.climate.open = true;
    h.frame();
    let mut site = h.app.ed.model().thermal_site().clone();
    site.winter = archisim_core::WinterZone::E;
    h.app
        .ed
        .transact("zona", |m| m.set_thermal_site(site))
        .unwrap();
    h.frame();
    // Zone E is stricter: the façade of zone A no longer passes.
    let t = archisim_mep::thermal::thermal(h.app.ed.model());
    let wall = t
        .elements
        .iter()
        .find(|e| e.kind == archisim_mep::thermal::Kind::Wall)
        .unwrap();
    assert!((wall.limit - 0.37).abs() < 1e-9);
    // A ψ of the project for a class of bridge raises K, in one step.
    let b = t.bridges[0].clone();
    let mut site = h.app.ed.model().thermal_site().clone();
    site.psi.insert(
        archisim_core::psi_key(b.junction, b.insulation),
        b.psi + 1.0,
    );
    h.app
        .ed
        .transact("ψ", |m| m.set_thermal_site(site))
        .unwrap();
    h.frame();
    let t2 = archisim_mep::thermal::thermal(h.app.ed.model());
    assert!((t2.psi_l - t.psi_l - b.length).abs() < 1e-6);
    assert!(t2.k > t.k);
}

/// The renewables window: the flat of the ventilation example asks for
/// its hot water; a heat pump passes HE 4, a solar fraction too low fails.
#[test]
fn the_renewables_window_checks_the_hot_water() {
    let mut m = archisim_core::Model::new("Piso");
    let l0 = m.add_level("Planta baja", 0.0);
    let l1 = m.add_level("Cubierta", 3.0);
    let lib = archisim_library::add_library(&mut m).unwrap();
    archisim_mep::ventilation::example_flat(
        &mut m,
        l0,
        l1,
        lib.partition,
        lib.facade,
        lib.interior_door,
    );
    let mut h = Harness::new(Editor::with_model(m, None));
    h.app.renewables.open = true;
    h.frame();
    // Two bedrooms, three persons: 84 l a day, below the 100 of HE 4.
    let r = archisim_mep::renewables::renewables(h.app.ed.model());
    assert_eq!(r.hot_water.dwellings[0].bedrooms, 2);
    assert!((r.hot_water.daily - 84.0).abs() < 1e-9 && !r.hot_water.applies);
    // Given as a larger use, with its heat pump it passes.
    let mut site = h.app.ed.model().renewables_site().clone();
    site.acs_demand = Some(300.0);
    h.app
        .ed
        .transact("demanda", |m| m.set_renewables_site(site.clone()))
        .unwrap();
    h.frame();
    let r = archisim_mep::renewables::renewables(h.app.ed.model());
    assert!(r.hot_water.applies && r.hot_water.passes());
    site.acs_source = archisim_core::AcsSource::Solar;
    site.fraction = 0.4;
    h.app
        .ed
        .transact("solar", |m| m.set_renewables_site(site))
        .unwrap();
    h.frame();
    let r = archisim_mep::renewables::renewables(h.app.ed.model());
    assert!(!r.hot_water.passes());
    assert_eq!(r.fails(), 1);
}

/// Three levels of representation (`docs/INTERFAZ.md` §13.5): a view
/// follows a template; what is changed in its look changes the template and
/// every view that follows it; leaving it keeps the look as its own.
#[test]
fn views_follow_a_template() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let level = h.app.ed.level;
    let t = h
        .model()
        .view_templates()
        .find(|t| t.name == "Blanco y negro")
        .map(|t| t.id)
        .expect("a template in the starter project");
    h.app.apply_template(Some(t));
    h.frame();
    h.frame();
    assert_eq!(h.model().level_style(level).template, Some(t));
    // A saved view of the same plan follows it too.
    h.app.duplicate_view(archisim_core::PlanKind::Floor);
    h.frame();
    h.frame();
    let saved = h.app.active_saved().expect("a saved view");
    assert_eq!(h.model().plan_view(saved).unwrap().style.template, Some(t));
    // Its detail changed here: the template and the level's plan with it.
    h.app.view_style.detail = archisim_core::Detail::Coarse;
    h.frame();
    h.frame();
    assert_eq!(
        h.model().view_template(t).unwrap().style.detail,
        archisim_core::Detail::Coarse
    );
    assert_eq!(
        h.model().level_style(level).detail,
        archisim_core::Detail::Coarse
    );
    // The window draws its three pages.
    for tab in [
        super::views_ui::VgTab::Categories,
        super::views_ui::VgTab::Layers,
        super::views_ui::VgTab::Look,
    ] {
        h.app.views.vg_open = true;
        h.app.views.set_tab(tab);
        h.frame();
    }
    h.app.views.vg_open = false;
    // Leaving it: the view keeps the look; the template does not follow
    // its changes any more.
    h.app.apply_template(None);
    h.frame();
    h.app.view_style.detail = archisim_core::Detail::Fine;
    h.frame();
    h.frame();
    assert_eq!(
        h.model().view_template(t).unwrap().style.detail,
        archisim_core::Detail::Coarse
    );
    assert_eq!(h.model().plan_view(saved).unwrap().style.template, None);
}

#[test]
fn views_on_sheets_follow_a_template() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let level = h.app.ed.level;
    let t = h
        .model()
        .view_templates()
        .find(|t| t.name == "Blanco y negro")
        .map(|t| t.id)
        .expect("a template in the starter project");
    // The level's plan follows the template.
    h.app.apply_template(Some(t));
    h.frame();
    h.frame();
    assert_eq!(h.model().level_style(level).template, Some(t));
    // The same plan on two sheets.
    let mut views = Vec::new();
    for _ in 0..2 {
        h.app.new_sheet();
        h.frame();
        h.frame();
        let sheet = h.model().sheets().last().unwrap().id;
        let v = h
            .app
            .ed
            .add_viewport(archisim_core::NewViewport {
                sheet,
                level,
                section: None,
                axo: None,
                scale: 100.0,
                cut_plane: 1.0,
                crop: None,
                centre: p(0.3, 0.3),
            })
            .unwrap();
        views.push(v);
    }
    // The first one is chosen; its properties take the template.
    h.app.sheet_sel = Some(super::sheet_ui::Placed::View(views[0]));
    h.frame();
    h.app.views.styling_viewport = Some(views[0]);
    let v = h.model().viewport(views[0]).unwrap().clone();
    h.app.view_style = v.style.clone();
    h.app.apply_template(Some(t));
    let mut followed = v.clone();
    followed.style = h.app.view_style.clone();
    h.app.ed.set_viewport(followed, "Plantilla").unwrap();
    h.frame();
    assert_eq!(
        h.model().viewport(views[0]).unwrap().style.template,
        Some(t)
    );
    // Its look changed from the window Representación: the template, the
    // plan and the views that follow it change with it.
    h.app.views.vg_open = true;
    h.app.views.vg_viewport = Some(views[0]);
    h.frame();
    h.app.views.vg_pending = None;
    let mut look = h.model().viewport(views[0]).unwrap().style.clone();
    look.detail = archisim_core::Detail::Coarse;
    h.app.views.set_pending(views[0], look);
    h.frame();
    h.frame();
    assert_eq!(
        h.model().view_template(t).unwrap().style.detail,
        archisim_core::Detail::Coarse
    );
    assert_eq!(
        h.model().viewport(views[0]).unwrap().style.detail,
        archisim_core::Detail::Coarse
    );
    assert_eq!(
        h.model().level_style(level).detail,
        archisim_core::Detail::Coarse
    );
    // The other sheet's view took its plan's look when placed, template
    // included, so it follows as well.
    assert_eq!(
        h.model().viewport(views[1]).unwrap().style.detail,
        archisim_core::Detail::Coarse
    );
    assert_eq!(h.model().template_followers(t), 3);
    // Closed, the window goes back to the plans.
    h.app.views.vg_open = false;
    h.frame();
    assert_eq!(h.app.views.vg_viewport, None);
}

/// A new project's plans follow «Arquitectura»: the installations are
/// neither drawn nor picked there; the template of their kind shows and
/// picks them (`docs/INTERFAZ.md` §13.5).
#[test]
fn installations_are_picked_only_in_their_template() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let run = h
        .app
        .ed
        .transact("Tubería", |m| {
            m.add_run(archisim_core::NewRun {
                level,
                system: archisim_core::ServiceSystem::ColdWater,
                path: vec![p(2.0, 2.0), p(8.0, 2.0)],
                elevation: 0.5,
                width: 0.03,
                height: 0.03,
                slope: 0.0,
            })
        })
        .unwrap();
    h.frame();
    let arq = h.model().plan_template().expect("the plans' template");
    assert_eq!(h.app.view_style.template, Some(arq));
    h.move_to(p(5.0, 2.0));
    h.frame();
    assert!(!h.app.under_cursor.contains(&Element::Run(run)));
    // Fontanería shows it and lets it be picked; Electricidad does not.
    let template = |h: &Harness, n: &str| {
        h.model()
            .view_templates()
            .find(|t| t.name == n)
            .map(|t| t.id)
            .unwrap()
    };
    let water = template(&h, "Instalaciones · Fontanería");
    h.app.apply_template(Some(water));
    h.move_to(p(5.0, 2.0));
    h.frame();
    assert!(h.app.under_cursor.contains(&Element::Run(run)));
    let power = template(&h, "Instalaciones · Electricidad");
    h.app.apply_template(Some(power));
    h.move_to(p(5.0, 2.0));
    h.frame();
    assert!(!h.app.under_cursor.contains(&Element::Run(run)));
}

/// The Techo tool (M7): a false ceiling with the magic wand inside a room,
/// another by its corners; neither picked from the floor plan.
#[test]
fn false_ceilings_with_the_wand_and_by_corners() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    h.app.pick(super::toolbox::Pick::Ceiling);
    assert_eq!(h.app.tool, Tool::Slab);
    assert!(h.app.slab_settings.ceiling);
    h.app.slab_settings.wand = true;
    h.app.slab_settings.contour = Contour::InteriorFace;
    h.click_at(p(6.0, 4.5));
    let m = h.model();
    assert_eq!(m.ceilings().count(), 1, "{:?}", h.app.message);
    assert_eq!(m.slabs().count(), 0);
    let c = m.ceilings().next().unwrap();
    let inner = (12.0 - 0.53) * (9.0 - 0.53);
    assert!((c.area() - inner).abs() < 1e-6);
    assert!((c.height - archisim_core::CEILING_HEIGHT).abs() < 1e-9);
    assert_eq!(
        m.slab_type(c.ceiling_type).unwrap().function,
        SlabFunction::Ceiling
    );
    let msg = h.app.message.as_ref().unwrap().text.clone();
    assert!(msg.contains("planta de techos"), "{msg}");
    // By its corners, lower.
    h.app.slab_settings.wand = false;
    h.app.slab_settings.ceiling_height = 2.4;
    for c in [p(1.0, 1.0), p(1.0, 3.0), p(4.0, 3.0), p(4.0, 1.0)] {
        h.click_at(c);
    }
    h.click_at(p(1.0, 1.0));
    let m = h.model();
    assert_eq!(m.ceilings().count(), 2, "{:?}", h.app.message);
    assert!(m
        .ceilings()
        .any(|c| (c.height - 2.4).abs() < 1e-9 && (c.area() - 6.0).abs() < 1e-9));
    // The slab tool again makes slabs.
    h.key(Key::Escape);
    h.type_text("f");
    assert!(!h.app.slab_settings.ceiling);
    // In a floor plan a click inside the room does not pick a ceiling.
    h.key(Key::Escape);
    let c = h.model().ceilings().next().unwrap().id;
    let found = crate::pick::pick(h.model(), h.app.ed.level, p(6.0, 4.5), 0.05);
    assert_ne!(found, Some(crate::pick::Element::Ceiling(c)));
    assert!(crate::pick::in_view(crate::pick::Element::Ceiling(c), true));
}

/// The Caja tool (M1): a box with its envelope, a second one that goes
/// against it with its joint, picked by its mark and moved with what it
/// holds.
#[test]
fn modular_boxes_are_placed_against_each_other_and_moved_whole() {
    use archisim_core::SideState;
    let mut h = Harness::new(Editor::new_project());
    h.app.pick(super::toolbox::Pick::Tool(Tool::ModularBox));
    assert_eq!(h.app.tool, Tool::ModularBox);
    h.click_at(p(4.0, 3.0));
    let m = h.model();
    assert_eq!(m.boxes().count(), 1, "{:?}", h.app.message);
    let a = m.boxes().next().unwrap().clone();
    assert_eq!(a.mark, "MOD-01");
    assert!(a.centre().approx_eq(p(4.0, 3.0)));
    let held = m.box_members(a.id);
    assert_eq!(held.walls.len(), 4, "{held:?}");
    assert_eq!(held.slabs.len(), 2);
    assert_eq!(held.ceilings.len(), 1);
    // Its chassis is in the 3D (M3), with the steel the tool added.
    assert!(!archisim_geom::boxes::box_solids(m, a.id).is_empty());
    assert!(archisim_struct::boxes::lift_check(m, a.id).is_some());
    // The second one, clicked a little off the place beside side C.
    h.click_at(p(4.3, 3.0 + 3.6 + 0.3));
    let m = h.model();
    assert_eq!(m.boxes().count(), 2, "{:?} {:?}", h.app.message, h.app.tool);
    let b = m.boxes().find(|x| x.mark == "MOD-02").unwrap().clone();
    assert!((b.origin.y - (a.origin.y + a.width + archisim_core::BOX_JOINT)).abs() < 1e-9);
    assert!((b.origin.x - a.origin.x).abs() < 1e-9);
    assert_eq!(m.modular_box(a.id).unwrap().sides[2], SideState::Wall);
    assert_eq!(b.sides[0], SideState::Open);
    assert_eq!(m.box_members(b.id).walls.len(), 3);
    let walls = m.walls().count();
    assert_eq!(walls, 7);
    // Picked by its mark, and moved 3 m south with all it holds.
    h.key(Key::Escape);
    h.click_at(p(4.0, 3.0));
    assert_eq!(
        h.app.ed.selection.iter().copied().collect::<Vec<_>>(),
        vec![crate::pick::Element::Box(a.id)]
    );
    let before: Vec<_> = h.model().box_members(b.id).walls;
    let b_walls: Vec<_> = before
        .iter()
        .map(|w| h.model().wall(*w).unwrap().clone())
        .collect();
    h.drag(p(4.0, 3.0), p(4.0, 0.0));
    let m = h.model();
    let moved = m.modular_box(a.id).unwrap();
    assert!(
        (moved.origin.y - (a.origin.y - 3.0)).abs() < 1e-6,
        "{moved:?}"
    );
    assert_eq!(m.box_members(a.id).walls.len(), 4);
    assert_eq!(m.box_members(a.id).slabs.len(), 2);
    // The other box and its walls stayed where they were.
    for w in &b_walls {
        let now = m.wall(w.id).unwrap();
        assert!(now.start.approx_eq(w.start) && now.end.approx_eq(w.end));
    }
    // Now nothing touches its side A.
    assert!(m
        .box_issues(b.id)
        .contains(&archisim_core::BoxIssue::JoinedAlone { side: 0 }));
    // Where it is: at the factory's station 2.
    let res = h.app.ed.transact("Estado", |m| {
        m.edit_box(a.id, |x| {
            x.progress.stage = archisim_core::BoxStage::Factory;
            x.progress.station = "Puesto 2".into();
        })
    });
    assert!(res.is_ok());
    assert!(!archisim_plan::box_sheets::pages(h.app.ed.model()).is_empty());
    // Its properties: the chassis and how it is lifted.
    let ctx = egui::Context::default();
    let mut o = ctx.run_ui(egui::RawInput::default(), |ui| {
        h.app.box_properties(ui, a.id)
    });
    o.textures_delta.clear();
    // The work on site under it (M10), in one step that undoes.
    let levels = h.model().levels().len();
    let made = h
        .app
        .ed
        .transact("Obra previa", |m| {
            m.build_box_base(&archisim_core::BaseOptions::default())
        })
        .unwrap();
    assert_eq!(made.piers.len(), h.model().box_supports().len());
    assert_eq!(h.model().levels().len(), levels + 1);
    h.app.ed.undo();
    assert_eq!(h.model().levels().len(), levels);
    assert_eq!(h.model().columns().count(), 0);
}

/// The catalogue (M8): a box saved as a box type, approved (and then
/// frozen), and placed twice in another project, the second copy against
/// the first.
#[test]
fn box_types_are_saved_frozen_and_placed_side_by_side() {
    let dir = std::env::temp_dir().join(format!("archisim-catalogo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("CB-PRUEBA.archisim");
    // A box with its envelope, saved as a box type.
    let mut h = Harness::new(Editor::new_project());
    h.app.pick(super::toolbox::Pick::Tool(Tool::ModularBox));
    h.click_at(p(4.0, 3.0));
    let b = h.model().boxes().next().unwrap().id;
    h.app.write_box_type(b, &path);
    let t = archisim_file::open(&path).unwrap();
    assert_eq!(t.catalogue().unwrap().code, "CB-PRUEBA");
    assert!(!t.is_frozen());
    assert_eq!(t.boxes().count(), 1);
    assert_eq!(t.walls().count(), 4);
    // Opened, approved: nothing else can change until a new revision.
    let mut ed = Editor::with_model(t, None);
    ed.transact("Aprobar", |m| m.approve_catalogue("09/11/2026").map(drop))
        .unwrap();
    let wall = ed.model().walls().next().unwrap().id;
    let err = ed
        .transact("Borrar", |m| m.remove_wall(wall).map(drop))
        .unwrap_err();
    assert!(err.contains("aprobada"), "{err}");
    ed.transact("Revisión", |m| m.new_catalogue_revision())
        .unwrap();
    ed.transact("Borrar", |m| m.remove_wall(wall).map(drop))
        .unwrap();
    ed.undo();
    ed.transact("Aprobar", |m| m.approve_catalogue("10/11/2026").map(drop))
        .unwrap();
    archisim_file::save(ed.model(), &path).unwrap();
    // Placed twice in a house: the second against the first.
    let mut h = Harness::new(Editor::new_project());
    h.app.load_module_from(&path);
    assert_eq!(h.app.tool, Tool::Module);
    h.click_at(p(1.0, 1.0));
    h.click_at(p(1.3, 1.0 + 3.6 + 0.3));
    let flat = h.model().flattened().unwrap();
    assert_eq!(flat.boxes().count(), 2, "{:?}", h.app.message);
    let boxes: Vec<_> = flat.boxes().cloned().collect();
    assert!((boxes[1].origin.y - boxes[0].origin.y - (3.6 + 0.02)).abs() < 1e-6);
    assert!((boxes[1].origin.x - boxes[0].origin.x).abs() < 1e-6);
    assert!(boxes.iter().all(|b| b.kind.starts_with("CB-PRUEBA rev. 2")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_template_sets_the_scale() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let level = h.app.ed.level;
    // «Albañilería» of the starter project is drawn at 1:50.
    let t = h
        .model()
        .view_templates()
        .find(|t| t.name == "Albañilería")
        .map(|t| t.id)
        .expect("a template in the starter project");
    assert_eq!(h.model().view_template(t).unwrap().scale, Some(50.0));
    h.app.set_scale(100.0);
    h.frame();
    assert_eq!(h.app.plan_scale, 100.0);
    h.app.apply_template(Some(t));
    h.frame();
    h.frame();
    assert_eq!(h.model().level_style(level).template, Some(t));
    assert_eq!(
        h.app.plan_scale, 50.0,
        "the plan takes the template's scale"
    );
    // The tab cannot change it while the template sets it.
    h.app.set_scale(200.0);
    h.frame();
    assert_eq!(h.app.plan_scale, 50.0);
    // The template's scale changed: the plan follows it.
    let mut tt = h.model().view_template(t).unwrap().clone();
    tt.scale = Some(100.0);
    h.app
        .ed
        .transact("Escala", |m| m.set_view_template(tt))
        .unwrap();
    h.frame();
    h.frame();
    assert_eq!(h.app.plan_scale, 100.0);
    // Off: the view's scale is its own again.
    let mut tt = h.model().view_template(t).unwrap().clone();
    tt.scale = None;
    h.app
        .ed
        .transact("Escala", |m| m.set_view_template(tt))
        .unwrap();
    h.frame();
    h.app.set_scale(200.0);
    h.frame();
    h.frame();
    assert_eq!(h.app.plan_scale, 200.0);
    // The cut plane, likewise, when the template sets it.
    let mut tt = h.model().view_template(t).unwrap().clone();
    tt.cut_plane = Some(1.3);
    h.app
        .ed
        .transact("Corte", |m| m.set_view_template(tt))
        .unwrap();
    h.frame();
    h.frame();
    assert!((h.app.cut_plane - 1.3).abs() < 1e-9);
}

#[test]
fn templates_go_to_the_library() {
    use super::views_ui::with_template;
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let t = h
        .model()
        .view_templates()
        .find(|t| t.name == "Albañilería")
        .map(|t| t.id)
        .unwrap();
    let saved = h.model().saved_template(t).unwrap();
    // The library keeps one per name, the newest.
    let mut newer = saved.clone();
    newer.template.scale = Some(20.0);
    let all = with_template(with_template(Vec::new(), saved), newer);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].template.scale, Some(20.0));
    // Through its file and into another project.
    let text = archisim_file::templates_to_string(&all);
    let back = archisim_file::templates_from_str(&text).unwrap();
    let mut other = Harness::new(Editor::new_project());
    other.frame();
    let before = other.model().view_templates().count();
    let id = other
        .app
        .ed
        .transact("Cargar", |m| m.load_saved_template(&back[0]))
        .unwrap();
    assert_eq!(
        other.model().view_templates().count(),
        before,
        "replaces the one of its name"
    );
    assert_eq!(other.model().view_template(id).unwrap().scale, Some(20.0));
}

/// Archivo → Nuevo desde plantilla: a project taken as a template gives a
/// new, unsaved project with its types and none of its drawing.
#[test]
fn a_new_project_from_a_template() {
    let mut h = Harness::new(Editor::new_project());
    draw_outline(&mut h);
    h.key(Key::Escape);
    assert!(h.model().walls().count() > 0);
    let dir = std::env::temp_dir().join(format!("archisim-desde-plantilla-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("casa.archisim");
    archisim_file::save(h.model(), &path).unwrap();
    let types = h.model().wall_types().count();
    h.app.new_from_template(&path);
    assert_eq!(h.model().walls().count(), 0);
    assert_eq!(h.model().wall_types().count(), types);
    assert!(
        h.app.ed.path.is_none(),
        "a new project, not the template's file"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A house drawn without boxes: the box tool puts one over each floor of a
/// box's size, in one step that undoes.
#[test]
fn boxes_over_the_floors_of_a_house_drawn_without_them() {
    let mut m = archisim_core::Model::new("Importada");
    let lv = m.add_level("PB", 0.0);
    let mat = m.add_material("Madera", "wood", [180; 3], archisim_core::CutPattern::Solid);
    let layer = |t| archisim_core::Layer {
        material: mat,
        thickness: t,
        function: archisim_core::LayerFunction::Structure,
    };
    let st = m
        .add_slab_type(
            "Suelo",
            archisim_core::SlabFunction::Floor,
            vec![layer(0.02)],
        )
        .unwrap();
    let wt = m
        .add_wall_type(
            "Fachada",
            archisim_core::WallFunction::Exterior,
            vec![layer(0.2)],
        )
        .unwrap();
    let p = |x: f64, y: f64| archisim_core::Point2::new(x, y);
    for i in 0..2 {
        let x = i as f64 * 3.6;
        m.add_slab(archisim_core::NewSlab {
            slab_type: st,
            level: lv,
            outline: vec![p(x, 0.0), p(x + 3.6, 0.0), p(x + 3.6, 6.1), p(x, 6.1)],
            top_offset: 0.0,
        })
        .unwrap();
    }
    for (a, b) in [
        ((-0.1, -0.1), (7.3, -0.1)),
        ((7.3, -0.1), (7.3, 6.2)),
        ((7.3, 6.2), (-0.1, 6.2)),
        ((-0.1, 6.2), (-0.1, -0.1)),
    ] {
        m.add_wall(archisim_core::NewWall {
            wall_type: wt,
            level: lv,
            start: p(a.0, a.1),
            end: p(b.0, b.1),
            bulge: 0.0,
            reference: archisim_core::ReferenceLine::Center,
            height: 3.0,
            base_offset: 0.0,
            top: archisim_core::WallTop::Unconnected,
        })
        .unwrap();
    }
    let mut h = Harness::new(Editor::with_model(m, None));
    assert_eq!(h.model().box_floor_slabs().len(), 2);
    let ctx = egui::Context::default();
    let mut o = ctx.run_ui(Default::default(), |ui| h.app.box_tool_properties(ui));
    o.textures_delta.clear();
    // What the button does.
    let floors = h.model().box_floor_slabs();
    h.app
        .ed
        .transact("Cajas sobre los suelos", |m| {
            let ids = m.boxes_on_floors(&floors, Some((6.10, 3.60)))?;
            m.box_sides_from_walls(&ids)
        })
        .unwrap();
    assert_eq!(h.model().boxes().count(), 2);
    assert!(
        h.model().box_floor_slabs().is_empty(),
        "no floor left without its box"
    );
    h.app.ed.undo();
    assert_eq!(h.model().boxes().count(), 0);
}

/// A face composed by hand (M20): the joints of a layer of boards drawn on
/// its elevation, starting from its rule, and a piece left for the site.
#[test]
fn a_face_is_composed_by_hand_in_elevation() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let w = ed
        .transact("Muro", |m| {
            let gyp = m.add_material(
                "Placa de yeso laminado",
                "plaster",
                [240, 240, 236],
                archisim_core::CutPattern::Solid,
            );
            let wool = m.add_material(
                "Lana",
                "insulation",
                [235, 225, 150],
                archisim_core::CutPattern::Solid,
            );
            let layer = |material, thickness, function| archisim_core::Layer {
                material,
                thickness,
                function,
            };
            let wt = m.add_wall_type(
                "Tabique de placas",
                archisim_core::WallFunction::Interior,
                vec![
                    layer(gyp, 0.015, archisim_core::LayerFunction::Finish),
                    layer(wool, 0.07, archisim_core::LayerFunction::Structure),
                    layer(gyp, 0.015, archisim_core::LayerFunction::Finish),
                ],
            )?;
            m.add_wall(archisim_core::NewWall {
                wall_type: wt,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardFace(w, 0));
    h.frame();
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("drawn on a view of its own");
    };
    let rule = h
        .model()
        .drafts_in(archisim_core::ViewRef::Drafting(v))
        .filter(|d| d.layer == layer)
        .count();
    assert!(rule >= 3, "it starts with the rule's joints: {rule}");
    // A level joint across the face, then the bottom piece next to the
    // wall's start (on the right, seen from outside) left for the site.
    h.app
        .ed
        .transact("Junta", |m| {
            m.add_draft(archisim_core::NewDraft::new(
                archisim_core::ViewRef::Drafting(v),
                layer,
                archisim_core::Shape::Line {
                    a: p(0.0, 1.0),
                    b: p(4.0, 1.0),
                },
            ))
            .map(|_| ())
        })
        .unwrap();
    h.app.set_piece_mode(super::sketch_ui::PieceMode::OnSite);
    assert!(h.app.sketch_marking());
    h.app.sketch_mark_at(p(3.8, 0.5));
    // Painting by dragging over the two top pieces next to it: each once.
    let wool = h
        .model()
        .materials()
        .find(|m| m.name == "Lana")
        .map(|m| m.id)
        .unwrap();
    if let Some(st) = h.app.sketch.as_mut() {
        st.accent = Some(wool);
        st.sketch.joint = Some(0.004);
    }
    h.app.set_piece_mode(super::sketch_ui::PieceMode::Paint);
    for x in [3.9, 3.7, 3.5, 2.5, 2.3] {
        h.app.sketch_mark(p(x, 2.0), true);
    }
    h.frame();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Despiece a mano"));
    let f = h.model().board_face(w, 0).unwrap().clone();
    assert_eq!(f.joint, Some(0.004));
    let site: Vec<_> = f.marks.iter().filter(|k| k.on_site).collect();
    assert_eq!(site.len(), 1);
    // Mirrored back: by the wall's start.
    assert!(site[0].at.x < 1.3, "{:?}", site[0]);
    let painted = f.marks.iter().filter(|k| k.material == Some(wool)).count();
    assert!(painted >= 2, "{f:?}");
    let pieces: Vec<_> = archisim_geom::boards::wall_boards(h.model(), w)
        .into_iter()
        .filter(|b| b.layer == 0)
        .collect();
    assert_eq!(pieces.iter().filter(|b| b.on_site).count(), 1);
    assert!(pieces.iter().all(|b| b.size.1 < 1.6), "cut at 1,00");
    // A second wall like it takes the same face, and in symmetry the piece
    // on site goes to the other end.
    let w2 = h
        .app
        .ed
        .transact("Otro muro", |m| {
            let t = m.wall(w).unwrap().wall_type;
            m.add_wall(archisim_core::NewWall {
                wall_type: t,
                level: m.wall(w).unwrap().level,
                start: Point2::new(0.0, 3.0),
                end: Point2::new(4.0, 3.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    assert_eq!(h.model().walls_like(w), vec![w2]);
    h.app
        .ed
        .transact("Copiar", |m| m.copy_board_face(w, 0, &[w2], true))
        .unwrap();
    let g = h.model().board_face(w2, 0).unwrap();
    assert!(g.marks.iter().any(|k| k.on_site && k.at.x > 2.7), "{g:?}");
    // «Repartir»: a piece split in three columns is three pieces.
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardFace(w2, 0));
    h.frame();
    if let Some(st) = h.app.sketch.as_mut() {
        st.split = (3, true);
    }
    h.app.set_piece_mode(super::sketch_ui::PieceMode::Split);
    let before = archisim_geom::boards::wall_boards(h.model(), w2)
        .iter()
        .filter(|b| b.layer == 0)
        .count();
    h.app.sketch_mark_at(p(2.0, 2.0));
    h.frame();
    h.key(Key::Enter);
    assert!(h.app.sketch.is_none());
    let after = archisim_geom::boards::wall_boards(h.model(), w2)
        .iter()
        .filter(|b| b.layer == 0)
        .count();
    assert_eq!(after, before + 2, "{before} → {after}");
}

/// In the sketch of a face, with a way of marking pieces on, a joint is
/// taken by clicking on it and shortened by dragging its top end: it keeps
/// going straight down (Antonio, 16/11/2026).
#[test]
fn a_joint_of_a_face_is_shortened_by_its_end() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let w = ed
        .transact("Muro", |m| {
            let t = m.wall_types().next().unwrap().id;
            m.add_wall(archisim_core::NewWall {
                wall_type: t,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardFace(w, 0));
    h.frame();
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("drawn on a view of its own");
    };
    let mut joint = None;
    h.app
        .ed
        .transact("Juntas", |m| {
            for (a, b) in [(p(0.0, 1.0), p(4.0, 1.0)), (p(2.1, 0.0), p(2.1, 2.5))] {
                let id = m.add_draft(archisim_core::NewDraft::new(
                    archisim_core::ViewRef::Drafting(v),
                    layer,
                    archisim_core::Shape::Line { a, b },
                ))?;
                joint = Some(id);
            }
            Ok(())
        })
        .unwrap();
    let joint = joint.unwrap();
    h.app.set_piece_mode(super::sketch_ui::PieceMode::Paint);
    h.frame();
    // A click on the line takes it, it does not paint.
    h.click_at(p(2.1, 1.8));
    assert!(
        h.app
            .ed
            .selection
            .contains(&crate::pick::Element::Draft(joint)),
        "{:?}",
        h.app.ed.selection
    );
    // Its top end, down to the level joint (the cursor a bit to the side).
    h.drag(p(2.1, 2.5), p(2.16, 1.0));
    let archisim_core::Shape::Line { a, b } = h.model().draft(joint).unwrap().shape else {
        panic!()
    };
    let (lo, hi) = if a.y < b.y { (a, b) } else { (b, a) };
    assert!(lo.approx_eq(p(2.1, 0.0)), "{lo:?} {hi:?}");
    let said = h.app.message.as_ref().map(|m| m.text.clone());
    assert!((hi.x - 2.1).abs() < 1e-9, "straight: {hi:?} {said:?}");
    assert!((hi.y - 1.0).abs() < 0.02, "{hi:?} {said:?}");
}

/// A slab's layer of boards composed by hand in plan: lines across it and
/// a piece left for the site.
#[test]
fn a_slab_is_composed_by_hand_in_plan() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let s = ed
        .transact("Suelo", |m| {
            let gyp = m.add_material(
                "Placa de yeso laminado",
                "plaster",
                [240, 240, 236],
                archisim_core::CutPattern::Solid,
            );
            let st = m.add_slab_type(
                "Suelo de placas",
                archisim_core::SlabFunction::Floor,
                vec![archisim_core::Layer {
                    material: gyp,
                    thickness: 0.015,
                    function: archisim_core::LayerFunction::Finish,
                }],
            )?;
            m.add_slab(archisim_core::NewSlab {
                slab_type: st,
                level,
                outline: vec![p(0.0, 0.0), p(3.6, 0.0), p(3.6, 2.4), p(0.0, 2.4)],
                top_offset: 0.0,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    let host = archisim_core::PlanHost::Slab(s);
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardPlan(host, 0));
    h.frame();
    assert!(h.app.sketch.is_some());
    assert!(matches!(h.app.mode, ViewMode::Plan));
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let view = archisim_core::ViewRef::Level(level);
    h.app
        .ed
        .transact("Juntas", |m| {
            for x in [1.2, 2.4] {
                m.add_draft(archisim_core::NewDraft::new(
                    view,
                    layer,
                    archisim_core::Shape::Line {
                        a: p(x, -0.2),
                        b: p(x, 2.6),
                    },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.app.set_piece_mode(super::sketch_ui::PieceMode::OnSite);
    h.app.sketch_mark_at(p(3.0, 1.0));
    h.frame();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    // It started from the joints of the plasterboard's rule, and has the
    // two drawn across too.
    let f = h.model().board_plan(host, 0).unwrap();
    assert!(f.joints.len() > 2, "{:?}", f.joints);
    let pieces = archisim_geom::boards::slab_boards(h.model(), s);
    assert!(pieces.len() >= 3, "{pieces:?}");
    assert!(pieces.iter().all(|b| b.size.0 <= 1.2 + 1e-6), "{pieces:?}");
    assert_eq!(pieces.iter().filter(|b| b.on_site).count(), 1);
}

/// The sketch of a face: a joint line selected has its blue dimensions to
/// the lines beside it, and typing one moves it; «Juntas cada…» fills the
/// face from a point; a typed «0,2» moves 0,2 m.
#[test]
fn a_joint_is_placed_exactly() {
    let mut h = Harness::new(Editor::new_project());
    let lv = h.app.ed.level;
    let w = h
        .app
        .ed
        .transact("Muro", |m| {
            let cer = m.add_material(
                "Placa cerámica",
                "ceramic",
                [190, 120, 90],
                archisim_core::CutPattern::Solid,
            );
            let t = m.add_wall_type(
                "Fachada",
                archisim_core::WallFunction::Exterior,
                vec![archisim_core::Layer {
                    material: cer,
                    thickness: 0.012,
                    function: archisim_core::LayerFunction::Finish,
                }],
            )?;
            m.add_wall(archisim_core::NewWall {
                wall_type: t,
                level: lv,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(4.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    h.frame();
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardFace(w, 0));
    h.frame();
    let (view, layer) = {
        let st = h.app.sketch.as_ref().unwrap();
        (st.view, st.layer)
    };
    // Clear the rule's joints and draw one at 1,00 (seen from outside, x
    // is mirrored: the sketch shows the wall's start on the right).
    let ids: Vec<_> = h
        .model()
        .drafts_in(view)
        .filter(|d| d.layer == layer)
        .map(|d| d.id)
        .collect();
    let mir = h.app.sketch.as_ref().unwrap().mirror;
    let x = move |along: f64| mir.map_or(along, |l| l - along);
    let xa = x(1.0);
    let line = h
        .app
        .ed
        .transact("Junta", |m| {
            for id in &ids {
                m.remove_draft(*id)?;
            }
            m.add_draft(archisim_core::NewDraft::new(
                view,
                layer,
                archisim_core::Shape::Line {
                    a: Point2::new(xa, 0.0),
                    b: Point2::new(xa, 2.5),
                },
            ))
        })
        .unwrap();
    h.app.ed.selection.clear();
    h.app.ed.selection.insert(Element::Draft(line));
    h.frame();
    // To the lines on each side, and its own length (0.92).
    let all = h.app.shown_temp_dims();
    assert_eq!(all.len(), 3, "{all:?}");
    let dims: Vec<_> = all
        .into_iter()
        .filter(|d| !matches!(d.slot, crate::temp_dims::Slot::DraftLength(_)))
        .collect();
    assert_eq!(dims.len(), 2, "{dims:?}");
    let mut values: Vec<f64> = dims.iter().map(|d| d.value).collect();
    values.sort_by(f64::total_cmp);
    assert!(
        (values[0] - 1.0).abs() < 1e-6 && (values[1] - 3.0).abs() < 1e-6,
        "{values:?}"
    );
    // Typed: the joint goes to 1,20 from the wall's start.
    let to_start = dims
        .iter()
        .find(|d| (d.value - 1.0).abs() < 1e-6)
        .copied()
        .unwrap();
    h.app.apply_temp_edit(&to_start, "1,2m");
    let at = match h.model().draft(line).unwrap().shape {
        archisim_core::Shape::Line { a, .. } => a.x,
        _ => unreachable!(),
    };
    assert!((at - x(1.2)).abs() < 1e-6, "{at}");
    // «Juntas cada…» 0,60 from the joint: every 0,60 across the face.
    if let Some(st) = h.app.sketch.as_mut() {
        st.step = (0.6, true);
    }
    h.app.set_piece_mode(super::sketch_ui::PieceMode::Step);
    h.app.sketch_mark_at(Point2::new(x(1.2), 1.0));
    let st = h.app.sketch.as_ref().unwrap();
    let joints = h.app.live_joints(st);
    // 0,00 · 0,60 · 1,20 · 1,80 · … · 3,60 inside a 4 m face: six joints.
    assert_eq!(joints.len(), 6, "{joints:?}");
}

/// An underlay moved and fitted with the mouse; the selection moved with
/// the arrow keys.
#[test]
fn an_underlay_is_moved_by_hand_and_the_arrows_nudge() {
    use super::underlay_ui::{UnderlayHost, UnderlayMode};
    let mut ed = Editor::new_project();
    let level = ed.level;
    let (dv, layer) = ed
        .transact("Calco", |m| {
            let dv = m.add_draft_view("DXF", 50.0)?;
            let layer = m.add_draw_layer(archisim_core::DrawLayer::new(
                "DXF",
                [0, 0, 0],
                0.25,
                archisim_core::LineStyle::Continuous,
            ))?;
            m.add_draft(archisim_core::NewDraft::new(
                archisim_core::ViewRef::Drafting(dv),
                layer,
                archisim_core::Shape::Line {
                    a: p(0.0, 0.0),
                    b: p(4.0, 0.0),
                },
            ))?;
            m.set_level_underlays(
                level,
                vec![archisim_core::Underlay::of(
                    archisim_core::UnderlaySource::Drafting(dv),
                )],
            )?;
            Ok((dv, layer))
        })
        .unwrap();
    let _ = layer;
    let mut h = Harness::new(ed);
    h.frame();
    let host = UnderlayHost::Level(level);
    // «Mover»: base on the end of its line, destination two metres up.
    h.app.start_underlay_pick(host, 0, UnderlayMode::Move);
    h.frame();
    h.app.underlay_click(p(4.0, 0.0));
    h.app.underlay_click(p(4.0, 2.0));
    let u = h.model().level_underlays(level)[0];
    assert!(u.offset.distance(p(0.0, 2.0)) < 1e-9, "{u:?}");
    assert!(h.app.underlay_pick.is_none());
    // «Encajar y escalar»: its line, now from (0,2) to (4,2), onto (1,1)–(1,9).
    h.app
        .start_underlay_pick(host, 0, UnderlayMode::Fit { scale: true });
    for q in [p(0.0, 2.0), p(4.0, 2.0), p(1.0, 1.0), p(1.0, 9.0)] {
        h.app.underlay_click(q);
    }
    let u = h.model().level_underlays(level)[0];
    assert!(u.place(p(0.0, 0.0)).distance(p(1.0, 1.0)) < 1e-9, "{u:?}");
    assert!(u.place(p(4.0, 0.0)).distance(p(1.0, 9.0)) < 1e-9, "{u:?}");
    assert!((u.scale - 2.0).abs() < 1e-9);
    // Locked, it does not move.
    let mut locked = u;
    locked.locked = true;
    h.app
        .ed
        .transact("Candado", |m| m.set_level_underlays(level, vec![locked]))
        .unwrap();
    h.app.start_underlay_pick(host, 0, UnderlayMode::Move);
    assert!(h.app.underlay_pick.is_none());
    let _ = dv;
    // The arrows: a wall selected moves one step right; with Shift, ten.
    let w = h
        .app
        .ed
        .transact("Muro", |m| {
            let t = m.wall_types().next().unwrap().id;
            m.add_wall(archisim_core::NewWall {
                wall_type: t,
                level,
                start: p(0.0, 0.0),
                end: p(3.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.5,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    h.frame();
    let step = super::nudge::nudge_step(h.app.view.to_metres(1.0));
    h.key(Key::ArrowRight);
    let x = h.model().wall(w).unwrap().start.x;
    assert!((x - step).abs() < 1e-9, "{x} {step}");
    h.set_modifiers(Modifiers::SHIFT);
    h.key(Key::ArrowUp);
    h.set_modifiers(Modifiers::NONE);
    let y = h.model().wall(w).unwrap().start.y;
    assert!((y - 10.0 * step).abs() < 1e-9, "{y}");
}

/// Reflejar on the edge of a slab: the axis is the slab's edge, picked
/// or not.
#[test]
fn mirror_takes_the_edge_of_a_slab() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let lv = h.app.ed.level;
    h.app
        .ed
        .transact("Forjado", |m| {
            let t = m.slab_types().next().unwrap().id;
            m.add_slab(archisim_core::NewSlab {
                slab_type: t,
                level: lv,
                outline: vec![p(0.0, 0.0), p(6.0, 0.0), p(6.0, 4.0), p(0.0, 4.0)],
                top_offset: 0.0,
            })
        })
        .unwrap();
    let w = add_test_wall(&mut h, p(1.0, 0.5), p(1.0, 3.5));
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    command(&mut h, "mm");
    h.click_at(p(6.0, 2.0));
    let xs: Vec<f64> = h.model().walls().map(|x| x.start.x).collect();
    assert!(xs.iter().any(|x| (x - 11.0).abs() < 1e-9), "{xs:?}");
}

/// Copiar en fila: three copies a step apart, or shared out to a point.
#[test]
fn copies_go_in_a_row() {
    let mut h = Harness::new(Editor::new_project());
    h.app.keys_autocad = true;
    let w = add_test_wall(&mut h, p(0.0, 0.0), p(0.0, 3.0));
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    command(&mut h, "fila");
    command(&mut h, "3");
    h.click_at(p(0.0, 0.0));
    h.click_at(p(2.0, 0.0));
    let mut xs: Vec<f64> = h.model().walls().map(|x| x.start.x).collect();
    xs.sort_by(f64::total_cmp);
    assert_eq!(xs.len(), 4, "{xs:?}");
    assert!((xs[3] - 6.0).abs() < 1e-6, "{xs:?}");
    // Shared out: two copies up to 10 m, at 5 and 10.
    h.key(Key::Escape);
    h.app.ed.selection = [Element::Wall(w)].into_iter().collect();
    command(&mut h, "fila");
    command(&mut h, "2");
    h.click_at(p(0.0, 0.0));
    command(&mut h, "r");
    h.click_at(p(10.0, 0.0));
    let xs: Vec<f64> = h.model().walls().map(|x| x.start.x).collect();
    assert!(xs.iter().any(|x| (x - 5.0).abs() < 1e-6), "{xs:?}");
    assert!(xs.iter().any(|x| (x - 10.0).abs() < 1e-6), "{xs:?}");
}

/// How long the window takes per frame with a big project, as Antonio
/// works (0.85, «que todo responda al instante»):
/// `ARCHISIM_GRANDE=carpeta/edificio.archisim cargo test --release -p
/// archisim-app -- --ignored big_project_frames --nocapture`.
#[test]
#[ignore]
fn big_project_frames() {
    let Ok(path) = std::env::var("ARCHISIM_GRANDE") else {
        return;
    };
    let ed = Editor::open(std::path::Path::new(&path)).unwrap();
    let mut h = Harness::new(ed);
    h.app.at_once = super::picture::AT_ONCE;
    let settle = |h: &mut Harness| {
        for _ in 0..400 {
            h.frame();
            let busy = h.app.plan.busy()
                || h.app.section_pending.is_some()
                || h.app
                    .section_cache
                    .as_ref()
                    .is_some_and(|c| c.picture.busy());
            if !busy {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    };
    let timed =
        |h: &mut Harness, what: &str, n: usize, step: &mut dyn FnMut(&mut Harness, usize)| {
            let mut worst = 0.0f64;
            crate::profile::take(1);
            let started = std::time::Instant::now();
            for i in 0..n {
                let t = std::time::Instant::now();
                step(h, i);
                worst = worst.max(t.elapsed().as_secs_f64() * 1000.0);
            }
            let mean = started.elapsed().as_secs_f64() * 1000.0 / n as f64;
            println!("{what}: {mean:.1} ms por fotograma (peor {worst:.0} ms)");
            for (part, ms) in crate::profile::take(n as u32).iter() {
                if *ms >= 0.3 {
                    println!("    {part}: {ms:.1} ms");
                }
            }
        };
    settle(&mut h);
    let c = h.app.canvas.center();
    let at = h.app.view.to_model(h.app.canvas, c);
    let r0 = h.app.ed.revision();
    timed(&mut h, "Planta, ratón quieto", 20, &mut |h, _| h.frame());
    println!("    (revisión {r0} → {})", h.app.ed.revision());
    timed(&mut h, "Planta, ratón moviéndose", 40, &mut |h, i| {
        h.move_to(at + Point2::new(0.05 * i as f64, 0.03 * i as f64))
    });
    h.app.nav_tab = super::navigator::NavTab::Project;
    timed(&mut h, "Planta, navegador en Proyecto", 20, &mut |h, _| {
        h.frame()
    });
    h.app.nav_tab = super::navigator::NavTab::Model;
    let wall = h.app.ed.model().walls().next().map(|w| w.id).unwrap();
    h.app.ed.selection = [Element::Wall(wall)].into_iter().collect();
    h.frame();
    timed(&mut h, "Planta con un muro elegido", 20, &mut |h, _| {
        h.frame()
    });
    timed(
        &mut h,
        "Planta, desplazar (dentro del margen)",
        20,
        &mut |h, _| {
            h.app.view.pan(Vec2::new(6.0, 0.0));
            h.frame();
        },
    );
    timed(&mut h, "Planta, zoom", 10, &mut |h, _| {
        let r = h.app.canvas;
        h.app.view.zoom_at(r, r.center(), 1.15);
        h.frame();
    });
    settle(&mut h);
    // An edit: the selected wall moved 10 cm with the arrows.
    for i in 0..3 {
        crate::profile::take(1);
        let t = std::time::Instant::now();
        h.key(if i % 2 == 0 {
            Key::ArrowUp
        } else {
            Key::ArrowDown
        });
        let first = t.elapsed().as_secs_f64() * 1000.0;
        let parts = crate::profile::take(1);
        settle(&mut h);
        println!(
            "Mover un muro con las flechas: {first:.0} ms el fotograma del cambio, {:.0} ms hasta verlo dibujado",
            t.elapsed().as_secs_f64() * 1000.0
        );
        for (part, ms) in parts.iter().take(8).filter(|p| p.1 >= 1.0) {
            println!("    {part}: {ms:.1} ms");
        }
    }
    h.app.ed.selection.clear();
    let Some(sec) = h.app.ed.model().sections().next().map(|s| s.id) else {
        return;
    };
    let started = std::time::Instant::now();
    h.app.open_view(TabKind::Section(sec));
    h.frame();
    println!(
        "Abrir una sección: primer fotograma a los {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    settle(&mut h);
    println!(
        "  … dibujada a los {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    timed(&mut h, "Sección, ratón moviéndose", 30, &mut |h, i| {
        h.move_to(at + Point2::new(0.05 * i as f64, 0.0))
    });
    timed(&mut h, "Sección, zoom", 10, &mut |h, _| {
        let r = h.app.canvas;
        h.app.view.zoom_at(r, r.center(), 1.15);
        h.frame();
    });
    // The 3D view: its first frame, and when its scene is ready.
    h.app.v3d.at_once = super::picture::AT_ONCE;
    h.key(Key::Escape);
    let started = std::time::Instant::now();
    h.key(Key::F3);
    println!(
        "Abrir el 3D: primer fotograma a los {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    for _ in 0..3000 {
        if !h.app.v3d.building() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.frame();
    }
    println!(
        "  … escena hecha a los {:.0} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    let wall = h.app.ed.model().walls().nth(3).map(|w| w.id).unwrap();
    let t = std::time::Instant::now();
    h.app.ed.selection = [Element::Wall(wall)].into_iter().collect();
    h.frame();
    println!(
        "3D, elegir un muro: {:.0} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    timed(&mut h, "3D, ratón quieto", 10, &mut |h, _| h.frame());
    // The sketch of a face (the boards by hand) of the longest wall.
    h.key(Key::Escape);
    h.key(Key::F2);
    let wall = h
        .app
        .ed
        .model()
        .walls()
        .max_by(|a, b| a.length().total_cmp(&b.length()))
        .map(|w| w.id)
        .unwrap();
    let t = std::time::Instant::now();
    h.app
        .start_sketch(crate::sketch::SketchTarget::BoardFace(wall, 0));
    h.frame();
    println!(
        "Despiece a mano, abrir: {:.0} ms",
        t.elapsed().as_secs_f64() * 1000.0
    );
    settle(&mut h);
    h.app.at_once = super::picture::AT_ONCE;
    timed(&mut h, "Despiece, ratón quieto", 20, &mut |h, _| h.frame());
    let c = h.app.view.to_model(h.app.canvas, h.app.canvas.center());
    timed(&mut h, "Despiece, ratón moviéndose", 30, &mut |h, i| {
        h.move_to(c + Point2::new(0.03 * i as f64, 0.02 * i as f64))
    });
    h.app.set_piece_mode(super::sketch_ui::PieceMode::Paint);
    timed(
        &mut h,
        "Despiece pintando, ratón moviéndose",
        30,
        &mut |h, i| h.move_to(c + Point2::new(0.03 * i as f64, 0.02 * i as f64)),
    );
}

/// The number keypad of a touch screen (T4): its keys reach the wall tool
/// as from a keyboard, so a wall gets its length typed with no keyboard.
#[test]
fn the_keypad_types_a_length() {
    use super::keypad_ui::Press;
    let mut h = Harness::new(Editor::new_project());
    h.app.touch.seen = true;
    // The touch size is shared by every test running at once: left off.
    h.app.prefs.touch_size = Some(false);
    assert!(!h.app.keypad_wanted(), "with nothing in hand, no keypad");
    h.type_text("m");
    h.key(Key::M);
    assert_eq!(h.app.tool, Tool::Wall);
    assert!(h.app.keypad_wanted());
    h.click_at(p(0.0, 0.0));
    h.set_modifiers(Modifiers::SHIFT);
    h.move_to(p(2.0, 0.2));
    for k in ["4", "0", "0", "0"] {
        h.app.type_key(Press::Text(k));
        h.frame();
    }
    assert_eq!(h.app.wall_tool.typed, "4000");
    // A finger on the keypad's «0» types it and puts no point in the plan.
    let area = h.app.touch_area.expect("the plan sets its area").rect;
    let width = 4.0 * 46.0 + 3.0 * 6.0 + 20.0;
    let height = 5.0 * 46.0 + 4.0 * 6.0 + 20.0;
    let at =
        super::keypad_ui::keypad_place(area, Vec2::new(width, height), h.app.keypad_point(area));
    let zero = at + Vec2::new(11.0 + 46.0 + 6.0 + 23.0, 11.0 + 3.0 * 52.0 + 23.0);
    let shift = h.modifiers;
    h.modifiers = Modifiers::NONE;
    h.click_screen(zero);
    h.modifiers = shift;
    h.frame();
    assert_eq!(h.app.wall_tool.typed, "40000");
    assert_eq!(h.model().walls().count(), 0);
    h.app.type_key(Press::Key(Key::Backspace));
    h.frame();
    assert_eq!(h.app.wall_tool.typed, "4000");
    h.app.type_key(Press::Key(Key::Enter));
    h.frame();
    h.set_modifiers(Modifiers::NONE);
    h.app.type_key(Press::Key(Key::Escape));
    h.frame();
    let walls: Vec<_> = h.model().walls().collect();
    assert_eq!(walls.len(), 1);
    let w = walls[0];
    assert!((w.length() - 4.0).abs() < 1e-6);
}

#[test]
fn blocks_cut_into_plots_and_filled() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    // Four streets closing a block 80 m across.
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let r = h.app.ed.transact("Calles", |m| {
        for (a, b) in [
            (p(-55.0, -40.0), p(55.0, -40.0)),
            (p(-55.0, 40.0), p(55.0, 40.0)),
            (p(-40.0, -55.0), p(-40.0, 55.0)),
            (p(40.0, -55.0), p(40.0, 55.0)),
        ] {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis: vec![a, b],
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })?;
        }
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok());
    h.app.act(super::toolbox::Action::Blocks);
    assert!(h.app.blocks.open);
    h.frame();
    // Cut into houses with a garden: a click inside the block.
    h.app.blocks.zone = archisim_core::BlockZone::Houses;
    h.app.blocks.picking = true;
    h.click_at(p(0.0, 0.0));
    let plots: Vec<_> = h.model().plots().map(|x| x.id).collect();
    assert!(plots.len() >= 8, "{} plots", plots.len());
    assert!(h
        .model()
        .plots()
        .all(|x| x.zone == Some(archisim_core::BlockZone::Houses)));
    // The plots are selected, and a second click on the same block, with
    // one plot locked, cuts the rest again into wider flats.
    assert_eq!(h.app.ed.selection.len(), plots.len());
    let locked = plots[2];
    let kept = h.model().plot(locked).unwrap().outline.clone();
    let r = h
        .app
        .ed
        .transact("Bloquear", |m| m.edit_plot(locked, |x| x.locked = true));
    assert!(r.is_ok());
    h.app.blocks.zone = archisim_core::BlockZone::Flats;
    h.app.blocks.frontage = Some(25.0);
    h.app.blocks.picking = true;
    h.click_at(p(0.0, 0.0));
    let again: Vec<_> = h.model().plots().map(|x| x.id).collect();
    assert!(again.len() < plots.len(), "{} plots", again.len());
    assert_eq!(h.model().plot(locked).unwrap().outline, kept);
    assert_eq!(
        h.model()
            .plots()
            .filter(|x| x.zone == Some(archisim_core::BlockZone::Flats))
            .count(),
        again.len() - 1
    );
    // Undone in one step, and back to the houses.
    h.app.ed.undo();
    assert_eq!(h.model().plots().count(), plots.len());
    let plots: Vec<_> = h.model().plots().map(|x| x.id).collect();
    // A plot's properties: its zone, its lock and filling it alone.
    h.app.blocks.picking = false;
    h.app.ed.selection = [Element::Plot(plots[0])].into_iter().collect();
    h.frame();
    let r = h.app.ed.transact("Llenar", |m| {
        archisim_geom::blocks::fill_plots(m, level, None, None).map(|_| ())
    });
    assert!(r.is_ok());
    let built = h
        .model()
        .plots()
        .filter(|x| archisim_geom::blocks::plot_built(h.model(), x))
        .count();
    assert!(built * 10 >= plots.len() * 7, "{built} of {}", plots.len());
    // Undone in one step.
    h.app.ed.undo();
    assert_eq!(h.model().masses().filter(|m| m.dress.is_some()).count(), 0);
    h.frame();
}

#[test]
fn the_map_view_of_a_large_area() {
    let mut h = Harness::new(Editor::new_project());
    h.app.set_discipline(super::toolbox::Discipline::Site);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    // A street across a square area of 2 × 2 km, cut at its edge.
    let r = h.app.ed.transact("Área", |m| {
        m.set_surroundings(Some(archisim_core::square_area(p(0.0, 0.0), 1000.0)))?;
        m.add_road(archisim_core::NewRoad {
            name: "Avenida".into(),
            level,
            axis: vec![p(-1000.0, 0.0), p(1000.0, 0.0)],
            section: archisim_core::RoadSection::default(),
            top_offset: 0.0,
            profile: Vec::new(),
            changes: Vec::new(),
            pavement: mat,
            kerb_material: mat,
            sidewalk_material: mat,
        })?;
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok());
    assert_eq!(h.model().outside_ends(level).len(), 2);
    h.app.act(super::toolbox::Action::MapView);
    assert!(h.app.map.open);
    h.frame();
    let (lo, hi) = h.app.map.frame().expect("the map is drawn");
    assert!(hi.x - lo.x > 2000.0);
    // The whole area fits in the plan.
    let canvas = h.app.canvas;
    h.app.view.fit_exact(canvas, lo, hi, 8.0);
    let (a, b) = h.app.view.visible(canvas);
    assert!(a.x <= -1000.0 && b.x >= 1000.0, "{a:?} {b:?}");
    h.frame();
}

#[test]
fn traffic_runs_in_the_3d_view() {
    let mut h = Harness::new(Editor::new_project());
    h.app.set_discipline(super::toolbox::Discipline::Site);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let r = h.app.ed.transact("Calles", |m| {
        for (a, b) in [(p(-80.0, 0.0), p(80.0, 0.0)), (p(0.0, -80.0), p(0.0, 80.0))] {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis: vec![a, b],
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })?;
        }
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok());
    h.app.act(super::toolbox::Action::Traffic);
    assert!(h.app.v3d.traffic_on());
    assert_eq!(h.app.mode, ViewMode::ThreeD);
    h.frame();
    h.frame();
    assert!(h.app.v3d.traffic_cars().is_some_and(|n| n > 0));
    // Off again: nothing drawn.
    h.app.act(super::toolbox::Action::Traffic);
    assert!(!h.app.v3d.traffic_on());
    h.frame();
}

/// Every project of a folder (`ARCHISIM_PROYECTOS`): its plan and its
/// sections come, drawn aside as on a real computer, and none fails or
/// waits for ever (0.92.1).
#[test]
#[ignore]
fn every_project_draws_its_plan_and_sections() {
    let Ok(dir) = std::env::var("ARCHISIM_PROYECTOS") else {
        return;
    };
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "archisim"))
        .collect();
    files.sort();
    let mut bad = Vec::new();
    for f in files {
        let ed = Editor::open(&f).unwrap();
        let mut h = Harness::new(ed);
        h.app.at_once = std::time::Duration::ZERO;
        let wait = |h: &mut Harness, what: &str| -> Option<String> {
            let t = std::time::Instant::now();
            loop {
                h.frame();
                if let Some(e) = h.app.plan.error() {
                    return Some(format!("{what}: {e}"));
                }
                if let Some((_, e)) = &h.app.section_failed {
                    return Some(format!("{what}: {e}"));
                }
                let busy = h.app.plan.busy()
                    || h.app.section_pending.is_some()
                    || h.app
                        .section_cache
                        .as_ref()
                        .is_some_and(|c| c.picture.busy());
                if !busy {
                    return None;
                }
                if t.elapsed().as_secs() > 120 {
                    return Some(format!("{what}: no llega en 2 minutos"));
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        };
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let levels: Vec<_> = h.model().levels().iter().map(|l| l.id).collect();
        for l in levels {
            h.app.ed.level = l;
            h.app.fit_requested = true;
            for z in [1.0, 2.5, 0.4] {
                let r = h.app.canvas;
                h.app.view.zoom_at(r, r.center(), z);
                if let Some(e) = wait(&mut h, &format!("{name} planta")) {
                    bad.push(e);
                }
            }
            if h.app.plan.shown().is_none() {
                bad.push(format!("{name}: planta sin imagen"));
            }
        }
        let sections: Vec<_> = h.model().sections().map(|s| s.id).collect();
        for s in sections {
            h.app.open_view(TabKind::Section(s));
            if let Some(e) = wait(&mut h, &format!("{name} sección")) {
                bad.push(e);
            }
            if h.app.section_cache.as_ref().is_none_or(|c| c.section != s) {
                bad.push(format!("{name}: sección sin dibujo"));
            }
        }
        println!("{name}: hecho");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// «Encajar el entorno»: the surroundings put on the building by two
/// points, without moving the building, in one step of Undo; and the
/// buildings of the surroundings over the building found and taken away.
#[test]
fn the_surroundings_fitted_by_two_points() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-60.0, -60.0), p(60.0, 60.0), 0.0);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let wall_type = h.model().wall_types().next().unwrap().id;
    let r = h.app.ed.transact("Edificio y entorno", |m| {
        m.add_wall(archisim_core::NewWall {
            wall_type,
            level,
            start: p(0.0, 0.0),
            end: p(10.0, 0.0),
            reference: archisim_core::ReferenceLine::Center,
            height: 3.0,
            base_offset: 0.0,
            bulge: 0.0,
            top: archisim_core::WallTop::Unconnected,
        })?;
        m.add_road(archisim_core::NewRoad {
            name: "Calle".into(),
            level,
            axis: vec![p(-40.0, 30.0), p(40.0, 30.0)],
            section: archisim_core::RoadSection::default(),
            top_offset: 0.0,
            profile: Vec::new(),
            changes: Vec::new(),
            pavement: mat,
            kerb_material: mat,
            sidewalk_material: mat,
        })?;
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok());
    let wall = h.model().walls().next().unwrap().clone();
    h.app.act(super::toolbox::Action::FitContext);
    assert!(h.app.context_fit.open);
    h.frame();
    // The start of the street goes on the start of the wall, and the street
    // turns to run along the wall's direction, upwards.
    h.app.context_fit.mode = Some(super::context_fit_ui::FitMode::TwoPoints);
    h.click_at(p(-40.0, 30.0));
    h.click_at(p(0.0, 5.0));
    h.click_at(p(40.0, 30.0));
    h.click_at(p(0.0, 25.0));
    assert!(!h.app.context_fit.picking());
    let axis = h.model().roads().next().unwrap().axis.clone();
    assert!(axis[0].distance(p(0.0, 5.0)) < 0.2, "{axis:?}");
    assert!((axis[1].x - axis[0].x).abs() < 0.2, "{axis:?}");
    assert_eq!(h.model().walls().next().unwrap().start, wall.start);
    // The north turned with the surroundings.
    assert!(h.model().true_north().abs() > 1.0);
    h.app.ed.undo();
    assert_eq!(h.model().roads().next().unwrap().axis[0], p(-40.0, 30.0));
    // A building of the surroundings over the wall.
    let r = h.app.ed.transact("Edificio del entorno", |m| {
        m.add_env_building(archisim_core::NewEnvBuilding {
            name: "Vecino".into(),
            level,
            outline: vec![p(-2.0, -3.0), p(6.0, -3.0), p(6.0, 3.0), p(-2.0, 3.0)],
            style: archisim_core::BuildingStyle::ALL[0],
            floors: None,
            floor_height: None,
            base_offset: 0.0,
        })?;
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok(), "{r:?}");
    let on = crate::context_fit::buildings_on_the_project(h.model());
    assert_eq!(on.len(), 1);
    h.frame();
}

#[test]
fn the_street_bar_lays_grids_parallels_and_upgrades() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-20.0, -120.0), p(220.0, 220.0), 0.0);
    h.app.set_discipline(super::toolbox::Discipline::Site);
    h.type_text("w");
    assert_eq!(h.app.tool, Tool::Road);
    // The bar is drawn with the tool.
    h.frame();
    // A grid of 200 × 160 every 80 m: three streets one way, four the other.
    h.app.road_settings.act = Some(super::street_bar::RoadAct::Grid);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(200.0, 0.0));
    h.frame();
    h.click_at(p(50.0, 160.0));
    assert_eq!(h.model().roads().count(), 7);
    let level = h.app.ed.level;
    let js = archisim_geom::crossroads::junctions(h.model(), level);
    assert!(js.len() >= 10, "{}", js.len());
    // One undo takes the whole grid.
    h.app.ed.undo();
    assert_eq!(h.model().roads().count(), 0);
    h.app.ed.redo();
    assert_eq!(h.model().roads().count(), 7);
    // A parallel 30 m south of the bottom street.
    h.app.road_settings.act = Some(super::street_bar::RoadAct::Parallel);
    h.click_at(p(100.0, -3.0));
    assert_eq!(
        h.model().roads().count(),
        8,
        "{:?} {:?}",
        h.app.message.as_ref().map(|m| m.text.clone()),
        h.app.road_points
    );
    assert!(h
        .model()
        .roads()
        .any(|r| r.axis.iter().all(|q| (q.y + 30.0).abs() < 1e-6)));
    // «Mejorar»: another type on the street at the top, same axis.
    let top = h
        .model()
        .roads()
        .find(|r| r.axis.iter().all(|q| (q.y - 160.0).abs() < 1e-6))
        .unwrap()
        .id;
    let axis = h.model().road(top).unwrap().axis.clone();
    let other = archisim_core::street_types()
        .into_iter()
        .find(|t| t.section.width() > h.model().road(top).unwrap().section.width() + 1.0)
        .unwrap();
    h.app.road_settings.section = other.section.clone();
    h.app.road_settings.act = Some(super::street_bar::RoadAct::Upgrade);
    h.click_at(p(100.0, 160.0));
    let r = h.model().road(top).unwrap();
    assert_eq!(r.axis, axis);
    assert!((r.section.width() - other.section.width()).abs() < 1e-9);
    // PgUp: the next street a metre up, and it no longer follows the ground.
    h.app.road_settings.act = None;
    h.app.road_settings.follow_ground = true;
    h.key(Key::PageUp);
    assert!((h.app.road_settings.top_offset - 1.0).abs() < 1e-9);
    assert!(!h.app.road_settings.follow_ground);
    h.key(Key::PageDown);
    assert!(h.app.road_settings.top_offset.abs() < 1e-9);
    // While a stretch is drawn, its readout goes by the cursor.
    h.click_at(p(0.0, 200.0));
    h.move_to(p(60.0, 200.0));
    h.frame();
    h.app.set_tool(Tool::Arrow);
    h.frame();
}

/// Streets moulded by dragging (plasticity, 19/11/2026): a selected
/// street shows its nodes and a handle to bend each part between them;
/// pulling the handle curves that part smoothly, its nodes staying, and
/// moving a node takes the streets that meet there with it.
#[test]
fn streets_bend_and_their_nodes_move_by_dragging() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-80.0, -80.0), p(80.0, 80.0), 0.0);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let mut ids = Vec::new();
    for axis in [
        vec![p(-60.0, 0.0), p(60.0, 0.0)],
        vec![p(0.0, -60.0), p(0.0, 60.0)],
    ] {
        let r = h.app.ed.transact("Calle", |m| {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis,
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })
        });
        ids.push(r.unwrap());
    }
    let (ew, ns) = (ids[0], ids[1]);
    // Its nodes: both ends and the crossing; a handle in each half.
    let nodes = crate::drag::road_nodes(h.model(), ew);
    assert_eq!(nodes.len(), 3, "{nodes:?}");
    h.app.ed.selection = [Element::Road(ew)].into_iter().collect();
    h.frame();
    // Pull the middle of its east half up 15 m: that half bends, the
    // crossing and the far end stay where they were.
    h.drag(p(30.0, 0.0), p(30.0, 15.0));
    let r = h.model().road(ew).unwrap().clone();
    let top = r.axis.iter().map(|q| q.y).fold(0.0, f64::max);
    assert!((top - 15.0).abs() < 0.5, "{top}");
    assert!(r.axis.iter().any(|q| q.distance(p(0.0, 0.0)) < 0.05));
    assert!(r.axis.last().unwrap().distance(p(60.0, 0.0)) < 1e-6);
    assert!(r
        .axis
        .iter()
        .filter(|q| q.x < 0.0)
        .all(|q| q.y.abs() < 1e-9));
    // One undo takes it back.
    h.app.ed.undo();
    assert_eq!(h.model().road(ew).unwrap().axis.len(), 2);
    // Move the crossing 10 m east: both streets go with it, each easing
    // back to its line by its ends.
    h.frame();
    h.drag(p(0.0, 0.0), p(10.0, 0.0));
    let ew_axis = h.model().road(ew).unwrap().axis.clone();
    let ns_axis = h.model().road(ns).unwrap().axis.clone();
    assert!(ew_axis.first().unwrap().distance(p(-60.0, 0.0)) < 1e-6);
    assert!(ns_axis.first().unwrap().distance(p(0.0, -60.0)) < 1e-6);
    assert!(
        ns_axis.iter().any(|q| q.distance(p(10.0, 0.0)) < 0.05),
        "{ns_axis:?}"
    );
    let js = archisim_geom::crossroads::junctions(h.model(), level);
    assert!(
        js.iter().any(|j| j.at.distance(p(10.0, 0.0)) < 1.0),
        "{:?}",
        js.iter().map(|j| j.at).collect::<Vec<_>>()
    );
}

/// Tracing a street near a crossing (19/11/2026): the click is pulled to
/// the crossing's middle, and a street that would cross another right
/// beside a crossing is shown in red before the click.
#[test]
fn tracing_is_pulled_to_crossings_and_warns_when_crowded() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-80.0, -80.0), p(80.0, 80.0), 0.0);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    for axis in [
        vec![p(-60.0, 0.0), p(60.0, 0.0)],
        vec![p(0.0, -60.0), p(0.0, 60.0)],
    ] {
        h.app
            .ed
            .transact("Calle", |m| {
                m.add_road(archisim_core::NewRoad {
                    name: "Calle".into(),
                    level,
                    axis,
                    section: archisim_core::RoadSection::default(),
                    top_offset: 0.0,
                    profile: Vec::new(),
                    changes: Vec::new(),
                    pavement: mat,
                    kerb_material: mat,
                    sidewalk_material: mat,
                })
            })
            .unwrap();
    }
    h.app.set_tool(Tool::Road);
    h.app.road_settings.draw = super::urban_ui::RoadDraw::Straight;
    h.app.road_settings.follow_ground = false;
    // Near the crossing, the click goes to its middle.
    let (q, on) = h.app.road_snap(p(3.0, 4.0));
    assert!(q.distance(p(0.0, 0.0)) < 1e-6, "{q:?}");
    assert!(on.is_some());
    // A street from the south-east crossing the east–west one 10 m from
    // the crossing: it is fused into the crossing (second round), so it is
    // not red, and laid it goes through the crossing's middle.
    h.click_at(p(34.0, -40.0));
    h.move_to(p(-14.0, 40.0));
    h.frame();
    h.frame();
    assert!(h.app.plan_ghost_shown());
    assert!(!h.app.road_crowded());
    let before: Vec<_> = h.model().roads().map(|r| r.id).collect();
    h.click_at(p(-14.0, 40.0));
    let made = h
        .model()
        .roads()
        .find(|r| !before.contains(&r.id))
        .unwrap()
        .clone();
    assert!(
        made.axis_at(made.station_of(p(0.0, 0.0)))
            .0
            .distance(p(0.0, 0.0))
            < 0.5,
        "{:?}",
        made.axis
    );
    assert!(!archisim_geom::road_shaping::crowded(h.model(), &[made.id]));
    // Well away from it: not.
    h.key(Key::Escape);
    h.click_at(p(40.0, -40.0));
    h.move_to(p(40.0, 40.0));
    h.frame();
    h.frame();
    assert!(!h.app.road_crowded());
}

/// Calles plásticas, second round (19/11/2026): the handles of a street
/// show under the cursor without selecting it; a loose end dropped beside
/// a street meets it, and dropped on the end of a street in line joins it;
/// the arrows on the kerbs widen a stretch between its nodes.
#[test]
fn streets_meet_join_and_widen_by_their_handles() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-130.0, -80.0), p(80.0, 80.0), 0.0);
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let mut ids = Vec::new();
    for axis in [
        vec![p(-60.0, 0.0), p(60.0, 0.0)],
        vec![p(0.0, 60.0), p(0.0, 30.0)],
        vec![p(-120.0, 4.0), p(-85.0, 4.0)],
    ] {
        let r = h.app.ed.transact("Calle", |m| {
            m.add_road(archisim_core::NewRoad {
                name: "Calle".into(),
                level,
                axis,
                section: archisim_core::RoadSection::default(),
                top_offset: 0.0,
                profile: Vec::new(),
                changes: Vec::new(),
                pavement: mat,
                kerb_material: mat,
                sidewalk_material: mat,
            })
        });
        ids.push(r.unwrap());
    }
    let (ew, side, west) = (ids[0], ids[1], ids[2]);
    h.app.set_tool(Tool::Arrow);
    h.app.ed.selection.clear();
    // Under the cursor, nothing selected: its handles are there.
    h.move_to(p(0.0, 30.0));
    h.frame();
    assert_eq!(h.app.hover_road, Some(side));
    assert!(matches!(
        h.app.hover_grip,
        Some(crate::drag::Grip::RoadNode { .. })
    ));
    // Its loose end dropped 4 m from the other street: it meets it.
    h.drag(p(0.0, 30.0), p(1.0, 4.0));
    assert!(h.app.ed.selection.contains(&Element::Road(side)));
    let end = *h.model().road(side).unwrap().axis.last().unwrap();
    assert!(end.y.abs() < 1e-6 && end.x.abs() < 2.0, "{end:?}");
    assert_eq!(
        archisim_geom::crossroads::junctions(h.model(), level).len(),
        1
    );
    // The kerb of the east–west street's west stretch pulled out 3 m.
    h.app.ed.selection = [Element::Road(ew)].into_iter().collect();
    h.frame();
    let arrow = crate::drag::hotspots(h.model(), &h.app.ed.selection)
        .into_iter()
        .find(|x| {
            matches!(x.grip, crate::drag::Grip::RoadWidth { left: true, .. }) && x.point.x < 0.0
        })
        .unwrap();
    let (l0, _) = h.model().road(ew).unwrap().extent_at(30.0);
    h.drag(arrow.point, arrow.point + p(0.0, 3.0));
    let r = h.model().road(ew).unwrap();
    let (l1, _) = r.extent_at(30.0);
    assert!((l1 - l0 - 3.0).abs() < 0.05, "{l0} {l1}");
    // The east stretch is as it was.
    assert!((r.extent_at(100.0).0 - l0).abs() < 1e-9);
    h.app.ed.undo();
    // The west street's end dropped by the east–west one's end: they go
    // on in line, so they join into one.
    h.app.ed.selection.clear();
    h.frame();
    h.drag(p(-85.0, 4.0), p(-63.0, 2.0));
    assert!(h.model().road(ew).is_none() || h.model().road(west).is_none());
    let joined = h
        .model()
        .roads()
        .find(|r| r.axis[0].distance(p(-120.0, 4.0)) < 1e-6)
        .unwrap();
    assert!(joined.axis.last().unwrap().distance(p(60.0, 0.0)) < 1e-6);
    // One undo takes it back.
    h.app.ed.undo();
    assert!(h.model().road(ew).is_some() && h.model().road(west).is_some());
}

/// Remates del territorio (20/11/2026): a street moved through the editor
/// takes its blocks' plots and buildings with it, and says so.
#[test]
fn plots_follow_a_street_moved_in_the_editor() {
    let mut h = Harness::new(Editor::new_project());
    let level = h.app.ed.level;
    let mat = h.model().materials().next().unwrap().id;
    let mut mid = None;
    for k in 0..3 {
        let t = k as f64 * 120.0;
        for (a, b) in [(p(-20.0, t), p(260.0, t)), (p(t, -20.0), p(t, 260.0))] {
            let id = h
                .app
                .ed
                .transact("Calle", |m| {
                    m.add_road(archisim_core::NewRoad {
                        name: "Calle".into(),
                        level,
                        axis: vec![a, b],
                        section: archisim_core::RoadSection::default(),
                        top_offset: 0.0,
                        profile: Vec::new(),
                        changes: Vec::new(),
                        pavement: mat,
                        kerb_material: mat,
                        sidewalk_material: mat,
                    })
                })
                .unwrap();
            if k == 1 && a.x == t {
                mid = Some(id);
            }
        }
    }
    h.app
        .ed
        .transact("Parcelar", |m| {
            let blocks = archisim_geom::blocks::city_blocks(m, level);
            for (k, b) in blocks.iter().take(2).enumerate() {
                archisim_geom::blocks::add_block_plots(
                    m,
                    level,
                    b,
                    k + 1,
                    archisim_core::BlockZone::Flats,
                    None,
                    None,
                )?;
            }
            archisim_geom::blocks::fill_plots(m, level, None, None)
        })
        .unwrap();
    h.app.ed.street_note = None;
    let mid = mid.unwrap();
    h.app
        .ed
        .transact("Mover calle", |m| {
            m.edit_road(mid, |r| r.axis = vec![p(140.0, -20.0), p(140.0, 260.0)])
        })
        .unwrap();
    let note = h.app.ed.street_note.clone().unwrap();
    assert!(note.starts_with("2 manzanas"), "{note}");
    let street = h.model().road(mid).unwrap().outline();
    assert!(h
        .model()
        .plots()
        .all(|p| !archisim_core::point_in_polygon(archisim_core::centroid(&p.outline), &street)));
    // One undo takes the street and the plots back together.
    h.app.ed.undo();
    assert_eq!(h.model().road(mid).unwrap().axis[0], p(120.0, -20.0));
    // Said once, in the bar.
    h.frame();
    assert!(h.app.ed.street_note.is_none());
}

/// Remates del territorio (20/11/2026): the corners of a plot (and of an
/// urban surface) are dragged by their handles.
#[test]
fn a_plot_corner_is_dragged() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -10.0), p(40.0, 40.0), 0.0);
    let level = h.app.ed.level;
    let plot = h
        .app
        .ed
        .transact("Parcela", |m| {
            m.add_plot(archisim_core::NewPlot {
                name: "Parcela".into(),
                level,
                outline: vec![p(0.0, 0.0), p(20.0, 0.0), p(20.0, 30.0), p(0.0, 30.0)],
                setback: 0.0,
                reference: String::new(),
            })
        })
        .unwrap();
    h.app.set_tool(Tool::Arrow);
    h.app.ed.selection = [Element::Plot(plot)].into_iter().collect();
    h.frame();
    assert!(crate::drag::hotspots(h.model(), &h.app.ed.selection)
        .iter()
        .any(|x| matches!(x.grip, crate::drag::Grip::OutlineCorner { index: 2, .. })));
    h.drag(p(20.0, 30.0), p(25.0, 33.0));
    let o = &h.model().plot(plot).unwrap().outline;
    assert!(o[2].distance(p(25.0, 33.0)) < 0.6, "{o:?}");
    assert_eq!(o[0], p(0.0, 0.0));
}

/// The point under the cursor in screen points from `p`, along `dir`.
fn off_by(h: &Harness, p: Point2, px: f64, dir: (f64, f64)) -> Point2 {
    let m = h.app.view.to_metres(px as f32);
    let l = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
    p + Point2::new(dir.0 / l * m, dir.1 / l * m)
}

/// W2a: a corner is taken from 15 points away, and a tremble of 3 points
/// does not make the taken point jump.
#[test]
fn points_are_taken_from_afar_and_kept() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    assert_eq!(h.app.tool, Tool::Wall);
    h.click_at(p(0.0, 0.0));
    h.click_at(p(5.0, 0.0));
    h.key(Key::Escape);
    assert!(!h.app.wall_tool.is_drawing());
    let ends: Vec<Point2> = h.model().walls().flat_map(|w| [w.start, w.end]).collect();
    let end = ends
        .into_iter()
        .find(|e| e.distance(p(5.0, 0.0)) < 0.5)
        .unwrap();
    // 15 points up and to the right of the end: taken.
    h.move_to(off_by(&h, end, 15.0, (1.0, 1.0)));
    let taken = h.app.cursor.unwrap();
    assert!(taken.kind.is_point(), "{:?}", taken.kind);
    assert!(taken.point.distance(end) < 0.4, "{taken:?}");
    // The label says what it is.
    assert!(h.app.snap_caption(taken).is_some());
    // Trembling 3 points either way: the same point.
    let here = off_by(&h, end, 15.0, (1.0, 1.0));
    for d in [
        (1.0, 0.0),
        (0.0, 1.0),
        (-1.0, 0.0),
        (0.0, -1.0),
        (-1.0, -1.0),
    ] {
        h.move_to(off_by(&h, here, 3.0, d));
        let now = h.app.cursor.unwrap();
        assert!(
            now.point.approx_eq(taken.point),
            "{d:?}: {now:?} after {taken:?}"
        );
    }
    // Far away it is let go.
    h.move_to(off_by(&h, end, 80.0, (1.0, 1.0)));
    assert!(!h.app.cursor.unwrap().point.approx_eq(taken.point));
}

/// W2a: walls chain by default, typed lengths go in while the mouse moves,
/// and the chain closes back by its first point.
#[test]
fn chained_walls_close_by_their_first_point() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    h.click_at(p(0.0, 0.0));
    // A typed length, with no field to click: the wall goes towards the
    // cursor.
    h.move_to(p(3.0, 0.02));
    h.type_text("6000");
    h.key(Key::Enter);
    h.click_at(p(6.0, 4.0));
    h.click_at(p(0.0, 4.0));
    assert_eq!(h.model().walls().count(), 3);
    assert!(h.app.wall_tool.is_drawing());
    let first = h
        .model()
        .walls()
        .map(|w| w.start)
        .find(|s| s.distance(p(0.0, 0.0)) < 1e-6);
    assert!(first.is_some());
    let lengths: Vec<f64> = h.model().walls().map(|w| w.start.distance(w.end)).collect();
    assert!(
        lengths.iter().any(|l| (l - 6.0).abs() < 1e-6),
        "{lengths:?}"
    );
    // Back near the first point (15 points off): it says so and closes.
    let near = off_by(&h, p(0.0, 0.0), 15.0, (-1.0, 1.0));
    h.move_to(near);
    let c = h.app.cursor.unwrap();
    assert!(c.point.approx_eq(p(0.0, 0.0)), "{c:?}");
    assert_eq!(h.app.snap_caption(c).as_deref(), Some("Cerrar"));
    h.click_at(near);
    assert_eq!(h.model().walls().count(), 4);
    assert!(!h.app.wall_tool.is_drawing(), "closing ends the chain");
    assert!(h.model().walls().any(|w| w.end.approx_eq(p(0.0, 0.0))));
}

/// W0, «la prueba de los 10 minutos» (`docs/WORKFEEL.md` §4): a house of
/// 90 m² (living room with kitchen, two bedrooms, a bathroom) drawn the way
/// a person would, with its doors and windows, its slab and named rooms,
/// and an A3 presentation sheet in PDF. It counts what it takes: clicks on
/// the drawing, keys, and clicks on panels and menus. The counts go to
/// `diez-minutos.txt` in `ARCHISIM_TEST_OUT`, and the test fails if a
/// version needs more than the last one written down here.
#[test]
fn ten_minute_house() {
    #[derive(Default)]
    struct Tally {
        drawing: usize,
        keys: usize,
        panels: usize,
        steps: Vec<(String, usize, usize, usize)>,
    }
    impl Tally {
        fn click(&mut self, h: &mut Harness, at: Point2) {
            h.click_at(at);
            self.drawing += 1;
        }
        fn key(&mut self, h: &mut Harness, k: Key) {
            h.key(k);
            self.keys += 1;
        }
        fn type_text(&mut self, h: &mut Harness, t: &str) {
            h.type_text(t);
            self.keys += t.chars().count();
        }
        /// A step done by panels and menus: `n` clicks there.
        fn panel(&mut self, n: usize) {
            self.panels += n;
        }
        fn step(&mut self, name: &str) {
            let before = self
                .steps
                .iter()
                .fold((0, 0, 0), |a, s| (a.0 + s.1, a.1 + s.2, a.2 + s.3));
            self.steps.push((
                name.to_string(),
                self.drawing - before.0,
                self.keys - before.1,
                self.panels - before.2,
            ));
        }
        fn total(&self) -> usize {
            self.drawing + self.keys + self.panels
        }
    }
    let mut h = Harness::new(Editor::new_project());
    let mut t = Tally::default();

    // 1. Façades: a chain of four walls closed back on its first point.
    t.type_text(&mut h, "m");
    assert_eq!(h.app.tool, Tool::Wall);
    for c in [p(0.0, 0.0), p(0.0, 9.0), p(10.0, 9.0), p(10.0, 0.0)] {
        t.click(&mut h, c);
    }
    t.click(&mut h, p(0.05, 0.08));
    assert!(!h.app.wall_tool.is_drawing(), "the outline closes");
    t.step("Fachadas");

    // 2. Partitions: the partition type from the tool's type list, then a
    // wall across and two in the east part, from face to face.
    let partition = h
        .model()
        .wall_types()
        .find(|t| t.name.starts_with("Tabique"))
        .unwrap()
        .id;
    h.app.wall_settings.wall_type = partition;
    h.app.wall_settings.reference = ReferenceLine::Center;
    t.panel(2);
    t.click(&mut h, p(6.0, 0.29));
    t.click(&mut h, p(6.0, 8.71));
    t.key(&mut h, Key::Escape);
    for y in [3.6, 5.4] {
        t.click(&mut h, p(6.06, y));
        t.click(&mut h, p(9.72, y));
        t.key(&mut h, Key::Escape);
    }
    t.key(&mut h, Key::Escape);
    assert_eq!(h.model().walls().count(), 7, "{:?}", h.app.message);
    t.step("Tabiques");

    // 3. The entrance door, three inner doors and four windows.
    t.type_text(&mut h, "p");
    assert_eq!(h.app.tool, Tool::Door);
    t.click(&mut h, p(3.0, 0.4));
    for y in [1.8, 4.5, 7.2] {
        t.click(&mut h, p(5.85, y));
    }
    t.type_text(&mut h, "v");
    assert_eq!(h.app.tool, Tool::Window);
    for c in [p(3.0, 8.6), p(8.0, 8.6), p(8.0, 0.4), p(0.4, 4.5)] {
        t.click(&mut h, c);
    }
    let m = h.model();
    let (doors, windows): (Vec<_>, Vec<_>) = m
        .openings()
        .partition(|o| m.opening_type(o.opening_type).unwrap().is_door());
    assert_eq!((doors.len(), windows.len()), (4, 4), "{:?}", h.app.message);
    t.step("Puertas y ventanas");

    // 4. The slab, by the four outer corners.
    t.key(&mut h, Key::Escape);
    t.type_text(&mut h, "f");
    assert_eq!(h.app.tool, Tool::Slab);
    for c in [p(0.0, 0.0), p(0.0, 9.0), p(10.0, 9.0), p(10.0, 0.0)] {
        t.click(&mut h, c + Point2::new(0.03, -0.02));
    }
    t.click(&mut h, p(0.02, 0.01));
    let area: f64 = h.model().slabs().map(|s| s.area()).sum();
    assert!((area - 90.0).abs() < 1e-6, "{area}");
    t.step("Forjado");

    // 5. The rooms: a click inside each, its name typed in the tool's
    // Name field before.
    t.key(&mut h, Key::Escape);
    t.type_text(&mut h, "z");
    assert_eq!(h.app.tool, Tool::Zone);
    let rooms = [
        ("Salón-cocina", p(3.0, 4.5)),
        ("Dormitorio 1", p(8.0, 7.2)),
        ("Baño", p(8.0, 4.5)),
        ("Dormitorio 2", p(8.0, 1.8)),
    ];
    for (name, at) in rooms {
        h.app.room_settings.name = name.to_string();
        t.panel(1);
        t.keys += name.chars().count();
        t.click(&mut h, at);
    }
    let m = h.model();
    let named: Vec<(String, f64)> = m.rooms().map(|r| (r.name.clone(), r.area())).collect();
    assert_eq!(named.len(), 4, "{named:?} {:?}", h.app.message);
    for (name, _) in rooms {
        assert!(named.iter().any(|(n, _)| n == name), "{name}: {named:?}");
    }
    let useful: f64 = named.iter().map(|(_, a)| a).sum();
    assert!(useful > 75.0 && useful < 90.0, "{named:?}");
    t.step("Locales");

    // 6. An A3 presentation sheet (Entregar → Plano de presentación) and
    // its PDF (Archivo → Exportar planos).
    t.key(&mut h, Key::Escape);
    h.app.new_presentation_sheet();
    t.panel(2);
    h.frame();
    let sheet = h.model().sheets().last().unwrap().id;
    let dir = match std::env::var_os("ARCHISIM_TEST_OUT") {
        Some(d) => PathBuf::from(d),
        None => std::env::temp_dir().join(format!("archisim-w0-{}", std::process::id())),
    };
    std::fs::create_dir_all(&dir).unwrap();
    // The working plan as it is seen on screen (W3: presented by default).
    let mut options = archisim_plan::PlanOptions {
        scale: 50.0,
        style: h.app.screen_style(),
        ..Default::default()
    };
    options.style.template = None;
    let svg = archisim_plan::render_plan(h.model(), h.app.ed.level, &options);
    std::fs::write(dir.join("diez-minutos-planta.svg"), svg).unwrap();
    let pdf = dir.join("diez-minutos.pdf");
    h.app.ed.export_sheets(&pdf, &[sheet]).unwrap();
    t.panel(2);
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
    t.step("Lámina A3 en PDF");

    // The count, step by step.
    let mut report = String::from("Prueba de los 10 minutos (W0): vivienda de 90 m²\n\n");
    report += "Paso                    Clics en el dibujo  Teclas  Clics en paneles\n";
    for (name, d, k, p) in &t.steps {
        report += &format!("{name:<24}{d:>18}{k:>8}{p:>18}\n");
    }
    report += &format!(
        "{:<24}{:>18}{:>8}{:>18}\nTodo: {} acciones\n",
        "Total",
        t.drawing,
        t.keys,
        t.panels,
        t.total()
    );
    std::fs::write(dir.join("diez-minutos.txt"), &report).unwrap();
    eprintln!("{report}");
    if std::env::var_os("ARCHISIM_TEST_OUT").is_none() {
        std::fs::remove_dir_all(&dir).ok();
    }
    // Never more than the last version needed.
    const LAST: usize = 90;
    assert!(t.total() <= LAST, "{} acciones, antes {LAST}", t.total());
}

/// W2b: Space while drawing walls puts their exterior face on the other
/// side of the line clicked (the walls go the other way round), for the
/// wall being drawn and the next ones, until Space again.
#[test]
fn space_flips_the_walls_being_drawn() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    assert_eq!(h.app.tool, Tool::Wall);
    h.click_at(p(0.0, 0.0));
    h.move_to(p(3.0, 0.0));
    h.key(Key::Space);
    assert!(h.app.wall_settings.flipped);
    h.click_at(p(5.0, 0.0));
    h.click_at(p(5.0, 4.0));
    h.key(Key::Escape);
    let walls: Vec<_> = h.model().walls().cloned().collect();
    assert_eq!(walls.len(), 2);
    // Drawn from (0, 0) to (5, 0), the wall runs back: its exterior face
    // (on the left of start → end) is now on the right of the line drawn.
    let first = walls
        .iter()
        .find(|w| {
            w.start.approx_eq(p(5.0, 0.0)) || w.end.approx_eq(p(5.0, 0.0)) && w.start.y.abs() < 1e-9
        })
        .unwrap();
    assert!(first.start.approx_eq(p(5.0, 0.0)), "{first:?}");
    assert!(first.end.approx_eq(p(0.0, 0.0)), "{first:?}");
    // Space again: the next walls as usual.
    h.key(Key::Space);
    assert!(!h.app.wall_settings.flipped);
    h.click_at(p(0.0, 6.0));
    h.click_at(p(4.0, 6.0));
    h.key(Key::Escape);
    assert!(h
        .model()
        .walls()
        .any(|w| w.start.approx_eq(p(0.0, 6.0)) && w.end.approx_eq(p(4.0, 6.0))));
}

/// W2b: the handles of the selection are taken from farther than an
/// element is picked (16 points against 10).
#[test]
fn handles_are_taken_from_farther() {
    let mut h = Harness::new(Editor::new_project());
    h.type_text("m");
    h.click_at(p(0.0, 0.0));
    h.click_at(p(5.0, 0.0));
    h.key(Key::Escape);
    h.key(Key::Escape);
    let wall = h.model().walls().next().unwrap().clone();
    h.app.ed.selection = [Element::Wall(wall.id)].into_iter().collect();
    h.frame();
    // 13 points away from the end: past the picking reach, within the
    // handles'.
    h.move_to(off_by(&h, wall.end, 13.0, (1.0, 0.0)));
    assert!(h.app.hover_grip.is_some(), "no handle at 13 points");
    h.move_to(off_by(&h, wall.end, 40.0, (1.0, 0.0)));
    assert!(h.app.hover_grip.is_none());
}

/// W2b: a lift, a device and a ready-made stair are seen at the cursor
/// before the click, in plan and in 3D.
#[test]
fn what_is_placed_is_seen_before_the_click() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-2.0, -2.0), p(12.0, 10.0), 0.0);
    h.app.pick(super::toolbox::Pick::Tool(Tool::Elevator));
    h.move_to(p(4.0, 4.0));
    h.frame();
    assert!(super::ghost3d::ghost_triangles(&h.app) > 0, "no lift in 3D");
    let (lo, hi) = super::ghost3d::plan_ghost_region(&h.app).expect("the lift's ghost");
    assert!(lo.x < 4.0 && hi.x > 4.0 && lo.y < 4.0 && hi.y > 4.0);
    assert!(super::ghost3d::plan_ghost_drawn(&h.app));
    // Nothing placed yet.
    assert_eq!(h.model().elevators().count(), 0);
    h.key(Key::Escape);
    h.app.pick(super::toolbox::Pick::Tool(Tool::Stair));
    h.app.stair_settings.preset = archisim_core::StairPreset::Straight;
    h.move_to(p(2.0, 2.0));
    h.frame();
    assert!(
        super::ghost3d::ghost_triangles(&h.app) > 0,
        "no stair in 3D"
    );
    assert!(super::ghost3d::plan_ghost_region(&h.app).is_some());
    assert_eq!(h.model().stairs().count(), 0);
}

/// W2b: fitting the surroundings, the points are snapped like a drawing
/// tool's: a corner of a building of the surroundings is taken from a few
/// points away.
#[test]
fn fitting_the_surroundings_snaps_its_points() {
    let mut h = Harness::new(Editor::new_project());
    let canvas = h.app.canvas;
    h.app
        .view
        .fit_exact(canvas, p(-10.0, -10.0), p(30.0, 30.0), 0.0);
    let level = h.app.ed.level;
    let r = h.app.ed.transact("Edificio del entorno", |m| {
        m.add_env_building(archisim_core::NewEnvBuilding {
            name: "Vecino".into(),
            level,
            outline: vec![p(5.0, 5.0), p(15.0, 5.0), p(15.0, 12.0), p(5.0, 12.0)],
            style: archisim_core::BuildingStyle::ALL[0],
            floors: None,
            floor_height: None,
            base_offset: 0.0,
        })?;
        Ok::<(), archisim_core::ModelError>(())
    });
    assert!(r.is_ok(), "{r:?}");
    h.app.act(super::toolbox::Action::FitContext);
    h.app.context_fit.mode = Some(super::context_fit_ui::FitMode::Turn);
    h.frame();
    h.move_to(off_by(&h, p(15.0, 5.0), 8.0, (1.0, -1.0)));
    let c = h.app.cursor.unwrap();
    assert!(c.kind.is_point(), "{c:?}");
    assert!(c.point.approx_eq(p(15.0, 5.0)), "{c:?}");
    assert!(h.app.snap_caption(c).is_some());
}

/// W3: a new project's plan is drawn presented from the start (the
/// «Lápiz» style of the «Arquitectura» template), and F7 shows its
/// technical drawing for the session without touching the view.
#[test]
fn a_new_plan_is_presented_and_f7_shows_it_technical() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    let id = h.app.view_style.presentation.expect("a presentation style");
    let name = h
        .model()
        .presentation_style(id)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    assert_eq!(name, archisim_library::standards::WORKING_LOOK);
    assert!(h.app.screen_style().presentation.is_some());
    h.key(Key::F7);
    assert!(h.app.technical_look);
    assert!(h.app.screen_style().presentation.is_none());
    assert_eq!(h.app.view_style.presentation, Some(id));
    h.key(Key::F7);
    assert!(h.app.screen_style().presentation.is_some());
}

/// Steel frame, phase 4: a framed wall shows «Entramado de este muro» in
/// its properties, and the table of the walls draws with its modifiers.
#[test]
fn a_framed_wall_shows_its_own_frame_and_the_table() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wall_type = ed.model().wall_types().next().unwrap().id;
    let wall = ed
        .transact("Muro", |m| {
            archisim_library::frame_material(m, archisim_core::FrameMaterial::Steel);
            m.set_type_framing(wall_type.0, Some(archisim_core::Framing::steel()))?;
            m.add_wall(archisim_core::NewWall {
                wall_type,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(8.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.app.ed.selection.insert(Element::Wall(wall));
    h.frame();
    h.frame();
    let r = h.app.ed.transact("Entramado del muro", |m| {
        m.set_frame_edits(
            wall,
            archisim_core::FrameEdits {
                added: vec![2.5],
                splits: vec![1.3],
                pieces: vec![archisim_core::LoosePiece {
                    kind: archisim_core::LooseKind::Strap,
                    from: (1.0, 0.2),
                    to: (3.0, 2.4),
                }],
                ..Default::default()
            },
        )
    });
    assert!(r.is_ok());
    h.app.frame_table = true;
    h.frame();
    h.frame();
    assert!(h.app.frame_table, "the table stays open");
    // A copy of the wall carries its modifiers.
    let sel = h.app.ed.selection.clone();
    let t = archisim_draft::transform::Transform::translate(archisim_core::Vec2::new(0.0, 5.0));
    let made = h
        .app
        .ed
        .transact("Copiar", |m| crate::xform::transform(m, &sel, &t, true))
        .unwrap();
    let copy = made
        .iter()
        .find_map(|e| match e {
            Element::Wall(w) if *w != wall => Some(*w),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        h.app.ed.model().frame_edits(copy),
        h.app.ed.model().frame_edits(wall)
    );
}

#[test]
fn loose_frame_pieces_move_on_the_elevation() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wall_type = ed.model().wall_types().next().unwrap().id;
    let wall = ed
        .transact("Muro", |m| {
            archisim_library::frame_material(m, archisim_core::FrameMaterial::Steel);
            m.set_type_framing(wall_type.0, Some(archisim_core::Framing::steel()))?;
            let w = m.add_wall(archisim_core::NewWall {
                wall_type,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(8.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })?;
            m.set_frame_edits(
                w,
                archisim_core::FrameEdits {
                    pieces: vec![archisim_core::LoosePiece {
                        kind: archisim_core::LooseKind::Plate,
                        from: (2.0, 0.9),
                        to: (2.6, 0.9),
                    }],
                    ..Default::default()
                },
            )?;
            Ok(w)
        })
        .unwrap();
    let mut h = Harness::new(ed);
    h.frame();
    h.app
        .start_sketch(crate::sketch::SketchTarget::FramePieces(wall));
    h.frame();
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("drawn on the wall's elevation");
    };
    let view = archisim_core::ViewRef::Drafting(v);
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let lines: Vec<_> = h
        .model()
        .drafts_in(view)
        .filter(|d| d.layer == layer)
        .map(|d| (d.id, d.shape.clone()))
        .collect();
    assert_eq!(lines.len(), 1);
    // Seen from outside: the wall's start on the right.
    let archisim_core::Shape::Line { a, .. } = &lines[0].1 else {
        panic!("a line");
    };
    assert!((a.x - 6.0).abs() < 1e-9, "{a:?}");
    // The frame in grey, to put them against.
    let grey = h
        .model()
        .draw_layer_by_name(super::sketch_ui::SKETCH_REFERENCE_LAYER)
        .unwrap()
        .id;
    assert!(
        h.model()
            .drafts_in(view)
            .filter(|d| d.layer == grey)
            .count()
            > 10
    );
    if let Ok(dir) = std::env::var("ARCHISIM_PIEZAS_ALZADO_OUT") {
        let svg = archisim_plan::drafting_views::render_drafting_view(
            h.model(),
            v,
            &archisim_plan::PlanOptions {
                scale: 50.0,
                ..Default::default()
            },
        );
        std::fs::write(std::path::Path::new(&dir).join("piezas-alzado.svg"), svg).unwrap();
    }
    // The plate moved up and along; a new line for a stud.
    h.app
        .ed
        .transact("Mover", |m| {
            m.remove_draft(lines[0].0)?;
            for (a, b) in [(p(4.0, 1.4), p(3.4, 1.4)), (p(1.0, 0.2), p(1.0, 2.0))] {
                m.add_draft(archisim_core::NewDraft::new(
                    view,
                    layer,
                    archisim_core::Shape::Line { a, b },
                ))?;
            }
            Ok(())
        })
        .unwrap();
    h.frame();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Piezas sueltas del entramado"));
    let e = h.model().frame_edits(wall).unwrap().clone();
    assert_eq!(e.pieces.len(), 2, "{e:?}");
    let plate = e
        .pieces
        .iter()
        .find(|q| q.kind == archisim_core::LooseKind::Plate)
        .unwrap();
    assert!(
        (plate.from.0.min(plate.to.0) - 4.0).abs() < 1e-9,
        "{plate:?}"
    );
    assert!((plate.from.1 - 1.4).abs() < 1e-9);
    let stud = e
        .pieces
        .iter()
        .find(|q| q.kind == archisim_core::LooseKind::Stud)
        .unwrap();
    assert!((stud.from.0 - 7.0).abs() < 1e-9, "{stud:?}");
    // In one step: undone, the plate is back where it was.
    h.app.ed.undo();
    let e = h.model().frame_edits(wall).unwrap();
    assert_eq!(e.pieces.len(), 1);
    assert!((e.pieces[0].from.0 - 2.0).abs() < 1e-9);
}

/// The whole frame of a wall drawn face to face: every member a line on
/// its elevation; taking two away and adding a diagonal makes the wall's
/// frame what was drawn, and «Volver al entramado del tipo» lays it out
/// again.
#[test]
fn a_frame_is_drawn_face_to_face() {
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wall_type = ed.model().wall_types().next().unwrap().id;
    let wall = ed
        .transact("Muro", |m| {
            archisim_library::frame_material(m, archisim_core::FrameMaterial::Steel);
            let mut f = archisim_core::Framing::steel();
            f.layout.bracing = archisim_core::Bracing::Corners;
            m.set_type_framing(wall_type.0, Some(f))?;
            m.add_wall(archisim_core::NewWall {
                wall_type,
                level,
                start: Point2::new(0.0, 0.0),
                end: Point2::new(6.0, 0.0),
                reference: archisim_core::ReferenceLine::Center,
                height: 2.7,
                base_offset: 0.0,
                bulge: 0.0,
                top: archisim_core::WallTop::Unconnected,
            })
        })
        .unwrap();
    let laid_out = archisim_geom::framing::wall_members(h_model(&ed), wall).len();
    let mut h = Harness::new(ed);
    h.frame();
    h.app.start_sketch(crate::sketch::SketchTarget::Frame(wall));
    h.frame();
    let ViewMode::Drafting(v) = h.app.mode else {
        panic!("drawn on the wall's elevation");
    };
    let view = archisim_core::ViewRef::Drafting(v);
    let layer = h.model().draw_layer_by_name("Boceto").unwrap().id;
    let lines: Vec<_> = h
        .model()
        .drafts_in(view)
        .filter(|d| d.layer == layer)
        .map(|d| d.id)
        .collect();
    assert_eq!(lines.len(), laid_out, "every member a line");
    h.app
        .ed
        .transact("Editar", |m| {
            m.remove_draft(lines[0])?;
            m.remove_draft(lines[1])?;
            m.add_draft(archisim_core::NewDraft::new(
                view,
                layer,
                archisim_core::Shape::Line {
                    a: p(1.0, 0.05),
                    b: p(2.0, 2.6),
                },
            ))?;
            Ok(())
        })
        .unwrap();
    h.frame();
    h.key(Key::Enter);
    assert!(
        h.app.sketch.is_none(),
        "{:?}",
        h.app.message.as_ref().map(|m| &m.text)
    );
    assert_eq!(h.app.ed.undo_label(), Some("Entramado dibujado a mano"));
    let e = h.model().frame_edits(wall).unwrap().clone();
    assert!(e.own);
    assert_eq!(e.pieces.len(), laid_out - 1);
    let members = archisim_geom::framing::wall_members(h.model(), wall);
    assert_eq!(members.len(), laid_out - 1, "the frame is what was drawn");
    assert!(members
        .iter()
        .any(|x| x.role == archisim_geom::framing::Role::Diagonal));
    // Back to the type's.
    h.app
        .ed
        .transact("Volver", |m| {
            m.set_frame_edits(wall, archisim_core::FrameEdits::default())
        })
        .unwrap();
    assert_eq!(
        archisim_geom::framing::wall_members(h.model(), wall).len(),
        laid_out
    );
}

fn h_model(ed: &Editor) -> &archisim_core::Model {
    ed.model()
}

#[test]
fn a_recent_project_opened_from_the_start_screen_is_drawn() {
    let dir = std::env::temp_dir().join(format!("archisim-recent-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // One project by the origin, another far from it.
    let mut first = Harness::new(Editor::new_project());
    draw_outline(&mut first);
    let near = dir.join("cerca.archisim");
    first.app.ed.save(Some(&near)).unwrap();
    let mut ed = Editor::new_project();
    let level = ed.level;
    let wall_type = ed.model().wall_types().next().unwrap().id;
    ed.transact("Muro", |m| {
        m.add_wall(archisim_core::NewWall {
            wall_type,
            level,
            start: Point2::new(200.0, 300.0),
            end: Point2::new(212.0, 300.0),
            reference: archisim_core::ReferenceLine::Center,
            height: 2.7,
            base_offset: 0.0,
            bulge: 0.0,
            top: archisim_core::WallTop::Unconnected,
        })
    })
    .unwrap();
    let far = dir.join("lejos.archisim");
    ed.save(Some(&far)).unwrap();
    // The first open, then the start screen, and the second from there.
    let mut h = Harness::new(Editor::open(&near).unwrap());
    for _ in 0..3 {
        h.frame();
    }
    // What the threads that draw are given (the model by revision).
    let before = h.app.shared_model();
    assert_eq!(before.walls().count(), 4);
    h.app.start.open = true;
    h.frame();
    h.app.open_recent(&far);
    for _ in 0..3 {
        h.frame();
    }
    assert!(!h.app.start.open);
    // Not the other project's drawing: they never share a revision.
    assert_eq!(
        h.app.shared_model().walls().count(),
        1,
        "the project opened"
    );
    let c = h.app.view.center;
    assert!(
        (c.x - 206.0).abs() < 5.0 && (c.y - 300.0).abs() < 5.0,
        "the view is on the project opened: {:?}",
        h.app.view
    );
    // Both are open, and the start screen lists them.
    let open = h.app.open_projects();
    assert_eq!(open.len(), 2);
    assert!(open[1].here);
    // Opening one that is open shows it, not a second copy.
    h.app.start.open = true;
    h.app.open_recent(&near);
    h.frame();
    assert!(!h.app.start.open);
    assert_eq!(h.app.open_projects().len(), 2);
    assert_eq!(h.app.ed.model().walls().count(), 4);
    assert_eq!(h.app.shared_model().walls().count(), 4);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_empty_new_project_is_not_listed_as_open() {
    let mut h = Harness::new(Editor::new_project());
    h.frame();
    assert!(h.app.open_projects().is_empty());
}

/// Each wall is its own, as in Revit: pulling the end of one leaves the
/// wall joined to it where it was; the «T» beyond the end lets it join or
/// stay free.
#[test]
fn a_wall_end_moves_alone_and_its_join_is_switched_by_its_t() {
    let mut h = Harness::new(Editor::new_project());
    let lvl = h.app.ed.level;
    let t = h.model().wall_types().next().unwrap().id;
    let add = |h: &mut Harness, a: Point2, b: Point2| {
        h.app
            .ed
            .transact("Muro", |m| {
                m.add_wall(archisim_core::NewWall {
                    wall_type: t,
                    level: lvl,
                    start: a,
                    end: b,
                    bulge: 0.0,
                    reference: archisim_core::ReferenceLine::Center,
                    height: 3.0,
                    base_offset: 0.0,
                    top: archisim_core::WallTop::Unconnected,
                })
            })
            .unwrap()
    };
    let south = add(&mut h, p(0.0, 0.0), p(6.0, 0.0));
    let east = add(&mut h, p(6.0, 0.0), p(6.0, 4.0));
    h.app.tool = Tool::Arrow;
    h.app.ed.selection = [Element::Wall(east)].into_iter().collect();
    h.frame();
    // One «T», at the corner; the north end touches nothing.
    use temp_ui::JoinState as S;
    let switch = |h: &Harness| {
        let v = h.app.join_controls(h.app.canvas);
        assert_eq!(v.len(), 1, "{v:?}");
        v[0]
    };
    let t = switch(&h);
    assert!(t.start && t.state == S::Mitre, "{t:?}");
    // Round the corner joins: this one passes, the other, none, mitre.
    h.click_screen(t.at);
    assert_eq!(switch(&h).state, S::Passes);
    assert!(h.model().wall(east).unwrap().through[0]);
    assert_eq!(h.app.ed.undo_label(), Some("A tope: pasa este muro"));
    h.click_screen(t.at);
    assert_eq!(switch(&h).state, S::OtherPasses);
    assert!(h.model().wall(south).unwrap().through[1]);
    assert!(!h.model().wall(east).unwrap().through[0]);
    h.click_screen(t.at);
    assert_eq!(switch(&h).state, S::Free);
    assert!(!h.model().wall(east).unwrap().allow_join[0]);
    assert!(!h.model().wall(south).unwrap().through[1]);
    h.click_screen(t.at);
    assert_eq!(switch(&h).state, S::Mitre);
    assert!(h.model().wall(east).unwrap().allow_join[0]);
    // Pulling the corner end of the east wall: the south wall stays.
    h.set_modifiers(Modifiers::SHIFT);
    press_and_move(&mut h, p(6.0, 0.0), p(7.0, 0.02));
    h.type_text("1000");
    h.key(Key::Enter);
    h.button(PointerButton::Primary, false);
    h.set_modifiers(Modifiers::NONE);
    let m = h.model();
    assert!(
        m.wall(east).unwrap().start.distance(p(7.0, 0.0)) < 1e-6,
        "{:?}",
        h.app.message
    );
    assert!(m.wall(south).unwrap().end.distance(p(6.0, 0.0)) < 1e-6);
}

/// The drawing-centred interface (`docs/INTERFAZ_DIBUJO.md`, ID1 and ID2).
mod drawing_interface {
    use super::*;
    use crate::app::dock::Tray;
    use crate::app::missions_ui::marked;

    fn new_ui() -> Harness {
        let mut h = Harness::new(Editor::new_project());
        h.app.prefs.interface_classic = false;
        h.app.show_navigator = false;
        h.app.fit_requested = true;
        for _ in 0..4 {
            h.frame();
        }
        h
    }

    fn click_mark(h: &mut Harness, key: &str) {
        let r = marked(&h.ctx, key).unwrap_or_else(|| panic!("no control marked «{key}»"));
        h.click_screen(r.center());
        h.frame();
    }

    /// Aspecto: one panel under its button; what is changed there is the
    /// view's, kept with its level; Esc closes it.
    #[test]
    fn the_look_in_one_panel() {
        use crate::app::aspect_ui::Shown;
        use archisim_core::Category;
        let mut h = new_ui();
        click_mark(&mut h, "bar:Aspecto");
        let panel = marked(&h.ctx, "aspect:panel").expect("the panel opens");
        let button = marked(&h.ctx, "bar:Aspecto").unwrap();
        assert!(panel.top() > button.bottom(), "under its button");
        assert_eq!(h.app.category_shown(Category::Dimensions), Shown::Visible);
        h.app
            .set_category_shown(Category::Dimensions, Shown::Dimmed);
        h.app.set_category_shown(Category::Openings, Shown::Hidden);
        h.frame();
        h.frame();
        let level = h.app.ed.level;
        let kept = h.model().level_style(level);
        assert!(kept
            .overrides
            .get(&Category::Dimensions)
            .is_some_and(|o| o.halftone));
        assert!(kept.hidden.contains(&Category::Openings));
        // Back to visible leaves no override behind.
        h.app
            .set_category_shown(Category::Dimensions, Shown::Visible);
        assert!(!h
            .app
            .view_style
            .overrides
            .contains_key(&Category::Dimensions));
        h.key(Key::Escape);
        assert!(h.app.dock.aspect_at.is_none(), "Esc closes it");
        assert!(marked(&h.ctx, "aspect:panel").is_none());
    }

    /// A view that follows a template: the panel says so, a change goes to
    /// the template, and «Solo esta vista» lets the view go its own way.
    #[test]
    fn the_look_goes_to_the_template() {
        use crate::app::aspect_ui::Shown;
        use archisim_core::Category;
        let mut h = new_ui();
        let _ = h.app.ed.transact("Plantillas", |m| {
            archisim_library::standards::add_schemes(m);
            Ok(())
        });
        let id = h.model().view_templates().next().expect("a template").id;
        h.app.apply_template(Some(id));
        h.frame();
        click_mark(&mut h, "bar:Aspecto");
        for _ in 0..8 {
            h.frame();
        }
        assert!(
            marked(&h.ctx, "aspect:only-here").is_some(),
            "the foot names the template"
        );
        h.app
            .set_category_shown(Category::Dimensions, Shown::Hidden);
        h.frame();
        h.frame();
        let t = h.model().view_template(id).unwrap();
        assert!(
            t.style.hidden.contains(&Category::Dimensions),
            "to the template"
        );
        click_mark(&mut h, "aspect:only-here");
        h.frame();
        h.frame();
        assert_eq!(h.app.view_style.template, None);
        assert_eq!(h.model().level_style(h.app.ed.level).template, None);
        assert!(marked(&h.ctx, "aspect:only-here").is_none());
    }

    /// The drawing takes the whole window; the bars leave the middle free
    /// and the model is framed there.
    #[test]
    fn the_drawing_is_the_window() {
        let mut h = new_ui();
        let free = h.app.free_area.expect("the pieces leave a part free");
        assert_eq!(
            h.app.canvas.width(),
            SCREEN.0,
            "the plan takes the whole window"
        );
        assert!(free.width() > 600.0 && free.height() > 500.0, "{free:?}");
        assert!(h.app.dock.top_h > 20.0 && h.app.dock.dock_h > 40.0);
        let c = h.screen(p(0.0, 0.0));
        assert!(free.contains(c), "{c:?} outside {free:?}");
        // The tools are in the bar at the bottom, and draw.
        for key in [
            "dock:Elegir",
            "dock:Modificar",
            "tile:Muro",
            "bar:Aspecto",
            "bar:Planta",
        ] {
            assert!(marked(&h.ctx, key).is_some(), "{key}");
        }
        click_mark(&mut h, "tile:Muro");
        assert_eq!(h.app.tool, Tool::Wall);
        h.click_at(p(0.0, 0.0));
        h.click_at(p(6.0, 0.0));
        h.key(Key::Escape);
        assert_eq!(h.model().walls().count(), 1);
    }

    /// Choosing something adds the tier, and lights the count over
    /// Modificar, but no button of the bar moves.
    #[test]
    fn the_bar_does_not_jump() {
        let mut h = new_ui();
        let keys = ["dock:Elegir", "dock:Modificar", "tile:Muro", "tile:Local"];
        let before: Vec<Rect> = keys.iter().map(|k| marked(&h.ctx, k).unwrap()).collect();
        assert!(!h.app.dock_has_tier());
        click_mark(&mut h, "tile:Muro");
        h.click_at(p(0.0, 0.0));
        h.click_at(p(6.0, 0.0));
        h.key(Key::Escape);
        h.key(Key::Escape);
        assert_eq!(h.app.tool, Tool::Arrow);
        h.click_at(p(3.0, 0.0));
        // Not even in the frame where it is chosen.
        let first: Vec<Rect> = keys.iter().map(|k| marked(&h.ctx, k).unwrap()).collect();
        for (k, (a, b)) in keys.iter().zip(before.iter().zip(&first)) {
            assert!(
                (a.center() - b.center()).length() < 0.5,
                "{k} moved: {a:?} → {b:?}"
            );
        }
        h.frame();
        assert_eq!(h.app.ed.selection.len(), 1, "the wall is chosen");
        assert!(h.app.dock_has_tier());
        assert!(
            h.app.valid_orders() > 3,
            "the orders for a wall are counted"
        );
        h.frame();
        let after: Vec<Rect> = keys.iter().map(|k| marked(&h.ctx, k).unwrap()).collect();
        for (k, (a, b)) in keys.iter().zip(before.iter().zip(&after)) {
            assert!(
                (a.center().x - b.center().x).abs() < 0.5,
                "{k} moved: {a:?} → {b:?}"
            );
            assert!(
                (a.center().y - b.center().y).abs() < 0.5,
                "{k} moved: {a:?} → {b:?}"
            );
        }
    }

    /// Esc closes what is open over the bar first, then ends the order,
    /// then lets go of the selection.
    #[test]
    fn escape_from_the_nearest() {
        let mut h = new_ui();
        click_mark(&mut h, "tile:Muro");
        h.app.dock.tray = Some(Tray::Modify);
        h.frame();
        h.key(Key::Escape);
        assert_eq!(h.app.dock.tray, None, "the tray closes first");
        assert_eq!(h.app.tool, Tool::Wall, "the tool goes on");
        h.key(Key::Escape);
        assert_eq!(h.app.tool, Tool::Arrow, "then the tool ends");
    }

    /// Modificar: the order first. With nothing chosen the orders that pick
    /// their elements are there; the one taken stays in the group's place,
    /// and the snaps are in the tier while it asks for points.
    #[test]
    fn modify_with_the_order_first() {
        let mut h = new_ui();
        let panels = h.app.modify_tray_panels();
        let modify = panels.iter().find(|p| p.title == "Modificar").unwrap();
        for name in ["Mover", "Copiar", "Girar", "Esquina", "Recortar", "Alargar"] {
            let it = modify.items.iter().find(|i| i.name == name).unwrap();
            assert!(it.enabled, "{name} with nothing chosen");
        }
        click_mark(&mut h, "dock:Modificar");
        assert_eq!(h.app.dock.tray, Some(Tray::Modify));
        h.frame();
        // The tray as the mouse would use it: Esquina.
        let it = modify.items.iter().find(|i| i.name == "Esquina").unwrap();
        h.app.dock.last = Some((it.name.clone(), it.mark, it.act));
        h.app.dock.tray = None;
        h.app.ribbon_act(it.act);
        h.frame();
        assert_eq!(h.app.running(), Some("ESQUINA"));
        assert!(h.app.asks_for_points(), "the snaps are in the tier");
        h.key(Key::Escape);
        assert_eq!(h.app.running(), None);
        // A click on the group runs it again.
        click_mark(&mut h, "dock:Modificar");
        assert_eq!(h.app.running(), Some("ESQUINA"));
        assert_eq!(h.app.dock.tray, None);
    }

    /// The level changes in the same tab, by the arrows or RePág.
    #[test]
    fn the_level_changes_in_place() {
        let mut h = new_ui();
        let ground = h.app.ed.level;
        let above = h.app.ed.add_level("Planta primera", 3.0).unwrap();
        h.app.show_level_here(ground);
        h.frame();
        assert_eq!(h.app.ed.level, ground);
        let tabs = h.app.tabs.len();
        h.app.step_level(1);
        h.frame();
        assert_eq!(h.app.ed.level, above);
        assert_eq!(h.app.tabs.len(), tabs, "no new tab");
        h.key(Key::PageDown);
        assert_eq!(h.app.ed.level, ground);
        assert_eq!(h.app.tabs.len(), tabs);
    }

    /// Deshacer keeps its history: undoing down to a step.
    #[test]
    fn undo_down_to_a_step() {
        let mut h = new_ui();
        click_mark(&mut h, "tile:Muro");
        h.click_at(p(0.0, 0.0));
        h.click_at(p(4.0, 0.0));
        h.click_at(p(4.0, 4.0));
        h.key(Key::Escape);
        h.key(Key::Escape);
        assert_eq!(h.model().walls().count(), 2);
        assert!(h.app.ed.undo_history().len() >= 2);
        h.app.dock.history = true;
        h.frame();
        assert!(h.app.dock.history);
        h.key(Key::Escape);
        assert!(!h.app.dock.history, "Esc closes the history");
    }

    /// ID3: Vistas, Recursos and Capas open as a panel against the rail,
    /// one at a time, and the drawing is framed in what is left.
    #[test]
    fn the_rail_opens_its_panels() {
        let mut h = new_ui();
        let before = h.app.free_area.unwrap();
        click_mark(&mut h, "rail:Vistas");
        h.frame();
        assert_eq!(
            h.app.dock.rail_panel,
            Some(crate::app::inspector::RailPanel::Views)
        );
        let after = h.app.free_area.unwrap();
        assert!(
            after.left() > before.left() + 200.0,
            "{before:?} → {after:?}"
        );
        click_mark(&mut h, "rail:Capas");
        assert_eq!(
            h.app.dock.rail_panel,
            Some(crate::app::inspector::RailPanel::Layers)
        );
        click_mark(&mut h, "rail:Capas");
        h.frame();
        assert_eq!(h.app.dock.rail_panel, None);
        assert!((h.app.free_area.unwrap().left() - before.left()).abs() < 1.0);
    }

    /// ID4: loose, the inspector comes up beside what is chosen, without
    /// covering it, and goes when nothing is; pinned, it takes the right
    /// side and shows the view.
    #[test]
    fn the_inspector_comes_and_goes() {
        let mut h = new_ui();
        assert!(!h.app.prefs.inspector_pinned);
        assert!(
            marked(&h.ctx, "inspector").is_none(),
            "nothing chosen, no inspector"
        );
        click_mark(&mut h, "tile:Muro");
        h.click_at(p(0.0, 0.0));
        h.click_at(p(3.0, 0.0));
        h.key(Key::Escape);
        h.key(Key::Escape);
        h.click_at(p(1.5, 0.0));
        h.frame();
        h.frame();
        assert_eq!(h.app.ed.selection.len(), 1);
        let ins = marked(&h.ctx, "inspector").expect("the inspector is shown");
        let wall = h.app.selection_on_screen().unwrap();
        assert!(!ins.intersects(wall), "beside the wall: {ins:?} {wall:?}");
        h.key(Key::Escape);
        h.frame();
        assert!(h.app.ed.selection.is_empty());
        assert!(
            marked(&h.ctx, "inspector").is_none(),
            "gone with the selection"
        );
        // Pinned: on the right, the drawing framed in what is left.
        let before = h.app.free_area.unwrap();
        h.app.set_inspector_pinned(true);
        h.frame();
        h.frame();
        let ins = marked(&h.ctx, "inspector").expect("pinned, with the view");
        assert!(ins.right() > SCREEN.0 - 30.0);
        assert!(h.app.free_area.unwrap().right() < before.right() - 200.0);
        h.app.prefs.inspector_pinned = false;
    }

    /// ID5: a section beside the plan; a click in it to work there, the
    /// plan going beside; closing it.
    #[test]
    fn a_section_beside_the_plan() {
        let mut h = new_ui();
        let sec = h
            .app
            .ed
            .add_section(Point2::new(-1.0, 2.0), Point2::new(8.0, 2.0), 6.0)
            .unwrap();
        h.frame();
        let plan_tab = h.app.active_tab;
        h.app.open_beside(TabKind::Section(sec));
        for _ in 0..4 {
            h.frame();
        }
        assert_eq!(h.app.active_tab, plan_tab, "the plan is still worked in");
        assert!(h.app.split.is_some());
        let beside = marked(&h.ctx, "split:beside").expect("the section is shown beside");
        assert!(beside.left() > SCREEN.0 / 3.0, "on the right: {beside:?}");
        assert!(
            h.app.canvas.right() <= beside.left() + 1.0,
            "the plan on the left"
        );
        // A click in the section: work there, the plan beside.
        h.click_screen(beside.center());
        h.frame();
        assert_eq!(h.app.mode, ViewMode::Section);
        assert_eq!(h.app.split.as_ref().map(|s| s.tab), Some(plan_tab));
        let beside = marked(&h.ctx, "split:beside").unwrap();
        assert!(
            beside.right() < SCREEN.0 / 2.0 + 50.0,
            "the plan beside, on the left: {beside:?}"
        );
        h.app.close_beside();
        h.frame();
        assert!(h.app.split.is_none());
        assert!(marked(&h.ctx, "split:beside").is_none());
    }

    /// ID5: on a sheet, the bar has «Vista», whose tray puts a view in the
    /// middle of the sheet.
    #[test]
    fn a_view_from_the_bar_onto_a_sheet() {
        let mut h = new_ui();
        let sec = h
            .app
            .ed
            .add_section(Point2::new(-1.0, 2.0), Point2::new(8.0, 2.0), 6.0)
            .unwrap();
        h.app.new_sheet();
        for _ in 0..3 {
            h.frame();
        }
        let ViewMode::Sheet(sheet) = h.app.mode else {
            panic!("a sheet is open");
        };
        click_mark(&mut h, "dock:Vista");
        assert_eq!(h.app.dock.tray, Some(Tray::Views));
        h.app
            .place_on_sheet_centre(crate::app::sheet_drop::Drop::Section(sec), "Sección A");
        h.frame();
        assert_eq!(h.model().viewports_on(sheet).count(), 1);
    }
}
