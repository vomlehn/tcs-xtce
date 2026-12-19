/* Tests of the codecs generated from tests/mission/remainder-reflect.xtce
 * with --resolve-open remainder-reflect:byte-swap, under which a CRC's
 * reflectRemainder="true" swaps the bytes of its remainder before the
 * final XOR (ambiguous 109).  Each packet is "1234" and its CRC, worked out
 * apart from tcs-xtce by polynomial division.  The Makefile builds this
 * file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

#define REM_HOOKS /* this file defines the mission's hooks */
#include "mission/remainder_reflect.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr,
			"remainder_reflect_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Checks one packet type: the packet decodes to '1' to '4', encodes as
 * it was, and fails with its CRC one off.  A macro, as each type has its
 * own struct and functions.
 *
 * @param T     The type's name, without the rem_ prefix.
 * @param want  The packet.
 * @param n     Its size in bytes. */
#define ROUND_TRIP(T, want, n)                                              \
	do {                                                                \
		uint8_t buf_[rem_##T##_MAX_BYTES], bad_[8];                 \
		size_t len_ = 0;                                            \
		xtce_pk_error err_;                                         \
		rem_##T p_;                                                 \
		CHECK(rem_##T##_decode(&p_, (want), (n), &err_)             \
		      == XTCE_PK_OK);                                       \
		CHECK(p_.a == '1' && p_.b == '2' && p_.c == '3'             \
		      && p_.d == '4');                                      \
		CHECK(rem_##T##_encode(&p_, buf_, sizeof buf_, &len_,       \
				       &err_)                               \
		      == XTCE_PK_OK);                                       \
		CHECK(len_ == (n) && memcmp(buf_, (want), (n)) == 0);       \
		memcpy(bad_, (want), (n));                                  \
		bad_[(n) - 1] ^= 1;                                         \
		CHECK(rem_##T##_decode(&p_, bad_, (n), &err_)               \
		      == XTCE_PK_BAD_CHECKSUM);                             \
	} while (0)

/**
 * Runs the remainder-reflect tests on the generated C under byte-swap.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* CRC-32, its remainder's bytes swapped before the final XOR. */
	static const uint8_t crc32[] = {'1', '2', '3', '4',
					0xD9, 0xC7, 0x07, 0xC5};
	/* Swapped, 4953, then XORed with 00FF: swapped after the XOR, it
	 * would be AC49. */
	static const uint8_t crc16[] = {'1', '2', '3', '4', 0x49, 0xAC};
	static const uint8_t crc24[] = {'1', '2', '3', '4',
					0x43, 0xD3, 0xA2};
	/* One byte, left as it is. */
	static const uint8_t crc8[] = {'1', '2', '3', '4', 0xC2};
	ROUND_TRIP(Crc32, crc32, 8);
	ROUND_TRIP(Crc16, crc16, 6);
	ROUND_TRIP(Crc24, crc24, 7);
	ROUND_TRIP(Crc8, crc8, 5);
	if (failures) {
		fprintf(stderr, "remainder_reflect_test: %d failed\n",
			failures);
		return 1;
	}
	return 0;
}
