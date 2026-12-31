# Test group MRO: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Raw values read with useCalibratedValue="false", by a
# MathOperationCalibrator's operand and a MathAlgorithm's input. Its Rust
# is generated with --resolve-open calibrated-rounding:half-up, and
# calibrator-inverse:invert, as the test packs X from its engineering value
# (undefined 158), and float-type-size:encoding-size, as its float types
# leave sizeInBits to its default and their calibrators decide (ambiguous
# 25), for rust/tests/math_raw_operand.rs, which generates its C and
# Python itself.
MRO      := tests/mission/math-raw-operand.xtce
MRO_RES  := calibrated-rounding:half-up,calibrator-inverse:invert
MRO_RES  := $(MRO_RES),float-type-size:encoding-size
MRO_GEN  := rust/tests/mission/math_raw_operand.rs

GROUP_GEN += $(MRO_GEN)
RUST_DEPS += $(MRO_GEN)

$(MRO_GEN): $(MRO) $(TCS_XTCE)
	$(TCS_XTCE) $(MRO) --source-name $(MRO) $@ --lang rust \
		--resolve-open $(MRO_RES)
