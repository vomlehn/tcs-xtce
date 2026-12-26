/* Tests of the codecs generated from tests/mission/negative-raw.xtce with
 * --resolve-open calibrated-rounding:half-up: encoding refuses a value whose
 * raw value, in counts of 0.01 V, rounds below 0 for an unsigned integer
 * encoding, rather than writing it as 0, and writes one that rounds to 0
 * as 0; decoding refuses a calibrated value of an unsigned integer type that
 * rounds below 0, rather than making it 0, and makes one that rounds to 0
 * 0.  The Makefile builds this file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

#define NEG_HOOKS /* this file defines the mission's hooks */
#include "mission/negative_raw.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "negative_raw_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Encodes a packet of V16, a 16-bit unsigned raw value.
 *
 * @param v    V16's value, in volts.
 * @param out  Filled in with the packet's bytes.
 * @return     What encoding returned. */
static int encode16(double v, uint8_t out[neg_P_MAX_BYTES]) {
	size_t len = 0;
	xtce_pk_error err;
	neg_P p;
	p.v16 = v;
	memset(out, 0xff, neg_P_MAX_BYTES);
	return neg_P_encode(&p, out, neg_P_MAX_BYTES, &len, &err);
}

/** Encodes a packet of V128, a 128-bit unsigned raw value.
 *
 * @param v    V128's value, in volts.
 * @param out  Filled in with the packet's bytes.
 * @return     What encoding returned. */
static int encode128(double v, uint8_t out[neg_Q_MAX_BYTES]) {
	size_t len = 0;
	xtce_pk_error err;
	neg_Q q;
	q.v128 = v;
	memset(out, 0xff, neg_Q_MAX_BYTES);
	return neg_Q_encode(&q, out, neg_Q_MAX_BYTES, &len, &err);
}

/** Decodes a packet of C8, an unsigned integer type whose 8-bit two's
 * complement raw value is in tenths.
 *
 * @param raw  C8's raw value.
 * @param c8   Filled in with C8's value; set to 0xff first, so that a
 *             value decoded as 0 is told from one left alone.
 * @return     What decoding returned. */
static int decode8(uint8_t raw, uint8_t* c8) {
	xtce_pk_error err;
	neg_R r;
	r.c8 = 0xff;
	int rc = neg_R_decode(&r, &raw, 1, &err);
	*c8 = r.c8;
	return rc;
}

/**
 * Runs the negative-raw tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	static const uint8_t zeros[16] = {0};
	uint8_t b16[neg_P_MAX_BYTES];
	uint8_t b128[neg_Q_MAX_BYTES];
	uint8_t c8 = 0;
	/* -0.3 V is raw -30, -0.01 V raw -1 and -0.006 V raw -0.6, which
	 * rounds half up to -1: each out of range, never written as 0. */
	CHECK(encode16(-0.3, b16) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode16(-0.01, b16) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode16(-0.006, b16) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode128(-0.3, b128) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode128(-0.01, b128) == XTCE_PK_OUT_OF_RANGE);
	CHECK(encode128(-0.006, b128) == XTCE_PK_OUT_OF_RANGE);
	/* -0.003 V is raw -0.3, which rounds half up to 0, written as 0. */
	CHECK(encode16(-0.003, b16) == XTCE_PK_OK);
	CHECK(memcmp(b16, zeros, sizeof b16) == 0);
	CHECK(encode128(-0.003, b128) == XTCE_PK_OK);
	CHECK(memcmp(b128, zeros, sizeof b128) == 0);
	/* Raw -35 is -3.5, raw -10 is -1.0 and raw -6 is -0.6, which round
	 * half up to -3, -1 and -1: each out of range for C8, an unsigned
	 * type, never decoded as 0. */
	CHECK(decode8(0xdd, &c8) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode8(0xf6, &c8) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode8(0xfa, &c8) == XTCE_PK_OUT_OF_RANGE);
	/* Raw -3 is -0.3 and raw -5 -0.5, which round half up to 0. */
	CHECK(decode8(0xfd, &c8) == XTCE_PK_OK && c8 == 0);
	CHECK(decode8(0xfb, &c8) == XTCE_PK_OK && c8 == 0);
	if (failures) {
		fprintf(stderr, "negative_raw_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
