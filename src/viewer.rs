//! Bounded source-order presentation model for trusted native hosts.
//! No document-authored URLs, markup, scripts or filesystem operations.
use crate::{host::Host, package::Package, visual::Visual, Component, Document, Error};
use pulldown_cmark::{Alignment, Event, Tag, TagEnd};
use serde_json::{json, Value as Json};

pub const MAX_BLOCKS: usize = 2048;
pub const MAX_MODEL: usize = 4 * 1024 * 1024;
pub const MAX_MEDIA: usize = 2 * 1024 * 1024;

fn push(blocks: &mut Vec<Json>, block: Json) -> Result<(), Error> {
    if blocks.len() >= MAX_BLOCKS {
        return Err(Error::OutputLimit);
    }
    blocks.push(block);
    Ok(())
}
const MAX_RUNS: usize = 8192;
/// Short rows are padded to the header width, so a small file could otherwise
/// describe a very large table.
const MAX_CELLS: usize = 8192;
#[derive(Default)]
struct Inline {
    text: String,
    runs: Vec<Json>,
    bold: usize,
    italic: usize,
    strike: usize,
    count: usize,
}
impl Inline {
    fn append(&mut self, text: &str, code: bool) -> Result<(), Error> {
        if text.is_empty() {
            return Ok(());
        }
        self.count += 1;
        if self.count > MAX_RUNS {
            return Err(Error::OutputLimit);
        }
        self.text.push_str(text);
        self.runs.push(json!({"text":text,"bold":self.bold>0,"italic":self.italic>0,"strike":self.strike>0,"code":code}));
        Ok(())
    }
    fn flush(&mut self, blocks: &mut Vec<Json>, kind: &str) -> Result<(), Error> {
        if !self.text.trim().is_empty() {
            let runs = std::mem::take(&mut self.runs);
            push(
                blocks,
                json!({"kind":kind,"text":std::mem::take(&mut self.text),"runs":runs}),
            )?;
        } else {
            self.text.clear();
            self.runs.clear();
        }
        Ok(())
    }
}
/// A Markdown table being read. Cells keep plain text and typed runs side by side.
#[derive(Default)]
struct Table {
    align: Vec<&'static str>,
    headers: Vec<Json>,
    header_runs: Vec<Json>,
    rows: Vec<Vec<Json>>,
    row_runs: Vec<Vec<Json>>,
}
impl Table {
    fn cell(&mut self, inline: &mut Inline) {
        let text = Json::from(std::mem::take(&mut inline.text));
        let runs = Json::from(std::mem::take(&mut inline.runs));
        if let (Some(row), Some(row_runs)) = (self.rows.last_mut(), self.row_runs.last_mut()) {
            row.push(text);
            row_runs.push(runs);
        } else {
            self.headers.push(text);
            self.header_runs.push(runs);
        }
    }
    fn block(self) -> Json {
        json!({"kind":"table","title":"","headers":self.headers,"rows":self.rows,"align":self.align,"header_runs":self.header_runs,"row_runs":self.row_runs})
    }
}
pub(crate) fn visual(v: &Visual, form: &mut usize) -> Json {
    match v {
        Visual::Form(f) => {
            *form += 1;
            json!({"kind":"form","title":f.title(),"index":*form})
        }
        Visual::Table {
            title,
            headers,
            rows,
        } => json!({"kind":"table","title":title,"headers":headers,"rows":rows}),
        Visual::BarChart { title, bars } => {
            json!({"kind":"chart","title":title,"bars":bars.iter().map(|b|json!({"label":b.label,"value":b.value})).collect::<Vec<_>>()})
        }
        Visual::Progress { label, value, max } => {
            json!({"kind":"progress","title":label,"value":value,"max":max})
        }
        Visual::Quiz {
            question,
            choices,
            answer,
            explanation,
        } => {
            json!({"kind":"quiz","title":question,"choices":choices,"answer":answer,"explanation":explanation})
        }
        Visual::Layout(l) => {
            json!({"kind":"layout","title":l.title,"mode":format!("{:?}",l.mode),"tracks":l.tracks.map(|t|match t{crate::layout::Tracks::Two=>2,crate::layout::Tracks::Three=>3,crate::layout::Tracks::Four=>4}).unwrap_or(1),"panels":l.panels.iter().map(|p|json!({"title":p.title,"paragraphs":p.paragraphs})).collect::<Vec<_>>()})
        }
        Visual::Image {
            resource,
            alt,
            caption,
        } => json!({"kind":"image","resource":resource,"alt":alt,"caption":caption}),
    }
}
pub fn model(doc: &Document<'_>, package: Option<&Package>) -> Result<Json, Error> {
    // A package context may only supply media for the exact admitted document.
    if package.is_some_and(|p| p.document() != doc.source().as_bytes()) {
        return Err(Error::InvalidStructure);
    }
    let mut blocks = Vec::new();
    let mut inline = Inline::default();
    let mut kind = "text";
    let mut form = 0;
    let mut skip = false;
    let mut media_bytes = 0usize;
    let mut table: Option<Table> = None;
    let mut cells = 0usize;
    for (event, span) in doc.parser().into_offset_iter() {
        let start = doc.body_offset + span.start;
        if skip {
            if matches!(event, Event::End(TagEnd::CodeBlock)) {
                skip = false;
            }
            continue;
        }
        if matches!(event, Event::Start(Tag::CodeBlock(_))) {
            if let Some(b) = doc.components().iter().find(|b| b.span.start == start) {
                inline.flush(&mut blocks, kind)?;
                kind = "text";
                let value = if let Some(v) = doc.visuals().iter().find(|v| v.span.start == start) {
                    let mut value = visual(&v.value, &mut form);
                    if let (Visual::Image { resource, .. }, Some(p)) = (&v.value, package) {
                        let bytes = p
                            .get(&format!("resources/{resource}"))
                            .map_err(|_| Error::InvalidMedia(crate::media::MediaError::Missing))?;
                        let image = crate::media::admit(bytes).map_err(Error::InvalidMedia)?;
                        let (width, height, encoded) = image.native_data();
                        media_bytes = media_bytes
                            .checked_add(encoded.len())
                            .ok_or(Error::OutputLimit)?;
                        if media_bytes > MAX_MEDIA {
                            return Err(Error::OutputLimit);
                        }
                        value["data"] = json!(encoded);
                        value["width"] = json!(width);
                        value["height"] = json!(height);
                    }
                    value
                } else if let Some(c) = doc.calculations().iter().find(|c| c.span.start == start) {
                    json!({"kind":"calculation","title":"Calculated results","values":c.values.iter().map(ToString::to_string).collect::<Vec<_>>()})
                } else {
                    // Capture normalized fence body through parser events below instead of
                    // reinterpreting source as markup.
                    kind = match b.kind {
                        Component::Note => "note",
                        Component::Tip => "tip",
                        Component::Warning => "warning",
                        Component::Details => "details",
                        _ => "code",
                    };
                    continue;
                };
                push(&mut blocks, value)?;
                skip = true;
                continue;
            }
        }
        match event {
            Event::Start(Tag::Heading { .. }) => {
                inline.flush(&mut blocks, kind)?;
                kind = "heading";
            }
            Event::Start(Tag::CodeBlock(_)) => {
                inline.flush(&mut blocks, kind)?;
                kind = "code";
            }
            Event::Start(Tag::Item) => {
                inline.flush(&mut blocks, kind)?;
                kind = "text";
                inline.append("• ", false)?;
            }
            Event::Start(Tag::Strong) => inline.bold += 1,
            Event::End(TagEnd::Strong) => inline.bold = inline.bold.saturating_sub(1),
            Event::Start(Tag::Emphasis) => inline.italic += 1,
            Event::End(TagEnd::Emphasis) => inline.italic = inline.italic.saturating_sub(1),
            Event::Start(Tag::Strikethrough) => inline.strike += 1,
            Event::End(TagEnd::Strikethrough) => inline.strike = inline.strike.saturating_sub(1),
            Event::Start(Tag::Image { .. }) => inline.append("[Image: ", false)?,
            Event::End(TagEnd::Image) => inline.append("]", false)?,
            Event::Code(s) => inline.append(&s, true)?,
            Event::Text(s)
            | Event::InlineMath(s)
            | Event::DisplayMath(s)
            | Event::Html(s)
            | Event::InlineHtml(s) => inline.append(&s, false)?,
            Event::TaskListMarker(b) => inline.append(if b { "[x] " } else { "[ ] " }, false)?,
            Event::FootnoteReference(s) => inline.append(&format!("[{s}]"), false)?,
            Event::SoftBreak | Event::HardBreak => inline.append("\n", false)?,
            Event::Rule => {
                inline.flush(&mut blocks, kind)?;
                push(&mut blocks, json!({"kind":"rule"}))?;
            }
            Event::Start(Tag::Table(columns)) => {
                inline.flush(&mut blocks, kind)?;
                kind = "text";
                table = Some(Table {
                    align: columns
                        .iter()
                        .map(|a| match a {
                            Alignment::None => "none",
                            Alignment::Left => "left",
                            Alignment::Center => "center",
                            Alignment::Right => "right",
                        })
                        .collect(),
                    ..Table::default()
                });
            }
            Event::Start(Tag::TableRow) => {
                if let Some(t) = table.as_mut() {
                    t.rows.push(Vec::new());
                    t.row_runs.push(Vec::new());
                }
            }
            Event::End(TagEnd::TableCell) => {
                cells += 1;
                if cells > MAX_CELLS {
                    return Err(Error::OutputLimit);
                }
                if let Some(t) = table.as_mut() {
                    t.cell(&mut inline);
                }
            }
            Event::End(TagEnd::Table) => {
                if let Some(t) = table.take() {
                    push(&mut blocks, t.block())?;
                }
            }
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::Item,
            ) => {
                inline.flush(&mut blocks, kind)?;
                kind = "text";
            }
            _ => {}
        }
    }
    inline.flush(&mut blocks, kind)?;
    let result = json!({"blocks":blocks,"form_count":form,"profile":format!("{:?}",doc.profile())});
    if serde_json::to_vec(&result)
        .map_err(|_| Error::OutputLimit)?
        .len()
        > MAX_MODEL
    {
        return Err(Error::OutputLimit);
    }
    Ok(result)
}

/// All sessions share the one immutable, admitted document snapshot.
pub struct Viewer<'a> {
    model: Json,
    forms: Vec<Host<'a>>,
    selected: Option<usize>,
}
impl<'a> Viewer<'a> {
    pub fn new(doc: &'a Document<'_>, package: Option<&Package>) -> Result<Self, Error> {
        let model = model(doc, package)?;
        let forms = doc
            .visuals()
            .iter()
            .filter_map(|v| match &v.value {
                Visual::Form(f) => Some(Host::new(f)),
                _ => None,
            })
            .collect::<Vec<_>>();
        Ok(Self {
            model,
            forms,
            selected: None,
        })
    }
    fn empty(&self, error: Option<&str>) -> Json {
        json!({"version":1,"ok":error.is_none(),"error":error,"values":{},"outputs":[],"schema":{},"selected":0})
    }
    pub fn initial(&self) -> Json {
        let mut r = self.empty(None);
        r["document"] = self.model.clone();
        r
    }
    pub fn request(&mut self, bytes: &[u8]) -> Option<Json> {
        if bytes.len() > crate::host::MAX_REQUEST {
            return Some(self.status(Some("request exceeds byte limit")));
        }
        let Ok(Json::Object(obj)) = serde_json::from_slice::<Json>(bytes) else {
            return Some(self.status(Some("invalid request")));
        };
        if obj.get("op").and_then(Json::as_str) == Some("select") && obj.len() == 2 {
            let index = obj
                .get("index")
                .and_then(Json::as_u64)
                .and_then(|i| usize::try_from(i).ok());
            match index {
                Some(0) => {
                    self.selected = None;
                    return Some(self.empty(None));
                }
                Some(i) if i <= self.forms.len() => {
                    self.selected = Some(i - 1);
                    return Some(self.status(None));
                }
                _ => return Some(self.status(Some("form not found"))),
            }
        }
        if obj.len() == 1 && obj.get("op").and_then(Json::as_str) == Some("quit") {
            return None;
        }
        if let Some(i) = self.selected {
            let mut response = self.forms[i].request(bytes)?;
            response["selected"] = json!(i + 1);
            return Some(response);
        }
        Some(self.status(Some("select a form first")))
    }
    fn status(&self, error: Option<&str>) -> Json {
        if let Some(i) = self.selected {
            let mut r = self.forms[i].initial();
            r["selected"] = json!(i + 1);
            if let Some(e) = error {
                r["ok"] = json!(false);
                r["error"] = json!(e);
            }
            r
        } else {
            self.empty(error)
        }
    }
}
