# Test group FG: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Commands whose argument entries have include conditions, one comparing
# an argument whose entry comes after it (contradictory 79). Its Rust and
# C are generated with --resolve-open
# forward-argument-condition:given-value and argument-no-value:zero, for
# rust/tests/forward_given.rs and cpp/tests/forward_given_test.c; the Rust
# test generates its Python itself.
FG       := tests/mission/forward-given.xtce
FG_RES   := forward-argument-condition:given-value,argument-no-value:zero
FG_GEN   := rust/tests/mission/forward_given.rs \
            cpp/tests/mission/forward_given.h

GROUP_GEN += $(FG_GEN)
RUST_DEPS += $(FG_GEN)
CPP_DEPS += $(FG_GEN)

$(FG_GEN) &: $(FG) $(TCS_XTCE)
	$(TCS_XTCE) $(FG) --source-name $(FG) \
		rust/tests/mission/forward_given.rs --lang rust \
		--resolve-open $(FG_RES)
	$(TCS_XTCE) $(FG) --source-name $(FG) \
		cpp/tests/mission/forward_given.h --lang c \
		--resolve-open $(FG_RES)
	@touch $(FG_GEN)
