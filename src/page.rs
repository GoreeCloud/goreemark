//! A bounded page model for hosts that lay a document out themselves and let people
//! change it in place: nested lists, heading levels, tick boxes, where a link leads,
//! and the source bytes of every part. It holds data only. Nothing is opened, fetched
//! or executed; a host decides what a link may do.
use crate::{host::Host, viewer, visual::Visual, Component, Document, Error, Profile, MAX_EVENTS};
use pulldown_cmark::{Alignment, CodeBlockKind, Event, Tag, TagEnd};
use serde_json::{json, Map, Value as Json};
use std::{iter::Peekable, ops::Range};

pub const VERSION: u32 = 1;
pub const MAX_DEPTH: usize = 24;
pub const MAX_BLOCKS: usize = 20_000;
pub const MAX_CELLS: usize = 32_768;
pub const MAX_PAGE: usize = 8 * 1024 * 1024;
const MAX_ADDRESS: usize = 2048;

/// Only addresses that lead to a page, to a mail program, or inside this document or its
/// folder. Everything else is shown as text and leads nowhere.
fn address(raw: &str) -> Option<&str> {
    if raw.is_empty()
        || raw.len() > MAX_ADDRESS
        || raw.chars().any(|c| c.is_control() || c == '\\')
        || raw.starts_with("//")
    {
        return None;
    }
    let scheme = raw
        .find([':', '/', '?', '#'])
        .filter(|&i| raw.as_bytes()[i] == b':')
        .map(|i| raw[..i].to_ascii_lowercase());
    match scheme.as_deref() {
        None | Some("http" | "https" | "mailto") => Some(raw),
        Some(_) => None,
    }
}

#[derive(Default)]
struct Inline {
    runs: Vec<Json>,
    bold: usize,
    italic: usize,
    strike: usize,
    links: Vec<Option<String>>,
    images: usize,
    span: Option<Range<usize>>,
}
impl Inline {
    fn cover(&mut self, span: &Range<usize>) {
        let known = self.span.get_or_insert_with(|| span.clone());
        known.start = known.start.min(span.start);
        known.end = known.end.max(span.end);
    }
    fn push(&mut self, text: &str, code: bool) {
        if text.is_empty() {
            return;
        }
        let mut run = Map::new();
        for (name, on) in [
            ("b", self.bold > 0),
            ("i", self.italic > 0),
            ("x", self.strike > 0),
            ("c", code),
            ("p", self.images > 0),
        ] {
            if on {
                run.insert(name.into(), json!(true));
            }
        }
        if let Some(Some(to)) = self.links.last() {
            run.insert("a".into(), json!(to));
        }
        // Text that only differs in its place is one run.
        if let Some(Json::Object(last)) = self.runs.last_mut() {
            if last.len() == run.len() + 1 && run.iter().all(|(k, v)| last.get(k) == Some(v)) {
                if let Some(Json::String(before)) = last.get_mut("t") {
                    before.push_str(text);
                    return;
                }
            }
        }
        run.insert("t".into(), json!(text));
        self.runs.push(Json::Object(run));
    }
    /// True if the event belongs to running text.
    fn take(&mut self, event: &Event<'_>, span: &Range<usize>) -> bool {
        match event {
            Event::Start(Tag::Strong) => self.bold += 1,
            Event::End(TagEnd::Strong) => self.bold = self.bold.saturating_sub(1),
            Event::Start(Tag::Emphasis) => self.italic += 1,
            Event::End(TagEnd::Emphasis) => self.italic = self.italic.saturating_sub(1),
            Event::Start(Tag::Strikethrough) => self.strike += 1,
            Event::End(TagEnd::Strikethrough) => self.strike = self.strike.saturating_sub(1),
            Event::Start(Tag::Link { dest_url, .. }) => {
                self.links.push(address(dest_url).map(str::to_owned));
            }
            Event::End(TagEnd::Link) => {
                self.links.pop();
            }
            Event::Start(Tag::Image { .. }) => self.images += 1,
            Event::End(TagEnd::Image) => self.images = self.images.saturating_sub(1),
            Event::Code(s) => self.push(s, true),
            Event::Text(s)
            | Event::InlineMath(s)
            | Event::DisplayMath(s)
            | Event::InlineHtml(s) => self.push(s, false),
            Event::FootnoteReference(s) => self.push(&format!("[{s}]"), false),
            Event::SoftBreak => self.push(" ", false),
            Event::HardBreak => self.push("\n", false),
            _ => return false,
        }
        self.cover(span);
        true
    }
    fn finish(&mut self) -> Vec<Json> {
        self.span = None;
        std::mem::take(&mut self.runs)
    }
}

struct Reader<'d, 'a, I: Iterator<Item = (Event<'a>, Range<usize>)>> {
    doc: &'d Document<'a>,
    events: Peekable<I>,
    blocks: usize,
    cells: usize,
    form: usize,
}
impl<'a, I: Iterator<Item = (Event<'a>, Range<usize>)>> Reader<'_, 'a, I> {
    fn next(&mut self) -> Option<(Event<'a>, Range<usize>)> {
        let offset = self.doc.body_offset;
        self.events
            .next()
            .map(|(e, s)| (e, offset + s.start..offset + s.end))
    }
    fn block(&mut self, kind: &str, span: &Range<usize>, more: Json) -> Result<Json, Error> {
        self.blocks += 1;
        if self.blocks > MAX_BLOCKS {
            return Err(Error::OutputLimit);
        }
        let Json::Object(mut block) = more else {
            return Err(Error::InvalidStructure);
        };
        block.insert("kind".into(), json!(kind));
        block.insert("at".into(), json!([span.start, span.end]));
        Ok(Json::Object(block))
    }
    /// The running text up to the end of the block that has just begun.
    fn text(&mut self, end: impl Fn(&TagEnd) -> bool) -> Result<Vec<Json>, Error> {
        let mut inline = Inline::default();
        while let Some((event, span)) = self.next() {
            if matches!(&event, Event::End(tag) if end(tag)) {
                return Ok(inline.finish());
            }
            if !inline.take(&event, &span) {
                return Err(Error::InvalidStructure);
            }
        }
        Err(Error::InvalidStructure)
    }
    /// The plain content up to the end of a code or HTML block.
    fn raw(&mut self) -> Result<String, Error> {
        let mut text = String::new();
        while let Some((event, _)) = self.next() {
            match event {
                Event::End(TagEnd::CodeBlock | TagEnd::HtmlBlock) => return Ok(text),
                Event::Text(s) | Event::Html(s) => text.push_str(&s),
                _ => return Err(Error::InvalidStructure),
            }
        }
        Err(Error::InvalidStructure)
    }
    fn code(&mut self, kind: &CodeBlockKind<'_>, span: &Range<usize>) -> Result<Json, Error> {
        let text = self.raw()?;
        let Some(component) = self
            .doc
            .components()
            .iter()
            .find(|b| b.span.start == span.start)
        else {
            let language = match kind {
                CodeBlockKind::Fenced(info) => info.split_whitespace().next().unwrap_or(""),
                CodeBlockKind::Indented => "",
            };
            return self.block("code", span, json!({"language":language,"text":text}));
        };
        let name = match component.kind {
            Component::Note => "note",
            Component::Tip => "tip",
            Component::Warning => "warning",
            Component::Details => "details",
            Component::Calculation => {
                let values = self
                    .doc
                    .calculations()
                    .iter()
                    .find(|c| c.span.start == span.start)
                    .ok_or(Error::InvalidStructure)?
                    .values
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>();
                return self.block("calculation", span, json!({ "values": values }));
            }
            _ => {
                let value = &self
                    .doc
                    .visuals()
                    .iter()
                    .find(|v| v.span.start == span.start)
                    .ok_or(Error::InvalidStructure)?
                    .value;
                let mut more = viewer::visual(value, &mut self.form);
                let kind = match value {
                    // Its cells are plain text; a Markdown table has runs.
                    Visual::Table { .. } => "data",
                    Visual::Form(form) => {
                        more["state"] = Host::new(form).initial();
                        "form"
                    }
                    _ => "",
                };
                let kind = if kind.is_empty() {
                    more["kind"].as_str().unwrap_or("").to_owned()
                } else {
                    kind.to_owned()
                };
                return self.block(&kind, span, more);
            }
        };
        self.block(name, span, json!({ "text": text }))
    }
    fn table(&mut self, align: &[Alignment], span: &Range<usize>) -> Result<Json, Error> {
        let align = align
            .iter()
            .map(|a| match a {
                Alignment::None => "none",
                Alignment::Left => "left",
                Alignment::Center => "center",
                Alignment::Right => "right",
            })
            .collect::<Vec<_>>();
        let mut rows: Vec<Vec<Json>> = Vec::new();
        while let Some((event, _)) = self.next() {
            match event {
                Event::Start(Tag::TableHead | Tag::TableRow) => rows.push(Vec::new()),
                Event::End(TagEnd::TableHead | TagEnd::TableRow) => {}
                Event::Start(Tag::TableCell) => {
                    self.cells += 1;
                    if self.cells > MAX_CELLS {
                        return Err(Error::OutputLimit);
                    }
                    let cell = self.text(|t| matches!(t, TagEnd::TableCell))?;
                    rows.last_mut()
                        .ok_or(Error::InvalidStructure)?
                        .push(json!(cell));
                }
                Event::End(TagEnd::Table) => {
                    let head = if rows.is_empty() {
                        Vec::new()
                    } else {
                        rows.remove(0)
                    };
                    return self.block(
                        "table",
                        span,
                        json!({"align":align,"head":head,"rows":rows}),
                    );
                }
                _ => return Err(Error::InvalidStructure),
            }
        }
        Err(Error::InvalidStructure)
    }
    fn list(
        &mut self,
        start: Option<u64>,
        span: &Range<usize>,
        depth: usize,
    ) -> Result<Json, Error> {
        let mut items = Vec::new();
        while let Some((event, at)) = self.next() {
            match event {
                Event::Start(Tag::Item) => {
                    let mut task = None;
                    let blocks = self.blocks(depth + 1, &mut task)?;
                    items.push(self.block("item", &at, json!({"blocks":blocks,"task":task}))?);
                }
                Event::End(TagEnd::List(_)) => {
                    return self.block("list", span, json!({"start":start,"items":items}));
                }
                _ => return Err(Error::InvalidStructure),
            }
        }
        Err(Error::InvalidStructure)
    }
    /// Everything up to the end of the part that contains it, or of the document.
    fn blocks(&mut self, depth: usize, task: &mut Option<Json>) -> Result<Vec<Json>, Error> {
        if depth > MAX_DEPTH {
            return Err(Error::OutputLimit);
        }
        let mut found = Vec::new();
        // The text of a tight list item has no paragraph of its own.
        let mut loose = Inline::default();
        while let Some((event, span)) = self.next() {
            if loose.take(&event, &span) {
                continue;
            }
            if let Some(at) = loose.span.clone() {
                let runs = loose.finish();
                found.push(self.block("text", &at, json!({ "runs": runs }))?);
            }
            let block = match event {
                Event::End(_) => return Ok(found),
                Event::TaskListMarker(done) => {
                    *task = Some(json!({"done":done,"at":[span.start, span.end]}));
                    continue;
                }
                Event::Rule => self.block("rule", &span, json!({}))?,
                Event::Start(Tag::Paragraph) => {
                    // The marker of a loose item stands inside its paragraph.
                    if let Some((Event::TaskListMarker(done), at)) = self
                        .events
                        .next_if(|(e, _)| matches!(e, Event::TaskListMarker(_)))
                    {
                        let offset = self.doc.body_offset;
                        *task =
                            Some(json!({"done":done,"at":[offset + at.start, offset + at.end]}));
                    }
                    let runs = self.text(|t| matches!(t, TagEnd::Paragraph))?;
                    self.block("text", &span, json!({ "runs": runs }))?
                }
                Event::Start(Tag::Heading { level, .. }) => {
                    let runs = self.text(|t| matches!(t, TagEnd::Heading(_)))?;
                    self.block(
                        "heading",
                        &span,
                        json!({"level":level as usize,"runs":runs}),
                    )?
                }
                Event::Start(Tag::BlockQuote(_)) => {
                    let blocks = self.blocks(depth + 1, &mut None)?;
                    self.block("quote", &span, json!({ "blocks": blocks }))?
                }
                Event::Start(Tag::CodeBlock(kind)) => self.code(&kind, &span)?,
                Event::Start(Tag::HtmlBlock) => {
                    let text = self.raw()?;
                    self.block("html", &span, json!({ "text": text }))?
                }
                Event::Start(Tag::List(start)) => self.list(start, &span, depth)?,
                Event::Start(Tag::Table(align)) => self.table(&align, &span)?,
                _ => return Err(Error::InvalidStructure),
            };
            found.push(block);
        }
        if let Some(at) = loose.span.clone() {
            let runs = loose.finish();
            found.push(self.block("text", &at, json!({ "runs": runs }))?);
        }
        Ok(found)
    }
}

/// The page of an admitted document.
pub fn page(doc: &Document<'_>) -> Result<Json, Error> {
    let mut reader = Reader {
        doc,
        events: doc.parser().into_offset_iter().take(MAX_EVENTS).peekable(),
        blocks: 0,
        cells: 0,
        form: 0,
    };
    let blocks = reader.blocks(0, &mut None)?;
    let result = json!({
        "version": VERSION,
        "goreemark": doc.profile() == Profile::GoreeMark01,
        "title": doc.metadata().get(crate::metadata::Key::Title),
        "language": doc.metadata().get(crate::metadata::Key::Language),
        "body": doc.body_offset,
        "blocks": blocks,
    });
    if serde_json::to_vec(&result)
        .map_err(|_| Error::OutputLimit)?
        .len()
        > MAX_PAGE
    {
        return Err(Error::OutputLimit);
    }
    Ok(result)
}
/// Where in the source an error is, if that is known.
pub fn line(error: &Error) -> Option<usize> {
    match error {
        Error::InvalidComponent { line }
        | Error::InvalidCalculation { line, .. }
        | Error::InvalidVisual { line, .. } => Some(*line),
        _ => None,
    }
}
/// Reads source bytes for a host. The answer is JSON either way: a page, or
/// {"error","line"}. Markdown may be read with tables, strikethrough and task markers.
pub fn answer(source: &[u8], extended: bool) -> String {
    let read = if extended {
        Document::parse_extended(source)
    } else {
        Document::parse(source)
    };
    match read.and_then(|doc| page(&doc)) {
        Ok(page) => page.to_string(),
        Err(error) => json!({"error":error.to_string(),"line":line(&error)}).to_string(),
    }
}
/// The state of the form with this number (from 1) after the given entries, as JSON.
/// `entries` is a JSON list of [name, value] pairs. An entry that does not fit is
/// refused and leaves the state of the ones before it.
pub fn form(source: &[u8], number: usize, entries: &[u8]) -> String {
    let refused = |text: &str| json!({ "error": text }).to_string();
    let doc = match Document::parse(source) {
        Ok(doc) => doc,
        Err(error) => return refused(&error.to_string()),
    };
    let Some(form) = doc
        .visuals()
        .iter()
        .filter_map(|v| match &v.value {
            Visual::Form(form) => Some(form),
            _ => None,
        })
        .nth(number.wrapping_sub(1))
    else {
        return refused("form not found");
    };
    if entries.len() > 64 * 1024 {
        return refused("request exceeds byte limit");
    }
    let Ok(entries) = serde_json::from_slice::<Vec<(String, String)>>(entries) else {
        return refused("invalid request");
    };
    let mut host = Host::new(form);
    let mut state = host.initial();
    for (name, value) in entries.iter().take(256) {
        let request = json!({"op":"set","name":name,"value":value}).to_string();
        if let Some(next) = host.request(request.as_bytes()) {
            let ok = next["ok"] == json!(true);
            for (key, value) in next.as_object().into_iter().flatten() {
                state[key] = value.clone();
            }
            if !ok {
                break;
            }
        }
    }
    state.to_string()
}
