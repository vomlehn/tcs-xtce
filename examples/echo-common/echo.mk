# What the two echo examples' Makefiles share: building the example's
# programs, in Rust, C, C++ and Python, running each on the one sample
# both examples read, and making its index.html. An example's Makefile
# sets EXAMPLE, its name (echo-tree), then includes this.
#
#   make            build every program and run it on
#                   ../echo-common/echo-sample.xtce: each writes its echo
#                   to build/ and fails if the echo differs from the
#                   sample; then check that the four echoes are the same;
#                   the C program built with clang and link-time
#                   optimization too (../lto.mk) where clang is installed
#   make build      build every program
#   make generate   nothing: the examples generate no code (the top-level
#                   fmt and fmt-check run it in every example)
#   make html       convert README.rst to index.html
#   make clean      remove build products (keeps index.html)

TOP     := ../..
PYTHON  ?= python3
CARGO   ?= cargo
CC      ?= gcc
CXX     ?= g++
BUILD   := build
RST2HTML ?= rst2html
COMMON  := ../echo-common
SAMPLE  := $(COMMON)/echo-sample.xtce
# Where cargo puts the Rust program: the crate's own target, or
# CARGO_TARGET_DIR where that is set.
RUST_PROG := $(or $(CARGO_TARGET_DIR),rust/target)/release/$(EXAMPLE)
# The C program, as ../lto.mk names it; the C++ one is $(EXAMPLE)_cxx.
PROG    := $(EXAMPLE)_c
# The echo code the C and C++ programs share, in ../echo-common/c.
C_EXTRA := $(COMMON)/c/echo.c
C_INCLUDES := -I$(COMMON)/c
C_DEPS  := $(COMMON)/c/echo.h
PKT_H   := $(TOP)/cpp/include/tcsxtce.h
# libtcsxtce-parse, which reads XTCE for the C and C++ programs:
# cpp/Makefile builds it from rust/tcsxtce-parse-c.
RT_LIB  := $(TOP)/cpp/build/libtcsxtce-parse.a
# Linked with --gc-sections, which leaves out what the program doesn't
# call: most of the library.  Besides it, the program needs libxml2,
# which checks each document against its XTCE schema, and the maths and
# threads libraries and libdl, as Rust's standard library does.
RT_LIBS := $(RT_LIB) $(shell pkg-config --libs libxml-2.0) -lm -lpthread \
	-ldl -Wl,--gc-sections
# The Python program finds the library, and the echo code it shares.
PY_PATH := $(TOP)/python:$(COMMON)/python

.PHONY: all
all: run lto

.PHONY: generate
generate:

# rustfmt checks ../echo-common/echo.rs too, which main.rs includes.
.PHONY: rust
rust:
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C and as C++, as is the echo code it
# shares.  The build directory has no rule of its own; the recipes that
# write into it create it.
$(BUILD)/$(PROG): c/main.c $(C_EXTRA) $(C_DEPS) $(PKT_H) $(RT_LIB)
	@mkdir -p $(@D)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include $(C_INCLUDES) \
		$< $(C_EXTRA) $(RT_LIBS) -o $@

$(BUILD)/$(EXAMPLE)_cxx: c/main.c $(C_EXTRA) $(C_DEPS) $(PKT_H) $(RT_LIB)
	@mkdir -p $(@D)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include \
		$(C_INCLUDES) -x c++ $< $(C_EXTRA) -x none $(RT_LIBS) -o $@

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp parse-lib

.PHONY: c
c: $(BUILD)/$(PROG) $(BUILD)/$(EXAMPLE)_cxx

.PHONY: build
build: rust c

# Each program compares its echo with the sample itself, and exits with
# status 1, saying where they first differ, if they don't match.  Every
# language's echo must be the same, too.
.PHONY: run
run: build
	@mkdir -p $(BUILD)
	$(RUST_PROG) $(SAMPLE) >$(BUILD)/rust.xtce
	$(BUILD)/$(PROG) $(SAMPLE) >$(BUILD)/c.xtce
	$(BUILD)/$(EXAMPLE)_cxx $(SAMPLE) >$(BUILD)/c++.xtce
	PYTHONPATH=$(PY_PATH) $(PYTHON) python/main.py $(SAMPLE) \
		>$(BUILD)/python.xtce
	for lang in c c++ python; do \
	    cmp $(BUILD)/rust.xtce $(BUILD)/$$lang.xtce || exit 1; \
	done
	@echo "$(EXAMPLE): the Rust, C, C++ and Python echoes are the same"

# The C program built with clang, and with link-time optimization.
LTO_ARGS := $(SAMPLE)
LTO_REF := $(BUILD)/rust.xtce
include ../lto.mk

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
