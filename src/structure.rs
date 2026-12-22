//! Lossless source partition and parent-linked semantic event index.
use crate::{Error, MAX_EVENTS, MAX_SOURCE};
use pulldown_cmark::{Event, TagEnd};
use std::{collections::BTreeSet, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Container(TagEnd),
    Text,
    Code,
    InlineMath,
    DisplayMath,
    RawHtml,
    FootnoteReference,
    SoftBreak,
    HardBreak,
    Rule,
    TaskMarker(bool),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub parent: Option<usize>,
    pub span: Range<usize>,
}
#[derive(Debug, Default)]
pub struct Structure {
    nodes: Vec<Node>,
    segments: Vec<Range<usize>>,
}
impl Structure {
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    /// Ordered, contiguous, UTF-8 byte spans covering the entire original input,
    /// including delimiters, comments, metadata and trivia.
    pub fn segments(&self) -> &[Range<usize>] {
        &self.segments
    }
    pub(crate) fn build<'a>(
        source: &str,
        offset: usize,
        events: impl Iterator<Item = (Event<'a>, Range<usize>)>,
    ) -> Result<Self, Error> {
        let mut nodes: Vec<Node> = Vec::new();
        let mut parents: Vec<usize> = Vec::new();
        let mut boundaries = BTreeSet::from([0, offset, source.len()]);
        for (i, (event, span)) in events.enumerate() {
            if i >= MAX_EVENTS {
                return Err(Error::EventLimit);
            }
            let start = offset
                .checked_add(span.start)
                .ok_or(Error::InvalidStructure)?;
            let end = offset
                .checked_add(span.end)
                .ok_or(Error::InvalidStructure)?;
            if start > end || source.get(start..end).is_none() {
                return Err(Error::InvalidStructure);
            }
            boundaries.extend([start, end]);
            let parent = parents.last().copied();
            let kind = match event {
                Event::Start(tag) => {
                    parents.push(nodes.len());
                    NodeKind::Container(tag.to_end())
                }
                Event::End(tag) => {
                    let id = parents.pop().ok_or(Error::InvalidStructure)?;
                    let node = &mut nodes[id];
                    if node.kind != NodeKind::Container(tag) {
                        return Err(Error::InvalidStructure);
                    }
                    node.span.start = node.span.start.min(start);
                    node.span.end = node.span.end.max(end);
                    continue;
                }
                Event::Text(_) => NodeKind::Text,
                Event::Code(_) => NodeKind::Code,
                Event::InlineMath(_) => NodeKind::InlineMath,
                Event::DisplayMath(_) => NodeKind::DisplayMath,
                Event::Html(_) | Event::InlineHtml(_) => NodeKind::RawHtml,
                Event::FootnoteReference(_) => NodeKind::FootnoteReference,
                Event::SoftBreak => NodeKind::SoftBreak,
                Event::HardBreak => NodeKind::HardBreak,
                Event::Rule => NodeKind::Rule,
                Event::TaskListMarker(checked) => NodeKind::TaskMarker(checked),
            };
            nodes.push(Node {
                kind,
                parent,
                span: start..end,
            });
        }
        if !parents.is_empty() {
            return Err(Error::InvalidStructure);
        }
        let points: Vec<_> = boundaries.into_iter().collect();
        let segments = points.windows(2).map(|p| p[0]..p[1]).collect();
        Ok(Self { nodes, segments })
    }
}
/// A guarded replacement. Offsets refer to the original source, not earlier edits.
#[derive(Debug, Clone)]
pub struct Edit<'a> {
    pub span: Range<usize>,
    pub expected: &'a str,
    pub replacement: &'a str,
}
pub(crate) fn apply(source: &str, body_offset: usize, edits: &[Edit<'_>]) -> Result<String, Error> {
    if edits.len() > 1024 {
        return Err(Error::InvalidEdit);
    }
    let mut end = body_offset;
    let mut previous_start = None;
    let mut length = source.len();
    for edit in edits {
        let start = edit.span.start;
        if start < end
            || previous_start == Some(start)
            || source.get(edit.span.clone()) != Some(edit.expected)
        {
            return Err(Error::InvalidEdit);
        }
        length = length
            .checked_sub(edit.expected.len())
            .and_then(|v| v.checked_add(edit.replacement.len()))
            .ok_or(Error::SourceLimit)?;
        if length > MAX_SOURCE {
            return Err(Error::SourceLimit);
        }
        previous_start = Some(start);
        end = edit.span.end;
    }
    let mut result = String::with_capacity(length);
    end = 0;
    for edit in edits {
        result.push_str(&source[end..edit.span.start]);
        result.push_str(edit.replacement);
        end = edit.span.end;
    }
    result.push_str(&source[end..]);
    Ok(result)
}
