# Test group NEA: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Entries located from the next entry whose next entry has an
# IncludeCondition: where the packet leaves that entry out, the location
# counts from the next entry the packet holds. Its Rust is generated for
# rust/tests/next_entry_absent.rs, which generates its C and Python
# itself. The warnings tcs-xtce gives, of the nextEntry locations XTCE
# proposes for deprecation, are caught and compared with those expected,
# NEA_ERR, so that the build prints nothing and fails if they change.
# NEA_RES names the readings of the other issues the mission reaches: the
# bits no entry takes go unchecked (undefined 6), and an entry placed over
# bits already placed is read again (undefined 8).
NEA      := tests/mission/next-entry-absent.xtce
NEA_RES  := unused-bits:unchecked,overlap:overwrite
NEA_ERR  := tests/mission/next-entry-absent.stderr
NEA_GEN  := rust/tests/mission/next_entry_absent.rs

GROUP_GEN += $(NEA_GEN)
RUST_DEPS += $(NEA_GEN)

$(NEA_GEN): $(NEA) $(NEA_ERR) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	$(TCS_XTCE) $(NEA) --source-name $(NEA) $@ --lang rust \
		--resolve-open $(NEA_RES) 2>$@.err
	diff -u $(NEA_ERR) $@.err || { rm -f $@; exit 1; }
	rm -f $@.err
