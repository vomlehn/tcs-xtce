# Test group UJ: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Change alarms over a span of two samples, read with --resolve-open
# change-sample-span:decimate, so that samples fall between those judged
# (incomplete 19). Its Rust and C are generated with change-unjudged:normal,
# no-level and carry-previous, for rust/tests/change_unjudged.rs and
# cpp/tests/change_unjudged_test.c.
UJ       := tests/mission/change-unjudged.xtce
UJ_TOOL  := $(TCS_XTCE) $(UJ) --source-name $(UJ)
UJ_RES   := change-sample-span:decimate,change-too-few:normal
UJ_GEN   := rust/tests/mission/change_unjudged_normal.rs \
            rust/tests/mission/change_unjudged_no_level.rs \
            rust/tests/mission/change_unjudged_carry.rs \
            cpp/tests/mission/change_unjudged_normal.h \
            cpp/tests/mission/change_unjudged_no_level.h \
            cpp/tests/mission/change_unjudged_carry.h

GROUP_GEN += $(UJ_GEN)
RUST_DEPS += $(UJ_GEN)
CPP_DEPS += $(UJ_GEN)

$(UJ_GEN) &: $(UJ) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		$(UJ_TOOL) $$dir/change_unjudged_normal.$$ext --lang $$lang \
			--resolve-open $(UJ_RES),change-unjudged:normal && \
		$(UJ_TOOL) $$dir/change_unjudged_no_level.$$ext --lang $$lang \
			--resolve-open $(UJ_RES),change-unjudged:no-level && \
		$(UJ_TOOL) $$dir/change_unjudged_carry.$$ext --lang $$lang \
			--resolve-open \
			$(UJ_RES),change-unjudged:carry-previous || \
		exit 1; \
	done
	@touch $(UJ_GEN)
