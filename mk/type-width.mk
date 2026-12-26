# Test group TW: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Calibrated integer types narrower than their fields, for decoding's check
# that a calibrated value fits its type's own sizeInBits and signed. Its
# Rust and C are generated with calibrated-rounding:half-away,
# wide-calibration:double and calibrator-inverse:invert, as the encoders'
# tests pack values from their engineering values (undefined 158), for
# rust/tests/type_width.rs and cpp/tests/type_width_test.c; the Rust test
# generates its Python itself.
TW       := tests/mission/type-width.xtce
TW_RES   := calibrated-rounding:half-away,wide-calibration:double
TW_RES   := $(TW_RES),calibrator-inverse:invert
TW_GEN   := rust/tests/mission/type_width.rs cpp/tests/mission/type_width.h

GROUP_GEN += $(TW_GEN)
RUST_DEPS += $(TW_GEN)
CPP_DEPS += $(TW_GEN)

$(TW_GEN) &: $(TW) $(TCS_XTCE)
	$(TCS_XTCE) $(TW) --source-name $(TW) rust/tests/mission/type_width.rs \
		--lang rust --resolve-open $(TW_RES)
	$(TCS_XTCE) $(TW) --source-name $(TW) cpp/tests/mission/type_width.h \
		--lang c --resolve-open $(TW_RES)
	@touch $(TW_GEN)
