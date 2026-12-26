/* Tests of the codecs generated from tests/mission/little-endian-crc.xtce
 * and tests/mission/little-endian-tail.xtce under --resolve-open
 * data-reflect:little-endian, which takes the data of a CRC with
 * reflectData="true" as little-endian words (incomplete 23).  The first
 * mission is generated three times, each with
 * data-reflect-direction:independent: with data-reflect-word:crc-width
 * and data-reflect-tail:pad-front (prefix lf_), with crc-width and
 * pad-back (lb_), and with whole-data and leave (lw_).  The second is
 * generated with crc-width and data-reflect-tail's default, reject, under
 * which a packet whose data leaves bits that don't fill a word is
 * refused.  Each CRC was worked out apart from tcs-xtce, by polynomial
 * division of the bytes as the reading orders them.  The Makefile builds
 * this file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

/* This file defines each mission's hooks. */
#define LF_HOOKS
#define LB_HOOKS
#define LW_HOOKS
#define TAIL_HOOKS
#include "mission/little_endian_pad_front.h"
#include "mission/little_endian_pad_back.h"
#include "mission/little_endian_whole_leave.h"
#include "mission/little_endian_tail.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr,
			"little_endian_crc_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Checks one packet type: the packet decodes to A, '1', encodes as it
 * was, and fails with its first byte one off.  A macro, as each type has
 * its own struct and functions.
 *
 * @param T     The type's name, with its prefix.
 * @param want  The packet.
 * @param n     Its size in bytes. */
#define ROUND_TRIP(T, want, n)                                              \
	do {                                                                \
		uint8_t buf_[T##_MAX_BYTES], bad_[8];                       \
		size_t len_ = 0;                                            \
		xtce_pk_error err_;                                         \
		T p_;                                                       \
		CHECK(T##_decode(&p_, (want), (n), &err_) == XTCE_PK_OK);   \
		CHECK(p_.a == '1');                                         \
		CHECK(T##_encode(&p_, buf_, sizeof buf_, &len_, &err_)      \
		      == XTCE_PK_OK);                                       \
		CHECK(len_ == (n) && memcmp(buf_, (want), (n)) == 0);       \
		memcpy(bad_, (want), (n));                                  \
		bad_[0] ^= 1;                                               \
		CHECK(T##_decode(&p_, bad_, (n), &err_)                     \
		      == XTCE_PK_BAD_CHECKSUM);                             \
	} while (0)

/** The message that refuses Var's data of 24 bits, not a whole number of
 * 16-bit words. */
static const char PART_WORD[] =
	"the CRC in Sum16 takes its data in little-endian order, 16 bits "
	"at a time (--resolve-open data-reflect:little-endian), but the "
	"data it covers is 24 bits long, not a whole number of 16-bit "
	"words, and --resolve-open data-reflect-tail:reject refuses the "
	"bits left over (incomplete 23): see that the sizes in the packet "
	"are right, or take the bits left over with --resolve-open "
	"data-reflect-tail:pad-front, --resolve-open "
	"data-reflect-tail:pad-back or --resolve-open "
	"data-reflect-tail:leave";

/** Checks the error that refuses Var's data of 24 bits: its lengths, its
 * field and its message.
 *
 * @param err  The error. */
static void check_part_word(const xtce_pk_error* err)
{
	char text[512];
	CHECK(err->bits == 24 && err->word == 16);
	CHECK(err->field != NULL && strcmp(err->field, "Sum16") == 0);
	xtce_pk_error_message(err, text, sizeof text);
	int same = strcmp(text, PART_WORD) == 0;
	CHECK(same);
	if (!same)
		fprintf(stderr, "got: %s\n", text);
}

/** Checks the tail mission: Var with whole words decodes and encodes as
 * it was, and with a byte left over is refused both ways. */
static void tail_refuses_bits_left_over(void)
{
	/* One byte, 41: 01 41 as one 16-bit word, 41 01. */
	static const uint8_t one[] = {0x01, 0x41, 0x33, 0xD3};
	/* Three bytes: 03 41 and 42 43, as 41 03 43 42. */
	static const uint8_t three[] = {0x03, 0x41, 0x42, 0x43, 0xF5, 0xA1};
	/* Two bytes: a word and a byte left over, whatever the CRC. */
	static const uint8_t two[] = {0x02, 0x41, 0x42, 0x00, 0x00};
	const uint8_t* whole[] = {one, three};
	size_t sizes[] = {sizeof one, sizeof three};
	uint8_t buf[tail_Var_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	tail_Var p;
	for (size_t i = 0; i < 2; ++i) {
		CHECK(tail_Var_decode(&p, whole[i], sizes[i], &err)
		      == XTCE_PK_OK);
		CHECK(tail_Var_encode(&p, buf, sizeof buf, &len, &err)
		      == XTCE_PK_OK);
		CHECK(len == sizes[i] && memcmp(buf, whole[i], len) == 0);
	}
	CHECK(tail_Var_decode(&p, two, sizeof two, &err)
	      == XTCE_PK_PART_WORD);
	check_part_word(&err);
	p.s.len = 2;
	p.s.data[0] = 0x41;
	p.s.data[1] = 0x42;
	CHECK(tail_Var_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_PART_WORD);
	check_part_word(&err);
}

/**
 * Runs the little-endian CRC tests on the generated C.
 *
 * @return 0 if every check held, 1 if not.
 */
int main(void)
{
	/* "1234", "123", "1" with N 5 and P 0, and "12", each with its
	 * CRC.  Even's 21 43 and Dir's 21, each byte then reflected, are
	 * the same under crc-width and pad-front or pad-back. */
	static const uint8_t even[] = {'1', '2', '3', '4', 0x78, 0xB5};
	static const uint8_t dir[] = {'1', '2', 0x05, 0xAA};
	/* crc-width and pad-front: 21, then 3 as 00 33, given as 33 00;
	 * 31, then 0101 as 05. */
	static const uint8_t odd_front[] = {'1', '2', '3', 0xE7, 0x12};
	static const uint8_t bits_front[] = {0x31, 0x5F, 0x70};
	/* crc-width and pad-back: 21, then 3 as 33 00, given as 00 33;
	 * 31, then 0101 as 50. */
	static const uint8_t odd_back[] = {'1', '2', '3', 0xB1, 0xE4};
	static const uint8_t bits_back[] = {0x31, 0x55, 0xB0};
	/* whole-data and leave: 4321, 321, and 12 bits, less than a word,
	 * as they come. */
	static const uint8_t even_whole[] = {'1', '2', '3', '4', 0xBB, 0xA8};
	static const uint8_t odd_whole[] = {'1', '2', '3', 0x15, 0xEC};
	static const uint8_t bits_whole[] = {0x31, 0x55, 0x40};
	ROUND_TRIP(lf_Even, even, 6);
	ROUND_TRIP(lf_Odd, odd_front, 5);
	ROUND_TRIP(lf_Bits, bits_front, 3);
	ROUND_TRIP(lf_Dir, dir, 4);
	ROUND_TRIP(lb_Even, even, 6);
	ROUND_TRIP(lb_Odd, odd_back, 5);
	ROUND_TRIP(lb_Bits, bits_back, 3);
	ROUND_TRIP(lb_Dir, dir, 4);
	ROUND_TRIP(lw_Even, even_whole, 6);
	ROUND_TRIP(lw_Odd, odd_whole, 5);
	ROUND_TRIP(lw_Bits, bits_whole, 3);
	ROUND_TRIP(lw_Dir, dir, 4);
	tail_refuses_bits_left_over();
	if (failures) {
		fprintf(stderr, "little_endian_crc_test: %d failed\n",
			failures);
		return 1;
	}
	return 0;
}
