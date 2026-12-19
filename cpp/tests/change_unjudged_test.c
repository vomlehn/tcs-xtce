/* Tests of the codecs generated from tests/mission/change-unjudged.xtce
 * with --resolve-open change-span:alternate-samples (incomplete 19): the
 * level each _monitor gives X and Y on a run of five packets, the fourth
 * of which falls between the samples judged, as
 * rust/tests/change_unjudged.rs checks the Rust.  The Makefile builds
 * this file, both as C and as C++, once for each header it generates,
 * defining one of:
 *
 * - UJ_NORMAL: change-unjudged:normal, from
 *   mission/change_unjudged_normal.h;
 * - UJ_NO_LEVEL: change-unjudged:no-level, from
 *   mission/change_unjudged_no_level.h;
 * - UJ_CARRY: change-unjudged:carry-previous, from
 *   mission/change_unjudged_carry.h;
 *
 * each with change-too-few:normal.
 */
#include <stdio.h>

#define UNJUDGED_HOOKS /* this file defines the mission's hooks */
#if defined(UJ_NORMAL)
#include "mission/change_unjudged_normal.h"
#elif defined(UJ_NO_LEVEL)
#include "mission/change_unjudged_no_level.h"
#elif defined(UJ_CARRY)
#include "mission/change_unjudged_carry.h"
#else
#error "define UJ_NORMAL, UJ_NO_LEVEL or UJ_CARRY"
#endif

/* The number of packets each run decodes. */
#define RUNS 5

/* The value of both X and Y in each packet: the third is judged against
 * the first, the fifth against the third, and the fourth falls between. */
static const uint8_t VALUES[RUNS] = {10, 20, 10, 30, 40};

/* The levels of X in each packet, as the reading built gives them. */
static const int WANT_X[RUNS] = {
	XTCE_PK_NORMAL, XTCE_PK_NORMAL, XTCE_PK_WARNING,
#if defined(UJ_NORMAL)
	XTCE_PK_NORMAL,
#elif defined(UJ_NO_LEVEL)
	XTCE_PK_ABSENT,
#else
	XTCE_PK_WARNING,
#endif
	XTCE_PK_NORMAL,
};

/* The levels of Y, which returns to normal only after two normal samples
 * in a row: the fourth counts as one under normal, and isn't counted
 * under the others. */
static const int WANT_Y[RUNS] = {
	XTCE_PK_NORMAL, XTCE_PK_NORMAL, XTCE_PK_WARNING,
#if defined(UJ_NORMAL)
	XTCE_PK_WARNING, XTCE_PK_NORMAL,
#elif defined(UJ_NO_LEVEL)
	XTCE_PK_ABSENT, XTCE_PK_WARNING,
#else
	XTCE_PK_WARNING, XTCE_PK_WARNING,
#endif
};

/**
 * Monitors a packet of each value and checks the levels of X and Y.
 *
 * @return 0 if every level is as expected, 1 if not.
 */
int main(void)
{
	int failures = 0;
	unjudged_AlarmMonitor m;
	unjudged_AlarmMonitor_init(&m);
	for (size_t i = 0; i < RUNS; ++i) {
		const uint8_t data[2] = {VALUES[i], VALUES[i]};
		unjudged_P p;
		xtce_pk_error err;
		xtce_pk_alarm out[unjudged_P_ALARMS];
		size_t n = 0;
		if (unjudged_P_decode(&p, data, sizeof data, &err) != 0 ||
				unjudged_P_monitor(&p, &m, (double)i, out, &n,
					&err) != 0) {
			fprintf(stderr, "change_unjudged_test: packet %zu: "
				"failed with %d\n", i, err.code);
			++failures;
			continue;
		}
		if (n != 2 || out[0].level != WANT_X[i] ||
				out[1].level != WANT_Y[i]) {
			fprintf(stderr, "change_unjudged_test: packet %zu: "
				"%zu levels, X %d and Y %d, want X %d and "
				"Y %d\n", i, n, n > 0 ? out[0].level : -1,
				n > 1 ? out[1].level : -1, WANT_X[i],
				WANT_Y[i]);
			++failures;
		}
	}
	if (failures != 0)
		return 1;
	printf("change_unjudged_test: all checks hold\n");
	return 0;
}
