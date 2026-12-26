# Test group CO: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Two error checks of one ErrorDetectCorrect, one of whose bits hold the
# other's field (undefined 140). Their Rust is generated with
# --resolve-open check-order:as-received for check-order.xtce and
# check-order:document-order for check-order-tail.xtce, for
# rust/tests/check_order.rs, which generates their C and Python itself.
CO       := tests/mission/check-order.xtce
CO_TAIL  := tests/mission/check-order-tail.xtce
CO_CRC   := crc-init:direct-register
CO_RES   := check-order:as-received,check-span:to-field,$(CO_CRC)
CO_T_RES := check-order:document-order,check-span:exclude-field,$(CO_CRC)
CO_GEN   := rust/tests/mission/check_order.rs \
            rust/tests/mission/check_order_tail.rs

GROUP_GEN += $(CO_GEN)
RUST_DEPS += $(CO_GEN)

$(CO_GEN) &: $(CO) $(CO_TAIL) $(TCS_XTCE)
	$(TCS_XTCE) $(CO) --source-name $(CO) \
		rust/tests/mission/check_order.rs --lang rust \
		--resolve-open $(CO_RES)
	$(TCS_XTCE) $(CO_TAIL) --source-name $(CO_TAIL) \
		rust/tests/mission/check_order_tail.rs --lang rust \
		--resolve-open $(CO_T_RES)
	@touch $(CO_GEN)
