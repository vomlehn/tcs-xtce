/* Tests of the codecs generated from tests/mission/forward-given.xtce with
 * --resolve-open forward-argument-condition:given-value (contradictory
 * 79): Set's Payload is sent only when Mode, whose entry comes after it, is 2.
 * Encoding tests the Mode the program gives; decoding any Set fails with
 * XTCE_PK_UNDECODABLE, as Mode isn't read yet where the condition is.
 * Back, with Mode's entry first, encodes and decodes alike.  The Makefile
 * builds this file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

#include "mission/forward_given.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "forward_given_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Encodes a Set.
 *
 * @param mode     Mode's value.
 * @param payload  Payload's value, or -1 to give it none.
 * @param out      Filled in with the packet's bytes.
 * @param len      Set to the packet's length.
 * @return         What encoding returned. */
static int encode_set(int mode, int payload, uint8_t out[fwd_Set_MAX_BYTES],
		      size_t* len) {
	xtce_pk_error err;
	fwd_Set p;
	memset(&p, 0, sizeof p);
	p.mode = (uint8_t)mode;
	p.has_payload = payload >= 0;
	p.payload = (uint8_t)(payload >= 0 ? payload : 0);
	*len = 0;
	return fwd_Set_encode(&p, out, fwd_Set_MAX_BYTES, len, &err);
}

/** Checks Set: built from the Mode given, never decoded. */
static void set_builds_but_does_not_decode(void) {
	static const uint8_t sent[] = {7, 2};
	static const uint8_t alone[] = {1};
	uint8_t buf[fwd_Set_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	fwd_Set back;
	CHECK(encode_set(2, 7, buf, &len) == XTCE_PK_OK);
	CHECK(len == sizeof sent && memcmp(buf, sent, len) == 0);
	CHECK(encode_set(1, -1, buf, &len) == XTCE_PK_OK);
	CHECK(len == sizeof alone && memcmp(buf, alone, len) == 0);
	/* A Payload given where Mode isn't 2 would be lost. */
	CHECK(encode_set(1, 7, buf, &len) == XTCE_PK_EXCLUDED);
	CHECK(fwd_Set_decode(&back, sent, sizeof sent, &err)
	      == XTCE_PK_UNDECODABLE);
	CHECK(err.code == XTCE_PK_UNDECODABLE);
	CHECK(strcmp(err.field, "/Fwd/Set") == 0);
	CHECK(strcmp(xtce_pk_error_kind(err.code), "Undecodable") == 0);
	CHECK(fwd_Set_decode(&back, alone, sizeof alone, &err)
	      == XTCE_PK_UNDECODABLE);
}

/** Checks Back, whose condition compares a Mode encoded before it. */
static void back_builds_and_decodes(void) {
	static const uint8_t sent[] = {2, 7};
	uint8_t buf[fwd_Back_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	fwd_Back p;
	fwd_Back back;
	memset(&p, 0, sizeof p);
	p.mode = 2;
	p.has_payload = true;
	p.payload = 7;
	CHECK(fwd_Back_encode(&p, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof sent && memcmp(buf, sent, len) == 0);
	memset(&back, 0, sizeof back);
	CHECK(fwd_Back_decode(&back, sent, sizeof sent, &err) == XTCE_PK_OK);
	CHECK(back.mode == 2 && back.has_payload && back.payload == 7);
}

/**
 * Runs the given-value tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	set_builds_but_does_not_decode();
	back_builds_and_decodes();
	if (failures) {
		fprintf(stderr, "forward_given_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
