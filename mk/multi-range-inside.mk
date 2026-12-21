# Test group MRI: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# An AlarmMultiRanges with a range of the outside form whose middle no
# other range covers (ambiguous 26). Its Rust and C are generated with
# multi-range-inside:normal-inside, for rust/tests/multi_range_inside.rs and
# cpp/tests/multi_range_inside_test.c; the Rust test generates its Python
# itself.
MRI      := tests/mission/multi-range-inside.xtce
MRI_RES  := multi-range-inside:normal-inside,alarm-bounds:bound-in-alarm
MRI_GEN  := rust/tests/mission/multi_range_inside.rs \
            cpp/tests/mission/multi_range_inside.h

GROUP_GEN += $(MRI_GEN)
RUST_DEPS += $(MRI_GEN)
CPP_DEPS += $(MRI_GEN)

$(MRI_GEN) &: $(MRI) $(TCS_XTCE)
	$(TCS_XTCE) $(MRI) --source-name $(MRI) \
		rust/tests/mission/multi_range_inside.rs --lang rust \
		--resolve-open $(MRI_RES)
	$(TCS_XTCE) $(MRI) --source-name $(MRI) \
		cpp/tests/mission/multi_range_inside.h --lang c \
		--resolve-open $(MRI_RES)
	@touch $(MRI_GEN)
