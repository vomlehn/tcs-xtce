# Builds tcsccsds: the Rust crate and its time tool, and the C/C++ time tool
# from the header-only library in include/.  The top-level Makefile runs the
# cross-language check, tests/ccsds_check.sh.

CC       ?= gcc
CXX      ?= g++
CARGO    ?= cargo
CFLAGS   ?= -O2 -g
CXXFLAGS ?= -O2 -g
WARN     := -Wall -Wextra
BUILD    := build
HEADERS  := $(wildcard include/*.h)
# Where make embedded-docs writes the documentation: the top-level
# make embedded-docs's.
DOC_DIR  ?= $(abspath ../docs/api)

.PHONY: all
all: rust $(BUILD)/time_tool $(BUILD)/time_tool_cxx

# tcs-helpers, beside this checkout unless TCS_HELPERS names another, and
# the head it shares for every page pandoc makes: table cells top-aligned.
TCS_HELPERS ?= $(abspath $(CURDIR)/../../tcs-helpers)
PANDOC_HEAD = $(TCS_HELPERS)/pages/pandoc-head.html

# The tcsccsds crate's page, README.md, as HTML: the page the project's site
# gives for this directory, committed beside its source.
.PHONY: html
html: index.html

index.html: README.md
	pandoc --standalone --include-in-header=$(PANDOC_HEAD) \
		--metadata pagetitle=tcsccsds README.md \
		-o index.html

# The tcsccsds crate's documentation, as HTML, made by rustdoc in the
# crate's own target directory, and its pages copied to
# $(DOC_DIR)/rust-ccsds. The C header's is cpp/'s make embedded-docs's.
.PHONY: embedded-docs
embedded-docs:
	rm -rf rust/target/doc $(DOC_DIR)/rust-ccsds
	cd rust && RUSTDOCFLAGS="$$RUSTDOCFLAGS -D warnings" \
	    $(CARGO) doc --no-deps --lib --target-dir target
	mkdir -p $(DOC_DIR)
	cp -R rust/target/doc $(DOC_DIR)/rust-ccsds

.PHONY: rust
rust:
	cd rust && $(CARGO) build --release --all-targets

.PHONY: test
test: rust
	cd rust && $(CARGO) test --release

$(BUILD)/time_tool: tests/time_tool.c $(HEADERS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< -o $@

$(BUILD)/time_tool_cxx: tests/time_tool.c $(HEADERS) | $(BUILD)
	$(CXX) -std=c++20 $(CXXFLAGS) $(WARN) -Iinclude -x c++ $< -o $@

$(BUILD):
	mkdir -p $@

.PHONY: clean
clean:
	rm -rf $(BUILD)
	cd rust && $(CARGO) clean
