//! Versioned, bounded JSON-lines bridge for native hosts. No persistence or network.
use crate::{
    expression::Value,
    reactive::{Form, InputKind, Session},
};
use serde_json::{json, Value as Json};

pub const MAX_REQUEST: usize = 4096;
pub const MAX_RESPONSE: usize = 128 * 1024;
pub const VERSION: u32 = 1;

fn typed(v: &Value) -> Json {
    let kind = match v {
        Value::Integer(_) => "integer",
        Value::Boolean(_) => "boolean",
        Value::Text(_) => "text",
    };
    json!({"type":kind,"value":v.to_string()})
}
fn schema(form: &Form) -> Json {
    let fields = form
        .inputs()
        .iter()
        .map(|i| {
            let constraints = match &i.kind {
                InputKind::Integer { min, max } => json!({"kind":"integer","min":min,"max":max}),
                InputKind::Slider { min, max, step } => {
                    json!({"kind":"slider","min":min,"max":max,"step":step})
                }
                InputKind::Checkbox => json!({"kind":"checkbox"}),
                InputKind::Text { max_bytes } => json!({"kind":"text","max_bytes":max_bytes}),
                InputKind::Choice { options } => json!({"kind":"choice","options":options}),
            };
            json!({"name":i.name,"label":i.label,"constraints":constraints})
        })
        .collect::<Vec<_>>();
    json!({"title":form.title(),"fields":fields})
}
pub struct Host<'a> {
    form: &'a Form,
    session: Session<'a>,
}
impl<'a> Host<'a> {
    pub fn new(form: &'a Form) -> Self {
        Self {
            form,
            session: form.session(),
        }
    }
    fn response(&self, error: Option<&str>, include_schema: bool) -> Json {
        let s = self.session.snapshot();
        let values = s
            .inputs
            .iter()
            .map(|(k, v)| (k.clone(), typed(v)))
            .collect::<serde_json::Map<_, _>>();
        let outputs = s.outputs.iter().map(typed).collect::<Vec<_>>();
        let mut result = json!({"version":VERSION,"ok":error.is_none(),"error":error,"values":values,"outputs":outputs});
        if include_schema {
            result["schema"] = schema(self.form);
        }
        result
    }
    pub fn initial(&self) -> Json {
        self.response(None, true)
    }
    /// Returns None only for explicit quit. Invalid requests never mutate state.
    pub fn request(&mut self, bytes: &[u8]) -> Option<Json> {
        if bytes.len() > MAX_REQUEST {
            return Some(self.response(Some("request exceeds byte limit"), false));
        }
        let parsed = serde_json::from_slice::<Json>(bytes);
        let Ok(Json::Object(obj)) = parsed else {
            return Some(self.response(Some("invalid request"), false));
        };
        let result = match (obj.get("op").and_then(Json::as_str), obj.len()) {
            (Some("quit"), 1) => return None,
            (Some("show"), 1) => Ok(()),
            (Some("reset"), 1) => {
                self.session.reset();
                Ok(())
            }
            (Some("set"), 3) => {
                match (
                    obj.get("name").and_then(Json::as_str),
                    obj.get("value").and_then(Json::as_str),
                ) {
                    (Some(name), Some(value)) => self
                        .session
                        .apply_text(&[(name, value)])
                        .map(|_| ())
                        .map_err(|e| e.to_string()),
                    _ => Err("invalid set request".into()),
                }
            }
            _ => Err("unknown request".into()),
        };
        Some(self.response(result.as_ref().err().map(String::as_str), false))
    }
}
