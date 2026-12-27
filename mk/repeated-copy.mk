# Test group RCPY: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# Comparisons on a parameter that a RepeatEntry lays out several times,
# which read the one copy instance 0 names (contradictory 28). Its Rust
# is generated with --resolve-open instance-zero:last and the readings
# its containers need, for rust/tests/instance_zero_copies.rs, which
# generates its C and Python itself.
RCPY     := tests/mission/repeated-copy.xtce
RCPY_RES := instance-zero:last,string-fixed-padding:keep-padding
RCPY_RES := $(RCPY_RES),repeat-count:count-all,repeat-encode:each-copy
RCPY_GEN := rust/tests/mission/repeated_copy.rs

GROUP_GEN += $(RCPY_GEN)
RUST_DEPS += $(RCPY_GEN)

$(RCPY_GEN): $(RCPY) $(TCS_XTCE)
	$(TCS_XTCE) $(RCPY) --source-name $(RCPY) $(RCPY_GEN) --lang rust \
		--resolve-open $(RCPY_RES)
