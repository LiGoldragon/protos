//! One iterative machine for every textual traversal of a structural tree.
//!
//! Printing, compacting, showing and canonical measurement are the same walk:
//! a node renders into pieces — literal text, line breaks, and its children as
//! further nodes — and a stack keeps the walk flat, so depth cannot exhaust
//! the machine. The rendition says what the pieces are; the sink says what is
//! done with them.
//!
//! The canonical print expands vertically. An enclosure of structures other
//! than the directional one, with more than one element, one of which has a
//! next layer, opens on its line. Its elements hang beneath the first,
//! aligned, and under a head the opener stays with the head's separator and
//! the elements follow on the lines beneath, two spaces in from the column
//! where the head starts. The closer ends the last element's line. Elements
//! that are all leaves sit on one line. An element is a node and the
//! directional enclosures that follow it tight; the print's mode says when it
//! has a next layer.

use crate::core::{Escaping, Glyphing, Separating};
use crate::core::{ExtentAccess, PositionAccess};
use crate::layout::{Advancing, Column, Grouping, HEAD_INDENT, Layered};
use crate::traversing::Structuring;
use crate::{
    Canonicalizable, Compactable, Delimiter, Enclosure, Extent, ModalTextualizable,
    PrettyPrintingMode, Protos, Textualizable,
};
use std::fmt::{self, Write};

/// One piece of a rendering.
enum Step<'a> {
    Glyph(char),
    Text(&'a str),
    Owned(String),
    Node(&'a Protos),
    /// A node that continues the chain of heads its parent began.
    Chained(&'a Protos),
    /// An enclosure that is the body of a head.
    Under(&'a Protos),
    /// The end of the node opened at this index.
    Close(usize),
    /// Elements that hang will hang at the current column.
    Mark,
    /// A new line, this many columns in from the innermost mark.
    Hang(usize),
    /// The innermost mark is done with.
    Unmark,
}

/// Where a node stands in its parent, for the print.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    Free,
    Chained,
    Under,
}

/// What a rendering makes of a tree.
enum Rendition {
    /// The text of the tree expanded vertically, as the mode says.
    Printed(PrettyPrintingMode),
    /// The text of the tree on one line.
    Compact,
    /// The one-line structural form, as a derived `Debug` would write it.
    Shown,
}

/// Where a rendering's pieces go, and what it makes of node boundaries.
trait Sinking {
    fn take(&mut self, text: &str) -> fmt::Result;
    fn take_glyph(&mut self, glyph: char) -> fmt::Result;
    /// A node begins at the current position; its index is the call count.
    fn open(&mut self);
    /// The node opened at `index` ends at the current position.
    fn close(&mut self, index: usize);
}

struct Written<'a, W: Write> {
    sink: &'a mut W,
}
impl<W: Write> Sinking for Written<'_, W> {
    fn take(&mut self, text: &str) -> fmt::Result {
        self.sink.write_str(text)
    }
    fn take_glyph(&mut self, glyph: char) -> fmt::Result {
        self.sink.write_char(glyph)
    }
    fn open(&mut self) {}
    fn close(&mut self, _index: usize) {}
}

/// The byte extents the rendering's own text would occupy.
struct Measured {
    offset: usize,
    extents: Vec<Extent>,
}
impl Sinking for Measured {
    fn take(&mut self, text: &str) -> fmt::Result {
        self.offset += text.len();
        Ok(())
    }
    fn take_glyph(&mut self, glyph: char) -> fmt::Result {
        self.offset += glyph.len_utf8();
        Ok(())
    }
    fn open(&mut self) {
        self.extents
            .push(Extent::from_offsets(self.offset, self.offset));
    }
    fn close(&mut self, index: usize) {
        let start = self.extents[index].start().get();
        self.extents[index] = Extent::from_offsets(start, self.offset);
    }
}

trait Rendering {
    /// The pieces of one node, in reading order, its children left as nodes.
    fn steps<'a>(&self, node: &'a Protos, placement: Placement) -> Vec<Step<'a>>;
    fn render<S: Sinking>(&self, root: &Protos, sink: &mut S) -> fmt::Result;
}
impl Rendering for Rendition {
    fn steps<'a>(&self, node: &'a Protos, placement: Placement) -> Vec<Step<'a>> {
        match self {
            Self::Printed(mode) => match node {
                Protos::Enclosed {
                    enclosure,
                    children,
                    ..
                } if *enclosure != Enclosure::Directional && !children.is_empty() => {
                    let elements = children.elements();
                    let hanging =
                        elements.len() > 1 && elements.iter().any(|element| element.layered(*mode));
                    let beneath = hanging && placement == Placement::Under;
                    let mut steps = vec![Step::Glyph(enclosure.opener())];
                    if beneath {
                        steps.push(Step::Hang(HEAD_INDENT));
                    } else {
                        steps.extend([Step::Glyph(' '), Step::Mark]);
                    }
                    for (index, element) in elements.into_iter().enumerate() {
                        if index > 0 {
                            steps.push(match (hanging, beneath) {
                                (false, _) => Step::Glyph(' '),
                                (true, false) => Step::Hang(0),
                                (true, true) => Step::Hang(HEAD_INDENT),
                            });
                        }
                        steps.extend(element.into_iter().map(Step::Node));
                    }
                    if !beneath {
                        steps.push(Step::Unmark);
                    }
                    steps.extend([Step::Glyph(' '), Step::Glyph(enclosure.closer())]);
                    steps
                }
                Protos::Enclosed {
                    enclosure: Enclosure::Directional,
                    children,
                    ..
                } => {
                    let mut steps = vec![Step::Glyph(Enclosure::Directional.opener())];
                    for (index, element) in children.elements().into_iter().enumerate() {
                        if index > 0 {
                            steps.push(Step::Glyph(' '));
                        }
                        steps.extend(element.into_iter().map(Step::Node));
                    }
                    steps.push(Step::Glyph(Enclosure::Directional.closer()));
                    steps
                }
                Protos::Headed {
                    head,
                    constraints,
                    separator,
                    body,
                    ..
                } => {
                    let mut steps = Vec::new();
                    if placement != Placement::Chained {
                        steps.push(Step::Mark);
                    }
                    steps.push(Step::Text(&head.0));
                    if let Some(constraints) = constraints {
                        steps.push(Step::Node(constraints));
                    }
                    steps.push(Step::Glyph(separator.glyph()));
                    steps.push(match body.as_ref() {
                        Protos::Headed { .. } => Step::Chained(body),
                        Protos::Enclosed { .. } => Step::Under(body),
                        _ => Step::Node(body),
                    });
                    if placement != Placement::Chained {
                        steps.push(Step::Unmark);
                    }
                    steps
                }
                _ => Self::Compact.steps(node, Placement::Free),
            },
            Self::Compact => match node {
                Protos::Bare { text, .. } => vec![Step::Text(text)],
                Protos::Opaque { content, .. } => {
                    let mut written = String::new();
                    Delimiter::Guillemet.print_opaque(content, &mut written);
                    vec![Step::Owned(written)]
                }
                Protos::Enclosed {
                    enclosure,
                    children,
                    ..
                } => {
                    let padded = *enclosure != Enclosure::Directional && !children.is_empty();
                    let mut steps = vec![Step::Glyph(enclosure.opener())];
                    if padded {
                        steps.push(Step::Glyph(' '));
                    }
                    for (index, child) in children.iter().enumerate() {
                        if index > 0 {
                            steps.push(Step::Glyph(' '));
                        }
                        steps.push(Step::Node(child));
                    }
                    if padded {
                        steps.push(Step::Glyph(' '));
                    }
                    steps.push(Step::Glyph(enclosure.closer()));
                    steps
                }
                Protos::Headed {
                    head,
                    constraints,
                    separator,
                    body,
                    ..
                } => {
                    let mut steps = vec![Step::Text(&head.0)];
                    if let Some(constraints) = constraints {
                        steps.push(Step::Node(constraints));
                    }
                    steps.push(Step::Glyph(separator.glyph()));
                    steps.push(Step::Node(body));
                    steps
                }
            },
            Self::Shown => match node {
                Protos::Bare { extent, text } => vec![Step::Owned(format!(
                    "Bare {{ extent: {extent:?}, text: {text:?} }}"
                ))],
                Protos::Opaque { extent, content } => vec![Step::Owned(format!(
                    "Opaque {{ extent: {extent:?}, content: {content:?} }}"
                ))],
                Protos::Enclosed {
                    extent,
                    enclosure,
                    children,
                } => {
                    let mut steps = vec![Step::Owned(format!(
                        "Enclosed {{ extent: {extent:?}, enclosure: {enclosure:?}, children: ["
                    ))];
                    for (index, child) in children.iter().enumerate() {
                        if index > 0 {
                            steps.push(Step::Text(", "));
                        }
                        steps.push(Step::Node(child));
                    }
                    steps.push(Step::Text("] }"));
                    steps
                }
                Protos::Headed {
                    extent,
                    head,
                    constraints,
                    separator,
                    body,
                } => {
                    let mut steps = vec![Step::Owned(format!(
                        "Headed {{ extent: {extent:?}, head: {head:?}, constraints: "
                    ))];
                    match constraints {
                        Some(constraints) => {
                            steps.push(Step::Text("Some("));
                            steps.push(Step::Node(constraints));
                            steps.push(Step::Text(")"));
                        }
                        None => steps.push(Step::Text("None")),
                    }
                    steps.push(Step::Owned(format!(", separator: {separator:?}, body: ")));
                    steps.push(Step::Node(body));
                    steps.push(Step::Text(" }"));
                    steps
                }
            },
        }
    }
    fn render<S: Sinking>(&self, root: &Protos, sink: &mut S) -> fmt::Result {
        let mut steps = vec![Step::Node(root)];
        let mut opened = 0usize;
        let mut column = Column { glyphs: 0 };
        let mut marks: Vec<usize> = Vec::new();
        while let Some(step) = steps.pop() {
            let placement = match &step {
                Step::Chained(_) => Placement::Chained,
                Step::Under(_) => Placement::Under,
                _ => Placement::Free,
            };
            match step {
                Step::Glyph(glyph) => {
                    column.pass_glyph(glyph);
                    sink.take_glyph(glyph)?
                }
                Step::Text(text) => {
                    column.pass(text);
                    sink.take(text)?
                }
                Step::Owned(text) => {
                    column.pass(&text);
                    sink.take(&text)?
                }
                Step::Mark => marks.push(column.glyphs),
                Step::Unmark => {
                    marks.pop();
                }
                Step::Hang(offset) => {
                    let indent = marks.last().copied().unwrap_or(0) + offset;
                    let line = format!("\n{}", " ".repeat(indent));
                    column.pass(&line);
                    sink.take(&line)?
                }
                Step::Close(index) => sink.close(index),
                Step::Node(node) | Step::Chained(node) | Step::Under(node) => {
                    let index = opened;
                    opened += 1;
                    sink.open();
                    steps.push(Step::Close(index));
                    steps.extend(self.steps(node, placement).into_iter().rev());
                }
            }
        }
        Ok(())
    }
}

/// Take the measured extents, in the order the rendering opened the nodes.
trait Settling {
    fn settle(&mut self, extents: &[Extent]);
}
impl Settling for Protos {
    fn settle(&mut self, extents: &[Extent]) {
        let mut work = vec![self];
        let mut measured = extents.iter();
        while let Some(node) = work.pop() {
            *node.extent_mut() = *measured.next().expect("one extent for every node");
            work.extend(node.children_mut().into_iter().rev());
        }
    }
}

impl Textualizable for Protos {
    fn textualize(&self) -> String {
        self.textualize_in(PrettyPrintingMode::default())
    }
}
impl ModalTextualizable for Protos {
    fn textualize_in(&self, mode: PrettyPrintingMode) -> String {
        let mut text = String::new();
        Rendition::Printed(mode)
            .render(self, &mut Written { sink: &mut text })
            .expect("a String accepts every write");
        text
    }
}
impl Compactable for Protos {
    fn compact(&self) -> String {
        let mut text = String::new();
        Rendition::Compact
            .render(self, &mut Written { sink: &mut text })
            .expect("a String accepts every write");
        text
    }
}
impl Canonicalizable for Protos {
    fn canonicalize(&mut self) {
        let mut measured = Measured {
            offset: 0,
            extents: Vec::new(),
        };
        Rendition::Printed(PrettyPrintingMode::default())
            .render(self, &mut measured)
            .expect("measuring accepts every write");
        self.settle(&measured.extents);
    }
}
impl fmt::Debug for Protos {
    /// The one-line form, whatever the alternate flag asks: an indented form
    /// would carry a built tree's unbounded depth into the output.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Rendition::Shown.render(self, &mut Written { sink: formatter })
    }
}
