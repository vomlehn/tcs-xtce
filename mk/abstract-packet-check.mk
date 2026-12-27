# Test group APC: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# An abstract container whose check's field only the container derived
# from it holds, for --resolve-open abstract-packet-check (undefined 178),
# which arises only under abstract-packet:pack (contradictory 61). Its
# Rust is generated with abstract-packet-check:runtime-error and ignore,
# for rust/tests/abstract_packet_check.rs, which generates its C and
# Python itself. Under ignore tcs-xtce warns of the check left out; the
# warning is caught and compared with the one expected, APC_ERR, so that
# the build prints nothing and fails if it changes.
APC      := tests/mission/abstract-packet-check.xtce
APC_ERR  := tests/mission/abstract-packet-check.stderr
APC_GEN  := rust/tests/mission/abstract_check_error.rs \
            rust/tests/mission/abstract_check_ignore.rs

GROUP_GEN += $(APC_GEN)
RUST_DEPS += $(APC_GEN)

$(APC_GEN) &: $(APC) $(APC_ERR) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(APC) --source-name $(APC) \
		rust/tests/mission/abstract_check_error.rs --lang rust \
		--resolve-open abstract-packet:pack \
		--resolve-open abstract-packet-check:runtime-error
	$(TCS_XTCE) $(APC) --source-name $(APC) \
		rust/tests/mission/abstract_check_ignore.rs --lang rust \
		--resolve-open abstract-packet:pack \
		--resolve-open abstract-packet-check:ignore \
		2>rust/tests/mission/abstract_check_ignore.rs.err
	diff -u $(APC_ERR) rust/tests/mission/abstract_check_ignore.rs.err || \
		{ rm -f rust/tests/mission/abstract_check_ignore.rs; exit 1; }
	rm -f rust/tests/mission/abstract_check_ignore.rs.err
	@touch $(APC_GEN)
