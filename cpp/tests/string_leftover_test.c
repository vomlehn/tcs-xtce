/* Tests of the codecs generated from tests/mission/string-leftover.xtce
 * (undefined 6): strings whose size another value gives, with space left
 * after their content, as rust/tests/string_leftover.rs checks the Rust,
 * the run-time codec and the Python.  Encoding writes zeros in that
 * space.  The Makefile builds this file, both as C and as C++, once for
 * each header it generates, defining one of:
 *
 * - SL_UNCHECKED: --resolve-open unused-bits:unchecked, from
 *   mission/string_leftover_unchecked.h, whose decoding ignores the
 *   space;
 * - SL_ZERO: unused-bits:must-be-zero, from
 *   mission/string_leftover_zero.h, whose decoding fails with
 *   XTCE_PK_UNUSED unless the space is zero.
 */
#include <stdio.h>
#include <string.h>

#if defined(SL_UNCHECKED)
#include "mission/string_leftover_unchecked.h"
#elif defined(SL_ZERO)
#include "mission/string_leftover_zero.h"
#else
#error "define SL_UNCHECKED or SL_ZERO"
#endif

/* P with N and M 4, S "ab" and T "cd", and Z 127: one zero byte left
 * after S's terminator, and one after T's characters. */
static const uint8_t GOOD[11] = {4, 'a', 'b', 0, 0, 4, 2, 'c', 'd', 0, 127};

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "string_leftover_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Decodes GOOD with one byte changed.
 *
 * @param at   The byte to change.
 * @param to   Its new value.
 * @param out  Filled in with what was decoded.
 * @return     What decoding returned. */
static int decode(size_t at, uint8_t to, left_P* out) {
	uint8_t data[sizeof GOOD];
	xtce_pk_error err;
	memcpy(data, GOOD, sizeof GOOD);
	data[at] = to;
	return left_P_decode(out, data, sizeof data, &err);
}

/**
 * Runs the string-leftover tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	left_P p;
	uint8_t buf[left_P_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	int want;

	CHECK(decode(4, 0, &p) == 0);
	CHECK(p.s.len == 2 && memcmp(p.s.data, "ab", 2) == 0);
	CHECK(p.t.len == 2 && memcmp(p.t.data, "cd", 2) == 0);
	CHECK(p.z == 127);
	CHECK(left_P_encode(&p, buf, sizeof buf, &len, &err) == 0);
	CHECK(len == sizeof GOOD && memcmp(buf, GOOD, sizeof GOOD) == 0);
#if defined(SL_ZERO)
	want = XTCE_PK_UNUSED;
#else
	want = 0;
#endif
	/* The byte after S's terminator, then the one after T's "cd". */
	CHECK(decode(4, 1, &p) == want);
	CHECK(decode(9, 1, &p) == want);
	if (failures) {
		fprintf(stderr, "string_leftover_test: %d failures\n",
			failures);
		return 1;
	}
	return 0;
}
