//! Several projects at once (W9, `docs/WORKFEEL.md` §18): every project
//! opened stays open in a tab of the top bar with its views as they were,
//! and what is copied in one is pasted in another with its types and
//! materials ([`archisim_core::Model::clip_of`], `paste_clip`).

use std::collections::BTreeSet;

use eframe::egui::{self, Sense, Stroke, Ui, Vec2};

use archisim_core::{
    BeamId, BoxId, CeilingId, ColumnId, CurtainWallId, FootingId, Model, ObjectId, OpeningId,
    Point2, RailingId, RoofId, RoomId, SlabId, StairId, WallId,
};

use super::tabs::ViewTab;
use super::{theme, ArchiSimApp, Pending, ViewMode};
use crate::editor::Editor;
use crate::pick::Element;
use crate::view::View;

/// A project open but not shown: its editor and how its window was.
pub struct Parked {
    pub ed: Editor,
    pub serial: u64,
    pub tabs: Vec<ViewTab>,
    pub active_tab: usize,
    pub last_plan_tab: usize,
    pub mode: ViewMode,
    pub plan_scale: f64,
    pub cut_plane: f64,
    pub view: View,
    /// Its shared folder, if it is a project in team (it stays shared
    /// while another is shown, and takes what came in when it is back).
    pub team: Option<crate::team::Team>,
}

/// A project open, as the start screen lists it.
pub struct OpenProject {
    pub name: String,
    pub path: Option<std::path::PathBuf>,
    pub modified: bool,
    /// The one in the window.
    pub here: bool,
}

/// The element ids a copy to another project can take.
pub fn raw_id(e: &Element) -> Option<u64> {
    Some(match *e {
        Element::Wall(id) => id.0,
        Element::Opening(id) => id.0,
        Element::Slab(id) => id.0,
        Element::Ceiling(id) => id.0,
        Element::Column(id) => id.0,
        Element::Beam(id) => id.0,
        Element::Object(id) => id.0,
        Element::Room(id) => id.0,
        Element::Stair(id) => id.0,
        Element::Railing(id) => id.0,
        Element::CurtainWall(id) => id.0,
        Element::Roof(id) => id.0,
        Element::Footing(id) => id.0,
        Element::Box(id) => id.0,
        _ => return None,
    })
}

/// The element ids of what goes to another project without its types: the
/// 2D drawn on a plan, dimensions, services and urban elements
/// ([`archisim_core::Model::paste_loose`]).
pub fn loose_id(e: &Element) -> Option<u64> {
    Some(match *e {
        Element::Draft(id) => id.0,
        Element::Dimension(id) => id.0,
        Element::Run(id) => id.0,
        Element::Device(id) => id.0,
        Element::Plot(id) => id.0,
        Element::Road(id) => id.0,
        Element::Roundabout(id) => id.0,
        Element::Marking(id) => id.0,
        Element::Surface(id) => id.0,
        _ => return None,
    })
}

/// The element of `model` with the id `id`, of the kinds [`loose_id`]
/// takes.
pub fn loose_of(model: &Model, id: u64) -> Option<Element> {
    use archisim_core::{
        DeviceId, DimensionId, DraftId, MarkingId, PlotId, RoadId, RoundaboutId, RunId, SurfaceId,
    };
    if model.draft(DraftId(id)).is_some() {
        Some(Element::Draft(DraftId(id)))
    } else if model.dimension(DimensionId(id)).is_some() {
        Some(Element::Dimension(DimensionId(id)))
    } else if model.run(RunId(id)).is_some() {
        Some(Element::Run(RunId(id)))
    } else if model.device(DeviceId(id)).is_some() {
        Some(Element::Device(DeviceId(id)))
    } else if model.plot(PlotId(id)).is_some() {
        Some(Element::Plot(PlotId(id)))
    } else if model.road(RoadId(id)).is_some() {
        Some(Element::Road(RoadId(id)))
    } else if model.roundabout(RoundaboutId(id)).is_some() {
        Some(Element::Roundabout(RoundaboutId(id)))
    } else if model.marking(MarkingId(id)).is_some() {
        Some(Element::Marking(MarkingId(id)))
    } else if model.surface(SurfaceId(id)).is_some() {
        Some(Element::Surface(SurfaceId(id)))
    } else {
        None
    }
}

/// The element of `model` with the id `id`, of the kinds [`raw_id`] takes.
pub fn element_of(model: &Model, id: u64) -> Option<Element> {
    if model.wall(WallId(id)).is_some() {
        Some(Element::Wall(WallId(id)))
    } else if model.opening(OpeningId(id)).is_some() {
        Some(Element::Opening(OpeningId(id)))
    } else if model.slab(SlabId(id)).is_some() {
        Some(Element::Slab(SlabId(id)))
    } else if model.ceiling(CeilingId(id)).is_some() {
        Some(Element::Ceiling(CeilingId(id)))
    } else if model.column(ColumnId(id)).is_some() {
        Some(Element::Column(ColumnId(id)))
    } else if model.beam(BeamId(id)).is_some() {
        Some(Element::Beam(BeamId(id)))
    } else if model.object(ObjectId(id)).is_some() {
        Some(Element::Object(ObjectId(id)))
    } else if model.room(RoomId(id)).is_some() {
        Some(Element::Room(RoomId(id)))
    } else if model.stair(StairId(id)).is_some() {
        Some(Element::Stair(StairId(id)))
    } else if model.railing(RailingId(id)).is_some() {
        Some(Element::Railing(RailingId(id)))
    } else if model.curtain_wall(CurtainWallId(id)).is_some() {
        Some(Element::CurtainWall(CurtainWallId(id)))
    } else if model.roof(RoofId(id)).is_some() {
        Some(Element::Roof(RoofId(id)))
    } else if model.footing(FootingId(id)).is_some() {
        Some(Element::Footing(FootingId(id)))
    } else if model.modular_box(BoxId(id)).is_some() {
        Some(Element::Box(BoxId(id)))
    } else {
        None
    }
}

impl ArchiSimApp {
    /// Whether the project shown is worth keeping open when another one
    /// is opened: it has changes, a file, came from one or is in team.
    pub(super) fn project_worth_keeping(&self) -> bool {
        self.ed.is_modified()
            || self.ed.path.is_some()
            || self.ed.imported_from.is_some()
            || self.team.is_some()
    }

    /// Shows `ed`, a project opened or made now: the one shown before
    /// stays open in its tab if it is worth keeping.
    pub(super) fn show_new_project(&mut self, ed: Editor) {
        let keep = self.project_worth_keeping();
        let tabs = self.tabs.clone();
        let (active, last, mode, scale, cut, view) = (
            self.active_tab,
            self.last_plan_tab,
            self.mode,
            self.plan_scale,
            self.cut_plane,
            self.view,
        );
        // Its team goes with it, if it is kept (its work saved first).
        let team = if keep && self.team.is_some() {
            self.team_closing();
            self.team.take()
        } else {
            None
        };
        let old = self.install_editor(ed);
        let here = self.project_here();
        if keep {
            let parked = Parked {
                team,
                ed: old,
                serial: self.project_serial,
                tabs,
                active_tab: active,
                last_plan_tab: last,
                mode,
                plan_scale: scale,
                cut_plane: cut,
                view,
            };
            self.projects.insert(here, Some(parked));
        }
        self.next_serial += 1;
        self.project_serial = self.next_serial;
    }

    /// The projects open, in the order of their tabs: the name, the file
    /// and whether it has changes, with the one shown among them. Nothing
    /// when only an empty project is in the window.
    pub(super) fn open_projects(&self) -> Vec<OpenProject> {
        let one = |ed: &Editor, here: bool| OpenProject {
            name: ed.model().project_name.clone(),
            path: ed.path.clone().or_else(|| ed.imported_from.clone()),
            modified: ed.is_modified(),
            here,
        };
        if self.projects.len() <= 1 {
            return if self.project_worth_keeping() {
                vec![one(&self.ed, true)]
            } else {
                Vec::new()
            };
        }
        self.projects
            .iter()
            .map(|slot| match slot {
                Some(q) => one(&q.ed, false),
                None => one(&self.ed, true),
            })
            .collect()
    }

    /// Where the project shown is among the open ones.
    pub(super) fn project_here(&self) -> usize {
        self.projects
            .iter()
            .position(Option::is_none)
            .unwrap_or_default()
    }

    /// Puts a parked project in the window: its editor and its views.
    fn bring_in(&mut self, p: Parked) -> Editor {
        let old = self.install_editor(p.ed);
        self.team = p.team;
        self.tabs = p.tabs;
        self.active_tab = p.active_tab.min(self.tabs.len().saturating_sub(1));
        self.last_plan_tab = p.last_plan_tab;
        self.mode = p.mode;
        self.plan_scale = p.plan_scale;
        self.cut_plane = p.cut_plane;
        self.view = p.view;
        self.fit_requested = false;
        self.project_serial = p.serial;
        old
    }

    /// Shows the open project `i` (in the order of the tabs).
    pub(super) fn switch_project(&mut self, i: usize) {
        let here = self.project_here();
        if i == here || i >= self.projects.len() {
            return;
        }
        let Some(p) = self.projects[i].take() else {
            return;
        };
        // The one shown keeps its views for when it comes back.
        let (tabs, active, last, mode, scale, cut, view, serial) = (
            std::mem::take(&mut self.tabs),
            self.active_tab,
            self.last_plan_tab,
            self.mode,
            self.plan_scale,
            self.cut_plane,
            self.view,
            self.project_serial,
        );
        let name = p.ed.model().project_name.clone();
        if self.team.is_some() {
            self.team_closing();
        }
        let team = self.team.take();
        let old = self.bring_in(p);
        self.projects[here] = Some(Parked {
            team,
            ed: old,
            serial,
            tabs,
            active_tab: active,
            last_plan_tab: last,
            mode,
            plan_scale: scale,
            cut_plane: cut,
            view,
        });
        self.say(format!("Proyecto «{name}»."));
    }

    /// Closes the project shown, without asking (the caller has): the
    /// one beside it is shown, or a new one if it was the last.
    pub(super) fn close_project_now(&mut self) {
        let here = self.project_here();
        if self.projects.len() <= 1 {
            self.install_editor(Editor::new_project());
            self.next_serial += 1;
            self.project_serial = self.next_serial;
            return;
        }
        self.projects.remove(here);
        let next = here.min(self.projects.len() - 1);
        if let Some(p) = self.projects[next].take() {
            self.bring_in(p);
        }
    }

    /// Closes the open project `i`, asking first if it has changes.
    pub(super) fn close_project(&mut self, i: usize) {
        if i != self.project_here() {
            self.switch_project(i);
        }
        if self.ed.is_modified() {
            self.pending = Some(Pending::CloseProject);
        } else {
            self.close_project_now();
        }
    }

    /// On quitting: the next open project with changes is shown and asks;
    /// returns whether there was one.
    pub(super) fn next_unsaved_project(&mut self) -> bool {
        let Some(i) = self
            .projects
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.ed.is_modified()))
        else {
            return false;
        };
        // The one shown is settled (saved or let go): it leaves.
        let p = self.projects[i].take().expect("checked");
        let here = self.project_here();
        self.projects.remove(here);
        self.bring_in(p);
        true
    }

    /// On quitting: the work of the projects in team that are not shown is
    /// left in their folders.
    pub(super) fn park_teams_closing(&mut self) {
        for p in self.projects.iter_mut().flatten() {
            if let Some(team) = p.team.as_mut() {
                if team.session.save_work(p.ed.model()).is_ok() {
                    p.ed.mark_saved();
                }
                let _ = team.session.touch(None, None, false);
            }
        }
    }

    /// Whether any open project, shown or not, has changes.
    pub(super) fn any_project_modified(&self) -> bool {
        self.ed.is_modified() || self.projects.iter().flatten().any(|p| p.ed.is_modified())
    }

    /// Pastes what was copied in another open project: its types and
    /// materials come with it; it lands where it was, or with its middle at
    /// `at`, on the level shown.
    pub(super) fn paste_from_other(
        &mut self,
        c: super::context_menu::Clipboard,
        at: Option<Point2>,
    ) {
        let Some(src) = self
            .projects
            .iter()
            .flatten()
            .find(|p| p.serial == c.project)
        else {
            self.clipboard = None;
            self.complain("El proyecto de donde se copió ya está cerrado.");
            return;
        };
        let ids: BTreeSet<u64> = c.items.iter().filter_map(raw_id).collect();
        let loose: BTreeSet<u64> = c.items.iter().filter_map(loose_id).collect();
        let left = c.items.len() - ids.len() - loose.len();
        let clip = if ids.is_empty() {
            None
        } else {
            match src.ed.model().clip_of(&ids) {
                Ok(c) => Some(c),
                Err(_) => {
                    self.complain(
                        "Lo copiado no puede ir a otro proyecto: copia muros, puertas, ventanas, forjados, techos, pilares, vigas, objetos, locales, escaleras, barandillas, muros cortina, cubiertas, zapatas, cajas, dibujo 2D, cotas, instalaciones o elementos de urbanismo.",
                    );
                    return;
                }
            }
        };
        if clip.is_none() && loose.is_empty() {
            self.complain("Eso no se puede llevar a otro proyecto.");
            return;
        }
        let from = src.ed.model().project_name.clone();
        let source = src.ed.model().clone();
        let shift = at.map_or(Point2::new(0.0, 0.0), |p| {
            Point2::new(p.x - c.base.x, p.y - c.base.y)
        });
        let level = self.ed.level;
        // The levels of the other project, from the lowest of what was
        // copied, go on this one's from the level shown up.
        let by_height = |m: &Model| {
            let mut l: Vec<(f64, archisim_core::LevelId)> =
                m.levels().iter().map(|l| (l.elevation, l.id)).collect();
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            l.into_iter().map(|l| l.1).collect::<Vec<_>>()
        };
        let theirs = by_height(&source);
        let ours = by_height(self.ed.model());
        let lowest = c
            .items
            .iter()
            .filter_map(|e| element_level(&source, e))
            .filter_map(|l| theirs.iter().position(|x| *x == l))
            .min()
            .unwrap_or(0);
        let here = ours.iter().position(|x| *x == level).unwrap_or(0);
        let level_of = move |l: archisim_core::LevelId| {
            let k = theirs.iter().position(|x| *x == l)?;
            let i = (here + k.saturating_sub(lowest)).min(ours.len().saturating_sub(1));
            ours.get(i).copied()
        };
        let res = self.ed.transact("Pegar de otro proyecto", |m| {
            let mut added = match &clip {
                Some(clip) => m.paste_clip(clip, level, shift)?,
                None => BTreeSet::new(),
            };
            let new = m.paste_loose(&source, &loose, &level_of);
            if !new.is_empty() && (shift.x.abs() > 1e-12 || shift.y.abs() > 1e-12) {
                let sel: BTreeSet<Element> = new.iter().filter_map(|id| loose_of(m, *id)).collect();
                crate::xform::transform(
                    m,
                    &sel,
                    &archisim_draft::transform::Transform::translate(shift),
                    false,
                )?;
            }
            added.extend(new);
            Ok(added)
        });
        match res {
            Ok(added) => {
                let m = self.ed.model();
                self.ed.selection = added
                    .iter()
                    .filter_map(|id| element_of(m, *id).or_else(|| loose_of(m, *id)))
                    .collect();
                let n = self.ed.selection.len();
                let mut say = format!("Pegado de «{from}» ({n}), con sus tipos y materiales.");
                if left > 0 {
                    say.push_str(&format!(
                        " {left} no se pueden llevar a otro proyecto (planos, vistas, terreno…)."
                    ));
                }
                self.say(say);
            }
            Err(e) => self.complain(format!("No se puede pegar: {e}.")),
        }
    }

    /// The open projects as tabs in the top bar, when there is more than
    /// one: its name, a dot if it has changes, and × to close it.
    pub(super) fn project_tabs(&mut self, ui: &mut Ui) {
        let p = theme::Palette::current(ui.ctx());
        let here = self.project_here();
        let mut names: Vec<(String, bool)> = Vec::new();
        for slot in &self.projects {
            match slot {
                Some(q) => names.push((q.ed.model().project_name.clone(), q.ed.is_modified())),
                None => names.push((self.ed.model().project_name.clone(), self.ed.is_modified())),
            }
        }
        let mut go = None;
        let mut close = None;
        for (i, (name, modified)) in names.iter().enumerate() {
            let on = i == here;
            let text = format!("{}{}", if *modified { "● " } else { "" }, name);
            let font = if on {
                super::widgets::strong_font(12.5)
            } else {
                egui::FontId::proportional(12.5)
            };
            let galley = ui.painter().layout_no_wrap(text, font, p.text);
            let w = galley.size().x.min(180.0) + 34.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
            if on {
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(8), p.raised);
                ui.painter().rect_stroke(
                    rect,
                    egui::CornerRadius::same(8),
                    Stroke::new(1.0, p.line),
                    egui::StrokeKind::Inside,
                );
            } else if resp.hovered() {
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(8), p.accent_soft);
            }
            let clip = egui::Rect::from_min_max(rect.min, rect.max - Vec2::new(22.0, 0.0));
            ui.painter()
                .with_clip_rect(clip)
                .galley_with_override_text_color(
                    rect.left_center() + Vec2::new(10.0, -galley.size().y / 2.0),
                    galley,
                    if on { p.text } else { p.muted },
                );
            let x = egui::Rect::from_center_size(
                rect.right_center() - Vec2::new(13.0, 0.0),
                Vec2::splat(16.0),
            );
            let rx = ui.interact(
                x,
                ui.make_persistent_id(("close-project", i)),
                Sense::click(),
            );
            let ink = if rx.hovered() { p.text } else { p.faint };
            let c = x.center();
            for (a, b) in [(-3.5, 3.5), (3.5, -3.5)] {
                ui.painter().line_segment(
                    [c + Vec2::new(-3.5, a), c + Vec2::new(3.5, b)],
                    Stroke::new(1.2, ink),
                );
            }
            if rx.on_hover_text("Cerrar este proyecto").clicked() {
                close = Some(i);
            } else if resp
                .on_hover_text(if on {
                    "El proyecto que ves"
                } else {
                    "Ver este proyecto: lo copiado en uno se pega en otro con sus tipos"
                })
                .clicked()
            {
                go = Some(i);
            }
        }
        if let Some(i) = close {
            self.close_project(i);
        } else if let Some(i) = go {
            self.switch_project(i);
        }
    }
}

/// The level an element copied stands on (for where it lands).
fn element_level(m: &Model, e: &Element) -> Option<archisim_core::LevelId> {
    Some(match *e {
        Element::Wall(id) => m.wall(id)?.level,
        Element::Slab(id) => m.slab(id)?.level,
        Element::Ceiling(id) => m.ceiling(id)?.level,
        Element::Column(id) => m.column(id)?.level,
        Element::Beam(id) => m.beam(id)?.level,
        Element::Object(id) => m.object(id)?.level,
        Element::Room(id) => m.room(id)?.level,
        Element::Stair(id) => m.stair(id)?.level,
        Element::Railing(id) => m.railing(id)?.level,
        Element::CurtainWall(id) => m.curtain_wall(id)?.level,
        Element::Roof(id) => m.roof(id)?.level,
        Element::Footing(id) => m.footing(id)?.level,
        Element::Box(id) => m.modular_box(id)?.level,
        Element::Opening(id) => m.wall(m.opening(id)?.wall)?.level,
        Element::Draft(id) => match m.draft(id)?.view {
            archisim_core::ViewRef::Level(l) => l,
            _ => return None,
        },
        Element::Dimension(id) => m.dimension(id)?.level,
        Element::Run(id) => m.run(id)?.level,
        Element::Device(id) => m.device(id)?.level,
        Element::Plot(id) => m.plot(id)?.level,
        Element::Road(id) => m.road(id)?.level,
        Element::Roundabout(id) => m.roundabout(id)?.level,
        Element::Marking(id) => m.marking(id)?.level,
        Element::Surface(id) => m.surface(id)?.level,
        _ => return None,
    })
}
