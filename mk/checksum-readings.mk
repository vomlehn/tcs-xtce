# Test group CKS: its mission's variables, its generating rule, and
# its place in the shared lists of the top-level Makefile. Kept in a file
# of its own so that adding a group never edits a line another group
# edits.

# A checksum of each name XTCE's ChecksumType gives that a reading reads
# (incomplete 24 and 25, ambiguous 115). Its Rust and C are generated
# under three sets of readings, A, B and C, the SpaceSystem renamed SumsB
# and SumsC for B and C so that the C of all three links into one
# program, for rust/tests/checksum_readings.rs and
# cpp/tests/checksum_readings_test.c; the Rust test generates its Python
# itself.
CKS      := tests/mission/checksum-readings.xtce
CKS_A    := check-size:low-bits,checksum-sum:octets,checksum-unix-sum:bsd,$\
            checksum-fletcher:b-first
CKS_B    := checksum-sum:ones-complement,checksum-unix-sum:sysv,$\
            checksum-fletcher:a-first
CKS_C    := checksum-sum:octets,checksum-unix-sum:bsd,$\
            checksum-fletcher:b-first-little-endian
CKS_DIR  := rust/tests/mission
CKS_GEN  := $(CKS_DIR)/checksum_readings_a.rs \
            $(CKS_DIR)/checksum_readings_b.rs \
            $(CKS_DIR)/checksum_readings_c.rs \
            cpp/tests/mission/checksum_readings_a.h \
            cpp/tests/mission/checksum_readings_b.h \
            cpp/tests/mission/checksum_readings_c.h \
            $(CKS_DIR)/checksum-readings-b.xtce \
            $(CKS_DIR)/checksum-readings-c.xtce

GROUP_GEN += $(CKS_GEN)
RUST_DEPS += $(CKS_GEN)
CPP_DEPS += $(CKS_GEN)

$(CKS_GEN) &: $(CKS) $(TCS_XTCE)
	sed 's/name="Sums"/name="SumsB"/' $(CKS) \
		> $(CKS_DIR)/checksum-readings-b.xtce
	sed 's/name="Sums"/name="SumsC"/' $(CKS) \
		> $(CKS_DIR)/checksum-readings-c.xtce
	$(TCS_XTCE) $(CKS) --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_a.rs --lang rust \
		--resolve-open $(CKS_A)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-b.xtce --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_b.rs --lang rust \
		--resolve-open $(CKS_B)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-c.xtce --source-name $(CKS) \
		$(CKS_DIR)/checksum_readings_c.rs --lang rust \
		--resolve-open $(CKS_C)
	$(TCS_XTCE) $(CKS) --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_a.h --lang c \
		--resolve-open $(CKS_A)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-b.xtce --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_b.h --lang c \
		--resolve-open $(CKS_B)
	$(TCS_XTCE) $(CKS_DIR)/checksum-readings-c.xtce --source-name $(CKS) \
		cpp/tests/mission/checksum_readings_c.h --lang c \
		--resolve-open $(CKS_C)
	@touch $(CKS_GEN)
