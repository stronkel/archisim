//! Copying between projects (W9, `docs/WORKFEEL.md` §18): what is chosen
//! in one project as a project of its own ([`Model::clip_of`]), and that
//! project pasted into another ([`Model::paste_clip`]). The pasted
//! elements bring their types and materials: where the other project
//! already has one with the same `GlobalId` or name it is used, if not it
//! is added. They get new ids and new `GlobalId`s, as any copy. Under the
//! hood a paste is a copy of a module that is placed and at once taken
//! apart, so it goes through the same code as the modules.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::*;

impl Model {
    /// A project with only the elements `ids` of this one (and the doors
    /// and windows of the walls kept), with its types and materials, the
    /// unused ones left out, and the levels from the lowest to the highest
    /// that holds them: what is copied to another project.
    pub fn clip_of(&self, ids: &BTreeSet<u64>) -> Result<Model, ModelError> {
        let mut parts = self.to_parts();
        let keep = |id: u64| ids.contains(&id);
        parts.walls.retain(|w| keep(w.id.0));
        let walls: BTreeSet<u64> = parts.walls.iter().map(|w| w.id.0).collect();
        parts.openings.retain(|o| walls.contains(&o.wall.0));
        parts.slabs.retain(|s| keep(s.id.0));
        parts.ceilings.retain(|s| keep(s.id.0));
        parts.columns.retain(|s| keep(s.id.0));
        parts.beams.retain(|s| keep(s.id.0));
        parts.objects.retain(|s| keep(s.id.0));
        parts.rooms.retain(|r| keep(r.id.0));
        parts.stairs.retain(|s| keep(s.id.0));
        parts.railings.retain(|s| keep(s.id.0));
        parts.curtain_walls.retain(|s| keep(s.id.0));
        parts.roofs.retain(|s| keep(s.id.0));
        parts.footings.retain(|s| keep(s.id.0));
        parts.boxes.retain(|s| keep(s.id.0));
        for r in &mut parts.rooms {
            r.bounded = false;
        }
        // The levels they are on, and those between.
        let used: BTreeSet<LevelId> = parts
            .walls
            .iter()
            .map(|w| w.level)
            .chain(parts.slabs.iter().map(|s| s.level))
            .chain(parts.ceilings.iter().map(|s| s.level))
            .chain(parts.columns.iter().map(|s| s.level))
            .chain(parts.beams.iter().map(|s| s.level))
            .chain(parts.objects.iter().map(|s| s.level))
            .chain(parts.rooms.iter().map(|s| s.level))
            .chain(parts.stairs.iter().map(|s| s.level))
            .chain(parts.railings.iter().map(|s| s.level))
            .chain(parts.curtain_walls.iter().map(|s| s.level))
            .chain(parts.roofs.iter().map(|s| s.level))
            .chain(parts.footings.iter().map(|s| s.level))
            .chain(parts.boxes.iter().map(|s| s.level))
            .collect();
        if used.is_empty() {
            return Err(ModelError::InvalidShape(
                "nothing that can go to another project is chosen",
            ));
        }
        let height = |l: &LevelId| self.levels.get(l).map_or(0.0, |l| l.elevation);
        let lo = used.iter().map(height).fold(f64::INFINITY, f64::min);
        let hi = used.iter().map(height).fold(f64::NEG_INFINITY, f64::max);
        parts
            .levels
            .retain(|l| l.elevation >= lo - 1e-9 && l.elevation <= hi + 1e-9);
        let levels: BTreeSet<LevelId> = parts.levels.iter().map(|l| l.id).collect();
        for w in &mut parts.walls {
            if let WallTop::Level { level, .. } = w.top {
                if !levels.contains(&level) {
                    w.top = WallTop::Unconnected;
                }
            }
        }
        for c in &mut parts.columns {
            if let WallTop::Level { level, .. } = c.top {
                if !levels.contains(&level) {
                    c.top = WallTop::Unconnected;
                }
            }
        }
        // Everything else stays in its project.
        parts.dimensions.clear();
        parts.elevation_marks.clear();
        parts.sections.clear();
        parts.grids.clear();
        parts.wall_roofs.clear();
        parts.terrains.clear();
        parts.module_sources.clear();
        parts.modules.clear();
        parts.masses.clear();
        parts.edges.clear();
        parts.paint_zones.clear();
        parts.face_zones.clear();
        parts.plan_views.clear();
        parts.level_styles.clear();
        parts.ref_planes.clear();
        parts.cameras.clear();
        parts.plots.clear();
        parts.roads.clear();
        parts.roundabouts.clear();
        parts.markings.clear();
        parts.decals.clear();
        parts.plantings.clear();
        parts.pools.clear();
        parts.elevators.clear();
        parts.runs.clear();
        parts.devices.clear();
        parts.drafts.clear();
        parts.sheets.clear();
        parts.draft_views.clear();
        parts.tags.clear();
        parts.viewports.clear();
        parts.tables.clear();
        parts.level_underlays.clear();
        parts.structural_loads.clear();
        parts.device_circuits.clear();
        parts.footing_offsets.clear();
        parts.footing_piles.clear();
        parts.georeference = None;
        parts.orthophoto = None;
        parts.catalogue = None;
        let kept: BTreeSet<u64> = parts
            .walls
            .iter()
            .map(|w| w.id.0)
            .chain(parts.openings.iter().map(|o| o.id.0))
            .chain(ids.iter().copied())
            .collect();
        let types: BTreeSet<u64> = self
            .wall_types
            .keys()
            .map(|k| k.0)
            .chain(self.slab_types.keys().map(|k| k.0))
            .chain(self.opening_types().map(|t| t.id.0))
            .chain(self.member_types().map(|t| t.id.0))
            .chain(self.curtain_types().map(|t| t.id.0))
            .chain(self.object_types().map(|t| t.id.0))
            .chain(self.materials().map(|t| t.id.0))
            .collect();
        let alive = |k: u64| kept.contains(&k) || types.contains(&k);
        parts.phases.retain(|(k, _)| alive(*k));
        parts.disciplines.retain(|(k, _)| alive(*k));
        parts.face_paints.retain(|(k, _, _)| alive(*k));
        parts.parameter_values.retain(|(k, _, _)| alive(*k));
        parts.reinforcements.retain(|(k, _)| alive(*k));
        parts.slab_joists.retain(|(k, _)| alive(k.0));
        parts.detail_legends.retain(|(k, _)| alive(*k));
        let mut clip = Model::from_parts(parts).map_err(|e| e.error)?;
        clip.purge_unused_types();
        Ok(clip)
    }

    /// Pastes `clip` (from [`Model::clip_of`] of another project) here:
    /// its lowest level on `level`, the others on the levels above, moved
    /// by `shift`. Its types and materials are this project's where they
    /// are the same (by `GlobalId` or name), added where not. Returns the
    /// ids of the new elements.
    pub fn paste_clip(
        &mut self,
        clip: &Model,
        level: LevelId,
        shift: Point2,
    ) -> Result<BTreeSet<u64>, ModelError> {
        if !self.levels.contains_key(&level) {
            return Err(ModelError::UnknownLevel(level));
        }
        let text: Arc<str> = "".into();
        let source = self.add_module_source("Pegado", "", text, "", clip.clone())?;
        let id = self.add_module(NewModulePlacement {
            source,
            level,
            position: shift,
            rotation: 0.0,
            mirror: false,
        })?;
        let placement = self.modules[&id].clone();
        let flat = clip.flattened().map_err(|e| e.error)?;
        let maps = self.type_maps(&flat);
        let base = self.first_unused_id();
        let mut parts = self.to_parts();
        parts.modules.retain(|p| p.id != id);
        parts.module_sources.retain(|s| s.id != source);
        let before: BTreeSet<u64> = all_ids(&parts);
        self.instantiate(&mut parts, &flat, &maps, &placement, base, 1);
        let added: BTreeSet<u64> = all_ids(&parts).difference(&before).copied().collect();
        let next = parts_top(&parts).max(base) + 1;
        let mut out = Model::from_parts(parts).map_err(|e| e.error)?;
        out.set_next_id(next.max(out.next_id()));
        *self = out;
        Ok(added)
    }
}

impl Model {
    /// Copies here, from `src`, the elements among `ids` that are not a
    /// building's: the 2D drawn on a plan, the dimensions (free of what they
    /// measured), the pipes, ducts and devices, and the plots, roads,
    /// roundabouts, road markings and urban surfaces. Each goes on the level
    /// `level_of` gives for its own (or is left out if none), where it was:
    /// the caller moves them. Their materials, layers and fixtures come by
    /// name, added where this project has none of that name. Returns the
    /// ids of the new elements.
    pub fn paste_loose(
        &mut self,
        src: &Model,
        ids: &BTreeSet<u64>,
        level_of: &dyn Fn(LevelId) -> Option<LevelId>,
    ) -> BTreeSet<u64> {
        let mut out = BTreeSet::new();
        let mut mats: BTreeMap<MaterialId, MaterialId> = BTreeMap::new();
        let mut mat = |me: &mut Model, id: MaterialId| -> MaterialId {
            if let Some(x) = mats.get(&id) {
                return *x;
            }
            let found = src.materials.get(&id).map(|m| {
                me.materials
                    .values()
                    .find(|x| x.name == m.name)
                    .map(|x| x.id)
                    .unwrap_or_else(|| {
                        let new = MaterialId(me.take_id());
                        let mut copy = m.clone();
                        copy.id = new;
                        me.materials.insert(new, copy);
                        new
                    })
            });
            let x = found.unwrap_or(id);
            mats.insert(id, x);
            x
        };
        let opt = |me: &mut Model,
                   mat: &mut dyn FnMut(&mut Model, MaterialId) -> MaterialId,
                   id: Option<MaterialId>| { id.map(|i| mat(me, i)) };
        // The 2D drawn on a plan, on its layer (by name).
        for d in src.drafts.values().filter(|d| ids.contains(&d.id.0)) {
            let ViewRef::Level(l) = d.view else { continue };
            let Some(level) = level_of(l) else { continue };
            let layer = match src.draw_layers.get(&d.layer) {
                Some(src_layer) => {
                    match self.draw_layers.values().find(|x| x.name == src_layer.name) {
                        Some(x) => x.id,
                        None => {
                            let new = DrawLayerId(self.take_id());
                            let mut copy = src_layer.clone();
                            copy.id = new;
                            self.draw_layers.insert(new, copy);
                            new
                        }
                    }
                }
                None => crate::drafting::LAYER_ZERO,
            };
            let id = DraftId(self.take_id());
            let mut copy = d.clone();
            copy.id = id;
            copy.view = ViewRef::Level(level);
            copy.layer = layer;
            copy.group = None;
            self.drafts.insert(id, copy);
            out.insert(id.0);
        }
        for d in src.dimensions.values().filter(|d| ids.contains(&d.id.0)) {
            let Some(level) = level_of(d.level) else {
                continue;
            };
            let id = DimensionId(self.take_id());
            let mut copy = d.clone();
            copy.id = id;
            copy.level = level;
            copy.anchors = vec![None; copy.anchors.len()];
            self.dimensions.insert(id, copy);
            out.insert(id.0);
        }
        for r in src.runs.values().filter(|r| ids.contains(&r.id.0)) {
            let Some(level) = level_of(r.level) else {
                continue;
            };
            let id = RunId(self.take_id());
            let mut copy = r.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            self.runs.insert(id, copy);
            out.insert(id.0);
        }
        for d in src.devices.values().filter(|d| ids.contains(&d.id.0)) {
            let Some(level) = level_of(d.level) else {
                continue;
            };
            let id = DeviceId(self.take_id());
            let mut copy = d.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            // Its lamp, if this project has a type of that name.
            copy.fixture = d.fixture.and_then(|f| {
                let name = &src.object_types.get(&f)?.name;
                self.object_types
                    .values()
                    .find(|t| &t.name == name)
                    .map(|t| t.id)
            });
            self.devices.insert(id, copy);
            out.insert(id.0);
        }
        for p in src.plots.values().filter(|p| ids.contains(&p.id.0)) {
            let Some(level) = level_of(p.level) else {
                continue;
            };
            let id = PlotId(self.take_id());
            let mut copy = p.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            self.plots.insert(id, copy);
            out.insert(id.0);
        }
        for r in src.roads.values().filter(|r| ids.contains(&r.id.0)) {
            let Some(level) = level_of(r.level) else {
                continue;
            };
            let id = RoadId(self.take_id());
            let mut copy = r.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            copy.pavement = mat(self, r.pavement);
            copy.kerb_material = mat(self, r.kerb_material);
            copy.sidewalk_material = mat(self, r.sidewalk_material);
            copy.section.planting = opt(self, &mut mat, r.section.planting);
            copy.section.bike = opt(self, &mut mat, r.section.bike);
            copy.section.markings = opt(self, &mut mat, r.section.markings);
            for k in &mut copy.skins {
                k.pavement = opt(self, &mut mat, k.pavement);
                k.kerb = opt(self, &mut mat, k.kerb);
                k.sidewalk = opt(self, &mut mat, k.sidewalk);
                k.planting = opt(self, &mut mat, k.planting);
            }
            self.roads.insert(id, copy);
            out.insert(id.0);
        }
        for r in src.roundabouts.values().filter(|r| ids.contains(&r.id.0)) {
            let Some(level) = level_of(r.level) else {
                continue;
            };
            let id = RoundaboutId(self.take_id());
            let mut copy = r.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            copy.pavement = mat(self, r.pavement);
            copy.kerb_material = mat(self, r.kerb_material);
            copy.island_material = mat(self, r.island_material);
            self.roundabouts.insert(id, copy);
            out.insert(id.0);
        }
        for k in src.markings.values().filter(|k| ids.contains(&k.id.0)) {
            let Some(level) = level_of(k.level) else {
                continue;
            };
            let id = MarkingId(self.take_id());
            let mut copy = k.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            copy.material = mat(self, k.material);
            self.markings.insert(id, copy);
            out.insert(id.0);
        }
        for k in src.surfaces.values().filter(|k| ids.contains(&k.id.0)) {
            let Some(level) = level_of(k.level) else {
                continue;
            };
            let id = SurfaceId(self.take_id());
            let mut copy = k.clone();
            copy.id = id;
            copy.guid = GlobalId::new();
            copy.level = level;
            copy.material = mat(self, k.material);
            copy.edge_material = mat(self, k.edge_material);
            self.surfaces.insert(id, copy);
            out.insert(id.0);
        }
        out
    }
}

/// The ids of the elements a paste can bring.
fn all_ids(p: &ModelParts) -> BTreeSet<u64> {
    p.walls
        .iter()
        .map(|w| w.id.0)
        .chain(p.openings.iter().map(|o| o.id.0))
        .chain(p.slabs.iter().map(|s| s.id.0))
        .chain(p.ceilings.iter().map(|s| s.id.0))
        .chain(p.columns.iter().map(|s| s.id.0))
        .chain(p.beams.iter().map(|s| s.id.0))
        .chain(p.objects.iter().map(|s| s.id.0))
        .chain(p.rooms.iter().map(|s| s.id.0))
        .chain(p.stairs.iter().map(|s| s.id.0))
        .chain(p.railings.iter().map(|s| s.id.0))
        .chain(p.curtain_walls.iter().map(|s| s.id.0))
        .chain(p.roofs.iter().map(|s| s.id.0))
        .chain(p.footings.iter().map(|s| s.id.0))
        .chain(p.boxes.iter().map(|s| s.id.0))
        .collect()
}

fn parts_top(p: &ModelParts) -> u64 {
    all_ids(p).into_iter().max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(m: &mut Model, level: LevelId, t: WallTypeId, y: f64) -> WallId {
        m.add_wall(NewWall {
            wall_type: t,
            level,
            start: Point2::new(0.0, y),
            end: Point2::new(5.0, y),
            reference: ReferenceLine::Center,
            height: 2.7,
            base_offset: 0.0,
            bulge: 0.0,
            top: WallTop::Unconnected,
        })
        .unwrap()
    }

    fn brick_type(m: &mut Model) -> WallTypeId {
        let brick = m.add_material("Ladrillo", "brick", [200, 90, 60], CutPattern::Diagonal);
        m.add_wall_type(
            "Fábrica 24",
            WallFunction::Exterior,
            vec![Layer {
                material: brick,
                thickness: 0.24,
                function: LayerFunction::Structure,
            }],
        )
        .unwrap()
    }

    #[test]
    fn walls_go_to_another_project_with_their_type() {
        let mut a = Model::new("A");
        let la = a.add_level("Baja", 0.0);
        let ta = brick_type(&mut a);
        let w = wall(&mut a, la, ta, 0.0);
        wall(&mut a, la, ta, 4.0);
        let clip = a.clip_of(&BTreeSet::from([w.0])).unwrap();
        assert_eq!(clip.walls().count(), 1);

        let mut b = Model::new("B");
        let lb = b.add_level("Planta baja", 0.0);
        let added = b.paste_clip(&clip, lb, Point2::new(10.0, 0.0)).unwrap();
        assert_eq!(added.len(), 1);
        let pasted = b.walls().next().unwrap().clone();
        assert_eq!(pasted.level, lb);
        assert!((pasted.start.x - 10.0).abs() < 1e-9);
        assert_eq!(b.wall_type(pasted.wall_type).unwrap().name, "Fábrica 24");
        assert_ne!(
            pasted.guid,
            a.wall(w).unwrap().guid,
            "a copy is a new element"
        );
        assert!(b.modules().next().is_none() && b.module_sources().next().is_none());
        // Pasted again: the type is the one it brought the first time.
        let again = b.paste_clip(&clip, lb, Point2::new(10.0, 3.0)).unwrap();
        assert!(again.is_disjoint(&added));
        assert_eq!(b.walls().count(), 2);
        assert_eq!(b.wall_types().filter(|t| t.name == "Fábrica 24").count(), 1);
        // New elements still get fresh ids.
        let t = b.wall_types().next().unwrap().id;
        let w3 = wall(&mut b, lb, t, 8.0);
        assert!(!added.contains(&w3.0) && !again.contains(&w3.0));
    }
}
