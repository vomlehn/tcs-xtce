# Test group UA: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# An alarm on an enumeration whose encoding holds raw values no label
# lists (undefined 46). Its Rust and C are generated with
# unlisted-enum:accept and unlisted-enum-alarm:default-level, and with
# unlisted-enum:accept and unlisted-enum-alarm:warning, for
# rust/tests/unlisted_alarm.rs and cpp/tests/unlisted_alarm_test.c; the
# Rust test generates its Python itself.
UA       := tests/mission/unlisted-alarm.xtce
UA_RES   := unlisted-enum:accept
UA_DEF   := $(UA_RES),unlisted-enum-alarm:default-level
UA_WARN  := $(UA_RES),unlisted-enum-alarm:warning
UA_GEN   := rust/tests/mission/unlisted_alarm_default_level.rs \
            rust/tests/mission/unlisted_alarm_warning.rs \
            cpp/tests/mission/unlisted_alarm_default_level.h \
            cpp/tests/mission/unlisted_alarm_warning.h

GROUP_GEN += $(UA_GEN)
RUST_DEPS += $(UA_GEN)
CPP_DEPS += $(UA_GEN)

$(UA_GEN) &: $(UA) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		$(TCS_XTCE) $(UA) --source-name $(UA) \
			$$dir/unlisted_alarm_default_level.$$ext --lang $$lang \
			--resolve-open $(UA_DEF) && \
		$(TCS_XTCE) $(UA) --source-name $(UA) \
			$$dir/unlisted_alarm_warning.$$ext --lang $$lang \
			--resolve-open $(UA_WARN) || \
		exit 1; \
	done
	@touch $(UA_GEN)
