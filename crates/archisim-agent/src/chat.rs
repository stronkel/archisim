//! A conversation with a model that uses the tools, for the assistant inside
//! ArchiSim. Two ways of asking, so any model can drive it: Anthropic's
//! Messages API (Claude) and the OpenAI chat completions API, which ChatGPT
//! and most other services and local servers (Ollama, LM Studio, vLLM…)
//! speak. This module only builds the requests and reads the answers; the
//! app sends them.

use serde_json::{json, Value};

/// Who answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// Claude, by Anthropic's API.
    Anthropic,
    /// Any service with OpenAI's chat completions (ChatGPT, Ollama…).
    OpenAi,
}

impl Provider {
    pub const ALL: [Provider; 2] = [Provider::Anthropic, Provider::OpenAi];

    pub fn code(self) -> &'static str {
        match self {
            Provider::Anthropic => "anthropic",
            Provider::OpenAi => "openai",
        }
    }

    pub fn from_code(code: &str) -> Provider {
        if code == "openai" {
            Provider::OpenAi
        } else {
            Provider::Anthropic
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::Anthropic => "Claude (Anthropic)",
            Provider::OpenAi => "ChatGPT u otro compatible con OpenAI",
        }
    }

    /// The address asked when none is given.
    pub fn usual_url(self) -> &'static str {
        match self {
            Provider::Anthropic => "https://api.anthropic.com/v1/messages",
            Provider::OpenAi => "https://api.openai.com/v1/chat/completions",
        }
    }

    pub fn usual_model(self) -> &'static str {
        match self {
            Provider::Anthropic => "claude-opus-5-5",
            Provider::OpenAi => "gpt-5",
        }
    }

    /// The headers of a request with `key`.
    pub fn headers(self, key: &str) -> Vec<(&'static str, String)> {
        match self {
            Provider::Anthropic => vec![
                ("x-api-key", key.to_string()),
                ("anthropic-version", "2023-06-01".to_string()),
                ("content-type", "application/json".to_string()),
            ],
            Provider::OpenAi => {
                let mut h = vec![("content-type", "application/json".to_string())];
                if !key.is_empty() {
                    h.push(("authorization", format!("Bearer {key}")));
                }
                h
            }
        }
    }
}

/// What the assistant is told before the conversation.
pub const SYSTEM: &str = "Eres el asistente de ArchiSim, un programa BIM de arquitectura, y trabajas con un arquitecto. Habla en español y en términos de arquitectura. Usa las herramientas para leer y cambiar el proyecto abierto: empieza por «resumen» y, si vas a dibujar, por «tipos». Medidas en metros, puntos [x, y] en planta. Los muros se dibujan por su eje y se unen solos en sus extremos. Antes de cambios grandes, di en una frase lo que vas a hacer. Al terminar, resume lo hecho y lo que el arquitecto debería revisar. Cada cambio se puede deshacer en ArchiSim.";

/// A tool the model asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub args: Value,
}

/// What a model answered: its text and the tools it wants run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reply {
    pub text: String,
    pub calls: Vec<Call>,
    /// The answer as it goes into the conversation.
    pub message: Value,
}

/// A conversation, in the provider's own form.
#[derive(Debug, Clone)]
pub struct Chat {
    pub provider: Provider,
    pub model: String,
    pub messages: Vec<Value>,
}

impl Chat {
    pub fn new(provider: Provider, model: &str) -> Chat {
        Chat {
            provider,
            model: model.to_string(),
            messages: Vec::new(),
        }
    }

    pub fn ask(&mut self, text: &str) {
        self.messages.push(json!({"role": "user", "content": text}));
    }

    /// The body of the next request.
    pub fn request(&self) -> Value {
        let tools = crate::tools();
        match self.provider {
            Provider::Anthropic => json!({
                "model": self.model,
                "max_tokens": 4096,
                "system": SYSTEM,
                "tools": tools.iter().map(|t| json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.schema,
                })).collect::<Vec<_>>(),
                "messages": self.messages,
            }),
            Provider::OpenAi => {
                let mut messages = vec![json!({"role": "system", "content": SYSTEM})];
                messages.extend(self.messages.iter().cloned());
                json!({
                    "model": self.model,
                    "tools": tools.iter().map(|t| json!({
                        "type": "function",
                        "function": {
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.schema,
                        },
                    })).collect::<Vec<_>>(),
                    "messages": messages,
                })
            }
        }
    }

    /// Reads an answer and keeps it in the conversation.
    pub fn read(&mut self, answer: &Value) -> Result<Reply, String> {
        if let Some(e) = answer.get("error") {
            let msg = e
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| e.to_string());
            return Err(msg);
        }
        let reply = match self.provider {
            Provider::Anthropic => {
                let content = answer
                    .get("content")
                    .and_then(Value::as_array)
                    .ok_or("La respuesta no trae contenido.")?;
                let mut r = Reply {
                    message: json!({"role": "assistant", "content": content}),
                    ..Reply::default()
                };
                for c in content {
                    match c.get("type").and_then(Value::as_str) {
                        Some("text") => {
                            r.text += c.get("text").and_then(Value::as_str).unwrap_or("");
                        }
                        Some("tool_use") => r.calls.push(Call {
                            id: c["id"].as_str().unwrap_or_default().to_string(),
                            name: c["name"].as_str().unwrap_or_default().to_string(),
                            args: c.get("input").cloned().unwrap_or(json!({})),
                        }),
                        _ => {}
                    }
                }
                r
            }
            Provider::OpenAi => {
                let message = answer
                    .pointer("/choices/0/message")
                    .cloned()
                    .ok_or("La respuesta no trae ningún mensaje.")?;
                let mut r = Reply {
                    text: message
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    ..Reply::default()
                };
                for c in message
                    .get("tool_calls")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    let args = c
                        .pointer("/function/arguments")
                        .and_then(Value::as_str)
                        .and_then(|a| serde_json::from_str(a).ok())
                        .unwrap_or(json!({}));
                    r.calls.push(Call {
                        id: c["id"].as_str().unwrap_or_default().to_string(),
                        name: c
                            .pointer("/function/name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        args,
                    });
                }
                r.message = message;
                r
            }
        };
        self.messages.push(reply.message.clone());
        Ok(reply)
    }

    /// Puts what the tools gave back into the conversation.
    pub fn answer(&mut self, results: &[(Call, crate::Outcome)]) {
        match self.provider {
            Provider::Anthropic => {
                let content: Vec<Value> = results
                    .iter()
                    .map(|(c, o)| {
                        json!({
                            "type": "tool_result",
                            "tool_use_id": c.id,
                            "content": o.text,
                            "is_error": o.error,
                        })
                    })
                    .collect();
                self.messages
                    .push(json!({"role": "user", "content": content}));
            }
            Provider::OpenAi => {
                for (c, o) in results {
                    self.messages.push(json!({
                        "role": "tool",
                        "tool_call_id": c.id,
                        "content": if o.error { format!("Error: {}", o.text) } else { o.text.clone() },
                    }));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(provider: Provider, answer: Value) {
        let mut m = archisim_library::new_project("Prueba");
        let mut chat = Chat::new(provider, provider.usual_model());
        chat.ask("¿Qué hay en el proyecto?");
        let req = chat.request();
        assert!(req["tools"].as_array().unwrap().len() >= 10);
        let reply = chat.read(&answer).unwrap();
        assert_eq!(reply.calls.len(), 1);
        assert_eq!(reply.calls[0].name, "resumen");
        let results: Vec<_> = reply
            .calls
            .iter()
            .map(|c| (c.clone(), crate::call(&mut m, &c.name, &c.args)))
            .collect();
        chat.answer(&results);
        // Question, the model's turn and the tool's answer.
        assert_eq!(chat.messages.len(), 3);
        let again = chat.request();
        assert!(again.to_string().contains("Plantas"));
    }

    #[test]
    fn claude_and_openai_turns() {
        turn(
            Provider::Anthropic,
            json!({"content": [
                {"type": "text", "text": "Lo miro."},
                {"type": "tool_use", "id": "t1", "name": "resumen", "input": {}},
            ], "stop_reason": "tool_use"}),
        );
        turn(
            Provider::OpenAi,
            json!({"choices": [{"message": {
                "role": "assistant", "content": null,
                "tool_calls": [{"id": "c1", "type": "function", "function": {"name": "resumen", "arguments": "{}"}}],
            }}]}),
        );
        let mut chat = Chat::new(Provider::Anthropic, "x");
        assert!(chat
            .read(&json!({"error": {"type": "authentication_error", "message": "clave no válida"}}))
            .is_err());
    }
}
