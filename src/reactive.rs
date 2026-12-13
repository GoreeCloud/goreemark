//! Typed local form sessions. No IO, host calls, persistence or author scripts.
use crate::expression::{self, CalcError, Value};
use pulldown_cmark::{CowStr, Event};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_INPUTS: usize = 16;
pub const MAX_OPTIONS: usize = 8;
pub const MAX_INPUT_TEXT: usize = 256;
pub const MAX_FORMS: usize = 8;
pub const MAX_NUMBER: i64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormError {
    Syntax,
    Limit,
    Range,
    Duplicate,
    UnknownInput,
    Type,
    Calculation(CalcError),
}
impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Calculation(e) => write!(f, "form calculation: {e}"),
            _ => f.write_str(match self {
                Self::Syntax => "invalid form syntax",
                Self::Limit => "form limit exceeded",
                Self::Range => "form value out of range",
                Self::Duplicate => "duplicate form input",
                Self::UnknownInput => "unknown form input",
                Self::Type => "form input type mismatch",
                Self::Calculation(_) => unreachable!(),
            }),
        }
    }
}
impl std::error::Error for FormError {}
impl From<CalcError> for FormError {
    fn from(e: CalcError) -> Self {
        Self::Calculation(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputKind {
    Integer { min: i64, max: i64 },
    Slider { min: i64, max: i64, step: i64 },
    Checkbox,
    Text { max_bytes: usize },
    Choice { options: Vec<String> },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub name: String,
    pub label: String,
    pub kind: InputKind,
    pub default: Value,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    title: String,
    inputs: Vec<Input>,
    program: String,
    defaults: Vec<Value>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub inputs: BTreeMap<String, Value>,
    pub outputs: Vec<Value>,
}
#[derive(Debug)]
pub struct Session<'a> {
    form: &'a Form,
    current: Snapshot,
}

fn field(s: &str) -> Result<String, FormError> {
    if s.len() > MAX_INPUT_TEXT {
        return Err(FormError::Limit);
    }
    if s.is_empty() || s.trim() != s || s.contains('|') || s.chars().any(char::is_control) {
        return Err(FormError::Syntax);
    }
    Ok(s.to_owned())
}
fn int(s: &str) -> Result<i64, FormError> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FormError::Syntax);
    }
    let n = s.parse::<i64>().map_err(|_| FormError::Range)?;
    if !(-MAX_NUMBER..=MAX_NUMBER).contains(&n) {
        return Err(FormError::Range);
    }
    Ok(n)
}
fn boolean(s: &str) -> Result<bool, FormError> {
    match s {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(FormError::Type),
    }
}
impl Input {
    pub fn parse_value(&self, raw: &str) -> Result<Value, FormError> {
        if raw.len() > MAX_INPUT_TEXT {
            return Err(FormError::Limit);
        }
        let value = match self.kind {
            InputKind::Integer { .. } | InputKind::Slider { .. } => Value::Integer(int(raw)?),
            InputKind::Checkbox => Value::Boolean(boolean(raw)?),
            InputKind::Text { .. } | InputKind::Choice { .. } => Value::Text(raw.to_owned()),
        };
        self.validate(&value)?;
        Ok(value)
    }
    fn validate(&self, v: &Value) -> Result<(), FormError> {
        match (&self.kind, v) {
            (InputKind::Integer { min, max }, Value::Integer(n)) if (min..=max).contains(&n) => {
                Ok(())
            }
            (InputKind::Slider { min, max, step }, Value::Integer(n))
                if (min..=max).contains(&n)
                    && *step > 0
                    && n.checked_sub(*min).is_some_and(|delta| delta % step == 0) =>
            {
                Ok(())
            }
            (InputKind::Checkbox, Value::Boolean(_)) => Ok(()),
            (InputKind::Text { max_bytes }, Value::Text(s))
                if s.len() <= *max_bytes && !s.chars().any(char::is_control) =>
            {
                Ok(())
            }
            (InputKind::Choice { options }, Value::Text(s)) if options.contains(s) => Ok(()),
            (InputKind::Integer { .. } | InputKind::Slider { .. }, Value::Integer(_))
            | (InputKind::Text { .. } | InputKind::Choice { .. }, Value::Text(_)) => {
                Err(FormError::Range)
            }
            _ => Err(FormError::Type),
        }
    }
}
fn parse_input(line: &str) -> Result<Input, FormError> {
    let parts: Vec<_> = line.split(" | ").collect();
    let (kind, name) = parts
        .first()
        .and_then(|s| s.split_once(' '))
        .ok_or(FormError::Syntax)?;
    if !expression::identifier(name) || expression::reserved(name) {
        return Err(FormError::Syntax);
    }
    let label = field(parts.get(1).ok_or(FormError::Syntax)?)?;
    let (kind, default) = match (kind, parts.as_slice()) {
        ("integer", [_, _, min, max, default]) => {
            let (min, max) = (int(min)?, int(max)?);
            if min > max {
                return Err(FormError::Range);
            }
            (InputKind::Integer { min, max }, *default)
        }
        ("slider", [_, _, min, max, step, default]) => {
            let (min, max, step) = (int(min)?, int(max)?, int(step)?);
            if min >= max || step <= 0 || (max - min) % step != 0 {
                return Err(FormError::Range);
            }
            (InputKind::Slider { min, max, step }, *default)
        }
        ("checkbox", [_, _, default]) => (InputKind::Checkbox, *default),
        ("text", [_, _, max, default]) => {
            let max = int(max)?;
            if !(1..=MAX_INPUT_TEXT as i64).contains(&max) {
                return Err(FormError::Range);
            }
            (
                InputKind::Text {
                    max_bytes: max as usize,
                },
                *default,
            )
        }
        ("choice", [_, _, default, options @ ..]) => {
            if !(2..=MAX_OPTIONS).contains(&options.len()) {
                return Err(FormError::Range);
            }
            let options = options
                .iter()
                .map(|s| field(s))
                .collect::<Result<Vec<_>, _>>()?;
            if options.iter().collect::<BTreeSet<_>>().len() != options.len() {
                return Err(FormError::Duplicate);
            }
            (InputKind::Choice { options }, *default)
        }
        _ => return Err(FormError::Syntax),
    };
    let mut input = Input {
        name: name.to_owned(),
        label,
        kind,
        default: Value::Boolean(false),
    };
    input.default = input.parse_value(default)?;
    Ok(input)
}
impl Form {
    pub(crate) fn parse(payload: &str) -> Result<Self, FormError> {
        if payload.len() > crate::visual::MAX_PAYLOAD {
            return Err(FormError::Limit);
        }
        let mut lines = payload.lines();
        let title = field(
            lines
                .next()
                .and_then(|l| l.strip_prefix("title: "))
                .ok_or(FormError::Syntax)?,
        )?;
        let mut inputs = Vec::new();
        let mut names = BTreeSet::new();
        let mut program = String::new();
        for line in lines {
            if let Some(raw) = line.strip_prefix("input ") {
                if !program.is_empty() {
                    return Err(FormError::Syntax);
                }
                if inputs.len() >= MAX_INPUTS {
                    return Err(FormError::Limit);
                }
                let input = parse_input(raw)?;
                if !names.insert(input.name.clone()) {
                    return Err(FormError::Duplicate);
                }
                inputs.push(input);
            } else if line.starts_with("let ") || line.starts_with("show ") {
                program.push_str(line);
                program.push('\n');
            } else {
                return Err(FormError::Syntax);
            }
        }
        if inputs.is_empty() {
            return Err(FormError::Syntax);
        }
        let mut form = Self {
            title,
            inputs,
            program,
            defaults: Vec::new(),
        };
        form.defaults = form.compute(&form.initial_values())?;
        Ok(form)
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
    }
    pub fn defaults(&self) -> &[Value] {
        &self.defaults
    }
    fn initial_values(&self) -> BTreeMap<String, Value> {
        self.inputs
            .iter()
            .map(|i| (i.name.clone(), i.default.clone()))
            .collect()
    }
    fn compute(&self, inputs: &BTreeMap<String, Value>) -> Result<Vec<Value>, FormError> {
        let vars = inputs
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        Ok(expression::evaluate_seeded(&self.program, vars)?)
    }
    pub fn session(&self) -> Session<'_> {
        Session {
            form: self,
            current: Snapshot {
                inputs: self.initial_values(),
                outputs: self.defaults.clone(),
            },
        }
    }
}
impl Session<'_> {
    pub fn snapshot(&self) -> &Snapshot {
        &self.current
    }
    pub fn reset(&mut self) {
        self.current = self.form.session().current;
    }
    /// Validate and recompute all outputs before committing any state.
    pub fn apply(&mut self, updates: &[(&str, Value)]) -> Result<&Snapshot, FormError> {
        if updates.len() > MAX_INPUTS {
            return Err(FormError::Limit);
        }
        let mut candidate = self.current.inputs.clone();
        let mut seen = BTreeSet::new();
        for (name, value) in updates {
            if !seen.insert(*name) {
                return Err(FormError::Duplicate);
            }
            let input = self
                .form
                .inputs
                .iter()
                .find(|i| i.name == *name)
                .ok_or(FormError::UnknownInput)?;
            input.validate(value)?;
            candidate.insert((*name).to_owned(), value.clone());
        }
        let outputs = self.form.compute(&candidate)?;
        self.current = Snapshot {
            inputs: candidate,
            outputs,
        };
        Ok(&self.current)
    }
    pub fn apply_text(&mut self, updates: &[(&str, &str)]) -> Result<&Snapshot, FormError> {
        if updates.len() > MAX_INPUTS {
            return Err(FormError::Limit);
        }
        let parsed = updates
            .iter()
            .map(|(name, raw)| {
                let input = self
                    .form
                    .inputs
                    .iter()
                    .find(|i| i.name == *name)
                    .ok_or(FormError::UnknownInput)?;
                Ok((*name, input.parse_value(raw)?))
            })
            .collect::<Result<Vec<_>, FormError>>()?;
        self.apply(&parsed)
    }
}
fn markup(out: &mut Vec<Event<'_>>, s: &'static str) {
    out.push(Event::Html(CowStr::Borrowed(s)));
}
fn text(out: &mut Vec<Event<'_>>, s: impl Into<String>) {
    out.push(Event::Text(CowStr::from(s.into())));
}
pub(crate) fn render(form: &Form, out: &mut Vec<Event<'_>>) {
    markup(out, "<section><h2>");
    text(out, &form.title);
    markup(out, "</h2><p>Static form preview (default values)</p><dl>");
    for i in &form.inputs {
        markup(out, "<dt>");
        text(out, &i.label);
        markup(out, "</dt><dd>");
        text(out, i.default.to_string());
        markup(out, "</dd>");
    }
    markup(out, "</dl><p><strong>Results</strong></p><ol>");
    for v in &form.defaults {
        markup(out, "<li>");
        text(out, v.to_string());
        markup(out, "</li>");
    }
    markup(out, "</ol></section>\n");
}
