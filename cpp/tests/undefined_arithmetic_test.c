/* Tests of the codecs generated from tests/mission/undefined-arithmetic.xtce
 * (undefined 47): the outputs of its algorithms, and Q's value, for packets
 * whose operations XTCE leaves undefined, as
 * rust/tests/undefined_arithmetic.rs checks the Rust, the run-time codec
 * and the Python.  The Makefile builds this file, both as C and as C++,
 * once for each header it generates, defining one of:
 *
 * - UA_FAIL: --resolve-open undefined-arithmetic:runtime-error, from
 *   mission/undefined_arithmetic_fail.h;
 * - UA_FLOAT: undefined-arithmetic:float-result, from
 *   mission/undefined_arithmetic_float.h.
 */
#include <math.h>
#include <stdio.h>
#include <string.h>

#if defined(UA_FAIL)
#include "mission/undefined_arithmetic_fail.h"
#elif defined(UA_FLOAT)
#include "mission/undefined_arithmetic_float.h"
#else
#error "define UA_FAIL or UA_FLOAT"
#endif

/* The packets whose outputs are checked: X and Y. */
static const uint8_t PACKETS[3][2] = {{4, 4}, {0, 4}, {1, 4}};

/* The outputs of each of PACKETS: Ratio, 8 / X, and Log, ln(X - 1). */
static const char* const WANT[3] = {
#if defined(UA_FAIL)
	"ratio=2.0, log=1.0986122886681096",
	"ratio=error(Undefined), log=error(Undefined)",
	"ratio=8.0, log=error(Undefined)",
#else
	"ratio=2.0, log=1.0986122886681096",
	"ratio=INF, log=NaN",
	"ratio=8.0, log=-INF",
#endif
};

/**
 * Decodes each packet and checks its outputs, and decodes a packet whose Y
 * is 0, which Q's calibrator divides 100 by.
 *
 * @return 0 if everything is as expected, 1 if not.
 */
int main(void)
{
	int failures = 0;
	for (size_t i = 0; i < 3; ++i) {
		sat_P p;
		xtce_pk_error err;
		xtce_pk_output out[sat_P_ALGORITHMS];
		char got[256];
		if (sat_P_decode(&p, PACKETS[i], 2, &err) != 0) {
			fprintf(stderr, "undefined_arithmetic_test: %zu: "
				"decoding failed with %d\n", i, err.code);
			++failures;
			continue;
		}
		size_t n = 0;
		if (sat_P_algorithms(&p, out, &n, &err) != XTCE_PK_OK) {
			fprintf(stderr, "undefined_arithmetic_test: %zu: "
				"algorithms failed with %d\n", i, err.code);
			++failures;
			continue;
		}
		xtce_pk_describe_outputs(out, n, got, sizeof got);
		if (strcmp(got, WANT[i]) != 0) {
			fprintf(stderr, "undefined_arithmetic_test: %zu: "
				"got \"%s\", want \"%s\"\n", i, got, WANT[i]);
			++failures;
		}
	}
	static const uint8_t ZERO[2] = {4, 0};
	sat_P p;
	xtce_pk_error err = XTCE_PK_ZERO;
	int rc = sat_P_decode(&p, ZERO, 2, &err);
#if defined(UA_FAIL)
	const char* why = "/ with a divisor, x2, of 0";
	if (rc != XTCE_PK_UNDEFINED || err.detail == NULL ||
	    strcmp(err.detail, why) != 0 || strcmp(err.field, "Q") != 0) {
		fprintf(stderr, "undefined_arithmetic_test: Y 0: got %d, "
			"%s, %s\n", rc, err.field ? err.field : "(null)",
			err.detail ? err.detail : "(null)");
		++failures;
	}
#else
	if (rc != 0 || !isinf(p.q) || p.q < 0) {
		fprintf(stderr, "undefined_arithmetic_test: Y 0: got %d, %g\n",
			rc, rc == 0 ? p.q : 0.0);
		++failures;
	}
#endif
	if (failures != 0)
		return 1;
	printf("undefined_arithmetic_test: all checks hold\n");
	return 0;
}
