//! The Model Context Protocol over standard input and output: one JSON-RPC
//! message per line. Claude (desktop, Code), ChatGPT's and other clients
//! that speak MCP start `archisim mcp <proyecto.archisim>` and call the
//! tools of [`crate::tools`]; the project is saved after every change.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use archisim_core::Model;
use serde_json::{json, Value};

/// The protocol version this server speaks.
pub const PROTOCOL: &str = "2025-06-18";

/// A project open for an agent: its model and the file it is saved to.
pub struct Session {
    pub model: Model,
    pub path: PathBuf,
}

impl Session {
    /// Opens `path`, or starts a new project there if it does not exist.
    pub fn open(path: &Path) -> Result<Session, String> {
        let model = if path.exists() {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("No se pudo leer {}: {e}", path.display()))?;
            archisim_file::from_str(&text)
                .map_err(|e| format!("No se pudo abrir {}: {e}", path.display()))?
        } else {
            let name = path
                .file_stem()
                .map_or("Proyecto".into(), |s| s.to_string_lossy().to_string());
            archisim_library::new_project(name)
        };
        Ok(Session {
            model,
            path: path.to_path_buf(),
        })
    }

    fn save(&self) -> Result<(), String> {
        let text = archisim_file::to_string(&self.model);
        let tmp = self.path.with_extension("archisim.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    /// The answer to one message, or `None` for a notification.
    pub fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(PROTOCOL),
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "archisim", "version": env!("CARGO_PKG_VERSION")},
                "instructions": "ArchiSim, programa BIM de arquitectura. Medidas en metros, puntos [x, y] en planta, ángulos en grados. Empieza por «resumen» y «tipos»; los muros se dibujan por su eje y se unen solos en sus extremos. Cada cambio se guarda en el proyecto.",
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({
                "tools": crate::tools()
                    .into_iter()
                    .map(|t| json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": t.schema,
                    }))
                    .collect::<Vec<_>>(),
            })),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let mut out = crate::call(&mut self.model, name, &args);
                if !out.error && crate::changes(name) {
                    if let Err(e) = self.save() {
                        out.text += &format!(" (No se pudo guardar el proyecto: {e}.)");
                        out.error = true;
                    }
                }
                let mut content = vec![json!({"type": "text", "text": out.text})];
                for p in &out.images {
                    content.push(json!({"type": "image", "data": p.base64(), "mimeType": p.mime}));
                }
                Ok(json!({"content": content, "isError": out.error}))
            }
            _ if id.is_none() => return None,
            other => {
                Err(json!({"code": -32601, "message": format!("Método desconocido: {other}")}))
            }
        };
        let id = id?;
        Some(match result {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        })
    }
}

/// Serves `session` on `input`/`output` until the input ends.
pub fn serve(
    session: &mut Session,
    input: impl BufRead,
    mut output: impl Write,
) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => session.handle(&msg),
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": {"code": -32700, "message": format!("JSON mal formado: {e}")},
            })),
        };
        if let Some(a) = answer {
            writeln!(output, "{a}")?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client as Claude's: initialize, list the tools, draw a wall; the
    /// project is on disk afterwards.
    #[test]
    fn a_client_draws_through_mcp() {
        let dir = std::env::temp_dir().join(format!("archisim-mcp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("casa.archisim");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::open(&path).unwrap();
        let wall = s.model.wall_types().next().unwrap().name.clone();
        let input = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "prueba", "version": "1"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "crear_muro", "arguments": {"tipo": wall, "planta": 0.to_string(), "desde": [0, 0], "hasta": [4, 0]}}}),
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "resumen", "arguments": {}}}),
        ]
        .iter()
        .map(|m| m.to_string())
        .collect::<Vec<_>>()
        .join("\n");
        let mut out = Vec::new();
        serve(&mut s, input.as_bytes(), &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // No answer to the notification.
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0]["result"]["serverInfo"]["name"], "archisim");
        assert!(lines[1]["result"]["tools"].as_array().unwrap().len() >= 10);
        // The level by a name that is not there: the tool says so.
        let third = &lines[2]["result"];
        if third["isError"] == true {
            assert!(third["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("planta"));
        }
        let level = s.model.levels()[0].name.clone();
        let msg = json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "crear_muro", "arguments": {"tipo": wall, "planta": level, "desde": [0, 0], "hasta": [4, 0]}}});
        let a = s.handle(&msg).unwrap();
        assert_eq!(a["result"]["isError"], false, "{a}");
        let back = archisim_file::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(back.walls().count() >= 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
