/* Tests of the codecs generated from tests/mission/repeat-encode.xtce
 * (ambiguous 107): encoding the copies of an entry with a RepeatEntry, as
 * rust/tests/repeat_encode.rs checks the Rust, the run-time codec and the
 * Python.  Decoding gives every copy under both readings.  The Makefile
 * builds this file, both as C and as C++, once for each header it
 * generates, defining one of:
 *
 * - REP_EACH: --resolve-open repeat-encode:each-copy, from
 *   mission/repeat_encode_each.h, where encoding takes a value for each
 *   copy and works a count another value gives out from the list's
 *   length;
 * - REP_SAME: repeat-encode:same-value, from mission/repeat_encode_same.h,
 *   where encoding takes one value, written into every copy, and the
 *   program gives a count another value gives;
 *
 * each with repeat-count:count-all.
 */
#include <stdio.h>
#include <string.h>

#define REP_HOOKS /* this file defines the mission's hooks */
#if defined(REP_EACH)
#include "mission/repeat_encode_each.h"
#elif defined(REP_SAME)
#include "mission/repeat_encode_same.h"
#else
#error "define REP_EACH or REP_SAME"
#endif

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "repeat_encode_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Says whether an encoded packet holds the bytes expected.
 *
 * @param got   The bytes encoded.
 * @param len   How many there are.
 * @param want  The bytes expected.
 * @param n     How many are expected.
 * @return      Whether they are the same. */
static bool same_bytes(const uint8_t* got, size_t len, const uint8_t* want,
	size_t n) {
	return len == n && memcmp(got, want, n) == 0;
}

/**
 * Runs the repeat-encode tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	uint8_t buf[64];
	size_t len = 0;
	xtce_pk_error err;
	rep_Fixed f;
	rep_Counted c;
	rep_Records r;
	rep_Set s;

	memset(&f, 0, sizeof f);
	memset(&c, 0, sizeof c);
	memset(&r, 0, sizeof r);
	memset(&s, 0, sizeof s);

	/* Decoding gives every copy, whichever the reading. */
	{
		static const uint8_t data[] = {3, 6, 7, 8};
		CHECK(rep_Counted_decode(&c, data, sizeof data, &err) == 0);
		CHECK(c.x.len == 3 && c.x.data[0] == 6 && c.x.data[2] == 8);
	}
#if defined(REP_EACH)
	{
		static const uint8_t want[] = {1, 0, 2, 0, 3, 9};
		f.x.len = 3;
		f.x.data[0] = 1;
		f.x.data[1] = 2;
		f.x.data[2] = 3;
		f.y = 9;
		CHECK(rep_Fixed_encode(&f, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
		/* One value isn't a value for each copy. */
		f.x.len = 1;
		CHECK(rep_Fixed_encode(&f, buf, sizeof buf, &len, &err)
			== XTCE_PK_BAD_SIZE);
	}
	{
		/* N is worked out from the list's length. */
		static const uint8_t want[] = {2, 4, 5};
		c.x.len = 2;
		c.x.data[0] = 4;
		c.x.data[1] = 5;
		CHECK(rep_Counted_encode(&c, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
	{
		static const uint8_t want[] = {2, 1, 2, 3, 4};
		r.rec.len = 2;
		r.rec.data[0].a = 1;
		r.rec.data[0].b = 2;
		r.rec.data[1].a = 3;
		r.rec.data[1].b = 4;
		CHECK(rep_Records_encode(&r, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
	{
		static const uint8_t want[] = {1, 2};
		s.v.len = 2;
		s.v.data[0] = 1;
		s.v.data[1] = 2;
		CHECK(rep_Set_encode(&s, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
#else
	{
		static const uint8_t want[] = {7, 0, 7, 0, 7, 9};
		f.x.len = 1;
		f.x.data[0] = 7;
		f.y = 9;
		CHECK(rep_Fixed_encode(&f, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
		/* A value for each copy isn't one value. */
		f.x.len = 3;
		CHECK(rep_Fixed_encode(&f, buf, sizeof buf, &len, &err)
			== XTCE_PK_BAD_SIZE);
	}
	{
		/* N is the program's to give. */
		static const uint8_t want[] = {3, 6, 6, 6};
		c.n = 3;
		c.x.len = 1;
		c.x.data[0] = 6;
		CHECK(rep_Counted_encode(&c, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
	{
		static const uint8_t want[] = {2, 5, 6, 5, 6};
		r.n = 2;
		r.rec.len = 1;
		r.rec.data[0].a = 5;
		r.rec.data[0].b = 6;
		CHECK(rep_Records_encode(&r, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
	{
		static const uint8_t want[] = {3, 3};
		s.v.len = 1;
		s.v.data[0] = 3;
		CHECK(rep_Set_encode(&s, buf, sizeof buf, &len, &err) == 0);
		CHECK(same_bytes(buf, len, want, sizeof want));
	}
#endif
	if (failures) {
		fprintf(stderr, "%d check(s) failed\n", failures);
		return 1;
	}
	return 0;
}
