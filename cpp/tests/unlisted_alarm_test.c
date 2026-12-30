/* Tests of the codecs generated from tests/mission/unlisted-alarm.xtce
 * (undefined 46): the alarm level of M, an enumeration whose 8-bit
 * encoding holds raw values no label lists, for packets whose M is 0
 * (OFF), 1 (ON), 2 (FAIL), 3 and 255, as rust/tests/unlisted_alarm.rs
 * checks the Rust, the run-time codec and the Python.  The Makefile
 * builds this file, both as C and as C++, once for each header it
 * generates, defining one of:
 *
 * - UA_DEFAULT_LEVEL: --resolve-open unlisted-enum-alarm:default-level,
 *   from mission/unlisted_alarm_default_level.h;
 * - UA_WARNING: unlisted-enum-alarm:warning, from
 *   mission/unlisted_alarm_warning.h;
 *
 * each with unlisted-enum:accept.
 */
#include <stdio.h>

#if defined(UA_DEFAULT_LEVEL)
#include "mission/unlisted_alarm_default_level.h"
#elif defined(UA_WARNING)
#include "mission/unlisted_alarm_warning.h"
#else
#error "define UA_DEFAULT_LEVEL or UA_WARNING"
#endif

/* The raw values of M each packet holds. */
static const uint8_t MS[5] = {0, 1, 2, 3, 255};

/* M's level for each packet of MS, as the reading built gives it: OFF and
 * ON take the alarm's defaultAlarmLevel, watch, and FAIL its alarm's
 * critical; the values no label lists take watch under default-level and
 * warning under warning. */
static const int WANT[5] = {
	XTCE_PK_WATCH,
	XTCE_PK_WATCH,
	XTCE_PK_CRITICAL,
#if defined(UA_DEFAULT_LEVEL)
	XTCE_PK_WATCH,
	XTCE_PK_WATCH,
#else
	XTCE_PK_WARNING,
	XTCE_PK_WARNING,
#endif
};

/**
 * Runs the unlisted-alarm tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	int failures = 0;
	for (size_t i = 0; i < sizeof MS; ++i) {
		unlisted_P p;
		xtce_pk_error err;
		xtce_pk_alarm alarms[unlisted_P_ALARMS];
		if (unlisted_P_decode(&p, &MS[i], 1, &err) != XTCE_PK_OK) {
			fprintf(stderr, "unlisted_alarm_test: %u: decoding "
				"failed\n", (unsigned)MS[i]);
			++failures;
			continue;
		}
		size_t n = 0;
		if (unlisted_P_alarms(&p, alarms, &n, &err) != XTCE_PK_OK)
			n = 0;
		if (n != 1 || alarms[0].level != WANT[i]) {
			fprintf(stderr, "unlisted_alarm_test: %u: level %s, "
				"not %s\n", (unsigned)MS[i],
				n == 1 ? xtce_pk_alarm_name(alarms[0].level)
				       : "missing",
				xtce_pk_alarm_name(WANT[i]));
			++failures;
		}
	}
	if (failures) {
		fprintf(stderr, "unlisted_alarm_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
