//! Typed, bounded, local-only presentation components.
use crate::Component;
use pulldown_cmark::{CowStr, Event};
use std::{collections::BTreeSet, fmt, ops::Range};

pub const MAX_PAYLOAD: usize = 8192;
pub const MAX_VISUALS: usize = 32;
pub const MAX_FIELD: usize = 256;
pub const MAX_COLUMNS: usize = 12;
pub const MAX_ROWS: usize = 64;
pub const MAX_BARS: usize = 32;
pub const MAX_CHOICES: usize = 8;
pub const MAX_NUMBER: u32 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualError {
    Syntax,
    Limit,
    Range,
    Duplicate,
    Form(crate::reactive::FormError),
}
impl fmt::Display for VisualError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::Form(e) = self {
            return write!(f, "{e}");
        }
        f.write_str(match self {
            Self::Syntax => "invalid visual component syntax",
            Self::Limit => "visual component resource limit exceeded",
            Self::Range => "visual component value out of range",
            Self::Form(_) => unreachable!(),
            Self::Duplicate => "duplicate visual component label",
        })
    }
}
impl std::error::Error for VisualError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    pub label: String,
    pub value: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visual {
    Form(crate::reactive::Form),
    Layout(crate::layout::Layout),
    Table {
        title: String,
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    BarChart {
        title: String,
        bars: Vec<Bar>,
    },
    Progress {
        label: String,
        value: u32,
        max: u32,
    },
    Image {
        resource: String,
        alt: String,
        caption: Option<String>,
    },
    Quiz {
        question: String,
        choices: Vec<String>,
        answer: usize,
        explanation: Option<String>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualBlock {
    pub span: Range<usize>,
    pub value: Visual,
}

fn field(s: &str) -> Result<String, VisualError> {
    if s.len() > MAX_FIELD {
        return Err(VisualError::Limit);
    }
    if s.is_empty() || s.trim() != s || s.chars().any(char::is_control) {
        return Err(VisualError::Syntax);
    }
    Ok(s.to_owned())
}
fn prefixed(line: Option<&str>, prefix: &str) -> Result<String, VisualError> {
    field(
        line.and_then(|s| s.strip_prefix(prefix))
            .ok_or(VisualError::Syntax)?,
    )
}
fn number(s: &str) -> Result<u32, VisualError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(VisualError::Syntax);
    }
    let n = s.parse::<u32>().map_err(|_| VisualError::Range)?;
    if n > MAX_NUMBER {
        return Err(VisualError::Range);
    }
    Ok(n)
}
fn cells(line: &str) -> Result<Vec<String>, VisualError> {
    let parts: Vec<_> = line.split(" | ").collect();
    if parts.len() > MAX_COLUMNS {
        return Err(VisualError::Limit);
    }
    parts
        .into_iter()
        .map(|p| {
            if p.contains('|') {
                return Err(VisualError::Syntax);
            }
            field(p)
        })
        .collect()
}
fn unique<'a>(items: impl Iterator<Item = &'a str>) -> Result<(), VisualError> {
    let mut seen = BTreeSet::new();
    for item in items {
        if !seen.insert(item) {
            return Err(VisualError::Duplicate);
        }
    }
    Ok(())
}
pub(crate) fn parse(kind: Component, input: &str) -> Result<Visual, VisualError> {
    if input.len() > MAX_PAYLOAD {
        return Err(VisualError::Limit);
    }
    let mut lines = input.lines();
    match kind {
        Component::Form => crate::reactive::Form::parse(input)
            .map(Visual::Form)
            .map_err(VisualError::Form),
        Component::Columns | Component::Grid | Component::Card | Component::Section => {
            crate::layout::parse(kind, input).map(Visual::Layout)
        }
        Component::DataTable => {
            let title = prefixed(lines.next(), "title: ")?;
            let headers = cells(lines.next().ok_or(VisualError::Syntax)?)?;
            unique(headers.iter().map(String::as_str))?;
            let mut rows = Vec::new();
            for line in lines {
                if rows.len() == MAX_ROWS {
                    return Err(VisualError::Limit);
                }
                let row = cells(line)?;
                if row.len() != headers.len() {
                    return Err(VisualError::Syntax);
                }
                rows.push(row);
            }
            if rows.is_empty() {
                return Err(VisualError::Syntax);
            }
            Ok(Visual::Table {
                title,
                headers,
                rows,
            })
        }
        Component::BarChart => {
            let title = prefixed(lines.next(), "title: ")?;
            let mut bars = Vec::new();
            for line in lines {
                if bars.len() == MAX_BARS {
                    return Err(VisualError::Limit);
                }
                let (label, raw) = line.split_once(" | ").ok_or(VisualError::Syntax)?;
                if label.contains('|') {
                    return Err(VisualError::Syntax);
                }
                bars.push(Bar {
                    label: field(label)?,
                    value: number(raw)?,
                });
            }
            if bars.is_empty() {
                return Err(VisualError::Syntax);
            }
            unique(bars.iter().map(|bar| bar.label.as_str()))?;
            Ok(Visual::BarChart { title, bars })
        }
        Component::Progress => {
            let label = prefixed(lines.next(), "label: ")?;
            let value = number(&prefixed(lines.next(), "value: ")?)?;
            let max = number(&prefixed(lines.next(), "max: ")?)?;
            if lines.next().is_some() {
                return Err(VisualError::Syntax);
            }
            if max == 0 || value > max {
                return Err(VisualError::Range);
            }
            Ok(Visual::Progress { label, value, max })
        }
        Component::Image => {
            let resource = prefixed(lines.next(), "resource: ")?;
            if !crate::package::valid_resource_name(&resource) || !resource.ends_with(".png") {
                return Err(VisualError::Syntax);
            }
            let alt = prefixed(lines.next(), "alt: ")?;
            let caption = lines
                .next()
                .map(|line| prefixed(Some(line), "caption: "))
                .transpose()?;
            if lines.next().is_some() {
                return Err(VisualError::Syntax);
            }
            Ok(Visual::Image {
                resource,
                alt,
                caption,
            })
        }
        Component::Quiz => {
            let question = prefixed(lines.next(), "question: ")?;
            let mut choices = Vec::new();
            let mut answer = None;
            let mut explanation = None;
            for line in lines {
                if answer.is_none() {
                    if let Some(choice) = line.strip_prefix("choice: ") {
                        if choices.len() == MAX_CHOICES {
                            return Err(VisualError::Limit);
                        }
                        choices.push(field(choice)?);
                    } else if let Some(raw) = line.strip_prefix("answer: ") {
                        answer = Some(number(raw)?);
                    } else {
                        return Err(VisualError::Syntax);
                    }
                } else if explanation.is_none() {
                    explanation = Some(prefixed(Some(line), "explanation: ")?);
                } else {
                    return Err(VisualError::Syntax);
                }
            }
            if choices.len() < 2 {
                return Err(VisualError::Syntax);
            }
            unique(choices.iter().map(String::as_str))?;
            let answer = answer.ok_or(VisualError::Syntax)?;
            if answer == 0 || answer as usize > choices.len() {
                return Err(VisualError::Range);
            }
            Ok(Visual::Quiz {
                question,
                choices,
                answer: answer as usize - 1,
                explanation,
            })
        }
        _ => Err(VisualError::Syntax),
    }
}

fn markup(out: &mut Vec<Event<'_>>, s: &'static str) {
    out.push(Event::Html(CowStr::Borrowed(s)));
}
fn text(out: &mut Vec<Event<'_>>, s: impl Into<String>) {
    out.push(Event::Text(CowStr::from(s.into())));
}
/// Only fixed HTML and validated numeric attributes are emitted as markup.
/// Every author-supplied string goes through the Markdown renderer's text escaping.
pub(crate) fn render(value: &Visual, out: &mut Vec<Event<'_>>) {
    match value {
        Visual::Form(form) => crate::reactive::render(form, out),
        Visual::Layout(value) => crate::layout::render(value, out),
        Visual::Table {
            title,
            headers,
            rows,
        } => {
            markup(out, "<table><caption>");
            text(out, title);
            markup(out, "</caption><thead><tr>");
            for header in headers {
                markup(out, "<th scope=\"col\">");
                text(out, header);
                markup(out, "</th>");
            }
            markup(out, "</tr></thead><tbody>");
            for row in rows {
                markup(out, "<tr>");
                for cell in row {
                    markup(out, "<td>");
                    text(out, cell);
                    markup(out, "</td>");
                }
                markup(out, "</tr>");
            }
            markup(out, "</tbody></table>\n");
        }
        Visual::BarChart { title, bars } => {
            let max = bars.iter().map(|bar| bar.value).max().unwrap_or(0).max(1);
            markup(out, "<table><caption>");
            text(out, title);
            markup(out, "</caption><thead><tr><th scope=\"col\">Category</th><th scope=\"col\">Value</th><th scope=\"col\">Relative bar</th></tr></thead><tbody>");
            for bar in bars {
                markup(out, "<tr><th scope=\"row\">");
                text(out, &bar.label);
                markup(out, "</th><td>");
                text(out, bar.value.to_string());
                markup(out, "</td><td>");
                out.push(Event::Html(CowStr::from(format!(
                    "<meter min=\"0\" max=\"{max}\" value=\"{}\" aria-hidden=\"true\"></meter>",
                    bar.value
                ))));
                markup(out, "</td></tr>");
            }
            markup(out, "</tbody></table>\n");
        }
        Visual::Progress { label, value, max } => {
            markup(out, "<p><label>");
            text(out, label);
            out.push(Event::Html(CowStr::from(format!(
                " <progress value=\"{value}\" max=\"{max}\"></progress>"
            ))));
            markup(out, "</label> ");
            text(out, format!("{value} / {max}"));
            markup(out, "</p>\n");
        }
        Visual::Image { alt, caption, .. } => {
            markup(out, "<figure><p>[Image: ");
            text(out, alt);
            markup(out, "]</p>");
            if let Some(caption) = caption {
                markup(out, "<figcaption>");
                text(out, caption);
                markup(out, "</figcaption>");
            }
            markup(out, "</figure>\n");
        }
        Visual::Quiz {
            question,
            choices,
            answer,
            explanation,
        } => {
            markup(out, "<section><p><strong>");
            text(out, question);
            markup(out, "</strong></p><ol>");
            for choice in choices {
                markup(out, "<li>");
                text(out, choice);
                markup(out, "</li>");
            }
            markup(out, "</ol><details><summary>Reveal answer</summary><p>");
            text(out, format!("{}: {}", answer + 1, choices[*answer]));
            markup(out, "</p>");
            if let Some(explanation) = explanation {
                markup(out, "<p>");
                text(out, explanation);
                markup(out, "</p>");
            }
            markup(out, "</details></section>\n");
        }
    }
}
