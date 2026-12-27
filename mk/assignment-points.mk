# Test group ASPT: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# Commands whose ArgumentAssignments rest on readings of undefined 172 to
# 175 and 179: an argument assigned twice in one list, an argument
# assigned whole and by a part in one list, parts of an argument assigned
# across an inheritance chain, an element of an array whose size is known
# only when the command is sent, and an aggregate's whole value in JSON.
# Its Rust is generated with --resolve-open assignment-repeated:last-wins,
# assignment-whole-and-part:part-overrides,
# assignment-parts-inherited:merge-parts,
# assignment-variable-element:refuse-if-short,
# assignment-whole-value:json and argument-no-value:zero, for
# rust/tests/assignment_points.rs, which generates its C and Python
# itself.
ASPT     := tests/mission/assignment-points.xtce
ASPT_RES := assignment-repeated:last-wins
ASPT_RES := $(ASPT_RES),assignment-parts-inherited:merge-parts
ASPT_RES := $(ASPT_RES),assignment-variable-element:refuse-if-short
ASPT_RES := $(ASPT_RES),assignment-whole-and-part:part-overrides
ASPT_RES := $(ASPT_RES),assignment-whole-value:json
ASPT_RES := $(ASPT_RES),argument-no-value:zero
ASPT_GEN := rust/tests/mission/assignment_points.rs

GROUP_GEN += $(ASPT_GEN)
RUST_DEPS += $(ASPT_GEN)

$(ASPT_GEN): $(ASPT) $(TCS_XTCE)
	$(TCS_XTCE) $(ASPT) --source-name $(ASPT) $(ASPT_GEN) --lang rust \
		--resolve-open $(ASPT_RES)
