# Test group AI: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A fixed frame stream with an AutoInvert (ambiguous 114). Its Rust is
# generated with --resolve-open auto-invert-count:failed-verify and
# auto-invert-lock-loss:revert, for rust/tests/auto_invert.rs, which
# generates its C and Python itself.
AI       := tests/mission/auto-invert.xtce
AI_RES   := sync-check:consecutive,auto-invert-count:failed-verify
AI_RES   := $(AI_RES),auto-invert-lock-loss:revert
AI_RES   := $(AI_RES),frames-given:from-locking-frame
AI_GEN   := rust/tests/mission/auto_invert.rs

GROUP_GEN += $(AI_GEN)
RUST_DEPS += $(AI_GEN)

$(AI_GEN): $(AI) $(TCS_XTCE)
	$(TCS_XTCE) $(AI) --source-name $(AI) $@ --lang rust \
		--resolve-open $(AI_RES)
