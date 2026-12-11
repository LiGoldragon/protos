//! The canonical print expands vertically: a structure with more than one
//! element, one of which has a next layer, opens on its line and its elements
//! hang beneath the first, aligned; under a head the opening delimiter stays
//! with the head and the elements follow beneath, two spaces in from the head's
//! column. The closing delimiter ends the last element's line. Elements that are all leaves sit on one line, and an angled
//! enclosure stays tight against the element it follows. The text is the
//! product here, so the text is what is asserted; every expected text is
//! written out by hand.

use protos::{
    Canonicalizable, Compactable, DelimiterGlyph, Extent, ExtentAccess, ModalTextualizable,
    Position, PrettyPrintingMode, Protos, Protosizable, Textualizable,
};

/// Read the text and print it canonically, holding the print to the reading:
/// the print reads back as the read structure canonicalized, extents and all,
/// so the extents canonicalization assigns are those of this very text.
fn reprint(text: &str) -> String {
    let mut read = text
        .protosize()
        .unwrap_or_else(|error| panic!("{text:?} reads: {error}"));
    let printed = read.textualize();
    let reread = printed
        .protosize()
        .unwrap_or_else(|error| panic!("{printed:?} reads back: {error}"));
    read.canonicalize();
    assert_eq!(reread, read, "{printed:?} reads back as another structure");
    printed
}

#[test]
fn leaves_sit_on_one_line() {
    assert_eq!(reprint("{ a b }"), "{ a b }");
    assert_eq!(reprint("[ 0 42 -42 ]"), "[ 0 42 -42 ]");
    assert_eq!(reprint("[ «a b» Pending ]"), "[ «a b» Pending ]");
    assert_eq!(reprint("{}"), "{}");
}

#[test]
fn one_element_with_a_next_layer_stays_with_its_opener() {
    assert_eq!(
        reprint("[ flow:[ FlowId Voice Event ] ]"),
        "[ flow:[ FlowId Voice Event ] ]"
    );
    assert_eq!(reprint("Observed.Locks.[]"), "Observed.Locks.[]");
}

#[test]
fn several_elements_with_a_next_layer_hang_aligned_beneath_the_first() {
    assert_eq!(
        reprint("Locked.{ 442 MyLock 6329f1 [ /abs/path ] «why I hold it» }"),
        "Locked.{\n  442\n  MyLock\n  6329f1\n  [ /abs/path ]\n  «why I hold it» }"
    );
}

#[test]
fn nested_structures_hang_at_their_own_column() {
    assert_eq!(
        reprint("[ Launch.{ Voice Brief.String } Report.{ FlowId Event } ]"),
        "[ Launch.{\n    Voice\n    Brief.String }\n  Report.{ FlowId Event } ]"
    );
}

#[test]
fn an_angled_enclosure_stays_tight_against_the_element_before_it() {
    assert_eq!(
        reprint("[ Vector<Event> Result<String Integer> ]"),
        "[ Vector<Event> Result<String Integer> ]"
    );
    assert_eq!(reprint("[ a. <b> ]"), "[ a. <b> ]");
    assert_eq!(
        reprint("[ Generated.Vector<String> Checked.String ]"),
        "[ Generated.Vector<String>\n  Checked.String ]"
    );
    assert_eq!(
        reprint("{ FlowId State.[ Running Ended ] Vector<Event> }"),
        "{ FlowId\n  State.[ Running Ended ]\n  Vector<Event> }"
    );
}

#[test]
fn a_string_that_spans_lines_hangs_from_the_column_it_leaves() {
    assert_eq!(reprint("{ «one\ntwo» [ a ] }"), "{ «one\ntwo»\n  [ a ] }");
}

#[test]
fn the_compact_print_writes_every_structure_on_one_line() {
    let read = "Locked.{ 442\n MyLock [ /abs/path ]\n «why I hold it» }"
        .protosize()
        .expect("reads");
    assert_eq!(
        read.compact(),
        "Locked.{ 442 MyLock [ /abs/path ] «why I hold it» }"
    );
}

#[test]
fn canonical_extents_are_those_of_the_vertical_print() {
    let mut read = "{ a [ b ] }".protosize().expect("reads");
    read.canonicalize();
    let Protos::Enclosed {
        extent, children, ..
    } = &read
    else {
        panic!("an enclosure");
    };
    assert_eq!(
        *extent,
        Extent::new(
            Position::try_from(0).unwrap(),
            Position::try_from(13).unwrap()
        )
        .unwrap()
    );
    assert_eq!(
        protos_extent(&children[1]),
        Extent::new(
            Position::try_from(6).unwrap(),
            Position::try_from(11).unwrap()
        )
        .unwrap()
    );
}

fn protos_extent(node: &Protos) -> Extent {
    match node {
        Protos::Headed { extent, .. }
        | Protos::Enclosed { extent, .. }
        | Protos::Opaque { extent, .. }
        | Protos::Bare { extent, .. } => *extent,
    }
}

#[test]
fn white_brackets_are_structural_and_padded() {
    let source = "Outer.⟦⟦Name⟧ Container<Item>⟧";
    let canonical = "Outer.⟦\n  ⟦ Name ⟧\n  Container<Item> ⟧";
    assert_eq!(reprint(source), canonical);
    let parsed = source.protosize().unwrap();
    let Protos::Headed { body, .. } = &parsed else {
        panic!("headed white enclosure");
    };
    let Protos::Enclosed {
        enclosure,
        children,
        ..
    } = body.as_ref()
    else {
        panic!("white enclosure");
    };
    assert_eq!(*enclosure, protos::Enclosure::Formal);
    assert_eq!(children.len(), 3);
    assert!("⟦ Name ]".protosize().is_err());
    assert!("⟦ Name".protosize().is_err());
    assert_eq!(reprint("«⟦ Name ⟧»"), "«⟦ Name ⟧»");
}

#[test]
fn delimiter_glyphs_match_the_reader_boundaries() {
    for glyph in "{}[]<>⟦⟧«»();⟨⟩⟬⟭⟪⟫‹›⦃⦄⦅⦆".chars() {
        assert!(glyph.is_protos_delimiter(), "{glyph}");
    }
    for glyph in " Aa0.:".chars() {
        assert!(!glyph.is_protos_delimiter(), "{glyph}");
    }
}

#[test]
fn a_nonempty_white_enclosure_gives_its_parent_a_next_layer() {
    assert_eq!(
        reprint("{ Item ⟦ Name ⟧ Tail }"),
        "{ Item\n  ⟦ Name ⟧\n  Tail }"
    );
    assert_eq!(reprint("[ ⟦ Name ⟧ ]"), "[ ⟦ Name ⟧ ]");
    assert_eq!(reprint("{ Item ⟦⟧ Tail }"), "{ Item ⟦⟧ Tail }");
}

const PRETTY_PRINTING_MODE_TYPES: &str =
    "[ PrettyPrintingMode.[ HorizontalRoomLimited HorizontalRoomPlentiful ] ]";
const LIMITED_TYPES: &str = "[ Name.String\n  Delimiter.{\n    Name\n    OpeningDelimiter.Character\n    ClosingDelimiter.Character } ]";
const PLENTIFUL_TYPES: &str =
    "[ Name.String\n  Delimiter.{ Name OpeningDelimiter.Character ClosingDelimiter.Character } ]";

/// The structure both approved texts say, written compactly.
const DELIMITER_TYPES: &str =
    "[ Name.String Delimiter.{ Name OpeningDelimiter.Character ClosingDelimiter.Character } ]";

fn printed_in(text: &str, mode: PrettyPrintingMode) -> String {
    text.protosize()
        .unwrap_or_else(|error| panic!("{text:?} reads: {error}"))
        .textualize_in(mode)
}

#[test]
fn the_approved_mode_declaration_prints_as_approved_in_both_modes() {
    for mode in [
        PrettyPrintingMode::HorizontalRoomLimited,
        PrettyPrintingMode::HorizontalRoomPlentiful,
    ] {
        assert_eq!(
            printed_in(PRETTY_PRINTING_MODE_TYPES, mode),
            PRETTY_PRINTING_MODE_TYPES
        );
    }
}

#[test]
fn horizontal_room_limited_prints_the_approved_limited_text() {
    assert_eq!(
        printed_in(DELIMITER_TYPES, PrettyPrintingMode::HorizontalRoomLimited),
        LIMITED_TYPES
    );
    assert_eq!(reprint(DELIMITER_TYPES), LIMITED_TYPES);
}

#[test]
fn horizontal_room_plentiful_prints_the_approved_plentiful_text() {
    assert_eq!(
        printed_in(DELIMITER_TYPES, PrettyPrintingMode::HorizontalRoomPlentiful),
        PLENTIFUL_TYPES
    );
}

#[test]
fn a_head_over_a_leaf_is_a_leaf_only_in_horizontal_room_plentiful() {
    let source = "[ Some.2026 Other.String ]";
    assert_eq!(
        printed_in(source, PrettyPrintingMode::HorizontalRoomLimited),
        "[ Some.2026\n  Other.String ]"
    );
    assert_eq!(
        printed_in(source, PrettyPrintingMode::HorizontalRoomPlentiful),
        source
    );
    let deep = "[ A.B.[ x y ] z ]";
    assert_eq!(
        printed_in(deep, PrettyPrintingMode::HorizontalRoomPlentiful),
        "[ A.B.[ x y ]\n  z ]"
    );
}

#[test]
fn a_chain_of_heads_hangs_its_elements_from_the_chain_start() {
    assert_eq!(
        reprint("[ Observed.Locks.{ 442 MyLock a.b } ]"),
        "[ Observed.Locks.{\n    442\n    MyLock\n    a.b } ]"
    );
}

#[test]
fn a_structure_built_in_each_mode_reads_back_as_the_same_structure() {
    let at = Position::try_from(0).unwrap();
    let extent = Extent::new(at, at).unwrap();
    let bare = |text: &str| Protos::Bare {
        extent,
        text: text.to_string(),
    };
    let headed = |head: &str, body: Protos| Protos::Headed {
        extent,
        head: protos::Symbol(head.to_string()),
        constraints: None,
        separator: protos::Separator::Period,
        body: Box::new(body),
    };
    let enclosed = |enclosure: protos::Enclosure, children: Vec<Protos>| Protos::Enclosed {
        extent,
        enclosure,
        children,
    };
    let built = enclosed(
        protos::Enclosure::Orderly,
        vec![
            headed("Name", bare("String")),
            headed(
                "Delimiter",
                enclosed(
                    protos::Enclosure::Articulated,
                    vec![
                        bare("Name"),
                        headed("OpeningDelimiter", bare("Character")),
                        headed(
                            "Inner",
                            enclosed(
                                protos::Enclosure::Yielding,
                                vec![headed("A", bare("B")), bare("C")],
                            ),
                        ),
                    ],
                ),
            ),
        ],
    );
    for mode in [
        PrettyPrintingMode::HorizontalRoomLimited,
        PrettyPrintingMode::HorizontalRoomPlentiful,
    ] {
        let printed = built.textualize_in(mode);
        let reread = printed
            .protosize()
            .unwrap_or_else(|error| panic!("{printed:?} reads back: {error}"));
        assert_eq!(reread.compact(), built.compact(), "{mode:?}: {printed:?}");
        assert_eq!(reread.textualize_in(mode), printed, "{mode:?}");
    }
}

#[test]
fn both_modes_read_back_as_the_same_nested_unicode_structure() {
    let form = "[ 猫<龍>.{ Name [ Some.2026 Tail ] } Final.String ]"
        .protosize()
        .expect("nested constrained Unicode head reads");
    for mode in [
        PrettyPrintingMode::HorizontalRoomLimited,
        PrettyPrintingMode::HorizontalRoomPlentiful,
    ] {
        let printed = form.textualize_in(mode);
        let mut reread = printed.protosize().expect("printed structure reads");
        let mut expected = form.clone();
        expected.canonicalize();
        reread.canonicalize();
        assert_eq!(reread, expected, "{mode:?} wrote {printed:?}");
    }
}

#[test]
fn the_canonical_print_is_horizontal_room_limited() {
    let read = DELIMITER_TYPES.protosize().expect("reads");
    assert_eq!(
        read.textualize(),
        read.textualize_in(PrettyPrintingMode::HorizontalRoomLimited)
    );
}
