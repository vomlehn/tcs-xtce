# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog][kac], and the project follows
[Semantic Versioning][semver].

The version here is the one the crates share: tcsxtce, tcsxtce-parse,
tcs-xtce-format and tcs-xtce, and the C, C++ and Python bridges built from
them. The readings of XTCE's open points are versioned with it: a reading's
default changes only with a major version, and `--resolve-open
all:tcsxtce-<major>` keeps the defaults a major version had (see
"`--resolve-open`" in the [tcs-xtce manual][manual]).

[kac]: https://keepachangelog.com/en/1.1.0/
[semver]: https://semver.org/spec/v2.0.0.html
[manual]: https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html
[issues]: https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html

## [Unreleased]

A 0.8.2, made on the `release-0.8.2` branch from 0.8.1 with the fixes for
values set raw and for the names of algorithm outputs, has not been
published; its fixes are on the main branch too, and are listed below.

### Changed

These changes make a document, or a program's call, that 0.8.1 accepted
fail or read differently, or take away an option or a reading; each says
how to get the old behaviour back where there is a way.

- A reference that names nothing is refused as invalid only where a
  validation rule of the XTCE schema, an `appinfo`, requires what it names
  to exist: a Parameter's `parameterTypeRef`, an Argument's
  `argumentTypeRef`, the `baseType` of a data type other than a time type,
  a CustomStream's `encodedStreamRef` and `decodedStreamRef`, and a
  RateInStream's `streamRef`, which is now checked. Every other one, such
  as a `parameterRef`, `containerRef`, argument name or member step, is
  valid XTCE that tcs-xtce can't use, and is refused as unsupported, so
  that `--skip-unsupported` leaves out what holds it instead of failing
  the run; before, most were refused as invalid. Each message says what
  the reference names, where, that nothing of that name exists, and how
  to fix it (see "References that name nothing" in the manual)
  ([#396](https://github.com/vomlehn/tcs-xtce/pull/396)).
- Three constructs that XTCE's texts say can't be meant, but that no
  `appinfo` forbids, are now refused as unsupported instead of invalid, so
  that `--skip-unsupported` leaves out what holds them: a time type's
  `baseType` naming another kind of type, an IndirectParameterRefEntry
  chosen by a float, binary, time, array or aggregate value, and an index
  or a subset outside an array type's indexes. Each message says why the
  document is valid and how to fix it. Another type's `baseType` naming
  another kind of type stays invalid, and its message now cites the rule
  ([#396](https://github.com/vomlehn/tcs-xtce/pull/396)).
- Every `--resolve-open` issue now refuses by default what its readings
  would read differently, and the message names the readings that relax
  it. Give `--resolve-open all:tcsxtce-0` for the defaults of 0.8.1, or
  `ISSUE:READING` for one issue. `path-scope` keeps a reading as its
  default, `upward`.
  ([#103](https://github.com/vomlehn/tcs-xtce/pull/103),
  [#143](https://github.com/vomlehn/tcs-xtce/pull/143))
- The refusal of each issue is named `reject`, and a failure only at run
  time `runtime-error`. The names 0.8.x published, such as
  `little-endian:xtce` or `valid-range:refuse`, give an error naming their
  new names.
  ([#103](https://github.com/vomlehn/tcs-xtce/pull/103))
- Issue tags and readings are named by what they do, not by a tool or a
  document: `little-endian` is `partial-byte-order`, `lsb-partial`
  `partial-bit-order`, `byte-order-mark` `utf-byte-order`, `base-type`
  `base-type-merge`, `rounding` `calibrated-rounding` and `command-base`
  `command-container-base`, and readings such as `green-book` and `yamcs`
  are renamed after what they do. There are no aliases; the manual's
  `--resolve-open` table gives each name.
  ([#163](https://github.com/vomlehn/tcs-xtce/pull/163))
- Where the XTCE specification and schema leave a point open and the
  Element Description (CCSDS 660.1-G-2) settles it, tcs-xtce follows the
  Element Description, with no `--resolve-open` option.
  ([#277](https://github.com/vomlehn/tcs-xtce/pull/277))
- Documents are read more strictly: a comment holding `--` or ending in
  `-` is refused, as XML 1.0 requires; numbers must be in XML Schema 1.0's
  forms (no `inf`, `1_000.5`, `+INF` or `++5`); a name reference holding
  white space is refused; and an `xs:duration` whose seconds are too
  large for a double is refused.
  ([#117](https://github.com/vomlehn/tcs-xtce/pull/117),
  [#192](https://github.com/vomlehn/tcs-xtce/pull/192),
  [#195](https://github.com/vomlehn/tcs-xtce/pull/195),
  [#272](https://github.com/vomlehn/tcs-xtce/pull/272))
- Every definition is checked, whether or not a packet uses it, and is
  refused where a packet using it would be.
  ([#258](https://github.com/vomlehn/tcs-xtce/pull/258))
- Integers, signed and unsigned, are limited to 128 bits; an encoding or
  type wider is refused as unsupported.
  ([#125](https://github.com/vomlehn/tcs-xtce/pull/125))
- A container's `CRC`, `Checksum`, `XOR` or `Parity` with no `parameterRef`
  is refused, where it was skipped without a word; `--resolve-open
  check-location` reads it.
  ([#216](https://github.com/vomlehn/tcs-xtce/pull/216),
  [#235](https://github.com/vomlehn/tcs-xtce/pull/235))
- Two inputs of one `InputSet` with one name are refused as invalid.
  ([#231](https://github.com/vomlehn/tcs-xtce/pull/231))
- A telemetry `NextContainer` is refused by default; `--resolve-open
  next-container` reads it.
  ([#282](https://github.com/vomlehn/tcs-xtce/pull/282))
- A meta-command's `ParameterToSet` naming a `readOnly` parameter is
  always refused.
  ([#307](https://github.com/vomlehn/tcs-xtce/pull/307))
- The run-time codec checks a raw value set with `set_raw` against its
  type's valid range by default, and refuses one outside it with
  `OutOfRange`.
  ([#222](https://github.com/vomlehn/tcs-xtce/pull/222))
- Encoding fails with the new error `Excluded` where a program gives a
  value for an entry the packet leaves out, rather than dropping it;
  `--resolve-open excluded-value:ignore` drops it.
  ([#198](https://github.com/vomlehn/tcs-xtce/pull/198),
  [#204](https://github.com/vomlehn/tcs-xtce/pull/204))
- The lists given to `--resolve-open`, `--match-implementation` and
  `--allow-behaviour` separate items by a comma, or a comma and one
  space; an empty item or any other white space is refused.
  ([#265](https://github.com/vomlehn/tcs-xtce/pull/265),
  [#269](https://github.com/vomlehn/tcs-xtce/pull/269),
  [#274](https://github.com/vomlehn/tcs-xtce/pull/274))
- The digest of an XTCE document is SHA-256, 32 bytes, rather than MD5:
  every digest changes. In Rust, `digest::md5` is gone and
  `digest::sha256` and `DIGEST_SIZE` take its place; the C, C++ and
  Python calls change with it.
  ([#186](https://github.com/vomlehn/tcs-xtce/pull/186))
- Integers wider than 64 bits are held as `u128` and `i128`: the `bnum`
  dependency, `tcsxtce`'s `Uint` and `Int` and C's `xtce_bn_` functions
  are replaced by Rust's own types and C's `xtce_u128` and `xtce_i128`.
  ([#126](https://github.com/vomlehn/tcs-xtce/pull/126))
- Large variants of public enums of `tcsxtce-parse`, such as `Item`,
  `Encoding`, `Count` and `AlarmCriteria`, are boxed, so a match on one
  of them dereferences the box.
  ([#98](https://github.com/vomlehn/tcs-xtce/pull/98))
- Every entry point that reads a document takes a name for it, which
  messages use in place of "document N", and each `Issue` carries its
  place as a `Location`.
  ([#176](https://github.com/vomlehn/tcs-xtce/pull/176))
- What tcs-xtce refuses in a document is called an issue, not a mistake:
  the message header is `issues in the XTCE documents:`, and
  `tcsxtce_parse::compile::mistakes` is renamed.
  ([#107](https://github.com/vomlehn/tcs-xtce/pull/107))
- A refusal names the setting that relaxes it as the caller would give
  it, in Rust, C or Python, rather than always as a command-line option;
  the run-time codec's `describe_as`, `reason_as` and the like take a
  spelling.
  ([#207](https://github.com/vomlehn/tcs-xtce/pull/207),
  [#270](https://github.com/vomlehn/tcs-xtce/pull/270))
- `Mission::reason` and `reason_as` return `ReasonText`, which writes
  without allocating, rather than a `Cow<str>`.
  ([#276](https://github.com/vomlehn/tcs-xtce/pull/276))
- Each run-time codec error message names the item by its XTCE name,
  and a one-way transform algorithm fails with the new error `OneWay`
  rather than `NotInvertible`.
  ([#304](https://github.com/vomlehn/tcs-xtce/pull/304),
  [#305](https://github.com/vomlehn/tcs-xtce/pull/305))
- `get_raw` gives a boolean's encoded value, not true or false, and a
  time's encoded count, in Rust, C and Python.
  ([#217](https://github.com/vomlehn/tcs-xtce/pull/217),
  [#243](https://github.com/vomlehn/tcs-xtce/pull/243))
- Custom algorithms get their inputs typed, as the packet holds them,
  rather than as doubles, in every language; checksum, transform and
  stream algorithms also get their `InputSet`'s values.
  ([#109](https://github.com/vomlehn/tcs-xtce/pull/109),
  [#138](https://github.com/vomlehn/tcs-xtce/pull/138))
- In generated code, an array of fixed size whose elements have a
  starting value starts full rather than empty.
  ([#119](https://github.com/vomlehn/tcs-xtce/pull/119))
- tcs-xtcee keeps its settings in `~/.tcs/tcs-xtcee/settings`; a file in
  the old place, under `$XDG_CONFIG_HOME`, is not read, so move it.
  ([#118](https://github.com/vomlehn/tcs-xtce/pull/118))
- Every document is checked against OMG's XTCE 1.3 schema with libxml2
  before it is read, by `tcs-xtce`, `xtce-digest`, the run-time codec and
  the C, C++ and Python libraries. A document the schema refuses is
  refused, every place listed in plain words, so documents that 0.8.1 read
  (an odd number of hexBinary digits or a `0x` prefix, a size of 0, an
  empty or spaced name, a duplicate name a schema key forbids, a duration
  that is not an `xs:duration`) are refused now. Documents with elements
  outside the XTCE 1.3 namespace (Yamcs mode) are not checked.
  OMG does not allow its schema to be shipped, so download it once from
  https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd and save it as
  `~/.local/share/tcs-xtcee/xtce-1.3.xsd`; `--schema-dir DIR` (in Rust
  `Resolutions::set_schema_dir`, in C the `schema_dir` argument of
  `xtce_dyn_mission_read_schema`, in C++ the last argument of
  `tcsxtce::Mission::make`, in Python `Mission(..., schema_dir=...)`)
  names a directory to look in first. A missing schema is refused with a
  message saying where to get it and where to save it. Building now needs
  `libxml2-dev` and `libclang-dev` (`libxml2-devel` and `clang-devel`),
  and running needs libxml2 (2.9 or later); a program linked statically
  against the C library needs `-lxml2`. The libxml2 wrapper is the new
  crate `tcsxtce-validate`.
  ([#315](https://github.com/vomlehn/tcs-xtce/pull/315))
- A place the schema refuses whose element can't be found, as in a
  document with a DOCTYPE, is given by libxml2's line alone (`7: ...`),
  with column 0 (`None` in Python), not at a guessed column 1.
- A checksum field that isn't in whole bytes, such as a parity's 1-bit
  field, is refused under `--resolve-open check-field:reject`, the
  default, and under `all:tcsxtce-0`, as the manual's reading of
  undefined 75 says; 0.8.1 took it. `check-field:raw-bits` reads it as
  0.8.1 did.
  ([#325](https://github.com/vomlehn/tcs-xtce/pull/325))
- In Rust, `tcsxtce_parse::compile` keeps its internals to itself: what
  only it uses is no longer public. The modules `bind`, `checks`,
  `commanding`, `commands`, `container_segments`, `containers`, `fit`,
  `inherit`, `json`, `number_format`, `streams` and `xtype` (with
  `XType`) are private, as are most items of
  `criteria`, `layout`, `mission` and `types` and most of `Compiler`'s
  fields. `Compiler`, `SourceDocument`, `compile_documents`, `scoped`
  and the functions tcs-xtce's generators call stay public. Nothing
  changes in what a document is read as.
  ([#318](https://github.com/vomlehn/tcs-xtce/pull/318))
- A container entry that places a parameter whose `ParameterProperties`
  give `dataSource` `derived`, `local` or `ground` is refused by default,
  as XTCE doesn't say what it means (undefined 170, in
  [the issues document][issues]): `--resolve-open
  packet-data-source:decode-as-telemetered`, or
  `packet-data-source:tcsxtce-0`, reads it from the packet as 0.8.1 did, and `--match-implementation
  packet-data-source:yamcs` reads a `ground` parameter so, as Yamcs does.
  ([#321](https://github.com/vomlehn/tcs-xtce/pull/321))
- Decoding a packet that holds a value of a parameter whose `dataSource`
  is `constant` other than its `initialValue` fails by default with the
  new error kind `Changed`, in the run-time codec and in generated Rust,
  C and Python, and a constant with no `initialValue` is refused, as
  XTCE doesn't say what such a packet means (undefined 176, in
  [the issues document][issues]): `--resolve-open
  constant-changed:update`, or `constant-changed:tcsxtce-0`, delivers the
  packet's value as 0.8.1 did, and `--match-implementation
  constant-changed:yamcs` delivers it as Yamcs does. C's `xtce_pk_error`
  gains a member, `found`, which holds the packet's value as text, so C
  code built against 0.8.1's header must be built again.
  ([#322](https://github.com/vomlehn/tcs-xtce/pull/322))
- A `BaseMetaCommand`'s `ArgumentAssignmentList` that assigns an
  argument, or an element or member of one, more than once is refused by
  default, as XTCE doesn't say which value holds (undefined 172, in
  [the issues document][issues]): `--resolve-open
  assignment-repeated:last-wins`, or `assignment-repeated:tcsxtce-0`,
  takes the last value as 0.8.1 did. A `BlockMetaCommand` step's list
  that does so, which 0.8.1 refused as invalid, follows the same point,
  and under `last-wins` (and so `tcsxtce-0`) the step sends the last
  value. ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))
- An entry with a `RepeatEntry` whose count may be above 1, located from
  its container's end or from the next entry, is refused by default, as
  XTCE doesn't say whether the location gives the end of its last copy or
  of its first (undefined 177, in [the issues document][issues]); 0.8.1
  ended the run of copies there. Give `--resolve-open
  repeat-back-location:last-copy`, which `repeat-back-location:tcsxtce-0`
  and `all:tcsxtce-0` give, to read it as before.
  ([#327](https://github.com/vomlehn/tcs-xtce/pull/327))
- A `ParameterSegmentRefEntry` with no `order` whose `RepeatEntry` count
  or `Offset` another value gives, for a parameter of at most 64 bits,
  is refused as not yet supported; 0.8.1 left its copies raw, and the
  parameter with no value. The demo's `RepTail` and `VarySeg` are now
  100 bits, so that their segments stay raw, and `EndPair` is put
  together from its two segments.
  ([#328](https://github.com/vomlehn/tcs-xtce/pull/328))
- The refusal under `--resolve-open end-not-last:fit` of an entry with an
  `IncludeCondition` now says why: `fit` lets entries follow one located
  from the end, but not one with an `IncludeCondition`.
  ([#328](https://github.com/vomlehn/tcs-xtce/pull/328))
- Under `--resolve-open container-segment-bits:first-bits` and
  `last-bits`, the short `ContainerSegmentRefEntry` segment may now be
  cut to no bits, holding none of its container and taking none of the
  packet, as a `RepeatEntry` read under `repeat-count:count-extra` can
  make one copy more than the container needs; segments with more bits
  over than the short segment has are still refused. A segment entry
  located from its container's end is measured by the bits its segments
  hold, not by its `sizeInBits`.
  ([#347](https://github.com/vomlehn/tcs-xtce/pull/347))
- A condition that reads a parameter an entry before it holds, where the
  packet may leave that entry out, such as one whose `IncludeCondition`
  doesn't hold, is refused by default (`--resolve-open
  left-out-read:reject`, undefined 37); 0.8.1 read the value as absent.
  Give `--resolve-open left-out-read:absent`, which
  `left-out-read:tcsxtce-0` and `all:tcsxtce-0` give too, to read it as
  before, or `left-out-read:last-value` to read the value from the last
  packet that held it, from the current value table, in the run-time
  codec. A custom algorithm's input is given such a value absent, as
  before.
  ([#341](https://github.com/vomlehn/tcs-xtce/pull/341))
- An `IndirectParameterRefEntry` that chooses a parameter whose
  `ParameterProperties` give `dataSource` `derived`, `local` or `ground`
  follows `--resolve-open packet-data-source` too (undefined 170, in
  [the issues document][issues]): under `reject`, the default, the
  document is read, and decoding or encoding a packet whose selector
  chooses such a parameter fails, the error naming the selector, the
  parameter, its `dataSource` and the reading that relaxes it, in the
  run-time codec and in generated Rust, C and Python; 0.8.1 read it from
  the packet, as `decode-as-telemetered` does.
  ([#330](https://github.com/vomlehn/tcs-xtce/pull/330))
- A stream of NRZ-M, NRZ-S, Bi-phase-M or Bi-phase-S that is inverted, or
  is a fixed frame stream with an `AutoInvert`, is refused by default,
  under the new `--resolve-open invert-target` (undefined 29): `levels`
  inverts the levels before decoding, which for those codes changes no
  bit but NRZ-M's and NRZ-S's first, and `decoded-bits` complements the
  bits decoded; an `InvertAlgorithm` is given levels or bits to match.
  0.8.1 inverted the levels for `inverted` and the bits for `AutoInvert`,
  which neither reading gives, so `all:tcsxtce-0` refuses such a stream
  too: give `levels` to read `inverted` as 0.8.1 did, or `decoded-bits`
  to read `AutoInvert` so. The runtimes' stream specs, `FrameSpec` and
  `FlagSpec` in Rust, `xtce_pk_frame_spec`, `xtce_pk_flag_spec` and
  `xtce_pk_line` in C and `FrameSync` and `FlagSync` in Python, gain
  `invert_bits` for the reading.
  ([#337](https://github.com/vomlehn/tcs-xtce/pull/337))
- An NRZ-M or NRZ-S stream whose levels are inverted, by `inverted` or
  by `AutoInvert` under `--resolve-open invert-target:levels`, is refused
  by default under the new `--resolve-open start-level` (undefined 184),
  as XTCE doesn't say whether the starting level its first bit is
  decoded against, 0, is inverted with the other levels: give
  `after-inversion` for 0 after the inversion, as 0.8.1 read `inverted`,
  which changes the stream's first bit, or `before-inversion` for 0 as
  the line gives it, which changes no bit; `all:tcsxtce-0` gives
  `after-inversion`. The runtimes' stream specs, `FrameSpec` and
  `FlagSpec` in Rust, `xtce_pk_frame_spec`, `xtce_pk_flag_spec` and
  `xtce_pk_line` in C and `FrameSync` and `FlagSync` in Python, gain
  `invert_start` for the reading, and `Line::new`, `Line::of` and
  `level_inverted_bit` in Rust take it.
  ([#349](https://github.com/vomlehn/tcs-xtce/pull/349))
- A `VariableFrameStream` with an `AutoInvert`, which tcs-xtce ignored,
  is refused under the new `--resolve-open variable-stream-auto-invert`
  (undefined 186), whose only resolution is `reject`, as XTCE describes
  `AutoInvert` only by frames and a sync marker, which a variable stream
  lacks: leave out the `AutoInvert`. An `InvertAlgorithm` in one was
  refused as invalid; it is now refused with its `AutoInvert`.
  `all:tcsxtce-0` refuses it too.
  ([#349](https://github.com/vomlehn/tcs-xtce/pull/349),
  [#352](https://github.com/vomlehn/tcs-xtce/pull/352))
- A `CustomStream` whose `pcmType` isn't `NRZL`, or whose `inverted` is
  `true`, which tcs-xtce ignored, is refused under the new
  `--resolve-open custom-stream-line-code` (undefined 187), whose only
  resolution is `reject`, as XTCE doesn't say whether they apply before
  or after its `DecodingAlgorithm`: decode the line code and any
  inversion in the `DecodingAlgorithm`. `all:tcsxtce-0` refuses it too.
  ([#349](https://github.com/vomlehn/tcs-xtce/pull/349),
  [#352](https://github.com/vomlehn/tcs-xtce/pull/352))
- Streams that rely on a setting XTCE leaves open (undefined 29) are
  refused by default, each under a new `--resolve-open` point whose
  other readings include what 0.8.1 did, which `all:tcsxtce-0` gives:
  an NRZ-M or NRZ-S stream under `start-level-value`, the level its
  first bit is decoded against (`zero`, as 0.8.1 read it, or `one`); and
  every `VariableFrameStream` under `flag-pattern` (`hdlc`, as 0.8.1 read
  its flag, the only reading found reasonable). The runtimes' stream specs, `FrameSpec` and
  `FlagSpec` in Rust, `xtce_pk_frame_spec`, `xtce_pk_flag_spec` and
  `xtce_pk_line` in C and `FrameSync` and `FlagSync` in Python, gain
  `start_one` for `start-level-value:one`, and `Line::new`, `Line::of`
  and `level_inverted_bit` in Rust take it.
  ([#352](https://github.com/vomlehn/tcs-xtce/pull/352))
- A fixed frame stream whose `SyncStrategy` gives
  `checkToLockGoodFrames="0"` is refused by default under the new
  `--resolve-open check-zero` (incomplete 40), as XTCE doesn't say what
  Check does when it needs no good marker: `relock-at-once` sends Check
  back to Lock at the time of the miss that took the stream there, so
  that the lock is never lost, and `search-at-once` on to Search then.
  0.8.1 read 0 as 1, which neither reading gives, so `all:tcsxtce-0`
  refuses it too. The runtimes' stream specs, `FrameSpec` in Rust,
  `xtce_pk_frame_spec` in C and `FrameSync` in Python, gain
  `check_relock` for the reading; in C it follows `check`, so a spec
  written with positional initializers needs it.
- What a variable frame stream does with a frame longer than the
  largest container it holds, such as two frames a corrupted flag joins,
  follows the new `--resolve-open frame-too-long` (undefined 193):
  under `truncate`, the default by the user's decision (2026-12-31), an
  exception to the rule that every issue's default refuses, the frame is
  cut to that container's size and its first bits decoded; under
  `reject`, pushing the input that completes it fails with the new error
  `FrameTooLong` (`XTCE_PK_FRAME_TOO_LONG`, 41, in C, and
  `XTCE_DYN_ERROR_FRAME_TOO_LONG`, 89, from the C run-time codec's
  `xtce_dyn_deframer_push`), naming the stream and the most bits a frame
  may have. 0.8.1 dropped such a frame without a word, which no reading
  does, so `all:tcsxtce-0` gives `reject`. The runtimes' variable stream
  specs, `FlagSpec` in Rust, `xtce_pk_flag_spec` in C and `FlagSync` in
  Python, gain `too_long` for the reading, and C's and Python's the
  stream's name for the error, at the end of `xtce_pk_flag_spec`; the
  runtimes' pushes to a variable stream, `FlagSync::push` in Rust and
  `xtce_pk_flag_bit` and `xtce_pk_flag_sync_push` in C, now return an
  error, C's taking an `xtce_pk_error*` last.
- Which frames a fixed frame stream gives follows the new
  `--resolve-open frames-given` (undefined 188), as XTCE says only that
  frames in Lock are good: under `reject`, the default, pushing the input
  that would complete a frame whose sync marker was found in Search,
  Verify or Check fails with the new error `FrameOutsideLock`
  (`XTCE_PK_FRAME_OUTSIDE_LOCK`, 40, in C, and
  `XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK`, 88, from the C run-time codec's
  `xtce_dyn_deframer_push`), naming the stream, the state and the
  frame's first bit; `locked-only` gives only the frames whose markers
  are found in Lock, and `from-locking-frame` those and each frame whose
  marker takes the stream into Lock. 0.8.1 also gave the frame before
  each one whose marker took the stream into Lock from Verify or Check,
  which no reading gives, so `all:tcsxtce-0` refuses such an input too:
  give `from-locking-frame` for the frames 0.8.1 gave but that one. The
  runtimes' stream specs, `FrameSpec` in Rust, `xtce_pk_frame_spec` in C
  and `FrameSync` in Python, gain `frames_given` (`FramesGiven` in Rust,
  `XTCE_PK_FRAMES_*` in C, its name in Python); in C it follows
  `check_relock`, and the synchronizer's state `xtce_pk_frame_sync`
  gains `cur_given` and `cur_from` after `cur_good`.
- A fixed frame stream's Verify counts only the good sync markers it
  finds after the one Search found toward `verifyToLockGoodFrames` (the
  user, Q-frames-1; ambiguous 10), so that a stream locks one frame
  later than 0.8.1, which counted Search's marker as Verify's first: a
  `verifyToLockGoodFrames` of 1 locks on the second marker, not the
  first, and one of 0 still locks on the first. No reading gives 0.8.1's
  counting; a document lowers `verifyToLockGoodFrames` by 1 to lock where
  0.8.1 did. The synchronizer status's `good` (`SyncStatus` in Rust,
  `xtce_pk_sync_status` in C, `good` in Python) counts Verify's markers
  alike, starting at 0, and a stream keeps one frame's bits more
  (`frame_sync_bits`, `FrameSpec::kept_bits`).
- A `SyncPattern` whose `mask` isn't as long as its pattern is refused as
  invalid, where 0.8.1 compared the bits of the pattern a shorter mask
  didn't reach: the mask is `maskLengthInBits` long, or without it as
  long as its hexadecimal digits make it (`FFFF00FF` is 32 bits), and
  must be `patternLengthInBits` long. Give the mask the pattern's length,
  1s for the bits to compare. A 1 in the mask compares the stream's bit
  there with the pattern's and a 0 ignores it, and a Bi-phase stream's
  `frameLengthInBits` counts data bits, as 0.8.1 read both; neither has a
  `--resolve-open` point.
- The run-time codec's store keeps, of a parameter a packet holds more
  than once, the value instance 0 is (contradictory 28, in
  [the issues document][issues]), an entry an `IndirectParameterRefEntry`
  chose among them: the last under `--resolve-open instance-zero:last`,
  which `all:tcsxtce-0` gives, and the first under
  `instance-zero:first-in-packet`; 0.8.1 kept the first entry outside
  the choices. Under `instance-zero:reject`, the default, committing such
  a packet fails with the new `SetError::HeldTwice`
  (`XTCE_DYN_ERROR_SET_HELD_TWICE`, 72, in C; `SetError` in Python),
  leaving the store as it was. `instance-zero:first-in-packet` keeps the
  first, as 0.8.1 did except where an entry an
  `IndirectParameterRefEntry` chose comes before the packet's own.
  ([#331](https://github.com/vomlehn/tcs-xtce/pull/331))
- A constant parameter's float or integer `initialValue` of a
  calibrated telemetry type is compared with each packet's value under
  `--resolve-open constant-changed:runtime-error` as the value a packet
  holds for it: taken back through the calibrator to its raw value,
  rounded to what the encoding holds and calibrated again, an integer
  type's value then rounded as decoding rounds it. That takes the
  calibrator back, so under `--resolve-open calibrator-inverse:reject`,
  the default (undefined 158, in [the issues document][issues]), a
  document with such a constant is now refused, even a float in a 64-bit
  IEEE 754 encoding or any calibrated integer, whose values were compared
  exactly before: give `calibrator-inverse:invert` to compare it, or
  `constant-changed:update` to compare nothing.
  ([#348](https://github.com/vomlehn/tcs-xtce/pull/348))
- A stream's InvertAlgorithm can now report that it can't answer, and
  an answer that is neither 0 nor 1 is refused: either stops the stream
  with an `InvertFailed` or `InvertAnswer` error naming the stream and the
  algorithm (`XTCE_PK_INVERT_FAILED`, 33, and `XTCE_PK_INVERT_ANSWER`, 34,
  in C). The hooks' signatures change, so a program that supplies one
  must change with them; the next version is 0.9:
  - Rust: the runtime's `BitInvert`, the run-time codec's
    `Algorithm::bit_invert` and `bit_invert_in`, and generated streams'
    InvertAlgorithm functions return `Option<u8>`, `None` for no answer;
    a generated stream's `push`, `FrameSync::push` and `push_inverting`,
    and the run-time codec's `Deframer::push` return a `Result`.
  - C: an InvertAlgorithm is `bool f(..., uint8_t bit, uint8_t* out)`,
    returning false for no answer (`xtce_pk_invert_fn`,
    `xtce_pk_invert_ctx_fn`, `xtce_dyn_bit_invert_fn`,
    `xtce_dyn_bit_invert_in_fn` and generated `P_..._invert_fn`); a
    generated stream's `push`, `xtce_pk_frame_sync_push(_ctx)`,
    `xtce_pk_frame_bit`, `xtce_pk_frame_matches`, `xtce_pk_frame_emit` and
    `xtce_pk_frame_run` take an `xtce_pk_error*` and return an `XTCE_PK_`
    code, and `xtce_dyn_deframer_push` takes a `why` buffer and returns an
    `xtce_dyn_result` (`XTCE_DYN_ERROR_INVERT`). `xtce_pk_frame_spec`
    gains the `stream` and `inverter` names its errors give. C++'s
    `Deframer::push` returns a `Result<void>`.
  - Python: a function may return `None` for no answer;
    `tcsxtce.packet.FrameSync` takes `stream` and `inverter` names.

  ([#353](https://github.com/vomlehn/tcs-xtce/pull/353))
- The functions of a custom criterion, a CustomAlarm, a custom checksum
  and a CustomStream's DecodingAlgorithm can now report that they can't
  answer, and that is an error naming the algorithm, never a false, a
  level or a checksum made up in its place: `CriterionFailed`,
  `AlarmFailed` (naming the value too), `ChecksumFailed` (naming the
  checksum field too) and `DecodeFailed` (naming the stream too). A
  custom alarm's level above 5, which was taken as 5, is now the error
  `AlarmLevel`; one whose function isn't set still gives 0. Decoding and
  encoding fail where such a criterion or checksum is; `alarms()` and
  `monitor()` judge the other values, giving the failed one no level,
  and return the first error; `validity()` and `algorithms()` fail; a
  stream stops, as for an InvertAlgorithm. The hooks' signatures change,
  so a program that supplies one must change with them; the next
  version is 0.9:
  - Rust: generated hooks of a criterion return `Option<bool>`, of an
    alarm `Option<u8>` and of a checksum `Option<u64>`, `None` for no
    answer, and a DecodingAlgorithm `bool`, false when it can't decode;
    a generated packet's `alarms()` returns `pk::Result<()>`, and its
    `validity()` and `algorithms()` a `pk::Result` of what they gave.
    The runtime's `Checksum::Custom` takes the algorithm's name after
    its function, which returns `Option<u64>`, as do
    `BitReader::checksum_by` and `Writer::checksum_by` and
    `patch_checksum_by`, which take the field's and the algorithm's
    names; `StreamDecode` returns `bool`. The run-time codec's
    `Algorithm::criterion`, `alarm`, `checksum`, `checksum_in`,
    `stream_decode` and `stream_decode_in` take functions of the same
    returns; `Mission::alarms`, `set_alarms`, `monitor_alarms`,
    `validity`, `judge` and `derived` return these errors, and
    `StreamError::why` is a `StreamFault`: `Sync`, the synchronizer's
    error it was, now named `SyncError` (it was `InvertError`, and has
    `OutsideLock` too), or `Decode`.
  - C and C++: the error codes `XTCE_PK_CRITERION_FAILED` (35) to
    `XTCE_PK_DECODE_FAILED` (39). Generated hooks return `bool`, true
    when they answer, their answer going through a last out-parameter:
    a criterion's `bool* out`, an alarm's `uint8_t* out` and a
    checksum's `uint64_t* out` (`xtce_pk_checksum_fn` and
    `xtce_pk_checksum_ctx_fn`); `xtce_pk_stream_decode_fn` and a
    DecodingAlgorithm's typedef return `bool` too. A generated packet's
    `T_alarms`, `T_validity` and `T_algorithms` return an `XTCE_PK_`
    code, taking `size_t* n` for the count they gave and an
    `xtce_pk_error* err`, as `T_monitor` does. `xtce_pk_checksum_spec`
    gains `custom_name`, and `xtce_pk_read_checksum_ctx` and
    `xtce_pk_patch_checksum_ctx` the algorithm's name. The run-time
    codec's `xtce_dyn_criterion_fn`, `xtce_dyn_alarm_fn`,
    `xtce_dyn_checksum_fn` and `xtce_dyn_checksum_in_fn` return `bool`
    with an out-parameter, and its stream decoders `bool`; a stream
    stopped by its decoder gives `XTCE_DYN_ERROR_DECODE` (87), and an
    `AlarmLevel` error's level is in the result's `got_i`.
  - Python: a function in `HOOKS` of a generated module, or given to
    `Mission.set_algorithm`, returns `None` for no answer (a
    DecodingAlgorithm too); each error is a `PacketError` of that kind,
    raised, and the one `alarms()` or `monitor()` raises, and the run-time
    codec's `Mission.alarms`, `set_alarms` and `monitor_alarms` too,
    holds in its attribute `levels` the list it would have returned. In
    generated Python a criterion's `None` was taken as false and an
    alarm level outside 0 to 5 as the nearer of them; in both, a
    DecodingAlgorithm's `None` was taken as no bytes, and a criterion's,
    alarm's or checksum's `None` that wasn't taken so was a `TypeError`.
    An alarm level below 0 or above 255 is now a `ValueError`, as an
    InvertAlgorithm's answer is. A generated packet's custom checksum is
    given to the runtime's `checksum` as `("custom", function,
    algorithm)`.
  - Generated C and Python under `--resolve-open
    validity-effect:withhold`, for a value with both its own
    ValidityCondition and an alarm, read the value in its own alarm
    through that condition, as withheld; they read it as it is now, as
    the generated Rust does. In Python a condition that couldn't be
    evaluated so stopped `alarms()` before the other values were judged.

- An integer type, a parameter's or an argument's, held in a
  `FloatDataEncoding` with a calibrator, a `DefaultCalibrator` or a
  `ContextCalibratorList`, is now accepted, where it was refused with
  `--resolve-open encoding-kind:reject` (undefined 65, in [the issues
  document][issues]). It is read as an integer type in an
  `IntegerDataEncoding` with a calibrator is, in the run-time codec and
  the generated Rust, C, C++ and Python: the float, in any float format
  tcs-xtce reads, is calibrated and the result rounded as
  `calibrated-rounding` says (undefined 14), and encoding takes the
  integer back through the calibrator as `calibrator-inverse` (undefined
  158), or for a command's type `command-calibrator` (contradictory 57),
  says. Without a calibrator, such a type is still refused.
  ([#355](https://github.com/vomlehn/tcs-xtce/pull/355))
- An entry located a fixed distance from the end of a packet whose size
  varies, itself of a fixed size, with bits placed before it, is now
  refused under `--resolve-open overlap:reject`, the default, as a packet
  too short for it and the entries before it puts it over them
  (undefined 8, in [the issues document][issues]); it was accepted, and
  such a packet failed with `BadPosition`. Where a value gives the
  distance or the entry's size, undefined 8 doesn't cover the place, and
  such a packet still fails with `BadPosition` under every reading; the
  size includes that of copies a value counts, laid back a fixed
  distance from the end (the user's decision, 2026-12-31), as the manual
  and the issue's reading now say. Under
  `overlap:overwrite`, which `all:tcsxtce-0` gives, decoding now reads
  those bits again, where it failed with `BadPosition`; under
  `overlap:runtime-error` it still fails. Give `overlap:runtime-error`
  for the old behaviour. This holds under `end-not-last:fit` too, whose
  description in the manual now says where decoding and encoding place
  the entry and the entries after it. Fields after such an entry that
  fill its distance exactly now end at the packet's end, as decoding and
  encoding place them, where `check-span:reject` took up to a byte of
  padding to follow them and refused the document.
- A container whose entries may take more bits than its
  `BinaryEncoding`/`SizeInBits`, which 0.8.1 read, failing with `BadSize`
  in a packet whose entries did, is refused by default under the new
  `--resolve-open size-overrun` (incomplete 36, in
  [the issues document][issues]); a `DynamicValue` size is judged by
  the least its value can give. Give `size-overrun:runtime-error`, or
  `all:tcsxtce-0`, for the old behaviour. Entries that take more than a
  fixed size in every packet are refused as before, now as unsupported
  rather than invalid, the message naming `size-overrun:entries-win`.
- A `ValidityCondition` on a parameter that no container holds, whose
  values come only from a command's `ParameterToSet`, the program's sets
  or its `initialValue`, which 0.8.1 read and never judged, is refused by
  default under the new `--resolve-open validity-without-packet`
  (undefined 192, in [the issues document][issues]), as XTCE doesn't say
  whether or when such a condition is judged. Give
  `validity-without-packet:never`, or `all:tcsxtce-0`, for the old
  behaviour. Its readings `on-set` and `on-set-and-initial` are refused
  as not implemented: they are a processor's work.
- A `ParameterToSet` whose `setOnVerification` names a stage none of its
  meta-command's verifiers checks, on a meta-command with some verifiers,
  which 0.8.1 read as set when the stage before it is reached, is refused
  by default under `--resolve-open stage-without-verifier`, which until
  now covered only an `Interlock` and an alarm suspension (incomplete
  12, in [the issues document][issues]): the Element Description takes
  such a stage as completed, but doesn't say when. Give
  `stage-without-verifier:assumed`, or `all:tcsxtce-0`, for the old
  behaviour. A `ParameterToSet` on a meta-command with no verifiers at
  all is read as before.
- A `ParameterToSet` whose `setOnVerification` names a stage every
  verifier of which has an `ArgumentRestrictionList` (XTCE 1.3), or,
  under `stage-without-verifier:assumed`, a stage reached from such a
  one, which 0.8.1 read as set when those verifiers pass, is refused
  under `--resolve-open verifier-restricted:reject` (undefined 156) and,
  under `verifier-restricted:present-always`, under
  `restricted-stage-empty:reject` (undefined 157), as an `Interlock` or
  an alarm suspension waiting for such a stage already was: XTCE doesn't
  say whether a command sent with argument values the lists leave out
  has the verifiers, nor, if it has, whether the parameter is set. There
  is no way to get the old behaviour: both points came after 0.8.1, so
  `all:tcsxtce-0` refuses too, and `restricted-stage-empty`'s other
  readings, `never-reached` and `released-at-timeout`, are not built
  yet. To read such a document, give the stage a verifier with no
  `ArgumentRestrictionList`.
- An alarm with context alarms and no `DefaultAlarm`, which 0.8.1 gave
  the level normal where none of its contexts held, is refused by
  default under the new `--resolve-open context-none-active`
  (incomplete 42), unless its contexts always match. Give
  `context-none-active:normal`, or `all:tcsxtce-0`, for the old
  behaviour, or `context-none-active:no-level` to give such a value no
  level, its sample recorded but not counted, as Yamcs gives it no
  monitoring result; the run-time codec and the generated Rust, C and
  Python read all three.
- A little-endian value of more than a byte that isn't whole bytes, with
  `bitOrder` `leastSignificantBitFirst`, is laid out by `--resolve-open
  partial-bit-order` alone, whatever `partial-byte-order` says (undefined
  3). Under `partial-byte-order:lsb-first-fill` such a value was laid out
  as C bit fields are while `partial-bit-order` was `reject`, and refused
  otherwise; it is now refused under `partial-bit-order:reject` and laid
  out by its other readings. Under `partial-byte-order:padded-bytes-reversed`
  it was refused, naming `--match-implementation bit-order:spp`; it is now
  laid out by `partial-bit-order` too. To keep the C bit-field layout,
  remove the `bitOrder`, or give `--match-implementation bit-order:yamcs`,
  which ignores every `bitOrder` as Yamcs does.
- `--resolve-open no-value-yet-validity:reject` checks the
  ValidityCondition of a parameter in no packet in a document with an
  IndirectParameterRefEntry too, the entry holding only the parameters
  its value can name; it refused nothing there.
- Under `--resolve-open binary-partial:right-aligned` (which
  `all:tcsxtce-0` gives), binary data whose size another value gives may
  be any number of bits, where it failed with `BadSize` unless whole
  bytes; as each packet is read, such data occupies only its bits, the
  next entry following at once, as the schema's `SizeInBits` says
  (incomplete 6). Where such a size need not be whole bytes, the value
  giving it is a field the application sets when encoding, in generated
  code and the run-time codec alike, rather than one worked out from the
  data's length; a size always a multiple of 8 bits is worked out as
  before. Give `binary-partial:reject` for the old behaviour.
- `--resolve-open alarm-reevaluation` is never reached for the
  ValidityCondition of a parameter that no container holds, whatever it
  reads and under every reading of `validity-without-packet`: being
  evaluated again concerns a sample of the judged parameter arriving in
  its packet, and such a parameter never comes in one. Alarms, and the
  conditions of parameters a packet holds, that read a parameter of
  another packet are refused under `alarm-reevaluation:reject` as
  before (incomplete 17 and undefined 192, in
  [the issues document][issues]).
- Under `--resolve-open validity-without-packet:never`, which never
  judges the ValidityCondition of a parameter that no packet holds,
  `no-value-yet-validity` isn't reached for that condition, whatever it
  reads (undefined 129 and 192, in [the issues document][issues]). An
  `IndirectParameterRefEntry` holds only the parameters its value can
  name, for this point and for `alarm-reevaluation`.
- `--resolve-open alarm-reevaluation` (incomplete 17) is never reached
  for an alarm or ValidityCondition that reads an algorithm's output no
  container holds: no packet updates that output, so the alarm or
  condition is judged once for each packet of its own parameter, where
  `derivation-order` (undefined 185) says (the user's decision,
  2026-12-31). tcs-xtce already behaved so; its documents now say so,
  and a test pins it.
- Fourteen points the XTCE documents settle, beyond reasonable doubt, no
  longer have a `--resolve-open` option: tcs-xtce always does what the
  text says, and the option's name gives an error saying there is no such
  issue (see "Where the Element Description settles a point" in the
  [manual][manual], and each point's "Why no option" in
  [the issues document][issues]). Each did the settled reading under its
  `tcsxtce-0` pin or one of its readings, so only the default changes:
  what it refused is now read.
  - `argument-calibrated` (contradictory 38): a comparison on an argument
    reads `useCalibratedValue` as on a parameter, the calibrated value
    by default (`as-telemetry`); `reversed-for-commands` is gone.
  - `assignment-initial` (undefined 37): a derived meta-command's
    `ArgumentAssignment` fixes the value whatever its base's
    `initialValue`, and the run-time codec packs it with no value set.
  - `check-encode` (undefined 93): encoding computes an error check's
    field (`compute`); `caller-value` is gone, and with it the run-time
    codec's `CheckGiven` error (`XTCE_DYN_ERROR_CHECK_GIVEN`, 60, in C,
    a number now unused). A value set that differs still fails with
    `Computed`.
  - `context-alarms`, `context-held-alarm` and `empty-context-alarm`
    (contradictory 82, incomplete 34): the first `ContextAlarm` whose
    `ContextMatch` holds gives the level, else the `DefaultAlarm`;
    `most-severe` and `fall-through` are gone, and with them the point
    only `fall-through` reached and the alarm-state functions it used
    (`AlarmState::update_from` and `holds`, `xtce_pk_alarm_update_from`
    and `xtce_pk_alarm_holds`). An XTCE 1.2 `ContextAlarm` that defines
    no alarm gives none (`no-alarm`, the user's Q-eca-1);
    `default-alarm` is gone.
  - `context-no-match` (undefined 94): with no context matching and no
    `DefaultCalibrator`, the value is its raw value (`raw`);
    `runtime-error` is gone.
  - `trigger-update` (ambiguous 104): every value a packet holds is an
    update (`every-sample`).
  - `condition-unplaced-argument` (undefined 171): such a condition
    compares the value the program gives (`argument-value`);
    `--match-implementation condition-unplaced-argument:yamcs` stays,
    and a condition Yamcs reads, on another entry, now compares that
    value too, where it was refused.
  - `set-derivation-12` (undefined 183): an XTCE 1.2 `ParameterToSet`'s
    `Derivation` is read without its `TriggerSet` and
    `outputParameterRef` (`ignore-trigger`).
  - `alias-refs` (contradictory 70): a reference with `:` is refused by
    the schema's check, with no option; `namespace` is gone.
  - `self-name` (undefined 86): a SpaceSystem named by its own name from
    inside itself is an unresolved reference, as `self-name:tcsxtce-0`
    gave; `includes-self` is gone.
  - `system-alias-path` (undefined 70): a path step that is a
    SpaceSystem's alias is an unresolved reference (`not-visible`), its
    message naming the SpaceSystem's name to write.
  - `block-step-abstract` (undefined 60): a block's step naming an
    abstract meta-command is an issue in the document rather than
    unsupported.
- `--resolve-open restriction-pattern` (undefined 18) keeps only
  `reject`, for a pattern outside the syntax of string alarms'
  `matchPattern`: a pattern in that syntax is read with no option, a
  match anywhere in the string being enough, as the Element
  Description's examples say; `whole` and `search` are gone.
- In Rust, `tcsxtce_parse::resolve::DEPARTURES` is a slice,
  `&[Departure]`, rather than an array of 19, so that adding a departure
  changes no count. Code that named its type as an array names it as a
  slice; its elements, their order and `DEPARTURES.len()` are as before.
- Points the XTCE texts settle have no `--resolve-open` option any more;
  tcs-xtce does what the texts say, and giving a removed tag is an error
  naming it (each point's page in the manual cites the passages):
  `binary-span` (incomplete 6: binary data occupies its `SizeInBits`
  exactly), `bit-order-scope` (a least significant bit first
  value's bits ordered within each byte), `mixed-bit-order` (fields of
  different bit order share an octet), `derived-check-span` (a derived
  container's check covers it from its start), `dynamic-match` (derived
  containers laid over one another), `repeat-back-location` (a
  RepeatEntry placed from the end by its last copy), `repeated-check`
  (each copy checked on its own), `segment-order` (the first segment
  holds the most significant bits), `subset-initial` (a subset's
  initial value by zero-based indices) and `utf-byte-order` (a byte
  order mark, with `--match-implementation utf-byte-order` as before).
- `--resolve-open fixed-value-short` is gone: a FixedValueEntry whose
  `binaryValue` is shorter than its size has its leading bits zero, with
  a warning, and `--match-implementation fixed-value-short:yamcs` refuses
  it, as Yamcs 5.14.2 does.
- Readings the texts rule out are gone from points that stay open:
  `partial-byte-order` keeps `reject` and `octet-groups`, its
  `padded-bytes-reversed` becoming `--match-implementation
  partial-byte-order:spp` (space_packet_parser 6.2.0) and its
  `lsb-first-fill` the existing `partial-byte-order:yamcs`;
  `end-self-sized` keeps `reject` alone; `non-abstract-base:base`
  refuses a hierarchy a stream carries; `repeat-encode` reads only a
  repeated argument, a repeated parameter's copies each encoded from
  their own values; and `string-bit-order` reads only strings with a
  size tag.
- An enumeration whose labels' `value` to `maxValue` ranges overlap is
  refused as invalid, not as unsupported, and `--resolve-open
  enum-overlap` is gone with its reading `first`: the schema's appinfo
  on `EnumerationList`, "Check that values do not overlap in the
  mappings", makes such a document an error (undefined 20, in
  [the issues document][issues]). Give each label values no other label
  has.
- A float type's `sizeInBits`, written or left to its default of 32, is
  a hint that never changes a value, and `--resolve-open
  float-type-size` is gone with its readings: the specification and
  schema call it a hint, and the Element Description only recommends a
  size to authors (ambiguous 25, in [the issues document][issues]). A
  type narrower than its encoding is no longer refused, and the reading
  `type-size`, which rounded a 32-bit type's values to a 32-bit float's,
  is gone; `encoding-size`, tcs-xtce 0's reading, is what every version
  now does. In Rust, `VType::single` is gone.
- A `PolynomialCalibrator` with two or more `Term` elements of one
  `exponent` adds their coefficients, and `--resolve-open
  polynomial-terms` is gone with its readings: each `Term` is a term of
  the polynomial expression, whose value is the sum of its terms
  (contradictory 86, in [the issues document][issues]). Such a
  calibrator is no longer refused; `accumulate`, tcs-xtce 0's reading,
  is what every version now does, and `--match-implementation
  polynomial-terms:yamcs` still keeps only the last term of an
  exponent, as Yamcs does.
- An uncalibrated integer type's value is always its encoding's,
  whatever its `signed` says, and `--resolve-open signed-encoding` is
  gone with its readings: the schema says `signed` describes the
  engineering value and is not to be confused with the raw encoding
  (contradictory 54, in [the issues document][issues]). `keep-raw`,
  the old default and tcs-xtce 0's reading, is what every version now
  does; `wrap`, which read the bits as the type's sign said, and
  `reject` are gone.
- A spline calibrator follows the schema outside and between its
  points, with fewer `--resolve-open` points (incomplete 8, undefined
  96 and ambiguous 6, in [the issues document][issues]): with
  `extrapolate` true a raw value outside the points extends the end
  segment's interpolation, and `spline-extrapolate` is gone with its
  readings (`end-segment`, tcs-xtce 0's, is what every version now
  does; `clamp` is gone); with `extrapolate` false such a value has
  none and fails at run time, and `spline-outside` is gone with its
  reading `clamp`, which extrapolated where the document says not to.
  Points whose orders differ among 0 and 1 are no longer refused under
  `spline-order:reject`: a point's order covers the segment from it to
  the next point, as the schema says of order 0; a segment of order
  above 1 still is. In Rust, `Spline::clamp` and `Spline::clamp_range`
  are gone.
- Under `--resolve-open string-fixed-padding:strip-nul` a fixed-size
  UTF-16 or UTF-32 string ends at a whole zero code unit, with no
  option, and `nul-width` is gone (ambiguous 108, in [the issues
  document][issues]): the schema calls its default terminator "null",
  a character, which read as one zero byte would end almost every
  UTF-16 string before its first character.
- A fixed string size counts its size tag and terminator under every
  reading (undefined 12): `string-size-includes:counted-apart` now
  speaks of `maxSizeInBits` alone, and `string-size-includes:reject`
  no longer refuses a fixed-size string, as the schema makes
  `FixedValue` the string's whole size in its container.
- An XTCE 1.3 `Variable` string with a `DynamicValue` or
  `DiscreteLookupList` and a size tag or terminator is read as its
  schema says, the tag or terminator ending it within that allocation,
  and `string-sizes:reject` no longer refuses it (contradictory 7).
  An XTCE 1.2 one is asked about as it is converted, under
  `string-sizes`, as before.
- A binary `initialValue` shorter than its size is padded with zeros
  at the front, with no option, and `initial-binary-short` is gone
  (incomplete 2, in [the issues document][issues]): the schema's
  "truncated from the MSB (leftmost)" aligns the value as a number,
  which only zeros at the front leave unchanged.
- `number-format-overflow:all-digits` is gone, with
  `IntegerOverflow::AllDigits` in Rust, `XTCE_PK_FORMAT_ALL_DIGITS` in
  C and `overflow="all-digits"` in Python (incomplete 13, in [the
  issues document][issues]): `maximumIntegerDigits` is an upper bound,
  which showing every digit would pass. `reject` and `value-error`
  stay.
- `valid-range-inheritance:intersect` is gone (contradictory 81, in
  [the issues document][issues]): XTCE 1.2 and 1.3 have an argument's
  ranges define the universe of its valid values, and the XTCE 1.1
  annotation it came from spoke of a `ValidRange` 1.2 and 1.3 argument
  types don't have. `reject`, `override` and `prepend` stay.
- The issues document says no reading of undefined 165
  (`v12-lookup-default`) will supply a value where no condition of an
  XTCE 1.2 `DiscreteLookupList` holds, as no text gives one.
- A `BlockMetaCommand` may have the name of a meta-command in its
  SpaceSystem, and `--resolve-open block-names` is gone with its reading
  `separate`, which is now what tcs-xtce always does: the schema gives
  each its own key, and the annotation that may say otherwise can't make
  a document invalid (ambiguous 19, in [the issues document][issues]). A
  step or reference with the name means the meta-command.
- An XTCE 1.2 container whose `BinaryEncoding` gives a `bitOrder` or
  `byteOrder` other than the default is always refused: `--resolve-open
  container-order:ignore` is gone, as the 1.2 schema says such an order
  may change the byte order, which the Green Book's "should be ignored"
  can't overrule, and nothing says how it would combine with each
  entry's own (contradictory 2, in [the issues document][issues]).
  `reject` stays, the point's only resolution.
- A static alarm's ranges that don't nest are taken as written, a value
  in the ranges of several levels being at the most severe, and
  `--resolve-open alarm-nesting` is gone with its reading `most-severe`,
  which is now what tcs-xtce always does: only the schema's
  documentation says the ranges nest, and documentation can't make a
  document invalid (undefined 45, in [the issues document][issues]).
- `--resolve-open array-order` defaults to `row-major`, not `reject`: the
  schema says the document means row-major order, and the Green Book's
  leaving the order to the parties gives way to it (contradictory 50, in
  [the issues document][issues]). `reject` and `column-major` stay, the
  latter for data exchanged under an agreement made outside the
  document.
- An Interlock's `verificationProgressPercentage` with a stage other
  than `queued` or `executing` has no effect: the Interlock is reported
  without it (`percent` is `None`), with a warning, and `--resolve-open
  progress-stage` is gone with its reading `as-given`, which reported it
  as given. The schema's annotation says it "Only applies when the
  verificationToWaitFor attribute is 'queued' or 'executing'", and the
  Green Book's example pairing it with `complete` gives way
  (contradictory 67, in [the issues document][issues]).
- `--resolve-open time-no-encoding:invalid` is gone: a time type without
  an `Encoding` is valid, as only the schema's documentation says it
  must have one, and documentation can't make a document invalid
  (contradictory 12, in [the issues document][issues]). `reject`, the
  only resolution, still refuses one a packet lays out.
- A meta-command's `CommandContainer` named from anywhere but a
  meta-command whose `BaseMetaCommand` is its own -- by a telemetry
  container, a `CommandContainerSet` container, or another
  meta-command's container -- is refused with no option, the message
  saying the container is private to its meta-command (XTCE 1.3 schema,
  line 2039). The `--resolve-open` issues
  `telemetry-command-container`, `command-container-extend` and
  `foreign-command-container` are gone, with the `own-arguments`
  readings of the latter two. In the assigned demo, `Joined`, which
  used one, is removed, and `Named` extends a `CommandContainerSet`
  container in place of another meta-command's.
- A command's calibrator, an argument type's or a `CommandMetaData`
  parameter type's, always maps the raw value to the engineering value,
  as every normative text says (XTCE 1.3 schema, lines 2815, 4055 and
  4148), so encoding inverts it; `--resolve-open command-calibrator`
  is gone. Yamcs's reading, an argument type's calibrator evaluated on
  the engineering value, is `--match-implementation
  command-calibrator:yamcs` (checked at Yamcs 5.14.2), which the
  assigned demo now gives in place of `command-calibrator:direct`.
- A calibrated type's `ValidRange` or `ValidRangeSet` applies to the
  value its `validRangeAppliesToCalibrated` names, as the schema gives
  it: the calibrated value when it is left out or `true`, the raw value
  when it is `false` (XTCE 1.3 schema, lines 3569, 3642, 3796 and
  3813). `--resolve-open valid-range-domain` is gone, with its
  `tcsxtce-0` pin, which left a range marked `false` unchecked, as
  tcs-xtce 0 did; such a range is now checked against the raw value.
- A meta-command's significance is taken with no option, whether it must
  be confirmed before sending being the commanding system's choice, as
  the specification and the schema say (XTCE 1.3, 6.1.3.2.5, p. 15;
  schema lines 2071 and 2076). `--resolve-open significance-confirm`
  is gone, and so is the `confirm_required` field that reported its
  reading: from `Significance` in Rust and C++, from C's
  `xtce_dyn_significance_info`, and from the significance `dict` in
  Python.
- An aggregate's member of an array type is taken, laid out packed as any
  member, as the schema's type allows and the Element Description sides
  with (660.1-G-2, 4.3.2.4.11.2, p. 4-110), against `MemberType`'s
  "currently not supported" (XTCE 1.3 schema, line 3672).
  `--resolve-open aggregate-array` is gone, and so is
  `--match-implementation aggregate-array:yamcs`, which now did what
  tcs-xtce does; the assigned demo no longer gives it.
- A transmission constraint is reported as holding its command while its
  condition is true (`send_when_true` false), as the specification and
  the schema say (XTCE 1.3, 6.1.3.2.4, p. 15; schema line 2367).
  `--resolve-open constraint-sense` is gone, with its `tcsxtce-0`
  pin, `send-when-true`. Yamcs's reading, holding the command until
  the condition is true, is `--match-implementation
  constraint-sense:yamcs` (checked at Yamcs 5.14.2).
- A derived meta-command's transmission constraints, parameters to set
  and Complete verifiers are appended to its bases', as the
  specification and the schema say (XTCE 1.3, 6.1.3.2.8 and 6.1.3.2.9,
  p. 15; schema lines 2282, 2394 and 2422); its own Execution verifier
  replaces its base's, as the specification and the Element
  Description's Table 4-20 say; a same-named Complete verifier is kept
  beside its base's; and its entry for a parameter a base also sets
  replaces the base's, among its own entries, as Table 4-20 says.
  `--resolve-open verifier-inheritance`,
  `parameter-to-set-inheritance` and `sending-inheritance` are gone,
  and with the last its `tcsxtce-0` pin, `inherit`, which put a
  command's own constraints first; `commanding.xtce`'s readings no
  longer give it, so its constraints now come base first.
- A `ChangeAlarmRanges` of the inside form with more than one range is
  taken, its ranges nesting as a static alarm's inside ranges do, the
  schema's order of a change alarm's ranges being the outside form's, as
  the Element Description reads a change alarm's `rangeForm`
  (660.1-G-2, 4.3.2.3.7.6, p. 4-62). `--resolve-open
  change-inside-order` is gone; its `tcsxtce-0` pin was what
  tcs-xtce now does.
- A string type's `SizeRangeInCharacters` is taken, with no option, as
  the range of Unicode code points each of its characters must have, as
  `StringDataType`'s annotation says ("restricts the character set",
  XTCE 1.3 schema, line 3744) and the Element Description sides with
  (660.1-G-2, 4.3.2.4.2.8, p. 4-71). `--resolve-open size-range` is
  gone, with its `characters` reading, which took it as the least and
  most characters. A string session variable no longer takes its room
  from it, and needs `--session-room` or `--dynamic-allocations`;
  the generated C calls the new runtime function
  `xtce_pk_utf8_in_range`; `OutOfRange`'s message says "its allowed
  characters" in place of "its allowed number of characters"; and the
  assigned demo's call sign is printable ASCII but a space, of any
  length, in place of 2 to 4 characters.
- In a document written in XTCE 1.2, a CRC's `reflectData` and
  `reflectRemainder` reverse bits, with no option, the one meaning
  XTCE 1.2 gives them (XTCE 1.2 schema, lines 3737 and 3738);
  `--resolve-open data-reflect` and `remainder-reflect` now apply to
  XTCE 1.3 documents alone. As XTCE 1.2 gives a container's CRC no
  `parameterRef`, no XTCE 1.2 CRC is computed yet (undefined 104).
  `tcsxtce_parse::Document` gains `set_converted_from` and
  `converted_from`, which the `tcs-xtce` command sets on a document
  it converts.
- `--resolve-open forward-condition` is split in three. A derived
  container's `RestrictionCriteria` on its own entries are tested once
  those entries are decoded, with no option, as the Green Book reads
  them where the specification's sentence is ambiguous (660.1-G-2, 5.8.3,
  p. 5-29; contradictory 17): what `decode-then-test` did. A telemetry
  condition on a value decoded after it stays `forward-condition`,
  whose one reading is `reject`. A command's `IncludeCondition` on a
  later argument is the new issue `forward-argument-condition`, with
  `reject` and `given-value`, which was
  `forward-condition:given-value`.
- `--resolve-open base-type-merge` is gone (contradictory 9). A derived
  type's XML attributes, such as `sizeInBits` and `signed`, are its
  own where it gives them, as the schema's annotation of `baseType`
  says any may be redefined (XTCE 1.3 schema, lines 3241 and 3285), and
  its elements are inherited as the Element Description's Tables 4-1 and
  4-2 say. Both `table-rules`, the `tcsxtce-0` pin, which kept the
  base type's attributes, and `replace-or-merge`, Yamcs's reading, are
  gone; `--match-implementation base-type-merge:yamcs` reads types as
  Yamcs does, and `tests/samples_check.py` uses it.
- Where the Element Description (CCSDS 660.1-G-2) contradicts the XTCE
  specification or schema, tcs-xtce follows the normative text, which
  the XTCE 1.3 specification makes the schema (clause 2 and 6.3), and
  each issue's reading notes the conflict (the user's decision P-1,
  2026-12-31). These open points are settled so, their options and their
  `tcsxtce-0` pins gone (P-2); giving one names it as unknown:
  - `range-form` (contradictory 33): an alarm range without a
    `rangeForm` is of the outside form, the schema's default; the pin
    `inside` is gone.
  - `boolean-strings` (contradictory 39): a boolean type's default
    strings are `True` and `False`, the schema's defaults, where the
    default took `true` and `false`; `lowercase` is gone. A value written
    `true` for a type without strings of its own is then an `xs:boolean`
    and not one of its strings: taken where XTCE writes an `xs:boolean`,
    refused in the type's own `initialValue`, and in a Member's refused
    by `--resolve-open boolean-values` by default (see the boolean forms
    entry under Changed).
  - `name-characters` (contradictory 32): a name takes every character
    the schema's `NameType` allows.
  - `sync-pattern-length` (contradictory 43): a sync pattern longer than
    its `patternLengthInBits` loses its leftmost bits, as the schema
    says.
  - `base-assignments` (contradictory 24): a `BaseMetaCommand` without
    an `ArgumentAssignmentList` assigns nothing, as the schema's
    `minOccurs="0"` allows.
  - `enum-number` (contradictory 10): an enumeration's value is one of
    its labels; a number that is no label is refused, where the pin
    `label-first` took it as a value, and `value-first` is gone. The
    refusal says to write the label (the one whose value the number is,
    where there is one). It is invalid where an `appinfo` makes the type
    a rule: an `initialValue` of a Parameter, an Argument, an aggregate
    Member or an enumerated type, and a ParameterToSet's `NewValue`; and
    unsupported in an ArgumentAssignment's `argumentValue`, a
    Comparison's `value` and a ComparisonCheck's `Value`, where only the
    schema's documentation says it is a label.
  - `float-size` (contradictory 6): a float size the schema's notes give
    only other formats, such as a 16-bit `TI` or a 128-bit `IBM`, is
    refused as invalid, as the schema's `appinfo` has the size checked
    against the format; `any-listed-size` is gone.
  - `abstract-packet` (contradictory 61): an abstract container or
    meta-command is never a packet; `pack` is gone, and with it
    `abstract-packet-check` (undefined 178), which only `pack` reached.
  - `command-container-base` (contradictory 25): a `CommandContainer`
    without a `BaseContainer` doesn't extend its `BaseMetaCommand`'s
    container, where the default refused it. Yamcs's reading, which
    `extend` gave, is `--match-implementation
    command-container-base:yamcs`.
  - `repeat-count` (contradictory 15): in an XTCE 1.3 document a
    `RepeatEntry`'s `Count` is the number of entries, where the default
    refused it; `count-extra` is gone for XTCE 1.3. An XTCE 1.2 document's
    `Count` is `--resolve-open repeat-count-12`'s, refused by default,
    `count-all` or `count-extra`, which adds one as the document is
    converted.
- `path-short-name` (contradictory 89) is settled with no option: a
  `parameterRef` or `outputParameterRef` with an index or a member after
  a name of one character, such as `a[1]`, `q.w` or `S/a[1]`, is valid
  and read like any other reference, where the default refused it. Only
  the pattern of `ExpandedNameReferenceWithPathType` refuses it; the
  type's annotation, the sibling `ExpandedNameReferenceNoPathType`, the
  specification's Note on Names and the Element Description (3.3.3.2)
  allow it, and where normative texts conflict the Element Description
  breaks the tie (the user's decision P-3). tcs-xtce excuses the
  pattern's refusal of exactly this case, always; every other reference
  the pattern refuses is still refused. `path-short-name:reject` and
  `path-short-name:any-name` are gone.
- These open points are narrowed so, their other cases unchanged:
  - `union-size` (incomplete 41): a matched container's own `SizeInBits`
    that always holds its entries is its extent among the containers laid
    over one another, where the default refused it; only a size its
    entries may run past is still refused by default.
  - `command-base-other` (contradictory 80): a `CommandContainer` that
    extends another meta-command's container than its `BaseMetaCommand`'s
    is refused as private to that meta-command whatever the reading, where
    `reject` named `named` as taking it; one that extends a container of
    a `CommandContainerSet` or of telemetry is still `reject` or `named`.
- A string alarm's `matchPattern` may match a part of the string, and
  `--resolve-open alarm-match` is gone with its readings: the Element
  Description's example raises "SHIELDS DOWN TO" in a string that starts
  with "REDALERT" (undefined 40, in [the issues document][issues]).
  `search` is what every version now does; `whole`, tcs-xtce 0's
  reading, is gone, so `all:tcsxtce-0` no longer matches only the whole
  string. Anchor a pattern with `^` and `$` to match the whole. In
  Rust, `tcsxtce_parse::regex::compile_match` takes only the pattern,
  and `same_strings`, which only the refusal used, is gone.
- A negative `instance` counts back from instance 0, wherever
  `--resolve-open instance-zero` puts it, and `--resolve-open
  instance-past` is gone with its readings: the schema counts forward
  and back from instance 0 on one scale (undefined 90, in [the issues
  document][issues]). `from-instance-zero` is what every version now
  does; `from-latest`, tcs-xtce 0's reading, is gone, so under
  `instance-zero:first-in-packet` a negative instance within the packet
  is refused, and by default `instance-zero:reject` refuses it where
  `instance-past:reject` did. `all:tcsxtce-0` reads it as before, as
  its `instance-zero:last` puts instance 0 at the latest value.
- `--resolve-open idle-pattern` keeps only `reject`: its reading
  `whole-container`, tcs-xtce 0's, which took a container's
  `idlePattern` for a whole idle container's and left the bits no entry
  occupies zero, is gone, as the schema says the pattern "is part of any
  unallocated space in the container" (contradictory 21, in [the issues
  document][issues]). `all:tcsxtce-0` now refuses such a packet too; how
  the pattern is laid in those bits stays open, and writing it is
  planned.
- Under `--resolve-open command-alarm-check:decode-only`, and so under
  `tcsxtce-0`, a value of a CommandMetaData parameter type whose alarm is
  a `CustomAlarm`, set by a `ParameterToSet` or packed by the program, is
  refused, naming `on-set`: the schema says a `CustomAlarm` "Will trigger
  on changes to the containing Parameter" (undefined 153, in [the issues
  document][issues]). Other kinds of alarm are read as before.
- A message whose container has a `BaseContainer` always has its bases'
  entries and criteria, and `--resolve-open message-container` is gone
  with its readings: the specification gives every derived container its
  bases' entries and criteria, and the Element Description's "should be
  ignored for Message", which contradicts it, gives way to the normative
  text (contradictory 60, in [the issues document][issues]). `with-base`,
  tcs-xtce 0's reading, is what every version now does, and such a
  message is no longer refused by default.
- A ParameterSet's `ParameterRef` gives the parameter it includes its
  own name in the `ParameterRef`'s SpaceSystem under every reading, so a
  name found through one is no longer refused by default, and
  `--resolve-open parameter-set-ref` keeps `reject` and `also-here` only
  for a name had already there and a chain of them: the Element
  Description imports the parameter "into this SpaceSystem ParameterSet"
  (undefined 69, in [the issues document][issues]). `ignore`, tcs-xtce
  0's reading, under which a `ParameterRef` had no effect on names, is
  gone, so `all:tcsxtce-0` now finds the parameter through it. A
  `ParameterRef` that names the name it gives itself, a loop of one link,
  or a chain of them that loops, is refused as a loop, naming each link,
  under either reading.
- `--resolve-open alarm-reevaluation` loses its reading `same-packet`,
  tcs-xtce 0's, which judged an alarm or `ValidityCondition` with its own
  packet's values alone, giving a parameter that packet doesn't hold no
  value: the schema makes instance 0 the parameter's current value where
  the container doesn't hold it (incomplete 17, in [the issues
  document][issues]). `all:tcsxtce-0` now refuses such an alarm or
  condition, as `reject` does; `own-update` reads the current value
  table. In Rust, `TableRef::own_packet` is gone.
- A `ChangeAlarmRanges` always compares the absolute value of the change
  with its ranges, and `--resolve-open change-sign` now reads only a
  time's `ChangePerSecondAlarmRanges`: the schema takes "the absolute
  value of each range and sampled value", and the Element Description's
  examples use only ranges symmetric about zero (contradictory 27, in
  [the issues document][issues]). `change-sign:signed`, tcs-xtce 0's
  reading, no longer applies to a `ChangeAlarmRanges`, so
  `all:tcsxtce-0` compares its absolute value too; a range of one with a
  negative bound that isn't symmetric about zero is refused under every
  reading. So `--resolve-open percent-change-baseline-negative` is gone,
  as its readings, `absolute` (tcs-xtce 0's) and `signed`, differ only in
  the change's sign: a percentage change is divided by the earlier
  sample's absolute value, and naming the issue is refused as naming no
  issue (incomplete 22). In Rust, C and Python the change rule's flag
  `CHANGE_NEGATIVE_SIGNED` (`XTCE_PK_CHANGE_NEGATIVE_SIGNED`) and the
  field `ChangeRule::percent_signed` are gone too.
  `tests/mission/percent-change-baseline.xtce` gives Y the same ranges as
  X.
- In an XTCE 1.3 document, an integer written with a `0x`, `0o` or `0b`
  prefix in a comparison's `value`, an argument's assignment or an
  `initialValue` is refused as invalid under every reading, and
  `--resolve-open integer-prefix` is gone: XTCE 1.3 says such an integer
  "is base 10 form" and its value is an `xs:integer` (contradictory 46,
  in [the issues document][issues]). `prefixed`, tcs-xtce 0's reading,
  no longer reads one, so `all:tcsxtce-0` refuses it too; write the
  number in base 10, as the message gives it. An XTCE 1.2 comparison's
  prefixed value is read by the new `integer-prefix-12` as the document
  is converted. A `FixedIntegerValueType`, such as an `idlePattern`,
  still takes the prefixes.
- A `ThisParameterOperand` in a `MathOperationCalibrator` is never the
  raw value being calibrated, and `--resolve-open calibrator-this` is
  gone: the schema calls the operand "the calibrator's value only" and
  sends the raw value to a `ParameterInstanceRefOperand` (ambiguous 5, in
  [the issues document][issues]). `calibrated-self` now reads it, as it
  reads an operand naming the calibrated value of the parameter
  calibrated (ambiguous 23): refused by default, with a message showing
  `<ParameterInstanceRefOperand parameterRef="NAME"
  useCalibratedValue="false"/>` for a document that meant the raw value,
  and refused as a loop under `calibrated-self:circular`. `raw`, tcs-xtce
  0's reading, is gone, so `all:tcsxtce-0` refuses the operand too;
  `--match-implementation calibrator-this:yamcs` (see Added) reads it as
  the raw value, as Yamcs does. Outside a calibrator the operand is settled, with no option: an XTCE
  1.2 `ParameterToSet`'s `Derivation` keeps it as the target's
  calibrated value, as XTCE 1.3 reads it. The demo missions and
  `tests/mission/undefined-arithmetic.xtce` name the raw value with a
  `ParameterInstanceRefOperand` instead.
- `--resolve-open algorithm-output` loses its reading `double`, tcs-xtce
  0's, under which an algorithm's output of an integer, enumerated or
  boolean type was the double the algorithm computed: the schema gives
  each such type values a double such as 0.5 is not (undefined 48, in
  [the issues document][issues]). `reject` and `typed` remain, and
  `all:tcsxtce-0` now refuses such an output as `reject` does. The test
  codecs of `tests/mission/algorithm-output-value.xtce` are generated
  under `typed` alone.
- `--resolve-open change-rate-span:samples` takes a change per second
  since the sample before only, refusing a `spanOfInterestInSamples`
  above 1 as unsupported: the schema calculates a time based change with
  `spanOfInterestInSeconds` and the samples span only a sample based one,
  and the Element Description ignores it (contradictory 71, in [the
  issues document][issues]). Earlier versions, and so `tcsxtce-0`, took
  the change since the sample that many before. The demo mission's
  `TrPctType` becomes a change per sample.
- A boolean value written in a document takes the form the schema gives
  where it is written: an `xs:boolean` (`true`, `1`, `false`, `0`) in a
  comparison, an assignment, a `NewValue` and a Parameter's or
  Argument's `initialValue`, and one of the type's strings in a boolean
  type's own `initialValue`, which must match one (ambiguous 8, in [the
  issues document][issues]). One of the type's strings in the first is
  refused as unsupported, and anything else in the second is an issue
  in the document. `--resolve-open boolean-values` now reads only a
  Member's `initialValue`, which gives no form; its `either`, tcs-xtce
  0's, no longer applies elsewhere, so `all:tcsxtce-0` reads those
  places this way too. The run-time codec's text of a boolean is one of
  its type's strings, read back the same way, and an
  `IndirectParameterRefEntry` chosen by a boolean compares it with
  `true` or `false`. In Rust, `ValueRules` has a new field, `bools`, of
  the new type `BoolForm`. The demo mission's `Arm` compares `Force`
  with `true`.
- The manual says an XTCE 1.2 document's alarm without a
  `minConformance` reads its `minViolations`, with no option, as the 1.2
  schema says, and `--resolve-open min-conformance` reads XTCE 1.3
  documents only (contradictory 26); a new test checks it.
- `--resolve-open size-overrun:entries-win` is gone: XTCE's schema makes
  a container's `SizeInBits` the number of bits it occupies, which
  entries can't run past (incomplete 36, in
  [the issues document][issues]; the user's decision, 2026-12-31).
  `reject`, the default, and `runtime-error` stay; a container whose
  entries take more than a fixed size in every packet is refused under
  both.
- `--resolve-open negative-size` is gone: a binary `SizeInBits` of `-1`,
  like any other negative size, is invalid, as a number of bits can't be
  negative (undefined 52, in [the issues document][issues]; the user's
  decision, 2026-12-31). `--match-implementation negative-size:yamcs`
  now reads every negative size that fits 32 bits exactly as Yamcs
  5.14.2 does (the user's decision, 2027-01-01), not as
  `negative-size:rest-of-packet` did: encoding writes all the value's
  bytes; decoding, without a decoding algorithm, reads none for `-1` to
  `-7` and fails for `-8` or less; and entries may follow the data.
  Without it a document that uses `-1` is refused whole, where
  `--skip-unsupported` used to skip only the packets that use it.
- The runtimes' reader of binary data of a negative size is renamed
  and takes the size: Rust's `BitReader::rest_bytes` is
  `negative_bytes(size_in_bits, field)`, Python's `rest_bytes` is
  `negative_bytes`, and C's `xtce_pk_read_rest` is
  `xtce_pk_read_negative(r, size_in_bits, field, out)`. Code generated
  by an earlier tcs-xtce that calls the old names must be generated
  again.
- A derived container's `SizeInBits` counts its own entries only, not
  those it inherits, as the Element Description's example has it
  (ambiguous 9, in [the issues document][issues]; CCSDS 660.1-G-2,
  9.3.2.5 and Annex A; the user's decision, 2026-12-31), with no
  option; 0.8.1 counted the whole packet. Its `containerEnd` is the end
  of its own entries' span.
- `--resolve-open inherited-size` now asks what a size a derived
  container inherits from its base (Table 4-19) measures: `reject`, the
  default, refuses it; `inherit-literally` counts the derived
  container's own entries; `not-inherited` leaves it unsized; and
  `whole-packet`, which `tcsxtce-0` takes, counts the whole packet, as
  0.8.1 did (the user's decision, 2027-01-01). Its old readings
  `own-packet` and `shared` give an error naming the new ones. A size
  is now inherited by a repeated copy of a container and by a
  container a command includes as well, where 0.8.1 didn't inherit
  it, but for `whole-packet`, which gives them none, as 0.8.1 did (the
  user's decision, 2027-01-01).
- A base's `SizeInBits` no longer pads its part of a command that
  extends it: a base meta-command's `CommandContainer`, or a container a
  `CommandContainer` names as its `BaseContainer`, is padded to its size
  only where it is itself the packet, as a telemetry base is (ambiguous
  9, in [the issues document][issues]; CCSDS 660.1-G-2, 4.4.5.2.3.4 c)
  and 4.4.5.2.4.9; the user's decisions, 2027-01-01 and 2027-01-02).
  0.8.1 padded it; the new `--resolve-open base-size-pads:padded`, which
  `tcsxtce-0` takes, does so too, and `base-size-pads:reject` refuses a
  command whose base's size would pad its part.
- A `CommandContainer` without a `BinaryEncoding` now has the size of
  the container it extends, its base meta-command's `CommandContainer`
  or a container of a `CommandContainerSet` or of telemetry, as the
  Element Description's Table 4-19 says of containers and 4.4.5.2.3.4 c)
  and 4.4.5.2.4.9 of `CommandContainer` inheritance, read as
  `--resolve-open inherited-size` says: refused by default, where 0.8.1
  gave it no size. `whole-packet`, which the `tcsxtce-0` pin takes,
  gives it none, a command's own container and one a command includes
  alike, as 0.8.1 did: the pin reproduces 0.8.1 exactly.
- A `ParameterToSet` at `complete`, given or by default, on a
  meta-command with verifiers but no `CompleteVerifier` is no longer
  refused under `--resolve-open stage-without-verifier:reject`: the
  schema sets it once all the command's verifications have passed
  (incomplete 12, in [the issues document][issues]; the user's decision,
  2026-12-31). The point still covers a parameter to set at an earlier
  stage, an `Interlock` and an alarm suspension.
- tcsxtce-parse's `model::Term` has a new variant, `NoneOf`, which holds
  where none of the terms of its `AnyOf` does: the compiler makes it for
  an included abstract container's padding where none of the containers
  derived from it is taken. A program that matches on `Term` needs an
  arm for it.

### Added

- `--match-implementation calibrator-this:yamcs` reads a
  `ThisParameterOperand` in a `MathOperationCalibrator` as the raw value
  being calibrated, as Yamcs 5.14.2 does (its
  `MathOperationCalibratorFactory` pushes the calibrator's input for the
  operand), in every calibrator: default and context calibrators of
  parameter and argument types, whether used by a parameter, an
  aggregate's member or an array's element, in the run-time codec and
  the generated Rust, C and Python. It departs from the schema, which
  makes the operand a calibrated value (ambiguous 5, in [the issues
  document][issues]), and is never a default. `tests/samples_check.py`
  uses it.
- `--match-implementation negative-size:yamcs` now reads binary data of
  a negative size as an array's element, an aggregate's member and in a
  repeated telemetry container, each element, member and copy as Yamcs
  5.14.2 reads a lone value. A string of a negative size, a container a
  command repeats and `Yamcs:EmbeddedTc` are still refused (undefined
  52, in [the issues document][issues]).
- `--resolve-open multi-range-outside:normal` (undefined 43) reads a value
  that no range of an `AlarmMultiRanges` covers as normal, as the
  schema's picture of the inside form draws it (XTCE 1.3 schema, line
  6162, "+normal").
- `--resolve-open crc-direction:reflect-both` (undefined 51) reads a
  CRC's `direction="leastSignificantBitFirst"` as the usual reflected
  CRC, reflecting both the data and the remainder. `crc-direction:reject`,
  the default, now also refuses `leastSignificantBitFirst` alone on a
  CRC of 2 bits or more, where `reflect-both` differs from the other
  readings; give `crc-direction:cancel`, its `tcsxtce-0` reading, to
  read it as before.
- `--resolve-open time-zone:epoch-scale` (undefined 17) reads a date and
  time without a zone, for a time counted from the TAI, GPS or J2000
  epoch, as a time of the epoch's own scale, with no leap seconds.
- `--resolve-open compare-kinds:numeric` (undefined 79) compares an
  integer with a float exactly, in the run-time codec and generated
  Rust and C (Python compares so already), and two integers of
  different types as their values. `compare-kinds:reject`, the default,
  now also refuses two integers of different types, which tcs-xtce
  compared with no option.
- `--resolve-open compare-kinds:same-kind` (undefined 79) compares two
  integers of different types as their values, as `numeric` does, and
  refuses an integer with a float, as `reject` does: what tcs-xtce did
  before 1.0. `compare-kinds:tcsxtce-0` and `all:tcsxtce-0` give it.
- `--resolve-open sync-check:within-frames` (ambiguous 10): Check goes
  back to Lock at one good marker within `checkToLockGoodFrames` frames,
  as the schema's annotation words it, in the run-time codec and
  generated Rust, C and Python. The runtimes' stream specs, `FrameSpec`
  in Rust, `xtce_pk_frame_spec` in C and `FrameSync` in Python, gain
  `check_within` for the reading; in C it follows `check_relock`, so a
  spec written with positional initializers needs it. The synchronizer's
  state, `FrameState` in Rust and `xtce_pk_frame_sync` in C, gains
  `missed`, after `fails`.
- Readings offered but not built yet, each refused as not implemented
  yet when given: `v12-variable-string:fills-size` (undefined 166),
  `size-absent:last-value` (undefined 72), `raw-text:text` (undefined
  19) and `hook-input-order:previous-value` (undefined 85).
- `--resolve-open modulo-sign:euclidean` (contradictory 30) reads `%` as
  the Euclidean remainder, never below zero, the pair of the schema's
  `div` ("Euclidean division quotient"): `-7 % -3` is 2. It runs in the
  run-time codec and generated Rust, C and Python through a new runtime
  operator, `EuclidMod` (`XTCE_PK_OP_EUCLID_MOD` in C, `"emod"` in
  Python). `modulo-sign:reject`, the default, now also refuses a `%`
  whose operands may both be below zero, where floored and truncated
  agree but Euclidean doesn't.
- `--resolve-open integer-prefix-12` reads an XTCE 1.2 comparison's
  `value` written with a `0x`, `0o` or `0b` prefix and compared with an
  integer or a float, which XTCE 1.2's `ComparisonType` allows while its
  value is an `xs:integer`, which has none (contradictory 46, in [the
  issues document][issues]): `reject`, the default, refuses it as the
  document is converted to XTCE 1.3, and `prefixed`, tcs-xtce 0's
  reading, which `integer-prefix-12:tcsxtce-0` and `all:tcsxtce-0` give
  too, writes it in base 10.
- A test that every pattern of the XTCE 1.3 and 1.2 schemas is enforced
  by libxml2's schema check as XML Schema defines it, measured on strings
  made from each pattern against a strict translation into the `regex`
  crate. libxml2 2.15.2 mis-enforces only
  `ExpandedNameReferenceWithPathType`'s pattern, and the test checks that
  tcs-xtce's reader refuses what libxml2 wrongly lets through, except a
  one-character name before an index or a member, which it takes as
  valid; it fails on any new disagreement.
- `--resolve-open stage-without-verifier:failed-windows-close` reads a
  `ParameterToSet`, an `Interlock` or an alarm suspension waiting for
  `complete` on a meta-command whose only verifiers are
  `FailedVerifier` elements: `complete` is reached once every
  `FailedVerifier`'s check window has closed without its condition
  holding; if one holds, the command failed, the parameter isn't set,
  the `Interlock` is never released and the suspension ends
  (incomplete 12, in [the issues document][issues]; the user's
  decisions, 2027-01-01). Everything else the point covers it refuses
  as `reject` does.
- `make refresh` brings everything generated up to date after merging
  main or switching branches: the bindings and the test missions' code,
  the Python extension modules, `libtcsxtce` and the HTML pages, which a
  test run on its own (`cargo test`) doesn't make first. The link target
  of each XTCE issue is now made from `docs/issues/` with the rest of the
  issue lists, and the demo mission's `--resolve-open` readings are one
  file per issue in `tests/mission/demo-resolve-open/`, so branches that
  each add an issue or a reading no longer edit the same lines.
  ([#374](https://github.com/vomlehn/tcs-xtce/pull/374))

- The current value table (CVT) of the run-time codec, the first part
  of `docs/cvt-design.rst`: `Mission::cvt` makes a `Cvt`, an entry for
  every slot holding its value, raw value, state (`Unset`, `Initial`,
  `Recorded`), origin, the `Time` the program gave, validity and a
  sequence count, sized when it is made so that nothing after allocates.
  It holds a `std::sync::RwLock` of its own: `Cvt::read` gives a
  `CvtRead` guard, through which `CvtLook::entry` reads entries, and
  `Cvt::commit` and `Cvt::set` take the write lock for the write only; a
  poisoned lock is `CvtError::Poisoned`, never a panic. `Mission::judge`
  records each field's ValidityCondition in the scratch for the commit,
  and `Mission::describe_cvt_into` writes an error's message into the
  caller's buffer. Only the program's own origins, `Origin::DataSource`
  and `Origin::Operator`, may set a value, and of a `readOnly` parameter
  only the first. The C, C++ and Python bridges come later.
  ([#332](https://github.com/vomlehn/tcs-xtce/pull/332))
- The run-time codec reads a condition's parameter that the packet
  doesn't carry from the current value table, the parameter's last
  recorded value, as the Green Book reads it (undefined 168): a telemetry
  or command entry's `IncludeCondition`, a `RestrictionCriteria`, a
  context calibrator's `ContextMatch`, a `DiscreteLookup`'s criteria, an
  alarm's `AlarmConditions` and `ContextMatch`, and a
  `ValidityCondition`. `Mission::unpack_with`, `classify_with`,
  `measure_with` and `pack_with` take a `CvtLook`, such as a `CvtRead`
  guard; `unpack`, `classify`, `measure` and `pack` refuse such a packet
  with `RunError::Unsupported`, naming them. What the table can't give
  yet is still refused when the mission is read: a parameter with no
  `initialValue`, an earlier instance, a raw value, an algorithm's
  output, and a value `--resolve-open validity-effect:withhold` or
  `withhold-calibration` may withhold. `Cvt::commit` refuses, with
  `CvtError::HeldTwice`, a packet that holds such a parameter more than
  once. The generated codecs keep refusing these conditions.
  ([#332](https://github.com/vomlehn/tcs-xtce/pull/332))
- `--resolve-open no-value-yet-decode`, `no-value-yet-context` and
  `no-value-yet-validity` (undefined 129): what a condition gives that
  reads from the current value table a parameter with no `initialValue`
  that has no value yet, in a condition read as a packet is decoded or
  encoded (`false`, `true`, or `packet-error`, failing with the new
  `PacketError::NoValueYet`, `XTCE_PK_NO_VALUE_YET` in C), an alarm's
  `ContextMatch`, or a `ValidityCondition` (`not-evaluated`, `false`,
  `true`). `reject`, the default, refuses such a condition as before.
  `--resolve-open instance-zero` now also decides which copy the table
  records of such a parameter that a packet holds more than once:
  `reject` refuses the commit (`CvtError::HeldTwice`), `first-in-packet`
  records the first, `last` each in order.
  ([#340](https://github.com/vomlehn/tcs-xtce/pull/340))
- `--resolve-open alarm-reevaluation` (incomplete 17) now takes in a
  `ValidityCondition` as it takes in an alarm: `reject`, the default,
  refuses one that reads a parameter coming in a packet without the
  value it judges. Under `same-packet`, an alarm or `ValidityCondition`
  that reads such a parameter is judged with its own packet's values
  alone, never the current value table's: the parameter has no value
  there, and `no-value-yet-context` or `no-value-yet-validity` says what
  the comparison gives, an `AlarmConditions` reading one being refused
  as `no-value-yet-alarm` refuses it. `no-value-yet-validity:reject`
  also refuses the `ValidityCondition` of a parameter no container
  holds, whose value is one set or its `initialValue`, where it reads a
  parameter with no `initialValue` or an earlier value of one
  (undefined 129).
- Earlier values in the current value table: a condition that reads a
  negative `instance` of a parameter from the table reads the value
  recorded that many values before the latest, from a ring the table
  makes for each such parameter, as deep as the furthest reference
  reaches; `CvtLook::earlier` gives one to the program, and
  `CvtError::NotKept` refuses more than the table keeps. Every value
  recorded counts, a packet's or a setter's. Whether a parameter's
  initialValue is one of them is the new `--resolve-open
  initial-in-history` (undefined 37), refused by default, with readings
  `counts` and `not-counted`.
  ([#342](https://github.com/vomlehn/tcs-xtce/pull/342))
- Saving and restoring the current value table, for parameters whose
  `persistence` is true: `Cvt::save_into` writes the recorded values
  with their records into a buffer the caller gives, of at most
  `Cvt::save_size` bytes, allocating nothing; `Mission::cvt_restored`
  makes a table from a save, the values' origin `Origin::Restore`.
  A save is bound to the mission's digest; another mission's, another
  version's or malformed bytes are refused (`CvtError::Digest`,
  `Version`, `Format` with `SaveFormatError`), and so is a buffer too
  small (`CvtError::TooSmall`).
  ([#343](https://github.com/vomlehn/tcs-xtce/pull/343))
- The current value table from C, C++ and Python. C: `xtce_dyn_cvt_new`,
  `xtce_dyn_cvt_entry` and `xtce_dyn_cvt_earlier`, which copy an entry
  into an `xtce_dyn_table_entry` and its bytes into the caller's
  buffer, `xtce_dyn_cvt_commit`, `xtce_dyn_cvt_set`,
  `xtce_dyn_cvt_save_size`, `xtce_dyn_cvt_save`,
  `xtce_dyn_cvt_restored`, and `xtce_dyn_unpack_with`,
  `classify_with`, `measure_with` and `pack_with`, with the status
  `XTCE_DYN_STATUS_TABLE` and the errors `XTCE_DYN_ERROR_CVT_`; C++:
  `tcsxtce::Cvt` and `tcsxtce::unpack_with` and the rest, each giving
  `std::expected`; Python: `Mission.cvt`, `Mission.cvt_restored`, the
  `_with` methods, and the classes `Cvt` and `Entry`.
  `Mission::write_cvt_error_as` words a table's error in a front end's
  terms.
  ([#344](https://github.com/vomlehn/tcs-xtce/pull/344))
- The current value table's open points as `--resolve-open` options,
  each refusing by default: `withheld-across-packets` (undefined 119),
  what a condition reads from the table where `validity-effect:withhold`
  or `withhold-calibration` may have withheld the value, `no-value` read
  as no value yet; `raw-of-unencoded` (the new incomplete 35), the raw
  value of a value no packet gave, `no-value` likewise, and raw values
  that are the value itself, as an uncalibrated integer's, read from the
  table under every reading; and `derivation-order` (the new undefined
  185), whether a packet's alarms and `ValidityCondition` read an
  algorithm's output from that packet or the one before, whose readings
  other than `reject` wait for a processor that runs algorithms.
  `withheld-across-packets:last-valid` and `raw-of-unencoded:encode`
  are not implemented yet.
  ([#350](https://github.com/vomlehn/tcs-xtce/pull/350))
- The room of a session variable's string or binary value that its type
  doesn't bound is stated when the mission is read, in bytes by the
  parameter's path: `Options::session_room` in Rust,
  `xtce_dyn_mission_read_table`'s array of `xtce_dyn_session_room` in C,
  the `rooms` argument of C++'s `Mission::make`, and `Mission`'s
  `session_room` in Python. A mission with such a value and no room for
  it from its type's `SizeRangeInCharacters` (under `--resolve-open
  size-range:characters`), the option or dynamic allocations is refused,
  naming every such parameter; a room for a path that names no
  parameter, or for one that takes no room, is refused too. Such a
  parameter now has an entry in the current value table. `CvtLimits` is
  gone: `Mission::cvt` and `Mission::cvt_restored` take no limits, nor
  do `xtce_dyn_cvt_new` and `xtce_dyn_cvt_restored`
  (`xtce_dyn_cvt_limits` is gone too). A session variable's string with
  no size of its own could hold no character; it now holds its room.
  ([#350](https://github.com/vomlehn/tcs-xtce/pull/350))
- How many values before the latest a condition may read from the
  current value table is bounded when the mission is read:
  `Options::history_depth`, 1024 by default (`HISTORY_DEPTH`,
  `XTCE_DYN_HISTORY_DEPTH`), `history_depth` in C, C++ and Python; a
  document that reaches further is refused, naming it.
  ([#350](https://github.com/vomlehn/tcs-xtce/pull/350))
- A save of the current value table is bound to the `--resolve-open`
  readings the mission was read with as well as to its digest: version
  2 of the format names them, and a restore under other readings is
  refused with `CvtError::Readings`, naming the first point that differs
  and both readings (`XTCE_DYN_ERROR_CVT_READINGS` in C, `ValueError` in
  Python); a save naming a point or reading this tcs-xtce doesn't have
  is `SaveFormatError::Point` (`XTCE_DYN_SAVE_POINT`). A save of version
  1 is refused as of another version.
  ([#350](https://github.com/vomlehn/tcs-xtce/pull/350))

- About 250 new `--resolve-open` issues, where 0.8.1 had 19, each with
  its readings and a refusal by default, covering, by area:
  - bit and byte order: `bit-order-scope`, `string-bit-order`,
    `binary-partial`, `mixed-bit-order`, and
    `partial-byte-order:lsb-first-fill`, the layout of C bit fields;
    ([#146](https://github.com/vomlehn/tcs-xtce/pull/146),
    [#167](https://github.com/vomlehn/tcs-xtce/pull/167))
  - strings: `size-range`, `size-tag-unit`, `string-size-includes`,
    `nul-width`, `missing-terminator` and `unused-bits` for space left
    after a string;
    ([#114](https://github.com/vomlehn/tcs-xtce/pull/114),
    [#152](https://github.com/vomlehn/tcs-xtce/pull/152),
    [#185](https://github.com/vomlehn/tcs-xtce/pull/185),
    [#214](https://github.com/vomlehn/tcs-xtce/pull/214),
    [#223](https://github.com/vomlehn/tcs-xtce/pull/223),
    [#230](https://github.com/vomlehn/tcs-xtce/pull/230))
  - error checks and CRCs: `check-span`, `check-order`, `crc-init`,
    `remainder-reflect`, `data-reflect`, the named checksums and CRC
    parameters, and `derived-check-span` and `derived-transform-span`;
    ([#147](https://github.com/vomlehn/tcs-xtce/pull/147),
    [#173](https://github.com/vomlehn/tcs-xtce/pull/173),
    [#224](https://github.com/vomlehn/tcs-xtce/pull/224),
    [#260](https://github.com/vomlehn/tcs-xtce/pull/260),
    [#264](https://github.com/vomlehn/tcs-xtce/pull/264),
    [#266](https://github.com/vomlehn/tcs-xtce/pull/266),
    [#271](https://github.com/vomlehn/tcs-xtce/pull/271),
    [#306](https://github.com/vomlehn/tcs-xtce/pull/306))
  - matching packets to containers: `dynamic-match` (`first`,
    `overlay`), `derived-match` (`first`, `most-derived`),
    `forward-condition` (`decode-then-test`, `given-value`),
    `abstract-packet`, `repeat-encode`, `trailing-data` and
    `container-segment-bits`;
    ([#155](https://github.com/vomlehn/tcs-xtce/pull/155),
    [#157](https://github.com/vomlehn/tcs-xtce/pull/157),
    [#161](https://github.com/vomlehn/tcs-xtce/pull/161),
    [#187](https://github.com/vomlehn/tcs-xtce/pull/187),
    [#212](https://github.com/vomlehn/tcs-xtce/pull/212),
    [#213](https://github.com/vomlehn/tcs-xtce/pull/213),
    [#234](https://github.com/vomlehn/tcs-xtce/pull/234),
    [#266](https://github.com/vomlehn/tcs-xtce/pull/266))
  - calibrators and arithmetic: `calibrated-rounding` (`half-even`,
    `toward-zero`), `calibrator-inverse`, `spline-point-order`,
    `polynomial-terms`, `modulo-sign`, `bitwise-signed`,
    `undefined-arithmetic`, `float-overflow` and `double-overflow`;
    ([#148](https://github.com/vomlehn/tcs-xtce/pull/148),
    [#153](https://github.com/vomlehn/tcs-xtce/pull/153),
    [#171](https://github.com/vomlehn/tcs-xtce/pull/171),
    [#187](https://github.com/vomlehn/tcs-xtce/pull/187),
    [#193](https://github.com/vomlehn/tcs-xtce/pull/193),
    [#229](https://github.com/vomlehn/tcs-xtce/pull/229),
    [#245](https://github.com/vomlehn/tcs-xtce/pull/245),
    [#252](https://github.com/vomlehn/tcs-xtce/pull/252),
    [#303](https://github.com/vomlehn/tcs-xtce/pull/303))
  - alarms: `alarm-kinds`, `alarm-context-count`,
    `change-rate-span`, `change-too-few`, `change-unjudged`,
    `change-sample-span`, `unlisted-enum-alarm`, `multi-range-inside`
    and `custom-alarm-level`;
    ([#148](https://github.com/vomlehn/tcs-xtce/pull/148),
    [#153](https://github.com/vomlehn/tcs-xtce/pull/153),
    [#162](https://github.com/vomlehn/tcs-xtce/pull/162),
    [#210](https://github.com/vomlehn/tcs-xtce/pull/210),
    [#226](https://github.com/vomlehn/tcs-xtce/pull/226),
    [#233](https://github.com/vomlehn/tcs-xtce/pull/233),
    [#261](https://github.com/vomlehn/tcs-xtce/pull/261),
    [#264](https://github.com/vomlehn/tcs-xtce/pull/264))
  - algorithms: `algorithm-names`, `algorithm-output`,
    `algorithm-output-value`, `validity-effect` and `withheld-input`;
    ([#111](https://github.com/vomlehn/tcs-xtce/pull/111),
    [#158](https://github.com/vomlehn/tcs-xtce/pull/158),
    [#199](https://github.com/vomlehn/tcs-xtce/pull/199),
    [#254](https://github.com/vomlehn/tcs-xtce/pull/254))
  - commands: `argument-no-value`, `command-criteria`,
    `sending-inheritance`, the block step issues, `stage-without-verifier`
    and `command-alarm-check`;
    ([#149](https://github.com/vomlehn/tcs-xtce/pull/149),
    [#150](https://github.com/vomlehn/tcs-xtce/pull/150),
    [#294](https://github.com/vomlehn/tcs-xtce/pull/294),
    [#295](https://github.com/vomlehn/tcs-xtce/pull/295))
  - initial values: `initial-binary-size`, `initial-array-count`,
    `initial-binary-short`, `repeat-initial`, `subset-initial`,
    `absent-initial` and `json-initial`;
    ([#127](https://github.com/vomlehn/tcs-xtce/pull/127),
    [#128](https://github.com/vomlehn/tcs-xtce/pull/128),
    [#155](https://github.com/vomlehn/tcs-xtce/pull/155),
    [#220](https://github.com/vomlehn/tcs-xtce/pull/220),
    [#240](https://github.com/vomlehn/tcs-xtce/pull/240))
  - names and paths: `path-scope`, `name-scope` for aliases and run-time
    lookups, `parameter-set-ref`, `absolute-path` and
    `path-short-name`;
    ([#129](https://github.com/vomlehn/tcs-xtce/pull/129),
    [#154](https://github.com/vomlehn/tcs-xtce/pull/154),
    [#169](https://github.com/vomlehn/tcs-xtce/pull/169),
    [#208](https://github.com/vomlehn/tcs-xtce/pull/208),
    [#275](https://github.com/vomlehn/tcs-xtce/pull/275))
  - other types and encodings: `float-type-size`, `binary-span`,
    `instance-past`, `negative-size`, `time-operand`, `string-escapes`,
    the `NumberFormat` settings and the batches of the
    XTCE review.
    ([#100](https://github.com/vomlehn/tcs-xtce/pull/100),
    [#101](https://github.com/vomlehn/tcs-xtce/pull/101),
    [#104](https://github.com/vomlehn/tcs-xtce/pull/104),
    [#121](https://github.com/vomlehn/tcs-xtce/pull/121),
    [#130](https://github.com/vomlehn/tcs-xtce/pull/130),
    [#131](https://github.com/vomlehn/tcs-xtce/pull/131),
    [#132](https://github.com/vomlehn/tcs-xtce/pull/132),
    [#133](https://github.com/vomlehn/tcs-xtce/pull/133),
    [#168](https://github.com/vomlehn/tcs-xtce/pull/168),
    [#184](https://github.com/vomlehn/tcs-xtce/pull/184),
    [#205](https://github.com/vomlehn/tcs-xtce/pull/205),
    [#218](https://github.com/vomlehn/tcs-xtce/pull/218),
    [#251](https://github.com/vomlehn/tcs-xtce/pull/251))

  The manual's `--resolve-open` table lists every issue and reading, and
  [Issues in the XTCE specifications][issues] gives the issue each
  reads.
- `--resolve-open ISSUE:tcsxtce-<major>` and `all:tcsxtce-<major>`, which
  take the readings a major version took by default, and are recorded in
  the generated header.
  ([#103](https://github.com/vomlehn/tcs-xtce/pull/103))
- `--match-implementation DEPARTURE:IMPLEMENTATION`, which copies another
  implementation's departure from XTCE, such as Yamcs's verifier
  inheritance or its JSON initial values. It is never a default.
  ([#105](https://github.com/vomlehn/tcs-xtce/pull/105),
  [#145](https://github.com/vomlehn/tcs-xtce/pull/145),
  [#155](https://github.com/vomlehn/tcs-xtce/pull/155))
- `--match-implementation polynomial-terms:yamcs`, which reads two terms
  of one exponent in a polynomial calibrator as Yamcs does, the later
  replacing the earlier; it agrees with `--resolve-open
  polynomial-terms:override`.
  ([#313](https://github.com/vomlehn/tcs-xtce/pull/313))
- The `behaviour` Cargo feature, on by default, and `--allow-behaviour`:
  a build without the feature refuses calibrators, alarms, verifiers and
  algorithms unless their kinds are allowed. The C and Python bridges
  take it too.
  ([#179](https://github.com/vomlehn/tcs-xtce/pull/179),
  [#274](https://github.com/vomlehn/tcs-xtce/pull/274))
- XInclude 1.0, with `parse="xml"`, of local files, under `--resolve-open
  xinclude:xml`; a loop of includes is refused, naming each link.
  ([#156](https://github.com/vomlehn/tcs-xtce/pull/156))
- UTF-16 XTCE documents are read, and have the digest of their UTF-8
  copy; columns in messages count characters.
  ([#144](https://github.com/vomlehn/tcs-xtce/pull/144))
- An array's or an aggregate's `initialValue` in XTCE 1.3's JSON is read.
  ([#116](https://github.com/vomlehn/tcs-xtce/pull/116))
- The run-time codec reports, as data it does not act on, a
  meta-command's verifiers and significance; its transmission
  constraints, interlock, parameters to set and alarm suspensions; block
  commands and their steps; verifier windows and time-outs as durations;
  a container's checks and included assignments; each slot's units; and
  resolved metadata. Each has calls in Rust, C, C++ and Python.
  ([#120](https://github.com/vomlehn/tcs-xtce/pull/120),
  [#122](https://github.com/vomlehn/tcs-xtce/pull/122),
  [#123](https://github.com/vomlehn/tcs-xtce/pull/123),
  [#249](https://github.com/vomlehn/tcs-xtce/pull/249),
  [#285](https://github.com/vomlehn/tcs-xtce/pull/285),
  [#288](https://github.com/vomlehn/tcs-xtce/pull/288),
  [#292](https://github.com/vomlehn/tcs-xtce/pull/292))
- A fixed frame stream's sync state and its transitions can be read
  between pushes.
  ([#247](https://github.com/vomlehn/tcs-xtce/pull/247))
- Values as text: `Mission::read_text` and `value_text` read and write a
  value in the form an `initialValue` holds, and a value can be shown by
  its type's `NumberFormat`. Fields can be got by name, and packets read
  from strict hexadecimal.
  ([#180](https://github.com/vomlehn/tcs-xtce/pull/180),
  [#246](https://github.com/vomlehn/tcs-xtce/pull/246),
  [#248](https://github.com/vomlehn/tcs-xtce/pull/248))
- A container split into `ContainerSegmentRefEntry` segments that add up
  to it is put back together, and its parameters become fields.
  ([#206](https://github.com/vomlehn/tcs-xtce/pull/206))
- A `CommandContainerSet`'s containers can be decoded as packets of
  their own.
  ([#194](https://github.com/vomlehn/tcs-xtce/pull/194))
- The tcs-xtce package installs a check of its programs,
  `/opt/tcs/libexec/check/tcs-xtce`, and `tcs-xtcee --check FILE`
  checks a file without opening a window.
  ([#106](https://github.com/vomlehn/tcs-xtce/pull/106))
- tcs-xtcee takes readings, from its settings file, a Tools > Readings
  dialog or its command line, and its references follow `name-scope` and
  `path-scope`.
  ([#172](https://github.com/vomlehn/tcs-xtce/pull/172))
- Two examples in every language, echo-callbacks and echo-tree, read an
  XTCE document by callbacks and as a tree and write it back.
  ([#89](https://github.com/vomlehn/tcs-xtce/pull/89))
- Documents: the differences between XTCE 1.1, 1.2 and 1.3; what
  tcs-xtce does with every element and attribute of the three schemas;
  why a settled reading has no option; and the Not implemented list,
  ranked by priority.
  ([#80](https://github.com/vomlehn/tcs-xtce/pull/80),
  [#129](https://github.com/vomlehn/tcs-xtce/pull/129),
  [#201](https://github.com/vomlehn/tcs-xtce/pull/201),
  [#219](https://github.com/vomlehn/tcs-xtce/pull/219))
- A condition that reads a parameter its packet doesn't carry before the
  condition (a parameter of another packet, say) is valid, as the Green
  Book reads the parameter's last recorded value (undefined 168, in
  [the issues document][issues]); tcs-xtce keeps no values across
  packets yet, so it refuses such a condition as "not yet supported",
  and the message says so. `--match-implementation
  include-condition-outside-packet:yamcs` takes the comparison in a
  telemetry entry's `IncludeCondition` as false, as Yamcs does, so that
  an entry whose condition is then false is skipped, with a warning
  naming it when the document is read.
  ([#310](https://github.com/vomlehn/tcs-xtce/pull/310))
- `--resolve-open condition-unplaced-argument:argument-value`: a command
  entry's `IncludeCondition` that compares an argument no entry places
  tests the value the program gives it, and decoding such a command fails
  with `Undecodable` (undefined 171, in [the issues document][issues]).
  By default such a condition is refused, as before, now naming the
  point; `--match-implementation condition-unplaced-argument:yamcs`
  leaves the condition of an `ArgumentRefEntry` or a `FixedValueEntry`
  out, as Yamcs does, with a warning. ([#321](https://github.com/vomlehn/tcs-xtce/pull/321))
- `--resolve-open assignment-whole-and-part` (undefined 173): an
  `ArgumentAssignmentList` that assigns an argument whole and a part of
  it too is refused, naming the point; its `part-overrides` reading lays
  each part over the whole value, and `--match-implementation
  assignment-whole-and-part:yamcs` takes the whole value alone, as Yamcs
  does, each reading the whole value under `--resolve-open
  assignment-whole-value:json`.
  ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))
- `--resolve-open assignment-whole-value` (undefined 179): an
  `ArgumentAssignment` whose `argumentValue` gives the whole value of an
  array or an aggregate argument, which 0.8.1 refused as invalid, is
  refused by default, naming the point, as XTCE gives that form only for
  an `initialValue`; `json` reads it as JSON, as an `initialValue` is,
  with every element and member given, in the run-time codec and the
  generated Rust, C and Python alike. With it, `merge-parts` lays a
  derived meta-command's parts over a base's whole value.
  ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))
- `--resolve-open assignment-parts-inherited` (undefined 174):
  assignments to parts of one argument in more than one meta-command of
  an inheritance chain are refused by default; `merge-parts` takes each
  part from the nearest meta-command that assigns it, and
  `derived-replaces-argument` the derived meta-command's assignments to
  the argument alone. An abstract meta-command may now assign some parts
  of an argument and leave the rest to those derived from it.
  ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))
- `--resolve-open assignment-variable-element` (undefined 175): an
  assignment to an element of an array argument whose size is known only
  when the command is sent is refused by default; under
  `refuse-if-short` it is taken, and building a command whose array has
  no element there fails with the new run-time error `ShortArray`
  (`XTCE_PK_SHORT_ARRAY` in C), naming the argument, the place and the
  array's size, in the run-time codec and the generated Rust, C and
  Python alike.
  ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))
- A `BlockMetaCommand` step may give a value to an element or member of
  an argument; the parts it leaves follow `--resolve-open
  block-step-values` part by part, and a part an assignment fixes
  follows `block-step-override`.
  ([#324](https://github.com/vomlehn/tcs-xtce/pull/324))

- `--resolve-open repeat-back-location:first-copy` reads a location from
  the container's end or the next entry of an entry with a `RepeatEntry`
  as the end of its first copy, the others following it (undefined 177).
  ([#327](https://github.com/vomlehn/tcs-xtce/pull/327))
- `--resolve-open abstract-packet-check` (undefined 178): under
  `abstract-packet:pack`, an abstract container with a check whose field
  only the containers derived from it hold is refused by default as
  unsupported, where it was refused as invalid before; `runtime-error`
  makes decoding or encoding a packet of that container alone fail with
  `Mismatch`, naming the check and its field; `ignore` reads and writes
  such a packet without the check, with a warning. Each holds in the
  generated Rust, C and Python and in the run-time codec.
  ([#327](https://github.com/vomlehn/tcs-xtce/pull/327))
- The segments of a container that make up all of it and share one
  `IncludeCondition`, a single segment of the whole container among
  them, put the container back together under that condition; 0.8.1
  refused them. Segments whose conditions differ are still refused.
  ([#328](https://github.com/vomlehn/tcs-xtce/pull/328))
- An `IndirectParameterRefEntry` located from the next entry goes back
  from it when every parameter it can name has the same fixed size;
  0.8.1 refused it, calling it an included container or segment. One
  whose parameters differ in size is refused with a message that names
  the indirect entry and the parameters' sizes.
  ([#328](https://github.com/vomlehn/tcs-xtce/pull/328))
- Under `--resolve-open condition-unplaced-argument:argument-value`
  (undefined 171), an `ArgumentAssignment` in a derived meta-command to
  an argument that no entry places and a base's `IncludeCondition`
  compares fixes it, the condition comparing the value assigned; it was
  refused as not yet supported. A derived meta-command that places such
  an argument in an entry of its own is judged by its own packet, where
  the argument comes after the condition (contradictory 79):
  `forward-condition:reject` refuses it, offering `given-value`, which
  tests the value the program gives the argument, where the entry holds
  it whole and once. ([#330](https://github.com/vomlehn/tcs-xtce/pull/330))
- A comparison on a parameter that a `RepeatEntry` lays out several
  times reads one copy, as `--resolve-open instance-zero` places
  instance 0 (contradictory 28, in [the issues document][issues]):
  `last` reads the last copy, `first-in-packet` the first, and `reject`,
  the default, refuses it where the packet holds the parameter more than
  once before the comparison. It was refused before, as a comparison
  between a whole array and a value (undefined 77), or as a choice
  between values of different shapes where an
  `IndirectParameterRefEntry` repeated it.
  ([#336](https://github.com/vomlehn/tcs-xtce/pull/336))
- For contributors: git merges CHANGELOG.md with its union driver
  (`.gitattributes`), so branches that each add a line here merge with no
  conflict, and `make changelog-check` refuses a section heading twice in
  one release or an entry twice, which such a merge can leave. The HTML
  pages are marked `linguist-generated` there too, so tcs-helpers' merge
  queue builds them again after a merge rather than stopping on their
  conflicts. ([#334](https://github.com/vomlehn/tcs-xtce/pull/334))
- `--resolve-open constant-no-initial:unchecked`, which
  `constant-no-initial:tcsxtce-0` gives, delivers a constant parameter
  with no `initialValue` unchecked, where `constant-no-initial:reject`,
  the default, refuses it (undefined 176). An aggregate `initialValue`
  that gives only some members has each member it gives checked, and a
  float `initialValue` is compared as its encoding holds it: rounded to
  an IEEE 754 or MIL-STD-1750A encoding's precision, or to an integer
  as an `IntegerDataEncoding` rounds it, and refused where the encoding
  can't hold it. A packet whose locations may leave a gap among more
  than 4096 ways of including its conditional entries is refused with a
  message that says so.
  ([#331](https://github.com/vomlehn/tcs-xtce/pull/331))
- Four `--resolve-open` issues of reading an XTCE 1.2 document, each
  refusing by default what XTCE 1.2 leaves open (undefined 180 to 183):
  `repeat-offset-12` (`contiguous`), a `RepeatEntry` with no `Offset`;
  `member-initial-argument-12` (`applied`), an `initialValue` on a member
  of an argument's aggregate type; `set-derivation-12`
  (`ignore-trigger`), a `ParameterToSet`'s `Derivation`, which XTCE 1.2
  gives only as a `TriggeredMathOperationType`; and `character-width-12`
  (`hint`; `limit` is not built yet), a string type's `characterWidth`
  where its encoding can code a wider character. tcs-xtce and
  tcs-xtcee's conversion read the first, second and fourth as
  `contiguous`, `applied` and `hint` do, and refused the third; tcs-xtce
  now refuses each by default, and tcs-xtcee asks for the reading. tcs-xtce now checks an
  XTCE 1.2 document against its schema with libxml2, which reads the
  `xsi:type` such a `Derivation` needs, where the check it used before
  refused it. `tcs_xtce_schema::convert::convert_checked` converts a
  document its caller has already checked.
  ([#346](https://github.com/vomlehn/tcs-xtce/pull/346))
- `--resolve-open calibrator-inverse:invert` compares a constant's float
  or integer `initialValue` of a calibrated type, in a float encoding of any format,
  MIL-STD-1750A among them, or an integer encoding, as the value a packet
  holds for it (undefined 176); a calibrator tcs-xtce can't take back, a
  `ContextCalibratorList`, a value outside a spline's calibrated values
  a raw value the encoding can't hold and an integer the type can't hold
  once calibrated again are refused, saying so.
  ([#348](https://github.com/vomlehn/tcs-xtce/pull/348))
- `--resolve-open size-overrun:entries-win` (incomplete 36, in
  [the issues document][issues]) makes a container's `SizeInBits` the
  least it takes: one whose entries take more ends where they do, in
  decoding and encoding alike, in the generated Rust, C and Python and
  the run-time codec. A container with an entry located from its end
  (`referenceLocation="containerEnd"`) whose entries may take more than
  its size is refused under it.
- `--resolve-open union-size` (incomplete 41, in
  [the issues document][issues]): under
  `dynamic-match:overlay`, a matched derived container that gives its own
  `BinaryEncoding`/`SizeInBits`, which tcs-xtce refused as unsupported,
  is refused by default, `reject`, the message naming the other reading.
  Under `union-size:declared-size` each match's extent is its own size,
  fixed or from a value, from the included container's start, and the
  containers laid over one another end at the furthest; a match's
  padding lies only past every match's entries, so encoding doesn't
  refuse it with `BadOverlay` where another's fields are. In the run-time
  codec and in generated Rust, C and Python. Test mission
  `tests/mission/union-size.xtce`.
- `--resolve-open inherited-size:inherit-literally` and `not-inherited`
  now read the `SizeInBits` of an abstract container that a
  `ContainerRefEntry` includes with the containers derived from it
  (ambiguous 9 and contradictory 22, in [the issues document][issues]),
  which both refused as not built: a derived container taken without a
  size of its own has the size, counting its own entries, under
  `inherit-literally`, and none under `not-inherited`; where none of
  them is taken, the abstract container's own entries are padded to it.
  A derived container's own `SizeInBits` beside the abstract
  container's is read too, where it was refused. In the run-time codec
  and in generated Rust, C and Python. Test mission
  `tests/mission/abstract-size.xtce`.


### Removed

- `tcs_xtce::emit::expr::ValueExprs::uncalibrated`, which no generator
  called any longer, and whose Python form called a `pk.uncalibrated`
  the Python runtime never had. Nothing replaces it.

### Fixed

Faults in 0.8.1 or earlier. Faults brought in and fixed on the main
branch since are left out.

- A float parameter or argument type that left `sizeInBits` out was
  read as having no size, so that `--resolve-open float-type-size`
  (ambiguous 25) never applied to it: under `reject`, the default, a
  64-bit encoding passed, and under `type-size` 0.1 wasn't rounded to
  single precision. The size left out is now the schema's default, 32,
  as though written, so such a type is refused by default where the
  readings differ, as one of a written 32 is; give the type a
  `sizeInBits` of 64, or `float-type-size:encoding-size`.
- `--resolve-open change-sign` (contradictory 27) didn't reach a time's
  `ChangePerSecondAlarmRanges`, whose change was compared signed under
  every reading, so that `reject` didn't refuse a range not symmetric
  about zero and `absolute` didn't compare the change's size. It now
  reads them as it reads a `ChangeAlarmRanges`; give
  `change-sign:signed` for the comparison 0.8.1 made.
- Four constructs that XTCE allows and gives no meaning were accepted:
  an `OnPeriodicRateTrigger` whose `fireRateInSeconds` is 0, negative,
  NaN or INF; a container's `DefaultRateInStream` or `RateInStream`
  whose `minimumValue` is above its `maximumValue`; a negative
  `TransmissionConstraint` `timeOut` or `ParameterToSuspendAlarmsOn`
  `suspenseTime`; and an `Interlock`'s `verificationProgressPercentage`
  with `verificationToWaitFor="queued"`. Each is now refused as
  unsupported, naming it, under a new `--resolve-open` issue whose only
  resolution is `reject`, as no reasonable reading exists:
  `periodic-rate-value` (incomplete 38), `rate-bounds-order` (incomplete
  39), `negative-duration` (incomplete 37) and
  `interlock-progress-queued` (contradictory 93). Fix the document, or
  give `--skip-unsupported` to leave out what holds it.

- In the run-time codec, a function supplied with `Mission::set_algorithm`
  (C `xtce_dyn_set_*`, Python `Mission.set_algorithm`) after a packet was
  unpacked into a scratch, or after a store was made, didn't reach that
  scratch's `alarms`, `monitor_alarms`, `validity`, `judge` and `derived`,
  or that store's `set_alarms`, which called the function the scratch or
  store had taken before; they now call the one in force when called.
- An entry located from the next entry (`referenceLocation="nextEntry"`)
  whose next entry has an IncludeCondition was placed, when a packet left
  that entry out, from the place it would have had. It now counts from
  the next entry the packet holds, as the XTCE schema's annotation of
  IncludeCondition says a left-out entry is "as if the entry does not
  exist". The layouts this doesn't yet place are refused as unsupported
  and listed in the manual's Limitations.
- An entry located from the next entry (`referenceLocation="nextEntry"`)
  whose next entry has no fixed address of its own, following on from the
  entries before it with no location or a `previousEntry` one, was placed
  with the distance as the gap between the two. CCSDS 660.1-G-2 5.3.2.2.5
  says a nextEntry location needs a fixed address to count back from, so
  such a document is now refused as an issue in the document: locate the
  next entry from its container's start or end. The test mission
  `tests/mission/repeat-back-location.xtce` loses its `NextGap` packet,
  which relied on the old reading.
- An `IndirectParameterRefEntry` located from the next entry was refused
  when the parameters it can name differ in size, although the value that
  names the parameter is read before it, so that its size is known. Such
  an entry now goes back from the next entry by the size of the parameter
  it names, in the run-time codec and in generated Rust, C and Python, in
  decoding and in encoding. Where that size and the distance would start
  it before the end of the entry before it, decoding and encoding fail
  with `BadPosition`. One that can name a parameter whose size isn't fixed
  is still refused.
- Under `--resolve-open dynamic-match:first`, a container derived from an
  included abstract one was refused when its `BinaryEncoding` gave it a
  `SizeInBits`, although the derived container taken is included as any
  container is, its size its own. It now occupies that size from the
  included container's start, padded after its entries. Under
  `dynamic-match:overlay` such a size is read as `--resolve-open
  union-size` says (see Added). It is still refused beside one of the
  abstract container's, as are a derived container's checks and
  transform algorithms under either reading.
- `--resolve-open overlap:reject`, the default, refused a document with
  an entry located from the next entry whose start a value gives, through
  the distance or the entry's size, for the place of the entry after it,
  which can't lie over it. Undefined 8 doesn't cover such a start: one
  before the end of the entry before it fails with `BadPosition` under
  every reading of `overlap`, and the document is no longer refused for
  it.
- The message of a `BadPosition` error said a field was placed before the
  packet's start, also where it was placed before the end of the fields
  before it, as an entry a location or values put back over them is; it
  now names both.
- In `tcsxtce_parse.dynxtce`, when a custom alarm's Python function raised
  an exception during `Mission.monitor_alarms`, the level 0 stood in for
  its answer for the rest of the call, and the monitor kept every value's
  sample from that call, minViolations and minConformance counts and
  change-range history alike, although the call raised. The monitor is
  now left as it was before the call. Likewise a `Deframer.push` that
  raises, through a Python function's exception or an InvertAlgorithm's
  failure, now leaves the stream and those feeding it as they were before
  the call, rather than where the failure stopped them, so the same bytes
  can be pushed again.
  ([#354](https://github.com/vomlehn/tcs-xtce/pull/354))
- When a Python InvertAlgorithm raised an exception, the stream went on
  for the rest of the push with the bit's complement in its place; the
  exception was raised from `push`, but the synchronizer kept the state
  those stand-in bits left, so later pushes went on from it. A C or Rust
  InvertAlgorithm had no way to report failure, and an answer other than
  0 or 1 was used as given. The stream now stops at the failure, and no
  answer, or one that is neither 0 nor 1, stops it with an error naming
  the stream and the algorithm (see Changed).
  ([#353](https://github.com/vomlehn/tcs-xtce/pull/353))
- A fixed frame stream whose `checkToLockGoodFrames` is 0 locked again
  only on the first good marker after a miss, as though it were 1; it is
  now refused by default, and read as `--resolve-open check-zero` says
  (see Changed).
- A fixed frame stream gave the frame before the one whose sync marker
  took it into Lock, a frame found before the stream locked, as good
  data, and a stream it fed was given that frame too; it now gives the
  frames `--resolve-open frames-given` says, and by default refuses the
  input that would complete a frame found outside Lock (see Changed).
- A variable frame stream dropped a frame longer than the largest
  container it holds, such as two frames a corrupted flag joins, without
  a word; it now cuts such a frame to that container's size and decodes
  its first bits, or refuses it, as the new `--resolve-open
  frame-too-long` says (see Changed).
- Converting an XTCE 1.2 document to 1.3, as tcs-xtcee's conversion and
  tcs-xtce's reading of a 1.2 document do, left an integer `Member`'s
  `initialValue` written with a `0x`, `0o` or `0b` prefix as it was, and
  a time alarm's `StaticAlarmRanges` `timeUnits="picoSeconds"` unrenamed,
  each of which XTCE 1.3 refuses; and converting a 1.3 document to 1.2
  left a `StaticAlarmRanges`' `picoseconds` unrenamed. Converting a 1.3
  `ParameterToSet`'s `Derivation` to 1.2 is still refused, but no longer
  says that no 1.2 document can hold one: XTCE 1.2 allows one as a
  `TriggeredMathOperationType`, whose `TriggerSet` and
  `outputParameterRef` a 1.3 `Derivation` has nothing to give. A refusal
  to read a 1.2 document now ends each reason with a full stop.
  ([#345](https://github.com/vomlehn/tcs-xtce/pull/345))
- A parameter an `IndirectParameterRefEntry` could choose, but whose
  selector named another, was taken as a value of the packet. The
  parameter's own entry lost its value to the choice not taken, or a
  value fixed by a base container's `RestrictionCriteria` was dropped;
  and a comparison after the entry, such as a later `IncludeCondition`
  or a message's `MatchCriteria` under `instance-zero:last`, read the
  choice not taken instead of the value decoded. A comparison now reads
  the latest value the packet holds, in the run-time codec and the
  generated Rust, C and Python alike; a size, an algorithm's input or a
  selector that would need such a choice made as the packet is decoded
  is refused as not yet supported.
  ([#326](https://github.com/vomlehn/tcs-xtce/pull/326))
- An entry located from the end of a packet
  (`referenceLocation="containerEnd"`) with entries after it was refused
  as "not its last" when the packet had no `BinaryEncoding` of its own
  and took its size from its base container's. Such a packet's size is
  fixed, so the entry is now placed that far back from the end its
  base's size gives, in the run-time codec and the generated Rust, C and
  Python, for a parameter and a `StreamSegmentEntry` alike.
  ([#333](https://github.com/vomlehn/tcs-xtce/pull/333))
- An entry with an `IncludeCondition` located from the next entry
  (`referenceLocation="nextEntry"`) was refused as having no entry after
  it, though one followed. It is now placed back from that entry when
  its condition holds, and left out, with its distance, when it doesn't.
  ([#325](https://github.com/vomlehn/tcs-xtce/pull/325))
- The copies of a `ParameterSegmentRefEntry` with no `order` and a
  `RepeatEntry` are successive segments of the value, in packet order
  (XTCE 1.3 schema, line 631). With an `Offset` between them, or under
  an `IncludeCondition` when they hold all of the value, they were left
  raw and the parameter had no value; they now make up the value, in
  the run-time codec and the generated Rust, C and Python. `--resolve-open
  segment-order:reject` didn't refuse such copies, or the segments of a
  parameter under `IncludeCondition`s, as it refuses any value split
  into two or more segments; it does now.
  ([#328](https://github.com/vomlehn/tcs-xtce/pull/328))
- An `ArgumentAssignment` naming an element or member of an argument,
  such as `x[0]` or `x.m`, was refused as an assignment to an unknown
  argument, though XTCE allows such names. Assignments that together fix
  every part of an argument are now accepted by the run-time codec and
  the generated code; an argument assigned only in part is refused as
  not yet supported.
  ([#317](https://github.com/vomlehn/tcs-xtce/pull/317))
- Values set raw with `set_raw` were read as engineering values while
  packing, so an entry's `IncludeCondition` could pick the wrong case
  and data was silently dropped.
  ([#183](https://github.com/vomlehn/tcs-xtce/pull/183))
- The run-time codec reported algorithm outputs and validity by the
  identifiers generated code gives them, not by their XTCE names, so a
  lookup by name could silently find nothing. `Mission::derived`
  (`xtce_dyn_derived` in C, `derived` in C++ and Python) reported each
  algorithm output by its parameter's generated identifier, and
  `Mission::validity` (`xtce_dyn_validity`, `validity`) each field by
  its own. The two differ where a name is reserved in generated code,
  such as `w`, `r`, `value` or `len` (reported as `w_`, `r_`, `value_`,
  `len_`), or isn't in snake case, such as `seqCount` or `W` (reported
  as `seq_count`, `w`, or a longer name where two collide). Each is now
  reported by its name as the document gives it, as alarms already
  were; generated code keeps its identifiers.
  ([#244](https://github.com/vomlehn/tcs-xtce/pull/244))
- A container included once dropped its base containers' error checks
  and transform algorithms, so a corrupt packet decoded cleanly and
  encoding wrote no check.
  ([#132](https://github.com/vomlehn/tcs-xtce/pull/132))
- A calibrated integer was bounded by its generated field's width rather
  than its type's own size, when decoded and when set; both now fail
  with `OutOfRange`.
  ([#181](https://github.com/vomlehn/tcs-xtce/pull/181),
  [#188](https://github.com/vomlehn/tcs-xtce/pull/188))
- Under `calibrated-rounding:half-up`, a value that rounded below 0 for
  an unsigned encoding or type was made 0 without an error.
  ([#202](https://github.com/vomlehn/tcs-xtce/pull/202),
  [#211](https://github.com/vomlehn/tcs-xtce/pull/211))
- After unpacking, the values a packet's inheritance fixes, such as a
  derived container's identifier, had no value in the store.
  ([#189](https://github.com/vomlehn/tcs-xtce/pull/189))
- Under `check-span:to-field`, a check could cover its own field, so
  tcs-xtce refused packets it had written.
  ([#175](https://github.com/vomlehn/tcs-xtce/pull/175))
- A disabled `ContextAlarm` whose match held was skipped, so a later
  context or the default alarm applied; now no alarm is active, as the
  schema says.
  ([#228](https://github.com/vomlehn/tcs-xtce/pull/228))
- tcs-xtcee's conversion from XTCE 1.1 to 1.2 rewrote a string's
  hexadecimal `initialValue` as decimal, and its conversion to 1.3 left a
  `CommandContainer`'s encoding orders in place, which tcs-xtce then
  refused.
  ([#174](https://github.com/vomlehn/tcs-xtce/pull/174),
  [#209](https://github.com/vomlehn/tcs-xtce/pull/209))
- Generated C calibrated an uninitialized value under
  `valid-range-domain:raw`; generated code panicked on a non-finite
  constant; generated Rust did not compile for an alarm on binary data.
  ([#242](https://github.com/vomlehn/tcs-xtce/pull/242))
- A `MathOperationCalibrator` operand naming its own raw value, or
  another parameter's raw value, was refused.
  ([#182](https://github.com/vomlehn/tcs-xtce/pull/182),
  [#279](https://github.com/vomlehn/tcs-xtce/pull/279))
- A refused `set_raw` lost the raw value set before it.
  ([#243](https://github.com/vomlehn/tcs-xtce/pull/243))
- The run-time codec refused to pack a command whose argument entry
  holds part of an array.
  ([#256](https://github.com/vomlehn/tcs-xtce/pull/256))
- A `ContainerSegmentRefEntry` larger than its container is refused, as
  a parameter segment already was.
  ([#141](https://github.com/vomlehn/tcs-xtce/pull/141))
- The C and C++ examples cut a long error message without saying so.
  ([#273](https://github.com/vomlehn/tcs-xtce/pull/273))
- Generated comments split readings such as `float-size:green-book`
  across lines.
  ([#137](https://github.com/vomlehn/tcs-xtce/pull/137))
- Building the C libraries from source (`make -C cpp`, which `make
  test-cpp` and `make install` run) took them from `rust/target/c`
  whatever `CARGO_TARGET_DIR` said, so a build with a target directory
  of its own copied libraries that weren't there, or old ones; it now
  takes them from the target directory cargo builds in, as the rest of
  the build does, and its link-time optimization builds use `lto`
  there.
  ([#338](https://github.com/vomlehn/tcs-xtce/pull/338))

Fixes to the build, the tests and the documents that change nothing a
user sees are left out; the git history has them.

## [0.8.1] - 2026-12-08

### Changed

- The elementary functions a calibrator uses are computed with the libm
  crate by default, so the runtime builds for targets with no C library;
  `--resolve-open calibration-precision:correctly-rounded`, with the
  runtimes' new `coremath-c` feature, uses CORE-MATH as 0.8.0 did.
- The project follows tcs-helpers' release set.

## [0.8.0] - 2026-12-08

The first version whose crates are all on crates.io: tcsxtce,
tcsxtce-parse, tcs-xtce-format and tcs-xtce.

### Added

- The run-time codec, which packs and unpacks a mission's packets from
  its XTCE at run time, with no generated code, in Rust, C, C++ and
  Python, allocating nothing after setup.
- `--resolve-open`, which chooses how to read points XTCE leaves
  undefined, ambiguous or contradictory, and the record of those points.
- `ValidityCondition`, alarms on aggregate members and array elements,
  included-container assignments, raw-value comparisons and hexadecimal,
  octal and binary integer constants.
- `--dump-model`, the model as canonical text.

### Changed

- The model and the readers are in Rust; Python, C and C++ read XTCE
  through the Rust crates, and the Rust code is thread-safe.
- tcs-xtce's own extensions to XTCE are dropped, and a fault in a
  document always fails, saying where it is.

Earlier versions are in the git history before `v0.8.0`.

[Unreleased]: https://github.com/vomlehn/tcs-xtce/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/vomlehn/tcs-xtce/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/vomlehn/tcs-xtce/compare/v0.7.1...v0.8.0
