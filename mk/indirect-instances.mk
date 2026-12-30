# Test group IND: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Comparisons after entries a packet may leave out, a parameter an
# IndirectParameterRefEntry can choose and an entry with an
# IncludeCondition, which read the value of the parameter the packet
# holds. Its Rust is generated with --resolve-open instance-zero:last,
# absent-compare:absent-lowest, left-out-read:absent and
# string-fixed-padding:keep-padding, for
# rust/tests/indirect_instances.rs, which generates its C and Python
# itself.
IND      := tests/mission/indirect-instances.xtce
IND_LAST := instance-zero:last,absent-compare:absent-lowest
IND_LAST := $(IND_LAST),left-out-read:absent
IND_RES  := $(IND_LAST),string-fixed-padding:keep-padding
IND_GEN  := rust/tests/mission/indirect_instances.rs

GROUP_GEN += $(IND_GEN)
RUST_DEPS += $(IND_GEN)

$(IND_GEN): $(IND) $(TCS_XTCE)
	$(TCS_XTCE) $(IND) --source-name $(IND) $@ --lang rust \
		--resolve-open $(IND_RES)
