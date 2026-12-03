# Top-level build for the XTCE serialization libraries.
#
#   make                 fetch references (if missing), generate, build, test,
#                        and set up the pre-commit hook (see make hooks)
#   make references      pull the latest XTCE documents into references/
#   make generate        regenerate the Rust, C/C++ and Python bindings
#   make samples         regenerate the schema-covering test documents
#   make packets         regenerate the demo mission's packet codecs
#   make rust|cpp|python build one library
#   make test            run every language's tests, the cross-language
#                        checks (packets and digests), the line-width
#                        check and the naming check
#   make bnum-check      check tcsxtce.h's xtce_bn_ functions against the bnum
#                        crate
#   make ccsds-check     check tcsccsds's time codes in every language
#   make line-width      check that no line of code is wider than 80 columns
#   make html            remake the HTML pages of docs/ and the examples
#   make html-check      fail where a committed page is behind its source
#   make operational-names  fail where operational code is built from
#                        code with a non-operational name, or a directory
#                        is in no category of categories.toml
#   make hooks           have git run tcs-helpers' pre-commit hook, which
#                        remakes the page of each document a commit changes
#                        and adds it to the commit
#   make samples-check   check tcs-xtce against public XTCE documents
#                        (downloads them)
#   make examples        build and run every example in examples/
#   make model-check     compare the Rust model, being ported from the
#                        Python compiler, with the Python's
#   make binding-check   compare the Rust binding generator's output with
#                        the Python one's, before and after layout
#   make parser-check    compare the Rust parser's command line, and the
#                        code it writes, with the Python's
#   make format-check    compare tcs-xtce-format, the Rust port of the
#                        generators' formatters, with the Python's
#   make fmt             format Rust and Python code;  make fmt-check
#                        verify it
#   make python-dist     build the Python distributions' wheels and sdists
#                        into dist/, check them with twine, and try them
#   make python-versions try them on each Python from 3.10 to 3.14, in
#                        containers (needs podman)
#   make wheel           build tcs-xtce's wheel into build/wheel, which
#                        installing and the packages take tcs_xtce from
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
GEN     := $(PYTHON) -m tcs_xtce.binding --xsd ../$(XSD)
GEN_SRC := $(wildcard python/tcs_xtce/binding/*.py)

RUST_GEN := rust/tcsxtce-parse/src/generated.rs
CPP_GEN  := cpp/include/tcs-xtce-generated.hpp cpp/src/generated.cpp
PY_GEN   := python/tcs_xtce/generated.py
# The Rust that converts the XML binding between Rust and Python, for the
# extension module tcs_xtce._native, which reads and writes XTCE for the
# Python package; make builds the module in place, where tcs_xtce finds it.
PYO3_GEN := rust/tcs-xtce-python/src/generated.rs
NATIVE   := python/tcs_xtce/_native.abi3.so
NATIVE_LIB := lib_native.$(if $(filter Darwin,$(shell uname -s)),dylib,so)
# The extension module tcsxtce._native, the packet runtime for Python:
# the tcsxtce crate, through rust/tcsxtce-python, built in place, where
# tcsxtce finds it. Everything that imports tcsxtce, or tcs_xtce, which
# imports it, needs it first: the generators too.
RT_NATIVE := python/tcsxtce/_native.abi3.so
SAMPLES  := tests/samples/COVERAGE.txt

RUST_TOOL := rust/target/release/examples/xtce_roundtrip
CPP_TOOL  := cpp/build/xtce_roundtrip

# Packet codecs generated from a mission's XTCE document by tcs-xtce; the demo
# mission exercises them in every language.
MISSION  := tests/mission/demo.xtce
PKT      := $(PYTHON) -m tcs_xtce ../$(MISSION) --source-name $(MISSION)
# tcs-xtce also uses tcs_xtce.binding, which formats and wraps what it
# writes.
PKT_SRC  := $(wildcard python/tcs_xtce/compiler/*.py \
                      python/tcs_xtce/__main__.py \
                      python/tcs_xtce/binding/*.py)
PKT_RUST := rust/tests/mission/demo.rs rust/tests/mission/demo_fixed.rs
PKT_CPP  := cpp/tests/mission/demo.h
PKT_PY   := python/tests/mission/demo.py
PKT_GEN  := $(PKT_RUST) $(PKT_CPP) $(PKT_PY)
RUST_PKT_TOOL := rust/target/release/examples/packet_tool
RUST_FIXED_PKT_TOOL := rust/target/release/examples/packet_tool_fixed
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
generate: $(RUST_GEN) $(CPP_GEN) $(PY_GEN) $(PYO3_GEN) $(SAMPLES) $(PKT_GEN)

# The binding generator, rust/tcs-xtce-binding, which needs nothing
# generated to be built.
BINDING     := rust/target/release/tcs-xtce-binding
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

$(CPP_GEN) &: $(XSD) $(GEN_SRC) $(RT_NATIVE)
	cd python && $(GEN) --cpp-header ../cpp/include/tcs-xtce-generated.hpp \
		--cpp-source ../cpp/src/generated.cpp
	@touch $(CPP_GEN)

$(PY_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --python $@

$(PYO3_GEN): $(XSD) $(BINDING)
	$(RS_GEN) --pyo3 $@
	@touch $@

# Built by cargo, as maturin builds it for the wheels, and copied where
# Python looks for it: a shared library is .so to Python on Linux and
# macOS alike.
$(NATIVE): $(PYO3_GEN) $(RUST_GEN) $(wildcard rust/tcs-xtce-python/src/*.rs \
           rust/tcs-xtce-python/Cargo.toml rust/tcsxtce/src/*.rs \
           rust/tcsxtce-parse/src/*.rs rust/tcsxtce-parse/src/*/*.rs)
	cd rust/tcs-xtce-python && $(CARGO) build --release
	cp rust/tcs-xtce-python/target/release/$(NATIVE_LIB) $@
	@touch $@

# Built by cargo, as maturin builds it for the wheels, and copied where
# Python looks for it, as $(NATIVE) is.
$(RT_NATIVE): $(wildcard rust/tcsxtce-python/src/*.rs \
              rust/tcsxtce-python/Cargo.toml rust/tcsxtce/src/*.rs \
              rust/tcsxtce/src/flat/*.rs)
	cd rust/tcsxtce-python && $(CARGO) build --release
	cp rust/tcsxtce-python/target/release/$(NATIVE_LIB) $@
	@touch $@

$(SAMPLES): $(XSD) $(BINDING)
	$(RS_GEN) --sample tests/samples
	@touch $@

.PHONY: samples
samples: $(SAMPLES)

# tcs-xtce reads the mission with the generated Python binding, through the
# extension module, and writes one language per run.
$(PKT_GEN) &: $(MISSION) $(PKT_SRC) $(PY_GEN) $(NATIVE) $(RT_NATIVE)
	cd python && $(PKT) ../rust/tests/mission/demo.rs --lang rust
	cd python && $(PKT) ../rust/tests/mission/demo_fixed.rs --lang rust \
		--dynamic-allocations false
	cd python && $(PKT) ../$(PKT_CPP) --lang c
	cd python && $(PKT) ../$(PKT_PY) --lang python
	@touch $(PKT_GEN)

.PHONY: packets
packets: $(PKT_GEN)

# Rust formatting is checked on every build so unformatted code is caught as
# soon as it is added.
.PHONY: rust
rust: $(RUST_GEN) $(PKT_RUST) fmt-check
	cd rust && $(CARGO) build --release --workspace --all-targets

.PHONY: cpp
cpp: $(CPP_GEN) $(PKT_CPP)
	$(MAKE) -C cpp

.PHONY: python
python: $(PY_GEN) $(PKT_PY) $(NATIVE) $(RT_NATIVE)
	$(PYTHON) -m compileall -q python/tcsxtce python/tcs_xtce

EXAMPLES := $(patsubst %/Makefile,%,$(wildcard examples/*/Makefile))

.PHONY: test
test: test-rust test-cpp test-c-dynxtce tcsxtce-h-check test-python \
      cross-check packet-check \
      stream-check digest-check float-check bnum-check ccsds-check examples \
      model-check parser-check test-editor line-width doc-headers html-check \
      operational-names rust-current

# Every non-trivial function, hand-written or generated, has a header that
# describes it, its parameters and what it returns.  Last, with line-width,
# for the same reason.
.PHONY: doc-headers
doc-headers:
	$(PYTHON) -I tests/doc_headers.py

# Every line of code, hand-written or generated, fits in 80 columns.  It comes
# last in `test` so that the code the examples generate exists by then.
.PHONY: line-width
line-width:
	$(PYTHON) -I tests/line_width.py

# The packet compiler reads XTCE with the generated Python binding.
# The compiler's tests alone; test-python runs them too.
.PHONY: test-generator
test-generator: $(PY_GEN)
	cd python && $(PYTHON) -m unittest discover -s tests/compiler -t .

.PHONY: test-rust
test-rust: rust $(SAMPLES)
	cd rust && $(CARGO) test --release
	cd rust && $(CARGO) test --release -p tcsxtce
	cd rust && $(CARGO) test --release -p tcsxtce-parse


# The C interface to the run-time codec: rust/tcs-dynxtce-c builds
# libtcs-dynxtce, whose header cbindgen makes from its source.
DYN_C       := rust/tcs-dynxtce-c
DYN_HEADER  := $(DYN_C)/include/tcs-dynxtce.h
DYN_BUILD   := build/dynxtce
CBINDGEN    ?= cbindgen
CC          ?= cc

# Makes the C header again, after the C interface's source changes:
# cbindgen writes it, and doxygen.py puts its comments in Doxygen's form.
.PHONY: c-header
c-header:
	cd $(DYN_C) && $(CBINDGEN) --quiet --config cbindgen.toml \
		--crate tcs-dynxtce-c --output include/tcs-dynxtce.h
	$(PYTHON) -I $(DYN_C)/doxygen.py $(DYN_HEADER)

# Builds libtcs-dynxtce.a and .so into build/dynxtce.
.PHONY: c-dynxtce
c-dynxtce:
	cd rust && $(CARGO) build --release -p tcs-dynxtce-c
	mkdir -p $(DYN_BUILD)
	cp rust/target/release/libtcs_dynxtce_c.a \
		$(DYN_BUILD)/libtcs-dynxtce.a
	cp rust/target/release/libtcs_dynxtce_c.so \
		$(DYN_BUILD)/libtcs-dynxtce.so

# Checks that the header is the one cbindgen makes, then runs the C and
# C++ tests on the demo mission.
.PHONY: test-c-dynxtce
test-c-dynxtce: c-dynxtce
	mkdir -p $(DYN_BUILD)
	cd $(DYN_C) && $(CBINDGEN) --quiet --config cbindgen.toml \
		--crate tcs-dynxtce-c --output ../../$(DYN_BUILD)/check.h
	$(PYTHON) -I $(DYN_C)/doxygen.py $(DYN_BUILD)/check.h
	cmp -s $(DYN_HEADER) $(DYN_BUILD)/check.h || { \
		echo "$(DYN_HEADER) is stale: run make c-header" >&2; \
		exit 1; }
	$(CC) -std=c11 -Wall -Wextra -Werror -O2 -I$(DYN_C)/include \
		$(DYN_C)/tests/c_test.c $(DYN_BUILD)/libtcs-dynxtce.a \
		-lpthread -ldl -lm -o $(DYN_BUILD)/c_test
	$(DYN_BUILD)/c_test tests/mission
	$(CXX) -std=c++20 -Wall -Wextra -Werror -O2 -I$(DYN_C)/include \
		$(DYN_C)/tests/cpp_test.cpp $(DYN_BUILD)/libtcs-dynxtce.a \
		-lpthread -ldl -lm -o $(DYN_BUILD)/cpp_test
	$(DYN_BUILD)/cpp_test tests/mission

# cpp/include/tcsxtce.h, written by hand, against the declarations safer_ffi
# makes of what libtcsxtce, built from rust/tcsxtce-c, exports: the same
# functions with the same types, and the same structs.  See
# tests/tcsxtce_h_check.py.
TCSXTCE_FFI_H := build/tcsxtce-c/ffi.h

.PHONY: tcsxtce-h-check
tcsxtce-h-check:
	mkdir -p $(dir $(TCSXTCE_FFI_H))
	cd rust && $(CARGO) run -q --release -p tcsxtce-c --features headers \
		--example ffi_header -- ../$(TCSXTCE_FFI_H)
	$(PYTHON) -I tests/tcsxtce_h_check.py $(TCSXTCE_FFI_H) \
		cpp/include/tcsxtce.h

# The Rust model, which is being ported from the Python compiler a stage at
# a time, against the Python's, as canonical text, on every mission the
# tests compile: see tests/model_check.py. samples-check does the same for
# the public documents it downloads.
MODEL_DUMP := rust/target/release/examples/model_dump

.PHONY: model-dump
model-dump: $(RUST_GEN)
	cd rust && $(CARGO) build --release -p tcsxtce-parse --examples

.PHONY: model-check
model-check: model-dump $(PY_GEN) $(NATIVE)
	$(PYTHON) -I tests/model_check.py $(MODEL_DUMP)

# The Rust binding generator, rust/tcs-xtce-binding, against the Python
# one it is ported from: both write the same bytes, before layout and
# after. It builds the Rust generator with cargo.
.PHONY: binding-check
binding-check: $(XSD)
	$(PYTHON) -I tests/binding_check.py

# The Rust parser's command line, tcs-xtce, which is being ported from the
# Python's, against the Python's, on every mission the tests compile: their
# exit statuses, messages and what they write, in each mode; see
# tests/parser_check.py. PARSER_CHECK_FLAGS=--placeholder-layout compares
# the generators' code before it is laid out, while tcs-xtce-format is
# placeholders. samples-check does the same for the public documents.
TCS_XTCE_RS := rust/target/release/tcs-xtce
EMIT_RAW    := rust/target/release/examples/emit_raw
PARSER_CHECK_FLAGS ?=

.PHONY: parser-tools
parser-tools: $(RUST_GEN)
	cd rust && $(CARGO) build --release --bin tcs-xtce --example emit_raw

.PHONY: parser-check
parser-check: parser-tools $(PY_GEN) $(NATIVE)
	$(PYTHON) -I tests/parser_check.py $(TCS_XTCE_RS) $(EMIT_RAW) \
		$(PARSER_CHECK_FLAGS)

# tcs-xtce-format, the Rust port of the generators' formatters (wrap,
# rustfmt, pyalign and textwrap), against the Python, on what the
# generators format for every mission the tests compile and for the
# binding, and on every Python file: see tests/format_check.py.
.PHONY: format-check
format-check: $(PY_GEN) $(NATIVE)
	cd rust && $(CARGO) build --release -p tcs-xtce-format --bins --examples
	$(PYTHON) -I tests/format_check.py \
		rust/target/release/examples/format_check $(PYALIGN)

# The XTCE editor, tcs-xtcee.  It carries none of OMG's files, which OMG
# does not allow to be redistributed: it reads each version's schema when
# a document of that version is first opened, from references/ in a
# checkout or else from the user's data directory, where it downloads it
# once the person agrees.  Its tests use the schemas in references/,
# fetched once by address, so that they need no network and ask nothing,
# and they ask the compiler, so they need the Python binding.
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

# The Rust commands, built by cargo; installing as root takes them as they
# were built, as it does the editor.
DIGEST_BIN := rust/target/release/xtce-digest

.PHONY: commands
commands:
	cd rust && $(CARGO) build --release --bin xtce-digest

.PHONY: built-commands
built-commands:
	@[ -x $(DIGEST_BIN) ] || { \
	    echo "$(DIGEST_BIN) is not built: run make commands as yourself," \
	        "then this again" >&2; \
	    exit 1; \
	}

.PHONY: built-editor
built-editor:
	@[ -x $(EDITOR_BIN) ] || { \
	    echo "$(EDITOR_BIN) is not built: run make editor as yourself," \
	        "then this again" >&2; \
	    exit 1; \
	}

# The wheels installing takes tcs_xtce and tcsxtce from, built by maturin
# into build/wheel: the wheels PyPI would have, their Rust extension
# modules included, so that pip, given them, builds nothing. As root they
# are taken as built, as the editor is, and make wheel, as yourself,
# builds them first.
WHEEL_DIR := build/wheel
# Patterns, for the shell to expand: the platform's tag ends the names.
WHEEL      = $(WHEEL_DIR)/tcs_xtce-$(VERSION)-*.whl
RT_WHEEL   = $(WHEEL_DIR)/tcsxtce-$(RT_PY_VERSION)-*.whl
ifeq ($(shell id -u),0)
INSTALLED_WHEEL := built-wheel
else
INSTALLED_WHEEL := wheel
endif

.PHONY: wheel
wheel: $(PY_GEN) $(PYO3_GEN)
	@$(PYTHON) -m maturin --version > /dev/null 2>&1 || { \
	    echo "make wheel builds tcs-xtce and tcsxtce with maturin," \
	        "which is not installed: make install-tools installs it" >&2; \
	    exit 1; \
	}
	rm -f $(WHEEL_DIR)/tcs_xtce-*.whl $(WHEEL_DIR)/tcsxtce-*.whl
	$(PYTHON) -m maturin build --release --quiet --out $(WHEEL_DIR)
	cd python && $(PYTHON) -m maturin build --release --quiet \
		--out ../$(WHEEL_DIR)

.PHONY: built-wheel
built-wheel:
	@ls $(WHEEL) $(RT_WHEEL) > /dev/null 2>&1 || { \
	    echo "$(WHEEL_DIR) lacks the tcs_xtce $(VERSION) or tcsxtce" \
	        "$(RT_PY_VERSION) wheel: run make wheel as yourself, then" \
	        "this again" >&2; \
	    exit 1; \
	}

.PHONY: test-editor
test-editor: $(EDITOR_XSD) $(PY_GEN)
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
	sh tests/stream_check.sh rust/target/release/examples/stream_tool \
		cpp/build/stream_tool cpp/build/stream_tool_cxx

.PHONY: digest-check
digest-check: rust cpp $(RT_NATIVE)
	sh tests/digest_check.sh rust/target/release/examples/digest_tool \
		cpp/build/digest_tool cpp/build/digest_tool_cxx

.PHONY: float-check
float-check: rust cpp $(RT_NATIVE)
	sh tests/float_check.sh rust/target/release/examples/float_tool \
		cpp/build/float_tool cpp/build/float_tool_cxx

.PHONY: bnum-check
bnum-check: rust cpp
	sh tests/bnum_check.sh rust/target/release/examples/bnum_tool \
		cpp/build/bnum_tool cpp/build/bnum_tool_cxx

# The Python distributions, each as a wheel and an sdist in dist/, all
# libraries that install no commands: tcs-xtce, the XML binding and the
# compiler (pyproject.toml); tcsxtce, the packet runtime it depends on
# (python/pyproject.toml); and tcsccsds (ccsds/python/pyproject.toml).
# tcsxtce's and tcsccsds's versions must be their crates'. twine checks
# that PyPI would take them, their pages included, and then they are
# installed in a fresh virtual environment and tried: see
# tests/python_dist_check.sh. tcs-xtce and tcsxtce, whose extension
# modules are Rust, are built by maturin; tcsccsds, which is Python alone,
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
python-dist: $(PY_GEN) $(PYO3_GEN)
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
	    echo "python-dist builds tcs-xtce and tcsxtce with maturin," \
	        "which is not installed: make install-tools installs it" >&2; \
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
	sh tests/python_dist_check.sh dist

# The distributions python-dist built, installed and tried on each Python
# 3.10 to 3.14 in a clean container: see tests/python-versions-check.sh.
# Needs podman, and the network the first time each image is pulled.
.PHONY: python-versions
python-versions:
	@ls dist/tcs_xtce-*.whl > /dev/null 2>&1 || { \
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
samples-check: rust cpp model-dump parser-tools $(PY_GEN) $(NATIVE)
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
	$(PYTHON) -I tests/samples_check.py
	$(PYTHON) -I tests/model_check.py $(MODEL_DUMP) --external
	$(PYTHON) -I tests/parser_check.py $(TCS_XTCE_RS) $(EMIT_RAW) \
		--external $(PARSER_CHECK_FLAGS)

# Each example regenerates its code if needed, builds and runs it in Rust,
# C, C++ and Python, and checks that the outputs match.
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
	for d in $(EXAMPLES); do $(MAKE) -C $$d || exit 1; done

# Hand-written Python in git, laid out by pyalign, tcs-xtce-format's port of
# tcs_xtce.binding.pyalign, as the generated Python is.
PYALIGN := rust/target/release/pyalign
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
	sh tests/ccsds_check.sh ccsds/rust/target/release/examples/time_tool \
		ccsds/build/time_tool ccsds/build/time_tool_cxx

.PHONY: pyalign
pyalign:
	cd rust && $(CARGO) build --release -p tcs-xtce-format --bin pyalign

.PHONY: fmt
fmt: $(NATIVE) pyalign
	cd rust && $(CARGO) fmt
	cd editor && $(CARGO) fmt
	cd ccsds/rust && $(CARGO) fmt
	cd rust/tcs-xtce-python && $(CARGO) fmt
	cd rust/tcsxtce-python && $(CARGO) fmt
	for d in $(EXAMPLES); do \
	    $(MAKE) -C $$d generate && \
	        (cd $$d/rust && $(CARGO) fmt) || exit 1; \
	done
	cd python && ../$(PYALIGN) $(PY_FILES)

# It runs the compiler, through the extension module, to regenerate the
# examples' code, as fmt does.
.PHONY: fmt-check
fmt-check: $(NATIVE) pyalign
	cd rust && $(CARGO) fmt --check
	cd editor && $(CARGO) fmt --check
	cd ccsds/rust && $(CARGO) fmt --check
	cd rust/tcs-xtce-python && $(CARGO) fmt --check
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

# The top page, made from README.md: what the project's site gives at its
# top, which GitHub Pages serves from this directory.
index.html: README.md
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle=tcs-xtce README.md -o index.html

# The tcs-xtce distribution's PyPI page, README-pypi.md, as HTML, reachable
# from the top page as the other package pages are.
README-pypi.html: README-pypi.md
	pandoc --standalone --metadata pagetitle="tcs-xtce on PyPI" \
		README-pypi.md -o README-pypi.html

# How to contribute, CONTRIBUTING.md, as HTML, for the pages that link it.
CONTRIBUTING.html: CONTRIBUTING.md
	pandoc --standalone --metadata pagetitle="Contributing to tcs-xtce" \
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
		--pyproject pyproject.toml \
		--pyproject ccsds/python/pyproject.toml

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
# The version is the Python package's, which rust/Cargo.toml keeps in step
# by hand; install checks that they agree. The shared library's soname
# carries its ABI version, from cpp/abi-version, which cpp/Makefile reads
# too and which is not the package's version: see cpp/Makefile for when it
# changes. tcsccsds has a version of its own, its crate's.
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' pyproject.toml)
RUST_VERSION := $(shell sed -n '1,/^version/s/^version = "\(.*\)"/\1/p' \
                        rust/Cargo.toml)
CCSDS_VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' \
                         ccsds/python/pyproject.toml)
ABI     := $(shell cat cpp/abi-version)
SONAME  := libtcs-xtce.so.$(ABI)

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
TCS_HELPERS_REQUIRED := 0.13.0
BINDIR  := $(DESTDIR)$(PREFIX)/bin
SBINDIR := $(DESTDIR)$(PREFIX)/sbin
INCDIR  := $(DESTDIR)$(PREFIX)/include
LIBDIR  := $(DESTDIR)$(PREFIX)/lib
PCDIR   := $(LIBDIR)/pkgconfig
DOCDIR  := $(DESTDIR)$(PREFIX)/share/doc/tcs-xtce
RT_DOCDIR := $(DESTDIR)$(PREFIX)/share/doc/tcsxtce
EXDIR   := $(DESTDIR)$(PREFIX)/share/examples/tcs-xtce
# Where the Python packages go: the same directory for every Python 3, so
# the path has no minor version in it to go stale when Python is upgraded.
# Python does not search it unless told to, by PYTHONPATH or by the .pth
# file HOOKS=1 installs; bin/tcs-xtce finds it itself.
PYDIR   ?= $(PREFIX)/lib/python3/site-packages
# What install puts there besides the libraries and the Python. The
# examples are their sources as git has them, without what building them
# leaves behind; their Makefiles expect to be in the repository, so the
# installed copies are to read and to build by hand.
DOCS    := README.md CONTRIBUTING.md LICENSE-APACHE LICENSE-MIT \
           docs/manual.html docs/tcs-xtce.html docs/tcs-xtcee.html \
           docs/design.html docs/tcs-xtce-design.html \
           docs/tcs-xtcee-design.html docs/tcs-xtcee-change.svg
# The editor manual's screenshots, which it finds in shots/ beside it.
SHOTS   := $(wildcard docs/shots/*.png)
# The editor is the one command built rather than copied; `make editor`
# builds it.
EDITOR_BIN := editor/target/release/tcs-xtcee
COMMANDS := packaging/bin/tcs-xtce $(DIGEST_BIN) $(EDITOR_BIN)
# The headers go straight into include, each named with its library's
# prefix, xtce- or ccsds-, so that none can be mistaken for another
# library's. The generated one is named because it may not have been
# generated yet when this is read.
HEADERS := $(sort $(wildcard cpp/include/*.h cpp/include/*.hpp \
                             ccsds/include/*.h) \
                  cpp/include/tcs-xtce-generated.hpp)
# The two packages, since a package with operational code holds nothing
# else: tcsxtce, the operational code -- the packet runtime and digest,
# a library and headers for C and C++ and a Python package, and tcsccsds's time
# codes -- and tcs-xtce, the software tools, the C/C++ XTCE library and
# the examples. Each is installed by its install-<package>.
PACKAGES := tcsxtce tcs-xtce
RT_HEADERS := $(filter cpp/include/tcsxtce.h cpp/include/tcsxtce-% \
                        ccsds/include/%,$(HEADERS))
# libtcsxtce, the packet runtime for C and C++ that tcsxtce.h declares,
# which cpp/Makefile builds from rust/tcsxtce-c.
RT_LIBS := cpp/build/libtcsxtce.a cpp/build/libtcsxtce.so

# Built when missing, so that installing as root builds nothing that make
# cpp has built.
$(RT_LIBS) &:
	$(MAKE) -C cpp tcsxtce-lib
TOOL_HEADERS := $(filter-out $(RT_HEADERS),$(HEADERS))
# The hooks HOOKS=1 installs name /opt/tcs, so they are refused with any
# other PREFIX rather than installed pointing at the wrong tree.
ifeq ($(HOOKS),1)
ifneq ($(PREFIX),/opt/tcs)
$(error HOOKS=1 installs files that name /opt/tcs; give PREFIX=/opt/tcs \
	or leave HOOKS unset)
endif
endif

# The hooks HOOKS=1 installs, outside $(PREFIX). The .pth file goes
# where Debian's python3 looks; `make rpm` moves it to where the RPM's
# Python looks.
LDCONF  := $(DESTDIR)/etc/ld.so.conf.d/tcs-xtce.conf
PROFILE := $(DESTDIR)/etc/profile.d/tcs-xtce.sh
PTH     := $(DESTDIR)/usr/lib/python3/dist-packages/tcs-xtce.pth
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
	bin/install-tools $(if $(filter 1,$(DRY_RUN)),--dry-run) \
		$(if $(filter 0,$(PACKAGING)),--no-packaging)

# Copy everything into place under $(DESTDIR)$(PREFIX): what `make
# install` once did, kept for development and for `make stage`, which
# cuts the packages from it; `make install` installs the packages.
# install-tcsxtce and install-tcs-xtce each install one of PACKAGES, and
# are the whole account of which file is in which.
.PHONY: install-files
install-files: $(addprefix install-,$(PACKAGES))

# The operational code: the tcsxtce header, libtcsxtce (static and shared)
# and Python package, tcsccsds's header and Python package, their pkg-config
# files and a README. Each Python package is a distribution of its own,
# installed with pip: tcsxtce from the wheel make wheel builds, extension
# module and all, and tcsccsds from a copy of its sources, the licence
# files given as the repository's, which the links beside its
# pyproject.toml name, since a link would not survive the copy.
.PHONY: install-tcsxtce
install-tcsxtce: $(PY_GEN) $(RT_LIBS) $(INSTALLED_WHEEL) tcs-helpers
	@echo "Installing tcsxtce $(VERSION) to $(DESTDIR)$(PREFIX)..."
	install -D -m 644 -t $(INCDIR) $(RT_HEADERS)
	install -D -m 644 -t $(LIBDIR) $(RT_LIBS)
	if [ "$(STRIP)" = 1 ]; then \
	    strip --strip-debug $(LIBDIR)/libtcsxtce.a && \
	    strip --strip-unneeded $(LIBDIR)/libtcsxtce.so; \
	fi
	install -d $(PCDIR)
	sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(VERSION)|' \
		packaging/tcsxtce.pc.in > $(PCDIR)/tcsxtce.pc
	sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(CCSDS_VERSION)|' \
		packaging/tcsccsds.pc.in > $(PCDIR)/tcsccsds.pc
	chmod 644 $(PCDIR)/tcsxtce.pc $(PCDIR)/tcsccsds.pc
	install -d $(DESTDIR)$(PYDIR)
	set -e; $(call pip_target,tcsxtce,$(RT_PY_VERSION),$(RT_WHEEL))
	$(call pyinstall,tcsccsds,$(CCSDS_VERSION), \
		ccsds/python/pyproject.toml ccsds/python/README-pypi.md \
		LICENSE-APACHE LICENSE-MIT ccsds/python/tcsccsds)
	install -D -m 644 -t $(RT_DOCDIR) README.md LICENSE-APACHE \
		LICENSE-MIT
	if [ "$(HOOKS)" = 1 ]; then \
	    install -D -m 644 packaging/hooks/tcsxtce.sh $(RT_PROFILE); \
	    install -D -m 644 packaging/hooks/tcs-xtce.pth $(RT_PTH); \
	fi

# The software tools. What is copied is the three commands, and in
# sbin tcs-xtce-links, which links them into /usr/local/bin; the
# library's headers, straight into include; the shared library under its
# soname, with its development name linked to it, and the static one; its
# pkg-config file naming the real prefix; the Python package tcs_xtce,
# from the wheel make wheel builds, extension module and all; and the
# documents and examples. The Rust crates are not
# installed, a Rust program taking them through cargo. The HTML is
# installed as committed, not remade, so that installing needs no
# rst2html; `make html` before a commit keeps it current. An example that
# starts with "#!" is a script to run, so it is installed executable and
# the rest are not. THIRD-PARTY-NOTICES, which tcs-helpers'
# third-party-notices.py writes, lists the crates compiled into tcs-xtcee,
# the one Rust program installed, with the licence notices each requires
# to go with every copy.
.PHONY: install-tcs-xtce
install-tcs-xtce: $(PY_GEN) $(CPP_GEN) $(INSTALLED_EDITOR) \
                  $(INSTALLED_COMMANDS) $(INSTALLED_WHEEL) tcs-helpers
	@[ "$(VERSION)" = "$(RUST_VERSION)" ] || { \
	    echo "pyproject.toml is $(VERSION) and rust/Cargo.toml" \
	        "$(RUST_VERSION); make them agree" >&2; \
	    exit 1; \
	}
	@echo "Installing tcs-xtce $(VERSION) to $(DESTDIR)$(PREFIX)..."
	$(MAKE) -C cpp lib
	install -D -m 755 -t $(BINDIR) $(COMMANDS)
	install -d $(SBINDIR)
	sed -e 's|@PACKAGE@|tcs-xtce|g' -e 's|@PREFIX@|$(PREFIX)|g' \
		-e 's|@PROGRAMS@|$(notdir $(COMMANDS))|g' \
		$(TCS_HELPERS)/packaging/links.sh.in > $(SBINDIR)/tcs-xtce-links
	chmod 755 $(SBINDIR)/tcs-xtce-links
	install -D -m 644 -t $(INCDIR) $(TOOL_HEADERS)
	install -D -m 644 cpp/build/libtcs-xtce.so $(LIBDIR)/$(SONAME)
	ln -sf $(SONAME) $(LIBDIR)/libtcs-xtce.so
	install -D -m 644 cpp/build/libtcs-xtce.a $(LIBDIR)/libtcs-xtce.a
	if [ "$(STRIP)" = 1 ]; then \
	    strip --strip-unneeded $(LIBDIR)/$(SONAME); \
	    strip --strip-debug $(LIBDIR)/libtcs-xtce.a; \
	    strip --strip-unneeded $(BINDIR)/$(notdir $(EDITOR_BIN)); \
	    strip --strip-unneeded $(BINDIR)/$(notdir $(DIGEST_BIN)); \
	fi
	install -d $(PCDIR)
	sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(VERSION)|' \
		packaging/tcs-xtce.pc.in > $(PCDIR)/tcs-xtce.pc
	chmod 644 $(PCDIR)/tcs-xtce.pc
	set -e; $(call pip_target,tcs_xtce,$(VERSION),$(WHEEL))
	install -D -m 644 -t $(DOCDIR) $(DOCS)
	install -D -m 644 -t $(DOCDIR)/shots $(SHOTS)
	$(THIRD_PARTY_NOTICES) editor $(DOCDIR)/THIRD-PARTY-NOTICES tcs-xtce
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
	    install -D -m 644 packaging/hooks/tcs-xtce.conf $(LDCONF); \
	    install -D -m 644 packaging/hooks/tcs-xtce.sh $(PROFILE); \
	    install -D -m 644 packaging/hooks/tcs-xtce.pth $(PTH); \
	fi
	@echo "[OK] Installed under $(DESTDIR)$(PREFIX)"
	@echo "     Run $(PREFIX)/bin/tcs-xtce; compile against it with:"
	@echo "       cc  prog.c   \$$(pkg-config --cflags --libs tcs-xtce)"
	@echo "       c++ prog.cpp \$$(pkg-config --cflags --libs tcs-xtce)"
	@echo "     with PKG_CONFIG_PATH=$(PREFIX)/lib/pkgconfig, and from"
	@echo "     Python 3, with $(PYDIR) on PYTHONPATH:"
	@echo "       import tcs_xtce"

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
		$(SBINDIR)/tcs-xtce-links
	rm -f $(addprefix $(INCDIR)/,$(notdir $(HEADERS)))
	rm -f $(LIBDIR)/$(SONAME) $(LIBDIR)/libtcs-xtce.so \
		$(LIBDIR)/libtcs-xtce.a $(PCDIR)/tcs-xtce.pc \
		$(LIBDIR)/libtcsxtce.a $(LIBDIR)/libtcsxtce.so \
		$(PCDIR)/tcsxtce.pc $(PCDIR)/tcsccsds.pc
	rm -rf $(DESTDIR)$(PYDIR)/tcsxtce $(DESTDIR)$(PYDIR)/tcs_xtce \
		$(DESTDIR)$(PYDIR)/tcs_xtce-$(VERSION).dist-info \
		$(DESTDIR)$(PYDIR)/tcsccsds \
		$(DESTDIR)$(PYDIR)/tcsccsds-$(CCSDS_VERSION).dist-info
	rm -rf $(DOCDIR) $(RT_DOCDIR) $(EXDIR)
	if [ "$(HOOKS)" = 1 ]; then \
	    rm -f $(LDCONF) $(PROFILE) $(PTH) $(RT_PROFILE) $(RT_PTH); \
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
# packaging/rpm/<package>.spec, which are also given the library's ABI
# version and tcsccsds's version. Without a tcs-helpers checkout new
# enough to have install-packages.sh, which came with the install target
# in 0.4.0, there is nothing to include that has every target here, and
# the targets stop as the tcs-helpers target says.
STAGE_TARGET = install-$$package
# Its programs with windows are built with Slint, whose royalty-free
# licence asks for its badge where they are downloaded: make
# publish-release adds it to the notes of every release (see tcs-helpers'
# README).
RELEASE_ATTRIBUTION := slint
RPM_DEFINES  = --define "tcs_abi $(ABI)" \
               --define "tcsccsds_version $(CCSDS_VERSION)" \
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
.PHONY: publish-release
publish-release: tcs-helpers
endif

.PHONY: clean
clean:
	cd rust && $(CARGO) clean
	cd editor && $(CARGO) clean
	cd rust/tcs-xtce-python && $(CARGO) clean
	cd rust/tcsxtce-python && $(CARGO) clean
	rm -f $(NATIVE) $(RT_NATIVE)
	$(MAKE) -C cpp clean
	$(MAKE) -C ccsds clean
	for d in $(EXAMPLES); do $(MAKE) -C $$d clean; done
	$(MAKE) -C references clean
	find python -name __pycache__ -type d -prune -exec rm -rf {} +
	rm -rf dist build python/tcs_xtce.egg-info

.PHONY: distclean
distclean: clean
	$(MAKE) -C references distclean
