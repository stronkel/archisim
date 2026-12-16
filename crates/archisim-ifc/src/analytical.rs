//! The structural analysis model as an IFC4 file (Structural Analysis
//! View): an `IfcStructuralAnalysisModel` with its nodes
//! (`IfcStructuralPointConnection`, supports with an
//! `IfcBoundaryNodeCondition`) and bars (`IfcStructuralCurveMember` on an
//! `IfcEdge` between the nodes' vertices, with their section as an
//! `IfcMaterialProfileSetUsage`), joined by `IfcRelConnectsStructuralMember`.
//! It is what CYPE 3D and other structural programs read from an IFC to
//! start a model from; the bars and nodes come from
//! `archisim_geom::analytical::frame_network`. No loads: the engineer sets
//! them.

use std::collections::BTreeMap;

use archisim_core::{FrameMaterial, GlobalId, Model};
use archisim_geom::analytical::{frame_network, BarSection, Network};

use crate::members::profile_entity;
use crate::step::{list, real, string, Ref, StepWriter};
use crate::{derived_guid, utc_now, ExportOptions, APP};

/// The model's analytical model, as an IFC4 file of its own.
pub fn export_analytical(model: &Model, options: &ExportOptions) -> String {
    let flat;
    let model = if model.has_modules() {
        match model.flattened() {
            Ok(m) => {
                flat = m;
                &flat
            }
            Err(_) => model,
        }
    } else {
        model
    };
    let net = frame_network(model);
    let mut w = StepWriter::default();
    write(&mut w, model, &net);
    let timestamp = options.timestamp.clone().unwrap_or_else(utc_now);
    format!(
        "ISO-10303-21;\nHEADER;\n\
         FILE_DESCRIPTION(('ViewDefinition [StructuralAnalysisView]'),'2;1');\n\
         FILE_NAME({},{},({}),({}),{},{},'');\n\
         FILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
        string(&options.file_name),
        string(&timestamp),
        string(&options.author),
        string(&options.organization),
        string(APP),
        string(APP),
        w.data()
    )
}

/// How many nodes, supports and bars the analytical model has, and how
/// many bars were left out for not reaching a support.
pub fn analytical_counts(model: &Model) -> (usize, usize, usize, usize) {
    let net = frame_network(model);
    (net.nodes.len(), net.supports(), net.bars.len(), net.loose)
}

fn guid(base: &GlobalId, salt: &str) -> String {
    string(derived_guid(base, salt).as_str())
}

fn write(w: &mut StepWriter, model: &Model, net: &Network) {
    let base = &model.project_guid;
    let origin = w.add("IFCCARTESIANPOINT((0.,0.,0.))");
    let wcs = w.add(format!("IFCAXIS2PLACEMENT3D({origin},$,$)"));
    let ctx = w.add(format!(
        "IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,{wcs},$)"
    ));
    let reference = w.add(format!(
        "IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Reference','Model',*,*,*,*,{ctx},$,.GRAPH_VIEW.,$)"
    ));
    let units = [
        w.add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)"),
        w.add("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)"),
        w.add("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)"),
        w.add("IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.)"),
        w.add("IFCSIUNIT(*,.FORCEUNIT.,.KILO.,.NEWTON.)"),
    ];
    let units = w.add(format!("IFCUNITASSIGNMENT({})", list(&units)));
    let project = w.add(format!(
        "IFCPROJECT({},$,{},$,$,$,$,({ctx}),{units})",
        string(base.as_str()),
        string(&model.project_name)
    ));
    let site_pl = w.add(format!("IFCLOCALPLACEMENT($,{wcs})"));
    let site = w.add(format!(
        "IFCSITE({},$,'Emplazamiento',$,$,{site_pl},$,$,.ELEMENT.,$,$,$,$,$)",
        string(model.site_guid.as_str())
    ));
    let bldg_pl = w.add(format!("IFCLOCALPLACEMENT({site_pl},{wcs})"));
    let building = w.add(format!(
        "IFCBUILDING({},$,{},$,$,{bldg_pl},$,$,.ELEMENT.,$,$,$)",
        string(model.building_guid.as_str()),
        string(&model.project_name)
    ));
    w.add(format!(
        "IFCRELAGGREGATES({},$,$,$,{project},({site}))",
        guid(base, "analytical project")
    ));
    w.add(format!(
        "IFCRELAGGREGATES({},$,$,$,{site},({building}))",
        guid(base, "analytical site")
    ));

    // The analysis model, its placement shared by every item.
    let shared = w.add(format!("IFCLOCALPLACEMENT($,{wcs})"));
    let analysis = w.add(format!(
        "IFCSTRUCTURALANALYSISMODEL({},$,'Modelo analítico',{},$,.LOADING_3D.,$,$,$,{shared})",
        guid(base, "analytical model"),
        string("Barras y nudos del entramado y de los pilares y vigas, para empezar el cálculo")
    ));
    w.add(format!(
        "IFCRELSERVICESBUILDINGS({},$,$,$,{analysis},({building}))",
        guid(base, "analytical serves")
    ));

    // Nodes.
    let pinned = w.add(
        "IFCBOUNDARYNODECONDITION('Articulado',IFCBOOLEAN(.T.),IFCBOOLEAN(.T.),IFCBOOLEAN(.T.),\
         IFCBOOLEAN(.F.),IFCBOOLEAN(.F.),IFCBOOLEAN(.F.))",
    );
    let mut vertices = Vec::with_capacity(net.nodes.len());
    let mut items = Vec::new();
    let mut nodes = Vec::with_capacity(net.nodes.len());
    for (i, n) in net.nodes.iter().enumerate() {
        let pt = w.add(format!(
            "IFCCARTESIANPOINT(({},{},{}))",
            real(n.at[0]),
            real(n.at[1]),
            real(n.at[2])
        ));
        let v = w.add(format!("IFCVERTEXPOINT({pt})"));
        let rep = w.add(format!(
            "IFCTOPOLOGYREPRESENTATION({reference},'Reference','Vertex',({v}))"
        ));
        let shape = w.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,({rep}))"));
        let condition = if n.support {
            pinned.to_string()
        } else {
            "$".into()
        };
        let node = w.add(format!(
            "IFCSTRUCTURALPOINTCONNECTION({},$,{},$,$,{shared},{shape},{condition},$)",
            guid(base, &format!("analytical node {i}")),
            string(&format!("N{}", i + 1))
        ));
        vertices.push(v);
        nodes.push(node);
        items.push(node);
    }

    // Materials and sections, each once.
    let mut materials: BTreeMap<String, Ref> = BTreeMap::new();
    let mut usages: BTreeMap<(String, String), Ref> = BTreeMap::new();
    let mut by_usage: BTreeMap<usize, (Ref, Vec<Ref>)> = BTreeMap::new();
    for (i, b) in net.bars.iter().enumerate() {
        let material = *materials.entry(b.material.clone()).or_insert_with(|| {
            let category = match &b.section {
                BarSection::Frame(_, FrameMaterial::Timber) => "wood",
                BarSection::Frame(..) => "steel",
                BarSection::Member { .. } => "",
            };
            let category = if category.is_empty() {
                "$".to_string()
            } else {
                string(category)
            };
            w.add(format!("IFCMATERIAL({},$,{category})", string(&b.material)))
        });
        let name = b.section.name();
        let usage = *usages
            .entry((name.clone(), b.material.clone()))
            .or_insert_with(|| {
                let profile = match &b.section {
                    BarSection::Frame(s, FrameMaterial::Steel) if s.lip > 0.0 => w.add(format!(
                        "IFCCSHAPEPROFILEDEF(.AREA.,{},$,{},{},{},{},$)",
                        string(&name),
                        real(s.depth),
                        real(s.width),
                        real(s.thickness),
                        real(s.lip)
                    )),
                    BarSection::Frame(s, FrameMaterial::Steel) => w.add(format!(
                        "IFCUSHAPEPROFILEDEF(.AREA.,{},$,{},{},{},{},$,$,$)",
                        string(&name),
                        real(s.depth),
                        real(s.width),
                        real(s.thickness),
                        real(s.thickness)
                    )),
                    BarSection::Frame(s, FrameMaterial::Timber) => w.add(format!(
                        "IFCRECTANGLEPROFILEDEF(.AREA.,{},$,{},{})",
                        string(&name),
                        real(s.width),
                        real(s.depth)
                    )),
                    BarSection::Member { profile, .. } => profile_entity(w, *profile, &name),
                };
                let mp = w.add(format!(
                    "IFCMATERIALPROFILE({},$,{material},{profile},$,$)",
                    string(&name)
                ));
                let set = w.add(format!(
                    "IFCMATERIALPROFILESET({},$,({mp}),$)",
                    string(&name)
                ));
                w.add(format!("IFCMATERIALPROFILESETUSAGE({set},5,$)"))
            });
        let (va, vb) = (vertices[b.a], vertices[b.b]);
        let edge = w.add(format!("IFCEDGE({va},{vb})"));
        let rep = w.add(format!(
            "IFCTOPOLOGYREPRESENTATION({reference},'Reference','Edge',({edge}))"
        ));
        let shape = w.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,({rep}))"));
        let axis = w.add(format!(
            "IFCDIRECTION(({},{},{}))",
            real(b.axis[0]),
            real(b.axis[1]),
            real(b.axis[2])
        ));
        let bar = w.add(format!(
            "IFCSTRUCTURALCURVEMEMBER({},$,{},{},{},{shared},{shape},.RIGID_JOINED_MEMBER.,{axis})",
            guid(base, &format!("analytical bar {i}")),
            string(&format!("B{} {}", i + 1, b.role)),
            string(&name),
            string(&b.role)
        ));
        by_usage
            .entry(usage.0)
            .or_insert((usage, Vec::new()))
            .1
            .push(bar);
        items.push(bar);
        for (end, n) in [(0, b.a), (1, b.b)] {
            w.add(format!(
                "IFCRELCONNECTSSTRUCTURALMEMBER({},$,$,$,{bar},{},$,$,$,$)",
                guid(base, &format!("analytical joint {i} {end}")),
                nodes[n]
            ));
        }
    }
    for (k, (usage, bars)) in by_usage.into_values().enumerate() {
        w.add(format!(
            "IFCRELASSOCIATESMATERIAL({},$,$,$,{},{usage})",
            guid(base, &format!("analytical sections {k}")),
            list(&bars)
        ));
    }
    w.add(format!(
        "IFCRELASSIGNSTOGROUP({},$,$,$,{},$,{analysis})",
        guid(base, "analytical items"),
        list(&items)
    ));
}
