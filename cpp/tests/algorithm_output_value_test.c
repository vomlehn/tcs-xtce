/* Tests of the codecs generated from tests/mission/algorithm-output-value.xtce
 * (undefined 100): the outputs of its algorithms, described as every
 * runtime describes them, for packets whose X is 1, 5, 10 and 255, as
 * rust/tests/algorithm_output_value.rs checks the Rust, the run-time codec
 * and the Python.  The Makefile builds this file, both as C and as C++,
 * once for each header it generates, defining one of:
 *
 * - AOV_TYPED_RAW: --resolve-open algorithm-output:typed and
 *   algorithm-output-value:raw, from
 *   mission/algorithm_output_value_typed_raw.h;
 * - AOV_DOUBLE_RAW: algorithm-output:double and algorithm-output-value:raw,
 *   from mission/algorithm_output_value_double_raw.h;
 * - AOV_DOUBLE_ENG: algorithm-output:double and
 *   algorithm-output-value:engineering, from
 *   mission/algorithm_output_value_double_eng.h;
 *
 * each with calibrated-rounding:half-away.
 */
#include <stdio.h>
#include <string.h>

#define SAT_HOOKS /* this file defines the mission's hooks */
#if defined(AOV_TYPED_RAW)
#include "mission/algorithm_output_value_typed_raw.h"
#elif defined(AOV_DOUBLE_RAW)
#include "mission/algorithm_output_value_double_raw.h"
#elif defined(AOV_DOUBLE_ENG)
#include "mission/algorithm_output_value_double_eng.h"
#else
#error "define AOV_TYPED_RAW, AOV_DOUBLE_RAW or AOV_DOUBLE_ENG"
#endif

/* The values of X each packet holds. */
static const uint8_t XS[4] = {1, 5, 10, 255};

/* The outputs of each packet of XS, as the reading built gives them:
 * AoCal, X / 4 of a 16-bit integer calibrated 10 + 2x; AoMode, X / 4 of an
 * enumeration with OFF for 0 and ON for 1 to 2; AoCtx, X / 2 of a float
 * calibrated 3x, or 1000 + x where X is 10; AoSpline, X of a float
 * calibrated by a spline from (0, 0) to (4, 40); and AoPlain, X - 1 of an
 * uncalibrated byte. */
static const char* const WANT[4] = {
#if defined(AOV_TYPED_RAW)
	"ao_cal=11, ao_mode=OFF, ao_ctx=1.5, ao_spline=10.0, ao_plain=0",
	"ao_cal=13, ao_mode=ON, ao_ctx=7.5, ao_spline=error(Calibration), "
	"ao_plain=4",
	"ao_cal=15, ao_mode=error(InvalidValue), ao_ctx=1005.0, "
	"ao_spline=error(Calibration), ao_plain=9",
	"ao_cal=138, ao_mode=error(InvalidValue), ao_ctx=382.5, "
	"ao_spline=error(Calibration), ao_plain=254",
#elif defined(AOV_DOUBLE_RAW)
	"ao_cal=10.5, ao_mode=0.25, ao_ctx=1.5, ao_spline=10.0, ao_plain=0.0",
	"ao_cal=12.5, ao_mode=1.25, ao_ctx=7.5, ao_spline=error(Calibration), "
	"ao_plain=4.0",
	"ao_cal=15.0, ao_mode=2.5, ao_ctx=1005.0, "
	"ao_spline=error(Calibration), ao_plain=9.0",
	"ao_cal=137.5, ao_mode=63.75, ao_ctx=382.5, "
	"ao_spline=error(Calibration), ao_plain=254.0",
#else
	"ao_cal=0.25, ao_mode=0.25, ao_ctx=0.5, ao_spline=1.0, ao_plain=0.0",
	"ao_cal=1.25, ao_mode=1.25, ao_ctx=2.5, ao_spline=5.0, ao_plain=4.0",
	"ao_cal=2.5, ao_mode=2.5, ao_ctx=5.0, ao_spline=10.0, ao_plain=9.0",
	"ao_cal=63.75, ao_mode=63.75, ao_ctx=127.5, ao_spline=255.0, "
	"ao_plain=254.0",
#endif
};

/**
 * Decodes a packet of each X and checks its outputs.
 *
 * @return 0 if every output is as expected, 1 if not.
 */
int main(void)
{
	int failures = 0;
	for (size_t i = 0; i < sizeof XS; ++i) {
		sat_P p;
		xtce_pk_error err;
		xtce_pk_output out[sat_P_ALGORITHMS];
		char got[256];
		if (sat_P_decode(&p, &XS[i], 1, &err) != 0) {
			fprintf(stderr, "algorithm_output_value_test: X=%u: "
				"decoding failed with %d\n", XS[i], err.code);
			++failures;
			continue;
		}
		size_t n = 0;
		if (sat_P_algorithms(&p, out, &n, &err) != XTCE_PK_OK) {
			fprintf(stderr, "algorithm_output_value_test: X=%u: "
				"algorithms failed with %d\n", XS[i],
				err.code);
			++failures;
			continue;
		}
		xtce_pk_describe_outputs(out, n, got, sizeof got);
		if (strcmp(got, WANT[i]) != 0) {
			fprintf(stderr, "algorithm_output_value_test: X=%u: "
				"got \"%s\", want \"%s\"\n", XS[i], got,
				WANT[i]);
			++failures;
		}
	}
	if (failures != 0)
		return 1;
	printf("algorithm_output_value_test: all checks hold\n");
	return 0;
}
