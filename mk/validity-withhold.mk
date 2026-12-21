# Test group VW: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Fields with a ValidityCondition that feed an alarm context, another
# ValidityCondition, a context calibrator and algorithms (undefined 119).
# Its Rust is generated under four readings of --resolve-open
# validity-effect and withheld-input, with trigger-update:every-sample (the
# reading that runs an algorithm fed only by a parameter update, as before
# ambiguous 104 was read), for rust/tests/validity_withhold.rs, which
# generates its C and Python itself.
VW       := tests/mission/validity-withhold.xtce
VW_BASE  := --resolve-open alarm-bounds:bound-in-alarm \
            --resolve-open calibrated-rounding:half-up \
            --resolve-open context-alarms:first-active \
            --resolve-open trigger-update:every-sample
VW_GEN   := rust/tests/mission/validity_withhold_no_alarm.rs \
            rust/tests/mission/validity_withhold_absent.rs \
            rust/tests/mission/validity_withhold_skip.rs \
            rust/tests/mission/validity_withhold_calibration.rs

GROUP_GEN += $(VW_GEN)
RUST_DEPS += $(VW_GEN)

$(VW_GEN) &: $(VW) $(TCS_XTCE)
	$(TCS_XTCE) $(VW) --source-name $(VW) \
		rust/tests/mission/validity_withhold_no_alarm.rs --lang rust \
		$(VW_BASE) --resolve-open validity-effect:no-alarm
	$(TCS_XTCE) $(VW) --source-name $(VW) \
		rust/tests/mission/validity_withhold_absent.rs --lang rust \
		$(VW_BASE) --resolve-open validity-effect:withhold \
		--resolve-open withheld-input:absent
	$(TCS_XTCE) $(VW) --source-name $(VW) \
		rust/tests/mission/validity_withhold_skip.rs --lang rust \
		$(VW_BASE) --resolve-open validity-effect:withhold \
		--resolve-open withheld-input:skip
	$(TCS_XTCE) $(VW) --source-name $(VW) \
		rust/tests/mission/validity_withhold_calibration.rs \
		--lang rust $(VW_BASE) \
		--resolve-open validity-effect:withhold-calibration \
		--resolve-open withheld-input:absent
	@touch $(VW_GEN)
