//! «Asistente» (Colaboración): a conversation with a model that reads and
//! changes the open project with the tools of `archisim-agent`, the same
//! ones that `archisim mcp` serves to Claude, ChatGPT or any MCP client.
//! The model is Claude by Anthropic's API, or any service that speaks
//! OpenAI's chat completions (ChatGPT, or a local one such as Ollama); the
//! key stays in this computer's preferences. Each change the model makes is
//! one step of Deshacer.

use std::sync::mpsc::{channel, Receiver};

use archisim_agent::chat::{Attachment, Call, Chat, Provider};
use archisim_agent::Outcome;
use eframe::egui::{self, RichText, Ui};
use serde_json::Value;

use super::ArchiSimApp;

/// How many rounds of tools one question may take.
const MAX_STEPS: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Who {
    Person,
    Assistant,
    Tool,
    Error,
    /// A picture a tool gave the model (what it looked at); the text is
    /// its key in `pictures`.
    Picture,
}

#[derive(Default)]
pub struct AssistantWindow {
    pub open: bool,
    input: String,
    log: Vec<(Who, String)>,
    chat: Option<Chat>,
    waiting: Option<Receiver<Result<Value, String>>>,
    steps: usize,
    settings: bool,
    /// Files to send with the next question.
    attached: Vec<std::path::PathBuf>,
    /// The pictures the model has looked at, shown in the conversation.
    pictures: Vec<(egui::TextureHandle, [usize; 2])>,
    /// Pictures waiting to become textures: PNG bytes.
    new_pictures: Vec<Vec<u8>>,
}

/// Sends one request on a thread.
fn send(
    provider: Provider,
    url: String,
    key: String,
    body: Value,
) -> Receiver<Result<Value, String>> {
    let (tx, rx) = channel();
    crate::platform::spawn(move || {
        let _ = tx.send(post(provider, &url, &key, &body));
    });
    rx
}

#[cfg(not(target_arch = "wasm32"))]
fn post(provider: Provider, url: &str, key: &str, body: &Value) -> Result<Value, String> {
    use std::time::Duration;
    if cfg!(test) {
        return Err("sin red en las pruebas".into());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout(Duration::from_secs(300))
        .try_proxy_from_env(true)
        .build();
    let mut req = agent.post(url);
    for (k, v) in provider.headers(key) {
        req = req.set(k, &v);
    }
    match req.send_string(&body.to_string()) {
        Ok(r) => r.into_string().map_err(|e| e.to_string()).and_then(|t| {
            serde_json::from_str(&t).map_err(|e| format!("respuesta ilegible ({e})"))
        }),
        Err(ureq::Error::Status(code, r)) => {
            let text = r.into_string().unwrap_or_default();
            match serde_json::from_str::<Value>(&text) {
                Ok(v) if v.get("error").is_some() => Ok(v),
                _ => Err(format!(
                    "el servicio responde {code} {}",
                    text.chars().take(200).collect::<String>()
                )),
            }
        }
        Err(ureq::Error::Transport(t)) => Err(format!("no se llega al servicio ({t})")),
    }
}

#[cfg(target_arch = "wasm32")]
fn post(_: Provider, _: &str, _: &str, _: &Value) -> Result<Value, String> {
    Err("el asistente aún no funciona en la versión web".into())
}

impl ArchiSimApp {
    fn assistant_provider(&self) -> Provider {
        Provider::from_code(&self.prefs.assistant_provider)
    }

    fn assistant_url(&self) -> String {
        let p = self.assistant_provider();
        let url = self.prefs.assistant_url.trim();
        if url.is_empty() {
            p.usual_url().to_string()
        } else {
            url.to_string()
        }
    }

    fn assistant_model(&self) -> String {
        let m = self.prefs.assistant_model.trim();
        if m.is_empty() {
            self.assistant_provider().usual_model().to_string()
        } else {
            m.to_string()
        }
    }

    /// Files for the next question (dropped on the window or picked).
    pub(super) fn assistant_attach(&mut self, files: Vec<std::path::PathBuf>) {
        self.assistant.attached.extend(files);
    }

    pub(super) fn assistant_dialog(&mut self, ctx: &egui::Context) {
        if !self.assistant.open {
            return;
        }
        self.assistant_poll();
        for png in std::mem::take(&mut self.assistant.new_pictures) {
            if let Some(px) = archisim_geom::decals::decode_png(&png) {
                let img = egui::ColorImage::from_rgba_unmultiplied([px.width, px.height], &px.rgba);
                let t = ctx.load_texture("assistant-picture", img, egui::TextureOptions::LINEAR);
                self.assistant.pictures.push((t, [px.width, px.height]));
                let i = self.assistant.pictures.len() - 1;
                self.assistant.log.push((Who::Picture, i.to_string()));
            }
        }
        if self.assistant.waiting.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        let mut open = true;
        super::widgets::dialog("Asistente")
            .open(&mut open)
            .default_width(520.0)
            .default_height(560.0)
            .show(ctx, |ui| self.assistant_contents(ui));
        self.assistant.open = open && self.assistant.open;
    }

    fn assistant_contents(&mut self, ui: &mut Ui) {
        let p = super::theme::Palette::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    self.assistant_provider().label(),
                    self.assistant_model()
                ))
                .small()
                .color(p.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Ajustes").clicked() {
                    self.assistant.settings = !self.assistant.settings;
                }
                if ui.small_button("Nueva conversación").clicked() {
                    self.assistant.chat = None;
                    self.assistant.log.clear();
                    self.assistant.waiting = None;
                    self.assistant.pictures.clear();
                    self.assistant.attached.clear();
                }
            });
        });
        if self.assistant.settings
            || self.prefs.assistant_key.is_empty()
                && self.assistant_provider() == Provider::Anthropic
        {
            self.assistant_settings(ui);
            ui.separator();
        }
        let height = (ui.available_height() - 90.0).max(120.0);
        egui::ScrollArea::vertical()
            .max_height(height)
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.assistant.log.is_empty() {
                    ui.label(
                        RichText::new("Pídele lo que quieras sobre el proyecto abierto: «Revisa el proyecto y dime qué no cumple», «Dibuja una vivienda de 90 m² con salón, cocina, dos dormitorios y baño», «Pon un local en cada recinto cerrado», «¿Cuánta superficie de cada material hay en los muros?». Con «Adjuntar…» le mandas planos en PDF, DXF o DWG e imágenes: «Modela la planta de este DXF». Lo que cambie se deshace con Ctrl+Z.")
                            .small()
                            .color(p.muted),
                    );
                }
                for (who, text) in &self.assistant.log {
                    let (label, color) = match who {
                        Who::Person => ("Tú", p.text),
                        Who::Assistant => ("Asistente", p.accent),
                        Who::Tool => ("·", p.muted),
                        Who::Error => ("Error", p.bad),
                        Who::Picture => ("", p.muted),
                    };
                    if *who == Who::Picture {
                        if let Some((t, size)) = text
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| self.assistant.pictures.get(i))
                        {
                            let w = ui.available_width().min(420.0);
                            let h = w * size[1] as f32 / size[0].max(1) as f32;
                            let r = ui.add(egui::Image::new((t.id(), egui::vec2(w, h))).sense(egui::Sense::click()));
                            r.on_hover_text("Lo que ha mirado el asistente");
                        }
                    } else if *who == Who::Tool {
                        ui.label(RichText::new(text).small().color(color));
                    } else {
                        ui.add_space(4.0);
                        ui.label(RichText::new(label).strong().color(color));
                        ui.label(text);
                    }
                }
                if self.assistant.waiting.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Pensando…").small().color(p.muted));
                    });
                }
            });
        ui.separator();
        let busy = self.assistant.waiting.is_some();
        if !self.assistant.attached.is_empty() {
            let mut drop = None;
            ui.horizontal_wrapped(|ui| {
                for (i, f) in self.assistant.attached.iter().enumerate() {
                    let name = f
                        .file_name()
                        .map_or(String::new(), |n| n.to_string_lossy().to_string());
                    if ui
                        .small_button(format!("📎 {name}  ✕"))
                        .on_hover_text("Quitar")
                        .clicked()
                    {
                        drop = Some(i);
                    }
                }
            });
            if let Some(i) = drop {
                self.assistant.attached.remove(i);
            }
        }
        let edit = ui.add_enabled(
            !busy,
            egui::TextEdit::multiline(&mut self.assistant.input)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text("Escribe y pulsa Intro (Mayús+Intro para otra línea)"),
        );
        let enter =
            edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!busy, egui::Button::new("Adjuntar…"))
                .on_hover_text("Planos en PDF, DXF o DWG e imágenes, para que el asistente los vea o modele a partir de ellos")
                .clicked()
            {
                if let Some(files) = crate::file_dialog::FileDialog::new()
                    .set_title("Adjuntar al asistente")
                    .add_filter(
                        "Planos e imágenes",
                        &["pdf", "PDF", "dxf", "DXF", "dwg", "DWG", "png", "PNG", "jpg", "JPG", "jpeg", "JPEG"],
                    )
                    .pick_files()
                {
                    self.assistant.attached.extend(files);
                }
            }
            if (ui.add_enabled(!busy, egui::Button::new("Enviar")).clicked() || enter)
                && !self.assistant.input.trim().is_empty()
            {
                let text = self.assistant.input.trim().to_string();
                self.assistant.input.clear();
                self.assistant_ask(text);
            }
            if busy && ui.button("Parar").clicked() {
                self.assistant.waiting = None;
                self.assistant.log.push((Who::Error, "Parado.".into()));
            }
        });
    }

    fn assistant_settings(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.strong("Quién responde");
        let mut provider = self.assistant_provider();
        for pr in Provider::ALL {
            changed |= ui.radio_value(&mut provider, pr, pr.label()).changed();
        }
        if changed {
            self.prefs.assistant_provider = provider.code().into();
            self.prefs.assistant_model.clear();
            self.prefs.assistant_url.clear();
            self.assistant.chat = None;
        }
        egui::Grid::new("assistant-settings").num_columns(2).show(ui, |ui| {
            ui.label("Modelo");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut self.prefs.assistant_model).hint_text(provider.usual_model()))
                .changed();
            ui.end_row();
            ui.label("Dirección");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut self.prefs.assistant_url).hint_text(provider.usual_url()))
                .on_hover_text("Para un modelo en este ordenador (Ollama, LM Studio): http://localhost:11434/v1/chat/completions")
                .changed();
            ui.end_row();
            ui.label("Clave");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut self.prefs.assistant_key).password(true))
                .on_hover_text("Se guarda solo en las preferencias de este ordenador")
                .changed();
            ui.end_row();
        });
        ui.label(
            RichText::new("La clave se pide en la consola de Anthropic o de OpenAI; los modelos locales no la necesitan. Para usar Claude Desktop, Claude Code u otro programa con MCP en lugar de esta ventana: ArchiSim --mcp <proyecto.archisim> (docs/AGENTES.md).")
                .small()
                .color(super::theme::Palette::current(ui.ctx()).muted),
        );
        if changed {
            self.prefs.save();
            let model = self.assistant_model();
            if let Some(c) = &mut self.assistant.chat {
                c.model = model;
            }
        }
    }

    fn assistant_ask(&mut self, text: String) {
        let provider = self.assistant_provider();
        let model = self.assistant_model();
        if self
            .assistant
            .chat
            .as_ref()
            .is_none_or(|c| c.provider != provider)
        {
            self.assistant.chat = Some(Chat::new(provider, &model));
        }
        let mut files = Vec::new();
        for path in std::mem::take(&mut self.assistant.attached) {
            match Attachment::from_path(&path) {
                Ok(a) => files.push(a),
                Err(e) => self.assistant.log.push((Who::Error, e)),
            }
        }
        let names: Vec<String> = files.iter().map(|f| format!("📎 {}", f.name)).collect();
        let shown = if names.is_empty() {
            text.clone()
        } else {
            format!("{}\n{text}", names.join("  "))
        };
        self.assistant.log.push((Who::Person, shown));
        if let Some(chat) = &mut self.assistant.chat {
            chat.ask_with(&text, &files);
        }
        self.assistant.steps = 0;
        self.assistant_send();
    }

    fn assistant_send(&mut self) {
        let Some(chat) = &self.assistant.chat else {
            return;
        };
        let body = chat.request();
        let rx = send(
            self.assistant_provider(),
            self.assistant_url(),
            self.prefs.assistant_key.clone(),
            body,
        );
        self.assistant.waiting = Some(rx);
    }

    fn assistant_poll(&mut self) {
        let Some(rx) = &self.assistant.waiting else {
            return;
        };
        let Ok(answer) = rx.try_recv() else {
            return;
        };
        self.assistant.waiting = None;
        let reply = match answer.and_then(|a| match &mut self.assistant.chat {
            Some(c) => c.read(&a),
            None => Err("sin conversación".into()),
        }) {
            Ok(r) => r,
            Err(e) => {
                self.assistant.log.push((Who::Error, e));
                return;
            }
        };
        if !reply.text.trim().is_empty() {
            self.assistant
                .log
                .push((Who::Assistant, reply.text.trim().to_string()));
        }
        if reply.calls.is_empty() {
            return;
        }
        self.assistant.steps += 1;
        let results: Vec<(Call, Outcome)> = reply
            .calls
            .iter()
            .map(|c| (c.clone(), self.assistant_run(c)))
            .collect();
        for (_, o) in &results {
            for pic in &o.images {
                self.assistant.new_pictures.push(pic.data.clone());
            }
        }
        for (c, o) in &results {
            let first = o.text.lines().next().unwrap_or("");
            let mark = if o.error { "✗" } else { "→" };
            self.assistant
                .log
                .push((Who::Tool, format!("{mark} {}: {}", c.name, first)));
        }
        if let Some(chat) = &mut self.assistant.chat {
            chat.answer(&results);
        }
        if self.assistant.steps >= MAX_STEPS {
            self.assistant.log.push((
                Who::Error,
                format!(
                    "Paro tras {MAX_STEPS} rondas de herramientas; escribe «sigue» para continuar."
                ),
            ));
            return;
        }
        self.assistant_send();
    }

    /// Runs one tool on the project: a change is one step of Deshacer.
    fn assistant_run(&mut self, c: &Call) -> Outcome {
        if archisim_agent::changes(&c.name) {
            // Tried on a copy first: what fails leaves the project as it was
            // and no step in Deshacer.
            let mut copy = self.ed.model().clone();
            let tried = archisim_agent::call(&mut copy, &c.name, &c.args);
            if tried.error {
                return tried;
            }
            let label = format!("Asistente: {}", c.name.replace('_', " "));
            let (name, args) = (c.name.clone(), c.args.clone());
            match self
                .ed
                .transact(&label, move |m| Ok(archisim_agent::call(m, &name, &args)))
            {
                Ok(o) => o,
                Err(e) => Outcome::fail(e.to_string()),
            }
        } else {
            let mut m = self.ed.model().clone();
            archisim_agent::call(&mut m, &c.name, &c.args)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Editor;
    use serde_json::json;

    /// Claude asks for a wall, then answers; the wall is one step of
    /// Deshacer, and a tool that fails leaves no step.
    #[test]
    fn the_assistant_draws_and_undoes() {
        let model = archisim_library::new_project("Prueba");
        let wall = model.wall_types().next().unwrap().name.clone();
        let level = model.levels()[0].name.clone();
        let mut app = ArchiSimApp::new(Editor::with_model(model, None));
        app.assistant.open = true;
        app.assistant.chat = Some(Chat::new(Provider::Anthropic, "x"));
        app.assistant.chat.as_mut().unwrap().ask("Dibuja un muro");
        let (tx, rx) = channel();
        tx.send(Ok(json!({"content": [
            {"type": "tool_use", "id": "a", "name": "crear_muro",
             "input": {"tipo": wall, "planta": level, "desde": [0, 0], "hasta": [4, 0]}},
            {"type": "tool_use", "id": "b", "name": "crear_muro",
             "input": {"tipo": "no existe", "planta": level, "desde": [0, 0], "hasta": [4, 0]}},
        ]})))
        .unwrap();
        app.assistant.waiting = Some(rx);
        app.assistant_poll();
        assert_eq!(app.ed.model().walls().count(), 1);
        assert!(app
            .assistant
            .log
            .iter()
            .any(|(w, t)| *w == Who::Tool && t.starts_with('✗')));
        // It asked again (with the tools' answers); no key, so it fails or
        // waits, but the conversation holds both results.
        let chat = app.assistant.chat.as_ref().unwrap();
        assert_eq!(chat.messages.len(), 3);
        app.assistant.waiting = None;
        app.ed.undo();
        assert_eq!(app.ed.model().walls().count(), 0);
    }
}
