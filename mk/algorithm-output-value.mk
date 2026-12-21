# Test group AOV: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission whose algorithms' outputs are of types whose raw and
# engineering values differ: a calibrated integer, calibrated floats and an
# enumeration (undefined 100). Its Rust is generated with --resolve-open
# algorithm-output-value:raw under algorithm-output:typed and
# algorithm-output:double, and with algorithm-output-value:engineering
# under algorithm-output:double, for rust/tests/algorithm_output_value.rs
# to run, and its C the same three ways, for
# cpp/tests/algorithm_output_value_test.c; the Rust test generates its
# Python itself. AoMode's type lists no label for most of its values, read
# as failing at run time (undefined 13).
AOV      := tests/mission/algorithm-output-value.xtce
AOV_RES  := unlisted-enum:runtime-error,calibrated-rounding:half-away
AOV_TYPED  := algorithm-output:typed
AOV_DOUBLE := algorithm-output:double
AOV_RAW  := algorithm-output-value:raw
AOV_ENG  := algorithm-output-value:engineering
AOV_GEN  := rust/tests/mission/algorithm_output_value_typed_raw.rs \
            rust/tests/mission/algorithm_output_value_double_raw.rs \
            rust/tests/mission/algorithm_output_value_double_eng.rs \
            cpp/tests/mission/algorithm_output_value_typed_raw.h \
            cpp/tests/mission/algorithm_output_value_double_raw.h \
            cpp/tests/mission/algorithm_output_value_double_eng.h

GROUP_GEN += $(AOV_GEN)
RUST_DEPS += $(AOV_GEN)
CPP_DEPS += $(AOV_GEN)

$(AOV_GEN) &: $(AOV) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_typed_raw.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_TYPED),$(AOV_RAW) && \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_double_raw.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_DOUBLE),$(AOV_RAW) && \
		$(TCS_XTCE) $(AOV) --source-name $(AOV) \
			$$dir/algorithm_output_value_double_eng.$$ext \
			--lang $$lang \
			--resolve-open $(AOV_RES),$(AOV_DOUBLE),$(AOV_ENG) || \
		exit 1; \
	done
	@touch $(AOV_GEN)
