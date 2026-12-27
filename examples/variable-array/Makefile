# variable-array: a paragraph described in XTCE as a two-dimensional array
# whose dimensions both vary, sent over TCP from one thread to another in Rust,
# C, C++ and Python.
#
#   make            generate the code, build and run every program and check
#                   that they print the same thing, the C program
#                   built with clang and link-time optimization too
#                   (../lto.mk) where clang is installed
#   make generate   rerun tcs-xtce on variable_array.xtce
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

XML     := variable_array.xtce
GEN     := rust/src/variable_array.rs c/variable_array.h cxx/variable_array.h \
           python/variable_array.py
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
# Its RepeatEntry's Count, and a type whose encoding can hold values
# outside its ValidRange, are points XTCE leaves open (contradictory 15
# and 34): the Count is the number of entries, and decoding refuses such
# a value. So are whether encoding its repeated container takes a value for
# each copy (ambiguous 107): it does; and what its UTF-8 string's size tag
# counts, and whether the string's maxSizeInBits counts the tag (undefined
# 12): bytes, and it does. Each is read as tcs-xtce 0 read it by default.
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           examples/variable-array/$(XML) \
           --source-name examples/variable-array/$(XML) \
           --resolve-open repeat-count:count-all,valid-range:runtime-error \
           --resolve-open repeat-encode:each-copy \
           --resolve-open size-tag-unit:bytes,string-size-includes:counted-in

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE file and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/variable-array/rust/src/variable_array.rs \
		--lang rust
	$(PARSE) examples/variable-array/c/variable_array.h --lang c
	$(PARSE) examples/variable-array/cxx/variable_array.h --lang c++
	$(PARSE) examples/variable-array/python/variable_array.py \
		--lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/variable_array.h, and as C++, against
# cxx/variable_array.h.  main.c includes <variable_array.h> so that -Ic or -Icxx
# picks the header.  Both link libtcsxtce-parse, and
# POSIX threads and sockets.
$(BUILD)/variable_array_c: c/main.c c/variable_array.h $(PKT_H) \
		$(RT_LIB) | $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< -pthread $(RT_LIBS) -o $@

$(BUILD)/variable_array_cxx: c/main.c cxx/variable_array.h $(PKT_H) \
		$(RT_LIB) | $(BUILD)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none -pthread $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/variable_array_c $(BUILD)/variable_array_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp parse-lib

.PHONY: c
c: $(BUILD)/variable_array_c $(BUILD)/variable_array_cxx

.PHONY: python
python: $(GEN)

.PHONY: run
run: rust c python | $(BUILD)
	$(call release_dir,rust)/variable-array >$(BUILD)/rust.txt
	$(BUILD)/variable_array_c >$(BUILD)/c.txt
	$(BUILD)/variable_array_cxx >$(BUILD)/cxx.txt
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py \
		>$(BUILD)/python.txt
	cat $(BUILD)/rust.txt
	cmp $(BUILD)/rust.txt $(BUILD)/c.txt
	cmp $(BUILD)/rust.txt $(BUILD)/cxx.txt
	cmp $(BUILD)/rust.txt $(BUILD)/python.txt
	@echo "variable-array: Rust, C, C++ and Python output identical"

$(BUILD):
	mkdir -p $@

# The C program built with clang, and with link-time optimization.
PROG    := variable_array_c
C_DEPS  := c/variable_array.h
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
