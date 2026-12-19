/* Tests of showing values as text as a NumberFormat asks (incomplete
 * 11): the formats generated from tests/mission/number-format.xtce with
 * --resolve-open number-format-rounding:half-even, as
 * rust/tests/number_format.rs checks the Rust, the run-time codec and
 * the Python, and formats made here for the readings of
 * number-format-negative, which no document reaches yet. The Makefile
 * builds this file both as C and as C++.
 */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mission/number_format.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "number_format_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/* The text the last call below gave, or "" where it failed. */
static char text[64];

/* The error the last call below gave. */
static xtce_pk_error err;

/** Shows a signed integer, keeping the text in `text`.
 *
 * @param fmt  The format.
 * @param v    The value.
 * @return     What xtce_pk_format_int returned. */
static int show_int(const xtce_pk_number_format* fmt, int64_t v) {
	size_t len = 0;
	int r = xtce_pk_format_int(fmt, v, "v", &err, text, sizeof text,
				   &len);

	if (r != 0)
		text[0] = 0;
	return r;
}

/** Shows a float, keeping the text in `text`.
 *
 * @param fmt  The format.
 * @param x    The value.
 * @return     What xtce_pk_format_float returned. */
static int show_float(const xtce_pk_number_format* fmt, double x) {
	size_t len = 0;
	int r = xtce_pk_format_float(fmt, x, "v", &err, text, sizeof text,
				     &len);

	if (r != 0)
		text[0] = 0;
	return r;
}

/**
 * Runs the NumberFormat tests on the generated C and the runtime.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	xtce_pk_number_format f;
	size_t len = 0;
	char small[3];

	/* The generated formats. */
	CHECK(xtce_pk_format_uint(&nf_COUNT_FORMAT, 42, "N", &err, text,
				  sizeof text, &len) == 0);
	CHECK(len == 5 && strcmp(text, "00042") == 0);
	CHECK(show_int(&nf_TEMP_FORMAT, -5) == 0 && strcmp(text, "(5)") == 0);
	CHECK(show_float(&nf_VOLTS_FORMAT, 2.5) == 0 && strcmp(text, "2") == 0);
	CHECK(show_float(&nf_VOLTS_FORMAT, 3.5) == 0 && strcmp(text, "4") == 0);
	CHECK(show_int(&nf_GAIN_FORMAT, 12) == 0 && strcmp(text, "+12") == 0);
	CHECK(show_int(&nf_LEVEL_FORMAT, 12) == 0 && strcmp(text, "012") == 0);
	CHECK(nf_VOLTS_FORMAT.rounding == XTCE_PK_FORMAT_HALF_EVEN);
	CHECK(nf_COUNT_FORMAT.size_in_bits == 16);

	/* What the formats can't show. */
	CHECK(show_float(&nf_VOLTS_FORMAT, NAN) == XTCE_PK_UNFORMATTABLE);
	CHECK(err.code == XTCE_PK_UNFORMATTABLE && err.detail != NULL
	      && strstr(err.detail, "NaN") != NULL);
	CHECK(show_int(&nf_LEVEL_FORMAT, 1000) == XTCE_PK_UNFORMATTABLE);
	CHECK(xtce_pk_format_int(&nf_LEVEL_FORMAT, 12, "v", &err, small,
				 sizeof small, &len) == XTCE_PK_NO_SPACE);
	CHECK(strcmp(xtce_pk_error_kind(XTCE_PK_UNFORMATTABLE),
		     "Unformattable") == 0);

	/* The readings of number-format-rounding. */
	f = nf_VOLTS_FORMAT;
	f.rounding = XTCE_PK_FORMAT_HALF_UP;
	CHECK(show_float(&f, 2.5) == 0 && strcmp(text, "3") == 0);
	CHECK(show_float(&f, -2.5) == 0 && strcmp(text, "-2") == 0);
	f.rounding = XTCE_PK_FORMAT_TRUNCATE;
	CHECK(show_float(&f, 2.9) == 0 && strcmp(text, "2") == 0);
	f.rounding = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, 2.5) == XTCE_PK_UNFORMATTABLE);
	CHECK(show_float(&f, 2.0) == 0 && strcmp(text, "2") == 0);

	/* The readings of number-format-negative, in hexadecimal. */
	f = nf_COUNT_FORMAT;
	f.number_base = XTCE_PK_RADIX_HEXADECIMAL;
	f.minimum_integer_digits = 1;
	f.size_in_bits = 8;
	CHECK(show_int(&f, -1) == XTCE_PK_UNFORMATTABLE);
	f.negative = XTCE_PK_FORMAT_SIGN_MAGNITUDE;
	CHECK(show_int(&f, -9) == 0 && strcmp(text, "-9") == 0);
	f.negative = XTCE_PK_FORMAT_TWOS_COMPLEMENT;
	CHECK(show_int(&f, -1) == XTCE_PK_UNFORMATTABLE);
	f.negative_prefix = NULL;
	CHECK(show_int(&f, -112) == 0 && strcmp(text, "90") == 0);
	CHECK(show_int(&f, -7) == XTCE_PK_UNFORMATTABLE); /* F9 */
	CHECK(show_int(&f, -129) == XTCE_PK_OUT_OF_RANGE);
	f.number_base = XTCE_PK_RADIX_BINARY;
	CHECK(show_int(&f, -2) == 0 && strcmp(text, "11111110") == 0);

	/* 128-bit values. */
	f = nf_COUNT_FORMAT;
	CHECK(xtce_pk_format_i128(&f, xtce_i128_from_i64(-3), "v", &err, text,
				  sizeof text, &len) == 0
	      && strcmp(text, "-00003") == 0);

	/* A format that isn't valid. */
	f = nf_COUNT_FORMAT;
	f.number_base = 9;
	CHECK(show_int(&f, 1) == XTCE_PK_INVALID_VALUE);

	if (failures) {
		fprintf(stderr, "number_format_test: %d failures\n", failures);
		return 1;
	}
	return 0;
}
