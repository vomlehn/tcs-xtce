/* Tests of the codecs generated from tests/mission/type-width.xtce with
 * --resolve-open calibrated-rounding:half-away: decoding refuses a
 * calibrated integer outside the values its type holds by its own
 * sizeInBits and signed, though its wider field holds it, and an
 * uncalibrated type holds what its encoding holds.  Encoding refuses such
 * a value too.  The Makefile builds
 * this file both as C and as C++.
 */
#include <stdio.h>

#define WIDTH_HOOKS /* this file defines the mission's hooks */
#include "mission/type_width.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "type_width_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Decodes a packet of S, U and V, each a raw byte.
 *
 * @param s    S's raw value: S is it less 10, a signed 4-bit integer.
 * @param u    U's raw value: U is it less 10, an unsigned 4-bit integer.
 * @param v    V's raw value, which is V.
 * @param out  Filled in with what was decoded.
 * @return     What decoding returned. */
static int decode(uint8_t s, uint8_t u, uint8_t v, width_P* out) {
	const uint8_t data[3] = {s, u, v};
	xtce_pk_error err;
	return width_P_decode(out, data, sizeof data, &err);
}

/** Encodes a packet of S and U, with V 0.
 *
 * @param s    S's value.
 * @param u    U's value.
 * @param p    Space for the packet's fields.
 * @return     What encoding returned. */
static int encode(int8_t s, uint8_t u, width_P* p) {
	uint8_t buf[width_P_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	p->s = s;
	p->u = u;
	p->v = 0;
	return width_P_encode(p, buf, sizeof buf, &len, &err);
}

/** Encodes a packet of X, a signed 100-bit type in a 128-bit field.
 *
 * @param hi   X's high 64 bits.
 * @param lo   X's low 64 bits.
 * @return     What encoding returned. */
static int encode_wide(int64_t hi, uint64_t lo) {
	uint8_t buf[width_Q_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	width_Q q;
	q.x = XTCE_I128_LIT(hi, lo);
	return width_Q_encode(&q, buf, sizeof buf, &len, &err);
}

/**
 * Runs the type-width tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	width_P p;
	/* The ends of each type's values, and V's encoding's. */
	CHECK(decode(2, 25, 200, &p) == XTCE_PK_OK);
	CHECK(p.s == -8 && p.u == 15 && p.v == 200);
	CHECK(decode(17, 10, 255, &p) == XTCE_PK_OK);
	CHECK(p.s == 7 && p.u == 0 && p.v == 255);
	/* S is 8, -9 and 18; U is 16 and -1: each within its 8-bit field,
	 * outside its 4-bit type. */
	CHECK(decode(18, 10, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(1, 10, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(28, 10, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(10, 26, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(10, 9, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	/* The encoder refuses each, which it would write as a raw value
	 * that fails to decode, and writes the ends of each type's. */
	CHECK(encode(8, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode(-9, 0, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode(0, 16, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode(-8, 15, &p) == XTCE_PK_OK);
	CHECK(encode(7, 0, &p) == XTCE_PK_OK);
	/* 2^99 and -2^99 - 1 are past X's type, -2^99 and 2^99 - 1 its
	 * ends; 2^35 is the high word of 2^99. */
	CHECK(encode_wide(INT64_C(1) << 35, 0) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode_wide(-(INT64_C(1) << 35) - 1, UINT64_MAX)
	      == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode_wide(-(INT64_C(1) << 35), 0) == XTCE_PK_OK);
	CHECK(encode_wide((INT64_C(1) << 35) - 1, UINT64_MAX) == XTCE_PK_OK);
	if (failures) {
		fprintf(stderr, "type_width_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
