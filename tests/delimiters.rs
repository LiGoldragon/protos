//! The twelve delimiters and the enclosures written between them: the six
//! enclosures of structures that have no older name read, nest, print and
//! round-trip as brackets do.

use protos::{
    Canonicalizable, Compactable, Delimited, Delimiter, DelimiterGlyph, Enclosure, Glyphing,
    Problem, Protos, Protosizable, Textualizable,
};

/// Every enclosure, each with its delimiter and glyphs, in the vision's order.
const ENCLOSURES: [(Enclosure, Delimiter, char, char); 12] = [
    (Enclosure::Articulated, Delimiter::Brace, '{', '}'),
    (Enclosure::Orderly, Delimiter::Bracket, '[', ']'),
    (Enclosure::Formal, Delimiter::WhiteBracket, '⟦', '⟧'),
    (Enclosure::Directional, Delimiter::Angle, '<', '>'),
    (Enclosure::Echoing, Delimiter::Guillemet, '«', '»'),
    (Enclosure::Yielding, Delimiter::Parenthesis, '(', ')'),
    (Enclosure::Faceted, Delimiter::MathAngle, '⟨', '⟩'),
    (Enclosure::Shielded, Delimiter::WhiteTortoiseShell, '⟬', '⟭'),
    (Enclosure::Nested, Delimiter::DoubleAngle, '⟪', '⟫'),
    (Enclosure::Glancing, Delimiter::SingleGuillemet, '‹', '›'),
    (Enclosure::Ceremonial, Delimiter::WhiteBrace, '⦃', '⦄'),
    (Enclosure::Enveloping, Delimiter::WhiteParenthesis, '⦅', '⦆'),
];

/// The six enclosures this version adds, with their glyphs.
const NEW: [(Enclosure, char, char); 6] = [
    (Enclosure::Faceted, '⟨', '⟩'),
    (Enclosure::Shielded, '⟬', '⟭'),
    (Enclosure::Nested, '⟪', '⟫'),
    (Enclosure::Glancing, '‹', '›'),
    (Enclosure::Ceremonial, '⦃', '⦄'),
    (Enclosure::Enveloping, '⦅', '⦆'),
];

fn read(text: &str) -> Protos {
    text.protosize()
        .unwrap_or_else(|error| panic!("{text:?} reads: {error}"))
}
fn problem(text: &str) -> Problem {
    text.protosize().expect_err("the text is refused").problem
}
fn children(form: &Protos) -> &[Protos] {
    match form {
        Protos::Enclosed { children, .. } => children,
        other => panic!("{other:?} is not an enclosure"),
    }
}
fn enclosure(form: &Protos) -> Enclosure {
    match form {
        Protos::Enclosed { enclosure, .. } => *enclosure,
        other => panic!("{other:?} is not an enclosure"),
    }
}
/// Print and compact, read each back: the structure is kept in both prints.
/// Returns the canonical print.
fn round_trips(text: &str) -> String {
    let mut form = read(text);
    form.canonicalize();
    let printed = form.textualize();
    assert_eq!(read(&printed), form, "{printed:?}");
    let compact = form.compact();
    let mut again = read(&compact);
    again.canonicalize();
    assert_eq!(again, form, "{compact:?}");
    printed
}

#[test]
fn every_enclosure_has_its_delimiter_and_glyphs() {
    assert_eq!(Delimiter::SHAPES.len(), 12);
    assert_eq!(Enclosure::SHAPES.len(), 12);
    for (index, (enclosure, delimiter, opener, closer)) in ENCLOSURES.into_iter().enumerate() {
        assert_eq!(enclosure.delimiter(), delimiter);
        assert_eq!(Delimiter::SHAPES[index], delimiter);
        assert_eq!(Enclosure::SHAPES[index], enclosure);
        assert_eq!(delimiter.opener(), opener);
        assert_eq!(delimiter.closer(), closer);
        assert_eq!(enclosure.opener(), opener);
        assert_eq!(enclosure.closer(), closer);
        assert_eq!(Delimiter::opening(opener), Some(delimiter));
        assert_eq!(Enclosure::opening(opener), Some(enclosure));
        assert_eq!(Delimiter::opening(closer), None);
        assert!(Delimiter::closes(closer));
        assert!(!Delimiter::closes(opener));
        assert!(Enclosure::closes(closer));
    }
    assert_eq!(Delimiter::opening('a'), None);
}

#[test]
fn each_new_pair_reads_its_children() {
    for (kind, opener, closer) in NEW {
        let text = format!("{opener} a {opener} b {closer} {closer}");
        let form = read(&text);
        assert_eq!(enclosure(&form), kind, "{text:?}");
        let parts = children(&form);
        assert_eq!(parts.len(), 2, "{text:?}");
        assert_eq!(enclosure(&parts[1]), kind, "{text:?}");
        assert_eq!(children(&parts[1]).len(), 1, "{text:?}");
        let tight = format!("{opener}a b{closer}");
        assert_eq!(children(&read(&tight)).len(), 2, "{tight:?}");
        let empty = format!("{opener}{closer}");
        assert!(children(&read(&empty)).is_empty(), "{empty:?}");
        let mixed = format!("[ {opener} a {closer} {{ b }} ]");
        assert_eq!(children(&read(&mixed)).len(), 2, "{mixed:?}");
    }
}

#[test]
fn each_new_pair_prints_spaced_and_empty_tight() {
    for (_, opener, closer) in NEW {
        assert_eq!(
            round_trips(&format!("{opener}a b{closer}")),
            format!("{opener} a b {closer}")
        );
        assert_eq!(
            round_trips(&format!("{opener}   {closer}")),
            format!("{opener}{closer}")
        );
        let nested = format!("{opener} a {opener} b {closer} {closer}");
        assert_eq!(
            round_trips(&nested),
            format!("{opener} a\n  {opener} b {closer} {closer}")
        );
        assert_eq!(read(&nested).compact(), nested);
        assert_eq!(
            read(&format!("{opener}{closer}")).compact(),
            format!("{opener}{closer}")
        );
    }
}

#[test]
fn each_new_pair_is_laid_out_as_a_bracket() {
    for (_, opener, closer) in NEW {
        // A non-empty one has a next layer, so its parent's elements hang.
        assert_eq!(
            round_trips(&format!("{{ a {opener} b {closer} c }}")),
            format!("{{ a\n  {opener} b {closer}\n  c }}")
        );
        // An empty one has none.
        assert_eq!(
            round_trips(&format!("{{ a {opener}{closer} c }}")),
            format!("{{ a {opener}{closer} c }}")
        );
        // Its own elements hang by the same rule.
        assert_eq!(
            round_trips(&format!("{opener} A.{{ 1 }} b {closer}")),
            format!("{opener} A.{{ 1 }}\n  b {closer}")
        );
    }
}

#[test]
fn each_new_pair_is_a_body_after_a_separator() {
    for (kind, opener, closer) in NEW {
        let text = format!("Locks.{opener} a b {closer}");
        let form = read(&text);
        let Protos::Headed { body, .. } = &form else {
            panic!("{text:?} is not headed: {form:?}");
        };
        assert_eq!(enclosure(body), kind, "{text:?}");
        assert_eq!(children(body).len(), 2, "{text:?}");
        assert_eq!(round_trips(&text), text);
        for separator in ['!', ':'] {
            let text = format!("Locks{separator}{opener}a{closer}");
            let form = read(&text);
            let Protos::Headed { body, .. } = &form else {
                panic!("{text:?} is not headed");
            };
            assert_eq!(enclosure(body), kind, "{text:?}");
        }
        let empty = format!("Locks.{opener}{closer}");
        assert_eq!(round_trips(&empty), empty);
    }
}

#[test]
fn each_new_glyph_ends_a_bare_run() {
    for (kind, opener, closer) in NEW {
        let text = format!("{{ ab{opener}c{closer}d }}");
        let form = read(&text);
        let parts = children(&form);
        assert_eq!(parts.len(), 3, "{text:?}");
        assert_eq!(enclosure(&parts[1]), kind, "{text:?}");
        assert!(opener.is_protos_delimiter());
        assert!(closer.is_protos_delimiter());
    }
}

#[test]
fn every_opener_reports_its_delimiter_when_unclosed() {
    for (_, delimiter, opener, _) in ENCLOSURES {
        assert_eq!(
            problem(&format!("{opener} a")),
            Problem::Unclosed(delimiter)
        );
    }
}

#[test]
fn each_new_pair_refuses_an_unclosed_and_a_stray_closer() {
    for (_, opener, closer) in NEW {
        assert_eq!(
            problem(&format!("{{ {opener} a }}")),
            Problem::Unexpected('}')
        );
        assert_eq!(problem(&format!("{closer}")), Problem::Unexpected(closer));
        assert_eq!(
            problem(&format!("[ a {closer} ]")),
            Problem::Unexpected(closer)
        );
        // A pair closed by another's closer is refused too.
        let other = if closer == '⦆' { '⦄' } else { '⦆' };
        assert_eq!(
            problem(&format!("{opener} a {other}")),
            Problem::Unexpected(other)
        );
    }
}

#[test]
fn guillemets_stay_opaque_and_hold_the_new_glyphs_as_content() {
    for (_, opener, closer) in NEW {
        let text = format!("«{opener} a {closer} ( {{»");
        let form = read(&text);
        let Protos::Opaque { content, .. } = &form else {
            panic!("{text:?} is opaque");
        };
        assert_eq!(*content, format!("{opener} a {closer} ( {{"));
        assert_eq!(round_trips(&text), text);
    }
    assert!(matches!(read("« a »"), Protos::Opaque { .. }));
}

#[test]
fn directional_keeps_its_tight_print_and_constraint_role() {
    assert_eq!(round_trips("A<B C>.{ 1 }"), "A<B C>.{ 1 }");
    assert_eq!(round_trips("[ Vector<Event> ]"), "[ Vector<Event> ]");
    let form = read("A<B>.C");
    let Protos::Headed { constraints, .. } = &form else {
        panic!("headed");
    };
    assert_eq!(
        enclosure(constraints.as_deref().expect("constraints")),
        Enclosure::Directional
    );
}
