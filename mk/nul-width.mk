# Test group NW: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Fixed-size UTF-16 and UTF-32 strings ended at their first NUL, for what
# a NUL is in them (ambiguous 108). Its Rust and C are generated with
# string-fixed-padding:strip-nul and nul-width:whole-character, for
# rust/tests/nul_width.rs and cpp/tests/nul_width_test.c; the Rust test
# generates its Python itself.
NW       := tests/mission/nul-width.xtce
NW_RES   := string-fixed-padding:strip-nul,nul-width:whole-character
NW_GEN   := rust/tests/mission/nul_width.rs cpp/tests/mission/nul_width.h

GROUP_GEN += $(NW_GEN)
RUST_DEPS += $(NW_GEN)
CPP_DEPS += $(NW_GEN)

$(NW_GEN) &: $(NW) $(TCS_XTCE)
	$(TCS_XTCE) $(NW) --source-name $(NW) rust/tests/mission/nul_width.rs \
		--lang rust --resolve-open $(NW_RES)
	$(TCS_XTCE) $(NW) --source-name $(NW) cpp/tests/mission/nul_width.h \
		--lang c --resolve-open $(NW_RES)
	@touch $(NW_GEN)
