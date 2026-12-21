# Test group AAS: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Commands whose packets hold part of an array argument. Its Rust is
# generated for rust/tests/array_arg_subset.rs, which generates its C and
# Python itself: with the last index fastest, with the first fastest, and
# with the last fastest and no allocation.
AAS      := tests/mission/array-arg-subset.xtce
AAS_RES  := argument-no-value:zero,array-order
AAS_GEN  := rust/tests/mission/array_arg_subset.rs \
            rust/tests/mission/array_arg_subset_cm.rs \
            rust/tests/mission/array_arg_subset_fixed.rs

GROUP_GEN += $(AAS_GEN)
RUST_DEPS += $(AAS_GEN)

$(AAS_GEN) &: $(AAS) $(TCS_XTCE)
	$(TCS_XTCE) $(AAS) --source-name $(AAS) \
		rust/tests/mission/array_arg_subset.rs --lang rust \
		--resolve-open $(AAS_RES):row-major
	$(TCS_XTCE) $(AAS) --source-name $(AAS) \
		rust/tests/mission/array_arg_subset_cm.rs --lang rust \
		--resolve-open $(AAS_RES):column-major
	$(TCS_XTCE) $(AAS) --source-name $(AAS) \
		rust/tests/mission/array_arg_subset_fixed.rs --lang rust \
		--resolve-open $(AAS_RES):row-major --dynamic-allocations false
	@touch $(AAS_GEN)
