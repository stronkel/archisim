//! «Steel frame del proyecto»: the whole building framed in one step, with
//! one system (a lattice, crosses or boards), from Colaboración or from the
//! 3D view; then each type stays editable in Tipos y materiales.

use archisim_library::steel_frame::{apply, SteelOptions, SteelSystem};
use eframe::egui::{self, RichText, Ui};

use super::widgets::SwitchExt as _;
use super::ArchiSimApp;

#[derive(Default)]
pub struct SteelFrameWindow {
    pub open: bool,
    pub options: SteelOptions,
}

impl ArchiSimApp {
    pub(super) fn steel_frame_dialog(&mut self, ctx: &egui::Context) {
        if !self.steel.open {
            return;
        }
        let mut open = true;
        super::widgets::dialog("Steel frame del proyecto")
            .open(&mut open)
            .default_width(520.0)
            .show(ctx, |ui| self.steel_frame_contents(ui));
        self.steel.open = open && self.steel.open;
    }

    fn steel_frame_contents(&mut self, ui: &mut Ui) {
        ui.label(
            RichText::new(
                "Levanta en steel frame los muros, forjados y cubiertas cuyos tipos tienen una cámara (aislante, placas) en su capa de estructura: montantes, canales, dinteles, viguetas y arriostramiento, colocados en cada elemento. Después cada tipo se ajusta en Tipos y materiales → Entramado ligero.",
            )
            .small(),
        );
        ui.add_space(8.0);
        let o = &mut self.steel.options;
        ui.strong("Sistema");
        for s in SteelSystem::ALL {
            ui.radio_value(&mut o.system, s, s.name());
        }
        ui.add_space(6.0);
        ui.strong("Qué levantar");
        ui.horizontal_wrapped(|ui| {
            ui.switch(&mut o.walls, "Muros de fachada y petos");
            ui.switch(&mut o.partitions, "Tabiques");
        });
        ui.horizontal_wrapped(|ui| {
            ui.switch(&mut o.floors, "Forjados");
            ui.switch(&mut o.roofs, "Cubiertas");
        });
        ui.switch(&mut o.convert_concrete, "Pasar a entramado los forjados y cubiertas de hormigón")
            .on_hover_text("Su capa de hormigón pasa a ser la cámara de las viguetas (lana mineral), con el mismo canto");
        ui.horizontal(|ui| {
            ui.label("Separación de montantes y viguetas");
            let mut cm = (o.spacing * 100.0).round() as i32;
            ui.add(egui::DragValue::new(&mut cm).range(30..=80).suffix(" cm"));
            o.spacing = cm as f64 / 100.0;
        });
        ui.add_space(8.0);
        if ui.button("Levantar el entramado").clicked() {
            let options = self.steel.options;
            let r = self
                .ed
                .transact("Steel frame del proyecto", |m| apply(m, &options));
            match r {
                Ok(rep) => {
                    let mut text = if rep.framed.is_empty() {
                        "No hay tipos que levantar en entramado.".to_string()
                    } else {
                        format!("En steel frame: {}.", rep.framed.join(", "))
                    };
                    if !rep.converted.is_empty() {
                        text += &format!(
                            " Pasados de hormigón a entramado: {}.",
                            rep.converted.join(", ")
                        );
                    }
                    for (name, why) in &rep.left {
                        text += &format!(" «{name}» no: {why}.");
                    }
                    self.say(text);
                    self.v3d.frames = true;
                    self.v3d.reset_scene();
                    self.steel.open = false;
                }
                Err(e) => self.complain(format!("No se puede: {e}.")),
            }
        }
    }
}
