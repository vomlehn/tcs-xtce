# to-from: words of varying length described in XTCE, written by the program
# in one language and read by the program in another: Rust, C, C++ or Python.
#
#   make            generate the code, build every program, then run the
#                   reader in each language on what the writer in each
#                   language wrote, and check that they print the same
#                   thing; the C writer built with clang and link-time
#                   optimization too (../lto.mk) where clang is installed
#   make build      generate the code and build every program, so that
#                   ./to-from TO FROM can run them
#   make generate   rerun tcs-xtce on to_from.xtce
#   make html       convert README.rst to index.html
#   make clean      remove build products (keeps the generated code and
#                   index.html)

TOP     := ../..
PYTHON  ?= python3
CARGO   ?= cargo
CC      ?= gcc
CXX     ?= g++
BUILD   := build
LANGS   := c c++ rust python
RST2HTML ?= rst2html

XML     := to_from.xtce
GEN     := rust/src/to_from.rs c/to_from.h cxx/to_from.h \
           python/to_from.py
# The parser, tcs-xtce, built by cargo: TCS_XTCE.
include $(TOP)/rust/tcs-xtce.mk
PKT_H   := $(TOP)/cpp/include/tcsxtce.h
# libtcsxtce-parse, which the C and C++ programs link for the XTCE digest,
# and which carries libtcsxtce, the packet runtime, too: cpp/Makefile
# builds it from rust/tcsxtce-parse-c.
RT_LIB  := $(TOP)/cpp/build/libtcsxtce-parse.a
# Linked with --gc-sections, which leaves out what the program doesn't
# call: most of the library.  Besides it, the program needs libxml2,
# which checks each document against its XTCE schema, and the maths and
# threads libraries and libdl, as Rust's standard library does.
RT_LIBS := $(RT_LIB) $(shell pkg-config --libs libxml-2.0) -lm -lpthread \
	-ldl -Wl,--gc-sections
# What its UTF-8 string's size tag counts, and whether the string's
# maxSizeInBits counts the tag, are points XTCE leaves open (undefined
# 12): bytes, and it does, as tcs-xtce 0 read them by default.
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           examples/to-from/$(XML) \
           --source-name examples/to-from/$(XML) \
           --resolve-open size-tag-unit:bytes,string-size-includes:counted-in

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE file and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/to-from/rust/src/to_from.rs --lang rust
	$(PARSE) examples/to-from/c/to_from.h --lang c
	$(PARSE) examples/to-from/cxx/to_from.h --lang c++
	$(PARSE) examples/to-from/python/to_from.py --lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/to_from.h, and as C++, against
# cxx/to_from.h.  main.c includes <to_from.h> so that -Ic or -Icxx picks the
# header.  Both link libtcsxtce-parse.
#
# The build directory has no rule of its own, since "build" is the phony
# target below; the recipes that write into it create it.
$(BUILD)/to_from_c: c/main.c c/to_from.h $(PKT_H) $(RT_LIB)
	@mkdir -p $(@D)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< $(RT_LIBS) -o $@

$(BUILD)/to_from_cxx: c/main.c cxx/to_from.h $(PKT_H) $(RT_LIB)
	@mkdir -p $(@D)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/to_from_c $(BUILD)/to_from_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp parse-lib

.PHONY: c
c: $(BUILD)/to_from_c $(BUILD)/to_from_cxx

.PHONY: python
python: $(GEN)

.PHONY: build
build: rust c python

# Every writer must write the same bytes, and every reader must print the
# same words whichever writer it reads from.  ./to-from prints which pair it
# runs on its first line; the rest is the reader's output, compared with the
# first pair's (c reading from c).
.PHONY: run
run: build
	@mkdir -p $(BUILD)
	$(call release_dir,rust)/to-from write >$(BUILD)/rust.bin
	$(BUILD)/to_from_c write >$(BUILD)/c.bin
	$(BUILD)/to_from_cxx write >$(BUILD)/c++.bin
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py write \
		>$(BUILD)/python.bin
	for lang in c c++ python; do \
	    cmp $(BUILD)/rust.bin $(BUILD)/$$lang.bin || exit 1; \
	done
	@for to in $(LANGS); do \
	    for from in $(LANGS); do \
	        ./to-from $$to $$from >$(BUILD)/out.txt || exit 1; \
	        head -n 1 $(BUILD)/out.txt; \
	        tail -n +2 $(BUILD)/out.txt >$(BUILD)/$$to-$$from.txt; \
	        cmp $(BUILD)/c-c.txt $(BUILD)/$$to-$$from.txt || exit 1; \
	    done; \
	done
	cat $(BUILD)/c-c.txt
	@echo "to-from: the 4 writers wrote the same bytes, and the 16" \
		"reader/writer pairs printed the same words"

# The C program built with clang, and with link-time optimization.
PROG    := to_from_c
C_DEPS  := c/to_from.h
LTO_ARGS := write
LTO_REF := $(BUILD)/rust.bin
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
