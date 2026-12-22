# Test group REM: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission of CRCs with reflectRemainder="true", for the readings of what
# it does to the remainder (ambiguous 109). Its Rust is generated with
# --resolve-open remainder-reflect:bit-reflect and
# remainder-reflect:byte-swap, and its C with byte-swap, each with
# data-reflect:reflect-bits for its reflectData (ambiguous 11), for
# rust/tests/remainder_reflect.rs and cpp/tests/remainder_reflect_test.c;
# the Rust test generates its Python itself.
REM      := tests/mission/remainder-reflect.xtce
REM_CRC  := crc-init:direct-register
REM_TOOL := $(TCS_XTCE) $(REM) --source-name $(REM) \
            --resolve-open data-reflect:reflect-bits
REM_GEN  := rust/tests/mission/remainder_reflect_bits.rs \
            rust/tests/mission/remainder_reflect_bytes.rs \
            cpp/tests/mission/remainder_reflect.h

GROUP_GEN += $(REM_GEN)
RUST_DEPS += $(REM_GEN)
CPP_DEPS += $(REM_GEN)

$(REM_GEN) &: $(REM) $(TCS_XTCE)
	$(REM_TOOL) rust/tests/mission/remainder_reflect_bits.rs --lang rust \
		--resolve-open remainder-reflect:bit-reflect,$(REM_CRC)
	$(REM_TOOL) rust/tests/mission/remainder_reflect_bytes.rs --lang rust \
		--resolve-open remainder-reflect:byte-swap,$(REM_CRC)
	$(REM_TOOL) cpp/tests/mission/remainder_reflect.h --lang c \
		--resolve-open remainder-reflect:byte-swap,$(REM_CRC)
	@touch $(REM_GEN)
