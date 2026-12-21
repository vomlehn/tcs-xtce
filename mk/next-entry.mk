# Test group NEXT: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A mission whose entries are located from the next entry, which tcs-xtce
# warns of, as XTCE proposes nextEntry for deprecation. Its Rust is
# generated with the warnings caught and compared with those expected,
# NEXT_ERR, so that the build prints nothing and fails if they change; its
# C and Python are generated in rust/tests/next_entry.rs. NEXT_RES names
# the readings tcs-xtce 0 took by default for the issues it reaches.
NEXT     := tests/mission/next-entry.xtce
NEXT_RES := overlap:overwrite,unused-bits:unchecked
NEXT_ERR := tests/mission/next-entry.stderr
NEXT_GEN := rust/tests/mission/next_entry.rs

GROUP_GEN += $(NEXT_GEN)
RUST_DEPS += $(NEXT_GEN)

$(NEXT_GEN): $(NEXT) $(NEXT_ERR) $(TCS_XTCE)
	$(TCS_XTCE) $(NEXT) --source-name $(NEXT) $@ --lang rust \
		--resolve-open $(NEXT_RES) 2>$@.err
	diff -u $(NEXT_ERR) $@.err || { rm -f $@; exit 1; }
	rm -f $@.err
