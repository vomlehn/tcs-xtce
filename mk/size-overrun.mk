# Test group SOV: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Containers whose entries may take more bits than their SizeInBits, for
# --resolve-open size-overrun (incomplete 36). Its Rust is generated with
# size-overrun:runtime-error and entries-win, for
# rust/tests/size_overrun.rs, which generates its C and Python itself.
# SOV_RES names the reading of the other issue the mission reaches: the
# padding up to a size goes unchecked (undefined 6).
SOV      := tests/mission/size-overrun.xtce
SOV_RES  := unused-bits:unchecked
SOV_GEN  := rust/tests/mission/size_overrun_runtime.rs \
            rust/tests/mission/size_overrun_entries.rs

GROUP_GEN += $(SOV_GEN)
RUST_DEPS += $(SOV_GEN)

$(SOV_GEN) &: $(SOV) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(SOV) --source-name $(SOV) \
		rust/tests/mission/size_overrun_runtime.rs --lang rust \
		--resolve-open $(SOV_RES),size-overrun:runtime-error
	$(TCS_XTCE) $(SOV) --source-name $(SOV) \
		rust/tests/mission/size_overrun_entries.rs --lang rust \
		--resolve-open $(SOV_RES),size-overrun:entries-win
	@touch $(SOV_GEN)
