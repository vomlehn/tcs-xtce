# Test group ASP: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of its
# own so that adding a group never edits a line another group edits.

# Commands whose ArgumentAssignments name elements and members of arguments
# (X.m, Y[0]), which together fix each argument whole. rust/tests/
# assign_parts.rs runs the generated Rust, and generates and runs the C and
# Python itself.
ASP      := tests/mission/assign-parts.xtce
ASP_GEN  := rust/tests/mission/assign_parts.rs

GROUP_GEN += $(ASP_GEN)
RUST_DEPS += $(ASP_GEN)

$(ASP_GEN) &: $(ASP) $(TCS_XTCE)
	$(TCS_XTCE) $(ASP) --source-name $(ASP) $(ASP_GEN) --lang rust
	@touch $(ASP_GEN)
