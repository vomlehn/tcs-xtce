# Test group BA: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A binary parameter with an alarm, whose generated Rust once moved the
# value out of the packet to find its level. Its Rust is generated with
# and without dynamic allocations, for rust/tests/binary_alarm.rs, which
# generates its C and Python itself.
BA       := tests/mission/binary-alarm.xtce
BA_GEN   := rust/tests/mission/binary_alarm.rs \
            rust/tests/mission/binary_alarm_fixed.rs

GROUP_GEN += $(BA_GEN)
RUST_DEPS += $(BA_GEN)

$(BA_GEN) &: $(BA) $(TCS_XTCE)
	$(TCS_XTCE) $(BA) --source-name $(BA) \
		rust/tests/mission/binary_alarm.rs --lang rust
	$(TCS_XTCE) $(BA) --source-name $(BA) \
		rust/tests/mission/binary_alarm_fixed.rs --lang rust \
		--dynamic-allocations false
	@touch $(BA_GEN)
