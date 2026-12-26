# enum-labels: A probe's status, whose mode is an enumeration that the include
# conditions, a derived packet and an alarm compare by label, encoded and
# decoded again from Rust, C, C++ and Python.
#
#   make            generate the code, build and run every program and check
#                   that they print the same thing, the C program
#                   built with clang and link-time optimization too
#                   (../lto.mk) where clang is installed
#   make generate   rerun tcs-xtce on modes.xtce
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

XML     := modes.xtce
GEN     := rust/src/probe.rs c/probe.h cxx/probe.h \
           python/probe.py
# The parser, tcs-xtce, built by cargo: TCS_XTCE.
include $(TOP)/rust/tcs-xtce.mk
PKT_H   := $(TOP)/cpp/include/tcsxtce.h
# libtcsxtce, the packet runtime that the C and C++ programs link, which
# cpp/Makefile builds from rust/tcsxtce-c.
RT_LIB  := $(TOP)/cpp/build/libtcsxtce.a
# Linked with --gc-sections, which leaves out what the program doesn't
# call: most of the library.
RT_LIBS := $(RT_LIB) -lm -Wl,--gc-sections
# ModeType's 8 bits can hold values no label lists, which XTCE leaves
# open (undefined 13): decoding and encoding refuse them, as tcs-xtce 0
# did by default. SafeStatus derives from Status, which isn't abstract,
# and a packet SafeStatus's criteria match is a SafeStatus (ambiguous 24),
# as tcs-xtce 0 read it.
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           examples/enum-labels/$(XML) \
           --source-name examples/enum-labels/$(XML) \
           --resolve-open unlisted-enum:runtime-error,non-abstract-base:derived

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE file and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/enum-labels/rust/src/probe.rs \
		--lang rust
	$(PARSE) examples/enum-labels/c/probe.h --lang c
	$(PARSE) examples/enum-labels/cxx/probe.h --lang c++
	$(PARSE) examples/enum-labels/python/probe.py \
		--lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/probe.h, and as C++, against
# cxx/probe.h.  main.c includes <probe.h> so that -Ic or -Icxx
# picks the header.  Both link libtcsxtce.
$(BUILD)/enum_labels_c: c/main.c c/probe.h $(PKT_H) $(RT_LIB) | $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< $(RT_LIBS) -o $@

$(BUILD)/enum_labels_cxx: c/main.c cxx/probe.h $(PKT_H) $(RT_LIB) | $(BUILD)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/enum_labels_c $(BUILD)/enum_labels_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp tcsxtce-lib

.PHONY: c
c: $(BUILD)/enum_labels_c $(BUILD)/enum_labels_cxx

.PHONY: python
python: $(GEN)

.PHONY: run
run: rust c python | $(BUILD)
	$(call release_dir,rust)/enum-labels >$(BUILD)/rust.txt
	$(BUILD)/enum_labels_c >$(BUILD)/c.txt
	$(BUILD)/enum_labels_cxx >$(BUILD)/cxx.txt
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py \
		>$(BUILD)/python.txt
	cat $(BUILD)/rust.txt
	cmp $(BUILD)/rust.txt $(BUILD)/c.txt
	cmp $(BUILD)/rust.txt $(BUILD)/cxx.txt
	cmp $(BUILD)/rust.txt $(BUILD)/python.txt
	@echo "enum-labels: Rust, C, C++ and Python output identical"

$(BUILD):
	mkdir -p $@

# The C program built with clang, and with link-time optimization.
PROG    := enum_labels_c
C_DEPS  := c/probe.h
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
