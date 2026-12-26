# Test group SPAN: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission of error checks whose field has bits after it, for the
# readings of where a check stops (undefined 25). Its Rust is generated
# with --resolve-open check-span:exclude-field and check-span:to-field, and
# its C with exclude-field, for rust/tests/check_span.rs and
# cpp/tests/check_span_test.c; the Rust test generates its Python itself.
# to-field refuses EndMid, whose check would cover its own field, and so
# its readings are made from SPAN_TO, the mission without EndMid.
SPAN      := tests/mission/check-span.xtce
SPAN_TO   := rust/tests/mission/check-span-to-field.xtce
SPAN_TOOL := $(TCS_XTCE) $(SPAN) --source-name $(SPAN)
SPAN_GEN  := rust/tests/mission/check_span_exclude.rs \
             rust/tests/mission/check_span_to_field.rs \
             cpp/tests/mission/check_span.h $(SPAN_TO)

GROUP_GEN += $(SPAN_GEN)
RUST_DEPS += $(SPAN_GEN)
CPP_DEPS += $(SPAN_GEN)

$(SPAN_GEN) &: $(SPAN) $(TCS_XTCE)
	$(SPAN_TOOL) rust/tests/mission/check_span_exclude.rs --lang rust \
		--resolve-open check-span:exclude-field,crc-init:direct-register
	sed '/<SequenceContainer name="EndMid">/,/<\/SequenceContainer>/d' \
		$(SPAN) > $(SPAN_TO)
	$(TCS_XTCE) $(SPAN_TO) --source-name $(SPAN) \
		rust/tests/mission/check_span_to_field.rs --lang rust \
		--resolve-open check-span:to-field,crc-init:direct-register
	$(SPAN_TOOL) cpp/tests/mission/check_span.h --lang c \
		--resolve-open check-span:exclude-field,crc-init:direct-register
	@touch $(SPAN_GEN)
