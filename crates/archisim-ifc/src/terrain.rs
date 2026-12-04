//! Terrains: an `IfcGeographicElement` (`TERRAIN`) in the storey of its
//! level, its ground as a triangulated body, with `ArchiSim_Terrain` (the
//! survey points) to read it back.

use std::collections::BTreeMap;

use archisim_core::{LevelId, MaterialId};

use crate::step::{real, string, Ref};
use crate::{derived_guid, Exporter};

impl Exporter<'_> {
    pub(crate) fn write_terrains(
        &mut self,
        materials: &BTreeMap<MaterialId, Ref>,
        storeys: &BTreeMap<LevelId, (Ref, Ref)>,
        contained: &mut BTreeMap<LevelId, Vec<Ref>>,
    ) {
        let model = self.model;
        for t in model.terrains() {
            let Some(&(_, storey_pl)) = storeys.get(&t.level) else {
                continue;
            };
            let z0 = model.level(t.level).map_or(0.0, |l| l.elevation);
            let solids = archisim_geom::solid::terrain_solids(model, t.id);
            let mut pts: Vec<String> = Vec::new();
            let mut welded = std::collections::HashMap::new();
            let mut faces: Vec<String> = Vec::new();
            // The ground only: the areas painted over it are not part of it.
            for tri in solids.iter().take(1).flat_map(|s| s.triangles.iter()) {
                let f = tri.map(|p| {
                    crate::step::weld(
                        &mut pts,
                        &mut welded,
                        format!("({},{},{})", real(p[0]), real(p[1]), real(p[2] - z0)),
                    )
                });
                faces.push(format!("({},{},{})", f[0], f[1], f[2]));
            }
            if faces.is_empty() {
                continue;
            }
            let list3 = self
                .w
                .add(format!("IFCCARTESIANPOINTLIST3D(({}),$)", pts.join(",")));
            let body = self.w.add(format!(
                "IFCTRIANGULATEDFACESET({list3},$,.T.,({}),$)",
                faces.join(",")
            ));
            let rep = self.w.add(format!(
                "IFCSHAPEREPRESENTATION({},'Body','Tessellation',({body}))",
                self.body_ctx
            ));
            let shape = self
                .w
                .add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,({rep}))"));
            let pl = self.placement(Some(storey_pl), self.origin, None);
            let el = self.w.add(format!(
                "IFCGEOGRAPHICELEMENT({},$,{},$,$,{pl},{shape},{},.TERRAIN.)",
                string(t.guid.as_str()),
                string(&format!("Terreno {}", t.id.0)),
                string(&t.id.0.to_string()),
            ));
            if let Some(m) = materials.get(&t.material) {
                self.w.add(format!(
                    "IFCRELASSOCIATESMATERIAL({},$,$,$,({el}),{m})",
                    string(derived_guid(&t.guid, "material").as_str())
                ));
            }
            let points = t
                .points
                .iter()
                .map(|p| format!("{} {} {}", real(p.at.x), real(p.at.y), real(p.z)))
                .collect::<Vec<_>>()
                .join(";");
            let mut props = vec![
                self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Points',$,IFCTEXT({}),$)",
                    string(&points)
                )),
                self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Depth',$,IFCLENGTHMEASURE({}),$)",
                    real(t.depth)
                )),
                self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Contour',$,IFCLENGTHMEASURE({}),$)",
                    real(t.contour)
                )),
            ];
            // Contour lines drawn by hand: point indices, line by line.
            if !t.lines.is_empty() {
                let lines = t
                    .lines
                    .iter()
                    .map(|l| {
                        l.iter()
                            .map(|i| i.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .collect::<Vec<_>>()
                    .join(";");
                props.push(self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Lines',$,IFCTEXT({}),$)",
                    string(&lines)
                )));
            }
            // Its edge drawn by hand (E5), «x y;x y;…», and what the plan
            // shows of it.
            if let Some(o) = t.outline.as_ref().filter(|o| o.len() >= 3) {
                let text = o
                    .iter()
                    .map(|q| format!("{} {}", real(q.x), real(q.y)))
                    .collect::<Vec<_>>()
                    .join(";");
                props.push(self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Outline',$,IFCTEXT({}),$)",
                    string(&text)
                )));
            }
            for (key, on) in [
                ("ShowHeights", t.show_heights),
                ("ShowEarthworks", t.show_earthworks),
                ("SlopeArrows", t.slope_arrows),
            ] {
                if on {
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('{key}',$,IFCBOOLEAN(.T.),$)"
                    )));
                }
            }
            // Its platforms (E8): «z bank:x y,x y,…|…», the ground as
            // surveyed «x y z;…», and the earthworks.
            if !t.pads.is_empty() {
                let text = t
                    .pads
                    .iter()
                    .map(|p| {
                        let o = p
                            .outline
                            .iter()
                            .map(|q| format!("{} {}", real(q.x), real(q.y)))
                            .collect::<Vec<_>>()
                            .join(",");
                        // Its kind, and a ramp's «x y direction grade».
                        let tilt = p.tilt.map_or(String::new(), |t| {
                            format!(
                                " {} {} {} {}",
                                real(t.from.x),
                                real(t.from.y),
                                t.dir,
                                t.grade
                            )
                        });
                        format!(
                            "{} {} {}{tilt}:{o}",
                            real(p.z),
                            real(p.slope),
                            p.kind.code()
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("|");
                props.push(self.w.add(format!(
                    "IFCPROPERTYSINGLEVALUE('Pads',$,IFCTEXT({}),$)",
                    string(&text)
                )));
                if t.pads.iter().any(|p| !p.name.is_empty()) {
                    let names = t
                        .pads
                        .iter()
                        .map(|p| p.name.replace('|', "/"))
                        .collect::<Vec<_>>()
                        .join("|");
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('PadNames',$,IFCTEXT({}),$)",
                        string(&names)
                    )));
                }
                // Which platforms are held by retaining walls, «0 1 …».
                if t.pads.iter().any(|p| p.walled) {
                    let flags = t
                        .pads
                        .iter()
                        .map(|p| if p.walled { "1" } else { "0" })
                        .collect::<Vec<_>>()
                        .join(" ");
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('PadWalls',$,IFCTEXT({}),$)",
                        string(&flags)
                    )));
                }
                // Swell of the cut and compaction of the fill.
                for (key, v) in [("Swell", t.swell), ("Compaction", t.compaction)] {
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('{key}',$,IFCREAL({}),$)",
                        real(v)
                    )));
                }
                if let Some(g) = &t.ground {
                    let text = g
                        .iter()
                        .map(|q| format!("{} {} {}", real(q.at.x), real(q.at.y), real(q.z)))
                        .collect::<Vec<_>>()
                        .join(";");
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('Ground',$,IFCTEXT({}),$)",
                        string(&text)
                    )));
                }
                let (cut, fill) = t.earthworks();
                for (key, v) in [("CutVolume", cut), ("FillVolume", fill)] {
                    props.push(self.w.add(format!(
                        "IFCPROPERTYSINGLEVALUE('{key}',$,IFCVOLUMEMEASURE({}),$)",
                        real((v * 1000.0).round() / 1000.0)
                    )));
                }
            }
            self.pset(el, &t.guid, "ArchiSim_Terrain", &props);
            contained.entry(t.level).or_default().push(el);
        }
    }
}
