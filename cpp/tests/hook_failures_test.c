/* Tests of custom algorithms whose functions report that they can't
 * answer: each failure is an error naming the algorithm, in the generated
 * C and in the run-time codec's C bridge alike, never a silent false,
 * level or checksum, as rust/tests/hook_failures.rs checks the generated
 * Rust and the run-time codec.  The Makefile generates the C of
 * tests/mission/hook-failures.xtce under validity-effect:no-alarm, prefix
 * sat_, and, for a value an algorithm reads as withheld, under
 * validity-effect:withhold, prefix hfw_, and builds this file both as C
 * and as C++.
 *
 * Every function here answers from C, the packet's first byte: Present
 * can't answer for 0xFA, Valid for 0xFF (and says false for 0xF8),
 * Context for 0xF9, Level gives no level for 0xFE and level 6, no level,
 * for 0xFD, and Sum can't compute the checksum when the packet's first
 * byte is 0xFC.  Otherwise Present and Valid hold, Context holds for 1,
 * and Level gives 2, a warning.
 *
 * The run-time tests also check that a function set after a packet is
 * unpacked is the one called when that packet's alarms, validity and
 * outputs are asked for.
 *
 * Usage: hook_failures_test MISSIONS, the directory holding
 * hook-failures.xtce.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SAT_HOOKS /* this file defines the missions' hooks */
#define HFW_HOOKS
#include "mission/hook_failures.h"
#include "mission/hook_failures_withhold.h"

/* C for which Present can't answer. */
#define NO_PRESENT 0xFA
/* C for which Valid can't answer. */
#define NO_VALID 0xFF
/* C for which Valid says false. */
#define INVALID 0xF8
/* C for which Context can't answer. */
#define NO_CONTEXT 0xF9
/* C for which Level gives no level. */
#define NO_LEVEL 0xFE
/* C for which Level gives 6, which is no level. */
#define LEVEL_SIX 0xFD
/* The first byte for which Sum can't compute the checksum. */
#define NO_SUM 0xFC

/* The readings the run-time codec reads the mission with, as the
 * Makefile generates the C; the alarm context has no DefaultAlarm, so
 * context-none-active takes tcs-xtce 0's reading (incomplete 42). */
#define BASE                                                                \
	"custom-alarm-level:hook-level,algorithm-names:share,"              \
	"trigger-update:every-sample,context-none-active:normal"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "hook_failures_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Present: whether Q is there.
 *
 * @param c    C.
 * @param out  Receives true.
 * @return     False for NO_PRESENT, and otherwise true. */
static bool present(uint8_t c, bool* out) {
	*out = true;
	return c != NO_PRESENT;
}

/** Valid: whether V and A are valid; given K, WValid, whether W is.
 *
 * @param c    C, or K.
 * @param out  Receives false for INVALID, and otherwise true.
 * @return     False for NO_VALID, and otherwise true. */
static bool valid(uint8_t c, bool* out) {
	*out = c != INVALID;
	return c != NO_VALID;
}

/** Context: whether A's context alarm applies.
 *
 * @param c    C.
 * @param out  Receives whether C is 1.
 * @return     False for NO_CONTEXT, and otherwise true. */
static bool context(uint8_t c, bool* out) {
	*out = c == 1;
	return c != NO_CONTEXT;
}

/** Level: L's alarm level.
 *
 * @param c    C.
 * @param out  Receives 6 for LEVEL_SIX, and otherwise 2.
 * @return     False for NO_LEVEL, and otherwise true. */
static bool level(uint8_t c, uint8_t* out) {
	*out = c == LEVEL_SIX ? 6 : 2;
	return c != NO_LEVEL;
}

/** Sum: the low byte of the sum of the bytes covered.
 *
 * @param d      The packet's bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the sum.
 * @return       False when the packet's first byte is NO_SUM, and
 *               otherwise true. */
static bool sum(const uint8_t* d, size_t start, size_t end, uint64_t* out) {
	uint64_t s = 0;
	if (d[0] == NO_SUM)
		return false;
	for (size_t i = start / 8; i < end / 8; i++)
		s += d[i];
	*out = s & 0xff;
	return true;
}

/* The functions of each generated mission's algorithms, each calling
 * the one above with C (WValid's with K): for prefix sat_, then for
 * prefix hfw_. */
#define HOOKS(px)                                                           \
	static bool px##present_hook(const px##present_inputs* in,         \
				     bool* out) {                          \
		return present(in->c, out);                                 \
	}                                                                   \
	static bool px##valid_hook(const px##valid_inputs* in,             \
				   bool* out) {                            \
		return valid(in->c, out);                                   \
	}                                                                   \
	static bool px##context_hook(const px##context_inputs* in,         \
				     bool* out) {                          \
		return context(in->c, out);                                 \
	}                                                                   \
	static bool px##level_hook(const px##level_inputs* in,             \
				   uint8_t* out) {                         \
		return level(in->c, out);                                   \
	}                                                                   \
	static bool px##w_valid_hook(const px##w_valid_inputs* in,         \
				     bool* out) {                          \
		return valid(in->c, out);                                   \
	}                                                                   \
	static void px##set_hooks(void) {                                   \
		px##hook_present = px##present_hook;                        \
		px##hook_valid = px##valid_hook;                            \
		px##hook_context = px##context_hook;                        \
		px##hook_level = px##level_hook;                            \
		px##hook_sum = sum;                                         \
		px##hook_w_valid = px##w_valid_hook;                        \
	}
HOOKS(sat_)
HOOKS(hfw_)

/** Gives a packet's bytes: C, Q 0, V 3, A 9, L 0, U 0 and the checksum,
 * encoded with C 1, then C set to `c`.
 *
 * @param c    C.
 * @param out  Receives the bytes, sat_P_MAX_BYTES of them at most; the
 *             checksum is then right only for C 1.
 * @return     How many there are. */
static size_t bytes(uint8_t c, uint8_t* out) {
	sat_P p;
	size_t len = 0;
	xtce_pk_error err;
	sat_P_init(&p);
	p.c = 1;
	p.has_q = true;
	p.v = 3;
	p.a = 9;
	if (sat_P_encode(&p, out, sat_P_MAX_BYTES, &len, &err) != XTCE_PK_OK)
		abort();
	out[0] = c;
	return len;
}

/** Gives a packet's bytes with a right checksum.
 *
 * @param c    C, which must not stop Present or Sum.
 * @param out  Receives the bytes, sat_P_MAX_BYTES of them at most.
 * @return     How many there are. */
static size_t packet(uint8_t c, uint8_t* out) {
	sat_P p;
	size_t len = 0;
	xtce_pk_error err;
	sat_P_init(&p);
	p.c = c;
	p.has_q = true;
	p.v = 3;
	p.a = 9;
	if (sat_P_encode(&p, out, sat_P_MAX_BYTES, &len, &err) != XTCE_PK_OK)
		abort();
	return len;
}

/** What the generated C's _alarms gave a packet. */
typedef struct levels {
	/* The levels of A, L and U, in order. */
	int level[3];
	/* What _alarms returned. */
	int rc;
	/* The error it recorded, where `rc` isn't XTCE_PK_OK. */
	xtce_pk_error err;
} levels;

/** Gives the levels the generated C's _alarms gives a packet, and what
 * it returns.
 *
 * @param c  C.
 * @return   The levels and the result. */
static levels generated_levels(uint8_t c) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(c, b), n = 0;
	sat_P p;
	xtce_pk_alarm a[sat_P_ALARMS];
	levels got;
	memset(&got, 0, sizeof got);
	if (sat_P_decode(&p, b, len, &got.err) != XTCE_PK_OK)
		abort();
	got.rc = sat_P_alarms(&p, a, &n, &got.err);
	if (n != 3)
		abort();
	for (size_t i = 0; i < 3; i++)
		got.level[i] = a[i].level;
	return got;
}

/** Says whether an error is of a code and names what it should.
 *
 * @param e       The error.
 * @param code    The XTCE_PK_ code.
 * @param field   The value it must name in its field, or NULL for a
 *                criterion's error, whose field names the algorithm.
 * @param alg     The algorithm it must name: in its detail, or for a
 *                criterion's error in its field.
 * @return        Whether it is and does. */
static bool is(const xtce_pk_error* e, int code, const char* field,
	const char* alg) {
	if (field == NULL)
		return e->code == code && e->field != NULL
		       && strcmp(e->field, alg) == 0 && e->detail == NULL;
	return e->code == code && e->field != NULL
	       && strcmp(e->field, field) == 0 && e->detail != NULL
	       && strcmp(e->detail, alg) == 0;
}

/** Checks the generated C with every function answering: A a warning
 * outside 0 to 5 in Context, L's level 2, and U's Unset, whose function
 * isn't set, level 0, normal; both fields valid. */
static void generated_answers(void) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(1, b), n = 0;
	levels got = generated_levels(1);
	xtce_pk_validity v[sat_P_VALIDITY];
	xtce_pk_error err;
	sat_P p;
	CHECK(got.rc == XTCE_PK_OK);
	CHECK(got.level[0] == XTCE_PK_WARNING);
	CHECK(got.level[1] == XTCE_PK_WARNING);
	CHECK(got.level[2] == XTCE_PK_NORMAL);
	CHECK(sat_P_decode(&p, b, len, &err) == XTCE_PK_OK);
	CHECK(sat_P_validity(&p, v, &n, &err) == XTCE_PK_OK);
	CHECK(n == 2 && v[0].valid == 1 && v[1].valid == 1);
}

/** Checks that a criterion that fails stops the generated decoding and
 * encoding. */
static void generated_present(void) {
	uint8_t b[sat_P_MAX_BYTES], out[sat_P_MAX_BYTES];
	size_t len = bytes(NO_PRESENT, b), olen = 0;
	xtce_pk_error err;
	sat_P p;
	CHECK(sat_P_decode(&p, b, len, &err) == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&err, XTCE_PK_CRITERION_FAILED, NULL, "Present"));
	sat_P_init(&p);
	p.c = NO_PRESENT;
	p.has_q = true;
	CHECK(sat_P_encode(&p, out, sizeof out, &olen, &err)
	      == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&err, XTCE_PK_CRITERION_FAILED, NULL, "Present"));
}

/** Checks that a ValidityCondition's criterion that fails is an error of
 * _validity and _alarms; A's own condition can't be evaluated, so it has
 * no level, and the others are still judged. */
static void generated_validity(void) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(NO_VALID, b), n = 0;
	xtce_pk_validity v[sat_P_VALIDITY];
	xtce_pk_output o[sat_P_ALGORITHMS];
	xtce_pk_error err;
	levels got;
	sat_P p;
	CHECK(sat_P_decode(&p, b, len, &err) == XTCE_PK_OK);
	CHECK(sat_P_validity(&p, v, &n, &err) == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&err, XTCE_PK_CRITERION_FAILED, NULL, "Valid"));
	got = generated_levels(NO_VALID);
	CHECK(got.rc == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&got.err, XTCE_PK_CRITERION_FAILED, NULL, "Valid"));
	CHECK(got.level[0] == XTCE_PK_ABSENT);
	CHECK(got.level[1] == XTCE_PK_WARNING);
	CHECK(got.level[2] == XTCE_PK_NORMAL);
	/* Without withholding, the algorithm doesn't read the condition. */
	CHECK(sat_P_algorithms(&p, o, &n, &err) == XTCE_PK_OK && n == 1);
}

/** Checks that an alarm context's criterion that fails is an error of
 * _alarms and of _monitor alike. */
static void generated_context(void) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(NO_CONTEXT, b), n = 0;
	levels got = generated_levels(NO_CONTEXT);
	xtce_pk_alarm a[sat_P_ALARMS];
	sat_AlarmMonitor m;
	xtce_pk_error err;
	sat_P p;
	CHECK(got.rc == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&got.err, XTCE_PK_CRITERION_FAILED, NULL, "Context"));
	CHECK(got.level[0] == XTCE_PK_ABSENT);
	CHECK(got.level[1] == XTCE_PK_WARNING);
	CHECK(got.level[2] == XTCE_PK_NORMAL);
	CHECK(sat_P_decode(&p, b, len, &err) == XTCE_PK_OK);
	sat_AlarmMonitor_init(&m);
	CHECK(sat_P_monitor(&p, &m, 0.0, a, &n, &err)
	      == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&err, XTCE_PK_CRITERION_FAILED, NULL, "Context"));
	CHECK(n == 3 && a[0].level == XTCE_PK_ABSENT
	      && a[1].level == XTCE_PK_WARNING);
}

/** Checks that a custom alarm that gives no level, or level 6, is an
 * error naming the value and the algorithm, the level too for 6. */
static void generated_alarm(void) {
	levels got = generated_levels(NO_LEVEL);
	CHECK(got.rc == XTCE_PK_ALARM_FAILED);
	CHECK(is(&got.err, XTCE_PK_ALARM_FAILED, "l", "Level"));
	CHECK(got.level[0] == XTCE_PK_NORMAL);
	CHECK(got.level[1] == XTCE_PK_ABSENT);
	CHECK(got.level[2] == XTCE_PK_NORMAL);
	got = generated_levels(LEVEL_SIX);
	CHECK(got.rc == XTCE_PK_ALARM_LEVEL);
	CHECK(is(&got.err, XTCE_PK_ALARM_LEVEL, "l", "Level"));
	CHECK(got.err.bits == 6);
	CHECK(got.level[0] == XTCE_PK_NORMAL);
	CHECK(got.level[1] == XTCE_PK_ABSENT);
	CHECK(got.level[2] == XTCE_PK_NORMAL);
}

/** Checks that a custom checksum that fails is an error of the
 * generated decoding and encoding. */
static void generated_checksum(void) {
	uint8_t b[sat_P_MAX_BYTES], out[sat_P_MAX_BYTES];
	size_t len = bytes(NO_SUM, b), olen = 0;
	xtce_pk_error err;
	sat_P p;
	CHECK(sat_P_decode(&p, b, len, &err) == XTCE_PK_CHECKSUM_FAILED);
	CHECK(is(&err, XTCE_PK_CHECKSUM_FAILED, "S", "Sum"));
	sat_P_init(&p);
	p.c = NO_SUM;
	p.has_q = true;
	CHECK(sat_P_encode(&p, out, sizeof out, &olen, &err)
	      == XTCE_PK_CHECKSUM_FAILED);
	CHECK(is(&err, XTCE_PK_CHECKSUM_FAILED, "S", "Sum"));
}

/** Gives D, Plus's output, from the withholding C's _algorithms.
 *
 * @param c    C.
 * @param out  Receives D, NAN when it is absent.
 * @param err  Receives the error, if any.
 * @return     What _algorithms returned. */
static int withheld_d(uint8_t c, double* out, xtce_pk_error* err) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(c, b), n = 0;
	xtce_pk_output o[hfw_P_ALGORITHMS];
	hfw_P p;
	int rc;
	if (hfw_P_decode(&p, b, len, err) != XTCE_PK_OK)
		abort();
	rc = hfw_P_algorithms(&p, o, &n, err);
	*out = rc == XTCE_PK_OK && n == 1 && o[0].present ? o[0].value : NAN;
	return rc;
}

/** Gives A's level from the withholding C's _alarms.
 *
 * @param c   C.
 * @param rc  Receives what _alarms returned.
 * @return    The level. */
static int withheld_a(uint8_t c, int* rc) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(c, b), n = 0;
	xtce_pk_alarm a[hfw_P_ALARMS];
	xtce_pk_error err;
	hfw_P p;
	if (hfw_P_decode(&p, b, len, &err) != XTCE_PK_OK)
		abort();
	*rc = hfw_P_alarms(&p, a, &n, &err);
	return n == 3 ? a[0].level : -1;
}

/** Checks that, under validity-effect:withhold, Plus reads V as absent
 * when its condition doesn't hold, and can't run when it can't be
 * evaluated; and that A's alarm reads A itself as it is, which its own
 * condition mutes: it gives no level when that doesn't hold or can't be
 * evaluated. */
static void generated_withheld(void) {
	xtce_pk_error err;
	double d = 0;
	int rc = 0;
	CHECK(withheld_d(1, &d, &err) == XTCE_PK_OK && d == 4.0);
	CHECK(withheld_d(INVALID, &d, &err) == XTCE_PK_OK && isnan(d));
	CHECK(withheld_d(NO_VALID, &d, &err) == XTCE_PK_CRITERION_FAILED);
	CHECK(is(&err, XTCE_PK_CRITERION_FAILED, NULL, "Valid"));
	CHECK(withheld_a(1, &rc) == XTCE_PK_WARNING && rc == XTCE_PK_OK);
	CHECK(withheld_a(INVALID, &rc) == XTCE_PK_ABSENT && rc == XTCE_PK_OK);
	CHECK(withheld_a(NO_VALID, &rc) == XTCE_PK_ABSENT
	      && rc == XTCE_PK_CRITERION_FAILED);
}

/* --- the run-time codec's C bridge --- */

/** Gives C, a custom algorithm's only input.
 *
 * @param in  The inputs.
 * @return    C. */
static uint8_t c_of(const xtce_dyn_inputs* in) {
	xtce_dyn_input at = xtce_dyn_input_at(0);
	xtce_dyn_datum d;
	uint8_t wide[16];
	bool has = false;
	if (xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has).status
		    != XTCE_DYN_STATUS_OK
	    || !has || d.kind != XTCE_DYN_KIND_INT)
		abort();
	return (uint8_t)d.i;
}

/** Present, for the run-time codec.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives whether it holds.
 * @return     Whether it can say. */
static bool dyn_present(void* ctx, const xtce_dyn_inputs* in, bool* out) {
	(void)ctx;
	return present(c_of(in), out);
}

/** Valid, for the run-time codec.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives whether it holds.
 * @return     Whether it can say. */
static bool dyn_valid(void* ctx, const xtce_dyn_inputs* in, bool* out) {
	(void)ctx;
	return valid(c_of(in), out);
}

/** Context, for the run-time codec.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives whether it holds.
 * @return     Whether it can say. */
static bool dyn_context(void* ctx, const xtce_dyn_inputs* in, bool* out) {
	(void)ctx;
	return context(c_of(in), out);
}

/** Level, for the run-time codec.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives the level.
 * @return     Whether it can give one. */
static bool dyn_level(void* ctx, const xtce_dyn_inputs* in, uint8_t* out) {
	(void)ctx;
	return level(c_of(in), out);
}

/** Sum, for the run-time codec.
 *
 * @param ctx    Unused.
 * @param d      The packet's bytes.
 * @param len    How many there are.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the sum.
 * @return       Whether it can compute it. */
static bool dyn_sum(void* ctx, const uint8_t* d, size_t len, size_t start,
	size_t end, uint64_t* out) {
	(void)ctx;
	(void)len;
	return sum(d, start, end, out);
}

/** Reports a run-time codec call that failed where it shouldn't have.
 *
 * @param r     Its result.
 * @param m     The mission, or NULL.
 * @param what  What was called. */
static void must(xtce_dyn_result r, const xtce_dyn_mission* m,
	const char* what) {
	char msg[512];
	if (r.status == XTCE_DYN_STATUS_OK)
		return;
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	fprintf(stderr, "hook_failures_test.c: %s: %s\n", what, msg);
	exit(1);
}

/** The levels the withholding C's _alarms gave a packet of container R,
 * whose array W has two elements. */
typedef struct w_levels {
	/* The levels of W[0] and W[1], in order. */
	int level[2];
	/* How many levels _alarms gave. */
	size_t n;
	/* What _alarms returned. */
	int rc;
} w_levels;

/** Gives the levels the withholding C's _alarms gives a packet of
 * container R: K, then W 9 and 3, a warning and normal while W is valid.
 *
 * @param k  K.
 * @return   The levels and the result. */
static w_levels withheld_w(uint8_t k) {
	uint8_t b[hfw_R_MAX_BYTES];
	size_t len = 0;
	xtce_pk_alarm a[hfw_R_ALARMS];
	xtce_pk_error err;
	w_levels got = {{-1, -1}, 0, 0};
	hfw_R p;
	hfw_R_init(&p);
	p.k = k;
	p.w_.len = 2;
	p.w_.data[0] = 9;
	p.w_.data[1] = 3;
	if (hfw_R_encode(&p, b, sizeof b, &len, &err) != XTCE_PK_OK
	    || hfw_R_decode(&p, b, len, &err) != XTCE_PK_OK)
		abort();
	got.rc = hfw_R_alarms(&p, a, &got.n, &err);
	for (size_t i = 0; i < got.n && i < 2; i++)
		got.level[i] = a[i].level;
	return got;
}

/** Checks that, under validity-effect:withhold, W's alarm reads W itself
 * as it is, not as withheld: when W's condition doesn't hold, or can't
 * be evaluated, each element is still listed, with no level. */
static void generated_withheld_array(void) {
	w_levels got = withheld_w(1);
	CHECK(got.rc == XTCE_PK_OK && got.n == 2
	      && got.level[0] == XTCE_PK_WARNING
	      && got.level[1] == XTCE_PK_NORMAL);
	got = withheld_w(INVALID);
	CHECK(got.rc == XTCE_PK_OK && got.n == 2
	      && got.level[0] == XTCE_PK_ABSENT
	      && got.level[1] == XTCE_PK_ABSENT);
	got = withheld_w(NO_VALID);
	CHECK(got.rc == XTCE_PK_CRITERION_FAILED && got.n == 2
	      && got.level[0] == XTCE_PK_ABSENT
	      && got.level[1] == XTCE_PK_ABSENT);
}

/** Reads the mission into the run-time codec, with the functions of its
 * algorithms but Unset set.
 *
 * @param dir    The directory holding hook-failures.xtce.
 * @param flags  The readings besides BASE.
 * @return       The mission; the program exits if it can't be read. */
static xtce_dyn_mission* mission(const char* dir, const char* flags) {
	static char text[8192], resolve[512];
	char path[4096];
	xtce_dyn_document docs[1];
	xtce_dyn_mission* m = NULL;
	size_t len;
	FILE* f;
	snprintf(path, sizeof path, "%s/hook-failures.xtce", dir);
	f = fopen(path, "rb");
	if (f == NULL) {
		fprintf(stderr, "hook_failures_test.c: can't open %s\n", path);
		exit(1);
	}
	len = fread(text, 1, sizeof text, f);
	fclose(f);
	if (len == sizeof text) {
		fprintf(stderr, "hook_failures_test.c: %s is too long\n",
			path);
		exit(1);
	}
	snprintf(resolve, sizeof resolve, "%s,%s", BASE, flags);
	docs[0] = XTCE_DYN_DOC(NULL, (const uint8_t*)text, len);
	must(xtce_dyn_mission_read_resolved(docs, 1, resolve, &m, NULL), NULL,
		"reading the mission");
	must(xtce_dyn_set_criterion(m, "Present", dyn_present, NULL, NULL,
		     NULL, 0, NULL),
		m, "Present");
	must(xtce_dyn_set_criterion(m, "Valid", dyn_valid, NULL, NULL, NULL,
		     0, NULL),
		m, "Valid");
	must(xtce_dyn_set_criterion(m, "WValid", dyn_valid, NULL, NULL,
		     NULL, 0, NULL),
		m, "WValid");
	must(xtce_dyn_set_criterion(m, "Context", dyn_context, NULL, NULL,
		     NULL, 0, NULL),
		m, "Context");
	must(xtce_dyn_set_alarm(m, "Level", dyn_level, NULL, NULL, NULL, 0,
		     NULL),
		m, "Level");
	must(xtce_dyn_set_checksum(m, "Sum", dyn_sum, NULL, NULL, NULL, 0,
		     NULL),
		m, "Sum");
	return m;
}

/** Says whether a run-time codec result is a packet error of a code
 * whose message names what it should.
 *
 * @param r      The result.
 * @param m      The mission.
 * @param code   The XTCE_PK_ code.
 * @param words  Text the message must hold.
 * @return       Whether it is and does. */
static bool dyn_is(xtce_dyn_result r, const xtce_dyn_mission* m, int code,
	const char* words) {
	char msg[512];
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	if (r.status == XTCE_DYN_STATUS_PACKET
	    && r.error == XTCE_DYN_ERROR_PACKET && r.packet == code
	    && strstr(msg, words) != NULL)
		return true;
	fprintf(stderr, "  got: %s\n", msg);
	return false;
}

/** The levels xtce_dyn_alarms gives. */
typedef struct dyn_levels {
	/* The levels, -1 for none. */
	int level[8];
	/* How many there are. */
	size_t n;
} dyn_levels;

/** Records a level, as xtce_dyn_alarms gives it.
 *
 * @param ctx      The dyn_levels.
 * @param pattern  Unused.
 * @param len      Unused.
 * @param index    Unused.
 * @param rank     Unused.
 * @param level    The level. */
static void keep_level(void* ctx, const char* pattern, size_t len,
	const unsigned* index, size_t rank, int level) {
	dyn_levels* l = (dyn_levels*)ctx;
	(void)pattern;
	(void)len;
	(void)index;
	(void)rank;
	if (l->n < 8)
		l->level[l->n++] = level;
}

/** Unpacks a packet in the run-time codec into a new scratch.
 *
 * @param m  The mission.
 * @param c  C.
 * @return   The scratch, to free with xtce_dyn_scratch_free. */
static xtce_dyn_scratch* dyn_unpacked(const xtce_dyn_mission* m, uint8_t c) {
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(c, b);
	xtce_dyn_scratch* s = NULL;
	xtce_dyn_node p;
	must(xtce_dyn_scratch_new(m, &s), m, "a scratch");
	must(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
		     NULL),
		m, "/Sat/P");
	must(xtce_dyn_unpack(m, p, b, len, s, NULL), m, "unpacking");
	return s;
}

/** Unpacks a packet in the run-time codec and gives its alarms' levels.
 *
 * @param m    The mission.
 * @param c    C.
 * @param out  Receives the levels of A, L and U, in order.
 * @return     What xtce_dyn_alarms returned. */
static xtce_dyn_result dyn_levels_of(const xtce_dyn_mission* m, uint8_t c,
	dyn_levels* out) {
	xtce_dyn_scratch* s = dyn_unpacked(m, c);
	xtce_dyn_result r;
	memset(out, 0, sizeof *out);
	r = xtce_dyn_alarms(m, s, keep_level, out);
	xtce_dyn_scratch_free(s);
	return r;
}

/** Checks the run-time codec with every function answering, and with
 * each failing in an alarm, as the generated C is checked.
 *
 * @param dir  The directory holding hook-failures.xtce. */
static void dyn_alarms(const char* dir) {
	xtce_dyn_mission* m = mission(dir, "validity-effect:no-alarm");
	dyn_levels l;
	CHECK(dyn_levels_of(m, 1, &l).status == XTCE_DYN_STATUS_OK);
	CHECK(l.n == 3 && l.level[0] == XTCE_PK_WARNING
	      && l.level[1] == XTCE_PK_WARNING && l.level[2] == XTCE_PK_NORMAL);
	CHECK(dyn_is(dyn_levels_of(m, NO_VALID, &l), m,
		XTCE_PK_CRITERION_FAILED, "Valid"));
	CHECK(l.n == 3 && l.level[0] == -1 && l.level[1] == XTCE_PK_WARNING
	      && l.level[2] == XTCE_PK_NORMAL);
	CHECK(dyn_is(dyn_levels_of(m, NO_CONTEXT, &l), m,
		XTCE_PK_CRITERION_FAILED, "Context"));
	CHECK(l.n == 3 && l.level[0] == -1 && l.level[1] == XTCE_PK_WARNING);
	CHECK(dyn_is(dyn_levels_of(m, NO_LEVEL, &l), m, XTCE_PK_ALARM_FAILED,
		"Level"));
	CHECK(l.n == 3 && l.level[0] == XTCE_PK_NORMAL && l.level[1] == -1
	      && l.level[2] == XTCE_PK_NORMAL);
	xtce_dyn_result r = dyn_levels_of(m, LEVEL_SIX, &l);
	CHECK(dyn_is(r, m, XTCE_PK_ALARM_LEVEL, "Level"));
	CHECK(r.got_i == 6);
	CHECK(l.n == 3 && l.level[1] == -1);
	xtce_dyn_mission_free(m);
}

/** Checks that a criterion or checksum that fails stops the run-time
 * unpacking.
 *
 * @param dir  The directory holding hook-failures.xtce. */
static void dyn_unpack(const char* dir) {
	xtce_dyn_mission* m = mission(dir, "validity-effect:no-alarm");
	uint8_t b[sat_P_MAX_BYTES];
	xtce_dyn_scratch* s = NULL;
	xtce_dyn_node p;
	size_t len;
	must(xtce_dyn_scratch_new(m, &s), m, "a scratch");
	must(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
		     NULL),
		m, "/Sat/P");
	len = bytes(NO_PRESENT, b);
	CHECK(dyn_is(xtce_dyn_unpack(m, p, b, len, s, NULL), m,
		XTCE_PK_CRITERION_FAILED, "Present"));
	len = bytes(NO_SUM, b);
	CHECK(dyn_is(xtce_dyn_unpack(m, p, b, len, s, NULL), m,
		XTCE_PK_CHECKSUM_FAILED, "Sum"));
	xtce_dyn_scratch_free(s);
	xtce_dyn_mission_free(m);
}

/** Records a field's validity, as xtce_dyn_validity gives it.
 *
 * @param ctx    The dyn_levels, holding validities.
 * @param name   Unused.
 * @param len    Unused.
 * @param valid  1, 0 or -1. */
static void keep_valid(void* ctx, const char* name, size_t len, int valid) {
	dyn_levels* l = (dyn_levels*)ctx;
	(void)name;
	(void)len;
	if (l->n < 8)
		l->level[l->n++] = valid;
}

/** Records whether an output is present, as xtce_dyn_derived gives it.
 *
 * @param ctx   The dyn_levels, holding 1 for present and 0 for absent.
 * @param name  Unused.
 * @param len   Unused.
 * @param o     The output. */
static void keep_output(void* ctx, const char* name, size_t len,
	const xtce_dyn_output* o) {
	dyn_levels* l = (dyn_levels*)ctx;
	(void)name;
	(void)len;
	if (l->n < 8)
		l->level[l->n++] = o->present ? 1 : 0;
}

/** Checks that a ValidityCondition's criterion that fails is an error of
 * xtce_dyn_validity, and, withheld, of xtce_dyn_derived.
 *
 * @param dir  The directory holding hook-failures.xtce. */
static void dyn_validity(const char* dir) {
	xtce_dyn_mission* m = mission(dir, "validity-effect:no-alarm");
	xtce_dyn_mission* w = mission(dir,
		"validity-effect:withhold,withheld-input:absent");
	uint8_t b[sat_P_MAX_BYTES];
	size_t len = packet(NO_VALID, b);
	xtce_dyn_scratch *s = NULL, *ws = NULL;
	xtce_dyn_node p, wp;
	dyn_levels l;
	must(xtce_dyn_scratch_new(m, &s), m, "a scratch");
	must(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
		     NULL),
		m, "/Sat/P");
	must(xtce_dyn_unpack(m, p, b, len, s, NULL), m, "unpacking");
	memset(&l, 0, sizeof l);
	CHECK(dyn_is(xtce_dyn_validity(m, s, keep_valid, &l), m,
		XTCE_PK_CRITERION_FAILED, "Valid"));
	CHECK(l.n == 2 && l.level[0] == -1 && l.level[1] == -1);
	must(xtce_dyn_scratch_new(w, &ws), w, "a scratch");
	must(xtce_dyn_container(w, xtce_dyn_top(w), "/Sat/P", &wp, NULL, 0,
		     NULL),
		w, "/Sat/P");
	must(xtce_dyn_unpack(w, wp, b, len, ws, NULL), w, "unpacking");
	memset(&l, 0, sizeof l);
	CHECK(dyn_is(xtce_dyn_derived(w, ws, keep_output, &l), w,
		XTCE_PK_CRITERION_FAILED, "Valid"));
	CHECK(l.n == 1 && l.level[0] == 0);
	xtce_dyn_scratch_free(s);
	xtce_dyn_scratch_free(ws);
	xtce_dyn_mission_free(m);
	xtce_dyn_mission_free(w);
}

/** Level, replaced after unpacking: a distress whatever C is.
 *
 * @param ctx  Unused.
 * @param in   Unused.
 * @param out  Receives 3, a distress.
 * @return     True: it always gives a level. */
static bool dyn_distress(void* ctx, const xtce_dyn_inputs* in,
	uint8_t* out) {
	(void)ctx;
	(void)in;
	*out = XTCE_PK_DISTRESS;
	return true;
}

/** Valid, replaced after unpacking: never holds.
 *
 * @param ctx  Unused.
 * @param in   Unused.
 * @param out  Receives false.
 * @return     True: it can always say. */
static bool dyn_never(void* ctx, const xtce_dyn_inputs* in, bool* out) {
	(void)ctx;
	(void)in;
	*out = false;
	return true;
}

/** Checks that a function set after a packet is unpacked is the one
 * xtce_dyn_alarms, xtce_dyn_validity and xtce_dyn_derived call for it,
 * not the one the scratch took when it unpacked.
 *
 * @param dir  The directory holding hook-failures.xtce. */
static void dyn_set_late(const char* dir) {
	xtce_dyn_mission* m = mission(dir, "validity-effect:no-alarm");
	xtce_dyn_mission* w = mission(dir,
		"validity-effect:withhold,withheld-input:absent");
	xtce_dyn_scratch* s = dyn_unpacked(m, 1);
	xtce_dyn_scratch* ws = dyn_unpacked(w, 1);
	dyn_levels l;
	must(xtce_dyn_set_alarm(m, "Level", dyn_distress, NULL, NULL, NULL,
		     0, NULL),
		m, "Level");
	must(xtce_dyn_set_criterion(m, "Valid", dyn_never, NULL, NULL, NULL,
		     0, NULL),
		m, "Valid");
	memset(&l, 0, sizeof l);
	CHECK(xtce_dyn_alarms(m, s, keep_level, &l).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(l.n == 3 && l.level[0] == -1 && l.level[1] == XTCE_PK_DISTRESS
	      && l.level[2] == XTCE_PK_NORMAL);
	memset(&l, 0, sizeof l);
	CHECK(xtce_dyn_validity(m, s, keep_valid, &l).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(l.n == 2 && l.level[0] == 0 && l.level[1] == 0);
	memset(&l, 0, sizeof l);
	CHECK(xtce_dyn_derived(w, ws, keep_output, &l).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(l.n == 1 && l.level[0] == 1);
	must(xtce_dyn_set_criterion(w, "Valid", dyn_never, NULL, NULL, NULL,
		     0, NULL),
		w, "Valid");
	memset(&l, 0, sizeof l);
	CHECK(xtce_dyn_derived(w, ws, keep_output, &l).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(l.n == 1 && l.level[0] == 0);
	xtce_dyn_scratch_free(s);
	xtce_dyn_scratch_free(ws);
	xtce_dyn_mission_free(m);
	xtce_dyn_mission_free(w);
}

/**
 * Runs the hook-failure tests on the generated C and on the run-time
 * codec's C bridge.
 *
 * @param argc  The number of arguments, 2.
 * @param argv  The arguments: the directory holding hook-failures.xtce.
 * @return      0 if every check held, 1 if not, 2 for a usage error.
 */
int main(int argc, char** argv) {
	if (argc != 2) {
		fprintf(stderr, "usage: hook_failures_test MISSIONS\n");
		return 2;
	}
	sat_set_hooks();
	hfw_set_hooks();
	generated_answers();
	generated_present();
	generated_validity();
	generated_context();
	generated_alarm();
	generated_checksum();
	generated_withheld();
	generated_withheld_array();
	dyn_alarms(argv[1]);
	dyn_unpack(argv[1]);
	dyn_validity(argv[1]);
	dyn_set_late(argv[1]);
	if (failures) {
		fprintf(stderr, "hook_failures_test: %d checks failed\n",
			failures);
		return 1;
	}
	return 0;
}
