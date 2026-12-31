# Test group BSF: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Binary data whose size in bits an argument gives, in a repeated
# container whose argument assignment fixes that argument
# (included-assignment:fixed), so that each copy's data has the fixed
# size the assigned value gives, which need not be whole bytes. It is
# held right-aligned (binary-partial:right-aligned, undefined 5); its Rust
# is generated under binary-span:exact-bits and whole-bytes (incomplete 6)
# for rust/tests/binary_span_fixed.rs, which generates its C and Python
# itself and checks that binary-span:reject refuses the mission. The bits
# no entry occupies must be zero (unused-bits:must-be-zero, undefined 6),
# as the test checks. A RepeatEntry's Count is the number of copies
# (repeat-count:count-all, contradictory 15), each copy encoded from its
# own values (repeat-encode:each-copy).
BSF      := tests/mission/binary-span-fixed.xtce
BSF_RES  := included-assignment:fixed,repeat-count:count-all
BSF_RES  := $(BSF_RES),repeat-encode:each-copy
BSF_RES  := $(BSF_RES),binary-partial:right-aligned
BSF_RES  := $(BSF_RES),unused-bits:must-be-zero
BSF_GEN  := rust/tests/mission/binary_span_fixed_exact.rs \
            rust/tests/mission/binary_span_fixed_whole.rs

GROUP_GEN += $(BSF_GEN)
RUST_DEPS += $(BSF_GEN)

$(BSF_GEN) &: $(BSF) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(BSF) --source-name $(BSF) \
		rust/tests/mission/binary_span_fixed_exact.rs --lang rust \
		--resolve-open $(BSF_RES),binary-span:exact-bits
	$(TCS_XTCE) $(BSF) --source-name $(BSF) \
		rust/tests/mission/binary_span_fixed_whole.rs --lang rust \
		--resolve-open $(BSF_RES),binary-span:whole-bytes
	@touch $(BSF_GEN)
