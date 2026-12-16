/* Tests of the codecs generated from tests/mission/check-span.xtce with
 * --resolve-open check-span:exclude-field, under which an error check
 * covers the bits to its container's end and leaves its field out
 * (undefined 25): with reference="start", from the start or from
 * bitsFromReference bits after it, and with reference="end", from the
 * start.  Each CRC is the CRC-16/CCITT-FALSE of the bytes it covers,
 * worked out here bit by bit.  The Makefile builds this file both as C
 * and as C++.
 */
#include <stdio.h>
#include <string.h>

#define SPAN_HOOKS /* this file defines the mission's hooks */
#include "mission/check_span.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "check_span_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Works out the CRC-16/CCITT-FALSE of bytes: polynomial 1021, initial
 * remainder FFFF, as the mission's CRCs are.
 *
 * @param data  The bytes.
 * @param n     How many there are.
 * @return      The CRC. */
static uint16_t crc(const uint8_t* data, size_t n) {
	uint16_t reg = 0xFFFF;
	for (size_t i = 0; i < n; ++i) {
		reg ^= (uint16_t)(data[i] << 8);
		for (int b = 0; b < 8; ++b) {
			reg = (reg & 0x8000) ? (uint16_t)((reg << 1) ^ 0x1021)
					     : (uint16_t)(reg << 1);
		}
	}
	return reg;
}

/** Makes a packet of the mission: A to D are '1' to '4', with the CRC
 * between B and C or last.
 *
 * @param sum   The CRC.
 * @param last  Whether the CRC is last.
 * @param out   Filled in with the packet's 6 bytes. */
static void packet(uint16_t sum, bool last, uint8_t out[6]) {
	const uint8_t hi = (uint8_t)(sum >> 8), lo = (uint8_t)sum;
	const uint8_t mid[6] = {'1', '2', hi, lo, '3', '4'};
	const uint8_t end[6] = {'1', '2', '3', '4', hi, lo};
	memcpy(out, last ? end : mid, 6);
}

/** Checks one packet type: the packet decodes to '1' to '4', encodes as
 * it was, and fails with its CRC one off.  A macro, as each type has its
 * own struct and functions.
 *
 * @param T     The type's name, without the span_ prefix.
 * @param want  The packet.
 * @param last  Whether its CRC is last. */
#define ROUND_TRIP(T, want, last)                                           \
	do {                                                                \
		uint8_t buf_[span_##T##_MAX_BYTES], bad_[6];                \
		size_t len_ = 0;                                            \
		xtce_pk_error err_;                                         \
		span_##T p_;                                                \
		CHECK(span_##T##_decode(&p_, (want), 6, &err_)              \
		      == XTCE_PK_OK);                                       \
		CHECK(p_.a == '1' && p_.b == '2' && p_.c == '3'             \
		      && p_.d == '4');                                      \
		CHECK(span_##T##_encode(&p_, buf_, sizeof buf_, &len_,      \
					&err_)                              \
		      == XTCE_PK_OK);                                       \
		CHECK(len_ == 6 && memcmp(buf_, (want), 6) == 0);           \
		memcpy(bad_, (want), 6);                                    \
		bad_[(last) ? 5 : 3] ^= 1;                                  \
		CHECK(span_##T##_decode(&p_, bad_, 6, &err_)                \
		      == XTCE_PK_BAD_CHECKSUM);                             \
	} while (0)

/**
 * Runs the check-span tests on the generated C under exclude-field.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	static const uint8_t all[] = {'1', '2', '3', '4'};
	uint8_t want[6];
	/* CRC-16/CCITT-FALSE's check value, of "123456789". */
	CHECK(crc((const uint8_t*)"123456789", 9) == 0x29B1);
	/* From the start to the end, less the CRC. */
	packet(crc(all, 4), false, want);
	ROUND_TRIP(StartMid, want, false);
	/* reference="end": from the start to the end, less the CRC. */
	ROUND_TRIP(EndMid, want, false);
	/* From 8 bits after the start to the end, less the CRC. */
	packet(crc(all + 1, 3), false, want);
	ROUND_TRIP(SkipMid, want, false);
	/* Last, where the readings agree. */
	packet(crc(all, 4), true, want);
	ROUND_TRIP(StartLast, want, true);
	ROUND_TRIP(EndLast, want, true);
	if (failures) {
		fprintf(stderr, "check_span_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
