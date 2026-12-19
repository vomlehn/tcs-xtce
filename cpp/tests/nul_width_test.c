/* Tests of the codecs generated from tests/mission/nul-width.xtce with
 * --resolve-open string-fixed-padding:strip-nul and
 * nul-width:whole-character (ambiguous 108): a fixed-size UTF-16 or
 * UTF-32 string ends at its first whole zero code unit, aligned to the
 * code units, when decoding, and a shorter string is written followed by
 * one and zeros.  S16 is a UTF-16BE string of three code units, S32 a
 * UTF-32LE string of two.  The Makefile builds this file both as C and
 * as C++.
 */
#include <stdio.h>
#include <string.h>

#define NUL_HOOKS /* this file defines the mission's hooks */
#include "mission/nul_width.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "nul_width_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Says whether a decoded string is the UTF-8 text expected.
 *
 * @param data  The string's bytes.
 * @param len   How many there are.
 * @param want  The text, NUL-terminated.
 * @return      Whether they are the same. */
static bool same(const char* data, size_t len, const char* want) {
	return len == strlen(want) && memcmp(data, want, len) == 0;
}

/** Sets a generated string field to UTF-8 text.
 *
 * @param data  The field's bytes, with room for the text and a NUL.
 * @param len   Set to the text's length.
 * @param s     The text, NUL-terminated. */
static void set(char* data, size_t* len, const char* s) {
	*len = strlen(s);
	memcpy(data, s, *len + 1);
}

/** Checks one packet: it decodes to S16 and S32, and they encode to it.
 *
 * @param packet  The packet's 14 bytes.
 * @param w       S16's text, in UTF-8.
 * @param d       S32's text, in UTF-8.
 * @param line    The line of this file the check is made on. */
static void round_trip(const uint8_t packet[14], const char* w,
		       const char* d, int line) {
	nul_P p;
	uint8_t buf[nul_P_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	check(nul_P_decode(&p, packet, 14, &err) == XTCE_PK_OK, "decode",
	      line);
	check(same(p.s16.data, p.s16.len, w), "S16", line);
	check(same(p.s32.data, p.s32.len, d), "S32", line);
	memset(&p, 0, sizeof p);
	set(p.s16.data, &p.s16.len, w);
	set(p.s32.data, &p.s32.len, d);
	check(nul_P_encode(&p, buf, sizeof buf, &len, &err) == XTCE_PK_OK,
	      "encode", line);
	check(len == 14 && memcmp(buf, packet, 14) == 0, "encoded bytes",
	      line);
}

/**
 * Runs the nul-width tests on the generated C under whole-character.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* "A€" and "Ω", each followed by one zero code unit: the zero bytes
	 * within a code unit end nothing. */
	static const uint8_t short_[14] = {
		0x00, 0x41, 0x20, 0xac, 0x00, 0x00,
		0xa9, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00};
	/* U+4100 then "B": 41 00 00 42, whose two middle zero bytes straddle
	 * two code units. */
	static const uint8_t straddle[14] = {
		0x41, 0x00, 0x00, 0x42, 0x00, 0x00,
		0xa9, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00};
	/* Each string filling its field. */
	static const uint8_t full[14] = {
		0x00, 0x41, 0x20, 0xac, 0x00, 0x42,
		0xa9, 0x03, 0x00, 0x00, 0xa9, 0x03, 0x00, 0x00};
	/* "A" and "" ended by a zero code unit, other bytes after it. */
	static const uint8_t after[14] = {
		0x00, 0x41, 0x00, 0x00, 0x22, 0x22,
		0x00, 0x00, 0x00, 0x00, 0xa9, 0x03, 0x00, 0x00};
	/* "A" and "" written: each followed by zeros to its field's end. */
	static const uint8_t written[14] = {
		0x00, 0x41, 0x00, 0x00, 0x00, 0x00,
		0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00};
	nul_P p;
	xtce_pk_error err;
	round_trip(short_, "A\xe2\x82\xac", "\xce\xa9", __LINE__);
	round_trip(straddle, "\xe4\x84\x80" "B", "\xce\xa9", __LINE__);
	round_trip(full, "A\xe2\x82\xac" "B", "\xce\xa9\xce\xa9", __LINE__);
	CHECK(nul_P_decode(&p, after, sizeof after, &err) == XTCE_PK_OK);
	CHECK(same(p.s16.data, p.s16.len, "A"));
	CHECK(same(p.s32.data, p.s32.len, ""));
	round_trip(written, "A", "", __LINE__);
	if (failures) {
		fprintf(stderr, "nul_width_test: %d failed\n", failures);
		return 1;
	}
	return 0;
}
