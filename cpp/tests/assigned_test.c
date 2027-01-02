/* Tests of the codecs generated from tests/mission/demo-assigned.xtce
 * with --resolve-open included-assignment:fixed: every copy of an included
 * container that an argument assignment fixes is written by the codec, and
 * has no member; with --match-implementation negative-size:yamcs, which reads
 * binary data of size -1 much as Yamcs does; and with the other resolutions
 * and departures the Makefile lists, each tested here.  The Makefile builds
 * this file both as C and as C++.
 */
#include <stdio.h>
#include <string.h>

#define ASG_HOOKS /* this file defines the mission's hooks */
#include "mission/demo_assigned.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "assigned_test.c:%d: check failed: %s\n",
			line, what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/** Checks that decoding bytes fails, as each copy's LimitKind must be 7.
 *
 * @param r    What decoding returned.
 * @param err  Why it failed.
 * @param line The line of this file the check is on. */
static void mismatch(int r, const xtce_pk_error* err, int line) {
	check(r == XTCE_PK_MISMATCH && strcmp(err->field, "/Asg/Limits") == 0
		      && strcmp(err->detail, "LimitKind = 7") == 0,
	      "a Mismatch for /Asg/Limits' LimitKind = 7", line);
}

/** Checks a conditional copy: written as it is fixed, and checked. */
static void conditional_copy(void) {
	static const uint8_t want[] = {1, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4};
	uint8_t buf[asg_SetLimits_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetLimits p;
	memset(&p, 0, sizeof p);
	p.both = true;
	p.lo = 1;
	p.hi = 2;
	p.has_lo2 = p.has_hi2 = true;
	p.lo2 = 3;
	p.hi2 = 4;
	CHECK(asg_SetLimits_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_SetLimits back;
	CHECK(asg_SetLimits_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.lo2 == 3 && back.hi2 == 4);
	buf[6] = 8;
	mismatch(asg_SetLimits_decode(&back, buf, len, &err), &err,
		 __LINE__);
}

/** Checks a repeated copy: written as it is fixed, and checked. */
static void repeated_copy(void) {
	static const uint8_t want[] = {2, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4};
	uint8_t buf[asg_SetMany_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetMany p;
	memset(&p, 0, sizeof p);
	p.limits_container.len = 2;
	p.limits_container.data[0].lo = 1;
	p.limits_container.data[0].hi = 2;
	p.limits_container.data[1].lo = 3;
	p.limits_container.data[1].hi = 4;
	CHECK(asg_SetMany_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_SetMany back;
	CHECK(asg_SetMany_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.limits_container.len == 2
	      && back.limits_container.data[1].hi == 4);
	buf[6] = 8;
	mismatch(asg_SetMany_decode(&back, buf, len, &err), &err, __LINE__);
}

/** Checks a copy whose fixed Len gives its Values count and Blob bytes:
 * each has a fixed size, and Len is written and checked. */
static void fixed_size(void) {
	static const uint8_t want[] = {1, 3, 1, 2, 3, 'a', 'b', 'c'};
	uint8_t buf[asg_SetSamples_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetSamples p;
	memset(&p, 0, sizeof p);
	p.samples_container.len = 1;
	asg_SamplesContainer* c = &p.samples_container.data[0];
	c->values.len = 3;
	c->values.data[0] = 1;
	c->values.data[1] = 2;
	c->values.data[2] = 3;
	memcpy(c->blob.data, "abc", 3);
	CHECK(asg_SetSamples_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_SetSamples back;
	CHECK(asg_SetSamples_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.samples_container.len == 1
	      && back.samples_container.data[0].values.data[2] == 3
	      && memcmp(back.samples_container.data[0].blob.data, "abc", 3)
			 == 0);
	buf[1] = 2;
	int r = asg_SetSamples_decode(&back, buf, len, &err);
	CHECK(r == XTCE_PK_MISMATCH && strcmp(err.field, "/Asg/Samples") == 0
	      && strcmp(err.detail, "Len = 3") == 0);
	c->values.len = 2;
	CHECK(asg_SetSamples_encode(&p, buf, sizeof buf, &len, &err)
	      != XTCE_PK_OK);
}

/** Checks a condition inside a condition: Extra is there only when Outer
 * is 1 and Mid is 2. */
static void nested_condition(void) {
	static const uint8_t want[] = {1, 2, 9};
	uint8_t buf[asg_SetNested_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetNested p, back;
	memset(&p, 0, sizeof p);
	p.outer = 1;
	p.has_mid = p.has_extra = true;
	p.mid = 2;
	p.extra = 9;
	CHECK(asg_SetNested_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetNested_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.has_mid && back.mid == 2 && back.has_extra
	      && back.extra == 9);
	buf[1] = 3;
	CHECK(asg_SetNested_decode(&back, buf, 2, &err) == XTCE_PK_OK);
	CHECK(back.has_mid && back.mid == 3 && !back.has_extra);
	buf[0] = 0;
	CHECK(asg_SetNested_decode(&back, buf, 1, &err) == XTCE_PK_OK);
	CHECK(!back.has_mid && !back.has_extra);
}

/** Checks a gap before an entry: written as zeros, skipped when read. */
static void gap(void) {
	static const uint8_t want[] = {5, 0, 6};
	static const uint8_t got[] = {5, 0xff, 6};
	uint8_t buf[asg_SetGapped_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetGapped p, back;
	memset(&p, 0, sizeof p);
	p.early = 5;
	p.late = 6;
	CHECK(asg_SetGapped_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetGapped_decode(&back, got, sizeof got, &err)
	      == XTCE_PK_OK);
	CHECK(back.early == 5 && back.late == 6);
}

/** Takes a length byte and that many bytes after it, as Uncount does.
 *
 * @param in        The rest of the packet.
 * @param n         Its size in bytes.
 * @param consumed  Set to how many bytes it took.
 * @param out       Where the bytes go.
 * @param cap       The most bytes `out` holds.
 * @return          How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t uncount(const uint8_t* in, size_t n, size_t* consumed,
		      uint8_t* out, size_t cap) {
	if (n < 1 || n < 1 + (size_t)in[0])
		return XTCE_PK_NO_TRANSFORM;
	if (in[0] <= cap)
		memcpy(out, in + 1, in[0]);
	*consumed = 1 + (size_t)in[0];
	return in[0];
}

/** Writes a length byte and the bytes, as Count does.
 *
 * @param in   The bytes.
 * @param n    How many.
 * @param out  Where they go.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t count(const uint8_t* in, size_t n, uint8_t* out, size_t cap) {
	if (n > 255)
		return XTCE_PK_NO_TRANSFORM;
	if (1 + n <= cap) {
		out[0] = (uint8_t)n;
		memcpy(out + 1, in, n);
	}
	return 1 + n;
}

/** Checks binary data of size -1 with --match-implementation
 * negative-size:yamcs, as Yamcs 5.14.2 reads it: all of it written, none
 * read (DataEncodingEncoder.encodeRawBinary,
 * DataEncodingDecoder.extractRawBinary), or what a decoding algorithm
 * takes. */
static void negative_size(void) {
	static const uint8_t whole[] = {9, 1, 2, 3, 7};
	static const uint8_t none[] = {9, 7};
	static const uint8_t counted[] = {2, 0xaa, 0xbb, 7};
	static uint8_t buf[asg_SetCounted_MAX_BYTES];
	static asg_SetNegative r, rback;
	static asg_SetCounted c, cback;
	size_t len = 0;
	xtce_pk_error err;
	r.head = 9;
	r.blob.len = 3;
	memcpy(r.blob.data, whole + 1, 3);
	r.tail = 7;
	CHECK(asg_SetNegative_encode(&r, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof whole && memcmp(buf, whole, len) == 0);
	CHECK(asg_SetNegative_decode(&rback, none, sizeof none, &err)
	      == XTCE_PK_OK);
	CHECK(rback.head == 9 && rback.blob.len == 0 && rback.tail == 7);
	/* Blob's bytes aren't read back: the packet is too long. */
	CHECK(asg_SetNegative_decode(&rback, whole, sizeof whole, &err)
	      != XTCE_PK_OK);
	asg_hook_uncount = uncount;
	asg_hook_count = count;
	c.counted.len = 2;
	memcpy(c.counted.data, counted + 1, 2);
	c.tail = 7;
	CHECK(asg_SetCounted_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof counted && memcmp(buf, counted, len) == 0);
	CHECK(asg_SetCounted_decode(&cback, buf, len, &err) == XTCE_PK_OK);
	CHECK(cback.counted.len == 2 && cback.tail == 7
	      && memcmp(cback.counted.data, counted + 1, 2) == 0);
}

/** Checks binary data of a negative size as an array's elements, an
 * aggregate's member and in each copy of a repeated container, with
 * --match-implementation negative-size:yamcs: each read as Yamcs 5.14.2
 * reads a lone value (SequenceEntryProcessor.extractArray and
 * extractAggregateDataType, SequenceContainerProcessor.extract,
 * MetaCommandContainerProcessor.doEncodeRawValue). */
static void negative_parts(void) {
	static const uint8_t pair[] = {1, 2, 3, 7};
	static const uint8_t tail[] = {7};
	static const uint8_t record[] = {1, 2, 9};
	static const uint8_t copies[] = {7, 1, 2, 8, 3};
	static const uint8_t bare[] = {7, 8};
	static uint8_t buf[asg_NegCopies_MAX_BYTES];
	static asg_SetNegativePair p, pback;
	static asg_SetNegativeRecord r, rback;
	static asg_NegCopies c, cback;
	size_t len = 0;
	xtce_pk_error err;
	/* Each element: all its bytes written, none read. */
	p.pair.len = 2;
	p.pair.data[0].len = 2;
	memcpy(p.pair.data[0].data, pair, 2);
	p.pair.data[1].len = 1;
	memcpy(p.pair.data[1].data, pair + 2, 1);
	p.tail = 7;
	CHECK(asg_SetNegativePair_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof pair && memcmp(buf, pair, len) == 0);
	CHECK(asg_SetNegativePair_decode(&pback, tail, sizeof tail, &err)
	      == XTCE_PK_OK);
	CHECK(pback.pair.len == 2 && pback.pair.data[0].len == 0
	      && pback.pair.data[1].len == 0 && pback.tail == 7);
	/* A member of size -8: written whole, then the member after it;
	 * decoding fails, as -8 / 8 is -1 bytes. */
	r.record.blob.len = 2;
	memcpy(r.record.blob.data, record, 2);
	r.record.last = 9;
	CHECK(asg_SetNegativeRecord_encode(&r, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof record && memcmp(buf, record, len) == 0);
	CHECK(asg_SetNegativeRecord_decode(&rback, record + 2, 1, &err)
	      != XTCE_PK_OK);
	/* Each copy: its NcBlob written whole, read as none. */
	c.neg_copy.len = 2;
	c.neg_copy.data[0].nc_a = 7;
	c.neg_copy.data[0].nc_blob.len = 2;
	memcpy(c.neg_copy.data[0].nc_blob.data, copies + 1, 2);
	c.neg_copy.data[1].nc_a = 8;
	c.neg_copy.data[1].nc_blob.len = 1;
	memcpy(c.neg_copy.data[1].nc_blob.data, copies + 4, 1);
	CHECK(asg_NegCopies_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof copies && memcmp(buf, copies, len) == 0);
	CHECK(asg_NegCopies_decode(&cback, bare, sizeof bare, &err)
	      == XTCE_PK_OK);
	CHECK(cback.neg_copy.len == 2 && cback.neg_copy.data[0].nc_a == 7
	      && cback.neg_copy.data[1].nc_a == 8
	      && cback.neg_copy.data[0].nc_blob.len == 0
	      && cback.neg_copy.data[1].nc_blob.len == 0);
}

/** Checks a call sign of the characters its SizeRangeInCharacters
 * allows, code points 33 to 126, which encoding and decoding both refuse
 * otherwise.
 *
 * @param s   The call sign, UTF-8.
 * @param ok  Whether it is allowed. */
static void call_sign(const char* s, bool ok) {
	static uint8_t buf[asg_SetCallSign_MAX_BYTES];
	static uint8_t want[asg_SetCallSign_MAX_BYTES];
	static asg_SetCallSign c, back;
	size_t n = strlen(s);
	size_t len = 0;
	xtce_pk_error err;
	int code = ok ? XTCE_PK_OK : XTCE_PK_OUT_OF_RANGE;
	want[0] = want[1] = want[2] = 0;
	want[3] = (uint8_t)n;
	memcpy(want + 4, s, n);
	c.call_sign.len = n;
	memcpy(c.call_sign.data, s, n);
	CHECK(asg_SetCallSign_encode(&c, buf, sizeof buf, &len, &err) == code);
	if (ok)
		CHECK(len == 4 + n && memcmp(buf, want, len) == 0);
	CHECK(asg_SetCallSign_decode(&back, want, 4 + n, &err) == code);
	if (ok)
		CHECK(back.call_sign.len == n
		      && memcmp(back.call_sign.data, s, n) == 0);
}

/** Checks call signs of printable ASCII but a space, of any length, as
 * the SizeRangeInCharacters restricts the character set (contradictory
 * 8), and refuses a space, code point 32, and an e with an acute accent,
 * 233. */
static void size_range(void) {
	call_sign("a", true);
	call_sign("W1AW", true);
	call_sign("K9~X-ABCDEFGHIJ", true);
	call_sign("W1 AW", false);
	call_sign("\xc3\xa9", false);
}

/** Checks a tag against its restrictionPattern, two capital letters and
 * a digit, which encoding and decoding both refuse otherwise: the
 * pattern, ^[A-Z]{2}\d$, anchors it at both ends, so the whole string
 * must match.
 *
 * @param s   The tag.
 * @param ok  Whether it is allowed. */
static void tag(const char* s, bool ok) {
	static uint8_t buf[asg_SetTag_MAX_BYTES];
	static uint8_t want[asg_SetTag_MAX_BYTES];
	static asg_SetTag c, back;
	size_t n = strlen(s);
	size_t len = 0;
	xtce_pk_error err;
	int code = ok ? XTCE_PK_OK : XTCE_PK_OUT_OF_RANGE;
	want[0] = want[1] = want[2] = 0;
	want[3] = (uint8_t)n;
	memcpy(want + 4, s, n);
	c.tag.len = n;
	memcpy(c.tag.data, s, n);
	CHECK(asg_SetTag_encode(&c, buf, sizeof buf, &len, &err) == code);
	if (ok)
		CHECK(len == 4 + n && memcmp(buf, want, len) == 0);
	CHECK(asg_SetTag_decode(&back, want, 4 + n, &err) == code);
	if (ok)
		CHECK(back.tag.len == n && memcmp(back.tag.data, s, n) == 0);
}

/** Checks a tag that matches, and refuses ones that match only in part
 * or not at all. */
static void restriction_pattern(void) {
	tag("AB1", true);
	tag("ab1", false);
	tag("AB12", false);
	tag("xAB1", false);
	tag("A1", false);
}

/** Checks 1-bit signed integers under signed-one-bit:arithmetic: two's
 * complement holds 0 or -1, and sign-magnitude and ones' complement hold
 * 0 in either bit, writing it as a 0 bit. */
static void one_bit(void) {
	uint8_t buf[asg_SetBits_MAX_BYTES];
	const uint8_t ones[] = {0xe0};
	asg_SetBits c, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_SetBits_init(&c);
	c.twos = -1;
	CHECK(asg_SetBits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == 1 && buf[0] == 0x80);
	CHECK(asg_SetBits_decode(&back, ones, sizeof ones, &err)
	      == XTCE_PK_OK);
	CHECK(back.twos == -1 && back.sign_mag == 0 && back.ones_comp == 0);
	CHECK(asg_SetBits_encode(&back, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == 1 && buf[0] == 0x80);
	c.sign_mag = -1;
	CHECK(asg_SetBits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
	c.sign_mag = 0;
	c.ones_comp = 1;
	CHECK(asg_SetBits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
	c.ones_comp = 0;
	c.twos = 1;
	CHECK(asg_SetBits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
}

/** Checks 12-bit BCD under bcd-size:nibbles: BCD's 4-bit digit comes
 * first, then its byte, and packed BCD has three 4-bit digits. */
static void bcd_nibbles(void) {
	uint8_t buf[asg_SetDigits_MAX_BYTES];
	const uint8_t want[] = {0x10, 0x73, 0x45};
	const uint8_t high[] = {0x1a, 0x73, 0x45};
	const uint8_t digit[] = {0x10, 0x7a, 0x45};
	asg_SetDigits c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.unpacked = 17;
	c.packed = 345;
	CHECK(asg_SetDigits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetDigits_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.unpacked == 17 && back.packed == 345);
	c.unpacked = 100;
	CHECK(asg_SetDigits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
	c.unpacked = 0;
	c.packed = 1000;
	CHECK(asg_SetDigits_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
	CHECK(asg_SetDigits_decode(&back, high, sizeof high, &err)
	      == XTCE_PK_INVALID_VALUE);
	CHECK(asg_SetDigits_decode(&back, digit, sizeof digit, &err)
	      == XTCE_PK_INVALID_VALUE);
}

/** Checks a 128-bit integer calibrated from 96 bits under
 * wide-calibration:double: the value is 2^40 times the raw value, and one
 * past 128 bits is refused. */
static void wide_calibration(void) {
	uint8_t buf[asg_SetScaled_MAX_BYTES];
	uint8_t want[12] = {0};
	uint8_t big[12] = {0};
	asg_SetScaled c, back;
	size_t len = 0;
	xtce_pk_error err;
	want[4] = 0x10;
	big[0] = 0x80;
	c.value_ = XTCE_U128_LIT((uint64_t)1 << 36, 0);
	CHECK(asg_SetScaled_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetScaled_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(xtce_u128_cmp(back.value_, c.value_) == 0);
	CHECK(asg_SetScaled_decode(&back, big, sizeof big, &err)
	      == XTCE_PK_OUT_OF_RANGE);
}

/** Decodes SetText and gives the error code.
 *
 * @param data  The packet.
 * @param n     Its size in bytes.
 * @return      What decoding returns. */
static int text_decode(const char* data, size_t n) {
	asg_SetText back;
	xtce_pk_error err;
	return asg_SetText_decode(&back, (const uint8_t*)data, n, &err);
}

/** Checks numbers held as text under number-text:decimal-text: an integer in
 * xs:integer's form after an 8-bit size tag, and a float in xs:double's
 * form ended by a zero byte, each written in canonical form. */
static void number_text(void) {
	uint8_t buf[asg_SetText_MAX_BYTES];
	static const char want[] = "\x03-12" "1.5E0";
	static const char sign[] = "\x04+007" "1e3";
	asg_SetText c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.count = -12;
	c.gain = 1.5;
	CHECK(asg_SetText_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetText_decode(&back, (const uint8_t*)want, sizeof want,
		&err) == XTCE_PK_OK);
	CHECK(back.count == -12 && back.gain == 1.5);
	CHECK(asg_SetText_decode(&back, (const uint8_t*)sign, sizeof sign,
		&err) == XTCE_PK_OK);
	CHECK(back.count == 7 && back.gain == 1000.0);
	c.gain = 100.0;
	CHECK(asg_SetText_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == 10 && memcmp(buf + 4, "1.0E2", 6) == 0);
	CHECK(text_decode("\x03" "1.01", 6) == XTCE_PK_INVALID_VALUE);
	CHECK(text_decode("\x03 121", 6) == XTCE_PK_INVALID_VALUE);
	CHECK(text_decode("\x05" "400001", 8) == XTCE_PK_OUT_OF_RANGE);
	CHECK(text_decode("\x02" "12inf", 7) == XTCE_PK_INVALID_VALUE);
	CHECK(text_decode("\x02" "121E400", 9) == XTCE_PK_OUT_OF_RANGE);
}

/** Checks a 12-bit integer and a 12-bit size tag under
 * partial-bit-order:octet-groups: 0x123 is the group 0x12 then the group 3,
 * each least significant bit first, and the tag 2 is the group 0 then the group
 * 2; "AB" follows, each byte least significant bit first. */
static void lsb_groups(void) {
	uint8_t buf[asg_SetLsb_MAX_BYTES];
	const uint8_t want[] = {0x48, 0xc0, 0x00, 0x48, 0x24, 0x20};
	asg_SetLsb c, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_SetLsb_init(&c);
	c.level = 0x123;
	c.name_.len = 2;
	memcpy(c.name_.data, "AB", 3);
	CHECK(asg_SetLsb_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetLsb_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.level == 0x123 && back.name_.len == 2
	      && memcmp(back.name_.data, "AB", 2) == 0);
}

/** Checks a 70-bit little-endian integer under
 * --match-implementation partial-byte-order:spp: read big endian, its bits are
 * 0x01020304050607083f, whose 9 bytes reversed are the value. */
static void spp_wide(void) {
	uint8_t buf[asg_SetSpp_MAX_BYTES];
	const uint8_t want[] = {0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20,
		0xfc};
	asg_SetSpp c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.wide = XTCE_U128_LIT(0x3f, 0x0807060504030201);
	c.spare = 0;
	CHECK(asg_SetSpp_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetSpp_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(xtce_u128_cmp(back.wide, c.wide) == 0);
	c.wide = XTCE_U128_LIT(0, 0x40);
	CHECK(asg_SetSpp_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
}

/** Takes a byte as a time in minutes, as Untick does.
 *
 * @param in        The rest of the packet.
 * @param n         Its size in bytes.
 * @param consumed  Set to how many bytes it took.
 * @param s         Set to the time.
 * @return          Whether there was a byte. */
static bool untick(const uint8_t* in, size_t n, size_t* consumed,
	double* s) {
	if (n < 1)
		return false;
	*consumed = 1;
	*s = in[0];
	return true;
}

/** Writes a time in minutes as a byte, as Tick does.
 *
 * @param s    The time.
 * @param out  Where the byte goes.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made. */
static size_t tick(double s, uint8_t* out, size_t cap) {
	if (cap >= 1)
		out[0] = (uint8_t)s;
	return 1;
}

/** Checks a transformed time under time-scale-order:after-transform: the
 * byte 5 is 5 minutes, then (5 * 2 + 10) minutes, 1200 seconds. */
static void scaled_time(void) {
	uint8_t buf[asg_SetTime_MAX_BYTES];
	asg_SetTime c, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_hook_untick = untick;
	asg_hook_tick = tick;
	c.when = 1200.0;
	CHECK(asg_SetTime_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == 1 && buf[0] == 5);
	CHECK(asg_SetTime_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.when == 1200.0);
}

/** Checks arrays whose StartingIndex, or more than one of whose
 * dimensions, arguments give: A1 is S to 3, A2 N by M, A3 S to E. */
static void dynamic_dims(void) {
	uint8_t buf[asg_SetDims_MAX_BYTES];
	const uint8_t want[] = {1, 2, 2, 1, 1, 2, 3, 4, 5, 6, 7};
	const uint8_t none[] = {4, 3, 0, 0};
	const uint8_t minus[] = {4, 2, 0, 0};
	asg_SetDims c, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_SetDims_init(&c);
	c.s = 1;
	c.e = 2;
	c.n = 2;
	c.m = 1;
	c.a1.len = 3;
	memcpy(c.a1.data, want + 4, 3);
	c.a2.len = 2;
	memcpy(c.a2.data, want + 7, 2);
	c.a3.len = 2;
	memcpy(c.a3.data, want + 9, 2);
	CHECK(asg_SetDims_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetDims_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.a1.len == 3 && back.a2.len == 2 && back.a3.len == 2
	      && back.a3.data[1] == 7);
	/* S 4 to E 3 is no elements; to E 2, a count of -1. */
	CHECK(asg_SetDims_decode(&back, none, sizeof none, &err)
	      == XTCE_PK_OK);
	CHECK(asg_SetDims_decode(&back, minus, sizeof minus, &err)
	      == XTCE_PK_BAD_SIZE);
	c.a2.len = 1;
	CHECK(asg_SetDims_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_BAD_SIZE);
}

/** Checks a size from a float under size-value:whole-number: 2.0 is 2 bytes,
 * and 2.5 isn't a size. */
static void float_sized(void) {
	uint8_t buf[asg_SetSized_MAX_BYTES];
	const uint8_t want[] = {0x40, 0, 0, 0, 0xab, 0xcd};
	const uint8_t half[] = {0x40, 0x20, 0, 0, 1, 2};
	asg_SetSized c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.size = 2.0;
	c.data_.len = 2;
	memcpy(c.data_.data, want + 4, 2);
	CHECK(asg_SetSized_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetSized_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.size == 2.0 && back.data_.len == 2);
	CHECK(asg_SetSized_decode(&back, half, sizeof half, &err)
	      == XTCE_PK_BAD_SIZE);
}

/** Checks a size from an argument with an IncludeCondition under
 * size-absent:runtime-error: Len is there only when Has is 1. */
static void absent_size(void) {
	uint8_t buf[asg_SetOptional_MAX_BYTES];
	const uint8_t want[] = {1, 2, 0xab, 0xcd};
	const uint8_t absent[] = {0};
	asg_SetOptional c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.has = 1;
	c.has_len_ = true;
	c.len_ = 2;
	c.data_.len = 2;
	memcpy(c.data_.data, want + 2, 2);
	CHECK(asg_SetOptional_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetOptional_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.has_len_ && back.len_ == 2 && back.data_.len == 2);
	c.has = 0;
	c.has_len_ = false;
	c.data_.len = 0;
	CHECK(asg_SetOptional_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_MISSING);
	CHECK(asg_SetOptional_decode(&back, absent, sizeof absent, &err)
	      == XTCE_PK_MISSING);
}

/** Checks Yamcs's ArrayInArrayArgTest under member-reference:yamcs, its
 * aggregate's array member laid out packed: 0002 | 02 00AB 00CD | 01
 * 0088. */
static void yamcs_batches(void) {
	static uint8_t buf[asg_SetBatches_MAX_BYTES];
	const uint8_t want[] = {0, 2, 2, 0, 0xab, 0, 0xcd, 1, 0, 0x88};
	static asg_SetBatches c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.batch.len = 2;
	c.batch.data[0].has_used = true;
	c.batch.data[0].used = 2;
	c.batch.data[0].words.len = 2;
	c.batch.data[0].words.data[0] = 0xab;
	c.batch.data[0].words.data[1] = 0xcd;
	c.batch.data[1].has_used = true;
	c.batch.data[1].used = 1;
	c.batch.data[1].words.len = 1;
	c.batch.data[1].words.data[0] = 0x88;
	CHECK(asg_SetBatches_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetBatches_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.batch.len == 2 && back.batch.data[1].words.len == 1
	      && back.batch.data[1].words.data[0] == 0x88
	      && back.batch.data[1].has_used && back.batch.data[1].used == 1);
	/* A count that doesn't match its array. */
	c.batch.data[1].used = 3;
	CHECK(asg_SetBatches_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_BAD_SIZE);
	/* Counts left out are filled in from their arrays' lengths, as Yamcs
	 * does. */
	c.batch.data[0].has_used = false;
	c.batch.data[1].has_used = false;
	CHECK(asg_SetBatches_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	/* One its type's ValidRange (0 to 4) doesn't allow. */
	c.batch.len = 1;
	c.batch.data[0].words.len = 5;
	CHECK(asg_SetBatches_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OUT_OF_RANGE);
}

/** Checks an array counted by a member of the aggregate enclosing its
 * own, which member-reference:yamcs finds as Yamcs does. */
static void yamcs_group(void) {
	static uint8_t buf[asg_SetGroup_MAX_BYTES];
	const uint8_t want[] = {2, 1, 0, 0xab, 0, 0xcd};
	static asg_SetGroup c, back;
	size_t len = 0;
	xtce_pk_error err;
	c.group.width = 2;
	c.group.row.tag = 1;
	c.group.row.cells.len = 2;
	c.group.row.cells.data[0] = 0xab;
	c.group.row.cells.data[1] = 0xcd;
	CHECK(asg_SetGroup_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetGroup_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.group.width == 2 && back.group.row.cells.len == 2
	      && back.group.row.cells.data[1] == 0xcd);
	c.group.width = 3;
	CHECK(asg_SetGroup_encode(&c, buf, sizeof buf, &len, &err)
	      == XTCE_PK_BAD_SIZE);
}

/** Checks a signed checksum field, whose raw bits check-field:raw-bits takes as
 * the XOR of RawData. */
static void raw_check(void) {
	static uint8_t buf[asg_Raw_MAX_BYTES];
	const uint8_t want[] = {0xf0, 0xf0};
	const uint8_t bad[] = {0xf0, 0x0f};
	asg_Raw p = {.raw_data = 0xf0}, back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Raw_encode(&p, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_Raw_decode(&back, want, sizeof want, &err) == XTCE_PK_OK);
	CHECK(back.raw_data == 0xf0);
	CHECK(asg_Raw_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks a checksum field narrower than its check, which
 * check-size:low-bits holds the low 8 bits of the sum16 of CutA and CutB
 * in: 0xF0 + 0x20 is 0x110. */
static void cut_check(void) {
	static uint8_t buf[asg_Cut_MAX_BYTES];
	const uint8_t want[] = {0xf0, 0x20, 0x10};
	const uint8_t bad[] = {0xf0, 0x20, 0x11};
	asg_Cut p = {.cut_a = 0xf0, .cut_b = 0x20}, back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Cut_encode(&p, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_Cut_decode(&back, want, sizeof want, &err) == XTCE_PK_OK);
	CHECK(back.cut_a == 0xf0 && back.cut_b == 0x20);
	CHECK(asg_Cut_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks a checksum field wider than its check, which
 * check-size:low-bits holds the sum8 of PadA and PadB in, 0xF0 + 0x20 is
 * 0x110, with zeros above, which decoding needs. */
static void padded_check(void) {
	static uint8_t buf[asg_Padded_MAX_BYTES];
	const uint8_t want[] = {0xf0, 0x20, 0, 0x10};
	const uint8_t bad[] = {0xf0, 0x20, 1, 0x10};
	asg_Padded p = {.pad_a = 0xf0, .pad_b = 0x20}, back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Padded_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_Padded_decode(&back, want, sizeof want, &err) == XTCE_PK_OK);
	CHECK(back.pad_a == 0xf0 && back.pad_b == 0x20);
	CHECK(asg_Padded_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks a CRC-8 with reflectData and no direction, whose data
 * crc-direction:direction-wins reflects, data-reflect:reflect-bits
 * reflecting the bits of each byte (ambiguous 11): 01 is taken as 80,
 * whose CRC-8 (polynomial 07) is 89; unreflected it would be 07. */
static void reflected_check(void) {
	static uint8_t buf[asg_Reflected_MAX_BYTES];
	const uint8_t want[] = {1, 0x89};
	const uint8_t bad[] = {1, 0x07};
	asg_Reflected p = {.refl_data = 1}, back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Reflected_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_Reflected_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.refl_data == 1);
	CHECK(asg_Reflected_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks an indirect entry chosen by a boolean, whose strings name
 * PickTemp and PickVolt, as indirect-boolean:string reads them. */
static void boolean_pick(void) {
	static uint8_t buf[asg_Picked_MAX_BYTES];
	const uint8_t temp[] = {1, 0x42};
	const uint8_t volt[] = {0, 0x12, 0x34};
	asg_Picked p, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_Picked_init(&p);
	p.pick_sel = true;
	p.has_pick_temp = true;
	p.pick_temp = 0x42;
	CHECK(asg_Picked_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof temp && memcmp(buf, temp, len) == 0);
	CHECK(asg_Picked_decode(&back, volt, sizeof volt, &err)
	      == XTCE_PK_OK);
	CHECK(!back.pick_sel && !back.has_pick_temp && back.has_pick_volt
	      && back.pick_volt == 0x1234);
}

/** Checks comparisons with a value that may be absent, which
 * absent-compare:false makes false when it is: with AbsRef, and with the
 * constant 9. */
static void absent_compare(void) {
	static uint8_t buf[asg_Absent_MAX_BYTES];
	const uint8_t none[] = {0, 5};
	const uint8_t both[] = {1, 3, 5, 7, 8, 6};
	const uint8_t same[] = {1, 5, 5, 6};
	asg_Absent p, back;
	size_t len = 0;
	xtce_pk_error err;
	asg_Absent_init(&p);
	p.abs_ref = 5;
	CHECK(asg_Absent_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof none && memcmp(buf, none, len) == 0);
	CHECK(asg_Absent_decode(&back, none, sizeof none, &err)
	      == XTCE_PK_OK);
	CHECK(!back.has_abs_low && !back.has_abs_diff && !back.has_abs_not);
	/* AbsOpt 3 is below AbsRef 5, and differs from it and from 9. */
	CHECK(asg_Absent_decode(&back, both, sizeof both, &err)
	      == XTCE_PK_OK);
	CHECK(back.has_abs_low && back.abs_low == 7 && back.has_abs_diff
	      && back.abs_diff == 8 && back.has_abs_not && back.abs_not == 6);
	CHECK(asg_Absent_encode(&back, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof both && memcmp(buf, both, len) == 0);
	/* AbsOpt 5 is neither below nor other than AbsRef, but isn't 9. */
	CHECK(asg_Absent_decode(&back, same, sizeof same, &err)
	      == XTCE_PK_OK);
	CHECK(!back.has_abs_low && !back.has_abs_diff && back.has_abs_not
	      && back.abs_not == 6);
}

/** Checks criteria on a whole array and aggregate, which
 * compare-whole:json-equal compares element by element. */
static void whole_compare(void) {
	static uint8_t buf[asg_Whole_MAX_BYTES];
	const uint8_t hit[] = {1, 2, 3, 4, 9, 10};
	const uint8_t miss[] = {1, 3, 3, 5};
	asg_Whole back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Whole_decode(&back, hit, sizeof hit, &err) == XTCE_PK_OK);
	CHECK(back.has_whole_hit && back.whole_hit == 9
	      && back.has_whole_agg_hit && back.whole_agg_hit == 10);
	CHECK(asg_Whole_encode(&back, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof hit && memcmp(buf, hit, len) == 0);
	CHECK(asg_Whole_decode(&back, miss, sizeof miss, &err)
	      == XTCE_PK_OK);
	CHECK(!back.has_whole_hit && !back.has_whole_agg_hit);
}

/** Checks orderings of strings, binary data and booleans, as
 * order-kinds:natural gives them. */
static void natural_order(void) {
	static uint8_t buf[asg_Ordered_MAX_BYTES];
	/* "A" < "M", 0103 > 0102, true > false and "A" < "B". */
	const uint8_t all[] = {0x41, 0x42, 1, 3, 1, 5, 6, 7, 8};
	/* "Z" < "M", 0102 > 0102, false > false and "Z" < "B" don't. */
	const uint8_t none[] = {0x5a, 0x42, 1, 2, 0};
	asg_Ordered back;
	size_t len = 0;
	xtce_pk_error err;
	CHECK(asg_Ordered_decode(&back, all, sizeof all, &err) == XTCE_PK_OK);
	CHECK(back.has_ord_text && back.has_ord_bits && back.has_ord_on
	      && back.has_ord_pair && back.ord_pair == 8);
	CHECK(asg_Ordered_encode(&back, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof all && memcmp(buf, all, len) == 0);
	CHECK(asg_Ordered_decode(&back, none, sizeof none, &err)
	      == XTCE_PK_OK);
	CHECK(!back.has_ord_text && !back.has_ord_bits && !back.has_ord_on
	      && !back.has_ord_pair);
}

/** Checks criteria on checksum fields, which check-criteria:computed reads
 * on the value the check computes, once it is verified or written. */
static void computed_check(void) {
	static uint8_t buf[asg_ChkQ_MAX_BYTES];
	const uint8_t five[] = {5, 5}, four[] = {4, 4}, bad[] = {5, 6};
	const uint8_t nine[] = {9, 9};
	const uint8_t q_ok[] = {5, 5, 1, 2}, q_four[] = {4, 4, 1, 2};
	const uint8_t q_bad[] = {5, 6, 1, 2};
	asg_ChkFive f = {.chk_data = 5}, fb;
	asg_ChkBaseKind k;
	asg_ChkQ q = {.chk_data2 = 5, .chk_b = 1, .chk_c = 2}, qb;
	size_t len = 0;
	xtce_pk_error err;
	/* ChkFive's ChkSum, the XOR of ChkData, is 5. */
	CHECK(asg_ChkFive_encode(&f, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof five && memcmp(buf, five, len) == 0);
	CHECK(asg_ChkFive_decode(&fb, five, sizeof five, &err) == XTCE_PK_OK);
	CHECK(fb.chk_data == 5);
	f.chk_data = 4;
	CHECK(asg_ChkFive_encode(&f, buf, sizeof buf, &len, &err)
	      == XTCE_PK_MISMATCH);
	CHECK(asg_ChkFive_decode(&fb, four, sizeof four, &err)
	      == XTCE_PK_MISMATCH);
	CHECK(asg_ChkFive_decode(&fb, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	/* Classified: the check first, then the criteria. */
	CHECK(asg_ChkBaseKind_decode(&k, five, sizeof five, &err)
	      == XTCE_PK_OK);
	CHECK(k.tag == asg_ChkBaseKind_ChkFive_tag);
	CHECK(asg_ChkBaseKind_decode(&k, nine, sizeof nine, &err)
	      == XTCE_PK_OK);
	CHECK(k.tag == asg_ChkBaseKind_ChkNine_tag);
	CHECK(asg_ChkBaseKind_decode(&k, four, sizeof four, &err)
	      == XTCE_PK_NO_MATCH);
	CHECK(asg_ChkBaseKind_decode(&k, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	/* ChkTail, which ChkQ includes, requires ChkSum2 to be 5. */
	CHECK(asg_ChkQ_encode(&q, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof q_ok && memcmp(buf, q_ok, len) == 0);
	CHECK(asg_ChkQ_decode(&qb, q_ok, sizeof q_ok, &err) == XTCE_PK_OK);
	CHECK(qb.chk_b == 1 && qb.chk_c == 2);
	q.chk_data2 = 4;
	CHECK(asg_ChkQ_encode(&q, buf, sizeof buf, &len, &err)
	      == XTCE_PK_MISMATCH);
	CHECK(asg_ChkQ_decode(&qb, q_four, sizeof q_four, &err)
	      == XTCE_PK_MISMATCH);
	CHECK(asg_ChkQ_decode(&qb, q_bad, sizeof q_bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks that Hdr's 32 bits size its own packet and, under
 * inherited-size:whole-packet, the whole of Kid's, which has no size of
 * its own, and that decoding Hdr picks whichever matches. */
static void shared_size(void) {
	static const uint8_t hdr[] = {2, 0, 0, 0};
	static const uint8_t kid[] = {1, 0xaa, 0, 0};
	uint8_t buf[asg_HdrKind_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_Hdr h;
	asg_Kid k;
	asg_HdrKind any;
	memset(&h, 0, sizeof h);
	memset(&k, 0, sizeof k);
	h.hdr_i = 2;
	k.kid_x = 0xaa;
	CHECK(asg_Hdr_encode(&h, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof hdr && memcmp(buf, hdr, len) == 0);
	CHECK(asg_Kid_encode(&k, buf, sizeof buf, &len, &err) == XTCE_PK_OK);
	CHECK(len == sizeof kid && memcmp(buf, kid, len) == 0);
	CHECK(asg_HdrKind_decode(&any, hdr, sizeof hdr, &err) == XTCE_PK_OK);
	CHECK(any.tag == asg_HdrKind_Hdr_tag && any.u.Hdr.hdr_i == 2);
	CHECK(asg_HdrKind_decode(&any, kid, sizeof kid, &err) == XTCE_PK_OK);
	CHECK(any.tag == asg_HdrKind_Kid_tag && any.u.Kid.kid_x == 0xaa);
}

/** Checks that each copy's sum8 covers its RecA (undefined 31),
 * and a bad one fails decoding. */
static void each_copy_checked(void) {
	static const uint8_t want[] = {2, 1, 1, 0x12, 0x12};
	uint8_t buf[asg_Summed_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_Summed p;
	memset(&p, 0, sizeof p);
	p.rec.len = 2;
	p.rec.data[0].rec_a = 1;
	p.rec.data[1].rec_a = 0x12;
	CHECK(asg_Summed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_Summed back;
	CHECK(asg_Summed_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.rec.len == 2 && back.rec.data[1].rec_s == 0x12);
	buf[4] = 0x13;
	CHECK(asg_Summed_decode(&back, buf, len, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks copies with no entries: only their offsets take bits. */
static void empty_copies(void) {
	static const uint8_t want[] = {3, 0, 0, 5};
	uint8_t buf[asg_Hollow_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_Hollow p;
	memset(&p, 0, sizeof p);
	p.empty.len = 3;
	p.hol_c = 5;
	CHECK(asg_Hollow_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_Hollow back;
	CHECK(asg_Hollow_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.empty.len == 3 && back.hol_c == 5);
}

/** Checks command-base-other:named: Named is NamedOtherContainer's
 * NoMark, 1, of the CommandContainerSet, then its own NdX, without
 * NamedBase's container. */
static void named_base(void) {
	static const uint8_t want[] = {1, 2};
	uint8_t buf[asg_Named_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_Named p;
	memset(&p, 0, sizeof p);
	p.nd_x = 2;
	CHECK(asg_Named_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_Named back;
	CHECK(asg_Named_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.nd_x == 2);
}

/** Checks that SendBox computes and checks SumBox's sum8 of BoxA. */
static void included_check(void) {
	static const uint8_t want[] = {9, 0x21, 0x21};
	uint8_t buf[asg_SendBox_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SendBox p;
	memset(&p, 0, sizeof p);
	p.sb_n = 9;
	p.box_a = 0x21;
	CHECK(asg_SendBox_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_SendBox back;
	CHECK(asg_SendBox_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.sb_n == 9 && back.box_a == 0x21);
	buf[2] = 0x20;
	CHECK(asg_SendBox_decode(&back, buf, len, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** Checks that OpY adds OpS, its packet's checksum field, as received. */
static void checksum_operand(void) {
	static const uint8_t good[] = {5, 5, 10};
	static const uint8_t bad[] = {5, 6, 10};
	uint8_t buf[asg_OpSum_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_OpSum p;
	CHECK(asg_OpSum_decode(&p, good, sizeof good, &err) == XTCE_PK_OK);
	CHECK(p.op_x == 5 && p.op_y == 15.0);
	CHECK(asg_OpSum_decode(&p, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	/* A MathOperationCalibrator isn't inverted. */
	CHECK(asg_OpSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_NOT_INVERTIBLE);
}

/** Checks that SumBase's sum8 covers SumKid, included once, from its
 * start: KidA alone. */
static void included_base_check(void) {
	static const uint8_t want[] = {9, 0x21, 0x21};
	uint8_t buf[asg_HoldSum_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_HoldSum p;
	memset(&p, 0, sizeof p);
	p.hold_n = 9;
	p.kid_a = 0x21;
	CHECK(asg_HoldSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_HoldSum back;
	CHECK(asg_HoldSum_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.hold_n == 9 && back.kid_a == 0x21);
	buf[2] = 0x20;
	CHECK(asg_HoldSum_decode(&back, buf, len, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** XORs every byte with a key, what each XOR transform of the tests
 * does.
 *
 * @param k    The key.
 * @param in   The bytes.
 * @param n    How many.
 * @param out  Where the bytes it makes go.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t xor_bytes(uint8_t k, const uint8_t* in, size_t n, uint8_t* out,
	size_t cap) {
	if (n > cap)
		return XTCE_PK_NO_TRANSFORM;
	for (size_t i = 0; i < n; i++)
		out[i] = in[i] ^ k;
	return n;
}

/** XORs every byte with a key as xor_bytes() does, taking them all, what
 * each XOR decoding transform of the tests does.
 *
 * @param k         The key.
 * @param in        The bytes on the wire.
 * @param n         How many.
 * @param consumed  Set to how many bytes it took, when it makes some.
 * @param out       Where the bytes it makes go.
 * @param cap       The most bytes `out` holds.
 * @return          How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t xor_from(uint8_t k, const uint8_t* in, size_t n,
	size_t* consumed, uint8_t* out, size_t cap) {
	size_t made = xor_bytes(k, in, n, out, cap);

	if (made != XTCE_PK_NO_TRANSFORM)
		*consumed = n;
	return made;
}

/** XORs every byte with 0x5A, as Unflip does.
 *
 * @param in        The bytes on the wire.
 * @param n         How many.
 * @param consumed  Set to how many bytes it took.
 * @param out       Where the bytes it makes go.
 * @param cap       The most bytes `out` holds.
 * @return          How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t unflip(const uint8_t* in, size_t n, size_t* consumed,
		     uint8_t* out, size_t cap) {
	return xor_from(0x5A, in, n, consumed, out, cap);
}

/** XORs every byte with 0x5A, as Flip does.
 *
 * @param in   The bytes before the transform.
 * @param n    How many.
 * @param out  Where the bytes on the wire go.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t flip(const uint8_t* in, size_t n, uint8_t* out, size_t cap) {
	return xor_bytes(0x5A, in, n, out, cap);
}

/** Checks that FlipBase's transform takes FlipA alone when FlipKid is
 * included once: 1 is 0x5B on the wire. */
static void included_base_transform(void) {
	static const uint8_t want[] = {9, 0x5B, 7};
	uint8_t buf[asg_HoldFlip_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_HoldFlip p;
	asg_hook_unflip = unflip;
	asg_hook_flip = flip;
	memset(&p, 0, sizeof p);
	p.hold_n = 9;
	p.flip_a = 1;
	p.flip_b = 7;
	CHECK(asg_HoldFlip_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_HoldFlip back;
	CHECK(asg_HoldFlip_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.hold_n == 9 && back.flip_a == 1 && back.flip_b == 7);
}

/** Checks each copy (undefined 31), its size from FlLen, read before
 * the copies: each copy's sum8 covers its FlA before Flip XORs its two
 * bytes with 0x5A, a bad one fails decoding, and an FlLen other than the
 * bytes Flip makes fails encoding. */
static void sized_copy_checked(void) {
	static const uint8_t want[] = {2, 2, 0x5B, 0x5B, 0x48, 0x48};
	uint8_t buf[asg_FlipSummed_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_FlipSummed p;
	asg_hook_unflip = unflip;
	asg_hook_flip = flip;
	memset(&p, 0, sizeof p);
	p.fl_len = 2;
	p.flip_rec.len = 2;
	p.flip_rec.data[0].fl_a = 1;
	p.flip_rec.data[1].fl_a = 0x12;
	CHECK(asg_FlipSummed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	asg_FlipSummed back;
	CHECK(asg_FlipSummed_decode(&back, buf, len, &err) == XTCE_PK_OK);
	CHECK(back.flip_rec.len == 2 && back.flip_rec.data[0].fl_s == 1
	      && back.flip_rec.data[1].fl_s == 0x12);
	buf[5] = 0x49;
	CHECK(asg_FlipSummed_decode(&back, buf, len, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	p.fl_len = 3;
	CHECK(asg_FlipSummed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_BAD_SIZE);
}

/** Checks that GatedSum's sum8 of GaC goes in GaS, in GateBox when GaC
 * is 1, which Flip XORs with 0x5A: GaS 1 is 0x5B on the wire, GaF 7 is
 * 0x5D; without GaS, GaG 3 is 0x59. */
static void gated_check(void) {
	static const uint8_t with[] = {1, 0x5B, 0x5D, 9};
	static const uint8_t bad[] = {1, 0x5C, 0x5D, 9};
	static const uint8_t without[] = {2, 0x59, 0x5D, 9};
	uint8_t buf[asg_GatedSum_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_GatedSum p, back;
	asg_hook_unflip = unflip;
	asg_hook_flip = flip;
	memset(&p, 0, sizeof p);
	p.ga_c = 1;
	p.ga_f = 7;
	p.ga_d = 9;
	CHECK(asg_GatedSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof with && memcmp(buf, with, len) == 0);
	CHECK(asg_GatedSum_decode(&back, with, sizeof with, &err)
	      == XTCE_PK_OK);
	CHECK(back.ga_c == 1 && !back.has_ga_g && back.ga_f == 7
	      && back.ga_d == 9);
	CHECK(asg_GatedSum_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	p.ga_c = 2;
	p.has_ga_g = true;
	p.ga_g = 3;
	CHECK(asg_GatedSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof without && memcmp(buf, without, len) == 0);
	CHECK(asg_GatedSum_decode(&back, without, sizeof without, &err)
	      == XTCE_PK_OK);
	CHECK(back.has_ga_g && back.ga_g == 3);
}

/** Checks that LateSum's sum8 of GaD, after LateBox, goes in LaS, in
 * LateBox when GaC is 1: 9 is 0x53 on the wire. */
static void gated_late_check(void) {
	static const uint8_t with[] = {1, 0x53, 0x5D, 9};
	static const uint8_t bad[] = {1, 0x52, 0x5D, 9};
	static const uint8_t without[] = {2, 0x59, 0x5D, 9};
	uint8_t buf[asg_LateSum_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_LateSum p, back;
	asg_hook_unflip = unflip;
	asg_hook_flip = flip;
	memset(&p, 0, sizeof p);
	p.ga_c = 1;
	p.ga_f = 7;
	p.ga_d = 9;
	CHECK(asg_LateSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof with && memcmp(buf, with, len) == 0);
	CHECK(asg_LateSum_decode(&back, with, sizeof with, &err)
	      == XTCE_PK_OK);
	CHECK(back.ga_c == 1 && !back.has_ga_g && back.ga_d == 9);
	CHECK(asg_LateSum_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	p.ga_c = 2;
	p.has_ga_g = true;
	p.ga_g = 3;
	CHECK(asg_LateSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof without && memcmp(buf, without, len) == 0);
}

/** Checks segmented-check:first-segment: SplitSum's SpS, the sum8 of
 * SpX's bytes 5A and 01, is 5B: 5 in its first segment, B in its second,
 * after SpY; SplitLe's SlS, the sum16 of F0 and 20, is 0110,
 * little-endian 10 01. */
static void segmented_check(void) {
	static const uint8_t want[] = {0x5A, 0x01, 0x53, 0x3B};
	static const uint8_t bad[] = {0x5A, 0x01, 0x53, 0x3C};
	static const uint8_t want_le[] = {0xF0, 0x20, 0x10, 0x33, 0x01};
	static const uint8_t bad_le[] = {0xF0, 0x20, 0x10, 0x33, 0x02};
	uint8_t buf[asg_SplitLe_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SplitSum p, back;
	asg_SplitLe q, back_le;
	p.sp_x = 0x5A01;
	p.sp_y = 0x33;
	CHECK(asg_SplitSum_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SplitSum_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.sp_x == 0x5A01 && back.sp_y == 0x33);
	CHECK(asg_SplitSum_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	q.sp_x = 0xF020;
	q.sp_y = 0x33;
	CHECK(asg_SplitLe_encode(&q, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want_le && memcmp(buf, want_le, len) == 0);
	CHECK(asg_SplitLe_decode(&back_le, want_le, sizeof want_le, &err)
	      == XTCE_PK_OK);
	CHECK(back_le.sp_x == 0xF020 && back_le.sp_y == 0x33);
	CHECK(asg_SplitLe_decode(&back_le, bad_le, sizeof bad_le, &err)
	      == XTCE_PK_BAD_CHECKSUM);
}

/** SumLevel: a warning when SwS is 7.
 *
 * @param in   The inputs.
 * @param out  Receives the level.
 * @return     True: it can always give one. */
static bool sum_level(const asg_sum_level_inputs* in, uint8_t* out) {
	*out = in->s == 7 ? XTCE_PK_WARNING : XTCE_PK_NORMAL;
	return true;
}

/** Gives an alarm level in a decoded SumWatch.
 *
 * @param data  The packet, four bytes.
 * @param k     Which alarm: 0 for SwA's, 1 for SwB's.
 * @return      The level, or -1 if it doesn't decode or has none. */
static int watch_level(const uint8_t* data, size_t k) {
	xtce_pk_error err;
	xtce_pk_alarm a[asg_SumWatch_ALARMS];
	asg_SumWatch p;
	size_t n = 0;
	if (asg_SumWatch_decode(&p, data, 4, &err) != XTCE_PK_OK
	    || asg_SumWatch_alarms(&p, a, &n, &err) != XTCE_PK_OK || n != 2)
		return -1;
	return (int)a[k].level;
}

/** Gives SwX's validity in a decoded SumWatch.
 *
 * @param data  The packet, four bytes.
 * @return      1 or 0, XTCE_PK_ABSENT, or -1 if it doesn't decode. */
static int watch_valid(const uint8_t* data) {
	xtce_pk_error err;
	xtce_pk_validity v[asg_SumWatch_VALIDITY];
	asg_SumWatch p;
	size_t n = 0;
	if (asg_SumWatch_decode(&p, data, 4, &err) != XTCE_PK_OK
	    || asg_SumWatch_validity(&p, v, &n, &err) != XTCE_PK_OK
	    || n != 1)
		return -1;
	return v[0].valid;
}

/** Checks that alarms and validity conditions read SwS, their packet's
 * checksum field, as received: SwA's has a watch range to 5 when SwS, the
 * sum8 of SwX, is 7, and SwB's is SumLevel's of SwS; SwX is valid only
 * when SwS is 7. */
static void checksum_alarm(void) {
	static const uint8_t watch[] = {7, 7, 5, 0}, low[] = {7, 7, 4, 0};
	static const uint8_t other[] = {8, 8, 5, 0};
	asg_hook_sum_level = sum_level;
	CHECK(watch_level(watch, 0) == XTCE_PK_WATCH);
	CHECK(watch_level(low, 0) == XTCE_PK_NORMAL);
	CHECK(watch_level(other, 0) == XTCE_PK_NORMAL);
	CHECK(watch_level(low, 1) == XTCE_PK_WARNING);
	CHECK(watch_level(other, 1) == XTCE_PK_NORMAL);
	/* SwX is valid only when SwS is 7. */
	CHECK(watch_valid(low) == 1);
	CHECK(watch_valid(other) == 0);
}

/** XORs every byte with the key, its input, as Unkey does.
 *
 * @param i         The inputs: the key, KeyK.
 * @param in        The bytes on the wire.
 * @param n         How many.
 * @param consumed  Where how many it took goes.
 * @param out       Where the bytes it makes go.
 * @param cap       The most bytes `out` holds.
 * @return          How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t unkey(const asg_unkey_inputs* i, const uint8_t* in, size_t n,
	size_t* consumed, uint8_t* out, size_t cap) {
	return xor_from(i->key, in, n, consumed, out, cap);
}

/** XORs every byte with the key, its input, as Key does.
 *
 * @param i    The inputs: the key, KeyK.
 * @param in   The bytes before the transform.
 * @param n    How many.
 * @param out  Where the bytes on the wire go.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t key(const asg_key_inputs* i, const uint8_t* in, size_t n,
	uint8_t* out, size_t cap) {
	return xor_bytes(i->key, in, n, out, cap);
}

/** Reads a Constant's text as a whole number, for the tests' hooks.
 *
 * @param text  The Constant's text, not terminated.
 * @param len   Its length.
 * @return      Its value. */
static unsigned constant(const char* text, size_t len) {
	unsigned v = 0;
	for (size_t k = 0; k < len; k++)
		v = v * 10 + (unsigned)(text[k] - '0');
	return v;
}

/** Takes a byte as the key plus the seconds over the step, as Unclock
 * does.
 *
 * @param i         The inputs: the key, KeyK, and the Constant step.
 * @param in        The bytes on the wire.
 * @param n         How many.
 * @param consumed  Where how many it took goes.
 * @param s         Where the seconds go.
 * @return          Whether there was a byte. */
static bool unclock(const asg_unclock_inputs* i, const uint8_t* in, size_t n,
	size_t* consumed, double* s) {
	if (n < 1)
		return false;
	*consumed = 1;
	*s = (double)(uint8_t)(in[0] - i->key)
		* constant(i->step, i->step_len);
	return true;
}

/** Writes the seconds over the step, plus the key, as a byte, as Clock
 * does.
 *
 * @param i    The inputs: the key, KeyK, and the Constant step.
 * @param s    The seconds.
 * @param out  Where the byte goes.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made. */
static size_t clock_(const asg_clock_inputs* i, double s, uint8_t* out,
	size_t cap) {
	unsigned step = constant(i->step, i->step_len);

	if (cap >= 1)
		out[0] = (uint8_t)((unsigned)(s / step) + i->key);
	return 1;
}

/** Sums the bytes covered, the key and the bias, as KeySum does.
 *
 * @param i      The inputs: the key, KeyK, and the Constant bias.
 * @param data   The packet's bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the sum.
 * @return       True: it can always compute it. */
static bool key_sum(const asg_key_sum_inputs* i, const uint8_t* data,
	size_t start, size_t end, uint64_t* out) {
	uint64_t sum = i->key + constant(i->bias, i->bias_len);
	for (size_t k = start / 8; k < end / 8; k++)
		sum += data[k];
	*out = sum;
	return true;
}

/** Checks that Keyed's transforms and checksum are given their inputs:
 * KeyK 0x10 is the key, KeyB 01 02 is 11 12 on the wire, KeyT 6 s is
 * 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the sum of 10 11
 * 12 13 15, 5B, plus the key and the bias 3: 6E.  With key 0x20, the bytes
 * are 20 21 22 23 25 CE. */
static void given_inputs(void) {
	static const uint8_t want[] = {0x10, 0x11, 0x12, 0x13, 0x15, 0x6E};
	static const uint8_t bad[] = {0x10, 0x11, 0x12, 0x13, 0x15, 0x6F};
	static const uint8_t other[] = {0x20, 0x21, 0x22, 0x23, 0x25, 0xCE};
	uint8_t buf[asg_Keyed_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_Keyed p, back;
	asg_hook_unkey = unkey;
	asg_hook_key = key;
	asg_hook_unclock = unclock;
	asg_hook_clock = clock_;
	asg_hook_key_sum = key_sum;
	memset(&p, 0, sizeof p);
	p.key_k = 0x10;
	p.key_b.len = 2;
	p.key_b.data[0] = 1;
	p.key_b.data[1] = 2;
	p.key_t = 6.0;
	p.key_c = 5;
	CHECK(asg_Keyed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_Keyed_decode(&back, want, sizeof want, &err) == XTCE_PK_OK);
	CHECK(back.key_k == 0x10 && back.key_b.len == 2
	      && back.key_b.data[0] == 1 && back.key_b.data[1] == 2
	      && back.key_t == 6.0 && back.key_c == 5);
	CHECK(asg_Keyed_decode(&back, bad, sizeof bad, &err)
	      == XTCE_PK_BAD_CHECKSUM);
	p.key_k = 0x20;
	CHECK(asg_Keyed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof other && memcmp(buf, other, len) == 0);
	CHECK(asg_Keyed_decode(&back, other, sizeof other, &err)
	      == XTCE_PK_OK);
	CHECK(back.key_k == 0x20 && back.key_t == 6.0 && back.key_c == 5);
}

/** XORs every byte with SealKey, its input, as Unseal does.
 *
 * @param i         The inputs: SealKey.
 * @param in        The bytes on the wire.
 * @param n         How many.
 * @param consumed  Where how many it took goes.
 * @param out       Where the bytes it makes go.
 * @param cap       The most bytes `out` holds.
 * @return          How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t unseal(const asg_unseal_inputs* i, const uint8_t* in,
	size_t n, size_t* consumed, uint8_t* out, size_t cap) {
	return xor_from(i->seal_key, in, n, consumed, out, cap);
}

/** XORs every byte with SealKey, its input, as Seal does.
 *
 * @param i    The inputs: SealKey.
 * @param in   The bytes before the transform.
 * @param n    How many.
 * @param out  Where the bytes on the wire go.
 * @param cap  The most bytes `out` holds.
 * @return     How many bytes it made, or XTCE_PK_NO_TRANSFORM. */
static size_t seal(const asg_seal_inputs* i, const uint8_t* in, size_t n,
	uint8_t* out, size_t cap) {
	return xor_bytes(i->seal_key, in, n, out, cap);
}

/** Checks that SetSealed's argument transform is given SealKey: SealData
 * A0 0B is XORed with SealKey 0F on the wire, AF 04. */
static void given_argument(void) {
	static const uint8_t want[] = {0x0F, 0xAF, 0x04};
	uint8_t buf[asg_SetSealed_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	asg_SetSealed p, back;
	asg_hook_unseal = unseal;
	asg_hook_seal = seal;
	memset(&p, 0, sizeof p);
	p.seal_key = 0x0F;
	p.seal_data.len = 2;
	p.seal_data.data[0] = 0xA0;
	p.seal_data.data[1] = 0x0B;
	CHECK(asg_SetSealed_encode(&p, buf, sizeof buf, &len, &err)
	      == XTCE_PK_OK);
	CHECK(len == sizeof want && memcmp(buf, want, len) == 0);
	CHECK(asg_SetSealed_decode(&back, want, sizeof want, &err)
	      == XTCE_PK_OK);
	CHECK(back.seal_key == 0x0F && back.seal_data.len == 2
	      && back.seal_data.data[0] == 0xA0
	      && back.seal_data.data[1] == 0x0B);
}

/** Runs the tests.
 *
 * @return  0 if every check held, else 1. */
int main(void) {
	conditional_copy();
	repeated_copy();
	fixed_size();
	nested_condition();
	gap();
	negative_size();
	negative_parts();
	size_range();
	restriction_pattern();
	one_bit();
	bcd_nibbles();
	wide_calibration();
	number_text();
	lsb_groups();
	spp_wide();
	scaled_time();
	dynamic_dims();
	float_sized();
	absent_size();
	yamcs_batches();
	yamcs_group();
	raw_check();
	cut_check();
	padded_check();
	reflected_check();
	boolean_pick();
	absent_compare();
	whole_compare();
	natural_order();
	computed_check();
	shared_size();
	each_copy_checked();
	empty_copies();
	named_base();
	included_check();
	checksum_operand();
	included_base_check();
	included_base_transform();
	sized_copy_checked();
	gated_check();
	gated_late_check();
	segmented_check();
	checksum_alarm();
	given_inputs();
	given_argument();
	if (failures != 0)
		return 1;
	printf("assigned_test: all checks hold\n");
	return 0;
}
