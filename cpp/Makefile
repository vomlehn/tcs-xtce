# Builds the C and C++ programs that test the two libraries for C and C++,
# and runs the tests.  Both libraries are built by cargo from Rust and
# declared by include/tcsxtce.h: libtcsxtce, the packet runtime, from
# rust/tcsxtce-c, and libtcsxtce-parse, which reads XTCE, computes digests
# and is the run-time codec, from rust/tcsxtce-parse-c.  The part of
# tcsxtce.h that declares the XTCE tree, and the Rust of
# rust/tcsxtce-parse-c that defines it, are made by the top-level `make
# generate`.

CXX      ?= g++
CC       ?= gcc
CXXFLAGS ?= -O2 -g
CFLAGS   ?= -O2 -g
CXXSTD   := -std=c++23
WARN     := -Wall -Wextra
BUILD    := build
SAMPLES  := $(sort $(wildcard ../tests/samples/*.xtce))
# Where make embedded-docs writes the documentation: the top-level
# make embedded-docs's.
DOC_DIR  ?= $(abspath ../docs/api)

.PHONY: all
all: libs $(BUILD)/xtce_roundtrip $(BUILD)/packet_tool \
     $(BUILD)/packet_tool_cxx $(BUILD)/digest_tool $(BUILD)/digest_tool_cxx \
     $(BUILD)/float_tool $(BUILD)/float_tool_cxx $(BUILD)/stream_tool \
     $(BUILD)/stream_tool_cxx

.PHONY: libs
libs: tcsxtce-lib parse-lib

# libtcsxtce, the packet runtime that tcsxtce.h declares, built by cargo from
# rust/tcsxtce-c.  Cargo decides what to rebuild, so it is asked every time:
# each library's own rule runs it, through FORCE, and copy_changed leaves
# the library's time as it was when nothing changed.  The rule is the
# library file's, with its recipe, so that make reads the file's time again
# once cargo has run and relinks what links it exactly when it changed; a
# file whose only rule is a phony prerequisite with no recipe never counts
# as newer, and its programs went on linking the old library.
# Both libraries are built with the c profile, where a panic aborts, into
# the c directory of cargo's target directory: rust/target, or
# CARGO_TARGET_DIR where that is set, as the top Makefile's release_dir
# (rust/tcs-xtce.mk) takes it, so that the libraries copied are the ones
# cargo just built. cargo takes a relative CARGO_TARGET_DIR from where it
# runs, ../rust here.
CARGO       ?= cargo
CARGO_REL   := $(if $(filter /%,$(CARGO_TARGET_DIR)),,../rust/)
CARGO_DIR   := $(abspath $(CARGO_REL)$(or $(CARGO_TARGET_DIR),target))
CARGO_OUT   := $(CARGO_DIR)/c
TCSXTCE_LIB := $(BUILD)/libtcsxtce.a
# What a program linked with the static library needs besides it: only
# the maths library, since libtcsxtce is built without Rust's standard
# library.
RT_LIBS     := $(TCSXTCE_LIB) -lm

# copy_changed, which copies a library cargo built only when it changed,
# so that what links it is relinked only then.
include ../copy-changed.mk

# A prerequisite that is always out of date, so that a rule that has it
# always runs.
.PHONY: FORCE
FORCE:

.PHONY: tcsxtce-lib
tcsxtce-lib: $(TCSXTCE_LIB)

$(TCSXTCE_LIB): FORCE | $(BUILD)
	cd ../rust && $(CARGO) build --profile c -p tcsxtce-c
	$(call copy_changed,$(CARGO_OUT)/libtcsxtce_c.a,$(TCSXTCE_LIB))
	cp $(CARGO_OUT)/libtcsxtce_c.so $(BUILD)/libtcsxtce.so

# libtcsxtce-parse, which reads XTCE, computes digests and is the run-time
# codec, built by cargo from rust/tcsxtce-parse-c, as libtcsxtce is.  It
# carries libtcsxtce's functions too, so a program that uses both links it
# alone.
PARSE_LIB   := $(BUILD)/libtcsxtce-parse.a
# What a program linked with the static library needs besides it: the
# maths and threads libraries and libdl, as Rust's standard library does,
# and libxml2, which checks each document against its XTCE schema.
PARSE_LIBS  := $(PARSE_LIB) $(shell pkg-config --libs libxml-2.0) -lm \
	-lpthread -ldl

.PHONY: parse-lib
parse-lib: $(PARSE_LIB)

$(PARSE_LIB): FORCE | $(BUILD)
	cd ../rust && $(CARGO) build --profile c -p tcsxtce-parse-c
	$(call copy_changed,$(CARGO_OUT)/libtcsxtce_parse_c.a,$(PARSE_LIB))
	cp $(CARGO_OUT)/libtcsxtce_parse_c.so \
		$(BUILD)/libtcsxtce-parse.so

# The two libraries again as LLVM bitcode, for cross-language link-time
# optimization (rustc's -Clinker-plugin-lto), in build/lto: a C program
# compiled with clang -flto and linked with one of them by an LLVM linker
# is optimized with the runtime as one program, which inlines the
# runtime's small functions into generated code.  They have a target
# directory of their own, lto in cargo's (rust/target/lto by default), so
# that the two builds don't rebuild each other's.  examples/lto.mk links
# them.
LTO_BUILD := $(BUILD)/lto
LTO_CARGO := RUSTFLAGS=-Clinker-plugin-lto CARGO_TARGET_DIR=$(CARGO_DIR)/lto \
             $(CARGO) build --profile c
LTO_OUT   := $(CARGO_DIR)/lto/c
LTO_PARSE := $(LTO_BUILD)/libtcsxtce-parse.a

.PHONY: lto-libs
lto-libs:
	@mkdir -p $(LTO_BUILD)
	cd ../rust && $(LTO_CARGO) -p tcsxtce-c
	cd ../rust && $(LTO_CARGO) -p tcsxtce-parse-c
	$(call copy_changed,$(LTO_OUT)/libtcsxtce_c.a,$(LTO_BUILD)/libtcsxtce.a)
	$(call copy_changed,$(LTO_OUT)/libtcsxtce_parse_c.a,$(LTO_PARSE))

# What a program of libtcsxtce-parse's depends on.
PARSE_DEPS := include/tcsxtce.h $(PARSE_LIB)

# Reads a document into the C tree and writes it again: what
# tests/cross_check.sh compares with the other languages.
$(BUILD)/xtce_roundtrip: tests/xtce_roundtrip.cpp $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude $< $(PARSE_LIBS) -o $@

# The C tree from C++: the samples, errors, trees built by hand, and
# callbacks given as lambdas.
$(BUILD)/roundtrip_test: tests/roundtrip_test.cpp $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude $< $(PARSE_LIBS) -o $@

# The C tree from C.
$(BUILD)/c_api_test: tests/c_api_test.c $(PARSE_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< $(PARSE_LIBS) -o $@

# The typed callbacks, built both ways.
$(BUILD)/observe_test: tests/observe_test.c $(PARSE_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< $(PARSE_LIBS) -o $@

$(BUILD)/observe_test_cxx: tests/observe_test.c $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -x c++ $< -x none \
		$(PARSE_LIBS) -o $@

# The run-time codec, from C and from C++, on tests/mission.
$(BUILD)/dyn_test: tests/dyn_test.c $(PARSE_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Werror -Iinclude $< $(PARSE_LIBS) \
		-o $@

$(BUILD)/dyn_test_cxx: tests/dyn_test.cpp $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Werror -Iinclude $< \
		$(PARSE_LIBS) -o $@

# The current value table, from C (built both ways) and from C++'s
# tcsxtce::Cvt, on tests/mission/cvt.xtce.
$(BUILD)/cvt_test: tests/cvt_test.c $(PARSE_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Werror -Iinclude $< $(PARSE_LIBS) \
		-o $@

$(BUILD)/cvt_test_cxx: tests/cvt_test.c $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Werror -Iinclude -x c++ $< \
		-x none $(PARSE_LIBS) -o $@

$(BUILD)/cvt_wrapper_test: tests/cvt_test.cpp $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Werror -Iinclude $< \
		$(PARSE_LIBS) -o $@

# Packet codecs generated by tcs-xtce from tests/mission/demo.xtce.  The
# generated header and the runtime's tcsxtce.h are plain C that also
# compiles as C++, so each program is built both ways.
PKT_DEPS := tests/mission/demo.h include/tcsxtce.h $(TCSXTCE_LIB)

# The C build counts the allocations made through the C library's
# allocators, libtcsxtce's among them, and fails if decoding, describing or
# encoding a packet makes any.
ALLOC_WRAP := -DTCSXTCE_COUNT_ALLOCATIONS \
              -Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc \
              -Wl,--wrap=posix_memalign,--wrap=aligned_alloc

$(BUILD)/packet_tool: tests/packet_tool.c $(PKT_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) $(ALLOC_WRAP) -Iinclude -Itests $< \
		$(RT_LIBS) -o $@

$(BUILD)/packet_tool_cxx: tests/packet_tool.c $(PKT_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

$(BUILD)/stream_tool: tests/stream_tool.c $(PKT_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/stream_tool_cxx: tests/stream_tool.c $(PKT_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

$(BUILD)/packet_test: tests/packet_test.c ../examples/error-text.h \
		$(PKT_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

# The codecs generated with --resolve-open included-assignment:fixed.
ASG_DEPS := tests/mission/demo_assigned.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/assigned_test: tests/assigned_test.c $(ASG_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/assigned_test_cxx: tests/assigned_test.c $(ASG_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open check-span:exclude-field.
SPAN_DEPS := tests/mission/check_span.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/check_span_test: tests/check_span_test.c $(SPAN_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/check_span_test_cxx: tests/check_span_test.c $(SPAN_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open data-reflect:little-endian
# (incomplete 23), under each of its sets of readings.
LE_DEPS := tests/mission/little_endian_pad_front.h \
	tests/mission/little_endian_pad_back.h \
	tests/mission/little_endian_whole_leave.h \
	tests/mission/little_endian_tail.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/little_endian_crc_test: tests/little_endian_crc_test.c $(LE_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/little_endian_crc_test_cxx: tests/little_endian_crc_test.c \
		$(LE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated under the three sets of readings of the named
# checksums.
CKS_DEPS := tests/mission/checksum_readings_a.h \
            tests/mission/checksum_readings_b.h \
            tests/mission/checksum_readings_c.h include/tcsxtce.h \
            $(TCSXTCE_LIB)

$(BUILD)/checksum_readings_test: tests/checksum_readings_test.c $(CKS_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/checksum_readings_test_cxx: tests/checksum_readings_test.c \
		$(CKS_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open remainder-reflect:byte-swap.
REM_DEPS := tests/mission/remainder_reflect.h include/tcsxtce.h \
	$(TCSXTCE_LIB)

$(BUILD)/remainder_reflect_test: tests/remainder_reflect_test.c $(REM_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/remainder_reflect_test_cxx: tests/remainder_reflect_test.c \
		$(REM_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open calibrated-rounding:half-away.
TW_DEPS := tests/mission/type_width.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/type_width_test: tests/type_width_test.c $(TW_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/type_width_test_cxx: tests/type_width_test.c $(TW_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs of tests/mission/int-float-cal.xtce, generated with
# --resolve-open calibrated-rounding:half-away and
# calibrator-inverse:invert.
IFC_DEPS := tests/mission/int_float_cal.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/int_float_cal_test: tests/int_float_cal_test.c $(IFC_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/int_float_cal_test_cxx: tests/int_float_cal_test.c $(IFC_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs of tests/mission/repeat-encode.xtce, generated with
# --resolve-open repeat-encode:each-copy and repeat-encode:same-value
# (ambiguous 107): REP_EACH and REP_SAME choose the header.
REP_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
REP_SRC  := tests/repeat_encode_test.c
REP_H    := tests/mission/repeat_encode

$(BUILD)/repeat_each_test: $(REP_SRC) $(REP_H)_each.h $(REP_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DREP_EACH $< \
		$(RT_LIBS) -o $@

$(BUILD)/repeat_each_test_cxx: $(REP_SRC) $(REP_H)_each.h $(REP_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DREP_EACH \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/repeat_same_test: $(REP_SRC) $(REP_H)_same.h $(REP_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DREP_SAME $< \
		$(RT_LIBS) -o $@

$(BUILD)/repeat_same_test_cxx: $(REP_SRC) $(REP_H)_same.h $(REP_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DREP_SAME \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open string-fixed-padding:strip-nul
# and nul-width:whole-character.
NW_DEPS := tests/mission/nul_width.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/nul_width_test: tests/nul_width_test.c $(NW_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/nul_width_test_cxx: tests/nul_width_test.c $(NW_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs of tests/mission/unlisted-alarm.xtce, generated two ways
# (undefined 46): UA_DEFAULT_LEVEL and UA_WARNING choose the header.
UA_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
UA_SRC  := tests/unlisted_alarm_test.c
UA_H    := tests/mission/unlisted_alarm

$(BUILD)/ua_default_level_test: $(UA_SRC) $(UA_H)_default_level.h \
		$(UA_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUA_DEFAULT_LEVEL \
		$< $(RT_LIBS) -o $@

$(BUILD)/ua_default_level_test_cxx: $(UA_SRC) $(UA_H)_default_level.h \
		$(UA_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests \
		-DUA_DEFAULT_LEVEL -x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/ua_warning_test: $(UA_SRC) $(UA_H)_warning.h $(UA_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUA_WARNING $< \
		$(RT_LIBS) -o $@

$(BUILD)/ua_warning_test_cxx: $(UA_SRC) $(UA_H)_warning.h $(UA_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUA_WARNING \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs of tests/mission/string-leftover.xtce, generated with
# --resolve-open unused-bits:unchecked and unused-bits:must-be-zero
# (undefined 6): SL_UNCHECKED and SL_ZERO choose the header.
SL_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
SL_SRC  := tests/string_leftover_test.c
SL_H    := tests/mission/string_leftover

$(BUILD)/sl_unchecked_test: $(SL_SRC) $(SL_H)_unchecked.h $(SL_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DSL_UNCHECKED $< \
		$(RT_LIBS) -o $@

$(BUILD)/sl_unchecked_test_cxx: $(SL_SRC) $(SL_H)_unchecked.h $(SL_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DSL_UNCHECKED \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/sl_zero_test: $(SL_SRC) $(SL_H)_zero.h $(SL_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DSL_ZERO $< \
		$(RT_LIBS) -o $@

$(BUILD)/sl_zero_test_cxx: $(SL_SRC) $(SL_H)_zero.h $(SL_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DSL_ZERO \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open calibrated-rounding:half-up.
NR_DEPS := tests/mission/negative_raw.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/negative_raw_test: tests/negative_raw_test.c $(NR_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/negative_raw_test_cxx: tests/negative_raw_test.c $(NR_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open forward-condition:given-value.
FG_DEPS := tests/mission/forward_given.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/forward_given_test: tests/forward_given_test.c $(FG_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/forward_given_test_cxx: tests/forward_given_test.c $(FG_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open number-format-rounding:half-even.
NF_DEPS := tests/mission/number_format.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/number_format_test: tests/number_format_test.c $(NF_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/number_format_test_cxx: tests/number_format_test.c $(NF_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The codecs generated with --resolve-open
# multi-range-inside:normal-inside.
MRI_DEPS := tests/mission/multi_range_inside.h include/tcsxtce.h \
	$(TCSXTCE_LIB)

$(BUILD)/multi_range_inside_test: tests/multi_range_inside_test.c \
		$(MRI_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -o $@

$(BUILD)/multi_range_inside_test_cxx: tests/multi_range_inside_test.c \
		$(MRI_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The hook-failures codecs, generated with validity-effect:no-alarm and,
# prefixed hfw_, validity-effect:withhold.
# The test drives the run-time codec too, whose library holds the
# generated code's runtime as well.
HF_DEPS := tests/mission/hook_failures.h \
	tests/mission/hook_failures_withhold.h $(PARSE_DEPS)

$(BUILD)/hook_failures_test: tests/hook_failures_test.c $(HF_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(PARSE_LIBS) \
		-o $@

$(BUILD)/hook_failures_test_cxx: tests/hook_failures_test.c $(HF_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(PARSE_LIBS) -o $@

# The codecs of float types whose sizeInBits is narrower than their encoding.
FTS_DEPS := tests/mission/float_type_size.h include/tcsxtce.h $(TCSXTCE_LIB)

$(BUILD)/float_type_size_test: tests/float_type_size_test.c $(FTS_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests $< $(RT_LIBS) -lm \
		-o $@

$(BUILD)/float_type_size_test_cxx: tests/float_type_size_test.c \
		$(FTS_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -lm -o $@

# The codecs of tests/mission/algorithm-output-value.xtce, generated three
# ways (undefined 100): AOV_TYPED_RAW, AOV_DOUBLE_RAW and AOV_DOUBLE_ENG
# choose the header.
AOV_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
AOV_SRC  := tests/algorithm_output_value_test.c
AOV_H    := tests/mission/algorithm_output_value

$(BUILD)/aov_typed_raw_test: $(AOV_SRC) $(AOV_H)_typed_raw.h $(AOV_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DAOV_TYPED_RAW $< \
		$(RT_LIBS) -o $@

$(BUILD)/aov_typed_raw_test_cxx: $(AOV_SRC) $(AOV_H)_typed_raw.h \
		$(AOV_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DAOV_TYPED_RAW \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/aov_double_raw_test: $(AOV_SRC) $(AOV_H)_double_raw.h \
		$(AOV_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DAOV_DOUBLE_RAW $< \
		$(RT_LIBS) -o $@

$(BUILD)/aov_double_raw_test_cxx: $(AOV_SRC) $(AOV_H)_double_raw.h \
		$(AOV_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests \
		-DAOV_DOUBLE_RAW -x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/aov_double_eng_test: $(AOV_SRC) $(AOV_H)_double_eng.h \
		$(AOV_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DAOV_DOUBLE_ENG $< \
		$(RT_LIBS) -o $@

$(BUILD)/aov_double_eng_test_cxx: $(AOV_SRC) $(AOV_H)_double_eng.h \
		$(AOV_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests \
		-DAOV_DOUBLE_ENG -x c++ $< -x none $(RT_LIBS) -o $@

# The codecs of tests/mission/undefined-arithmetic.xtce, generated two
# ways (undefined 47): UAR_FAIL and UAR_FLOAT choose the header.
UAR_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
UAR_SRC  := tests/undefined_arithmetic_test.c
UAR_H    := tests/mission/undefined_arithmetic

$(BUILD)/ua_fail_test: $(UAR_SRC) $(UAR_H)_fail.h $(UAR_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUA_FAIL $< \
		$(RT_LIBS) -o $@

$(BUILD)/ua_fail_test_cxx: $(UAR_SRC) $(UAR_H)_fail.h $(UAR_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUA_FAIL \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/ua_float_test: $(UAR_SRC) $(UAR_H)_float.h $(UAR_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUA_FLOAT $< \
		$(RT_LIBS) -o $@

$(BUILD)/ua_float_test_cxx: $(UAR_SRC) $(UAR_H)_float.h $(UAR_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUA_FLOAT \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs of tests/mission/segment-bits.xtce, generated two ways
# (ambiguous 20): SB_FIRST and SB_LAST choose the header.
SB_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
SB_SRC  := tests/segment_bits_test.c
SB_H    := tests/mission/segment_bits

$(BUILD)/sb_first_test: $(SB_SRC) $(SB_H)_first.h $(SB_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DSB_FIRST $< \
		$(RT_LIBS) -o $@

$(BUILD)/sb_first_test_cxx: $(SB_SRC) $(SB_H)_first.h $(SB_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DSB_FIRST \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/sb_last_test: $(SB_SRC) $(SB_H)_last.h $(SB_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DSB_LAST $< \
		$(RT_LIBS) -o $@

$(BUILD)/sb_last_test_cxx: $(SB_SRC) $(SB_H)_last.h $(SB_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DSB_LAST \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs of tests/mission/percent-change-baseline.xtce, generated three
# ways (incomplete 22): PB_OLD, PB_NO_ALARM and PB_INFINITE choose the
# header.
PB_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
PB_SRC  := tests/percent_change_baseline_test.c
PB_H    := tests/mission/percent_change_baseline

$(BUILD)/pb_old_test: $(PB_SRC) $(PB_H)_old.h $(PB_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DPB_OLD $< \
		$(RT_LIBS) -o $@

$(BUILD)/pb_old_test_cxx: $(PB_SRC) $(PB_H)_old.h $(PB_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DPB_OLD \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/pb_no_alarm_test: $(PB_SRC) $(PB_H)_no_alarm.h $(PB_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DPB_NO_ALARM $< \
		$(RT_LIBS) -o $@

$(BUILD)/pb_no_alarm_test_cxx: $(PB_SRC) $(PB_H)_no_alarm.h $(PB_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DPB_NO_ALARM \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/pb_infinite_test: $(PB_SRC) $(PB_H)_infinite.h $(PB_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DPB_INFINITE $< \
		$(RT_LIBS) -o $@

$(BUILD)/pb_infinite_test_cxx: $(PB_SRC) $(PB_H)_infinite.h $(PB_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DPB_INFINITE \
		-x c++ $< -x none $(RT_LIBS) -o $@

# The codecs of tests/mission/change-unjudged.xtce, generated three ways
# (incomplete 19): UJ_NORMAL, UJ_NO_LEVEL and UJ_CARRY choose the header.
UJ_DEPS := include/tcsxtce.h $(TCSXTCE_LIB)
UJ_SRC  := tests/change_unjudged_test.c
UJ_H    := tests/mission/change_unjudged

$(BUILD)/uj_normal_test: $(UJ_SRC) $(UJ_H)_normal.h $(UJ_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUJ_NORMAL $< \
		$(RT_LIBS) -o $@

$(BUILD)/uj_normal_test_cxx: $(UJ_SRC) $(UJ_H)_normal.h $(UJ_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUJ_NORMAL \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/uj_no_level_test: $(UJ_SRC) $(UJ_H)_no_level.h $(UJ_DEPS) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUJ_NO_LEVEL $< \
		$(RT_LIBS) -o $@

$(BUILD)/uj_no_level_test_cxx: $(UJ_SRC) $(UJ_H)_no_level.h $(UJ_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUJ_NO_LEVEL \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/uj_carry_test: $(UJ_SRC) $(UJ_H)_carry.h $(UJ_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude -Itests -DUJ_CARRY $< \
		$(RT_LIBS) -o $@

$(BUILD)/uj_carry_test_cxx: $(UJ_SRC) $(UJ_H)_carry.h $(UJ_DEPS) \
		| $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -DUJ_CARRY \
		-x c++ $< -x none $(RT_LIBS) -o $@

$(BUILD)/packet_test_cxx: tests/packet_test.c ../examples/error-text.h \
		$(PKT_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -Itests -x c++ $< \
		-x none $(RT_LIBS) -o $@

# The XTCE digest, from libtcsxtce-parse, built both ways.
$(BUILD)/digest_tool: tests/digest_tool.c $(PARSE_DEPS) | $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< $(PARSE_LIBS) -o $@

$(BUILD)/digest_tool_cxx: tests/digest_tool.c $(PARSE_DEPS) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -x c++ $< -x none \
		$(PARSE_LIBS) -o $@

# Float conversions, from tcsxtce.h and libtcsxtce, built both ways.
$(BUILD)/float_tool: tests/float_tool.c include/tcsxtce.h $(TCSXTCE_LIB) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< $(RT_LIBS) -o $@

$(BUILD)/float_tool_cxx: tests/float_tool.c include/tcsxtce.h \
		$(TCSXTCE_LIB) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -x c++ $< -x none \
		$(RT_LIBS) -o $@

# Integers of 128 bits, from tcsxtce.h and libtcsxtce, built both ways.
$(BUILD)/int128_test: tests/int128_test.c include/tcsxtce.h $(TCSXTCE_LIB) \
		| $(BUILD)
	$(CC) -std=c11 $(CFLAGS) $(WARN) -Iinclude $< $(RT_LIBS) -o $@

$(BUILD)/int128_test_cxx: tests/int128_test.c include/tcsxtce.h \
		$(TCSXTCE_LIB) | $(BUILD)
	$(CXX) $(CXXSTD) $(CXXFLAGS) $(WARN) -Iinclude -x c++ $< -x none \
		$(RT_LIBS) -o $@

.PHONY: test
test: $(BUILD)/roundtrip_test $(BUILD)/c_api_test $(BUILD)/observe_test \
      $(BUILD)/observe_test_cxx $(BUILD)/dyn_test $(BUILD)/dyn_test_cxx \
      $(BUILD)/cvt_test $(BUILD)/cvt_test_cxx $(BUILD)/cvt_wrapper_test \
      $(BUILD)/packet_test $(BUILD)/packet_test_cxx \
      $(BUILD)/assigned_test $(BUILD)/assigned_test_cxx \
      $(BUILD)/check_span_test $(BUILD)/check_span_test_cxx \
      $(BUILD)/checksum_readings_test \
      $(BUILD)/checksum_readings_test_cxx \
      $(BUILD)/remainder_reflect_test $(BUILD)/remainder_reflect_test_cxx \
      $(BUILD)/little_endian_crc_test $(BUILD)/little_endian_crc_test_cxx \
      $(BUILD)/type_width_test $(BUILD)/type_width_test_cxx \
      $(BUILD)/int_float_cal_test $(BUILD)/int_float_cal_test_cxx \
      $(BUILD)/repeat_each_test $(BUILD)/repeat_each_test_cxx \
      $(BUILD)/repeat_same_test $(BUILD)/repeat_same_test_cxx \
      $(BUILD)/nul_width_test $(BUILD)/nul_width_test_cxx \
      $(BUILD)/ua_default_level_test $(BUILD)/ua_default_level_test_cxx \
      $(BUILD)/ua_warning_test $(BUILD)/ua_warning_test_cxx \
      $(BUILD)/negative_raw_test $(BUILD)/negative_raw_test_cxx \
      $(BUILD)/forward_given_test $(BUILD)/forward_given_test_cxx \
      $(BUILD)/number_format_test $(BUILD)/number_format_test_cxx \
      $(BUILD)/float_type_size_test $(BUILD)/float_type_size_test_cxx \
      $(BUILD)/multi_range_inside_test \
      $(BUILD)/multi_range_inside_test_cxx \
      $(BUILD)/hook_failures_test $(BUILD)/hook_failures_test_cxx \
      $(BUILD)/int128_test $(BUILD)/int128_test_cxx \
      $(BUILD)/aov_typed_raw_test $(BUILD)/aov_typed_raw_test_cxx \
      $(BUILD)/aov_double_raw_test $(BUILD)/aov_double_raw_test_cxx \
      $(BUILD)/aov_double_eng_test $(BUILD)/aov_double_eng_test_cxx \
      $(BUILD)/ua_fail_test $(BUILD)/ua_fail_test_cxx \
      $(BUILD)/ua_float_test $(BUILD)/ua_float_test_cxx \
      $(BUILD)/sb_first_test $(BUILD)/sb_first_test_cxx \
      $(BUILD)/sb_last_test $(BUILD)/sb_last_test_cxx \
      $(BUILD)/uj_normal_test $(BUILD)/uj_normal_test_cxx \
      $(BUILD)/uj_no_level_test $(BUILD)/uj_no_level_test_cxx \
      $(BUILD)/uj_carry_test $(BUILD)/uj_carry_test_cxx \
      $(BUILD)/pb_old_test $(BUILD)/pb_old_test_cxx \
      $(BUILD)/pb_no_alarm_test $(BUILD)/pb_no_alarm_test_cxx \
      $(BUILD)/pb_infinite_test $(BUILD)/pb_infinite_test_cxx \
      $(BUILD)/sl_unchecked_test $(BUILD)/sl_unchecked_test_cxx \
      $(BUILD)/sl_zero_test $(BUILD)/sl_zero_test_cxx
	$(BUILD)/roundtrip_test $(SAMPLES)
	$(BUILD)/c_api_test
	$(BUILD)/observe_test
	$(BUILD)/observe_test_cxx
	$(BUILD)/dyn_test ../tests/mission
	$(BUILD)/dyn_test_cxx ../tests/mission
	$(BUILD)/cvt_test ../tests/mission
	$(BUILD)/cvt_test_cxx ../tests/mission
	$(BUILD)/cvt_wrapper_test ../tests/mission
	$(BUILD)/packet_test
	$(BUILD)/packet_test_cxx
	$(BUILD)/assigned_test
	$(BUILD)/assigned_test_cxx
	$(BUILD)/check_span_test
	$(BUILD)/check_span_test_cxx
	$(BUILD)/checksum_readings_test
	$(BUILD)/checksum_readings_test_cxx
	$(BUILD)/remainder_reflect_test
	$(BUILD)/remainder_reflect_test_cxx
	$(BUILD)/little_endian_crc_test
	$(BUILD)/little_endian_crc_test_cxx
	$(BUILD)/type_width_test
	$(BUILD)/type_width_test_cxx
	$(BUILD)/int_float_cal_test
	$(BUILD)/int_float_cal_test_cxx
	$(BUILD)/repeat_each_test
	$(BUILD)/repeat_each_test_cxx
	$(BUILD)/repeat_same_test
	$(BUILD)/repeat_same_test_cxx
	$(BUILD)/nul_width_test
	$(BUILD)/nul_width_test_cxx
	$(BUILD)/ua_default_level_test
	$(BUILD)/ua_default_level_test_cxx
	$(BUILD)/ua_warning_test
	$(BUILD)/ua_warning_test_cxx
	$(BUILD)/negative_raw_test
	$(BUILD)/negative_raw_test_cxx
	$(BUILD)/forward_given_test
	$(BUILD)/forward_given_test_cxx
	$(BUILD)/number_format_test
	$(BUILD)/number_format_test_cxx
	$(BUILD)/float_type_size_test
	$(BUILD)/float_type_size_test_cxx
	$(BUILD)/multi_range_inside_test
	$(BUILD)/multi_range_inside_test_cxx
	$(BUILD)/hook_failures_test ../tests/mission
	$(BUILD)/hook_failures_test_cxx ../tests/mission
	$(BUILD)/int128_test
	$(BUILD)/int128_test_cxx
	$(BUILD)/aov_typed_raw_test
	$(BUILD)/aov_typed_raw_test_cxx
	$(BUILD)/aov_double_raw_test
	$(BUILD)/aov_double_raw_test_cxx
	$(BUILD)/aov_double_eng_test
	$(BUILD)/aov_double_eng_test_cxx
	$(BUILD)/ua_fail_test
	$(BUILD)/ua_fail_test_cxx
	$(BUILD)/ua_float_test
	$(BUILD)/ua_float_test_cxx
	$(BUILD)/sb_first_test
	$(BUILD)/sb_first_test_cxx
	$(BUILD)/sb_last_test
	$(BUILD)/sb_last_test_cxx
	$(BUILD)/uj_normal_test
	$(BUILD)/uj_normal_test_cxx
	$(BUILD)/uj_no_level_test
	$(BUILD)/uj_no_level_test_cxx
	$(BUILD)/uj_carry_test
	$(BUILD)/uj_carry_test_cxx
	$(BUILD)/pb_old_test
	$(BUILD)/pb_old_test_cxx
	$(BUILD)/pb_no_alarm_test
	$(BUILD)/pb_no_alarm_test_cxx
	$(BUILD)/pb_infinite_test
	$(BUILD)/pb_infinite_test_cxx
	$(BUILD)/sl_unchecked_test
	$(BUILD)/sl_unchecked_test_cxx
	$(BUILD)/sl_zero_test
	$(BUILD)/sl_zero_test_cxx

$(BUILD):
	mkdir -p $@

# The C and C++ interfaces' documentation, as HTML, made by Doxygen from
# include/tcsxtce.h and tcsccsds's header, as Doxyfile says, into
# $(DOC_DIR)/c/html.
.PHONY: embedded-docs
embedded-docs:
	mkdir -p $(DOC_DIR)/c
	DOC_DIR=$(DOC_DIR) doxygen Doxyfile

.PHONY: clean
clean:
	rm -rf $(BUILD)
