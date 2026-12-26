# Test group SB: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Containers put back together from segments that add up to more than
# the container (ambiguous 20). Its Rust and C are generated with
# --resolve-open container-segment-bits:first-bits and last-bits, for
# rust/tests/segment_bits.rs and cpp/tests/segment_bits_test.c; the Rust
# test generates its Python itself.
SB       := tests/mission/segment-bits.xtce
SB_TOOL  := $(TCS_XTCE) $(SB) --source-name $(SB)
SB_RES   := container-segment-bits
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
			--lang rust --resolve-open $(SB_RES):$$end-bits && \
		$(SB_TOOL) cpp/tests/mission/segment_bits_$$end.h --lang c \
			--resolve-open $(SB_RES):$$end-bits || \
		exit 1; \
	done
	@touch $(SB_GEN)
