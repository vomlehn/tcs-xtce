# Test group UNPL: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Commands whose entries' include conditions compare an argument no entry
# places (undefined 171). Its Rust is generated with --resolve-open
# condition-unplaced-argument:argument-value, argument-no-value:zero,
# fixed-value-check:ignore, forward-condition:given-value (contradictory
# 79, for Tail) and base-assignments:optional, for
# rust/tests/condition_unplaced_argument.rs, which generates its C and
# Python itself.
UNPL     := tests/mission/unplaced-argument.xtce
UNPL_RES := condition-unplaced-argument:argument-value
UNPL_RES := $(UNPL_RES),argument-no-value:zero,fixed-value-check:ignore
UNPL_RES := $(UNPL_RES),forward-condition:given-value
UNPL_RES := $(UNPL_RES),base-assignments:optional
UNPL_GEN := rust/tests/mission/unplaced_argument.rs

GROUP_GEN += $(UNPL_GEN)
RUST_DEPS += $(UNPL_GEN)

$(UNPL_GEN): $(UNPL) $(TCS_XTCE)
	$(TCS_XTCE) $(UNPL) --source-name $(UNPL) $(UNPL_GEN) --lang rust \
		--resolve-open $(UNPL_RES)
