/* Tests of showing values as text as a NumberFormat asks (incomplete
 * 11 and the issues after it): the formats generated from
 * tests/mission/number-format.xtce with a reading of each --resolve-open
 * setting of NumberFormat, as rust/tests/number_format.rs checks the
 * Rust, the run-time codec and the Python, and formats made here for
 * the other readings and for reject. The Makefile builds this file both
 * as C and as C++.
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
	CHECK(show_float(&nf_VOLTS_FORMAT, NAN) == 0
	      && strcmp(text, "NaN") == 0);
	f = nf_VOLTS_FORMAT;
	f.symbols = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, NAN) == XTCE_PK_UNFORMATTABLE);
	CHECK(err.code == XTCE_PK_UNFORMATTABLE && err.detail != NULL
	      && strstr(err.detail, "NaN") != NULL
	      && strstr(err.detail, "number-format-symbols") != NULL);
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
	f.negative = XTCE_PK_FORMAT_REJECT;
	f.twos_affixes = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, -1) == XTCE_PK_UNFORMATTABLE);
	f.negative = XTCE_PK_FORMAT_SIGN_MAGNITUDE;
	CHECK(show_int(&f, -9) == 0 && strcmp(text, "-9") == 0);
	f.negative = XTCE_PK_FORMAT_TWOS_COMPLEMENT;
	CHECK(show_int(&f, -1) == XTCE_PK_UNFORMATTABLE);
	f.twos_affixes = XTCE_PK_FORMAT_DIGITS_ONLY;
	CHECK(show_int(&f, -1) == 0 && strcmp(text, "ff") == 0);
	f.twos_affixes = XTCE_PK_FORMAT_REJECT;
	f.negative_prefix = NULL;
	CHECK(show_int(&f, -112) == 0 && strcmp(text, "90") == 0);
	CHECK(show_int(&f, -7) == 0 && strcmp(text, "f9") == 0);
	CHECK(show_int(&f, -129) == XTCE_PK_OUT_OF_RANGE);
	f.number_base = XTCE_PK_RADIX_BINARY;
	CHECK(show_int(&f, -2) == 0 && strcmp(text, "11111110") == 0);
	f.symbols = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, 2) == XTCE_PK_UNFORMATTABLE);

	/* The generated formats of the other readings. */
	CHECK(xtce_pk_format_uint(&nf_BIG_FORMAT, 1234567, "B", &err, text,
				  sizeof text, &len) == 0
	      && strcmp(text, "1,234,567") == 0);
	CHECK(show_float(&nf_RATIO_FORMAT, 1.0) == 0
	      && strcmp(text, "1.0") == 0);
	CHECK(show_float(&nf_RATIO_FORMAT, 2.0625) == 0
	      && strcmp(text, "2.062") == 0);
	CHECK(show_float(&nf_SCI_FORMAT, 12300.0) == 0
	      && strcmp(text, "1.23E4") == 0);
	CHECK(show_int(&nf_ENG_FORMAT, 12345) == 0
	      && strcmp(text, "12.345E3") == 0);
	CHECK(show_float(&nf_EXACT_FORMAT, 0.1) == 0
	      && strcmp(text, "0.1") == 0);
	CHECK(show_float(&nf_EXACT_FORMAT, NAN) == 0
	      && strcmp(text, "NaN") == 0);
	CHECK(show_int(&nf_HEX_FORMAT, 48879) == 0
	      && strcmp(text, "beef") == 0);
	CHECK(show_int(&nf_TWOS_FORMAT, -1) == 0 && strcmp(text, "ff") == 0);
	CHECK(show_int(&nf_CAL_HEX_FORMAT, -1) == 0
	      && strcmp(text, "ffff") == 0);
	CHECK(show_int(&nf_ZEROED_FORMAT, 0) == 0 && strcmp(text, "+0") == 0);
	CHECK(show_int(&nf_SHORT_FORMAT, 99) == 0 && strcmp(text, "99") == 0);
	CHECK(show_int(&nf_SHORT_FORMAT, 123) == XTCE_PK_UNFORMATTABLE);
	CHECK(show_float(&nf_FRAC_FORMAT, 0.5) == 0 && strcmp(text, ".5") == 0);
	CHECK(nf_SHORT_FORMAT.overflow == XTCE_PK_FORMAT_VALUE_ERROR);
	CHECK(nf_CAL_HEX_FORMAT.size_in_bits == 16);

	CHECK(show_float(&nf_SINGLE_FORMAT, (double)0.1f) == 0
	      && strcmp(text, "0.1") == 0);
	CHECK(nf_SINGLE_FORMAT.float_bits == 32
	      && nf_EXACT_FORMAT.float_bits == 64);
	CHECK(xtce_pk_format_uint(&nf_PADDED_FORMAT, 42, "P", &err, text,
				  sizeof text, &len) == 0
	      && strcmp(text, "00,042") == 0);
	CHECK(show_float(&nf_SCI_GROUP_FORMAT, 12345678.0) == 0
	      && strcmp(text, "1,234.5678E4") == 0);
	CHECK(show_float(&nf_FRAMED_FORMAT, NAN) == 0
	      && strcmp(text, "NaN") == 0);
	CHECK(show_float(&nf_FRAMED_FORMAT, -INFINITY) == 0
	      && strcmp(text, "-INF") == 0);
	CHECK(show_int(&nf_TWOS_PLUS_FORMAT, 5) == 0
	      && strcmp(text, "+5") == 0);
	CHECK(show_int(&nf_TWOS_PLUS_FORMAT, -1) == 0
	      && strcmp(text, "ff") == 0);
	CHECK(show_int(&nf_HEX_PLUS_FORMAT, 5) == 0
	      && strcmp(text, "+5") == 0);
	CHECK(nf_HEX_PLUS_FORMAT.negative == XTCE_PK_FORMAT_REJECT);

	/* Each of them refuses what relies on it under reject. */
	f = nf_SINGLE_FORMAT;
	f.unbounded = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, (double)0.1f) == XTCE_PK_UNFORMATTABLE);
	f = nf_PADDED_FORMAT;
	f.symbols = XTCE_PK_FORMAT_REJECT;
	CHECK(xtce_pk_format_uint(&f, 42, "P", &err, text, sizeof text,
				  &len) == XTCE_PK_UNFORMATTABLE);
	f = nf_TWOS_PLUS_FORMAT;
	f.twos_affixes = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, 5) == XTCE_PK_UNFORMATTABLE);
	f = nf_BIG_FORMAT;
	f.symbols = XTCE_PK_FORMAT_REJECT;
	CHECK(xtce_pk_format_uint(&f, 1234567, "B", &err, text, sizeof text,
				  &len) == XTCE_PK_UNFORMATTABLE);
	f = nf_SCI_FORMAT;
	f.exponent = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, 1.0) == XTCE_PK_UNFORMATTABLE);
	f = nf_EXACT_FORMAT;
	f.unbounded = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, 0.1) == XTCE_PK_UNFORMATTABLE);
	CHECK(show_float(&f, 2.5) == 0 && strcmp(text, "2.5") == 0);
	f = nf_ZEROED_FORMAT;
	f.zero = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, 0) == XTCE_PK_UNFORMATTABLE);
	f = nf_SHORT_FORMAT;
	f.overflow = XTCE_PK_FORMAT_ALL_DIGITS;
	CHECK(show_int(&f, 123) == 0 && strcmp(text, "123") == 0);
	f.overflow = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, 123) == XTCE_PK_UNFORMATTABLE);
	f = nf_FRAC_FORMAT;
	f.no_integer = XTCE_PK_FORMAT_REJECT;
	CHECK(show_float(&f, 0.5) == XTCE_PK_UNFORMATTABLE);
	f = nf_TWOS_FORMAT;
	f.twos_affixes = XTCE_PK_FORMAT_REJECT;
	CHECK(show_int(&f, -1) == XTCE_PK_UNFORMATTABLE);
	f.twos_affixes = 7;
	CHECK(show_int(&f, -1) == XTCE_PK_INVALID_VALUE);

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
