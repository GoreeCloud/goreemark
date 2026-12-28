#![forbid(unsafe_code)]
//! Bounded, inert document rendering. No filesystem or network access.
use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
use std::{fmt, ops::Range};
#[cfg(feature = "programs")]
pub mod authentication;
#[cfg(feature = "programs")]
pub mod confidential;
pub mod editor;
#[cfg(all(feature = "programs", target_os = "linux"))]
pub mod editor_io;
pub mod expression;
#[cfg(all(feature = "programs", target_os = "linux"))]
pub mod file_save;
pub mod host;
pub mod identity;
pub mod layout;
pub mod media;
pub mod metadata;
pub mod migration;
pub mod package;
pub mod page;
pub mod reactive;
#[cfg(feature = "programs")]
pub mod sdk;
pub mod structure;
pub mod viewer;
pub mod visual;
use metadata::Metadata;
use structure::{Edit, Structure};

pub const MAX_SOURCE: usize = 256 * 1024;
pub const MAX_EVENTS: usize = 100_000;
pub const MAX_HTML: usize = 4 * 1024 * 1024;
pub const MARKER: &str = "<!-- goreemark:0.1 -->";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    SourceLimit,
    EventLimit,
    OutputLimit,
    InvalidUtf8,
    UnsupportedVersion,
    InvalidControl,
    InvalidMetadata,
    InvalidMedia(media::MediaError),
    InvalidStructure,
    InvalidEdit,
    InvalidComponent {
        line: usize,
    },
    InvalidCalculation {
        line: usize,
        reason: expression::CalcError,
    },
    InvalidVisual {
        line: usize,
        reason: visual::VisualError,
    },
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceLimit => write!(f, "source exceeds byte limit"),
            Self::EventLimit => write!(f, "document exceeds event limit"),
            Self::OutputLimit => write!(f, "rendered output exceeds byte limit"),
            Self::InvalidUtf8 => write!(f, "source is not UTF-8"),
            Self::UnsupportedVersion => write!(f, "unsupported GoreeMark version"),
            Self::InvalidMedia(reason) => write!(f, "image: {reason}"),
            Self::InvalidMetadata => write!(f, "invalid GoreeMark metadata"),
            Self::InvalidStructure => write!(f, "invalid parser source structure"),
            Self::InvalidEdit => write!(f, "invalid or stale source edit"),
            Self::InvalidControl => write!(f, "unsupported control character"),
            Self::InvalidVisual { line, reason } => {
                write!(f, "visual component at line {line}: {reason}")
            }
            Self::InvalidCalculation { line, reason } => {
                write!(f, "calculation at line {line}: {reason}")
            }
            Self::InvalidComponent { line } => {
                write!(f, "invalid GoreeMark component at line {line}")
            }
        }
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Markdown,
    GoreeMark01,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Note,
    Tip,
    Warning,
    Details,
    Calculation,
    DataTable,
    BarChart,
    Progress,
    Quiz,
    Image,
    Columns,
    Grid,
    Card,
    Section,
    Form,
}
impl Component {
    fn is_visual(self) -> bool {
        matches!(
            self,
            Self::DataTable
                | Self::BarChart
                | Self::Progress
                | Self::Quiz
                | Self::Image
                | Self::Columns
                | Self::Grid
                | Self::Card
                | Self::Section
                | Self::Form
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: Component,
    pub span: Range<usize>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calculation {
    pub span: Range<usize>,
    pub values: Vec<expression::Value>,
}
/// Borrows original bytes, with a lossless partition and parent-linked event index.
#[derive(Debug)]
pub struct Document<'a> {
    source: &'a str,
    body: &'a str,
    profile: Profile,
    blocks: Vec<Block>,
    calculations: Vec<Calculation>,
    visuals: Vec<visual::VisualBlock>,
    body_offset: usize,
    metadata: Metadata<'a>,
    structure: Structure,
    /// Markdown read with the same tables, strikethrough and task markers.
    extended: bool,
}
impl<'a> Document<'a> {
    pub fn source(&self) -> &'a str {
        self.source
    }
    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn components(&self) -> &[Block] {
        &self.blocks
    }

    pub fn calculations(&self) -> &[Calculation] {
        &self.calculations
    }
    pub fn visuals(&self) -> &[visual::VisualBlock] {
        &self.visuals
    }
    pub fn metadata(&self) -> &Metadata<'a> {
        &self.metadata
    }
    pub fn structure(&self) -> &Structure {
        &self.structure
    }
    /// Produces a validated candidate string without mutating the original.
    /// Profile and metadata header are protected; reparse before using.
    pub fn edited(&self, edits: &[Edit<'_>]) -> Result<String, Error> {
        let result = structure::apply(self.source, self.body_offset, edits)?;
        let candidate = Document::parse(result.as_bytes())?;
        if candidate.profile != self.profile
            || candidate.body_offset != self.body_offset
            || candidate.source[..candidate.body_offset] != self.source[..self.body_offset]
        {
            return Err(Error::InvalidEdit);
        }
        Ok(result)
    }
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::read(bytes, false)
    }
    /// A file without the profile marker, read with tables, strikethrough and task
    /// markers, as most Markdown is written. GoreeMark components stay ordinary code.
    pub fn parse_extended(bytes: &'a [u8]) -> Result<Self, Error> {
        Self::read(bytes, true)
    }
    fn read(bytes: &'a [u8], extended: bool) -> Result<Self, Error> {
        if bytes.len() > MAX_SOURCE {
            return Err(Error::SourceLimit);
        }
        let source = std::str::from_utf8(bytes).map_err(|_| Error::InvalidUtf8)?;
        if source
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
        {
            return Err(Error::InvalidControl);
        }
        let first = source
            .split('\n')
            .next()
            .unwrap_or("")
            .strip_suffix('\r')
            .unwrap_or_else(|| source.split('\n').next().unwrap_or(""));
        let (profile, body_offset) = if first == MARKER {
            (
                Profile::GoreeMark01,
                source.find('\n').map_or(source.len(), |i| i + 1),
            )
        } else if first.starts_with("<!-- goreemark:") {
            return Err(Error::UnsupportedVersion);
        } else {
            (Profile::Markdown, 0)
        };
        let (metadata, body_offset) = if profile == Profile::GoreeMark01 {
            Metadata::parse(source, body_offset)?
        } else {
            (Metadata::default(), body_offset)
        };
        let body = &source[body_offset..];
        let mut doc = Self {
            source,
            body,
            profile,
            blocks: Vec::new(),
            calculations: Vec::new(),
            visuals: Vec::new(),
            body_offset,
            metadata,
            structure: Structure::default(),
            extended,
        };
        // Parse once to validate structure and bounded event count; preserve spans.
        let mut active = None;
        let mut program = String::new();
        let mut image_count = 0;
        let mut form_count = 0;
        for (i, (event, span)) in doc.parser().into_offset_iter().enumerate() {
            if i >= MAX_EVENTS {
                return Err(Error::EventLimit);
            }
            match event {
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                    if profile == Profile::GoreeMark01 =>
                {
                    let kind = component(&info, 0).map_err(|_| Error::InvalidComponent {
                        line: source[..body_offset + span.start]
                            .bytes()
                            .filter(|&b| b == b'\n')
                            .count()
                            + 1,
                    })?;
                    if let Some(kind) = kind {
                        active = Some((kind, span.start));
                        program.clear();
                    }
                }
                Event::Text(text) if matches!(active, Some((Component::Calculation, _))) => {
                    let start = active.map(|(_, start)| start).unwrap_or(0);
                    if text.len() > expression::MAX_PROGRAM.saturating_sub(program.len()) {
                        return Err(calculation_error(
                            source,
                            body_offset + start,
                            expression::CalcError::Limit,
                        ));
                    }
                    program.push_str(&text);
                }
                Event::Text(text) if active.is_some_and(|(kind, _)| kind.is_visual()) => {
                    let start = active.map(|(_, start)| start).unwrap_or(0);
                    if text.len() > visual::MAX_PAYLOAD.saturating_sub(program.len()) {
                        return Err(visual_error(
                            source,
                            body_offset + start,
                            visual::VisualError::Limit,
                        ));
                    }
                    program.push_str(&text);
                }
                Event::End(TagEnd::CodeBlock) => {
                    if let Some((kind, start)) = active.take() {
                        if kind == Component::Calculation {
                            if doc.calculations.len() >= expression::MAX_CALCULATIONS {
                                return Err(calculation_error(
                                    source,
                                    body_offset + start,
                                    expression::CalcError::Limit,
                                ));
                            }
                            let values = expression::evaluate(&program)
                                .map_err(|e| calculation_error(source, body_offset + start, e))?;
                            doc.calculations.push(Calculation {
                                span: body_offset + start..body_offset + span.end,
                                values,
                            });
                        }
                        if kind.is_visual() {
                            if doc.visuals.len() >= visual::MAX_VISUALS {
                                return Err(visual_error(
                                    source,
                                    body_offset + start,
                                    visual::VisualError::Limit,
                                ));
                            }
                            let value = visual::parse(kind, &program)
                                .map_err(|e| visual_error(source, body_offset + start, e))?;
                            if kind == Component::Form {
                                form_count += 1;
                                if form_count > reactive::MAX_FORMS {
                                    return Err(visual_error(
                                        source,
                                        body_offset + start,
                                        visual::VisualError::Form(reactive::FormError::Limit),
                                    ));
                                }
                            }
                            if kind == Component::Image {
                                image_count += 1;
                                if image_count > media::MAX_IMAGE_REFERENCES {
                                    return Err(Error::InvalidMedia(media::MediaError::Limit));
                                }
                            }
                            doc.visuals.push(visual::VisualBlock {
                                span: body_offset + start..body_offset + span.end,
                                value,
                            });
                        }
                        doc.blocks.push(Block {
                            kind,
                            span: body_offset + start..body_offset + span.end,
                        });
                    }
                }
                _ => {}
            }
        }
        doc.structure = Structure::build(source, body_offset, doc.parser().into_offset_iter())?;
        Ok(doc)
    }
    fn parser(&self) -> Parser<'a> {
        let opts = if self.profile == Profile::GoreeMark01 || self.extended {
            Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS
        } else {
            Options::empty()
        };
        Parser::new_ext(self.body, opts)
    }

    /// Emits a standalone, script-free HTML document. All user-controlled URLs
    /// are omitted; raw HTML becomes escaped text. No external asset is loaded.
    pub fn render_html(&self) -> Result<String, Error> {
        self.render_with_package(None)
    }
    pub(crate) fn render_with_package(
        &self,
        package: Option<&package::Package>,
    ) -> Result<String, Error> {
        let mut safe = Vec::new();
        let mut embedded_bytes = 0usize;
        let mut cache = std::collections::BTreeMap::new();
        let mut active_component = None;
        let mut calculations = self.calculations.iter();
        let mut visuals = self.visuals.iter();
        for (i, event) in self.parser().enumerate() {
            if i >= MAX_EVENTS {
                return Err(Error::EventLimit);
            }
            match event {
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                    if self.profile == Profile::GoreeMark01 && info.starts_with("gmd:") =>
                {
                    let kind = component(&info, 0)?.ok_or(Error::InvalidComponent { line: 0 })?;
                    if kind.is_visual() {
                        let item = visuals.next().ok_or(Error::InvalidStructure)?;
                        if let (
                            Some(package),
                            visual::Visual::Image {
                                resource,
                                alt,
                                caption,
                            },
                        ) = (package, &item.value)
                        {
                            if !cache.contains_key(resource) {
                                let raw = package
                                    .get(&format!("resources/{resource}"))
                                    .map_err(|_| Error::InvalidMedia(media::MediaError::Missing))?;
                                let image = media::admit(raw).map_err(Error::InvalidMedia)?;
                                cache.insert(resource.clone(), image);
                            }
                            let markup = cache
                                .get(resource)
                                .ok_or(Error::InvalidStructure)?
                                .markup(alt);
                            embedded_bytes = embedded_bytes
                                .checked_add(markup.len())
                                .ok_or(Error::OutputLimit)?;
                            if embedded_bytes > media::MAX_EMBEDDED_HTML {
                                return Err(Error::OutputLimit);
                            }
                            safe.push(Event::Html(CowStr::Borrowed("<figure>")));
                            safe.push(Event::Html(CowStr::from(markup)));
                            if let Some(caption) = caption {
                                safe.push(Event::Html(CowStr::Borrowed("<figcaption>")));
                                safe.push(Event::Text(CowStr::from(caption.clone())));
                                safe.push(Event::Html(CowStr::Borrowed("</figcaption>")));
                            }
                            safe.push(Event::Html(CowStr::Borrowed("</figure>\n")));
                        } else {
                            visual::render(&item.value, &mut safe);
                        }
                        active_component = Some(kind);
                        continue;
                    }
                    let markup = match kind {
                        Component::Note => "<aside><p><strong>Note</strong></p><pre>",
                        Component::Tip => "<aside><p><strong>Tip</strong></p><pre>",
                        Component::Warning => "<aside><p><strong>Warning</strong></p><pre>",
                        Component::Details => "<details><summary>Details</summary><pre>",
                        Component::Calculation => {
                            "<section><p><strong>Calculation</strong></p><pre>"
                        }
                        _ => return Err(Error::InvalidStructure),
                    };
                    safe.push(Event::Html(CowStr::Borrowed(markup)));
                    active_component = Some(kind);
                    if kind == Component::Calculation {
                        let calculation = calculations.next().ok_or(Error::InvalidStructure)?;
                        let text = calculation
                            .values
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("\n");
                        safe.push(Event::Text(CowStr::from(text)));
                    }
                }
                Event::End(TagEnd::CodeBlock) if active_component.is_some() => {
                    let close = match active_component.take() {
                        Some(Component::Details) => "</pre></details>",
                        Some(Component::Calculation) => "</pre></section>",
                        Some(kind) if kind.is_visual() => continue,
                        _ => "</pre></aside>",
                    };
                    safe.push(Event::Html(CowStr::Borrowed(close)));
                }
                Event::Text(_)
                    if active_component
                        .is_some_and(|kind| kind == Component::Calculation || kind.is_visual()) => {
                }
                Event::Html(s) | Event::InlineHtml(s) => safe.push(Event::Text(s)),
                Event::Start(Tag::Link { .. }) | Event::End(TagEnd::Link) => {}
                Event::Start(Tag::Image { .. }) => {
                    safe.push(Event::Text(CowStr::Borrowed("[Image: ")))
                }
                Event::End(TagEnd::Image) => safe.push(Event::Text(CowStr::Borrowed("]"))),
                other => safe.push(other),
            }
        }
        let mut output = String::from("<!doctype html>\n<html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; base-uri 'none'; form-action 'none'\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>GoreeMark document</title></head><body>\n");
        if embedded_bytes > 0 {
            output = output.replace("default-src 'none';", "default-src 'none'; img-src data:;");
        }
        if self
            .visuals
            .iter()
            .any(|v| matches!(&v.value, visual::Visual::Layout(_)))
        {
            let directive = format!(
                "default-src 'none'; style-src 'sha256-{}';",
                layout::style_hash()
            );
            output = output.replace("default-src 'none';", &directive);
            output = output.replace(
                "</head>",
                &format!("<style>{}</style></head>", layout::STYLESHEET),
            );
        }
        let mut bounded = BoundedHtml(&mut output);
        html::write_html_fmt(&mut bounded, safe.into_iter()).map_err(|_| Error::OutputLimit)?;
        std::fmt::Write::write_str(&mut bounded, "</body></html>\n")
            .map_err(|_| Error::OutputLimit)?;
        Ok(output)
    }
}
fn component(info: &str, line: usize) -> Result<Option<Component>, Error> {
    if !info.starts_with("gmd:") {
        return Ok(None);
    }
    match info {
        "gmd:callout note" => Ok(Some(Component::Note)),
        "gmd:callout tip" => Ok(Some(Component::Tip)),
        "gmd:callout warning" => Ok(Some(Component::Warning)),
        "gmd:details" => Ok(Some(Component::Details)),
        "gmd:calc" => Ok(Some(Component::Calculation)),
        "gmd:table" => Ok(Some(Component::DataTable)),
        "gmd:chart bar" => Ok(Some(Component::BarChart)),
        "gmd:progress" => Ok(Some(Component::Progress)),
        "gmd:quiz" => Ok(Some(Component::Quiz)),
        "gmd:image" => Ok(Some(Component::Image)),
        "gmd:columns" => Ok(Some(Component::Columns)),
        "gmd:grid" => Ok(Some(Component::Grid)),
        "gmd:card" => Ok(Some(Component::Card)),
        "gmd:section" => Ok(Some(Component::Section)),
        "gmd:form" => Ok(Some(Component::Form)),
        _ => Err(Error::InvalidComponent { line }),
    }
}

fn calculation_error(source: &str, start: usize, reason: expression::CalcError) -> Error {
    let line = source[..start].bytes().filter(|&b| b == b'\n').count() + 1;
    Error::InvalidCalculation { line, reason }
}

fn visual_error(source: &str, start: usize, reason: visual::VisualError) -> Error {
    let line = source[..start].bytes().filter(|&b| b == b'\n').count() + 1;
    Error::InvalidVisual { line, reason }
}

struct BoundedHtml<'a>(&'a mut String);
impl std::fmt::Write for BoundedHtml<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if text.len() > MAX_HTML.saturating_sub(self.0.len()) {
            return Err(std::fmt::Error);
        }
        self.0.push_str(text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;
    #[test]
    fn output_budget_checked_before_append() {
        let mut value = "a".repeat(MAX_HTML - 1);
        let mut bounded = BoundedHtml(&mut value);
        assert!(bounded.write_str("é").is_err());
        assert_eq!(bounded.0.len(), MAX_HTML - 1);
        assert!(bounded.write_str("x").is_ok());
        assert!(bounded.write_str("y").is_err());
        assert_eq!(bounded.0.len(), MAX_HTML);
    }
}
