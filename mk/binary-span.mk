# Test group BS: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Binary data whose size in bits another value gives at run time, held
# right-aligned (binary-partial:right-aligned, undefined 5), occupying its
# bits alone (incomplete 6): its Rust is generated for
# rust/tests/binary_span.rs, which generates its C and Python itself. The
# bits no entry occupies, after a packet's last entry in its byte, must
# be zero (unused-bits:must-be-zero, undefined 6), as the test checks.
BS       := tests/mission/binary-span.xtce
BS_RES   := binary-partial:right-aligned,unused-bits:must-be-zero
BS_GEN   := rust/tests/mission/binary_span.rs

GROUP_GEN += $(BS_GEN)
RUST_DEPS += $(BS_GEN)

$(BS_GEN): $(BS) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(BS) --source-name $(BS) $@ --lang rust \
		--resolve-open $(BS_RES)
