# Test group LE: its missions' variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# Missions of CRCs with reflectData="true", for --resolve-open
# data-reflect:little-endian and its settings data-reflect-word,
# data-reflect-tail and data-reflect-direction (incomplete 23).
# tests/mission/little-endian-crc.xtce's Rust and C are generated under
# three sets of readings, each with data-reflect-direction:independent:
# crc-width with pad-front, crc-width with pad-back, and whole-data with
# leave; the C of each has a prefix of its own, so that one test holds
# all three. Each has check-span:to-field too (undefined 25), for Bits,
# whose CRC stops at its field with 4 bits after it, and
# crc-init:direct-register (ambiguous 21), for the InitRemainder FFFF of
# its CRCs. tests/mission/little-endian-tail.xtce's are generated with
# crc-width, crc-init:direct-register and data-reflect-tail's default,
# reject. For
# rust/tests/little_endian_crc.rs and cpp/tests/little_endian_crc_test.c;
# the Rust test generates its Python itself.
LE       := tests/mission/little-endian-crc.xtce
LE_TAIL  := tests/mission/little-endian-tail.xtce
LE_TOOL  := $(TCS_XTCE) $(LE) --source-name $(LE) \
            --resolve-open data-reflect:little-endian \
            --resolve-open data-reflect-direction:independent \
            --resolve-open check-span:to-field \
            --resolve-open crc-init:direct-register
LE_FRONT := --resolve-open data-reflect-word:crc-width \
            --resolve-open data-reflect-tail:pad-front
LE_BACK  := --resolve-open data-reflect-word:crc-width \
            --resolve-open data-reflect-tail:pad-back
LE_WHOLE := --resolve-open data-reflect-word:whole-data \
            --resolve-open data-reflect-tail:leave
LE_GEN   := rust/tests/mission/little_endian_pad_front.rs \
            rust/tests/mission/little_endian_pad_back.rs \
            rust/tests/mission/little_endian_whole_leave.rs \
            rust/tests/mission/little_endian_tail.rs \
            cpp/tests/mission/little_endian_pad_front.h \
            cpp/tests/mission/little_endian_pad_back.h \
            cpp/tests/mission/little_endian_whole_leave.h \
            cpp/tests/mission/little_endian_tail.h

GROUP_GEN += $(LE_GEN)
RUST_DEPS += $(LE_GEN)
CPP_DEPS += $(LE_GEN)

$(LE_GEN) &: $(LE) $(LE_TAIL) $(TCS_XTCE)
	$(LE_TOOL) rust/tests/mission/little_endian_pad_front.rs --lang rust \
		$(LE_FRONT)
	$(LE_TOOL) rust/tests/mission/little_endian_pad_back.rs --lang rust \
		$(LE_BACK)
	$(LE_TOOL) rust/tests/mission/little_endian_whole_leave.rs \
		--lang rust $(LE_WHOLE)
	$(LE_TOOL) cpp/tests/mission/little_endian_pad_front.h --lang c \
		--prefix lf_ $(LE_FRONT)
	$(LE_TOOL) cpp/tests/mission/little_endian_pad_back.h --lang c \
		--prefix lb_ $(LE_BACK)
	$(LE_TOOL) cpp/tests/mission/little_endian_whole_leave.h --lang c \
		--prefix lw_ $(LE_WHOLE)
	$(TCS_XTCE) $(LE_TAIL) --source-name $(LE_TAIL) \
		rust/tests/mission/little_endian_tail.rs --lang rust \
		--resolve-open data-reflect:little-endian \
		--resolve-open data-reflect-word:crc-width \
		--resolve-open crc-init:direct-register
	$(TCS_XTCE) $(LE_TAIL) --source-name $(LE_TAIL) \
		cpp/tests/mission/little_endian_tail.h --lang c \
		--resolve-open data-reflect:little-endian \
		--resolve-open data-reflect-word:crc-width \
		--resolve-open crc-init:direct-register
	@touch $(LE_GEN)
