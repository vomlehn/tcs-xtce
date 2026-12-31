# Test group NR: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Float types held in unsigned integer encodings through a calibrator, for
# encoding's check that a raw value which rounds below 0 is out of range
# under calibrated-rounding:half-up as under the others, and an unsigned
# integer type with a calibrator, for decoding's. Its Rust and C are
# generated with calibrated-rounding:half-up, with
# calibrator-inverse:invert, as the tests pack the values from their
# engineering values (undefined 158), and with
# float-type-size:encoding-size, as its float types leave sizeInBits to its
# default and their calibrators decide (ambiguous 25), for
# rust/tests/negative_raw.rs and cpp/tests/negative_raw_test.c; the Rust
# test generates its Python itself.
NR       := tests/mission/negative-raw.xtce
NR_RES   := calibrated-rounding:half-up,calibrator-inverse:invert
NR_RES   := $(NR_RES),float-type-size:encoding-size
NR_GEN   := rust/tests/mission/negative_raw.rs \
            cpp/tests/mission/negative_raw.h

GROUP_GEN += $(NR_GEN)
RUST_DEPS += $(NR_GEN)
CPP_DEPS += $(NR_GEN)

$(NR_GEN) &: $(NR) $(TCS_XTCE)
	$(TCS_XTCE) $(NR) --source-name $(NR) \
		rust/tests/mission/negative_raw.rs --lang rust \
		--resolve-open $(NR_RES)
	$(TCS_XTCE) $(NR) --source-name $(NR) cpp/tests/mission/negative_raw.h \
		--lang c --resolve-open $(NR_RES)
	@touch $(NR_GEN)
