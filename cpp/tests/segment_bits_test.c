/* Tests of the codecs generated from tests/mission/segment-bits.xtce
 * (ambiguous 20): containers put back together from segments that add up
 * to more than the container, one of which is left short and takes only
 * the bits of the container it holds, down to none of them where it is
 * cut to no bits, as rust/tests/segment_bits.rs
 * checks the Rust, the run-time codec and the Python.  The Makefile
 * builds this file, both as C and as C++, once for each header it
 * generates, defining one of:
 *
 * - SB_FIRST: --resolve-open container-segment-bits:first-bits, the last
 *   segment short, from mission/segment_bits_first.h;
 * - SB_LAST: container-segment-bits:last-bits, the first segment short,
 *   from mission/segment_bits_last.h.
 */
#include <stdio.h>
#include <string.h>

#define BITS_HOOKS /* this file defines the mission's hooks */
#if defined(SB_FIRST)
#include "mission/segment_bits_first.h"
#elif defined(SB_LAST)
#include "mission/segment_bits_last.h"
#else
#error "define SB_FIRST or SB_LAST"
#endif

/* The packets of Plain, Ordered and Split, holding A = 0xa1, B = 0xb2,
 * N = 0xc3 and X = 7, or W = 0xabcd, A = 0xef and X = 0x5a, as the reading
 * built lays them out. */
#if defined(SB_FIRST)
static const uint8_t PLAIN[4] = {0xa1, 0xb2, 7, 0xc3};
static const uint8_t ORDERED[4] = {0xc3, 7, 0xa1, 0xb2};
static const uint8_t SPLIT[4] = {0xab, 0xc5, 0xad, 0xef};
static const uint8_t ZERO[3] = {0xa1, 0xb2, 7};
#else
static const uint8_t PLAIN[4] = {0xa1, 7, 0xb2, 0xc3};
static const uint8_t ORDERED[4] = {0xb2, 0xc3, 7, 0xa1};
static const uint8_t SPLIT[4] = {0xa5, 0xab, 0xcd, 0xef};
static const uint8_t ZERO[3] = {0xa1, 7, 0xb2};
#endif

/* The packet of Repeated, A = 0xa1, B = 0xb2 and X = 7, the same under
 * either reading: its third copy, or its first, is cut to no bits. */
static const uint8_t REPEATED[3] = {7, 0xa1, 0xb2};

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "segment_bits_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Says whether an encoded packet is the one expected.
 *
 * @param buf   The packet encoded.
 * @param len   Its length in bytes.
 * @param want  The packet expected.
 * @param n     Its length in bytes.
 * @return      Whether they are the same. */
static bool same_n(const uint8_t* buf, size_t len, const uint8_t* want,
		size_t n) {
	return len == n && memcmp(buf, want, n) == 0;
}

/** Says whether an encoded packet is the one expected, of 4 bytes.
 *
 * @param buf   The packet encoded.
 * @param len   Its length in bytes.
 * @param want  The packet expected, 4 bytes.
 * @return      Whether they are the same. */
static bool same(const uint8_t* buf, size_t len, const uint8_t* want) {
	return same_n(buf, len, want, 4);
}

/**
 * Runs the segment-bits tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	xtce_pk_error err;
	uint8_t buf[16];
	size_t len = 0;

	bits_Plain plain;
	CHECK(bits_Plain_decode(&plain, PLAIN, sizeof PLAIN, &err)
	      == XTCE_PK_OK);
	CHECK(plain.a == 0xa1 && plain.b == 0xb2 && plain.n == 0xc3
	      && plain.x == 7);
	CHECK(bits_Plain_encode(&plain, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(same(buf, len, PLAIN));

	bits_Ordered ordered;
	CHECK(bits_Ordered_decode(&ordered, ORDERED, sizeof ORDERED, &err)
	      == XTCE_PK_OK);
	CHECK(ordered.a == 0xa1 && ordered.b == 0xb2 && ordered.n == 0xc3
	      && ordered.x == 7);
	CHECK(bits_Ordered_encode(&ordered, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(same(buf, len, ORDERED));

	bits_Split split;
	CHECK(bits_Split_decode(&split, SPLIT, sizeof SPLIT, &err)
	      == XTCE_PK_OK);
	CHECK(split.w_ == 0xabcd && split.a == 0xef && split.x == 0x5a);
	CHECK(bits_Split_encode(&split, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(same(buf, len, SPLIT));

	bits_Zero zero;
	CHECK(bits_Zero_decode(&zero, ZERO, sizeof ZERO, &err) == XTCE_PK_OK);
	CHECK(zero.a == 0xa1 && zero.b == 0xb2 && zero.x == 7);
	CHECK(bits_Zero_encode(&zero, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(same_n(buf, len, ZERO, sizeof ZERO));

	bits_Repeated repeated;
	CHECK(bits_Repeated_decode(&repeated, REPEATED, sizeof REPEATED, &err)
	      == XTCE_PK_OK);
	CHECK(repeated.a == 0xa1 && repeated.b == 0xb2 && repeated.x == 7);
	CHECK(bits_Repeated_encode(&repeated, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(same_n(buf, len, REPEATED, sizeof REPEATED));

	if (failures) {
		fprintf(stderr, "segment_bits_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
