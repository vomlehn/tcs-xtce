# Test group SL: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Strings whose size another value gives, with space left after their
# content (undefined 6). Its Rust and C are generated with
# --resolve-open unused-bits:unchecked and unused-bits:must-be-zero, for
# rust/tests/string_leftover.rs and cpp/tests/string_leftover_test.c;
# the Rust test generates its Python itself.
SL       := tests/mission/string-leftover.xtce
SL_SIZES := string-size-includes:counted-in,size-tag-unit:bytes
SL_RES   := string-sizes:tag-or-terminator,$(SL_SIZES)
SL_GEN   := rust/tests/mission/string_leftover_unchecked.rs \
            rust/tests/mission/string_leftover_zero.rs \
            cpp/tests/mission/string_leftover_unchecked.h \
            cpp/tests/mission/string_leftover_zero.h

GROUP_GEN += $(SL_GEN)
RUST_DEPS += $(SL_GEN)
CPP_DEPS += $(SL_GEN)

$(SL_GEN) &: $(SL) $(TCS_XTCE)
	for lang in rust c; do \
		if [ $$lang = rust ]; then \
			dir=rust/tests/mission ext=rs; \
		else \
			dir=cpp/tests/mission ext=h; \
		fi; \
		$(TCS_XTCE) $(SL) --source-name $(SL) \
			$$dir/string_leftover_unchecked.$$ext --lang $$lang \
			--resolve-open $(SL_RES),unused-bits:unchecked && \
		$(TCS_XTCE) $(SL) --source-name $(SL) \
			$$dir/string_leftover_zero.$$ext --lang $$lang \
			--resolve-open $(SL_RES),unused-bits:must-be-zero || \
		exit 1; \
	done
	@touch $(SL_GEN)
