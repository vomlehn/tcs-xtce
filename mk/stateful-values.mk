# Test group SV: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Values the generated codecs keep from one packet to the next, in the
# current value table: a condition reading a value its packet left out,
# and a calibrator reading its parameter's previous value. Its Rust is
# generated with --resolve-open calibrated-self:previous-value,
# no-value-yet-decode:packet-error, no-value-yet-calibrator:packet-error
# and calibrated-rounding:half-up, for rust/tests/stateful_values.rs,
# which generates its C and Python itself.
SV       := tests/stateful-values/stateful-values.xtce
SV_RES   := calibrated-self:previous-value,no-value-yet-decode:packet-error
SV_RES   := $(SV_RES),no-value-yet-calibrator:packet-error
SV_RES   := $(SV_RES),calibrated-rounding:half-up
SV_GEN   := rust/tests/mission/stateful_values.rs

GROUP_GEN += $(SV_GEN)
RUST_DEPS += $(SV_GEN)

$(SV_GEN): $(SV) $(TCS_XTCE)
	$(TCS_XTCE) $(SV) --source-name $(SV) $@ --lang rust \
		--resolve-open $(SV_RES)
