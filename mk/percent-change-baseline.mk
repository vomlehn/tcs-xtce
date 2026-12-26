# Test group PB: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Change alarms on a percentage change whose earlier sample is 0 or
# negative (incomplete 22). Its Rust and C are generated three ways: with
# percent-change-baseline-zero and percent-change-baseline-negative pinned
# to tcsxtce-0 (error and absolute), given in --resolve-open flags of their
# own, with no-alarm and signed, and with infinite and absolute, for
# rust/tests/percent_change_baseline.rs and
# cpp/tests/percent_change_baseline_test.c.
PB       := tests/mission/percent-change-baseline.xtce
PB_TOOL  := $(TCS_XTCE) $(PB) --source-name $(PB)
PB_RES   := change-too-few:normal,change-sign:signed
PB_Z     := percent-change-baseline-zero
PB_N     := percent-change-baseline-negative
PB_GEN   := rust/tests/mission/percent_change_baseline_old.rs \
            rust/tests/mission/percent_change_baseline_no_alarm.rs \
            rust/tests/mission/percent_change_baseline_infinite.rs \
            cpp/tests/mission/percent_change_baseline_old.h \
            cpp/tests/mission/percent_change_baseline_no_alarm.h \
            cpp/tests/mission/percent_change_baseline_infinite.h

GROUP_GEN += $(PB_GEN)
RUST_DEPS += $(PB_GEN)
CPP_DEPS += $(PB_GEN)

$(PB_GEN) &: $(PB) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		base=$$dir/percent_change_baseline; \
		$(PB_TOOL) $${base}_old.$$ext --lang $$lang \
			--resolve-open $(PB_RES),$(PB_Z):tcsxtce-0 \
			--resolve-open $(PB_N):tcsxtce-0 && \
		$(PB_TOOL) $${base}_no_alarm.$$ext --lang $$lang \
			--resolve-open \
			$(PB_RES),$(PB_Z):no-alarm,$(PB_N):signed && \
		$(PB_TOOL) $${base}_infinite.$$ext --lang $$lang \
			--resolve-open \
			$(PB_RES),$(PB_Z):infinite,$(PB_N):absolute || \
		exit 1; \
	done
	@touch $(PB_GEN)
