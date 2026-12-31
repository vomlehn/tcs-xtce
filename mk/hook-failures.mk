# Test group HF: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Custom algorithms whose functions report that they can't answer: a
# criterion in an include condition, ValidityConditions and an alarm
# context, two custom alarms, one never set, and a custom checksum. Its
# Rust and C are generated under validity-effect:no-alarm and, for a value
# the MathAlgorithm Plus reads as withheld, validity-effect:withhold, for
# rust/tests/hook_failures.rs and cpp/tests/hook_failures_test.c; the
# withholding C has the prefix hfw_, so that one program includes both.
# The alarm context's ContextAlarm has no DefaultAlarm, so it is generated
# with context-none-active:normal, tcs-xtce 0's reading (incomplete 42).
HF       := tests/mission/hook-failures.xtce
HF_BASE  := --resolve-open custom-alarm-level:hook-level \
            --resolve-open algorithm-names:share \
            --resolve-open trigger-update:every-sample \
            --resolve-open context-none-active:normal
HF_GEN   := rust/tests/mission/hook_failures.rs \
            rust/tests/mission/hook_failures_withhold.rs \
            cpp/tests/mission/hook_failures.h \
            cpp/tests/mission/hook_failures_withhold.h

GROUP_GEN += $(HF_GEN)
RUST_DEPS += $(HF_GEN)
CPP_DEPS += $(HF_GEN)

$(HF_GEN) &: $(HF) $(TCS_XTCE)
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		rust/tests/mission/hook_failures.rs --lang rust \
		$(HF_BASE) --resolve-open validity-effect:no-alarm
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		rust/tests/mission/hook_failures_withhold.rs --lang rust \
		$(HF_BASE) --resolve-open validity-effect:withhold \
		--resolve-open withheld-input:absent
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		cpp/tests/mission/hook_failures.h --lang c \
		$(HF_BASE) --resolve-open validity-effect:no-alarm
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		cpp/tests/mission/hook_failures_withhold.h --lang c \
		--prefix hfw_ $(HF_BASE) --resolve-open validity-effect:withhold \
		--resolve-open withheld-input:absent
	@touch $(HF_GEN)

# The same mission's Python, under each of the two readings, for
# python/tests/test_hook_failures.py.
HF_PY := python/tests/mission/hook_failures.py \
         python/tests/mission/hook_failures_withhold.py

GROUP_GEN += $(HF_PY)
PY_DEPS += $(HF_PY)

$(HF_PY) &: $(HF) $(TCS_XTCE)
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		python/tests/mission/hook_failures.py --lang python \
		$(HF_BASE) --resolve-open validity-effect:no-alarm
	$(TCS_XTCE) $(HF) --source-name $(HF) \
		python/tests/mission/hook_failures_withhold.py --lang python \
		$(HF_BASE) --resolve-open validity-effect:withhold \
		--resolve-open withheld-input:absent
	@touch $(HF_PY)
