# Test group AO: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission whose algorithms' outputs are of an integer, an enumerated and
# a boolean type, which --resolve-open algorithm-output:typed makes values
# of those types (undefined 48). Its Rust is generated rounding towards
# zero (calibrated-rounding:half-up), half away from zero and half to even,
# for rust/tests/algorithm_output.rs to run; that test generates its C and
# Python itself.
AO       := tests/mission/algorithm-output.xtce
# Ranged's ValidRange is read as tcs-xtce 0 read it (contradictory 34),
# and its booleans true or false (ambiguous 22).
AO_RES   := algorithm-output:typed,valid-range:runtime-error
AO_RES   := $(AO_RES),boolean-value:boolean,algorithm-output-value:raw
AO_GEN   := rust/tests/mission/algorithm_output_trunc.rs \
            rust/tests/mission/algorithm_output_half_away.rs \
            rust/tests/mission/algorithm_output_half_even.rs

GROUP_GEN += $(AO_GEN)
RUST_DEPS += $(AO_GEN)

$(AO_GEN) &: $(AO) $(TCS_XTCE)
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_trunc.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-up
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_half_away.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-away
	$(TCS_XTCE) $(AO) --source-name $(AO) \
		rust/tests/mission/algorithm_output_half_even.rs --lang rust \
		--resolve-open $(AO_RES),calibrated-rounding:half-even
	@touch $(AO_GEN)
