# split-mission: A rover's PUS telemetry, described in three XTCE documents
# (data types, packet headers and the rover's packets), recorded in one
# stream after the digest of the set, and decoded again from Rust, C, C++
# and Python.
#
#   make            generate the code, build and run every program and check
#                   that they print the same thing, the C program
#                   built with clang and link-time optimization too
#                   (../lto.mk) where clang is installed
#   make generate   rerun tcs-xtce on the three documents
#   make html       convert README.rst to index.html
#   make clean      remove build products (keeps the generated code and
#                   index.html)

TOP     := ../..
PYTHON  ?= python3
CARGO   ?= cargo
CC      ?= gcc
CXX     ?= g++
BUILD   := build
RST2HTML ?= rst2html

XML     := dt.xtce pus.xtce rover.xtce
GEN     := rust/src/rover.rs c/rover.h cxx/rover.h \
           python/rover.py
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
# The documents that others build on come first: the mission, and so the
# generated files and the C prefix, are named for the last, Rover.
# Their enumerations can hold values no label lists, and their types
# values outside their ValidRanges, which XTCE leaves open (undefined 13,
# contradictory 34): decoding refuses both, as tcs-xtce 0 did by default.
# Their booleans are true or false (ambiguous 22). Their absolute paths,
# such as /PUS/pus-tm, start with a document's root's name, which XTCE
# leaves open too (undefined 101).
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           $(XML:%=examples/split-mission/%) \
           --resolve-open absolute-path:root-named \
           --resolve-open unlisted-enum:runtime-error \
           --resolve-open valid-range:runtime-error \
           --resolve-open boolean-value:boolean

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE files and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/split-mission/rust/src/rover.rs \
		--lang rust
	$(PARSE) examples/split-mission/c/rover.h --lang c
	$(PARSE) examples/split-mission/cxx/rover.h --lang c++
	$(PARSE) examples/split-mission/python/rover.py \
		--lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/rover.h, and as C++, against
# cxx/rover.h.  main.c includes <rover.h> so that -Ic or -Icxx
# picks the header.  Both link libtcsxtce-parse.
$(BUILD)/split_mission_c: c/main.c c/rover.h $(PKT_H) $(RT_LIB) | $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< $(RT_LIBS) -o $@

$(BUILD)/split_mission_cxx: c/main.c cxx/rover.h $(PKT_H) $(RT_LIB) | $(BUILD)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/split_mission_c $(BUILD)/split_mission_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp parse-lib

.PHONY: c
c: $(BUILD)/split_mission_c $(BUILD)/split_mission_cxx

.PHONY: python
python: $(GEN)

.PHONY: run
run: rust c python | $(BUILD)
	$(call release_dir,rust)/split-mission >$(BUILD)/rust.txt
	$(BUILD)/split_mission_c >$(BUILD)/c.txt
	$(BUILD)/split_mission_cxx >$(BUILD)/cxx.txt
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py \
		>$(BUILD)/python.txt
	cat $(BUILD)/rust.txt
	cmp $(BUILD)/rust.txt $(BUILD)/c.txt
	cmp $(BUILD)/rust.txt $(BUILD)/cxx.txt
	cmp $(BUILD)/rust.txt $(BUILD)/python.txt
	@echo "split-mission: Rust, C, C++ and Python output identical"

$(BUILD):
	mkdir -p $@

# The C program built with clang, and with link-time optimization.
PROG    := split_mission_c
C_DEPS  := c/rover.h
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
