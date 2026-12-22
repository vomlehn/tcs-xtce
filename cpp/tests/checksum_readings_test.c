/* Tests of the codecs generated from tests/mission/checksum-readings.xtce
 * under the three sets of readings of the named checksums the Makefile
 * gives, A, B and C (incomplete 24 and 25, ambiguous 115): each
 * container holds the ASCII digits 123456789 and its
 * checksum, whose value is worked out apart from the runtime, as
 * rust/tests/checksum_readings.rs gives them.  The Makefile builds this
 * file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

#define SUMS_HOOKS   /* this file defines set A's hooks */
#define SUMS_B_HOOKS /* set B's */
#define SUMS_C_HOOKS /* set C's */
#include "mission/checksum_readings_a.h"
#include "mission/checksum_readings_b.h"
#include "mission/checksum_readings_c.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr,
			"checksum_readings_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Makes a container's packet: the digits 123456789, then the checksum,
 * most significant octet first.
 *
 * @param value  The checksum.
 * @param bytes  Its field's octets, 1 to 4.
 * @param out    Filled in with the packet's 9 + `bytes` octets. */
static void packet(uint64_t value, size_t bytes, uint8_t out[13]) {
	memcpy(out, "123456789", 9);
	for (size_t i = 0; i < bytes; ++i)
		out[9 + i] = (uint8_t)(value >> (8 * (bytes - 1 - i)));
}

/** Checks one packet type: its packet decodes, encodes as it was, and
 * fails with its checksum one off.  A macro, as each type has its own
 * struct and functions.
 *
 * @param P      The set's prefix: sums, sums_b or sums_c.
 * @param T      The type's name.
 * @param value  The checksum.
 * @param bytes  Its field's octets. */
#define ROUND_TRIP(P, T, value, bytes)                                      \
	do {                                                                \
		uint8_t want_[13], buf_[P##_##T##_MAX_BYTES], bad_[13];     \
		const size_t n_ = 9 + (bytes);                              \
		size_t len_ = 0;                                            \
		xtce_pk_error err_;                                         \
		P##_##T p_;                                                 \
		packet((value), (bytes), want_);                            \
		CHECK(P##_##T##_decode(&p_, want_, n_, &err_)               \
		      == XTCE_PK_OK);                                       \
		CHECK(P##_##T##_encode(&p_, buf_, sizeof buf_, &len_,       \
				       &err_)                               \
		      == XTCE_PK_OK);                                       \
		CHECK(len_ == n_ && memcmp(buf_, want_, n_) == 0);          \
		memcpy(bad_, want_, n_);                                    \
		bad_[n_ - 1] ^= 1;                                          \
		CHECK(P##_##T##_decode(&p_, bad_, n_, &err_)                \
		      == XTCE_PK_BAD_CHECKSUM);                             \
	} while (0)

/**
 * Runs the tests of the three sets of readings.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* Set A: octets, BSD, Fletcher's sums B first. */
	ROUND_TRIP(sums, Sum16, 0x01dd, 2);
	ROUND_TRIP(sums, Unix, 0xd16f, 2);
	ROUND_TRIP(sums, Fl16, 0x1ede, 2);
	ROUND_TRIP(sums, Fl32, 0x09df09d5, 4);
	ROUND_TRIP(sums, Adler, 0x091e01de, 4);
	/* Set B: ones' complement (RFC 1071), System V, RFC 1146's Fletcher,
	 * A first. */
	ROUND_TRIP(sums_b, Sum16, 0xf62a, 2);
	ROUND_TRIP(sums_b, Unix, 0x01dd, 2);
	ROUND_TRIP(sums_b, Fl16, 0xde1e, 2);
	ROUND_TRIP(sums_b, Fl32, 0x09d509df, 4);
	ROUND_TRIP(sums_b, Adler, 0x091e01de, 4);
	/* Set C: octets, BSD, Fletcher's sums B first of little-endian
	 * words. */
	ROUND_TRIP(sums_c, Sum16, 0x01dd, 2);
	ROUND_TRIP(sums_c, Unix, 0xd16f, 2);
	ROUND_TRIP(sums_c, Fl16, 0x1ede, 2);
	ROUND_TRIP(sums_c, Fl32, 0xdf09d509, 4);
	ROUND_TRIP(sums_c, Adler, 0x091e01de, 4);
	if (failures) {
		fprintf(stderr, "checksum_readings_test: %d failed\n",
			failures);
		return 1;
	}
	return 0;
}
