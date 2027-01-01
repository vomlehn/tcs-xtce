/* Tests of the codecs generated from tests/mission/float-type-size.xtce
 * (ambiguous 25): F and A, 32-bit float types in 64-bit encodings, keep
 * the encoding's double value, decoding and encoding, as a float type's
 * sizeInBits is a hint (XTCE 1.3 schema, FloatDataType's sizeInBits,
 * line 3586); W, a 128-bit IEEE field, is refused when it holds a finite
 * value beyond a double's range, and keeps an infinity.  The Makefile
 * builds this file both as C and as C++.
 */
#include <math.h>
#include <stdio.h>
#include <string.h>

#define FTS_HOOKS /* this file defines the mission's hooks */
#include "mission/float_type_size.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "float_type_size_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Puts a double's bits into 8 bytes, most significant first.
 *
 * @param x    The double.
 * @param out  Filled in with its bytes. */
static void be_double(double x, uint8_t* out) {
	uint64_t bits;
	memcpy(&bits, &x, sizeof bits);
	for (int i = 0; i < 8; ++i)
		out[i] = (uint8_t)(bits >> (56 - 8 * i));
}

/** Decodes a packet of F, a double, and W, a 128-bit IEEE field whose
 * first two bytes are given and the rest zero.
 *
 * @param f    F's raw value.
 * @param w0   W's first byte: its sign and the high bits of its exponent.
 * @param w1   W's second byte: the rest of its exponent.
 * @param out  Filled in with what was decoded.
 * @return     What decoding returned. */
static int decode(double f, uint8_t w0, uint8_t w1, fts_P* out) {
	uint8_t data[fts_P_MAX_BYTES] = {0};
	xtce_pk_error err;
	be_double(f, data);
	data[8] = w0;
	data[9] = w1;
	return fts_P_decode(out, data, sizeof data, &err);
}

/** Encodes a packet of F, with W 0, and gives F's bytes as a double.
 *
 * @param f    F's value.
 * @param out  Filled in with the double F's 8 bytes hold.
 * @return     What encoding returned. */
static int encode(double f, double* out) {
	uint8_t buf[fts_P_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	fts_P p;
	p.f = f;
	p.w_ = 0;
	int r = fts_P_encode(&p, buf, sizeof buf, &len, &err);
	uint64_t bits = 0;
	for (int i = 0; i < 8; ++i)
		bits = bits << 8 | buf[i];
	memcpy(out, &bits, sizeof *out);
	return r;
}

/** Encodes the meta-command C with argument A, and gives A's bytes as a
 * double.
 *
 * @param a    A's value.
 * @param out  Filled in with the double A's 8 bytes hold.
 * @return     What encoding returned. */
static int encode_command(double a, double* out) {
	uint8_t buf[fts_C_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	fts_C c;
	c.a = a;
	int r = fts_C_encode(&c, buf, sizeof buf, &len, &err);
	uint64_t bits = 0;
	for (int i = 0; i < 8; ++i)
		bits = bits << 8 | buf[i];
	memcpy(out, &bits, sizeof *out);
	return r;
}

/**
 * Runs the float-type-size tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	fts_P p;
	double got = 0;
	/* 0.1 keeps its double value, not a 32-bit float's, and 1e300,
	 * beyond a 32-bit float's range, is kept too: sizeInBits="32" is a
	 * hint. */
	CHECK(decode(0.1, 0, 0, &p) == XTCE_PK_OK);
	CHECK(p.f == 0.1 && p.f != (double)0.1f && p.w_ == 0);
	CHECK(decode(1e300, 0, 0, &p) == XTCE_PK_OK);
	CHECK(p.f == 1e300);
	CHECK(decode(-1e300, 0, 0, &p) == XTCE_PK_OK);
	CHECK(p.f == -1e300);
	CHECK(encode(0.1, &got) == XTCE_PK_OK);
	CHECK(got == 0.1);
	CHECK(encode(1e300, &got) == XTCE_PK_OK);
	CHECK(got == 1e300);
	CHECK(encode_command(0.1, &got) == XTCE_PK_OK);
	CHECK(got == 0.1);
	CHECK(encode_command(-1e300, &got) == XTCE_PK_OK);
	CHECK(got == -1e300);
	/* An infinity is kept. */
	CHECK(decode(INFINITY, 0, 0, &p) == XTCE_PK_OK);
	CHECK(isinf(p.f));
	/* W of 2 to the 1024th (exponent 0x43ff) is past a double's range;
	 * an infinity (0x7fff) and 2 to the 1023rd (0x43fe) are kept. */
	CHECK(decode(1, 0x43, 0xff, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(1, 0xc3, 0xff, &p) == XTCE_PK_OUT_OF_RANGE);
	CHECK(decode(1, 0x7f, 0xff, &p) == XTCE_PK_OK);
	CHECK(isinf(p.w_) && p.w_ > 0);
	CHECK(decode(1, 0x43, 0xfe, &p) == XTCE_PK_OK);
	CHECK(p.w_ == ldexp(1, 1023));
	if (failures) {
		fprintf(stderr, "float_type_size_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
