# Test group REP: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Entries with a RepeatEntry whose count is above 1, for --resolve-open
# repeat-encode (ambiguous 107), which reads only a repeated argument's
# entry: a repeated parameter's copies are each encoded from their own
# values under either reading, as the Element Description settles for
# telemetry. Its Rust and C are generated with
# repeat-encode:each-copy and repeat-encode:same-value, for
# rust/tests/repeat_encode.rs and cpp/tests/repeat_encode_test.c; the Rust
# test generates its Python itself. The Count is the number of entries
# (contradictory 15), and Set's V, which has no initialValue, is sent as
# zero until set (undefined 37).
REP       := tests/mission/repeat-encode.xtce
REP_TOOL  := $(TCS_XTCE) $(REP) --source-name $(REP) \
	     --resolve-open repeat-count:count-all,argument-no-value:zero
REP_GEN   := rust/tests/mission/repeat_encode_each.rs \
             rust/tests/mission/repeat_encode_same.rs \
             cpp/tests/mission/repeat_encode_each.h \
             cpp/tests/mission/repeat_encode_same.h

GROUP_GEN += $(REP_GEN)
RUST_DEPS += $(REP_GEN)
CPP_DEPS += $(REP_GEN)

$(REP_GEN) &: $(REP) $(TCS_XTCE)
	for lang in rust c; do \
		ext=rs; dir=rust/tests/mission; \
		if [ $$lang = c ]; then ext=h; dir=cpp/tests/mission; fi; \
		for r in each-copy same-value; do \
			$(REP_TOOL) $$dir/repeat_encode_$${r%%-*}.$$ext \
				--lang $$lang \
				--resolve-open repeat-encode:$$r || exit 1; \
		done; \
	done
	@touch $(REP_GEN)
