# housekeeping: Status packets described in XTCE, with a packet length field,
# calibrated values and a field present only when the heater is on, encoded
# into one stream and decoded again from Rust, C, C++ and Python.
#
#   make            generate the code, build and run every program and check
#                   that they print the same thing, the C program
#                   built with clang and link-time optimization too
#                   (../lto.mk) where clang is installed
#   make generate   rerun tcs-xtce on housekeeping.xtce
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

XML     := housekeeping.xtce
GEN     := rust/src/housekeeping.rs c/housekeeping.h cxx/housekeeping.h \
           python/housekeeping.py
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
# Its calibrated values are rounded half up, and its floats in integer
# encodings truncated, as tcs-xtce 0 did (undefined 14). Its boolean is
# true or false (ambiguous 22), and decoding refuses a raw value of it
# other than 0 or 1, which its 4 bits can hold (undefined 13). Its
# programs encode telemetry from engineering values, which inverts the
# calibrators (undefined 158). Its float types leave sizeInBits to its
# default, 32, and their calibrators decide their values, as tcs-xtce 0
# read them (ambiguous 25).
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           examples/housekeeping/$(XML) \
           --source-name examples/housekeeping/$(XML) \
           --resolve-open calibrated-rounding:half-up \
           --resolve-open boolean-value:boolean \
           --resolve-open unlisted-enum:runtime-error \
           --resolve-open calibrator-inverse:invert \
           --resolve-open float-type-size:encoding-size

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE file and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/housekeeping/rust/src/housekeeping.rs \
		--lang rust
	$(PARSE) examples/housekeeping/c/housekeeping.h --lang c
	$(PARSE) examples/housekeeping/cxx/housekeeping.h --lang c++
	$(PARSE) examples/housekeeping/python/housekeeping.py \
		--lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/housekeeping.h, and as C++, against
# cxx/housekeeping.h.  main.c includes <housekeeping.h> so that -Ic or -Icxx
# picks the header.  Both link libtcsxtce-parse.
$(BUILD)/housekeeping_c: c/main.c c/housekeeping.h $(PKT_H) $(RT_LIB) | $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< $(RT_LIBS) -o $@

$(BUILD)/housekeeping_cxx: c/main.c cxx/housekeeping.h $(PKT_H) \
		$(RT_LIB) | $(BUILD)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/housekeeping_c $(BUILD)/housekeeping_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp parse-lib

.PHONY: c
c: $(BUILD)/housekeeping_c $(BUILD)/housekeeping_cxx

.PHONY: python
python: $(GEN)

.PHONY: run
run: rust c python | $(BUILD)
	$(call release_dir,rust)/housekeeping >$(BUILD)/rust.txt
	$(BUILD)/housekeeping_c >$(BUILD)/c.txt
	$(BUILD)/housekeeping_cxx >$(BUILD)/cxx.txt
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py \
		>$(BUILD)/python.txt
	cat $(BUILD)/rust.txt
	cmp $(BUILD)/rust.txt $(BUILD)/c.txt
	cmp $(BUILD)/rust.txt $(BUILD)/cxx.txt
	cmp $(BUILD)/rust.txt $(BUILD)/python.txt
	@echo "housekeeping: Rust, C, C++ and Python output identical"

$(BUILD):
	mkdir -p $@

# The C program built with clang, and with link-time optimization.
PROG    := housekeeping_c
C_DEPS  := c/housekeeping.h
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
