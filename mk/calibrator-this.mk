# Test group CTHIS: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# A calibrator's ThisParameterOperand in each kind of place a calibrator
# is (ambiguous 5). Its Rust is generated with --match-implementation
# calibrator-this:yamcs, which reads the operand as the raw value being
# calibrated, as Yamcs does, and --resolve-open calibrated-rounding:half-up
# and argument-no-value:zero, which its types and command need, for
# rust/tests/calibrator_this.rs, which generates its C and Python itself.
CTHIS       := tests/mission/calibrator-this.xtce
CTHIS_RES   := calibrated-rounding:half-up,argument-no-value:zero
CTHIS_MATCH := calibrator-this:yamcs
CTHIS_GEN   := rust/tests/mission/calibrator_this.rs

GROUP_GEN += $(CTHIS_GEN)
RUST_DEPS += $(CTHIS_GEN)

$(CTHIS_GEN): $(CTHIS) $(TCS_XTCE)
	$(TCS_XTCE) $(CTHIS) --source-name $(CTHIS) $@ --lang rust \
		--resolve-open $(CTHIS_RES) --match-implementation $(CTHIS_MATCH)
