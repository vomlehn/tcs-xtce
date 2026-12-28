# Test group IDSR: its mission's variables, its generating rule, and its
# place in the shared lists of the top-level Makefile. Kept in a file of
# its own so that adding a group never edits a line another group edits.

# An IndirectParameterRefEntry that may choose a parameter whose
# ParameterProperties give dataSource derived, local or ground
# (undefined 170, at run time). Its Rust is generated with the default,
# --resolve-open packet-data-source:reject, and the reading its selector's
# type needs, for rust/tests/packet_data_source.rs, which generates its C
# and Python itself.
IDSR     := tests/mission/indirect-data-source.xtce
IDSR_RES := string-fixed-padding:keep-padding
IDSR_GEN := rust/tests/mission/indirect_data_source.rs

GROUP_GEN += $(IDSR_GEN)
RUST_DEPS += $(IDSR_GEN)

$(IDSR_GEN): $(IDSR) $(TCS_XTCE)
	$(TCS_XTCE) $(IDSR) --source-name $(IDSR) $(IDSR_GEN) --lang rust \
		--resolve-open $(IDSR_RES)
