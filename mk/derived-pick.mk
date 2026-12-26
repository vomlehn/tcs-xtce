# Test group PICK: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission of containers derived from one whose criteria may hold
# together, and of one whose criteria compare its own entries. Its Rust is
# generated with --resolve-open forward-condition:decode-then-test,
# non-abstract-base:derived and each of derived-match's first and
# most-derived, for rust/tests/derived_pick.rs, which generates its C and
# Python itself.
PICK      := tests/mission/derived-pick.xtce
PICK_TOOL := $(TCS_XTCE) $(PICK) --source-name $(PICK)
PICK_RES  := --resolve-open \
	     forward-condition:decode-then-test,non-abstract-base:derived
PICK_GEN  := rust/tests/mission/derived_first.rs \
             rust/tests/mission/derived_deepest.rs

GROUP_GEN += $(PICK_GEN)
RUST_DEPS += $(PICK_GEN)

$(PICK_GEN) &: $(PICK) $(TCS_XTCE)
	$(PICK_TOOL) rust/tests/mission/derived_first.rs --lang rust \
		$(PICK_RES),derived-match:first
	$(PICK_TOOL) rust/tests/mission/derived_deepest.rs --lang rust \
		$(PICK_RES),derived-match:most-derived
	@touch $(PICK_GEN)
