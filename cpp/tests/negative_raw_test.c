/* Tests of the codecs generated from tests/mission/negative-raw.xtce with
 * --resolve-open calibrated-rounding:half-up: encoding refuses a value whose
 * raw value, in counts of 0.01 V, rounds below 0 for an unsigned integer
 * encoding, rather than writing it as 0, and writes one that rounds to 0
 * as 0.  The Makefile builds this file both as C and as C++.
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
	if (failures) {
		fprintf(stderr, "negative_raw_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
