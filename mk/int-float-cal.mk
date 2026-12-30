# Test group IFC: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Integer types held in a FloatDataEncoding with a calibrator (undefined
# 65). Its Rust and C are generated with calibrated-rounding:half-away,
# which rounds the calibrated value (undefined 14), and
# calibrator-inverse:invert, which takes it back to encode it (undefined
# 158), for rust/tests/int_float_cal.rs and cpp/tests/int_float_cal_test.c;
# the Rust test generates its Python itself.
IFC      := tests/mission/int-float-cal.xtce
IFC_RES  := calibrated-rounding:half-away,calibrator-inverse:invert
IFC_GEN  := rust/tests/mission/int_float_cal.rs \
	cpp/tests/mission/int_float_cal.h

GROUP_GEN += $(IFC_GEN)
RUST_DEPS += $(IFC_GEN)
CPP_DEPS += $(IFC_GEN)

$(IFC_GEN) &: $(IFC) $(TCS_XTCE)
	$(TCS_XTCE) $(IFC) --source-name $(IFC) \
		rust/tests/mission/int_float_cal.rs \
		--lang rust --resolve-open $(IFC_RES)
	$(TCS_XTCE) $(IFC) --source-name $(IFC) \
		cpp/tests/mission/int_float_cal.h \
		--lang c --resolve-open $(IFC_RES)
	@touch $(IFC_GEN)
