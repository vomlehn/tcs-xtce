# Test group NF: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# Types with a ToString's NumberFormat (incomplete 11 and the issues
# after it). Its Rust and C are generated with a reading of each of the
# --resolve-open settings of NumberFormat, for rust/tests/number_format.rs
# and cpp/tests/number_format_test.c; the Rust test generates its Python
# itself.
NF       := tests/mission/number-format.xtce
NF_RES   := number-format-rounding:half-even,calibrated-rounding:half-even
NF_RES   := $(NF_RES),number-format-symbols:period-comma-lower
NF_RES   := $(NF_RES),number-format-exponent:e-notation
NF_RES   := $(NF_RES),number-format-unbounded:shortest
NF_RES   := $(NF_RES),number-format-zero:by-sign
NF_RES   := $(NF_RES),number-format-overflow:value-error
NF_RES   := $(NF_RES),number-format-no-integer:bare-fraction
NF_RES   := $(NF_RES),number-format-negative:twos-complement
NF_RES   := $(NF_RES),number-format-twos-affixes:digits-only
NF_RES   := $(NF_RES),number-format-twos-size:type-size
NF_GEN   := rust/tests/mission/number_format.rs \
            cpp/tests/mission/number_format.h

GROUP_GEN += $(NF_GEN)
RUST_DEPS += $(NF_GEN)
CPP_DEPS += $(NF_GEN)

$(NF_GEN) &: $(NF) $(TCS_XTCE)
	$(TCS_XTCE) $(NF) --source-name $(NF) \
		rust/tests/mission/number_format.rs --lang rust \
		--resolve-open $(NF_RES)
	$(TCS_XTCE) $(NF) --source-name $(NF) \
		cpp/tests/mission/number_format.h --lang c \
		--resolve-open $(NF_RES)
	@touch $(NF_GEN)
