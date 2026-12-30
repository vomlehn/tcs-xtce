# Test group KCHG: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# Parameters whose ParameterProperties give dataSource constant
# (undefined 176). Its Rust is generated with the default,
# --resolve-open constant-changed:runtime-error, the reading that leaves
# its constant with no initialValue unchecked, the reading that takes its
# calibrated constants back through their calibrators, rounding half up,
# and the readings its types need, for rust/tests/constant_changed.rs,
# which generates its C and Python itself. Every other reader of the
# mission, such as tcsxtce-parse-c's no_alloc test, gives the same.
KCHG     := tests/mission/constant-changed.xtce
KCHG_RES := string-fixed-padding:keep-padding,boolean-value:boolean
KCHG_RES := $(KCHG_RES),unlisted-enum:runtime-error,absent-initial:absent
KCHG_RES := $(KCHG_RES),constant-no-initial:unchecked
KCHG_RES := $(KCHG_RES),calibrator-inverse:invert,calibrated-rounding:half-up
KCHG_GEN := rust/tests/mission/constant_changed.rs

GROUP_GEN += $(KCHG_GEN)
RUST_DEPS += $(KCHG_GEN)

$(KCHG_GEN): $(KCHG) $(TCS_XTCE)
	$(TCS_XTCE) $(KCHG) --source-name $(KCHG) $(KCHG_GEN) --lang rust \
		--resolve-open $(KCHG_RES)
