# Test group USZ: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Derived containers laid over one another, one with a SizeInBits of its
# own, for --resolve-open union-size (incomplete 41). Its Rust is
# generated with union-size:declared-size, for rust/tests/union_size.rs,
# which generates its C and Python itself. USZ_RES names the readings of
# the other issues the mission reaches: the overlay (contradictory 22), a
# size from a value that may be less than the entries (incomplete 36),
# and padding that must be zero (undefined 6).
USZ      := tests/mission/union-size.xtce
USZ_RES  := dynamic-match:overlay,size-overrun:runtime-error
USZ_RES  := $(USZ_RES),unused-bits:must-be-zero
USZ_GEN  := rust/tests/mission/union_size.rs

GROUP_GEN += $(USZ_GEN)
RUST_DEPS += $(USZ_GEN)

$(USZ_GEN): $(USZ) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(USZ) --source-name $(USZ) $@ --lang rust \
		--resolve-open $(USZ_RES),union-size:declared-size
	@touch $@
