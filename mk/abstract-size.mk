# Test group ASZ: its mission's variables, its generating rules, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# An abstract container with a SizeInBits, included with the containers
# derived from it, for --resolve-open inherited-size (ambiguous 9). Its
# Rust is generated under inherited-size:inherit-literally and
# not-inherited, for rust/tests/abstract_size.rs, which generates its C
# and Python itself. ASZ_RES names the reading of the other issue the
# mission reaches: padding must be zero (undefined 6).
ASZ     := tests/mission/abstract-size.xtce
ASZ_RES := unused-bits:must-be-zero
ASZ_LIT := rust/tests/mission/abstract_size_literal.rs
ASZ_NOT := rust/tests/mission/abstract_size_not.rs

GROUP_GEN += $(ASZ_LIT) $(ASZ_NOT)
RUST_DEPS += $(ASZ_LIT) $(ASZ_NOT)

$(ASZ_LIT): $(ASZ) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(ASZ) --source-name $(ASZ) $@ --lang rust \
		--resolve-open $(ASZ_RES),inherited-size:inherit-literally
	@touch $@

$(ASZ_NOT): $(ASZ) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(ASZ) --source-name $(ASZ) $@ --lang rust \
		--resolve-open $(ASZ_RES),inherited-size:not-inherited
	@touch $@
