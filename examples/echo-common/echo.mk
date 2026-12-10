# What the two echo examples' Makefiles share: building the example's
# Rust program, running it on the one sample both read, and making its
# index.html. An example's Makefile sets PROG, its name (echo-tree),
# then includes this.
#
#   make            build the program and run it on ../echo-common/
#                   echo-sample.xtce: it writes the echo to build/, and
#                   fails if the echo differs from the sample
#   make generate   nothing: the examples generate no code (the top-level
#                   fmt and fmt-check run it in every example)
#   make html       convert README.rst to index.html
#   make clean      remove build products (keeps index.html)
#
# The examples are Rust only: they show the Rust reader's callbacks and
# tree, which the C, C++ and Python bridges give in their own forms.

CARGO   ?= cargo
BUILD   := build
RST2HTML ?= rst2html
COMMON  := ../echo-common
SAMPLE  := $(COMMON)/echo-sample.xtce
# Where cargo puts the program: the crate's own target, or
# CARGO_TARGET_DIR where that is set.
BIN     := $(or $(CARGO_TARGET_DIR),rust/target)/release/$(PROG)

.PHONY: all
all: run

.PHONY: generate
generate:

# rustfmt checks ../echo-common/echo.rs too, which main.rs includes.
.PHONY: rust
rust:
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The program compares the echo with the sample itself, and exits with
# status 1, saying where they first differ, if they don't match.
.PHONY: run
run: rust
	@mkdir -p $(BUILD)
	$(BIN) $(SAMPLE) >$(BUILD)/echo.xtce

# index.html is committed beside README.rst, like the other documents.
# --halt=warning turns docutils warnings into errors, so a malformed README
# fails the build instead of producing a damaged page.
.PHONY: html
html: index.html

index.html: README.rst
	$(RST2HTML) --halt=warning $< $@

.PHONY: clean
clean:
	rm -rf $(BUILD) rust/target
