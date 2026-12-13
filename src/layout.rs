//! Bounded declarative text layouts. No author-supplied markup or CSS.
use crate::{visual::VisualError, Component};
use base64::{engine::general_purpose::STANDARD, Engine};
use pulldown_cmark::{CowStr, Event};
use sha2::{Digest, Sha256};

pub const MAX_PANELS: usize = 12;
pub const MAX_PARAGRAPHS: usize = 8;
pub const STYLESHEET: &str = include_str!("layout.css");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Columns,
    Grid,
    Card,
    Section,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tracks {
    Two,
    Three,
    Four,
}
impl Tracks {
    fn parse(s: &str) -> Result<Self, VisualError> {
        match s {
            "2" => Ok(Self::Two),
            "3" => Ok(Self::Three),
            "4" => Ok(Self::Four),
            _ => Err(VisualError::Range),
        }
    }
    fn count(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub title: String,
    pub paragraphs: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub mode: Mode,
    pub title: String,
    pub tracks: Option<Tracks>,
    pub panels: Vec<Panel>,
}
fn field(s: &str) -> Result<String, VisualError> {
    if s.len() > crate::visual::MAX_FIELD {
        return Err(VisualError::Limit);
    }
    if s.is_empty() || s.trim() != s || s.chars().any(char::is_control) {
        return Err(VisualError::Syntax);
    }
    Ok(s.to_owned())
}
fn take(line: Option<&str>, prefix: &str) -> Result<String, VisualError> {
    field(
        line.and_then(|l| l.strip_prefix(prefix))
            .ok_or(VisualError::Syntax)?,
    )
}
fn append(p: &mut Panel, body: &str) -> Result<(), VisualError> {
    if p.paragraphs.len() >= MAX_PARAGRAPHS {
        return Err(VisualError::Limit);
    }
    p.paragraphs.push(field(body)?);
    Ok(())
}
pub(crate) fn parse(kind: Component, input: &str) -> Result<Layout, VisualError> {
    let mode = match kind {
        Component::Columns => Mode::Columns,
        Component::Grid => Mode::Grid,
        Component::Card => Mode::Card,
        Component::Section => Mode::Section,
        _ => return Err(VisualError::Syntax),
    };
    let mut lines = input.lines();
    let title = take(lines.next(), "title: ")?;
    if matches!(mode, Mode::Card | Mode::Section) {
        let mut p = Panel {
            title: title.clone(),
            paragraphs: Vec::new(),
        };
        for l in lines {
            append(&mut p, l.strip_prefix("text: ").ok_or(VisualError::Syntax)?)?;
        }
        if p.paragraphs.is_empty() {
            return Err(VisualError::Syntax);
        }
        return Ok(Layout {
            mode,
            title,
            tracks: None,
            panels: vec![p],
        });
    }
    let tracks = Tracks::parse(&take(lines.next(), "columns: ")?)?;
    let mut panels: Vec<Panel> = Vec::new();
    for l in lines {
        if let Some(name) = l.strip_prefix("panel: ") {
            if panels.last().is_some_and(|p| p.paragraphs.is_empty()) {
                return Err(VisualError::Syntax);
            }
            if panels.len() >= MAX_PANELS {
                return Err(VisualError::Limit);
            }
            panels.push(Panel {
                title: field(name)?,
                paragraphs: Vec::new(),
            });
        } else if let Some(body) = l.strip_prefix("text: ") {
            append(panels.last_mut().ok_or(VisualError::Syntax)?, body)?;
        } else {
            return Err(VisualError::Syntax);
        }
    }
    if panels.last().is_none_or(|p| p.paragraphs.is_empty()) {
        return Err(VisualError::Syntax);
    }
    if panels.len() < 2 || (mode == Mode::Columns && panels.len() != tracks.count()) {
        return Err(VisualError::Range);
    }
    Ok(Layout {
        mode,
        title,
        tracks: Some(tracks),
        panels,
    })
}
fn markup(out: &mut Vec<Event<'_>>, s: &'static str) {
    out.push(Event::Html(CowStr::Borrowed(s)));
}
fn text(out: &mut Vec<Event<'_>>, s: &str) {
    out.push(Event::Text(CowStr::from(s.to_owned())));
}
fn paragraphs(out: &mut Vec<Event<'_>>, panel: &Panel) {
    for p in &panel.paragraphs {
        markup(out, "<p>");
        text(out, p);
        markup(out, "</p>");
    }
}
pub(crate) fn render(value: &Layout, out: &mut Vec<Event<'_>>) {
    markup(
        out,
        match value.mode {
            Mode::Card => "<section class=\"gmd-card\">",
            Mode::Section => "<section class=\"gmd-section\">",
            _ => "<section class=\"gmd-layout\">",
        },
    );
    markup(out, "<h2>");
    text(out, &value.title);
    markup(out, "</h2>");
    if let Some(tracks) = value.tracks {
        markup(
            out,
            match (value.mode, tracks) {
                (Mode::Grid, Tracks::Two) => "<div class=\"gmd-grid gmd-two\">",
                (Mode::Grid, Tracks::Three) => "<div class=\"gmd-grid gmd-three\">",
                (Mode::Grid, Tracks::Four) => "<div class=\"gmd-grid gmd-four\">",
                (_, Tracks::Two) => "<div class=\"gmd-columns gmd-two\">",
                (_, Tracks::Three) => "<div class=\"gmd-columns gmd-three\">",
                (_, Tracks::Four) => "<div class=\"gmd-columns gmd-four\">",
            },
        );
        for panel in &value.panels {
            markup(out, "<section class=\"gmd-panel\"><h3>");
            text(out, &panel.title);
            markup(out, "</h3>");
            paragraphs(out, panel);
            markup(out, "</section>");
        }
        markup(out, "</div>");
    } else if let Some(panel) = value.panels.first() {
        paragraphs(out, panel);
    }
    markup(out, "</section>\n");
}
/// CSP permits exactly the compiled stylesheet; no unsafe-inline or host URL.
pub(crate) fn style_hash() -> String {
    STANDARD.encode(Sha256::digest(STYLESHEET.as_bytes()))
}
