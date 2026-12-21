# Test group UAR: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# tests/mission/undefined-arithmetic.xtce, whose operations XTCE leaves
# undefined (undefined 47), generated as Rust and C under
# undefined-arithmetic:runtime-error and float-result, for
# rust/tests/undefined_arithmetic.rs and
# cpp/tests/undefined_arithmetic_test.c to run; the Rust test generates its
# Python itself.
UAR       := tests/mission/undefined-arithmetic.xtce
UAR_LIBM  := calibration-precision:libm,calibrator-this:raw
UAR_RES   := $(UAR_LIBM),calibrated-rounding:half-away
UAR_FAIL  := undefined-arithmetic:runtime-error
UAR_FLOAT := undefined-arithmetic:float-result
UAR_GEN   := rust/tests/mission/undefined_arithmetic_fail.rs \
             rust/tests/mission/undefined_arithmetic_float.rs \
             cpp/tests/mission/undefined_arithmetic_fail.h \
             cpp/tests/mission/undefined_arithmetic_float.h

GROUP_GEN += $(UAR_GEN)
RUST_DEPS += $(UAR_GEN)
CPP_DEPS += $(UAR_GEN)

$(UAR_GEN) &: $(UAR) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		$(TCS_XTCE) $(UAR) --source-name $(UAR) \
			$$dir/undefined_arithmetic_fail.$$ext --lang $$lang \
			--resolve-open $(UAR_RES),$(UAR_FAIL) \
			&& \
		$(TCS_XTCE) $(UAR) --source-name $(UAR) \
			$$dir/undefined_arithmetic_float.$$ext --lang $$lang \
			--resolve-open $(UAR_RES),$(UAR_FLOAT) \
			|| exit 1; \
	done
	@touch $(UAR_GEN)
