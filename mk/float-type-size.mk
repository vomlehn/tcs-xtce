# Test group FTS: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Float types whose written sizeInBits is narrower than their encoding,
# which is a hint that never changes their values (ambiguous 25), and a
# float field wider than a double, for cpp/tests/float_type_size_test.c;
# rust/tests/resolve_open.rs tests the same in the Rust and Python.
FTS      := tests/mission/float-type-size.xtce
FTS_GEN  := cpp/tests/mission/float_type_size.h

GROUP_GEN += $(FTS_GEN)
CPP_DEPS += $(FTS_GEN)

$(FTS_GEN): $(FTS) $(TCS_XTCE)
	$(TCS_XTCE) $(FTS) --source-name $(FTS) $(FTS_GEN) --lang c
