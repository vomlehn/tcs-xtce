# simple-string: an 8-byte string described in XTCE, serialized and
# deserialized from Rust, C, C++ and Python.
#
#   make            generate the code, build and run every program and check
#                   that they print the same thing, the C program
#                   built with clang and link-time optimization too
#                   (../lto.mk) where clang is installed
#   make generate   rerun tcs-xtce on simple_string.xtce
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

XML     := simple_string.xtce
GEN     := rust/src/simple_string.rs c/simple_string.h cxx/simple_string.h \
           python/simple_string.py
# The parser, tcs-xtce, built by cargo: TCS_XTCE.
include $(TOP)/rust/tcs-xtce.mk
PKT_H   := $(TOP)/cpp/include/tcsxtce.h
# libtcsxtce, the packet runtime that the C and C++ programs link, which
# cpp/Makefile builds from rust/tcsxtce-c.
RT_LIB  := $(TOP)/cpp/build/libtcsxtce.a
# Linked with --gc-sections, which leaves out what the program doesn't
# call: most of the library.
RT_LIBS := $(RT_LIB) -lm -Wl,--gc-sections
# Whether String8Type's fixed size counts its terminator is a point XTCE
# leaves open (undefined 12): it does, as tcs-xtce 0 read it by default.
PARSE   := cd $(TOP) && $(abspath $(TCS_XTCE)) \
           examples/simple-string/$(XML) \
           --source-name examples/simple-string/$(XML) \
           --resolve-open string-size-includes:counted-in

.PHONY: all
all: run lto

.PHONY: generate
generate: $(GEN)

# tcs-xtce reads the XTCE file and writes one language per run.
$(GEN) &: $(XML) $(TCS_XTCE)
	@mkdir -p cxx
	$(PARSE) examples/simple-string/rust/src/simple_string.rs \
		--lang rust
	$(PARSE) examples/simple-string/c/simple_string.h --lang c
	$(PARSE) examples/simple-string/cxx/simple_string.h --lang c++
	$(PARSE) examples/simple-string/python/simple_string.py \
		--lang python
	@touch $(GEN)

.PHONY: rust
rust: $(GEN)
	cd rust && $(CARGO) fmt --check && $(CARGO) build --release --quiet

# The same source is built as C, against c/simple_string.h, and as C++, against
# cxx/simple_string.h.  main.c includes <simple_string.h> so that -Ic or -Icxx
# picks the header.  Both link libtcsxtce.
$(BUILD)/simple_string_c: c/main.c c/simple_string.h $(PKT_H) \
		$(RT_LIB) | $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Ic \
		$< $(RT_LIBS) -o $@

$(BUILD)/simple_string_cxx: c/main.c cxx/simple_string.h $(PKT_H) \
		$(RT_LIB) | $(BUILD)
	$(CXX) -std=c++20 -O2 -Wall -Wextra -I$(TOP)/cpp/include -Icxx -x c++ \
		$< -x none $(RT_LIBS) -o $@

# Both builds include the one error-text helper the examples share.
$(BUILD)/simple_string_c $(BUILD)/simple_string_cxx: ../error-text.h

# Built, when missing, by cpp/Makefile; `make examples` at the top
# rebuilds it first.
$(RT_LIB):
	$(MAKE) -C $(TOP)/cpp tcsxtce-lib

.PHONY: c
c: $(BUILD)/simple_string_c $(BUILD)/simple_string_cxx

.PHONY: python
python: $(GEN)

.PHONY: run
run: rust c python | $(BUILD)
	$(call release_dir,rust)/simple-string >$(BUILD)/rust.txt
	$(BUILD)/simple_string_c >$(BUILD)/c.txt
	$(BUILD)/simple_string_cxx >$(BUILD)/cxx.txt
	PYTHONPATH=$(TOP)/python:python $(PYTHON) python/main.py \
		>$(BUILD)/python.txt
	cat $(BUILD)/rust.txt
	cmp $(BUILD)/rust.txt $(BUILD)/c.txt
	cmp $(BUILD)/rust.txt $(BUILD)/cxx.txt
	cmp $(BUILD)/rust.txt $(BUILD)/python.txt
	@echo "simple-string: Rust, C, C++ and Python output identical"

$(BUILD):
	mkdir -p $@

# The C program built with clang, and with link-time optimization.
PROG    := simple_string_c
C_DEPS  := c/simple_string.h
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
