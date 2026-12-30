# Test group CH: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A context that has raised its alarm and waits for its own
# minConformance samples in limits when a sample in its limits comes,
# under context-alarms:fall-through (incomplete 34). Its Rust is generated
# with context-held-alarm:sample and with context-held-alarm:alarm-state,
# for rust/tests/context_held_alarm.rs.
CH       := tests/mission/context-held-alarm.xtce
CH_TOOL  := $(TCS_XTCE) $(CH) --source-name $(CH)
CH_RES   := context-alarms:fall-through,alarm-context-count:one-count
CH_GEN   := rust/tests/mission/context_held_sample.rs \
            rust/tests/mission/context_held_alarm_state.rs

GROUP_GEN += $(CH_GEN)
RUST_DEPS += $(CH_GEN)

$(CH_GEN) &: $(CH) $(TCS_XTCE)
	$(CH_TOOL) rust/tests/mission/context_held_sample.rs --lang rust \
		--resolve-open $(CH_RES),context-held-alarm:sample
	$(CH_TOOL) rust/tests/mission/context_held_alarm_state.rs \
		--lang rust \
		--resolve-open $(CH_RES),context-held-alarm:alarm-state
	@touch $(CH_GEN)
