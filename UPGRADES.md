# Upgrades

## 0.38.1

The declarations are `protos.logos` and `protos-kinds.logos`, and the checks
run Logos Zero 55.0.0, which reads its limits from
`nexus/logos-zero.datom`; they ran Ethos Zero 36.0.0. The checks now write
their paths bare in the request, as Logos Zero refuses a path without a space
in guillemets.

The generated Rust of the kinds is as before but for the contract digest it
now ends in, `DIGEST`, a `::signal::ContractDigest`, whose value is
`ContractDigest(-1093712691654243104)`. Protos had no digest before, and no
wire uses this one. Its type is why Signal 20.0.1 is a dev-dependency, which
`tests/kinds.rs` alone reads. Nothing changes for a consumer: the library and
its public names are as before, and Signal is not among its dependencies.

## 0.38.0

Breaking: an unclosed enclosure reports `Problem::Unclosed(Delimiter)`
instead of holding its opening glyph as a `char`. The Datom Codec spelling
is now `Unclosed.Brace` instead of `Unclosed.«{»`; `Unexpected` still
holds the unexpected glyph. Match the named delimiter, or use
`Glyphing::opener` if the consumer needs the glyph.

The archive of an unclosed problem is incompatible with its old version.
This also affects a `datom_codec::Error` carrying that Protos error in
`ErrorKind::Structural`. Do not exchange either error as an archive with
an older reader. The consumers checked for this rollout return them as
diagnostics: Ethos Zero answers in Datom, and Translator's text lane
returns the same information as a Datom inside its failed frame. No
runtime Matrix schema was found to store either error as an archive.

Repin Protos and Datom Codec together before updating those readers.

## 0.37.1

The flake's checks move onto Ethos Zero 36.0.0 and read its configuration: the
generated-kinds and checked-anatomy checks pass the committed
`checks/configuration/nexus/ethos-zero.datom` as the generator's
`XDG_CONFIG_HOME`, and the anatomy check sends `Check.«file»`. The 0.37.0
example below is corrected: a structure of leaves stays on one line. Nothing
changes for a consumer.

## 0.37.0

Breaking: the canonical text of a headed structure with a next layer changes.

- Under a head, the opening delimiter stays with the head's separator and ends
  its line; the elements follow on the lines beneath, two spaces in from the
  column where the head starts, and the closer ends the last element's line:
  `Locked.{ 442\n         [ /abs ]\n         «why I hold it» }` is now
  `Locked.{\n  442\n  [ /abs ]\n  «why I hold it» }`; a structure of leaves, such as
  `Locked.{ 442 MyLock }`, stays on one line. The hang
  of an unheaded structure, a lone element with a next layer, tight angles and
  strings that span lines are unchanged. A structure with no headed vertical
  enclosure prints as before.
- New `PrettyPrintingMode` (`HorizontalRoomLimited`, `HorizontalRoomPlentiful`)
  and `ModalTextualizable::textualize_in(mode)`. `textualize` and `canonicalize`
  stay the canonical print, `HorizontalRoomLimited`, the mode's `Default`; in
  `HorizontalRoomPlentiful` a head over a leaf is a leaf, so
  `Delimiter.{ Name OpeningDelimiter.Character }` stays on one line. `compact`
  is unchanged. `protos.ethos` declares `PrettyPrintingMode`.

To deploy: repin protos, then regenerate every committed expected text and
every generated file that was printed through `textualize`; each pinned print
of a headed structure with a next layer fails until it is. Reading is
unchanged: every print reads back to the same structure.

## 0.36.1

The kinds file imports its crate rooted, `:crate:[ Protos Error ReaderBudget ]`,
so it reads in Ethos Zero 33. Nothing else changes: the generated kinds are
identical.

## 0.32.0

Breaking: the canonical print expands vertically.

- `Textualizable::textualize` writes the vertical print: a `{ }` or `[ ]`
  enclosure with more than one element, one of which has a next layer, hangs
  its elements aligned beneath the first, the closer on the last line. An
  angled enclosure is written tight against the element it follows
  (`Vector<Event>`, formerly `Vector <Event>`). Text that held no such
  enclosure is unchanged.
- `Canonicalizable::canonicalize` assigns the extents of that vertical text.
- The former one-line print is `Compactable::compact`. A consumer that needs one
  line (a line-oriented log, a reply matched as a single line) replaces
  `.textualize()` with `.compact()` and imports `protos::Compactable`.
- `ReaderBudgeting` (never exported) is the exported kind `Spendable`;
  `ReaderBudget` bears it.

To deploy: repin protos, then run the consumer's tests. Every expected text
that asserted a one-line print of a nested structure fails; either update it
to the vertical print or call `compact`. Reading is unchanged: both prints read
back to the same structure.

## 0.32.1

An angled enclosure is written tight after a headed element too
(`Generated.Vector<String>`), unless the element's last leaf ends on a
separator, where tight angles would read back as a head's constraints. No
reading changes; deploy by repinning.

## 0.33.0

Breaking: a guillemet string is read by balance, as a parenthesized region is: a « »
pair inside it is content, nesting to any depth, and the string closes at the
guillemet that balances the one that opened it. `\«` is now an escape, as `\»`
is. The writer leaves balanced pairs bare and escapes only an unbalanced
guillemet, so content `a » b` is still written `«a \» b»`, content `a « b` is
now written `«a \« b»`, and `«a «b» c»` reads as content `a «b» c`.

To deploy: repin protos, then run the consumer's tests. Text that held a bare
unbalanced `«` inside a guillemet string, or a literal `\«`, now reads
differently; such text is rewritten with the escape.

## 0.35.0

Breaking: a parenthesis is an enclosure of structures, not an opaque region.

- `Boundary::Parentheses` is gone, and with it `Boundary` and the `boundary`
  field: the opaque node is `Protos::Opaque { extent, content }`, its content
  always between guillemets, and the parenthesis rules of the opaque reader go
  with it. The Shown form is `Opaque { extent: …, content: … }`.
- `( )` reads as `Protos::Enclosed` with `Enclosure::Parenthesized`, holding
  child structures as `[ ]` does: `( a b )` is two `Bare`, `( a ( b ) )` nests,
  and a run ending in one separator followed at once by `(` opens it as the
  chain's body (`Sigil.( Linking Binding )`). An unclosed `(` is
  `Unclosed('(')` and a stray `)` is `Unexpected(')')`.
- Printing is spaced `( a b )`, empty `()`, as brackets are; the vertical print
  lays a non-empty parenthesis out as a bracket (it has a next layer, and its
  elements hang by the same rule). Guillemets still keep `(` and `)` as content.
- Text that held an opaque parenthesis now reads as children, and a written
  `(x)` is printed `( x )`.

To deploy: repin protos, then run the consumer's tests. A consumer that read a
parenthesis's content as text (`Protos::Opaque` with `Boundary::Parentheses`)
reads its children instead: ethos-zero, which re-read it for open-enum
declarations, reads the child structures; datom-codec, which refused it, now
meets an `Enclosed` it must refuse or read. A consumer that matches `Enclosure`
exhaustively adds `Parenthesized`. A consumer drops `boundary` from its
`Protos::Opaque` patterns and constructions and stops importing `Boundary`.

## 0.36.0

Breaking: the enclosures are named for what they are, and six more glyph pairs
are delimiters.

- `Enclosure` is renamed: `Braced` is `Articulated`, `Bracketed` is `Orderly`,
  `WhiteBracketed` is `Formal`, `Angled` is `Directional`, `Parenthesized` is
  `Yielding`. The guillemet is `Echoing`: what it encloses is opaque, read into
  `Protos::Opaque` as before, and `Protos::Enclosed` never holds it.
- `Delimiter` is new and public: `Brace`, `Bracket`, `WhiteBracket`, `Angle`,
  `Guillemet`, `Parenthesis`, `MathAngle`, `WhiteTortoiseShell`, `DoubleAngle`,
  `SingleGuillemet`, `WhiteBrace`, `WhiteParenthesis`. `Delimited::delimiter`
  gives an `Enclosure` its `Delimiter`, and `Glyphing` (now exported, borne by
  both) gives `opener`, `closer`, `opening` and `closes`.
- Six pairs are now delimiters, enclosures of structures read as brackets are:
  `⟨ ⟩` (`Faceted`), `⟬ ⟭` (`Shielded`), `⟪ ⟫` (`Nested`), `‹ ›` (`Glancing`),
  `⦃ ⦄` (`Ceremonial`), `⦅ ⦆` (`Enveloping`). They print spaced (`⦃ a b ⦄`,
  empty `⦃⦄`), are laid out as brackets, open a body after one separator
  (`Locks.⦃ a b ⦄`), and their glyphs end a bare run, so text holding them
  inside a bare run reads differently: `a⟨b⟩` is the bare `a` and an enclosure,
  and an unclosed opener or a stray closer is `Unclosed` or `Unexpected`.

To deploy: repin protos, then run the consumer's tests. A consumer renames its
`Enclosure` variants (old to new as above) and adds the six new variants to every
exhaustive match; it matches `Echoing` only where it builds a tree by hand.
Text that held any of the six pairs inside a bare run is rewritten, or placed
between guillemets.

