# Test group SW: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of its
# own so that adding a group never edits a line another group edits.

# Values and containers put together whole from their segments: the
# copies of a repeated segment entry with an Offset between them, copies
# under an IncludeCondition, and the segments of a container that share
# one IncludeCondition. rust/tests/segments_whole.rs runs the generated
# Rust, and generates and runs the C and Python itself. SW_RES gives the
# readings the mission needs.
SW       := tests/mission/segments-whole.xtce
SW_RES   := segment-order:msb-first,repeat-count:count-all,unused-bits:unchecked
SW_GEN   := rust/tests/mission/segments_whole.rs

GROUP_GEN += $(SW_GEN)
RUST_DEPS += $(SW_GEN)

$(SW_GEN) &: $(SW) $(TCS_XTCE)
	$(TCS_XTCE) $(SW) --source-name $(SW) $(SW_GEN) --lang rust \
		--resolve-open $(SW_RES)
	@touch $(SW_GEN)
