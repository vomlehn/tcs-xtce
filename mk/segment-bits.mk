# Test group SB: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Containers put back together from segments that add up to more than
# the container (ambiguous 20). Its Rust and C are generated with
# --resolve-open container-segment-bits:first-bits and last-bits, for
# rust/tests/segment_bits.rs and cpp/tests/segment_bits_test.c; the Rust
# test generates its Python itself. SB_MORE gives the readings the
# mission's Repeated container needs too: three copies of its segment,
# located from the packet's end, as the mission's comment says, failing
# with BadPosition where a short packet would put them over the entries
# before them (overlap, undefined 8).
SB       := tests/mission/segment-bits.xtce
SB_TOOL  := $(TCS_XTCE) $(SB) --source-name $(SB)
SB_RES   := container-segment-bits
SB_MORE  := repeat-count:count-extra,repeat-back-location:last-copy,$\
            unused-bits:must-be-zero,overlap:runtime-error
SB_GEN   := rust/tests/mission/segment_bits_first.rs \
            rust/tests/mission/segment_bits_last.rs \
            cpp/tests/mission/segment_bits_first.h \
            cpp/tests/mission/segment_bits_last.h

GROUP_GEN += $(SB_GEN)
RUST_DEPS += $(SB_GEN)
CPP_DEPS += $(SB_GEN)

$(SB_GEN) &: $(SB) $(TCS_XTCE)
	for end in first last; do \
		$(SB_TOOL) rust/tests/mission/segment_bits_$$end.rs \
			--lang rust \
			--resolve-open $(SB_RES):$$end-bits,$(SB_MORE) && \
		$(SB_TOOL) cpp/tests/mission/segment_bits_$$end.h --lang c \
			--resolve-open $(SB_RES):$$end-bits,$(SB_MORE) || \
		exit 1; \
	done
	@touch $(SB_GEN)
