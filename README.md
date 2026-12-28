# protos

The universal structural substrate. Protos is only about structure: it owns the
one character reader and the one character writer every dialect shares, and it
knows nothing of struct, vector, integer or string. What a structure means is
said by the dialect.

## Layers

Text, Protos, Concept, Composition. Text descends into structure and a
composition ascends back to text. A capability is named by the layer it goes to.

| capability | kind | goes to | borne by |
|---|---|---|---|
| `protosize` | `Protosizable` | Protos | `str`, `String` (may error); a dialect's concept (cannot) |
| `protosize_with` | `BoundedProtosizable` | Protos | `str`, `String`, under a caller's `ReaderBudget`, which is `Spendable` |
| `textualize` | `Textualizable` | Text, expanded vertically: the canonical print, `HorizontalRoomLimited` | `Protos`; a dialect's concept |
| `textualize_in` | `ModalTextualizable` | Text, expanded vertically as a `PrettyPrintingMode` says | `Protos` |
| `compact` | `Compactable` | Text on one line | `Protos` |
| `canonicalize` | `Canonicalizable` | — | `Protos`: assign the extents of the text it will print |

Descent may error; ascent cannot.

## Structure

`Protos` is every unit of the text: `Headed` (a head, separator and body),
`Enclosed` (structures between the glyphs of an `Enclosure`'s `Delimiter`), `Opaque`
(content between `« »`), and `Bare` (a run alone). Every node carries its own `Extent`,
the fact of where it sits in the text — read in by the reader, or assigned by
`canonicalize` to a tree that was built rather than read.

A `Headed` node has a `Symbol` head and an optional extent-bearing angled
`Enclosed` node in `constraints`. That holds the anatomy of
`Processable<[ Clonable Sendable ] Serializable>.[ ... ]` with no type or kind
meaning. `Vector<String>` with no heading separator after it stays the adjacent
nodes `Bare("Vector")` and an angled `Enclosed`, for its conceptual reader to
relate.

A `Delimiter` is a pair of glyphs, and an `Enclosure` is what is written between
one. `Delimiter` is the glyph pair; each `Enclosure` has its `Delimiter`
(`Delimited::delimiter`), and `Glyphing` gives a shape its `opener`, its `closer`,
and which shape a glyph opens (`opening`) or closes (`closes`):

| `Enclosure` | `Delimiter` | glyphs | holds |
|---|---|---|---|
| `Articulated` | `Brace` | `{ }` | structures |
| `Orderly` | `Bracket` | `[ ]` | structures |
| `Formal` | `WhiteBracket` | `⟦ ⟧` | structures |
| `Directional` | `Angle` | `< >` | structures, written tight; a head's constraints |
| `Echoing` | `Guillemet` | `« »` | opaque content, read into `Opaque` |
| `Yielding` | `Parenthesis` | `( )` | structures |
| `Faceted` | `MathAngle` | `⟨ ⟩` | structures |
| `Shielded` | `WhiteTortoiseShell` | `⟬ ⟭` | structures |
| `Nested` | `DoubleAngle` | `⟪ ⟫` | structures |
| `Glancing` | `SingleGuillemet` | `‹ ›` | structures |
| `Ceremonial` | `WhiteBrace` | `⦃ ⦄` | structures |
| `Enveloping` | `WhiteParenthesis` | `⦅ ⦆` | structures |

`Protos::Enclosed` never holds `Echoing`: what it encloses is opaque. Every
other enclosure holds child structures, and its meaning belongs to the
conceptual reader. `Sigil.( Linking Binding )` is a `Headed` whose body holds two
`Bare`; `Locks.⦃ a b ⦄` holds two `Bare` in a `Ceremonial`.

One text is one structure: a second structure at the top level is a `Multiple`
error, and an empty text is `Empty`.

## Reading

Whitespace separates; `;` opens a comment to the end of the line. A bare run is
a maximal run of plain and separator (`.` `!` `:`) glyphs; a symbol is a
non-empty run with no separator.

- A run is a chain (right-associative `Headed`) only when every segment between
  its separators is a symbol: `a:b:c`, `Some.42`. Any other run is one bare
  word: `a.`, `.a`, `a..b`, `2026-09-03`.
- A run ending in exactly one separator, immediately followed by an opener,
  opens that structure as the chain's body: `Reviewer.{ 2024 17 }`,
  `Observed.Locks.[]`, `Some.( x )`, `Sigil.( Linking Binding )`,
  `Locks.⦃ a b ⦄`. Every delimiter glyph, opener or closer, ends a bare run.
- A run of symbols immediately followed by `<` constrains its head:
  `A<B>.{ 1 }`, `A<B>.C`.
- Every other adjacency is a second structure: `a..{ 1 }`, `a<b>c`,
  `a.{ 1 }.b`, `Vector<Text>` alone.

Errors are structural only and carry their extent. The reader has a fixed
structural-depth boundary independent of its public node budget, so a read tree
is never deeper than that boundary; a built tree may be as deep as what built
it, so every traversal of `Protos` walks an explicit stack. Printing, showing
and canonical measurement are one machine over one step type, differing only in
what a node renders into and where the pieces go; cloning, comparing and
dropping are one statement of what a node holds besides its children.

## Opaque regions

Guillemets are opaque: every glyph inside is content, `( )` included, and an
opaque region's content is always between guillemets: `Protos::Opaque` holds
an `extent` and its `content`. A backslash escapes the guillemets and itself, and nothing else —
`\X` for any other X is a literal backslash followed by X.

| glyphs | escapable | nests |
|---|---|---|
| `« »` | `\\` `\«` `\»` | yes, so only an unbalanced guillemet is escaped |

Escaping is minimal: the writer prefixes a backslash only where leaving the
glyph bare would read back as something else, so `«C:\Users\ada»` and
`«a «b» c»` are written verbatim while `«a\»` escapes the backslash that would
otherwise have consumed the closer. Every content round-trips — built, printed,
and read back to the same structure.

## Writing

The canonical text expands vertically. An enclosure of structures other than the
directional one (`{ }`, `[ ]`, `⟦ ⟧`, `( )`, `⟨ ⟩`, `⟬ ⟭`, `⟪ ⟫`, `‹ ›`, `⦃ ⦄`,
`⦅ ⦆`) with more than one element hangs its elements when at least one has a
next layer. A lone element with a next layer, and elements that are all leaves,
stay on the opener's line. An unheaded enclosure's elements align beneath the
first, and the closer ends the last element's line. Under a head the opening
delimiter stays with the head's separator and ends its line; the elements
follow on the lines beneath, two spaces in from the column where the head
starts (a chain of heads starts at its first head), and the closer ends the
last element's line:

```
Locked.{
  442
  MyLock
  [ /abs/path ]
  «why I hold it» }
[ flow:[ FlowId Voice Event ] ]
```

A `PrettyPrintingMode` says when an element has a next layer. Its `Default` is
`HorizontalRoomLimited`, the canonical print `textualize` writes: an element
has a next layer when it is headed or a non-empty enclosure of structures other
than the directional one. In `HorizontalRoomPlentiful`, which `textualize_in`
(`ModalTextualizable`) writes, a head alone is not a next layer: the heads are
followed down to the body, a head over a leaf (`Some.2026`) is a leaf, and a
head over a non-empty enclosure has a next layer. The crate chooses neither a
mode nor a width: both are the caller's concern.

```
; HorizontalRoomLimited
[ Name.String
  Delimiter.{
    Name
    OpeningDelimiter.Character
    ClosingDelimiter.Character } ]
; HorizontalRoomPlentiful
[ Name.String
  Delimiter.{ Name OpeningDelimiter.Character ClosingDelimiter.Character } ]
```

`{ a b }`, `[ a b ]`, `( a b )`, `⟦ a b ⟧`, `⟨ a b ⟩`, `⟬ a b ⟭`, `⟪ a b ⟫`,
`‹ a b ›`, `⦃ a b ⦄` and `⦅ a b ⦆` spaced, `{}` `[]` `()` `⟦⟧` `⟨⟩` `⟬⟭` `⟪⟫` `‹›`
`⦃⦄` `⦅⦆` empty; `<a b>` tight, and tight
against the element it follows (`Vector<Event>`); `Head.body` with nothing
around the separator (`Sigil.( Linking Binding )`); guillemet strings verbatim with
their glyphs. `textualize`
writes it, and `canonicalize` assigns its extents (those of the canonical print
only). `compact` (`Compactable`)
writes the same structure on one line, siblings one space apart, for a reader
that takes one line at a time. Writing cannot error.

## Anatomy

| module | what | kind |
|---|---|---|
| `core` | the types and the reader | `Protosizable`, `BoundedProtosizable`, `Spendable`, `Delimited`, `Glyphing`, `Escaping` |
| `rendering` | one stack machine for printing, compacting, showing and canonical extents | `Textualizable`, `ModalTextualizable`, `Compactable`, `Canonicalizable`; `Rendering`, `Sinking`, `Settling` |
| `layout` | the vertical layout: the current column, elements, next layers | `Advancing`, `Grouping`, `Layered` |
| `traversing` | iterative `Clone`, `PartialEq` and `Drop` | `Structuring` |

No free functions, no inherent impls, no zero-sized bearers, no variant rosters:
`checks.default` carries the guards, with test, fmt, clippy and doc; the crate
is built per crate on github:LiGoldragon/build-base from the committed
`Cargo.nix`.

The `rkyv` feature archives `Extent`, `Separator`, `Error` and `Problem`, the
types a generated logos contract may hold in a position: every generated type
archives, so a contract holding them crosses a wire. The `protos` check runs
every test under it, `tests/archival.rs` among them.

`protos.logos` and `protos-kinds.logos` state the datom anatomy of the public
types and kinds. The crate is hand-written because Logos cannot yet state what
it needs: `usize` extents, `char` payloads, borrowed receivers, and the
iterative `Clone`, `PartialEq` and `Drop` of `traversing`; and a generated
contract of `protos.logos` would derive datom-codec's kinds, which depends on
this crate. The kinds file declares only kinds, so its Rust is generated into
`generated/protos-kinds.rs` and committed: `tests/kinds.rs` compiles it against
this crate's types, each associated type bearing the generated kind through the
hand-written one, and the `generated-kinds` Nix check regenerates it with the
pinned logos-zero and holds the committed file to it; `checked-anatomy` checks
`protos.logos` with the same logos-zero. A capability's input is a
kind (`protosize_with` takes a `Spendable`), never a concrete type.

The generated file ends in its contract digest, a `::signal::ContractDigest`,
so Signal is a dev-dependency, for `tests/kinds.rs` alone. No wire uses that
digest, and Signal is never a normal dependency: with its feature `datom` it
depends on this crate.

`ModalTextualizable` has no kind and stays Rust-only: its input is a
`PrettyPrintingMode`, an enum, and the pinned logos-zero writes an enum input
as a trait bound, which does not compile (E0404).
