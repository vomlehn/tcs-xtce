# Test group CN: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# An alarm with a context alarm and no DefaultAlarm, read where the
# context doesn't hold (incomplete 42). Its Rust is generated with
# context-none-active:normal and with context-none-active:no-level, for
# rust/tests/context_none_active.rs.
CN       := tests/mission/context-none-active.xtce
CN_TOOL  := $(TCS_XTCE) $(CN) --source-name $(CN)
CN_GEN   := rust/tests/mission/context_none_normal.rs \
            rust/tests/mission/context_none_no_level.rs

GROUP_GEN += $(CN_GEN)
RUST_DEPS += $(CN_GEN)

$(CN_GEN) &: $(CN) $(TCS_XTCE)
	$(CN_TOOL) rust/tests/mission/context_none_normal.rs --lang rust \
		--resolve-open context-none-active:normal
	$(CN_TOOL) rust/tests/mission/context_none_no_level.rs --lang rust \
		--resolve-open context-none-active:no-level
	@touch $(CN_GEN)
