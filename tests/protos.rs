use protos::{
    BoundedProtosizable, Canonicalizable, Compactable, Enclosure, Extent, ExtentAccess, Position,
    PositionAccess, Protos, Protosizable, ReaderBudget, Separator, Symbol, Textualizable,
};
use std::process::Command;

fn form_extent(form: &Protos) -> Extent {
    match form {
        Protos::Headed { extent, .. }
        | Protos::Enclosed { extent, .. }
        | Protos::Opaque { extent, .. }
        | Protos::Bare { extent, .. } => *extent,
    }
}
#[test]
fn structural_forms_keep_their_own_extents() {
    let form = "Reviewer.{ 2024 17 }".protosize().expect("structure");
    assert_eq!(form.textualize(), "Reviewer.{ 2024 17 }");
    let Protos::Headed { body, .. } = &form else {
        panic!("headed")
    };
    let Protos::Enclosed {
        enclosure,
        children,
        ..
    } = body.as_ref()
    else {
        panic!("enclosed")
    };
    assert_eq!(*enclosure, Enclosure::Articulated);
    assert_eq!(children.len(), 2);
}

#[test]
fn invalid_separator_chains_remain_one_bare_run() {
    for text in [
        "a.",
        ".a",
        "a..b",
        "a.b.",
        "..",
        ".codex/agents/worker.toml",
        ".猫/龍.",
    ] {
        let form = text.protosize().expect("bare run");
        assert!(
            matches!(&form, Protos::Bare { text: value, .. } if value == text),
            "{text}: {form:?}"
        );
        assert_eq!(form.textualize(), text);
    }
}

#[test]
fn complete_separator_chains_remain_headed_with_exact_extents() {
    for text in [
        "lower.case",
        "Upper.Case",
        "a:b:c",
        "a!b!c",
        "https://example.org/a",
        "猫.龍",
        "Observed.Locks.[]",
        "Reviewer.{ 2024 17 }",
        "Some.( x )",
    ] {
        let form = text.protosize().expect("headed structure");
        assert!(matches!(&form, Protos::Headed { .. }), "{text}: {form:?}");
        assert_eq!(
            form_extent(&form),
            Extent::new(
                Position::try_from(0).unwrap(),
                Position::try_from(text.len()).unwrap()
            )
            .unwrap()
        );
        assert_eq!(form.textualize(), text);
    }
}

#[test]
fn opaque_guillemets_escape_their_closer() {
    let form = "«she said \\»no\\» and left»".protosize().expect("string");
    assert_eq!(form.textualize(), "«she said \\»no\\» and left»");
    assert!(matches!(form, Protos::Opaque { .. }));
}

#[test]
fn nested_guillemets_read_and_round_trip() {
    for (text, content) in [
        (
            "«Publish the proposal titled «The Belief Nexus made small» today»",
            "Publish the proposal titled «The Belief Nexus made small» today",
        ),
        ("«a «b «c» d» e»", "a «b «c» d» e"),
    ] {
        let form = text.protosize().expect("string");
        assert_eq!(form.textualize(), text, "{text:?}");
        let Protos::Opaque { content: read, .. } = &form else {
            panic!("{text:?} is not a guillemet string");
        };
        assert_eq!(read, content, "{text:?}");
    }
    let text = "Refused.{ «no «such» file» 2 }";
    let form = text.protosize().expect("structure");
    assert_eq!(form.textualize(), text);
}

#[test]
fn an_unbalanced_guillemet_is_escaped_and_round_trips() {
    for (text, content) in [
        ("«an unbalanced \\» inside»", "an unbalanced » inside"),
        ("«an unbalanced \\« inside»", "an unbalanced « inside"),
    ] {
        let form = text.protosize().expect("string");
        assert_eq!(form.textualize(), text, "{text:?}");
        let Protos::Opaque { content: read, .. } = &form else {
            panic!("{text:?} is not a guillemet string");
        };
        assert_eq!(read, content, "{text:?}");
    }
}

#[test]
fn a_guillemet_escape_does_not_consume_an_ordinary_backslash() {
    let form = "«path\\segment»".protosize().expect("string");
    assert_eq!(form.textualize(), "«path\\segment»");
}

#[test]
fn parentheses_enclose_child_structures() {
    let form = "( a b )".protosize().expect("parenthesis");
    assert_eq!(form.textualize(), "( a b )");
    let Protos::Enclosed {
        enclosure,
        children,
        ..
    } = &form
    else {
        panic!("{form:?} is not an enclosure");
    };
    assert_eq!(*enclosure, Enclosure::Yielding);
    assert_eq!(children.len(), 2);
    assert!(
        children
            .iter()
            .all(|child| matches!(child, Protos::Bare { .. }))
    );
}

#[test]
fn parentheses_nest() {
    let form = "( a ( b ) )".protosize().expect("nested parentheses");
    assert_eq!(form.compact(), "( a ( b ) )");
    assert_eq!(form.textualize(), "( a\n  ( b ) )");
    let Protos::Enclosed {
        enclosure: Enclosure::Yielding,
        children,
        ..
    } = &form
    else {
        panic!("{form:?} is not a parenthesis");
    };
    assert_eq!(children.len(), 2);
    assert!(matches!(
        &children[1],
        Protos::Enclosed {
            enclosure: Enclosure::Yielding,
            ..
        }
    ));
}

#[test]
fn a_parenthesis_opens_a_chain_body() {
    let form = "Sigil.( Linking Binding )".protosize().expect("headed");
    let Protos::Headed {
        head,
        separator: Separator::Period,
        body,
        ..
    } = &form
    else {
        panic!("{form:?} is not headed");
    };
    assert_eq!(head.0, "Sigil");
    let Protos::Enclosed {
        enclosure: Enclosure::Yielding,
        children,
        ..
    } = body.as_ref()
    else {
        panic!("{body:?} is not a parenthesis");
    };
    assert_eq!(children.len(), 2);
    assert_eq!(form.textualize(), "Sigil.( Linking Binding )");
}

#[test]
fn an_empty_parenthesis_is_written_tight() {
    let form = "( )".protosize().expect("empty parenthesis");
    assert_eq!(form.textualize(), "()");
    assert_eq!(form.compact(), "()");
}

#[test]
fn a_parenthesis_hangs_its_elements_like_a_bracket() {
    let text = "( Item.{ 1 } Tail )";
    let form = text.protosize().expect("parenthesis");
    assert_eq!(form.textualize(), "( Item.{ 1 }\n  Tail )");
    assert_eq!(form.compact(), text);
}

#[test]
fn guillemets_keep_parentheses_as_content() {
    for (text, content) in [("«(»", "("), ("«)»", ")"), ("«( a )»", "( a )")] {
        let form = text.protosize().expect("string");
        assert!(matches!(
            &form,
            Protos::Opaque { content: read, .. } if read == content
        ));
        assert_eq!(form.textualize(), text);
    }
}

#[test]
fn reader_budget_bounds_recursive_descent() {
    let mut budget = ReaderBudget::try_from(2).unwrap();
    assert!("{ { Ada } }".protosize_with(&mut budget).is_err());
}

#[test]
fn bounded_depth_probe_child() {
    if std::env::var_os("PROTOS_DEPTH_PROBE").is_none() {
        return;
    }
    let text = format!("{}Ada{}", "{".repeat(100_001), "}".repeat(100_001));
    let mut budget = ReaderBudget::try_from(100_002).unwrap();
    assert!(text.protosize_with(&mut budget).is_err());
}

#[test]
fn depth_is_bounded_independently_of_node_budget() {
    let text = format!("[ {}]", "Ada ".repeat(10_000));
    let mut budget = ReaderBudget::try_from(10_001).unwrap();
    let form = text.protosize_with(&mut budget).expect("wide structure");
    assert!(matches!(&form, Protos::Enclosed { children, .. } if children.len() == 10_000));
}

#[test]
fn deeply_constructed_forms_print_without_recursion() {
    let mut form = Protos::Bare {
        extent: protos::Extent::new(
            Position::try_from(0).unwrap(),
            Position::try_from(1).unwrap(),
        )
        .unwrap(),
        text: String::from("Ada"),
    };
    for _ in 0..100_001 {
        form = Protos::Headed {
            extent: protos::Extent::new(
                Position::try_from(0).unwrap(),
                Position::try_from(1).unwrap(),
            )
            .unwrap(),
            head: protos::Symbol(String::from("A")),
            constraints: None,
            separator: protos::Separator::Period,
            body: Box::new(form),
        };
    }
    let text = form.textualize();
    assert_eq!(text.len(), 200_005);
    assert!(text.ends_with("Ada"));
    drop(form);
}

#[test]
fn canonicalization_assigns_utf8_extents_without_reading() {
    let mut form = Protos::Headed {
        extent: Extent::new(
            Position::try_from(99).unwrap(),
            Position::try_from(99).unwrap(),
        )
        .unwrap(),
        head: Symbol("H".into()),
        constraints: Some(Box::new(Protos::Enclosed {
            extent: Extent::new(
                Position::try_from(99).unwrap(),
                Position::try_from(99).unwrap(),
            )
            .unwrap(),
            enclosure: Enclosure::Directional,
            children: vec![
                Protos::Bare {
                    extent: Extent::new(
                        Position::try_from(99).unwrap(),
                        Position::try_from(99).unwrap(),
                    )
                    .unwrap(),
                    text: "A".into(),
                },
                Protos::Bare {
                    extent: Extent::new(
                        Position::try_from(99).unwrap(),
                        Position::try_from(99).unwrap(),
                    )
                    .unwrap(),
                    text: "B".into(),
                },
            ],
        })),
        separator: Separator::Period,
        body: Box::new(Protos::Enclosed {
            extent: Extent::new(
                Position::try_from(99).unwrap(),
                Position::try_from(99).unwrap(),
            )
            .unwrap(),
            enclosure: Enclosure::Articulated,
            children: vec![
                Protos::Opaque {
                    extent: Extent::new(
                        Position::try_from(99).unwrap(),
                        Position::try_from(99).unwrap(),
                    )
                    .unwrap(),
                    content: "é»".into(),
                },
                Protos::Enclosed {
                    extent: Extent::new(
                        Position::try_from(99).unwrap(),
                        Position::try_from(99).unwrap(),
                    )
                    .unwrap(),
                    enclosure: Enclosure::Yielding,
                    children: vec![Protos::Bare {
                        extent: Extent::new(
                            Position::try_from(99).unwrap(),
                            Position::try_from(99).unwrap(),
                        )
                        .unwrap(),
                        text: "x".into(),
                    }],
                },
                Protos::Enclosed {
                    extent: Extent::new(
                        Position::try_from(99).unwrap(),
                        Position::try_from(99).unwrap(),
                    )
                    .unwrap(),
                    enclosure: Enclosure::Orderly,
                    children: vec![],
                },
            ],
        }),
    };
    form.canonicalize();
    let text = form.textualize();
    assert_eq!(text, "H<A B>.{ «é\\»»\n         ( x )\n         [] }");
    let Protos::Headed {
        extent,
        constraints: Some(constraints),
        body,
        ..
    } = &form
    else {
        panic!("headed form")
    };
    assert_eq!(&text[extent.start().get()..extent.end().get()], text);
    let constraints_extent = form_extent(constraints);
    assert_eq!(
        &text[constraints_extent.start().get()..constraints_extent.end().get()],
        "<A B>"
    );
    let Protos::Enclosed {
        extent, children, ..
    } = body.as_ref()
    else {
        panic!("braced body")
    };
    assert_eq!(
        &text[extent.start().get()..extent.end().get()],
        "{ «é\\»»\n         ( x )\n         [] }"
    );
    for (child, expected) in children.iter().zip(["«é\\»»", "( x )", "[]"]) {
        let child_extent = form_extent(child);
        assert_eq!(
            &text[child_extent.start().get()..child_extent.end().get()],
            expected
        );
    }
}

#[test]
fn canonicalization_is_iterative_for_wide_and_deep_structures() {
    let mut wide = Protos::Enclosed {
        extent: Extent::new(
            Position::try_from(0).unwrap(),
            Position::try_from(0).unwrap(),
        )
        .unwrap(),
        enclosure: Enclosure::Orderly,
        children: (0..5_000)
            .map(|_| Protos::Bare {
                extent: Extent::new(
                    Position::try_from(0).unwrap(),
                    Position::try_from(0).unwrap(),
                )
                .unwrap(),
                text: "é".into(),
            })
            .collect(),
    };
    wide.canonicalize();
    let wide_text = wide.textualize();
    assert_eq!(form_extent(&wide).end().get(), wide_text.len());

    let mut deep = Protos::Bare {
        extent: Extent::new(
            Position::try_from(0).unwrap(),
            Position::try_from(0).unwrap(),
        )
        .unwrap(),
        text: "x".into(),
    };
    for _ in 0..100_000 {
        deep = Protos::Headed {
            extent: Extent::new(
                Position::try_from(0).unwrap(),
                Position::try_from(0).unwrap(),
            )
            .unwrap(),
            head: Symbol("V".into()),
            constraints: None,
            separator: Separator::Period,
            body: Box::new(deep),
        };
    }
    deep.canonicalize();
    assert_eq!(
        form_extent(&deep),
        Extent::new(
            Position::try_from(0).unwrap(),
            Position::try_from(200_001).unwrap()
        )
        .unwrap()
    );
    drop(deep);
}

#[test]
fn depth_probe_is_bounded_by_memory_and_time() {
    let executable = std::env::current_exe().expect("test executable");
    let output = Command::new("sh")
        .arg("-c")
        .arg("ulimit -v 262144; exec timeout 30 \"$0\" \"$@\"")
        .arg(executable)
        .arg("--exact")
        .arg("bounded_depth_probe_child")
        .arg("--nocapture")
        .env("PROTOS_DEPTH_PROBE", "1")
        .output()
        .expect("bounded child process");
    assert!(
        output.status.success(),
        "deep reader probe failed: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn angle_brackets_remain_structural() {
    let form = "<Thing Other>".protosize().expect("structural angle");
    assert_eq!(form.textualize(), "<Thing Other>");
    assert!(matches!(
        form,
        Protos::Enclosed {
            enclosure: Enclosure::Directional,
            ..
        }
    ));
}

#[test]
fn qualified_names_are_one_structural_form() {
    let text = "Processable<[Clonable Sendable] Serializable>.[ Vector<String> ]";
    let form = text.protosize().expect("qualified headed form");
    assert_eq!(
        form.textualize(),
        "Processable<[ Clonable Sendable ] Serializable>.[ Vector<String> ]"
    );
    let Protos::Headed {
        head,
        constraints: Some(constraints),
        body,
        ..
    } = &form
    else {
        panic!("qualified heading")
    };
    assert_eq!(head.0, "Processable");
    assert!(matches!(
        constraints.as_ref(),
        Protos::Enclosed { enclosure: Enclosure::Directional, children, .. }
        if children.len() == 2
    ));
    assert!(matches!(
        body.as_ref(),
        Protos::Enclosed { children, .. }
        if matches!(children.as_slice(), [Protos::Bare { text, .. }, Protos::Enclosed { enclosure: Enclosure::Directional, .. }] if text == "Vector")
    ));
}
