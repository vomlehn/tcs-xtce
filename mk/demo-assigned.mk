# Test group ASG: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A small mission whose copies of an included container an argument
# assignment fixes, generated with --resolve-open included-assignment:fixed;
# with overlap:runtime-error too, so that a seek may only go ahead; and
# negative-size:rest-of-packet, for binary data of size -1;
# size-range:characters, for a string of 2 to 4 characters;
# restriction-pattern:whole, for a string its restrictionPattern must match;
# signed-one-bit:arithmetic, for 1-bit signed integers; bcd-size:nibbles, for
# BCD of 12 bits; wide-calibration:double, for a calibrated integer of 128 bits;
# float-size:any-listed-size, for 128-bit IBM and 16-bit TI floats;
# number-text:decimal-text, for numbers held as text;
# partial-bit-order:octet-groups, for least significant bit first values of 12
# bits; partial-byte-order:padded-bytes-reversed, for a little-endian integer of
# 70 bits; time-scale-order:after-transform, for a transformed time with a scale
# and offset; size-value:whole-number, for a size from a float; and
# size-absent:runtime-error, for a size from an argument with an
# IncludeCondition; and more, each described in the mission. The readings
# tcs-xtce 0 took by default for the other issues it reaches, which reject would
# refuse, are named too: alarm-bounds:bound-in-alarm to segment-order:msb-first.
# It copies Yamcs's departures aggregate-array:yamcs and member-reference:yamcs,
# for an aggregate member that is an array counted by the member before it. The
# options are in ASG_OPTS, one to a line, which the tests read too.
ASG      := tests/mission/demo-assigned.xtce
ASG_OPTS := tests/mission/demo-assigned.options
ASG_RES  := $(strip $(file <$(ASG_OPTS)))
ASG_PKT  := $(TCS_XTCE) $(ASG) --source-name $(ASG) $(ASG_RES)
# The same, but reading a comparison with an absent value as
# absent-compare:absent-lowest does, for the generated Rust to be run with it.
ASG_LRES := $(subst absent-compare:false,absent-compare:absent-lowest, \
            $(ASG_RES))
ASG_LOW  := $(TCS_XTCE) $(ASG) --source-name $(ASG) $(ASG_LRES)
ASG_GEN  := rust/tests/mission/demo_assigned.rs \
            rust/tests/mission/demo_assigned_absent_lowest.rs \
            cpp/tests/mission/demo_assigned.h \
            python/tests/mission/demo_assigned.py

GROUP_GEN += $(ASG_GEN)
RUST_DEPS += $(ASG_GEN)
CPP_DEPS += $(ASG_GEN)
PY_DEPS += $(ASG_GEN)

$(ASG_GEN) &: $(ASG) $(ASG_OPTS) $(TCS_XTCE)
	$(ASG_PKT) rust/tests/mission/demo_assigned.rs --lang rust
	$(ASG_LOW) rust/tests/mission/demo_assigned_absent_lowest.rs --lang rust
	$(ASG_PKT) cpp/tests/mission/demo_assigned.h --lang c
	$(ASG_PKT) python/tests/mission/demo_assigned.py --lang python
	@touch $(ASG_GEN)
