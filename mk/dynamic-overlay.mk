# Test group OVER: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# The Green Book's pattern with dynamic secondary header matching, read
# with --resolve-open dynamic-match:overlay and derived-match:first. Its
# C and Python are generated in rust/tests/dynamic_overlay.rs.
OVER     := tests/mission/dynamic-overlay.xtce
OVER_RES := dynamic-match:overlay,derived-match:first
OVER_GEN := rust/tests/mission/dynamic_overlay.rs

GROUP_GEN += $(OVER_GEN)
RUST_DEPS += $(OVER_GEN)

$(OVER_GEN): $(OVER) $(TCS_XTCE)
	$(TCS_XTCE) $(OVER) --source-name $(OVER) $@ --lang rust \
		--resolve-open $(OVER_RES)
