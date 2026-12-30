/* Tests of the codecs generated from tests/mission/int-float-cal.xtce
 * with --resolve-open calibrated-rounding:half-away and
 * calibrator-inverse:invert: an integer type held in a FloatDataEncoding
 * with a calibrator (undefined 65) decodes as its float calibrated and
 * rounded half away from zero, refused where its type can't hold it, and
 * encodes as its value taken back through the calibrator, in an IEEE 754
 * or a MILSTD_1750A float, by a DefaultCalibrator or a
 * ContextCalibratorList.  The Makefile builds this file both as C and as
 * C++.
 */
#include <stdio.h>
#include <string.h>

#define INT_FLOAT_HOOKS /* this file defines the mission's hooks */
#include "mission/int_float_cal.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "int_float_cal_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Decodes a packet of P.
 *
 * @param data  The packet's 13 bytes: M, then A, B and C, each 4 bytes.
 * @param out   Filled in with what was decoded.
 * @return      What decoding returned. */
static int decode(const uint8_t* data, int_float_P* out) {
	xtce_pk_error err;
	return int_float_P_decode(out, data, int_float_P_MAX_BYTES, &err);
}

/** Encodes a packet of P and compares it with the bytes expected.
 *
 * @param m     M's value.
 * @param a     A's value.
 * @param b     B's value.
 * @param c     C's value.
 * @param want  The 13 bytes expected.
 * @return      Whether encoding succeeded and wrote them. */
static bool encodes(uint8_t m, int16_t a, int16_t b, int16_t c,
		const uint8_t* want) {
	uint8_t buf[int_float_P_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	int_float_P p;
	p.m = m;
	p.a = a;
	p.b = b;
	p.c = c;
	return int_float_P_encode(&p, buf, sizeof buf, &len, &err) == XTCE_PK_OK
		&& len == sizeof buf && memcmp(buf, want, len) == 0;
}

/**
 * Runs the int-float-cal tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* A's IEEE 754 0.75 and B's MILSTD_1750A 0.75 are 2.5 through
	 * 1 + 2x, and C's 0.25 is 2.5 through 10x, as M is 1: each 3. */
	static const uint8_t first[] = {0x01, 0x3f, 0x40, 0x00, 0x00, 0x60,
		0x00, 0x00, 0x00, 0x3e, 0x80, 0x00, 0x00};
	/* A's 1.25 is 3.5, 4; B's 1.0 is 3; C's 0.25 is 1.5 through 1 + 2x,
	 * as M is 0: 2. */
	static const uint8_t second[] = {0x00, 0x3f, 0xa0, 0x00, 0x00, 0x40,
		0x00, 0x00, 0x01, 0x3e, 0x80, 0x00, 0x00};
	/* A's and B's 3 are 1.0 raw; C's 5 is 0.5 raw through 10x, as M is
	 * 1, and 2.0 through 1 + 2x, as M is 0. */
	static const uint8_t enc1[] = {0x01, 0x3f, 0x80, 0x00, 0x00, 0x40,
		0x00, 0x00, 0x01, 0x3f, 0x00, 0x00, 0x00};
	static const uint8_t enc0[] = {0x00, 0x3f, 0x80, 0x00, 0x00, 0x40,
		0x00, 0x00, 0x01, 0x40, 0x00, 0x00, 0x00};
	/* D's 200.0 is 401, more than its unsigned 8-bit type holds. */
	static const uint8_t past[] = {0x43, 0x48, 0x00, 0x00};
	int_float_P p;
	int_float_Q q;
	xtce_pk_error err;
	CHECK(decode(first, &p) == XTCE_PK_OK);
	CHECK(p.m == 1 && p.a == 3 && p.b == 3 && p.c == 3);
	CHECK(decode(second, &p) == XTCE_PK_OK);
	CHECK(p.m == 0 && p.a == 4 && p.b == 3 && p.c == 2);
	CHECK(encodes(1, 3, 3, 5, enc1));
	CHECK(encodes(0, 3, 3, 5, enc0));
	CHECK(int_float_Q_decode(&q, past, sizeof past, &err)
	      == XTCE_PK_OUT_OF_RANGE);
	if (failures) {
		fprintf(stderr, "int_float_cal_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
