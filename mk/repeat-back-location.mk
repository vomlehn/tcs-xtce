# Test group RBL: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Entries with a RepeatEntry located back from their container's end or
# from the next entry, for --resolve-open repeat-back-location (undefined
# 177). Its Rust is generated with repeat-back-location:last-copy and
# first-copy, for rust/tests/repeat_back_location.rs, which generates its
# C and Python itself. The warnings tcs-xtce gives, of the nextEntry
# locations XTCE proposes for deprecation, are caught and compared with
# those expected, RBL_ERR, so that the build prints nothing and fails if
# they change. RBL_RES names the readings of the other issues the mission
# reaches: the Count is the number of copies (contradictory 15), a value
# is given for each copy (ambiguous 107), gaps go unchecked
# (undefined 6), an entry placed from the packet's end over the
# entries before it fails with BadPosition (undefined 8), and entries
# that run past their container's size fail with BadSize (incomplete 36).
RBL      := tests/mission/repeat-back-location.xtce
RBL_RES  := repeat-count:count-all,repeat-encode:each-copy,$\
            unused-bits:unchecked,overlap:runtime-error,$\
            size-overrun:runtime-error
RBL_ERR  := tests/mission/repeat-back-location.stderr
RBL_GEN  := rust/tests/mission/repeat_back_last.rs \
            rust/tests/mission/repeat_back_first.rs

GROUP_GEN += $(RBL_GEN)
RUST_DEPS += $(RBL_GEN)

$(RBL_GEN) &: $(RBL) $(RBL_ERR) $(TCS_XTCE)
	mkdir -p rust/tests/mission
	for r in last first; do \
		out=rust/tests/mission/repeat_back_$$r.rs; \
		$(TCS_XTCE) $(RBL) --source-name $(RBL) $$out --lang rust \
			--resolve-open $(RBL_RES),repeat-back-location:$$r-copy \
			2>$$out.err || exit 1; \
		diff -u $(RBL_ERR) $$out.err || { rm -f $$out; exit 1; }; \
		rm -f $$out.err; \
	done
	@touch $(RBL_GEN)
