//! The structural layer shared by every Protos dialect.
mod core;
mod layout;
mod rendering;
mod traversing;
pub use core::{
    BoundedProtosizable, BudgetAccess, Canonicalizable, Compactable, Delimited, Delimiter,
    DelimiterGlyph, Enclosure, Error, Extent, ExtentAccess, Glyphing, ModalTextualizable,
    OutOfRange, Position, PositionAccess, PrettyPrintingMode, Problem, Protos, Protosizable,
    ReaderBudget, ReversedExtent, Separator, Spendable, Symbol, Textualizable,
};
