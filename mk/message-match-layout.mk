# Test group MML: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Messages told apart by a parameter their containers lay out
# (incomplete 21). Its Rust is generated with --resolve-open
# message-match-layout:each-candidate, for
# rust/tests/message_match_layout.rs, which generates its C and Python
# itself.
MML      := tests/mission/message-match-layout.xtce
MML_RES  := message-match-layout:each-candidate,message-container:with-base
MML_GEN  := rust/tests/mission/message_match_layout.rs

GROUP_GEN += $(MML_GEN)
RUST_DEPS += $(MML_GEN)

$(MML_GEN): $(MML) $(TCS_XTCE)
	$(TCS_XTCE) $(MML) --source-name $(MML) $@ --lang rust \
		--resolve-open $(MML_RES)
