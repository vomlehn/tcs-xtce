/* Exercises tcsxtce.h's 128-bit integers from C and C++: that the header's
 * structs, literals and macros reach libtcsxtce's functions and give what
 * Rust's u128 and i128 give.  Built as C and as C++. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <tcsxtce.h>

#define CHECK(cond)                                                            \
	do {                                                                   \
		if (!(cond)) {                                                 \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, \
				__LINE__, #cond);                              \
			exit(1);                                               \
		}                                                              \
	} while (0)

/* 2^127 - 1 and -2^127, i128's largest and least, in decimal. */
#define I128_MAX_TEXT "170141183460469231731687303715884105727"
#define I128_MIN_TEXT "-170141183460469231731687303715884105728"
/* 2^128 - 1, u128's largest, in decimal. */
#define U128_MAX_TEXT "340282366920938463463374607431768211455"

/** Says whether two unsigned 128-bit integers are equal.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   1 if they are, else 0. */
static int u_eq(xtce_u128 a, xtce_u128 b) {
	return a.lo == b.lo && a.hi == b.hi;
}

/** Says whether two signed 128-bit integers are equal.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   1 if they are, else 0. */
static int i_eq(xtce_i128 a, xtce_i128 b) {
	return a.lo == b.lo && a.hi == b.hi;
}

/** Checks the conversions to and from 64-bit integers and doubles. */
static void conversions(void) {
	xtce_i128 m1 = xtce_i128_from_i64(-1);
	xtce_u128 u;
	xtce_i128 i;
	uint64_t u64;
	int64_t i64;

	CHECK(m1.lo == UINT64_MAX && m1.hi == -1);
	CHECK(u_eq(xtce_u128_from_u64(7), XTCE_U128_LIT(0, 7)));
	CHECK(xtce_u128_to_u64(XTCE_U128_LIT(0, 9), &u64) && u64 == 9);
	u64 = 3;
	CHECK(!xtce_u128_to_u64(XTCE_U128_LIT(1, 0), &u64) && u64 == 3);
	CHECK(xtce_i128_to_i64(m1, &i64) && i64 == -1);
	CHECK(!xtce_i128_to_i64(XTCE_I128_LIT(-2, 0), &i64));
	CHECK(!xtce_i128_to_u128(m1, &u));
	CHECK(!xtce_u128_to_i128(XTCE_U128_LIT(UINT64_C(1) << 63, 0), &i));
	CHECK(xtce_u128_to_i128(XTCE_U128_LIT(5, 6), &i));
	CHECK(i_eq(i, XTCE_I128_LIT(5, 6)));
	/* 2^64 is exact in a double, and 2^128 - 1 rounds to 2^128. */
	CHECK(xtce_u128_to_f64(XTCE_U128_LIT(1, 0)) == 18446744073709551616.0);
	CHECK(xtce_u128_to_f64(XTCE_U128_LIT(UINT64_MAX, UINT64_MAX)) ==
	      340282366920938463463374607431768211456.0);
	CHECK(xtce_i128_to_f64(m1) == -1.0);
	/* Toward zero, and saturating. */
	CHECK(u_eq(xtce_u128_from_f64(2.75), XTCE_U128_LIT(0, 2)));
	CHECK(u_eq(xtce_u128_from_f64(-5.0), XTCE_U128_LIT(0, 0)));
	CHECK(u_eq(xtce_u128_from_f64(1e40),
		   XTCE_U128_LIT(UINT64_MAX, UINT64_MAX)));
	CHECK(i_eq(xtce_i128_from_f64(-2.75), xtce_i128_from_i64(-2)));
	CHECK(i_eq(xtce_i128_from_f64(-1e40), XTCE_I128_LIT(INT64_MIN, 0)));
}

/** Checks the comparisons, the mixed one across the sign. */
static void comparisons(void) {
	xtce_u128 big = XTCE_U128_LIT(UINT64_MAX, 0);

	CHECK(xtce_u128_cmp(big, XTCE_U128_LIT(0, UINT64_MAX)) == 1);
	CHECK(xtce_u128_cmp(big, big) == 0);
	CHECK(xtce_i128_cmp(xtce_i128_from_i64(-1), xtce_i128_from_i64(0)) ==
	      -1);
	CHECK(xtce_u128_cmp_i128(big, xtce_i128_from_i64(-1)) == 1);
	CHECK(xtce_u128_cmp_i128(XTCE_U128_LIT(0, 4), XTCE_I128_LIT(0, 4)) ==
	      0);
	CHECK(xtce_u128_cmp_i128(XTCE_U128_LIT(0, 3), XTCE_I128_LIT(0, 4)) ==
	      -1);
}

/** Checks the arithmetic, at the carries and the limits. */
static void arithmetic(void) {
	xtce_u128 u = XTCE_U128_LIT(0, 0);
	xtce_i128 i = XTCE_I128_LIT(0, 0);
	xtce_u128 max = XTCE_U128_LIT(UINT64_MAX, UINT64_MAX);
	xtce_i128 min = XTCE_I128_LIT(INT64_MIN, 0);

	CHECK(xtce_u128_checked_add(XTCE_U128_LIT(0, UINT64_MAX),
				    XTCE_U128_LIT(0, 1), &u));
	CHECK(u_eq(u, XTCE_U128_LIT(1, 0)));
	CHECK(!xtce_u128_checked_add(max, XTCE_U128_LIT(0, 1), &u));
	CHECK(u_eq(u, XTCE_U128_LIT(1, 0)));
	CHECK(!xtce_u128_checked_sub(XTCE_U128_LIT(0, 0), XTCE_U128_LIT(0, 1),
				     &u));
	CHECK(xtce_u128_checked_mul(XTCE_U128_LIT(0, UINT64_C(1) << 32),
				    XTCE_U128_LIT(0, UINT64_C(1) << 32), &u));
	CHECK(u_eq(u, XTCE_U128_LIT(1, 0)));
	CHECK(xtce_u128_checked_div(max, XTCE_U128_LIT(1, 0), &u));
	CHECK(u_eq(u, XTCE_U128_LIT(0, UINT64_MAX)));
	CHECK(xtce_u128_checked_rem(XTCE_U128_LIT(1, 5), XTCE_U128_LIT(1, 0),
				    &u));
	CHECK(u_eq(u, XTCE_U128_LIT(0, 5)));
	CHECK(!xtce_u128_checked_div(max, XTCE_U128_LIT(0, 0), &u));
	CHECK(u_eq(xtce_u128_wrapping_add(max, XTCE_U128_LIT(0, 2)),
		   XTCE_U128_LIT(0, 1)));
	CHECK(u_eq(xtce_u128_wrapping_sub(XTCE_U128_LIT(0, 0),
					  XTCE_U128_LIT(0, 1)),
		   max));
	CHECK(u_eq(xtce_u128_wrapping_mul(max, max), XTCE_U128_LIT(0, 1)));

	CHECK(xtce_i128_checked_sub(XTCE_I128_LIT(0, 0), XTCE_I128_LIT(0, 1),
				    &i));
	CHECK(i_eq(i, xtce_i128_from_i64(-1)));
	CHECK(!xtce_i128_checked_sub(min, XTCE_I128_LIT(0, 1), &i));
	CHECK(!xtce_i128_checked_div(min, xtce_i128_from_i64(-1), &i));
	CHECK(!xtce_i128_checked_rem(min, xtce_i128_from_i64(-1), &i));
	CHECK(xtce_i128_checked_div(xtce_i128_from_i64(-7),
				    xtce_i128_from_i64(2), &i));
	CHECK(i_eq(i, xtce_i128_from_i64(-3)));
	CHECK(xtce_i128_checked_rem(xtce_i128_from_i64(-7),
				    xtce_i128_from_i64(2), &i));
	CHECK(i_eq(i, xtce_i128_from_i64(-1)));
	CHECK(xtce_i128_checked_mul(xtce_i128_from_i64(-1),
				    XTCE_I128_LIT(1, 0), &i));
	CHECK(i_eq(i, XTCE_I128_LIT(-1, 0)));
	CHECK(xtce_i128_checked_add(xtce_i128_from_i64(-1),
				    xtce_i128_from_i64(1), &i));
	CHECK(i_eq(i, XTCE_I128_LIT(0, 0)));
	CHECK(!xtce_i128_checked_neg(min, &i));
	CHECK(xtce_i128_checked_neg(xtce_i128_from_i64(5), &i));
	CHECK(i_eq(i, xtce_i128_from_i64(-5)));
	CHECK(i_eq(xtce_i128_wrapping_sub(min, XTCE_I128_LIT(0, 1)),
		   XTCE_I128_LIT(INT64_MAX, UINT64_MAX)));
	CHECK(i_eq(xtce_i128_wrapping_add(XTCE_I128_LIT(INT64_MAX, UINT64_MAX),
					  XTCE_I128_LIT(0, 1)),
		   min));
	CHECK(i_eq(xtce_i128_wrapping_mul(min, xtce_i128_from_i64(-1)), min));
}

/** Checks decimal text both ways, and that parsing is exact. */
static void text(void) {
	char buf[XTCE_INT128_STR_MAX];
	char small[4];
	xtce_u128 u = XTCE_U128_LIT(0, 0);
	xtce_i128 i = XTCE_I128_LIT(0, 0);
	xtce_int_parse r;

	CHECK(xtce_u128_to_str(XTCE_U128_LIT(UINT64_MAX, UINT64_MAX), buf,
			       sizeof buf) == strlen(U128_MAX_TEXT));
	CHECK(strcmp(buf, U128_MAX_TEXT) == 0);
	CHECK(xtce_i128_to_str(XTCE_I128_LIT(INT64_MIN, 0), buf, sizeof buf) ==
	      strlen(I128_MIN_TEXT));
	CHECK(strcmp(buf, I128_MIN_TEXT) == 0);
	CHECK(xtce_u128_to_str(XTCE_U128_LIT(0, 0), buf, sizeof buf) == 1);
	CHECK(strcmp(buf, "0") == 0);
	/* Too small: the length it needs, and an empty string. */
	CHECK(xtce_i128_to_str(xtce_i128_from_i64(-1000), small,
			       sizeof small) == 5);
	CHECK(small[0] == '\0');

	r = xtce_u128_from_str(U128_MAX_TEXT, strlen(U128_MAX_TEXT), &u);
	CHECK(r.status == XTCE_INT_OK);
	CHECK(u_eq(u, XTCE_U128_LIT(UINT64_MAX, UINT64_MAX)));
	r = xtce_u128_from_str("340282366920938463463374607431768211456", 39,
			       &u);
	CHECK(r.status == XTCE_INT_POS_OVERFLOW);
	r = xtce_i128_from_str(I128_MIN_TEXT, strlen(I128_MIN_TEXT), &i);
	CHECK(r.status == XTCE_INT_OK);
	CHECK(i_eq(i, XTCE_I128_LIT(INT64_MIN, 0)));
	r = xtce_i128_from_str(I128_MAX_TEXT, strlen(I128_MAX_TEXT), &i);
	CHECK(r.status == XTCE_INT_OK);
	CHECK(i_eq(i, XTCE_I128_LIT(INT64_MAX, UINT64_MAX)));
	r = xtce_i128_from_str("-170141183460469231731687303715884105729", 40,
			       &i);
	CHECK(r.status == XTCE_INT_NEG_OVERFLOW);
	/* Picky: no sign on an unsigned one, no '+', nothing trailing. */
	r = xtce_u128_from_str("-1", 2, &u);
	CHECK(r.status == XTCE_INT_INVALID_DIGIT && r.at == 0);
	r = xtce_i128_from_str("+1", 2, &i);
	CHECK(r.status == XTCE_INT_INVALID_DIGIT && r.at == 0);
	r = xtce_i128_from_str("123O", 4, &i);
	CHECK(r.status == XTCE_INT_INVALID_DIGIT && r.at == 3);
	r = xtce_i128_from_str("-", 1, &i);
	CHECK(r.status == XTCE_INT_EMPTY);
	r = xtce_u128_from_str(NULL, 0, &u);
	CHECK(r.status == XTCE_INT_EMPTY);
}

/** Checks the conversions between raw fields and values. */
static void fields(void) {
	xtce_u128 raw = XTCE_U128_LIT(0, 0);
	xtce_pk_error err;

	/* 100 bits, all ones: -1 in two's complement, -0 in ones'. */
	xtce_u128 ones = XTCE_U128_LIT((UINT64_C(1) << 36) - 1, UINT64_MAX);
	CHECK(i_eq(xtce_pk_wide_to_signed(ones, 100, XTCE_PK_TWOS_COMPLEMENT),
		   xtce_i128_from_i64(-1)));
	CHECK(i_eq(xtce_pk_wide_to_signed(ones, 100, XTCE_PK_ONES_COMPLEMENT),
		   xtce_i128_from_i64(0)));
	CHECK(xtce_pk_wide_from_signed(xtce_i128_from_i64(-1), 100,
				       XTCE_PK_TWOS_COMPLEMENT, "f", &err,
				       &raw) == 0);
	CHECK(u_eq(raw, ones));
	CHECK(xtce_pk_wide_from_signed(XTCE_I128_LIT(INT64_MIN, 0), 100,
				       XTCE_PK_TWOS_COMPLEMENT, "f", &err,
				       &raw) == XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_wide_from_unsigned(XTCE_U128_LIT(UINT64_C(1) << 36, 0),
					 100, "f", NULL) ==
	      XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_wide_from_unsigned(ones, 100, "f", NULL) == 0);
	CHECK(xtce_pk_wide_to_double(ones, 100, XTCE_PK_TWOS_COMPLEMENT) ==
	      -1.0);
	/* BCD: 12345 is 0x12345, and back. */
	CHECK(xtce_pk_wide_bcd_encode(XTCE_U128_LIT(0, 12345), 128, true, "f",
				      NULL, &raw) == 0);
	CHECK(u_eq(raw, XTCE_U128_LIT(0, 0x12345)));
	CHECK(xtce_pk_wide_bcd_decode(raw, 128, true, "f", NULL, &raw) == 0);
	CHECK(u_eq(raw, XTCE_U128_LIT(0, 12345)));
	CHECK(xtce_pk_wide_bcd_decode(XTCE_U128_LIT(0, 0xa), 128, true, "f",
				      NULL, &raw) == XTCE_PK_INVALID_VALUE);
}

/** Runs every check.
 *
 * @return  0; a failed check exits with 1. */
int main(void) {
	conversions();
	comparisons();
	arithmetic();
	text();
	fields();
	puts("int128_test: ok");
	return 0;
}
