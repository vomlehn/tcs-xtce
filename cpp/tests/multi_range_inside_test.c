/* Tests of the codecs generated from tests/mission/multi-range-inside.xtce
 * with --resolve-open multi-range-inside:normal-inside (ambiguous 26): the
 * values between the bounds of an AlarmMultiRanges range of the outside
 * form are normal where no other range raises them, rather than at the
 * level of a value in no range.  The Makefile builds this file both as C
 * and as C++.
 */
#include <stdio.h>

#define MRI_HOOKS /* this file defines the mission's hooks */
#include "mission/multi_range_inside.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr,
			"multi_range_inside_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Gives X's alarm level in a decoded P.
 *
 * @param x  X's value, P's one byte.
 * @return   The level, or -1 if P doesn't decode or has no alarm. */
static int level(uint8_t x) {
	xtce_pk_error err;
	xtce_pk_alarm a[mri_P_ALARMS];
	mri_P p;
	const uint8_t data[1] = {x};
	size_t n = 0;
	if (mri_P_decode(&p, data, sizeof data, &err) != XTCE_PK_OK
	    || mri_P_alarms(&p, a, &n, &err) != XTCE_PK_OK || n != 1)
		return -1;
	return a[0].level;
}

/**
 * Runs the multi-range-inside tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* Outside 20 to 80, its inclusive bounds in alarm: a warning. */
	CHECK(level(10) == XTCE_PK_WARNING);
	CHECK(level(20) == XTCE_PK_WARNING);
	CHECK(level(80) == XTCE_PK_WARNING);
	CHECK(level(200) == XTCE_PK_WARNING);
	/* Between its bounds: normal, but where the inside range raises
	 * 40 to 50 to critical. */
	CHECK(level(21) == XTCE_PK_NORMAL);
	CHECK(level(30) == XTCE_PK_NORMAL);
	CHECK(level(79) == XTCE_PK_NORMAL);
	CHECK(level(40) == XTCE_PK_CRITICAL);
	CHECK(level(45) == XTCE_PK_CRITICAL);
	if (failures) {
		fprintf(stderr, "multi_range_inside_test: %d failed\n",
			failures);
		return 1;
	}
	return 0;
}
