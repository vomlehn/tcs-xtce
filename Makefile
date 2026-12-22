# Top-level build for the XTCE serialization libraries.
#
#   make                 fetch references (if missing), generate, build, test,
#                        and set up the pre-commit hook (see make hooks)
#   make references      pull the latest XTCE documents, the CCSDS books
#                        on XTCE and the Space Packet Protocol, into
#                        references/
#   make generate        regenerate the Rust, C/C++ and Python bindings
#   make samples         regenerate the schema-covering test documents
#   make packets         regenerate the demo mission's packet codecs
#   make rust|cpp|python build one language's libraries
#   make test            run every language's tests, the cross-language
#                        checks (packets and digests), the line-width
#                        check and the naming check
#   make test-debug      run every Rust crate's tests in a debug build, which
#                        checks debug assertions and overflow (part of test)
#   make ccsds-check     check tcsccsds's time codes in every language
#   make line-width      check that no line of code is wider than 80 columns
#   make html            remake the HTML pages of docs/ and the examples
#   make html-check      fail where a committed page is behind its source
#   make xref-check      fail where a link between the documents is broken
#                        or one-way, or a message names a part of the
#                        manual or an issue that doesn't exist (part of
#                        make test)
#   make embedded-docs   make the program documentation, as HTML, from
#                        the comments in the code: every Rust crate's, the
#                        C and C++ headers' and the Python packages', in
#                        docs/api, which the design documents link; only
#                        this target makes it; a warning from rustdoc,
#                        Doxygen or pydoc fails it
#   make doc-check       fail where a documentation tool warns, making the
#                        program documentation under target/doc-check
#                        (part of make test)
#   make operational-names  fail where operational code is built from
#                        code with a non-operational name, or a directory
#                        is in no category of categories.toml
#   make clippy          fail where clippy finds anything in the Rust:
#                        every crate, its tests, examples and benches
#   make release-set     fail where a TCS deliverable this is built from
#                        is at another version than the release set's, or
#                        comes from a checkout of another project
#   make hooks           have git run tcs-helpers' pre-commit hook, which
#                        remakes the page of each document a commit changes
#                        and adds it to the commit
#   make samples-check   check tcs-xtce against public XTCE documents
#                        (downloads them)
#   make examples        build and run every example in examples/
#   make size-report     compare the sizes of the examples' C programs
#                        built with and without link-time optimization
#   make fmt             format Rust and Python code;  make fmt-check
#                        verify it
#   make python-dist     build the Python distributions' wheels and sdists
#                        into dist/, check them with twine, and try them
#   make python-versions try them on each Python from 3.10 to 3.14, in
#                        containers (needs podman)
#   make wheel           build tcsxtce-parse's and tcsxtce's wheels into
#                        build/wheel, which installing and the packages
#                        take tcsxtce_parse and tcsxtce from
#   make install-tools   install the tools building, testing and packaging
#                        need, with apt-get or dnf; DRY_RUN=1 shows what it
#                        would do, PACKAGING=0 leaves out the packaging tools
#   make install         build the packages and install them with apt-get,
#                        dnf or zypper, under sudo; DRY_RUN=1 shows what
#                        it would do, PACKAGE_FORMAT=deb|rpm and
#                        INSTALLER=<command> choose otherwise
#   make uninstall       remove the packages with the same installer
#   make install-files   copy the files under PREFIX (/opt/tcs); DESTDIR
#                        stages, HOOKS=1 adds the files in /etc and /usr
#   make uninstall-files remove what install-files put there
#   make links           link the installed programs into LINKDIR
#                        (/usr/local/bin); make unlinks removes the links
#   make stage           install-files into build/stage/tcs-xtce, as the
#                        package will install
#   make deb             build build/packages/tcs-xtce_<version>-1_<arch>.deb
#                        (says so and does nothing without dpkg-deb)
#   make rpm             build build/packages/tcs-xtce-<version>-1.<arch>.rpm
#                        (says so and does nothing without rpmbuild)
#   make packages        both; install-files, stage and the packages strip the
#                        libraries and the editor unless STRIP=0 is given
#   make lint-packages   check the packages and their shell scripts with
#                        lintian, rpmlint and shellcheck
#   make editor          build tcs-xtcee, the XTCE editor, generating the
#                        Rust binding it is built on first
#   make test-editor     run the editor's tests
#   make editor-check    hold the editor to xmllint on random documents of
#                        every version and their conversions
#   make screenshots     remake the editor manual's screenshots in
#                        docs/shots/, drawn without a display (not part
#                        of make test)
#   make html            remake the HTML documents from their sources
#   make help            print this list
#   make clean           remove build products (keeps generated sources)
#   make distclean       also remove downloaded references

PYTHON  ?= python3
CARGO   ?= cargo
CURL    ?= curl -fsSL --retry 3 --retry-delay 2

XSD     := references/SpaceSystem.xsd
RUST_GEN := rust/tcsxtce-parse/src/generated.rs
# The C binding of the XTCE tree, which libtcsxtce-parse gives C and C++:
# the Rust of rust/tcsxtce-parse-c that defines it, and its declarations,
# which go between two marker lines of the hand-written
# cpp/include/tcsxtce.h.
C_GEN    := rust/tcsxtce-parse-c/src/generated.rs
C_HEADER := cpp/include/tcsxtce.h
PY_GEN   := python/tcsxtce_parse/generated.py
# The Rust that converts the XML binding between Rust and Python, and calls
# a Python handler's methods for each element read, for the extension
# module tcsxtce_parse._native: the tcsxtce-parse crate for Python, which
# reads and writes XTCE, runs the run-time codec and computes the digest;
# make builds the module in place, where tcsxtce_parse finds it.
PYO3_GEN := rust/tcsxtce-parse-python/src/generated.rs
NATIVE   := python/tcsxtce_parse/_native.abi3.so
NATIVE_LIB := lib_native.$(if $(filter Darwin,$(shell uname -s)),dylib,so)
# The extension module tcsxtce._native, the packet runtime for Python:
# the tcsxtce crate, through rust/tcsxtce-python, built in place, where
# tcsxtce finds it. Everything that imports tcsxtce, or tcsxtce_parse,
# which imports it, needs it first: the generators too.
RT_NATIVE := python/tcsxtce/_native.abi3.so
SAMPLES  := tests/samples/COVERAGE.txt

# The parser, tcs-xtce, built by cargo: TCS_XTCE, and release_dir, which
# every path into a cargo build is made with, as rust/tcs-xtce.mk says.
TOP      := .
include rust/tcs-xtce.mk

RUST_TOOL := $(call release_dir,rust)/examples/xtce_roundtrip
CPP_TOOL  := cpp/build/xtce_roundtrip

# A checksum of each name XTCE's ChecksumType gives that a reading reads
# (incomplete 24 and 25, ambiguous 115). Its Rust and C are generated
# under three sets of readings, A, B and C, the SpaceSystem renamed SumsB
# and SumsC for B and C so that the C of all three links into one
# program, for rust/tests/checksum_readings.rs and
# cpp/tests/checksum_readings_test.c; the Rust test generates its Python
# itself.
CKS      := tests/mission/checksum-readings.xtce
CKS_A    := check-size:low-bits,checksum-sum:octets,checksum-unix-sum:bsd,$\
            checksum-fletcher:b-first
CKS_B    := checksum-sum:ones-complement,checksum-unix-sum:sysv,$\
            checksum-fletcher:a-first
CKS_C    := checksum-sum:octets,checksum-unix-sum:bsd,$\
            checksum-fletcher:b-first-little-endian
CKS_DIR  := rust/tests/mission
CKS_GEN  := $(CKS_DIR)/checksum_readings_a.rs \
            $(CKS_DIR)/checksum_readings_b.rs \
            $(CKS_DIR)/checksum_readings_c.rs \
            cpp/tests/mission/checksum_readings_a.h \
            cpp/tests/mission/checksum_readings_b.h \
            cpp/tests/mission/checksum_readings_c.h \
            $(CKS_DIR)/checksum-readings-b.xtce \
            $(CKS_DIR)/checksum-readings-c.xtce

# Packet codecs generated from a mission's XTCE document by tcs-xtce; the demo
# mission exercises them in every language.
MISSION  := tests/mission/demo.xtce
# The readings of XTCE's open issues the demo mission is read with, one
# per line in DEMO_RES_FILE, which the tests of every language read too.
DEMO_RES_FILE := tests/mission/demo-resolve-open.txt
DEMO_RES := $(shell sed '/^\#/d' $(DEMO_RES_FILE) | paste -sd, -)
PKT      := $(TCS_XTCE) $(MISSION) --source-name $(MISSION) \
	--resolve-open $(DEMO_RES)
PKT_RUST := rust/tests/mission/demo.rs rust/tests/mission/demo_fixed.rs
PKT_CPP  := cpp/tests/mission/demo.h
PKT_PY   := python/tests/mission/demo.py
PKT_GEN  := $(PKT_RUST) $(PKT_CPP) $(PKT_PY)
# A small mission whose copies of an included container an argument
# assignment fixes, generated with --resolve-open included-assignment:fixed;
# with overlap:runtime-error too, so that a seek may only go ahead; and
# negative-size:rest-of-packet, for binary data of size -1;
# size-range:characters, for a string of 2 to 4 characters;
# restriction-pattern:whole, for a string its restrictionPattern must match;
# signed-one-bit:arithmetic, for 1-bit signed integers; bcd-size:nibbles, for
# BCD of 12 bits; wide-calibration:double, for a calibrated integer of 128 bits;
# float-size:any-listed-size, for 128-bit IBM and 16-bit TI floats;
# number-text:decimal-text, for numbers held as text;
# partial-bit-order:octet-groups, for least significant bit first values of 12
# bits; partial-byte-order:padded-bytes-reversed, for a little-endian integer of
# 70 bits; time-scale-order:after-transform, for a transformed time with a scale
# and offset; size-value:whole-number, for a size from a float; and
# size-absent:runtime-error, for a size from an argument with an
# IncludeCondition; and more, each described in the mission. The readings
# tcs-xtce 0 took by default for the other issues it reaches, which reject would
# refuse, are named too: alarm-bounds:bound-in-alarm to segment-order:msb-first.
# It copies Yamcs's departures aggregate-array:yamcs and member-reference:yamcs,
# for an aggregate member that is an array counted by the member before it. The
# options are in ASG_OPTS, one to a line, which the tests read too.
ASG      := tests/mission/demo-assigned.xtce
ASG_OPTS := tests/mission/demo-assigned.options
ASG_RES  := $(strip $(file <$(ASG_OPTS)))
ASG_PKT  := $(TCS_XTCE) $(ASG) --source-name $(ASG) $(ASG_RES)
# The same, but reading a comparison with an absent value as
# absent-compare:absent-lowest does, for the generated Rust to be run with it.
ASG_LRES := $(subst absent-compare:false,absent-compare:absent-lowest, \
            $(ASG_RES))
ASG_LOW  := $(TCS_XTCE) $(ASG) --source-name $(ASG) $(ASG_LRES)
ASG_GEN  := rust/tests/mission/demo_assigned.rs \
            rust/tests/mission/demo_assigned_absent_lowest.rs \
            cpp/tests/mission/demo_assigned.h \
            python/tests/mission/demo_assigned.py
# A mission whose entries are located from the next entry, which tcs-xtce
# warns of, as XTCE proposes nextEntry for deprecation. Its Rust is
# generated with the warnings caught and compared with those expected,
# NEXT_ERR, so that the build prints nothing and fails if they change; its
# C and Python are generated in rust/tests/next_entry.rs. NEXT_RES names
# the readings tcs-xtce 0 took by default for the issues it reaches.
NEXT     := tests/mission/next-entry.xtce
NEXT_RES := overlap:overwrite,unused-bits:unchecked
NEXT_ERR := tests/mission/next-entry.stderr
NEXT_GEN := rust/tests/mission/next_entry.rs
# A mission of containers derived from one whose criteria may hold
# together, and of one whose criteria compare its own entries. Its Rust is
# generated with --resolve-open forward-condition:decode-then-test,
# non-abstract-base:derived and each of derived-match's first and
# most-derived, for rust/tests/derived_pick.rs, which generates its C and
# Python itself.
PICK      := tests/mission/derived-pick.xtce
PICK_TOOL := $(TCS_XTCE) $(PICK) --source-name $(PICK)
PICK_RES  := --resolve-open \
	     forward-condition:decode-then-test,non-abstract-base:derived
PICK_GEN  := rust/tests/mission/derived_first.rs \
             rust/tests/mission/derived_deepest.rs
# A mission whose algorithms' outputs are of an integer, an enumerated and
# a boolean type, which --resolve-open algorithm-output:typed makes values
# of those types (undefined 48). Its Rust is generated rounding towards
# zero (calibrated-rounding:half-up), half away from zero and half to even,
# for rust/tests/algorithm_output.rs to run; that test generates its C and
# Python itself.
AO       := tests/mission/algorithm-output.xtce
# Ranged's ValidRange is read as tcs-xtce 0 read it (contradictory 34),
# and its booleans true or false (ambiguous 22).
AO_RES   := algorithm-output:typed,valid-range:runtime-error
AO_RES   := $(AO_RES),boolean-value:boolean,algorithm-output-value:raw
AO_GEN   := rust/tests/mission/algorithm_output_trunc.rs \
            rust/tests/mission/algorithm_output_half_away.rs \
            rust/tests/mission/algorithm_output_half_even.rs
# A mission whose algorithms' outputs are of types whose raw and
# engineering values differ: a calibrated integer, calibrated floats and an
# enumeration (undefined 100). Its Rust is generated with --resolve-open
# algorithm-output-value:raw under algorithm-output:typed and
# algorithm-output:double, and with algorithm-output-value:engineering
# under algorithm-output:double, for rust/tests/algorithm_output_value.rs
# to run, and its C the same three ways, for
# cpp/tests/algorithm_output_value_test.c; the Rust test generates its
# Python itself.
AOV      := tests/mission/algorithm-output-value.xtce
AOV_RES  := calibrated-rounding:half-away
AOV_TYPED  := algorithm-output:typed
AOV_DOUBLE := algorithm-output:double
AOV_RAW  := algorithm-output-value:raw
AOV_ENG  := algorithm-output-value:engineering
AOV_GEN  := rust/tests/mission/algorithm_output_value_typed_raw.rs \
            rust/tests/mission/algorithm_output_value_double_raw.rs \
            rust/tests/mission/algorithm_output_value_double_eng.rs \
            cpp/tests/mission/algorithm_output_value_typed_raw.h \
            cpp/tests/mission/algorithm_output_value_double_raw.h \
            cpp/tests/mission/algorithm_output_value_double_eng.h
# The Green Book's pattern with dynamic secondary header matching, read
# with --resolve-open dynamic-match:overlay and derived-match:first. Its
# C and Python are generated in rust/tests/dynamic_overlay.rs.
OVER     := tests/mission/dynamic-overlay.xtce
OVER_RES := dynamic-match:overlay,derived-match:first
OVER_GEN := rust/tests/mission/dynamic_overlay.rs
# A mission of error checks whose field has bits after it, for the
# readings of where a check stops (undefined 25). Its Rust is generated
# with --resolve-open check-span:exclude-field and check-span:to-field, and
# its C with exclude-field, for rust/tests/check_span.rs and
# cpp/tests/check_span_test.c; the Rust test generates its Python itself.
# to-field refuses EndMid, whose check would cover its own field, and so
# its readings are made from SPAN_TO, the mission without EndMid.
SPAN      := tests/mission/check-span.xtce
SPAN_TO   := rust/tests/mission/check-span-to-field.xtce
SPAN_TOOL := $(TCS_XTCE) $(SPAN) --source-name $(SPAN)
SPAN_GEN  := rust/tests/mission/check_span_exclude.rs \
             rust/tests/mission/check_span_to_field.rs \
             cpp/tests/mission/check_span.h $(SPAN_TO)
# Float types held as their written sizeInBits asks, under --resolve-open
# float-type-size:type-size (ambiguous 25), and a float field wider than a
# double, for cpp/tests/float_type_size_test.c; rust/tests/resolve_open.rs
# tests the reading in the Rust and Python.
FTS      := tests/mission/float-type-size.xtce
FTS_GEN  := cpp/tests/mission/float_type_size.h
# Calibrated integer types narrower than their fields, for decoding's check
# that a calibrated value fits its type's own sizeInBits and signed. Its
# Rust and C are generated with calibrated-rounding:half-away and
# wide-calibration:double, for
# rust/tests/type_width.rs and cpp/tests/type_width_test.c; the Rust test
# generates its Python itself.
TW       := tests/mission/type-width.xtce
TW_RES   := calibrated-rounding:half-away,wide-calibration:double
TW_GEN   := rust/tests/mission/type_width.rs cpp/tests/mission/type_width.h
# Strings whose size another value gives, with space left after their
# content (undefined 6). Its Rust and C are generated with
# --resolve-open unused-bits:unchecked and unused-bits:must-be-zero, for
# rust/tests/string_leftover.rs and cpp/tests/string_leftover_test.c;
# the Rust test generates its Python itself.
SL       := tests/mission/string-leftover.xtce
SL_SIZES := string-size-includes:counted-in,size-tag-unit:bytes
SL_RES   := string-sizes:tag-or-terminator,$(SL_SIZES)
SL_GEN   := rust/tests/mission/string_leftover_unchecked.rs \
            rust/tests/mission/string_leftover_zero.rs \
            cpp/tests/mission/string_leftover_unchecked.h \
            cpp/tests/mission/string_leftover_zero.h

# Float types held in unsigned integer encodings through a calibrator, for
# encoding's check that a raw value which rounds below 0 is out of range
# under calibrated-rounding:half-up as under the others, and an unsigned
# integer type with a calibrator, for decoding's. Its Rust and C are
# generated with calibrated-rounding:half-up, for rust/tests/negative_raw.rs
# and cpp/tests/negative_raw_test.c; the Rust test generates its Python
# itself.
NR       := tests/mission/negative-raw.xtce
NR_RES   := calibrated-rounding:half-up
NR_GEN   := rust/tests/mission/negative_raw.rs \
            cpp/tests/mission/negative_raw.h
# Commands whose argument entries have include conditions, one comparing
# an argument whose entry comes after it (contradictory 79). Its Rust and
# C are generated with --resolve-open forward-condition:given-value and
# argument-no-value:zero, for
# rust/tests/forward_given.rs and cpp/tests/forward_given_test.c; the Rust
# test generates its Python itself.
FG       := tests/mission/forward-given.xtce
FG_RES   := forward-condition:given-value,argument-no-value:zero
FG_GEN   := rust/tests/mission/forward_given.rs \
            cpp/tests/mission/forward_given.h
# Types with a ToString's NumberFormat (incomplete 11 and the issues
# after it). Its Rust and C are generated with a reading of each of the
# --resolve-open settings of NumberFormat, for rust/tests/number_format.rs
# and cpp/tests/number_format_test.c; the Rust test generates its Python
# itself.
NF       := tests/mission/number-format.xtce
NF_RES   := number-format-rounding:half-even,calibrated-rounding:half-even
NF_RES   := $(NF_RES),number-format-symbols:period-comma-lower
NF_RES   := $(NF_RES),number-format-exponent:e-notation
NF_RES   := $(NF_RES),number-format-unbounded:shortest
NF_RES   := $(NF_RES),number-format-zero:by-sign
NF_RES   := $(NF_RES),number-format-overflow:value-error
NF_RES   := $(NF_RES),number-format-no-integer:bare-fraction
NF_RES   := $(NF_RES),number-format-negative:twos-complement
NF_RES   := $(NF_RES),number-format-twos-affixes:digits-only
NF_RES   := $(NF_RES),number-format-twos-size:type-size
NF_GEN   := rust/tests/mission/number_format.rs \
            cpp/tests/mission/number_format.h

# An AlarmMultiRanges with a range of the outside form whose middle no
# other range covers (ambiguous 26). Its Rust and C are generated with
# multi-range-inside:normal-inside, for rust/tests/multi_range_inside.rs and
# cpp/tests/multi_range_inside_test.c; the Rust test generates its Python
# itself.
MRI      := tests/mission/multi-range-inside.xtce
MRI_RES  := multi-range-inside:normal-inside,alarm-bounds:bound-in-alarm
MRI_GEN  := rust/tests/mission/multi_range_inside.rs \
            cpp/tests/mission/multi_range_inside.h
# A binary parameter with an alarm, whose generated Rust once moved the
# value out of the packet to find its level. Its Rust is generated with
# and without dynamic allocations, for rust/tests/binary_alarm.rs, which
# generates its C and Python itself.
BA       := tests/mission/binary-alarm.xtce
BA_GEN   := rust/tests/mission/binary_alarm.rs \
            rust/tests/mission/binary_alarm_fixed.rs
RUST_PKT_TOOL := $(call release_dir,rust)/examples/packet_tool
RUST_FIXED_PKT_TOOL := $(call release_dir,rust)/examples/packet_tool_fixed
C_PKT_TOOL    := cpp/build/packet_tool
CXX_PKT_TOOL  := cpp/build/packet_tool_cxx

.PHONY: all
all: hooks-if-there generate rust cpp python test

# The list of targets is the comment that opens this file, so there is one
# list to keep current.
.PHONY: help
help:
	@sed -n '/^#/!q; s/^# \{0,1\}//p' $(firstword $(MAKEFILE_LIST))

# Always re-checks OMG for the latest published version.
.PHONY: references
references:
	$(MAKE) -C references

# Fetch only if nothing has been downloaded yet.
$(XSD):
	$(MAKE) -C references

.PHONY: generate
generate: $(RUST_GEN) $(C_GEN) $(PY_GEN) $(PYO3_GEN) $(SAMPLES) $(PKT_GEN) \
          $(ASG_GEN) $(NEXT_GEN) $(PICK_GEN) $(AO_GEN) $(AOV_GEN) $(OVER_GEN) \
          $(SPAN_GEN) $(CKS_GEN) $(TW_GEN) $(SL_GEN) $(NR_GEN) $(FG_GEN) \
          $(FTS_GEN) $(MRI_GEN) $(BA_GEN) $(NF_GEN)

# The binding generator, rust/tcs-xtce-binding, which needs nothing
# generated to be built.
BINDING     := $(call release_dir,rust)/tcs-xtce-binding
BINDING_SRC := $(wildcard rust/tcs-xtce-binding/src/*.rs \
                          rust/tcs-xtce-binding/Cargo.toml \
                          rust/tcs-xtce-format/src/*.rs \
                          rust/tcs-xtce-format/src/*/*.rs)
RS_GEN      := $(BINDING) --xsd $(XSD)

$(BINDING): $(BINDING_SRC)
	cd rust && $(CARGO) build --release -p tcs-xtce-binding
	@touch $@

$(RUST_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --rust $@
	@touch $@

$(C_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --c-rust $@ --c-header $(C_HEADER)
	@touch $@

$(PY_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --python $@

$(PYO3_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --pyo3 $@
	@touch $@

# copy_changed, which copies what cargo built only when it changed.
include copy-changed.mk

# A prerequisite that is always out of date, so that a rule that has it
# always runs.
.PHONY: FORCE
FORCE:

# Built by cargo, as maturin builds it for the wheels, and copied where
# Python looks for it: a shared library is .so to Python on Linux and
# macOS alike.  Cargo knows every source it is built from, so it is asked
# every time, and the module is copied only when it changed: a list of
# sources here would miss some, as it once missed rust/tcsxtce/src/flat.
NATIVE_OUT := $(call release_dir,rust/tcsxtce-parse-python)/$(NATIVE_LIB)
$(NATIVE): $(PYO3_GEN) $(RUST_GEN) FORCE
	cd rust/tcsxtce-parse-python && $(CARGO) build --release
	$(call copy_changed,$(NATIVE_OUT),$@)

# Built by cargo, as maturin builds it for the wheels, and copied where
# Python looks for it, as $(NATIVE) is.
RT_NATIVE_OUT := $(call release_dir,rust/tcsxtce-python)/$(NATIVE_LIB)
$(RT_NATIVE): FORCE
	cd rust/tcsxtce-python && $(CARGO) build --release
	$(call copy_changed,$(RT_NATIVE_OUT),$@)

$(SAMPLES): $(XSD) $(BINDING)
	$(RS_GEN) --sample tests/samples
	@touch $@

.PHONY: samples
samples: $(SAMPLES)

# tcs-xtce is built on the Rust binding, so the binding is generated first.
$(TCS_XTCE): $(RUST_GEN)

# tcs-xtce reads the mission and writes one language per run.
$(PKT_GEN) &: $(MISSION) $(DEMO_RES_FILE) $(TCS_XTCE)
	$(PKT) rust/tests/mission/demo.rs --lang rust
	$(PKT) rust/tests/mission/demo_fixed.rs --lang rust \
		--dynamic-allocations false
	$(PKT) $(PKT_CPP) --lang c
	$(PKT) $(PKT_PY) --lang python
	@touch $(PKT_GEN)

$(ASG_GEN) &: $(ASG) $(ASG_OPTS) $(TCS_XTCE)
	$(ASG_PKT) rust/tests/mission/demo_assigned.rs --lang rust
	$(ASG_LOW) rust/tests/mission/demo_assigned_absent_lowest.rs --lang rust
	$(ASG_PKT) cpp/tests/mission/demo_assigned.h --lang c
	$(ASG_PKT) python/tests/mission/demo_assigned.py --lang python
	@touch $(ASG_GEN)

$(NEXT_GEN): $(NEXT) $(NEXT_ERR) $(TCS_XTCE)
	$(TCS_XTCE) $(NEXT) --source-name $(NEXT) $@ --lang rust \
		--resolve-open $(NEXT_RES) 2>$@.err
	diff -u $(NEXT_ERR) $@.err || { rm -f $@; exit 1; }
	rm -f $@.err

$(PICK_GEN) &: $(PICK) $(TCS_XTCE)
	$(PICK_TOOL) rust/tests/mission/derived_first.rs --lang rust \
		$(PICK_RES),derived-match:first
	$(PICK_TOOL) rust/tests/mission/derived_deepest.rs --lang rust \
		$(PICK_RES),derived-match:most-derived
	@touch $(PICK_GEN)

$(AO_GEN) &: $(AO) $(TCS_XTCE)
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_trunc.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-up
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_half_away.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-away
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_half_even.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-even
	@touch $(AO_GEN)

$(AOV_GEN) &: $(AOV) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_typed_raw.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_TYPED),$(AOV_RAW) && \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_double_raw.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_DOUBLE),$(AOV_RAW) && \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_double_eng.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_DOUBLE),$(AOV_ENG) || \
		exit 1; \
	done
	@touch $(AOV_GEN)

$(OVER_GEN): $(OVER) $(TCS_XTCE)
	$(TCS_XTCE) $(OVER) --source-name $(OVER) $@ --lang rust \
		--resolve-open $(OVER_RES)

$(CKS_GEN) &: $(CKS) $(TCS_XTCE)
	sed 's/name="Sums"/name="SumsB"/' $(CKS) \
		> $(CKS_DIR)/checksum-readings-b.xtce
	sed 's/name="Sums"/name="SumsC"/' $(CKS) \
		> $(CKS_DIR)/checksum-readings-c.xtce
	$(TCS_XTCE) $(CKS) --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_a.rs --lang rust \
		--resolve-open $(CKS_A)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-b.xtce --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_b.rs --lang rust \
		--resolve-open $(CKS_B)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-c.xtce --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_c.rs --lang rust \
		--resolve-open $(CKS_C)
	$(TCS_XTCE) $(CKS) --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_a.h --lang c \
		--resolve-open $(CKS_A)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-b.xtce --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_b.h --lang c \
		--resolve-open $(CKS_B)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-c.xtce --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_c.h --lang c \
		--resolve-open $(CKS_C)
	@touch $(CKS_GEN)

$(SPAN_GEN) &: $(SPAN) $(TCS_XTCE)
	$(SPAN_TOOL) rust/tests/mission/check_span_exclude.rs --lang rust \
		--resolve-open check-span:exclude-field
	sed '/<SequenceContainer name="EndMid">/,/<\/SequenceContainer>/d' \
		$(SPAN) > $(SPAN_TO)
	$(TCS_XTCE) $(SPAN_TO) --source-name $(SPAN) \
		rust/tests/mission/check_span_to_field.rs --lang rust \
		--resolve-open check-span:to-field
	$(SPAN_TOOL) cpp/tests/mission/check_span.h --lang c \
		--resolve-open check-span:exclude-field
	@touch $(SPAN_GEN)

$(TW_GEN) &: $(TW) $(TCS_XTCE)
	$(TCS_XTCE) $(TW) --source-name $(TW) rust/tests/mission/type_width.rs \
		--lang rust --resolve-open $(TW_RES)
	$(TCS_XTCE) $(TW) --source-name $(TW) cpp/tests/mission/type_width.h \
		--lang c --resolve-open $(TW_RES)
	@touch $(TW_GEN)

$(SL_GEN) &: $(SL) $(TCS_XTCE)
	for lang in rust c; do \
		if [ $$lang = rust ]; then \
			dir=rust/tests/mission ext=rs; \
		else \
			dir=cpp/tests/mission ext=h; \
		fi; \
		$(TCS_XTCE) $(SL) --source-name $(SL) \
			$$dir/string_leftover_unchecked.$$ext --lang $$lang \
			--resolve-open $(SL_RES),unused-bits:unchecked && \
		$(TCS_XTCE) $(SL) --source-name $(SL) \
			$$dir/string_leftover_zero.$$ext --lang $$lang \
			--resolve-open $(SL_RES),unused-bits:must-be-zero || \
		exit 1; \
	done
	@touch $(SL_GEN)

$(NR_GEN) &: $(NR) $(TCS_XTCE)
	$(TCS_XTCE) $(NR) --source-name $(NR) \
		rust/tests/mission/negative_raw.rs --lang rust \
		--resolve-open $(NR_RES)
	$(TCS_XTCE) $(NR) --source-name $(NR) cpp/tests/mission/negative_raw.h \
		--lang c --resolve-open $(NR_RES)
	@touch $(NR_GEN)

$(FG_GEN) &: $(FG) $(TCS_XTCE)
	$(TCS_XTCE) $(FG) --source-name $(FG) \
		rust/tests/mission/forward_given.rs --lang rust \
		--resolve-open $(FG_RES)
	$(TCS_XTCE) $(FG) --source-name $(FG) \
		cpp/tests/mission/forward_given.h --lang c \
		--resolve-open $(FG_RES)
	@touch $(FG_GEN)

$(NF_GEN) &: $(NF) $(TCS_XTCE)
	$(TCS_XTCE) $(NF) --source-name $(NF) \
		rust/tests/mission/number_format.rs --lang rust \
		--resolve-open $(NF_RES)
	$(TCS_XTCE) $(NF) --source-name $(NF) \
		cpp/tests/mission/number_format.h --lang c \
		--resolve-open $(NF_RES)
	@touch $(NF_GEN)

$(FTS_GEN): $(FTS) $(TCS_XTCE)
	$(TCS_XTCE) $(FTS) --source-name $(FTS) $(FTS_GEN) --lang c \
		--resolve-open float-type-size:type-size

$(MRI_GEN) &: $(MRI) $(TCS_XTCE)
	$(TCS_XTCE) $(MRI) --source-name $(MRI) \
		rust/tests/mission/multi_range_inside.rs --lang rust \
		--resolve-open $(MRI_RES)
	$(TCS_XTCE) $(MRI) --source-name $(MRI) \
		cpp/tests/mission/multi_range_inside.h --lang c \
		--resolve-open $(MRI_RES)
	@touch $(MRI_GEN)

$(BA_GEN) &: $(BA) $(TCS_XTCE)
	$(TCS_XTCE) $(BA) --source-name $(BA) \
		rust/tests/mission/binary_alarm.rs --lang rust
	$(TCS_XTCE) $(BA) --source-name $(BA) \
		rust/tests/mission/binary_alarm_fixed.rs --lang rust \
		--dynamic-allocations false
	@touch $(BA_GEN)

.PHONY: packets
packets: $(PKT_GEN) $(ASG_GEN) $(NEXT_GEN) $(PICK_GEN) $(AO_GEN) \
         $(AOV_GEN) $(OVER_GEN) $(SPAN_GEN) $(CKS_GEN) $(TW_GEN) $(SL_GEN) \
         $(NR_GEN) $(FG_GEN) $(FTS_GEN) $(MRI_GEN) $(BA_GEN) $(NF_GEN)

# Rust formatting is checked on every build so unformatted code is caught as
# soon as it is added.
.PHONY: rust
rust: $(RUST_GEN) $(C_GEN) $(PKT_RUST) $(ASG_GEN) $(NEXT_GEN) $(PICK_GEN) \
      $(AO_GEN) $(AOV_GEN) $(OVER_GEN) $(SPAN_GEN) $(CKS_GEN) $(TW_GEN) \
      $(SL_GEN) $(NR_GEN) $(FG_GEN) $(MRI_GEN) $(BA_GEN) $(NF_GEN) fmt-check
	cd rust && $(CARGO) build --release --workspace --all-targets

.PHONY: cpp
cpp: $(C_GEN) $(PKT_CPP) $(ASG_GEN) $(SPAN_GEN) $(CKS_GEN) $(TW_GEN) \
     $(NR_GEN) $(FG_GEN) $(FTS_GEN) $(AOV_GEN) $(SL_GEN) $(MRI_GEN) $(NF_GEN)
	$(MAKE) -C cpp

.PHONY: python
python: $(PY_GEN) $(PKT_PY) $(ASG_GEN) $(NATIVE) $(RT_NATIVE)
	$(PYTHON) -m compileall -q python/tcsxtce python/tcsxtce_parse

EXAMPLES := $(patsubst %/Makefile,%,$(wildcard examples/*/Makefile))

.PHONY: test
test: test-rust test-debug test-cpp tcsxtce-h-check test-python \
      cross-check packet-check \
      stream-check digest-check float-check ccsds-check rebuild-check \
      examples \
      test-editor line-width doc-headers html-check doc-check clippy \
      xref-check operational-names release-set rust-current

# Every non-trivial function, hand-written or generated, has a header that
# describes it, its parameters and what it returns.  Last, with line-width,
# for the same reason.
.PHONY: doc-headers
doc-headers:
	$(PYTHON) -I tests/doc_headers_test.py
	$(PYTHON) -I tests/doc_headers.py

# Fail where a link between the documents is broken or runs one way only,
# or where a message in the code names a part of the manual or an issue
# that doesn't exist: each issue in docs/xtce-issues.rst and its reading
# (or plan) in docs/tcs-xtce.rst link to each other, each --resolve-open
# name is in a reading, and so on; tests/xref_check.py's head lists every
# check. xref_check_test.py checks first that each check fails as it
# should.
.PHONY: xref-check
xref-check:
	$(PYTHON) -I tests/xref_check_test.py
	$(PYTHON) -I tests/xref_check.py

# Every line of code, hand-written or generated, fits in 80 columns.  It comes
# last in `test` so that the code the examples generate exists by then.
.PHONY: line-width
line-width:
	$(PYTHON) -I tests/line_width.py

# Each crate of the workspace: cargo test in rust/ alone tests only the
# root crate, the parser.  tcsxtce-parse-c's tests include that the
# run-time codec's C interface allocates nothing once it is set up.  The
# parser's tests run the Python it generates, which needs tcsxtce._native.
# tcsxtce is built without the standard library, with and without alloc,
# as well.  Tests have the standard library and unwind, so tcsxtce-c's
# are run with its std feature; libtcsxtce itself, which has neither, is
# built by cpp/Makefile and tested by test-cpp and the checks. CORE-MATH's
# correctly rounded functions, which only the coremath-c feature builds,
# as calibration-precision:correctly-rounded needs, are tested with it.
# Tests that run the C the parser generates link libtcsxtce, which
# c-runtime builds first.
.PHONY: test-rust
test-rust: rust $(SAMPLES) $(RT_NATIVE) c-runtime
	cd rust && $(CARGO) test --release
	cd rust && $(CARGO) test --release -p tcsxtce
	cd rust && $(CARGO) build --release -p tcsxtce --no-default-features
	cd rust && $(CARGO) build --release -p tcsxtce --no-default-features \
		--features alloc
	cd rust && $(CARGO) test --release -p tcsxtce-parse
	cd rust && $(CARGO) test --release -p tcsxtce-c --features std
	cd rust && $(CARGO) test --release -p tcsxtce --features coremath-c
	cd rust && $(CARGO) test --release -p tcsxtce-parse \
		--features coremath-c
	cd rust && $(CARGO) test --release -p tcsxtce-c \
		--features std,coremath-c
	cd rust && $(CARGO) test --release -p tcsxtce-parse-c
	cd rust && $(CARGO) test --release -p tcs-xtce-binding
	cd rust && $(CARGO) test --release -p tcs-xtce-format

# Every crate of the workspace tested in a debug build, as test-rust's
# release builds can't: their debug_assert! checks, such as that a wide
# integer's storage is made at setup, and arithmetic overflow, which a
# release build lets wrap, panic here.
.PHONY: test-debug
test-debug: rust $(SAMPLES) $(RT_NATIVE) c-runtime
	cd rust && $(CARGO) test --workspace

# libtcsxtce, the packet runtime that generated C links, as cpp/Makefile
# builds it, for the Rust tests that run generated C.
.PHONY: c-runtime
c-runtime:
	$(MAKE) -C cpp tcsxtce-lib

# cpp/include/tcsxtce.h, written by hand but for the part make generate
# writes, against the declarations safer_ffi makes of what
# libtcsxtce-parse, built from rust/tcsxtce-parse-c, exports, which is
# everything libtcsxtce, built from rust/tcsxtce-c, exports too: the same
# functions with the same types, and the same structs.  See
# tests/tcsxtce_h_check.py.
TCSXTCE_FFI_H := build/tcsxtce-parse-c/ffi.h

.PHONY: tcsxtce-h-check
tcsxtce-h-check: $(C_GEN)
	mkdir -p $(dir $(TCSXTCE_FFI_H))
	cd rust && $(CARGO) run -q --release -p tcsxtce-parse-c \
		--features headers --example ffi_header -- ../$(TCSXTCE_FFI_H)
	$(PYTHON) -I tests/tcsxtce_h_check.py $(TCSXTCE_FFI_H) \
		cpp/include/tcsxtce.h

# The XTCE editor, tcs-xtcee.  It carries none of OMG's files, which OMG
# does not allow to be redistributed: it reads each version's schema when
# a document of that version is first opened, from references/ in a
# checkout or else from the user's data directory, where it downloads it
# once the person agrees.  Its tests use the schemas in references/,
# fetched once by address, so that they need no network and ask nothing.
# They ask the parser, which the editor runs in its own process, and its
# tester runs the Python codecs the parser writes on the tcsxtce package,
# so they need that package's extension module.
EDITOR_XSD := $(foreach v,1.1 1.2 1.3,references/xtce-$(v).xsd)

$(EDITOR_XSD):
	$(MAKE) -C references editor

# The editor is built on the Rust binding, so the binding is generated
# first: it is not committed.
.PHONY: editor
editor: $(RUST_GEN)
	cd editor && $(CARGO) build --release

# What installing takes the editor from. As root, as under sudo make
# install-files, the editor is not built, since root's PATH seldom has
# cargo and the build would leave root's files in editor/target: it is
# taken as built, and make editor, as yourself, builds it first.
ifeq ($(shell id -u),0)
INSTALLED_EDITOR := built-editor
INSTALLED_COMMANDS := built-commands
else
INSTALLED_EDITOR := editor
INSTALLED_COMMANDS := commands
endif

# The Rust commands, built by cargo: the parser, tcs-xtce, and
# xtce-digest. Installing as root takes them as they were built, as it
# does the editor.
DIGEST_BIN := $(call release_dir,rust)/xtce-digest
RUST_BINS  := $(TCS_XTCE) $(DIGEST_BIN)

.PHONY: commands
commands: $(RUST_GEN)
	cd rust && $(CARGO) build --release --bin tcs-xtce --bin xtce-digest

.PHONY: built-commands
built-commands:
	@for b in $(RUST_BINS); do \
	    [ -x $$b ] || { \
	        echo "$$b is not built: run make commands as yourself," \
	            "then this again" >&2; \
	        exit 1; \
	    }; \
	done

.PHONY: built-editor
built-editor:
	@[ -x $(EDITOR_BIN) ] || { \
	    echo "$(EDITOR_BIN) is not built: run make editor as yourself," \
	        "then this again" >&2; \
	    exit 1; \
	}

# The wheels installing takes tcsxtce_parse and tcsxtce from, built by
# maturin into build/wheel: the wheels PyPI would have, their Rust
# extension modules included, so that pip, given them, builds nothing. As
# root they are taken as built, as the editor is, and make wheel, as
# yourself, builds them first.
WHEEL_DIR := build/wheel
# Patterns, for the shell to expand: the platform's tag ends the names.
PARSE_WHEEL = $(WHEEL_DIR)/tcsxtce_parse-$(VERSION)-*.whl
RT_WHEEL    = $(WHEEL_DIR)/tcsxtce-$(RT_PY_VERSION)-*.whl
ifeq ($(shell id -u),0)
INSTALLED_WHEEL := built-wheel
else
INSTALLED_WHEEL := wheel
endif

.PHONY: wheel
wheel: $(PY_GEN) $(PYO3_GEN)
	@$(PYTHON) -m maturin --version > /dev/null 2>&1 || { \
	    echo "make wheel builds tcsxtce-parse and tcsxtce with" \
	        "maturin, which is not installed: make install-tools" \
	        "installs it" >&2; \
	    exit 1; \
	}
	rm -f $(WHEEL_DIR)/tcsxtce_parse-*.whl $(WHEEL_DIR)/tcsxtce-*.whl
	$(PYTHON) -m maturin build --release --quiet --out $(WHEEL_DIR)
	cd python && $(PYTHON) -m maturin build --release --quiet \
		--out ../$(WHEEL_DIR)

.PHONY: built-wheel
built-wheel:
	@ls $(PARSE_WHEEL) $(RT_WHEEL) > /dev/null 2>&1 || { \
	    echo "$(WHEEL_DIR) lacks the tcsxtce_parse $(VERSION) or tcsxtce" \
	        "$(RT_PY_VERSION) wheel: run make wheel as yourself, then" \
	        "this again" >&2; \
	    exit 1; \
	}

.PHONY: test-editor
test-editor: $(EDITOR_XSD) $(RUST_GEN) $(RT_NATIVE)
	cd rust && $(CARGO) test --release -p tcs-xtce-schema
	cd editor && $(CARGO) test --release

.PHONY: editor-check
editor-check: editor
	tests/editor_check.sh

# The screenshots in the editor's manual, docs/shots/tcs-xtcee-*.png: its
# windows opened on copies of the examples, driven by its own code and
# drawn by Slint's software renderer in memory, never on a display (see
# editor/src/gui_shots.rs). Made only when asked for: make test, the
# editor's tests and html-check never make them. Finding what is in a
# window by what it says needs Slint's debug information, which changes
# how the windows are compiled, so they are built in a target directory
# of their own, leaving the editor's own build alone.
.PHONY: screenshots
screenshots: $(EDITOR_XSD)
	cd editor && SLINT_EMIT_DEBUG_INFO=1 CARGO_TARGET_DIR=target/shots \
		$(CARGO) test --release --lib gui::shots::screenshots -- \
		--ignored --exact

.PHONY: test-cpp
test-cpp: cpp $(SAMPLES)
	$(MAKE) -C cpp test

.PHONY: test-python
test-python: python $(SAMPLES)
	cd python && $(PYTHON) -m unittest discover -s tests -t .

.PHONY: cross-check
cross-check: rust cpp python $(SAMPLES)
	sh tests/cross_check.sh $(RUST_TOOL) $(CPP_TOOL)

.PHONY: packet-check
packet-check: rust cpp python
	sh tests/packet_check.sh $(RUST_PKT_TOOL) $(RUST_FIXED_PKT_TOOL) \
		$(C_PKT_TOOL) $(CXX_PKT_TOOL)

.PHONY: stream-check
stream-check: rust cpp python
	sh tests/stream_check.sh $(call release_dir,rust)/examples/stream_tool \
		cpp/build/stream_tool cpp/build/stream_tool_cxx

.PHONY: digest-check
digest-check: rust cpp $(RT_NATIVE) $(NATIVE)
	sh tests/digest_check.sh $(call release_dir,rust)/examples/digest_tool \
		cpp/build/digest_tool cpp/build/digest_tool_cxx

# cpp/Makefile relinks a C program when the library it links changes, and
# the top Makefile copies a Python module again when cargo builds a changed
# one, and each only then.
.PHONY: rebuild-check
rebuild-check:
	sh tests/rebuild-check.sh

.PHONY: float-check
float-check: rust cpp $(RT_NATIVE)
	sh tests/float_check.sh $(call release_dir,rust)/examples/float_tool \
		cpp/build/float_tool cpp/build/float_tool_cxx

# The Python distributions, each as a wheel and an sdist in dist/, all
# libraries that install no commands: tcsxtce-parse, which reads XTCE
# (pyproject.toml); tcsxtce, the packet runtime it depends on
# (python/pyproject.toml); and tcsccsds (ccsds/python/pyproject.toml).
# Each one's version must be its crate's. twine checks that PyPI would
# take them, their pages included, and then they are installed in a fresh
# virtual environment and tried: see tests/python_dist_check.sh.
# tcsxtce-parse and tcsxtce, whose extension modules are Rust, are built
# by maturin; tcsccsds, which is Python alone,
# by setuptools in place, without pip's isolated build environment, so
# nothing is downloaded; maturin, setuptools 77 or later and twine have to
# be installed: make install-tools installs the system's, and the README
# says what to do where setuptools is older than 77. Not part of `make
# test`. Publishing them is not done here. setuptools works in build/lib
# and build/bdist.* in each distribution's directory, which are removed
# before and after, with its *.egg-info; the rest of the top build/ is the
# packages', and is left alone.
PY_DISTS = ccsds/python
SETUPTOOLS_BUILD = build/lib build/bdist.* *.egg-info python/*.egg-info
RT_PY_VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' \
                         python/pyproject.toml)
RT_CRATE_VERSION := $(shell sed -n '1,/^version/s/^version = "\(.*\)"/\1/p' \
                            rust/tcsxtce/Cargo.toml)
CCSDS_CRATE_VERSION := $(shell sed -n \
                           '1,/^version/s/^version = "\(.*\)"/\1/p' \
                           ccsds/rust/Cargo.toml)
.PHONY: python-dist
python-dist: $(PY_GEN) $(PYO3_GEN) $(TCS_XTCE)
	@[ "$(VERSION)" = "$(PARSE_CRATE_VERSION)" ] || { \
	    echo "pyproject.toml is $(VERSION) and" \
	        "rust/tcsxtce-parse/Cargo.toml $(PARSE_CRATE_VERSION); make" \
	        "them agree" >&2; \
	    exit 1; \
	}
	@[ "$(RT_PY_VERSION)" = "$(RT_CRATE_VERSION)" ] || { \
	    echo "python/pyproject.toml is $(RT_PY_VERSION) and" \
	        "rust/tcsxtce/Cargo.toml $(RT_CRATE_VERSION); make them" \
	        "agree" >&2; \
	    exit 1; \
	}
	@[ "$(CCSDS_VERSION)" = "$(CCSDS_CRATE_VERSION)" ] || { \
	    echo "ccsds/python/pyproject.toml is $(CCSDS_VERSION) and" \
	        "ccsds/rust/Cargo.toml $(CCSDS_CRATE_VERSION); make them" \
	        "agree" >&2; \
	    exit 1; \
	}
	@$(PYTHON) -m twine --version > /dev/null 2>&1 || { \
	    echo "python-dist checks the distributions with twine, which is" \
	        "not installed: make install-tools installs it" >&2; \
	    exit 1; \
	}
	@$(PYTHON) -m maturin --version > /dev/null 2>&1 || { \
	    echo "python-dist builds tcsxtce-parse and tcsxtce with" \
	        "maturin, which is not installed: make install-tools" \
	        "installs it" >&2; \
	    exit 1; \
	}
	rm -rf dist
	$(PYTHON) -m maturin build --release --quiet --out dist
	$(PYTHON) -m maturin sdist --out dist
	cd python && $(PYTHON) -m maturin build --release --quiet --out ../dist
	cd python && $(PYTHON) -m maturin sdist --out ../dist
	for d in $(PY_DISTS); do \
	    (cd $$d && rm -rf $(SETUPTOOLS_BUILD) && \
	     $(PYTHON) -c 'from setuptools import build_meta as b; \
		b.build_wheel("$(CURDIR)/dist"); \
		b.build_sdist("$(CURDIR)/dist")' && \
	     rm -rf $(SETUPTOOLS_BUILD) && \
	     { rmdir build 2>/dev/null || true; }) || exit 1; \
	done
	$(PYTHON) -m twine check --strict dist/*
	sh tests/python_dist_check.sh dist $(TCS_XTCE)

# The distributions python-dist built, installed and tried on each Python
# 3.10 to 3.14 in a clean container: see tests/python-versions-check.sh.
# Needs podman, and the network the first time each image is pulled.
.PHONY: python-versions
python-versions:
	@ls dist/tcsxtce_parse-*.whl > /dev/null 2>&1 || { \
	    echo "python-versions tries what make python-dist builds: run it" \
	        "first" >&2; \
	    exit 1; \
	}
	sh tests/python-versions-check.sh dist

# Public XTCE documents, pinned to commits in tests/external/sources.txt and
# downloaded on demand; not part of `make test`, which needs no network
# once cargo has its crates and the editor's schemas are fetched.
EXTERNAL := tests/external/files

.PHONY: samples-check
samples-check: rust cpp $(TCS_XTCE)
	@mkdir -p $(EXTERNAL)
	@grep -v '^#' tests/external/sources.txt | \
	while read -r name sha url; do \
	    [ -n "$$name" ] || continue; \
	    [ -f $(EXTERNAL)/$$name ] && continue; \
	    mkdir -p $$(dirname $(EXTERNAL)/$$name); \
	    echo "fetch $$name"; \
	    $(CURL) -o $(EXTERNAL)/$$name.tmp "$$url" && \
	        mv $(EXTERNAL)/$$name.tmp $(EXTERNAL)/$$name || exit 1; \
	done
	$(PYTHON) -I tests/samples_check.py $(TCS_XTCE)

# Each example regenerates its code if needed, builds and runs it in Rust,
# C, C++ and Python, and checks that the outputs match. With clang, the
# link-time optimized libraries are brought up to date first, as cpp does
# the others, since the examples build them only when they are missing.
# Every example must exist in all supported languages: C/C++, Rust and
# Python 3, and have a README.rst.
EXAMPLE_FILES := rust/Cargo.toml rust/src/main.rs c/main.c python/main.py \
                 README.rst

.PHONY: examples
examples: cpp python
	@for d in $(EXAMPLES); do \
	    for f in $(EXAMPLE_FILES); do \
	        [ -f $$d/$$f ] || { \
	            echo "$$d: missing $$f (examples need C/C++, Rust" \
	                "and Python versions and a README.rst)" >&2; \
	            exit 1; \
	        }; \
	    done; \
	done
	if command -v clang >/dev/null; then $(MAKE) -C cpp lto-libs; fi
	for d in $(EXAMPLES); do $(MAKE) -C $$d || exit 1; done

# The size of each example's C program built three ways: with $(CC), with
# clang, and with clang and cross-language link-time optimization, which
# inlines the Rust runtime's small functions into the generated code (see
# examples/lto.mk). The figures are the programs' code and constant data,
# in bytes, as size(1) gives them. It needs clang.
.PHONY: size-report
size-report: cpp python
	@command -v clang >/dev/null || { \
	    echo "size-report needs clang: make install-tools" >&2; exit 1; }
	$(MAKE) -C cpp lto-libs
	for d in $(EXAMPLES); do $(MAKE) -C $$d lto || exit 1; done
	@printf '%-16s %10s %10s %10s %7s\n' example $(CC) clang \
	    'clang LTO' 'LTO %'
	@for d in $(EXAMPLES); do \
	    awk -v e=$$(basename $$d) 'NR > 1 { t[NR - 1] = $$1 } \
	        END { printf "%-16s %10d %10d %10d %+6.1f%%\n", e, \
	              t[1], t[2], t[3], 100 * (t[3] - t[2]) / t[2] }' \
	        $$d/build/size.txt; \
	done

# Hand-written Python in git, laid out by tcs-xtce-format's pyalign, as the
# generated Python is.
PYALIGN := $(call release_dir,rust)/pyalign
PY_FILES = $$(git -C .. ls-files '*.py' | sed 's|^|../|') \
           ../examples/to-from/to-from

# The examples' Rust code includes their generated codecs, so generate them
# first.
# tcsccsds: the CCSDS time codes, in Rust, C, C++ and Python.
.PHONY: ccsds
ccsds:
	$(MAKE) -C ccsds

.PHONY: ccsds-check
ccsds-check: ccsds
	$(MAKE) -C ccsds test
	sh tests/ccsds_check.sh \
		$(call release_dir,ccsds/rust)/examples/time_tool \
		ccsds/build/time_tool ccsds/build/time_tool_cxx

.PHONY: pyalign
pyalign:
	cd rust && $(CARGO) build --release -p tcs-xtce-format --bin pyalign

.PHONY: fmt
fmt: $(TCS_XTCE) pyalign
	cd rust && $(CARGO) fmt
	cd editor && $(CARGO) fmt
	cd ccsds/rust && $(CARGO) fmt
	cd rust/tcsxtce-parse-python && $(CARGO) fmt
	cd rust/tcsxtce-python && $(CARGO) fmt
	for d in $(EXAMPLES); do \
	    $(MAKE) -C $$d generate && \
	        (cd $$d/rust && $(CARGO) fmt) || exit 1; \
	done
	cd python && ../$(PYALIGN) $(PY_FILES)

# It runs the parser, tcs-xtce, to regenerate the examples' code, as fmt
# does, and first makes the generated Rust that the crates it checks
# include, so that it works in a fresh checkout.
.PHONY: fmt-check
fmt-check: $(TCS_XTCE) $(RUST_GEN) $(C_GEN) $(PYO3_GEN) $(PKT_RUST) \
           $(ASG_GEN) $(NEXT_GEN) $(PICK_GEN) $(AO_GEN) $(AOV_GEN) $(OVER_GEN) \
           $(SPAN_GEN) $(CKS_GEN) $(TW_GEN) $(SL_GEN) $(NR_GEN) $(FG_GEN) \
           $(MRI_GEN) $(BA_GEN) $(NF_GEN) pyalign
	cd rust && $(CARGO) fmt --check
	cd editor && $(CARGO) fmt --check
	cd ccsds/rust && $(CARGO) fmt --check
	cd rust/tcsxtce-parse-python && $(CARGO) fmt --check
	cd rust/tcsxtce-python && $(CARGO) fmt --check
	for d in $(EXAMPLES); do \
	    $(MAKE) -C $$d generate && \
	        (cd $$d/rust && $(CARGO) fmt --check) || exit 1; \
	done
	cd python && ../$(PYALIGN) --check $(PY_FILES)

# The documents as HTML: docs/ and the examples' READMEs. Committed beside
# their sources and served by GitHub Pages, so remade before a commit that
# changes one, and left alone by clean.
.PHONY: html
html: index.html README-pypi.html CONTRIBUTING.html
	$(MAKE) -C docs html
	$(MAKE) -C examples html
	$(MAKE) -C ccsds html
	$(MAKE) -C python html
	$(MAKE) -C ccsds/python html
	$(MAKE) -C rust/tcsxtce-parse html

# The program documentation, as HTML, made from the comments in the code
# into DOC_DIR, which the design documents' Embedded Documentation
# sections link: rustdoc's of every Rust crate, a tree for each
# workspace, whose search finds its crates (DOC_DIR/rust for rust/'s,
# then rust-editor, rust-ccsds and one for each Python bridge, whose
# libraries are both named _native); Doxygen's of the C and C++ headers,
# in DOC_DIR/c/html; and pydoc's of the Python packages, in
# DOC_DIR/python. Only public items are documented, and no generated
# code. Made, never committed: the pages change with every change to the
# code. A warning from any of the tools fails it: rustdoc's -D warnings,
# Doxygen's WARN_AS_ERROR (cpp/Doxyfile) and pydoc-pages.py's own check.
DOC_DIR   := $(CURDIR)/docs/api
RUSTDOC   := RUSTDOCFLAGS="$$RUSTDOCFLAGS -D warnings" \
             $(CARGO) doc --no-deps --lib

# Makes a workspace's crates' pages in its own target directory, so that
# it reuses what building the workspace compiled, and copies only the
# pages to DOC_DIR.
#   $(1)  the workspace's directory
#   $(2)  the tree in DOC_DIR its pages go to
#   $(3)  more arguments for cargo doc
define rustdoc_tree
	rm -rf $(1)/target/doc $(DOC_DIR)/$(2)
	cd $(1) && $(RUSTDOC) --target-dir target $(3)
	mkdir -p $(DOC_DIR)
	cp -R $(1)/target/doc $(DOC_DIR)/$(2)
endef

.PHONY: embedded-docs
embedded-docs: embedded-docs-rust embedded-docs-c embedded-docs-python

.PHONY: embedded-docs-rust
embedded-docs-rust:
	$(call rustdoc_tree,rust,rust,--workspace)
	$(call rustdoc_tree,editor,rust-editor)
	$(MAKE) -C ccsds embedded-docs DOC_DIR=$(DOC_DIR)
	$(call rustdoc_tree,rust/tcsxtce-python,rust-tcsxtce-python)
	$(call rustdoc_tree,rust/tcsxtce-parse-python,rust-tcsxtce-parse-python)

.PHONY: embedded-docs-c
embedded-docs-c:
	$(MAKE) -C cpp embedded-docs DOC_DIR=$(DOC_DIR)

# The pages of tcsxtce and tcsxtce_parse document their extension modules
# too, so python builds them first.
.PHONY: embedded-docs-python
embedded-docs-python: python
	$(MAKE) -C python embedded-docs DOC_DIR=$(DOC_DIR)
	$(MAKE) -C ccsds/python embedded-docs DOC_DIR=$(DOC_DIR)

# Fail where a documentation tool warns, making the pages of make
# embedded-docs into DOC_CHECK_DIR rather than DOC_DIR: by default a
# directory under target/, which git ignores, made again by each run.
# pydoc_pages_test.py checks first that pydoc-pages.py fails as it should.
DOC_CHECK_DIR ?= $(CURDIR)/target/doc-check

.PHONY: doc-check
doc-check:
	$(PYTHON) -I tests/pydoc_pages_test.py
	$(MAKE) embedded-docs DOC_DIR="$(DOC_CHECK_DIR)"

# The top page, made from README.md: what the project's site gives at its
# top, which GitHub Pages serves from this directory.
index.html: README.md
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--include-in-header=$(PANDOC_HEAD) \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle=tcs-xtce README.md -o index.html

# The tcsxtce-parse distribution's PyPI page, README-pypi.md, as HTML,
# reachable from the top page as the other package pages are.
README-pypi.html: README-pypi.md
	pandoc --standalone --metadata pagetitle="tcsxtce-parse on PyPI" \
		--include-in-header=$(PANDOC_HEAD) \
		README-pypi.md -o README-pypi.html

# How to contribute, CONTRIBUTING.md, as HTML, for the pages that link it.
CONTRIBUTING.html: CONTRIBUTING.md
	pandoc --standalone --metadata pagetitle="Contributing to tcs-xtce" \
		--include-in-header=$(PANDOC_HEAD) \
		CONTRIBUTING.md -o CONTRIBUTING.html

# The directories whose make builds the committed pages.
HTML_DIRS := . docs examples ccsds python ccsds/python rust/tcsxtce-parse

# Fail where a committed page is behind its source, naming it, having made
# every page again in place: tcs-helpers' html-pages check.
.PHONY: html-check
html-check: tcs-helpers
	"$(TCS_HELPERS)/bin/html-pages" check $(HTML_DIRS)

# Fail where operational code -- code that runs aboard a vehicle or in a
# mission operations center, whose name has a letter straight after tcs --
# is built from or imports code with a non-operational name, a hyphen or an
# underscore after tcs: tcsxtce may be built from nothing of tcs-xtce's.
# Fail too where categories.toml leaves a directory out of every category,
# or disagrees with a name. The rules, and the check, are tcs-helpers'
# operational-names, which every TCS project runs; its README says more.
.PHONY: operational-names
operational-names: tcs-helpers
	"$(TCS_HELPERS)/bin/operational-names" \
		--manifest rust/Cargo.toml \
		--manifest ccsds/rust/Cargo.toml \
		--manifest editor/Cargo.toml \
		--manifest rust/tcsxtce-python/Cargo.toml \
		--manifest rust/tcsxtce-parse-python/Cargo.toml \
		--pyproject pyproject.toml \
		--pyproject ccsds/python/pyproject.toml

# Fail where a TCS deliverable this is built from -- a crate on crates.io
# or a Python distribution -- is at another version than the release
# set's, or taken from a checkout of another project rather than from
# crates.io. The set, and the check, are tcs-helpers' release-set: see
# "The release set" in its README.
.PHONY: release-set
release-set: tcs-helpers
	"$(TCS_HELPERS)/bin/release-set"

# Have git run tcs-helpers' pre-commit hook in this checkout, which remakes
# the page of each document a commit changes and adds it to the commit.
.PHONY: hooks
hooks: tcs-helpers
	git config core.hooksPath "$(TCS_HELPERS)/githooks"

# What make does of make hooks: the same where the tcs-helpers checkout is
# there and new enough, and only a note where it is not, so that building
# never needs it.
.PHONY: hooks-if-there
hooks-if-there:
	@if "$(TCS_HELPERS)/bin/tcs-helpers" --require \
	        $(TCS_HELPERS_REQUIRED) > /dev/null 2>&1; then \
	    git config core.hooksPath "$(TCS_HELPERS)/githooks"; \
	else \
	    echo "note: no tcs-helpers $(TCS_HELPERS_REQUIRED) at" \
	        "$(TCS_HELPERS), so no pre-commit hook: see make hooks"; \
	fi

# Installing, and the .deb and .rpm packages, as tcslog, tcslog-tools and
# tcspecial do them.
#
# The version is the tcsxtce-parse Python distribution's, in
# pyproject.toml, which rust/Cargo.toml and rust/tcsxtce-parse/Cargo.toml
# keep in step by hand; install and python-dist check that they agree.
# tcsccsds has a version of its own, its crate's.
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' pyproject.toml)
RUST_VERSION := $(shell sed -n '1,/^version/s/^version = "\(.*\)"/\1/p' \
                        rust/Cargo.toml)
PARSE_CRATE_VERSION := $(shell sed -n \
                           '1,/^version/s/^version = "\(.*\)"/\1/p' \
                           rust/tcsxtce-parse/Cargo.toml)
CCSDS_VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' \
                         ccsds/python/pyproject.toml)

# Where `make install-files` puts everything: /opt/tcs, the tree the TCS
# packages share under FHS 3.0's /opt/<package>, so that one PATH entry
# and one loader directory serve them all. DESTDIR stages the install
# for packaging. A developer installing somewhere of their own sets
# PREFIX, such as PREFIX=$HOME.
PREFIX  ?= /opt/tcs
DESTDIR ?=
# Whether install-files also writes the hooks outside $(PREFIX) that make an
# installed /opt/tcs usable without being told where it is: the loader's
# directory in /etc/ld.so.conf.d, PATH and PKG_CONFIG_PATH in
# /etc/profile.d, and Python's path in a .pth file. Off unless asked
# for, so that an install touches nothing in /etc or /usr that its
# installer did not mean it to; `make stage` asks, the packages being
# where these belong. Each is named after this package, so no two TCS
# packages own the same file.
HOOKS   ?= 0
# Whether install-files strips what it installs: the shared library and the
# editor of what only a debugger needs (--strip-unneeded) and the static
# library of its debugging information (--strip-debug), which keeps the
# symbol table a link needs. On unless STRIP=0 is given, for an installed
# tree or a package to debug; `make stage`, and so the packages, follow it too.
STRIP   ?= 1
# tcs-helpers, the packaging scripts the TCS projects share: a checkout
# of https://github.com/vomlehn/tcs-helpers, beside this one unless
# TCS_HELPERS names another, used where it is rather than installed.
# Installing and packaging check it first: see the tcs-helpers target.
TCS_HELPERS ?= $(abspath $(CURDIR)/../tcs-helpers)
TCS_HELPERS_REQUIRED := 0.20.0
# The head pandoc includes in each page it makes, which tcs-helpers
# shares among the projects: table cells top-aligned.
PANDOC_HEAD = $(TCS_HELPERS)/pages/pandoc-head.html
BINDIR  := $(DESTDIR)$(PREFIX)/bin
SBINDIR := $(DESTDIR)$(PREFIX)/sbin
CHECKDIR := $(DESTDIR)$(PREFIX)/libexec/check
INCDIR  := $(DESTDIR)$(PREFIX)/include
LIBDIR  := $(DESTDIR)$(PREFIX)/lib
PCDIR   := $(LIBDIR)/pkgconfig
DOCDIR  := $(DESTDIR)$(PREFIX)/share/doc/tcs-xtce
RT_DOCDIR := $(DESTDIR)$(PREFIX)/share/doc/tcsxtce
EXDIR   := $(DESTDIR)$(PREFIX)/share/examples/tcs-xtce
# Where the Python packages go: the same directory for every Python 3, so
# the path has no minor version in it to go stale when Python is upgraded.
# Python does not search it unless told to, by PYTHONPATH or by the .pth
# file HOOKS=1 installs.
PYDIR   ?= $(PREFIX)/lib/python3/site-packages
# What install puts there besides the libraries and the Python. The
# examples are their sources as git has them, without what building them
# leaves behind; their Makefiles expect to be in the repository, so the
# installed copies are to read and to build by hand.
DOCS    := README.md CONTRIBUTING.md LICENSE-APACHE LICENSE-MIT \
           docs/manual.html docs/tcs-xtce.html docs/tcs-xtcee.html \
           docs/design.html docs/tcs-xtce-design.html \
           docs/tcs-xtcee-design.html docs/tcs-xtcee-change.svg \
           docs/xtce-issues.html docs/xtce-implementation-issues.html \
           docs/xtce-extensions.html docs/xtce-version-differences.html \
           docs/getting-started.html \
           docs/troubleshooting.html
# The editor manual's screenshots, which it finds in shots/ beside it.
SHOTS   := $(wildcard docs/shots/*.png)
# The editor is the one command built rather than copied; `make editor`
# builds it.
EDITOR_BIN := $(call release_dir,editor)/tcs-xtcee
COMMANDS := $(RUST_BINS) $(EDITOR_BIN)
# The headers go straight into include, each named with its library's
# prefix, tcsxtce or tcsccsds, so that none can be mistaken for another
# library's: all are operational.
HEADERS := $(sort $(wildcard cpp/include/*.h ccsds/include/*.h))
# The two packages, since a package with operational code holds nothing
# else: tcsxtce, the operational code -- the packet runtime and
# libtcsxtce-parse, which reads XTCE, computes digests and is the
# run-time codec, as libraries and a header for C and C++, the packet
# runtime's Python package, the Python package tcsxtce_parse, which does
# for Python what libtcsxtce-parse does for C and C++, and tcsccsds's
# time codes -- and tcs-xtce, the software tools and the examples. Each
# is installed by its install-<package>.
PACKAGES := tcsxtce tcs-xtce
RT_HEADERS := $(HEADERS)
# The libraries for C and C++ that tcsxtce.h declares, which cpp/Makefile
# builds: libtcsxtce, the packet runtime, from rust/tcsxtce-c, and
# libtcsxtce-parse, from rust/tcsxtce-parse-c, which carries libtcsxtce's
# functions too.
RT_LIBS := cpp/build/libtcsxtce.a cpp/build/libtcsxtce.so \
           cpp/build/libtcsxtce-parse.a cpp/build/libtcsxtce-parse.so
# Each shared library is installed under its soname, lib<name>.so.<ABI>,
# the ABI version being the one its crate's abi-version gives the soname
# (rust/cdylib-soname.rs says when it is raised), with lib<name>.so, the
# name a program is linked with, a link to it.
RT_SONAMES := libtcsxtce.so.$(shell cat rust/tcsxtce-c/abi-version) \
	libtcsxtce-parse.so.$(shell cat rust/tcsxtce-parse-c/abi-version)

# Built when missing, or when an ABI version, and so a soname, has
# changed, so that installing as root builds nothing that make cpp has
# built.
$(RT_LIBS) &: rust/tcsxtce-c/abi-version rust/tcsxtce-parse-c/abi-version
	$(MAKE) -C cpp libs
# The hooks HOOKS=1 installs name /opt/tcs, so they are refused with any
# other PREFIX rather than installed pointing at the wrong tree.
ifeq ($(HOOKS),1)
ifneq ($(PREFIX),/opt/tcs)
$(error HOOKS=1 installs files that name /opt/tcs; give PREFIX=/opt/tcs \
	or leave HOOKS unset)
endif
endif

# The hooks HOOKS=1 installs, outside $(PREFIX): tcs-xtce's profile
# script, which puts its programs on PATH, and tcsxtce's, which holds the
# shared libraries and the Python packages: the loader's path to the
# libraries, the profile script with the pkg-config files' directory, and
# the .pth file, which goes where Debian's python3 looks; `make rpm` moves
# it to where the RPM's Python looks.
PROFILE := $(DESTDIR)/etc/profile.d/tcs-xtce.sh
RT_LDCONF := $(DESTDIR)/etc/ld.so.conf.d/tcsxtce.conf
RT_PROFILE := $(DESTDIR)/etc/profile.d/tcsxtce.sh
RT_PTH  := $(DESTDIR)/usr/lib/python3/dist-packages/tcsxtce.pth

# Installs one Python package with pip, so that it has the metadata pip
# and importlib.metadata read, from a copy of its sources made for the
# purpose: setuptools builds in the directory it is given, and a build left
# in the source tree by `sudo make install-files` would be root's.
# --no-index keeps it off the network, and --target puts it in $(PYDIR)
# whatever Python the build machine has. pip --target writes the console scripts
# into $(PYDIR)/bin, with the build machine's interpreter in them and no
# way to find the package, so they are removed, bin/ having its own; so is
# the direct_url.json naming the copy, which is gone by then. Called with
# the distribution's name and version, then the files to copy.
define pyinstall
	set -e; \
	tmp=$$(mktemp -d -t tcs-xtce-py.XXXXXXXXXX); \
	trap 'rm -rf "$$tmp"' EXIT; \
	cp -R $(3) $$tmp/; \
	find $$tmp -name __pycache__ -type d -prune -exec rm -rf {} +; \
	$(call pip_target,$(1),$(2),$$tmp)
endef

# Installs a distribution, a directory of its sources or its wheel, into
# $(DESTDIR)$(PYDIR) with pip, as pyinstall says. Called with the
# distribution's name and version, then what to install.
define pip_target
	$(PYTHON) -m pip install --quiet --no-deps --no-build-isolation \
		--no-index --no-cache-dir --no-compile --upgrade \
		--root-user-action=ignore \
		--target $(DESTDIR)$(PYDIR) $(3); \
	dist=$(DESTDIR)$(PYDIR)/$(1)-$(2).dist-info; \
	rm -f $$dist/direct_url.json; \
	sed -i -e '/^$(1)-[^/]*\.dist-info\/direct_url\.json,/d' \
		-e '/^\.\.\/\.\.\/bin\//d' $$dist/RECORD; \
	rm -rf $(DESTDIR)$(PYDIR)/bin
endef

# Stop, saying what to do, unless the tcs-helpers checkout is there and
# at least TCS_HELPERS_REQUIRED.
.PHONY: tcs-helpers
tcs-helpers:
	@if [ ! -x "$(TCS_HELPERS)/bin/tcs-helpers" ]; then \
	    echo "No tcs-helpers checkout at $(TCS_HELPERS): clone" \
	        "https://github.com/vomlehn/tcs-helpers beside this" \
	        "repository, or set TCS_HELPERS to where it is." >&2; \
	    exit 1; \
	fi
	@"$(TCS_HELPERS)/bin/tcs-helpers" --require $(TCS_HELPERS_REQUIRED)

# A clippy lint is a warning like any other, so none may stand: every
# crate here, the workspace and those built apart from it, with its tests,
# examples and benches.  Where one can't be fixed, the code allows it
# beside a comment saying why.
.PHONY: clippy
clippy: $(RUST_GEN) $(C_GEN) $(PYO3_GEN)
	cd rust && $(CARGO) clippy --release --workspace --all-targets \
		-- -D warnings
	for d in rust/tcsxtce-python rust/tcsxtce-parse-python ccsds/rust; do \
		(cd $$d && $(CARGO) clippy --release --all-targets \
			-- -D warnings) || exit 1; \
	done

# Fail where the Rust this would be built with is not the newest stable:
# see "The newest stable Rust" in tcs-helpers' README. rust-toolchain.toml
# keeps the build on the stable channel; this notices a newer release.
.PHONY: rust-current
rust-current: tcs-helpers
	"$(TCS_HELPERS)/bin/rust-current"

# Install the tools building, testing, checking, documenting and packaging
# this project need, with the system's own package manager, under sudo:
# see bin/install-tools, which a container can run as root too. DRY_RUN=1
# shows the commands and runs none; PACKAGING=0 leaves out what only make
# packages and make lint-packages need.
.PHONY: install-tools
install-tools:
	TCS_HELPERS=$(TCS_HELPERS) bin/install-tools \
		$(if $(filter 1,$(DRY_RUN)),--dry-run) \
		$(if $(filter 0,$(PACKAGING)),--no-packaging)

# Copy everything into place under $(DESTDIR)$(PREFIX): what `make
# install` once did, kept for development and for `make stage`, which
# cuts the packages from it; `make install` installs the packages.
# install-tcsxtce and install-tcs-xtce each install one of PACKAGES, and
# are the whole account of which file is in which.
.PHONY: install-files
install-files: $(addprefix install-,$(PACKAGES))

# The operational code: the tcsxtce header, libtcsxtce and
# libtcsxtce-parse (each static and shared), the packet runtime's Python
# package, the Python package tcsxtce_parse, which reads XTCE, tcsccsds's
# header and Python package, their pkg-config files and a README. Each
# Python package is a distribution of its own, installed with pip:
# tcsxtce and tcsxtce_parse from the wheels make wheel builds, extension
# modules and all, and tcsccsds from a copy of its sources, the license
# files given as the repository's, which the links beside its
# pyproject.toml name, since a link would not survive the copy.
# THIRD-PARTY-NOTICES lists the crates compiled into the libraries, from
# rust/, and into the extension modules, from the two Python bridges'
# workspaces.
.PHONY: install-tcsxtce
install-tcsxtce: $(PY_GEN) $(RT_LIBS) $(INSTALLED_WHEEL) tcs-helpers
	@[ "$(VERSION)" = "$(PARSE_CRATE_VERSION)" ] || { \
	    echo "pyproject.toml is $(VERSION) and" \
	        "rust/tcsxtce-parse/Cargo.toml $(PARSE_CRATE_VERSION); make" \
	        "them agree" >&2; \
	    exit 1; \
	}
	@echo "Installing tcsxtce $(VERSION) to $(DESTDIR)$(PREFIX)..."
	install -D -m 644 -t $(INCDIR) $(RT_HEADERS)
	install -D -m 644 -t $(LIBDIR) $(filter %.a,$(RT_LIBS))
	for so in $(RT_SONAMES); do \
	    l=$${so%.so.*}; \
	    install -m 644 cpp/build/$$l.so $(LIBDIR)/$$so && \
	    ln -sf $$so $(LIBDIR)/$$l.so || exit 1; \
	done
	if [ "$(STRIP)" = 1 ]; then \
	    for so in $(RT_SONAMES); do \
	        strip --strip-debug $(LIBDIR)/$${so%.so.*}.a && \
	        strip --strip-unneeded $(LIBDIR)/$$so || exit 1; \
	    done; \
	fi
	install -d $(PCDIR)
	for pc in tcsxtce tcsxtce-parse; do \
	    sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(VERSION)|' \
		packaging/$$pc.pc.in > $(PCDIR)/$$pc.pc || exit 1; \
	done
	sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(CCSDS_VERSION)|' \
		packaging/tcsccsds.pc.in > $(PCDIR)/tcsccsds.pc
	chmod 644 $(PCDIR)/tcsxtce.pc $(PCDIR)/tcsxtce-parse.pc \
		$(PCDIR)/tcsccsds.pc
	install -d $(DESTDIR)$(PYDIR)
	set -e; $(call pip_target,tcsxtce,$(RT_PY_VERSION),$(RT_WHEEL))
	set -e; $(call pip_target,tcsxtce_parse,$(VERSION),$(PARSE_WHEEL))
	$(call pyinstall,tcsccsds,$(CCSDS_VERSION), \
		ccsds/python/pyproject.toml ccsds/python/README-pypi.md \
		LICENSE-APACHE LICENSE-MIT ccsds/python/tcsccsds)
	install -D -m 644 -t $(RT_DOCDIR) README.md LICENSE-APACHE \
		LICENSE-MIT
	$(THIRD_PARTY_NOTICES) rust $(RT_DOCDIR)/THIRD-PARTY-NOTICES \
		tcsxtce tcsxtce-c tcsxtce-parse-c \
		--also rust/tcsxtce-python --also rust/tcsxtce-parse-python
	if [ "$(HOOKS)" = 1 ]; then \
	    install -D -m 644 packaging/hooks/tcsxtce.conf $(RT_LDCONF); \
	    install -D -m 644 packaging/hooks/tcsxtce.sh $(RT_PROFILE); \
	    install -D -m 644 packaging/hooks/tcsxtce.pth $(RT_PTH); \
	fi

# The software tools. What is copied is the three commands, and in
# sbin tcs-xtce-links, which links them into /usr/local/bin, in
# libexec/check tcs-xtce, the installation check made from tcs-helpers'
# template and packaging/check/tcs-xtce.sh, and the documents and
# examples. The Rust crates are not installed, a Rust
# program taking them through cargo. The HTML is
# installed as committed, not remade, so that installing needs no
# rst2html; `make html` before a commit keeps it current. An example that
# starts with "#!" is a script to run, so it is installed executable and
# the rest are not. THIRD-PARTY-NOTICES, which tcs-helpers'
# third-party-notices.py writes, lists the crates compiled into the three
# programs, tcs-xtcee from editor/ and tcs-xtce and xtce-digest from
# rust/'s tcs-xtce, with the license notices each requires to go with
# every copy.
.PHONY: install-tcs-xtce
install-tcs-xtce: $(INSTALLED_EDITOR) $(INSTALLED_COMMANDS) tcs-helpers
	@[ "$(VERSION)" = "$(RUST_VERSION)" ] || { \
	    echo "pyproject.toml is $(VERSION) and rust/Cargo.toml" \
	        "$(RUST_VERSION); make them agree" >&2; \
	    exit 1; \
	}
	@echo "Installing tcs-xtce $(VERSION) to $(DESTDIR)$(PREFIX)..."
	install -D -m 755 -t $(BINDIR) $(COMMANDS)
	install -d $(SBINDIR)
	sed -e 's|@PACKAGE@|tcs-xtce|g' -e 's|@PREFIX@|$(PREFIX)|g' \
		-e 's|@PROGRAMS@|$(notdir $(COMMANDS))|g' \
		$(TCS_HELPERS)/packaging/links.sh.in > $(SBINDIR)/tcs-xtce-links
	chmod 755 $(SBINDIR)/tcs-xtce-links
	$(MAKE_CHECK) tcs-xtce $(PREFIX) "$(notdir $(COMMANDS))" \
		packaging/check/tcs-xtce.sh $(CHECKDIR)/tcs-xtce
	if [ "$(STRIP)" = 1 ]; then \
	    for b in $(notdir $(COMMANDS)); do \
	        strip --strip-unneeded $(BINDIR)/$$b || exit 1; \
	    done; \
	fi
	install -D -m 644 -t $(DOCDIR) $(DOCS)
	install -D -m 644 -t $(DOCDIR)/shots $(SHOTS)
	$(THIRD_PARTY_NOTICES) editor $(DOCDIR)/THIRD-PARTY-NOTICES tcs-xtce \
		--also rust tcs-xtce
	files=$$(git ls-files examples) && [ -n "$$files" ] || { \
	    echo "install takes the examples from git, so run it in a" \
	        "clone of the repository" >&2; \
	    exit 1; \
	}; \
	for f in $$files; do \
	    mode=644; \
	    [ "$$(head -c 2 $$f)" != '#!' ] || mode=755; \
	    install -D -m $$mode $$f $(EXDIR)/$${f#examples/} || exit 1; \
	done
	if [ "$(HOOKS)" = 1 ]; then \
	    install -D -m 644 packaging/hooks/tcs-xtce.sh $(PROFILE); \
	fi
	@echo "[OK] Installed under $(DESTDIR)$(PREFIX)"
	@echo "     Run $(PREFIX)/bin/tcs-xtce"

# Removes what install-files put there, honouring the same variables,
# HOOKS included. Nothing else in those directories is touched. The links `make
# links` made in LINKDIR go first, while tcs-xtce-links is there to remove
# them; that it cannot, because they or LINKDIR are not there, is no reason
# not to uninstall.
.PHONY: uninstall-files
uninstall-files:
	@echo "Removing tcs-xtce from $(DESTDIR)$(PREFIX)..."
	-$(SBINDIR)/tcs-xtce-links --remove --dir $(LINKDIR)
	rm -f $(addprefix $(BINDIR)/,$(notdir $(COMMANDS))) \
		$(SBINDIR)/tcs-xtce-links $(CHECKDIR)/tcs-xtce
	rm -f $(addprefix $(INCDIR)/,$(notdir $(HEADERS)))
	rm -f $(LIBDIR)/libtcsxtce.a $(LIBDIR)/libtcsxtce.so \
		$(LIBDIR)/libtcsxtce-parse.a $(LIBDIR)/libtcsxtce-parse.so \
		$(addprefix $(LIBDIR)/,$(RT_SONAMES)) \
		$(PCDIR)/tcsxtce.pc $(PCDIR)/tcsxtce-parse.pc \
		$(PCDIR)/tcsccsds.pc
	rm -rf $(DESTDIR)$(PYDIR)/tcsxtce \
		$(DESTDIR)$(PYDIR)/tcsxtce-$(RT_PY_VERSION).dist-info \
		$(DESTDIR)$(PYDIR)/tcsxtce_parse \
		$(DESTDIR)$(PYDIR)/tcsxtce_parse-$(VERSION).dist-info \
		$(DESTDIR)$(PYDIR)/tcsccsds \
		$(DESTDIR)$(PYDIR)/tcsccsds-$(CCSDS_VERSION).dist-info
	rm -rf $(DOCDIR) $(RT_DOCDIR) $(EXDIR)
	if [ "$(HOOKS)" = 1 ]; then \
	    rm -f $(PROFILE) $(RT_LDCONF) $(RT_PROFILE) $(RT_PTH); \
	fi
	@echo "[OK] Uninstalled from $(DESTDIR)$(PREFIX)"

# Where `make links` links the installed programs, and from where
# uninstall-files removes them: see tcs-helpers' packaging.mk.
LINKDIR ?= /usr/local/bin

# The packaging targets -- install, uninstall, stage, deb, rpm, packages,
# lint-packages, links, unlinks and publish-release -- are tcs-helpers'
# packaging.mk's, shared by the TCS projects; see it for what each does.
# This repository has two packages, PACKAGES, each staged by its own
# install-<package> and built from packaging/deb/<package> and
# packaging/rpm/<package>.spec, which are also given tcsccsds's version
# and tcsxtce's Python package's. Without a tcs-helpers checkout new
# enough to have install-packages.sh, which came with the install target
# in 0.4.0, there is nothing to include that has every target here, and
# the targets stop as the tcs-helpers target says.
STAGE_TARGET = install-$$package
# Its programs with windows are built with Slint, whose royalty-free
# license asks for its badge where they are downloaded: make
# publish-release adds it to the notes of every release (see tcs-helpers'
# README).
RELEASE_ATTRIBUTION := slint
RPM_DEFINES  = --define "tcsccsds_version $(CCSDS_VERSION)" \
               --define "tcsxtce_py_version $(RT_PY_VERSION)"
ifneq ($(wildcard $(TCS_HELPERS)/packaging/install-packages.sh),)
include $(TCS_HELPERS)/packaging/packaging.mk
else
.PHONY: install
install: tcs-helpers
.PHONY: uninstall
uninstall: tcs-helpers
.PHONY: stage
stage: tcs-helpers
.PHONY: deb
deb: tcs-helpers
.PHONY: rpm
rpm: tcs-helpers
.PHONY: packages
packages: tcs-helpers
.PHONY: portable-packages
portable-packages: tcs-helpers
.PHONY: lint-packages
lint-packages: tcs-helpers
.PHONY: links
links: tcs-helpers
.PHONY: unlinks
unlinks: tcs-helpers
.PHONY: check-stage
check-stage: tcs-helpers
.PHONY: check-installed
check-installed: tcs-helpers
.PHONY: publish-release
publish-release: tcs-helpers
endif

.PHONY: clean
clean:
	cd rust && $(CARGO) clean
	cd editor && $(CARGO) clean
	cd rust/tcsxtce-parse-python && $(CARGO) clean
	cd rust/tcsxtce-python && $(CARGO) clean
	rm -f $(NATIVE) $(RT_NATIVE)
	$(MAKE) -C cpp clean
	$(MAKE) -C ccsds clean
	for d in $(EXAMPLES); do $(MAKE) -C $$d clean; done
	$(MAKE) -C references clean
	find python -name __pycache__ -type d -prune -exec rm -rf {} +
	rm -rf dist build python/tcsxtce_parse.egg-info
	rm -rf $(DOC_DIR)

.PHONY: distclean
distclean: clean
	$(MAKE) -C references distclean
