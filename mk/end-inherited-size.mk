# Test group EIS: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Entries located from the end of a packet whose size its base
# container's BinaryEncoding gives, with entries after them. Its Rust is
# generated with this version's defaults, for
# rust/tests/end_inherited_size.rs, which generates its C and Python
# itself.
EIS     := tests/mission/end-inherited-size.xtce
EIS_GEN := rust/tests/mission/end_inherited_size.rs

GROUP_GEN += $(EIS_GEN)
RUST_DEPS += $(EIS_GEN)

$(EIS_GEN): $(EIS) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(EIS) --source-name $(EIS) $(EIS_GEN) --lang rust
	@touch $(EIS_GEN)
