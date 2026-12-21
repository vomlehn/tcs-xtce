/* Tests of the codecs generated from
 * tests/mission/percent-change-baseline.xtce (incomplete 22): the level
 * each _monitor gives X, a warning on a rise of 40% or more, and Y, a
 * warning on a fall of 40% or more, on a run of
 * packets whose earlier samples are 0 or negative, as
 * rust/tests/percent_change_baseline.rs checks the Rust.  The Makefile
 * builds this file, both as C and as C++, once for each header it
 * generates, defining one of:
 *
 * - PB_OLD: percent-change-baseline-zero:tcsxtce-0 (error) and
 *   percent-change-baseline-negative:tcsxtce-0 (absolute), from
 *   mission/percent_change_baseline_old.h;
 * - PB_NO_ALARM: no-alarm and signed, from
 *   mission/percent_change_baseline_no_alarm.h;
 * - PB_INFINITE: infinite and absolute, from
 *   mission/percent_change_baseline_infinite.h;
 *
 * each with change-too-few:normal and change-sign:signed.
 */
#include <stdio.h>

#define PERCENT_BASELINE_HOOKS /* this file defines the mission's hooks */
#if defined(PB_OLD)
#include "mission/percent_change_baseline_old.h"
#elif defined(PB_NO_ALARM)
#include "mission/percent_change_baseline_no_alarm.h"
#elif defined(PB_INFINITE)
#include "mission/percent_change_baseline_infinite.h"
#else
#error "define PB_OLD, PB_NO_ALARM or PB_INFINITE"
#endif

/* The most packets a run decodes. */
#define RUNS 6

/* A level that stands for the monitor failing with XTCE_PK_PERCENT_OF_ZERO,
 * after which a run stops. */
#define FAILS (-100)

/* N and W, short for the levels a run expects. */
#define N XTCE_PK_NORMAL
#define W XTCE_PK_WARNING

/* One run: the values of X and Y in each packet, and the levels wanted. */
struct run {
	/* The packets the run decodes. */
	size_t len;
	/* The value of both X and Y in each packet. */
	int8_t values[RUNS];
	/* The level of X in each packet, or FAILS. */
	int want_x[RUNS];
	/* The level of Y in each packet, or FAILS. */
	int want_y[RUNS];
};

/* The runs of the reading built: a rise from 0, a fall to 0, no change
 * from 0, a fall from 0 and a rise from -10 to -5; under PB_OLD, which
 * fails on the first, a separate run from -10 to -5. */
static const struct run RUNS_BUILT[] = {
#if defined(PB_OLD)
	{2, {0, 5}, {N, FAILS}, {N, FAILS}},
	{2, {-10, -5}, {N, W}, {N, N}},
#elif defined(PB_NO_ALARM)
	{6, {0, 5, 0, 0, -10, -5}, {N, N, N, N, N, N}, {N, N, W, N, N, W}},
#else
	{6, {0, 5, 0, 0, -10, -5}, {N, W, N, N, N, W}, {N, N, W, N, W, N}},
#endif
};

/**
 * Monitors the packets of one run and checks the levels of X and Y.
 *
 * @param r  The run.
 * @return   The number of checks that failed.
 */
static int check_run(const struct run *r)
{
	int failures = 0;
	percent_baseline_AlarmMonitor m;
	percent_baseline_AlarmMonitor_init(&m);
	for (size_t i = 0; i < r->len; ++i) {
		const uint8_t data[2] = {(uint8_t)r->values[i],
					 (uint8_t)r->values[i]};
		percent_baseline_P p;
		xtce_pk_error err;
		xtce_pk_alarm out[percent_baseline_P_ALARMS];
		size_t n = 0;
		if (percent_baseline_P_decode(&p, data, sizeof data, &err)
		    != 0) {
			fprintf(stderr, "percent_change_baseline_test: packet "
				"%zu: decode failed with %d\n", i, err.code);
			return failures + 1;
		}
		if (percent_baseline_P_monitor(&p, &m, (double)i, out, &n,
					       &err) != 0) {
			if (r->want_x[i] != FAILS
			    || err.code != XTCE_PK_PERCENT_OF_ZERO) {
				fprintf(stderr, "percent_change_baseline_test: "
					"packet %zu: failed with %d\n", i,
					err.code);
				++failures;
			}
			return failures;
		}
		if (n != 2 || out[0].level != r->want_x[i]
		    || out[1].level != r->want_y[i]) {
			fprintf(stderr, "percent_change_baseline_test: packet "
				"%zu: %zu levels, X %d and Y %d, want X %d and "
				"Y %d\n", i, n, n > 0 ? out[0].level : -1,
				n > 1 ? out[1].level : -1, r->want_x[i],
				r->want_y[i]);
			++failures;
		}
	}
	return failures;
}

/**
 * Runs each run of the reading built.
 *
 * @return 0 if every level is as expected, 1 if not.
 */
int main(void)
{
	int failures = 0;
	for (size_t i = 0; i < sizeof RUNS_BUILT / sizeof RUNS_BUILT[0]; ++i)
		failures += check_run(&RUNS_BUILT[i]);
	if (failures != 0)
		return 1;
	printf("percent_change_baseline_test: all checks hold\n");
	return 0;
}
