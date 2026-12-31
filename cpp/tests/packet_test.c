/* Tests of the packet codecs generated from tests/mission/demo.xtce.
 *
 * Decoding of hand-built packets is checked across languages by
 * tests/packet_check.sh; these tests cover encoding from structs.  The
 * Makefile builds this file both as C and as C++.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DEMO_HOOKS /* this file defines the hooks of the demo mission */
#include "mission/demo.h"
#include "../../examples/error-text.h"

static int failures = 0;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether the check passed.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(bool ok, const char* what, int line) {
	if (!ok) {
		fprintf(stderr, "packet_test.c:%d: check failed: %s\n", line,
			what);
		++failures;
	}
}
#define CHECK(x) check((x), #x, __LINE__)

/* Packets are encoded into one buffer that is never reallocated. */
static uint8_t buf[demo_CCSDSPacketKind_MAX_BYTES];
static size_t len;
static xtce_pk_error err;

/* Encodes `p` of generated type `T` into `buf`; yields the error kind. */
#define ENCODE(T, p) \
	xtce_pk_error_kind(T##_encode((p), buf, sizeof buf, &len, &err))

static void set_str(char* data, size_t* n, const char* s, size_t sn) {
	memcpy(data, s, sn);
	data[sn] = 0;
	*n = sn;
}
#define SET_STR(field, s) \
	set_str((field).data, &(field).len, (s), sizeof(s) - 1)

/* Bytes a batch is read from, as a stream would give them. */
typedef struct source {
	const uint8_t* at;
	size_t left;
} source;

/** Reads from a source, as an xtce_pk_read_fn.
 *
 * @param ctx  The source.
 * @param out  Where the bytes go.
 * @param n    How many bytes to read.
 * @return     0, or 1 if the source has fewer than `n` bytes left. */
static int source_read(void* ctx, uint8_t* out, size_t n) {
	source* s = (source*)ctx;
	if (n > s->left) return 1;
	memcpy(out, s->at, n);
	s->at += n;
	s->left -= n;
	return 0;
}

/** Makes the Housekeeping packet the tests encode.
 *
 * @return  The packet, with every field set to a known value. */
static demo_Housekeeping housekeeping(void) {
	demo_Housekeeping hk;
	demo_Housekeeping_init(&hk);
	hk.sec_hdr_flag = true;
	hk.seq_flags = demo_SeqFlagsType_UNSEGMENTED;
	hk.seq_count = 42;
	hk.mode = demo_ModeType_NOMINAL;
	hk.temperature = 25.0;
	hk.battery_voltage = 12.0;
	hk.charging = true;
	hk.bus_current = 1.5;
	hk.uptime = 0x01020304;
	hk.attitude = 1.5;
	hk.delta = -2;
	hk.offset = -5;
	hk.trim = -3;
	return hk;
}

/** Compares two Event packets by their descriptions.
 *
 * @param a  One packet.
 * @param b  The other.
 * @return   Whether their descriptions are the same. */
static bool same_event(const demo_Event* a, const demo_Event* b) {
	char ta[512], tb[512];
	demo_Event_describe(a, ta, sizeof ta);
	demo_Event_describe(b, tb, sizeof tb);
	return strcmp(ta, tb) == 0;
}

/** The bit at stream position `t` of a field, by the rule XTCE and the
 * CCSDS Green Book give: the field's bits are groups of 8 from its start
 * (the last may be shorter), each group's first bit its most or least
 * significant as the bit order says, the groups combined in the byte
 * order.  Worked out bit by bit, apart from the runtime's group-at-a-time
 * code.
 *
 * @param v      The value.
 * @param n      The field's size in bits.
 * @param t      The position in the field, 0 first.
 * @param lsb    Whether each group's first bit is its least significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @return       The bit, 0 or 1. */
static unsigned oracle_bit(uint64_t v, unsigned n, unsigned t, bool lsb,
			   int order, const uint8_t* list) {
	unsigned j = t / 8, i = t % 8, groups = (n + 7) / 8;
	unsigned m = j + 1 < groups || n % 8 == 0 ? 8 : n % 8, low;
	if (order == XTCE_PK_BIG)
		low = j + 1 == groups ? 0 : n - 8 * (j + 1);
	else if (order == XTCE_PK_LITTLE)
		low = 8 * j;
	else
		low = 8 * list[j];
	return (unsigned)(v >> (low + (lsb ? i : m - 1 - i))) & 1;
}

/** Checks one field's encoding and decoding against oracle_bit: written
 * between ones, at bit `p` of a buffer, then read back.
 *
 * @param v      The value; only its low `n` bits count.
 * @param n      The field's size in bits, 1 to 64.
 * @param p      Where it starts, in bits.
 * @param lsb    Whether each group's first bit is its least significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @return       Whether it matched. */
static bool order_case(uint64_t v, unsigned n, unsigned p, bool lsb,
		       int order, const uint8_t* list) {
	uint8_t out[24], want[24] = {0};
	unsigned k;
	uint64_t got = 0;
	xtce_pk_writer w = xtce_pk_writer_init(out, sizeof out, &err);
	xtce_pk_reader r;
	v &= n == 64 ? ~(uint64_t)0 : ((uint64_t)1 << n) - 1;
	if (p) xtce_pk_write_be(&w, p, ~(uint64_t)0);
	xtce_pk_write_ordered(&w, n, lsb, order, list, 0, v);
	xtce_pk_write_be(&w, 8, 0xff);
	for (k = 0; k < p + n + 8; ++k) {
		unsigned bit = k < p || k >= p + n
			? 1 : oracle_bit(v, n, k - p, lsb, order, list);
		want[k / 8] |= (uint8_t)(bit << (7 - k % 8));
	}
	if (w.len != (p + n + 8 + 7) / 8 || memcmp(out, want, w.len)) {
		return false;
	}
	r = xtce_pk_reader_init(out, w.len, &err);
	r.pos = p;
	if (xtce_pk_read_ordered64(&r, n, lsb, order, list, "f", &got))
		return false;
	return got == v && r.pos == p + n;
}

/** Checks every bit and byte order XTCE allows, for sizes 1 to 64 at
 * every start within two bytes: big endian and most significant bit
 * first at any size; the other orders, and a byte order list, for whole
 * bytes or a byte or less.
 *
 * @return  How many cases failed. */
static int run_orders(void) {
	static const uint8_t lists[8][8] = {
		{0}, {0}, {0, 1}, {1, 2, 0}, {2, 3, 0, 1}, {4, 0, 3, 1, 2},
		{5, 4, 0, 1, 3, 2}, {6, 0, 5, 1, 4, 2, 3}};
	static const uint8_t list8[8] = {7, 0, 6, 1, 5, 2, 4, 3};
	uint64_t seed = 0x9e3779b97f4a7c15u;
	unsigned n, p, bad = 0;
	for (n = 1; n <= 64; ++n) {
		bool whole = n % 8 == 0, small = n <= 8;
		for (p = 0; p < 16; ++p) {
			int o;
			seed = seed * 6364136223846793005u +
			       1442695040888963407u;
			for (o = 0; o < 4; ++o) {
				bool lsb = o & 1;
				int order = o & 2 ? XTCE_PK_LITTLE
						  : XTCE_PK_BIG;
				if (!(whole || small) && o) continue;
				if (!order_case(seed, n, p, lsb, order,
						NULL)) {
					fprintf(stderr,
						"orders: %u bits at %u, lsb "
						"%d, order %d\n",
						n, p, lsb, order);
					++bad;
				}
			}
			if (whole && n > 8 &&
			    (!order_case(seed, n, p, false, XTCE_PK_LIST,
					 n == 64 ? list8 : lists[n / 8]) ||
			     !order_case(seed, n, p, true, XTCE_PK_LIST,
					 n == 64 ? list8 : lists[n / 8]))) {
				fprintf(stderr, "orders: %u bits at %u, a "
					"list\n", n, p);
				++bad;
			}
		}
	}
	return (int)bad;
}

/** Checks the runtime's four ways of rounding a value to an integer,
 * which --resolve-open calibrated-rounding chooses among: half away from zero;
 * half up; towards zero, as a Java or C cast does; and half to even, IEEE
 * 754's default. Under each, a value that rounds below 0 is out of range for
 * an unsigned integer, decoded or encoded, and one that rounds to 0 is 0. */
static void test_rounding(void) {
	double v = 0;
	uint64_t raw = 0;
	CHECK(xtce_pk_rounded(2.5, XTCE_PK_ROUND_HALF_AWAY) == 3);
	CHECK(xtce_pk_rounded(-2.5, XTCE_PK_ROUND_HALF_AWAY) == -3);
	CHECK(xtce_pk_rounded(-0.5, XTCE_PK_ROUND_HALF_AWAY) == -1);
	CHECK(xtce_pk_rounded(2.5, XTCE_PK_ROUND_HALF_UP) == 3);
	CHECK(xtce_pk_rounded(-2.5, XTCE_PK_ROUND_HALF_UP) == -2);
	CHECK(xtce_pk_rounded(-0.5, XTCE_PK_ROUND_HALF_UP) == 0);
	CHECK(xtce_pk_rounded(0.5, XTCE_PK_ROUND_HALF_UP) == 1);
	CHECK(xtce_pk_rounded(-3.7, XTCE_PK_ROUND_HALF_UP) == -4);
	CHECK(xtce_pk_rounded(2.7, XTCE_PK_ROUND_TRUNC) == 2);
	CHECK(xtce_pk_rounded(-2.7, XTCE_PK_ROUND_TRUNC) == -2);
	CHECK(xtce_pk_rounded(-0.5, XTCE_PK_ROUND_TRUNC) == 0);
	CHECK(xtce_pk_rounded(2.5, XTCE_PK_ROUND_HALF_EVEN) == 2);
	CHECK(xtce_pk_rounded(3.5, XTCE_PK_ROUND_HALF_EVEN) == 4);
	CHECK(xtce_pk_rounded(-2.5, XTCE_PK_ROUND_HALF_EVEN) == -2);
	CHECK(xtce_pk_rounded(2.7, XTCE_PK_ROUND_HALF_EVEN) == 3);
	/* A calibrated value of an unsigned type that rounds below 0: out
	 * of range half up too, never 0; 0 where it rounds to 0. */
	CHECK(xtce_pk_round_to_int(-3.5, 0, 256, XTCE_PK_ROUND_HALF_UP, "x",
				   &err, &v) == XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_round_to_int(-0.6, 0, 256, XTCE_PK_ROUND_HALF_UP, "x",
				   &err, &v) == XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_round_to_int(-0.3, 0, 256, XTCE_PK_ROUND_HALF_UP, "x",
				   &err, &v) == 0 &&
	      v == 0);
	CHECK(xtce_pk_round_to_int(-3.7, 0, 256, XTCE_PK_ROUND_HALF_AWAY,
				   "x", &err, &v) != 0);
	CHECK(xtce_pk_round_to_int(-2.5, -128, 128, XTCE_PK_ROUND_HALF_UP,
				   "x", &err, &v) == 0 &&
	      v == -2);
	/* Into an unsigned encoding: out of range half up too, never 0,
	 * where it rounds below 0; 0 where it rounds to 0. */
	CHECK(xtce_pk_double_to_int(-3.7, 8, XTCE_PK_UNSIGNED,
				    XTCE_PK_ROUND_HALF_UP, "x", &err,
				    &raw) == XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_double_to_int(-0.6, 16, XTCE_PK_UNSIGNED,
				    XTCE_PK_ROUND_HALF_UP, "x", &err,
				    &raw) == XTCE_PK_OUT_OF_RANGE);
	CHECK(xtce_pk_double_to_int(-0.3, 16, XTCE_PK_UNSIGNED,
				    XTCE_PK_ROUND_HALF_UP, "x", &err,
				    &raw) == 0 &&
	      raw == 0);
	CHECK(xtce_pk_double_to_int(-3.7, 8, XTCE_PK_UNSIGNED,
				    XTCE_PK_ROUND_TRUNC, "x", &err,
				    &raw) != 0);
	CHECK(xtce_pk_double_to_int(2.5, 8, XTCE_PK_UNSIGNED,
				    XTCE_PK_ROUND_TRUNC, "x", &err,
				    &raw) == 0 &&
	      raw == 2);
}

/** Checks alarms of members and elements: their indices, as XTCE
 * numbers them, and their names, made only when shown. */
static void test_member_alarms(void) {
	static const unsigned sizes[] = {2, 3}, starts[] = {1, 0};
	static const unsigned varying[] = {0}, from5[] = {5};
	/* MaGrid[2][1] and MaProbes[0].Gain1 over 100; one record. */
	static const uint8_t packet[] = {
		0x0a, 0xa8, 0xc0, 0x2a, 0x00, 0x12, 0x00, 0x40, 0x00,
		0x00, 0x00, 0x0a, 0x01, 0x02, 0x03, 0x04, 0x96, 0x06,
		0x01, 0x01, 0x3c, 0x01, 0x65, 0x00, 0x00};
	static demo_MemberAlarmed p;
	xtce_pk_alarm a[demo_MemberAlarmed_ALARMS];
	unsigned ix[2];
	char name[32];
	size_t n, k;
	int found = 0;

	xtce_pk_alarm_index(4, 6, sizes, starts, ix, 2);
	CHECK(ix[0] == 2 && ix[1] == 1);
	xtce_pk_alarm_index(3, 4, varying, from5, ix, 1);
	CHECK(ix[0] == 8);
	CHECK(demo_MemberAlarmed_decode(&p, packet, sizeof packet, &err)
	      == 0);
	n = 0;
	CHECK(demo_MemberAlarmed_alarms(&p, a, &n, &err) == XTCE_PK_OK);
	/* Two members, six of the grid, one record, four gains. */
	CHECK(n == 13);
	for (k = 0; k < n; k++) {
		size_t w = xtce_pk_alarm_text(&a[k], name, sizeof name);
		if (w < sizeof name && strcmp(name, "ma_grid[2][1]") == 0) {
			CHECK(a[k].rank == 2 && a[k].index[0] == 2);
			CHECK(a[k].level == XTCE_PK_WARNING);
			found++;
		}
		if (w < sizeof name
		    && strcmp(name, "ma_recs[0].temp") == 0) {
			CHECK(strcmp(a[k].pattern, "ma_recs[].temp") == 0);
			CHECK(a[k].level == XTCE_PK_WARNING);
			found++;
		}
	}
	CHECK(found == 2);
	/* Like snprintf, it gives the whole length when cut short. */
	CHECK(xtce_pk_alarm_text(&a[2], name, 4) == strlen("ma_grid[1][0]")
	      && strcmp(name, "ma_") == 0);
}

/** Checks comparisons with useCalibratedValue false, which read raw
 * values: RawChosen's raw RawCount 7, and RawFlagOne, included when
 * RawFlag's raw value is 1. */
static void test_raw_comparisons(void) {
	static const uint8_t packet[] = {
		0x0a, 0xb2, 0xc0, 0x2a, 0x00, 0x14, 0x07, 0x40, 0x40,
		0x00, 0x00, 0x00, 0x75, 0x70, 0x75, 0x70, 0x01, 0x05,
		0x14, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08};
	static demo_RawChosen p, e;

	CHECK(demo_RawChosen_decode(&p, packet, sizeof packet, &err) == 0);
	/* Raw RawCount 7 is 24 calibrated; raw RawLevel 64 is 12. */
	CHECK(p.raw_count == 24 && p.raw_level == 12.0);
	CHECK(p.raw_seven == 8);
	CHECK(strcmp(ENCODE(demo_RawChosen, &p), "Ok") == 0);
	CHECK(len == sizeof packet && memcmp(buf, packet, len) == 0);
	/* Calibrated 26 is raw 8, which the criterion refuses once the
	 * values are written. */
	e = p;
	e.raw_count = 26;
	CHECK(strcmp(ENCODE(demo_RawChosen, &e), "Mismatch") == 0);
	/* RawFlag true is written as raw 1, which includes RawFlagOne. */
	e = p;
	e.has_raw_flag_one = false;
	CHECK(strcmp(ENCODE(demo_RawChosen, &e), "Missing") == 0);
}

/** Reads a packet of A at bit 0, B at bit 16 and C at bit 8, in that
 * order, checking unused bits.
 *
 * @param data  The packet's three bytes.
 * @return      What the last read or check returned. */
static int read_placed(const uint8_t data[3]) {
	xtce_pk_error e;
	xtce_pk_reader r = xtce_pk_reader_init(data, 3, &e);
	uint64_t v;
	size_t used;
	int rc;

	xtce_pk_read_set_check_unused(&r, true);
	if ((rc = xtce_pk_read_be(&r, 8, "A", &v)) != 0 ||
	    (rc = xtce_pk_read_seek(&r, 0, 16, "B")) != 0 ||
	    (rc = xtce_pk_read_be(&r, 8, "B", &v)) != 0 ||
	    (rc = xtce_pk_read_seek(&r, 0, 8, "C")) != 0 ||
	    (rc = xtce_pk_read_be(&r, 8, "C", &v)) != 0)
		return rc;
	return xtce_pk_read_used_checked(&r, "P", &used);
}

/** Checks that bits a location skips over, which a later entry placed
 * back over them occupies, aren't taken as unused (undefined 6): only
 * bits no entry occupies once the packet is read are. */
static void test_gap_filled_later(void) {
	static const uint8_t data[3] = {0x11, 0x22, 0x33};
	xtce_pk_error e;
	xtce_pk_reader r = xtce_pk_reader_init(data, 3, &e);
	uint64_t v;
	size_t used;

	CHECK(read_placed(data) == 0);
	/* A gap no entry fills is still checked: A, then B at bit 16. */
	xtce_pk_read_set_check_unused(&r, true);
	CHECK(xtce_pk_read_be(&r, 8, "A", &v) == 0);
	CHECK(xtce_pk_read_seek(&r, 0, 16, "B") == 0);
	CHECK(xtce_pk_read_be(&r, 8, "B", &v) == 0);
	CHECK(xtce_pk_read_used_checked(&r, "P", &used) == XTCE_PK_UNUSED);
}

/** Reads a 12-bit value that fills bytes from their least significant
 * bit, as --resolve-open partial-byte-order:lsb-first-fill lays it out,
 * checking the bits after it.
 *
 * @param data  The packet's two bytes.
 * @param fill  Whether to check them as the layout leaves them.
 * @return      What the check returned. */
static int read_filled(const uint8_t data[2], bool fill) {
	xtce_pk_error e;
	xtce_pk_reader r = xtce_pk_reader_init(data, 2, &e);
	uint64_t v;
	size_t used;

	xtce_pk_read_set_check_unused(&r, true);
	CHECK(xtce_pk_read_le_yamcs(&r, 12, "V", &v) == 0);
	CHECK(v == 0xabc);
	if (fill)
		return xtce_pk_read_used_checked_fill(&r, "P", &used);
	return xtce_pk_read_used_checked(&r, "P", &used);
}

/** Checks that the bits after a value that fills bytes from their least
 * significant bit are its last byte's most significant ones: 0xABC is
 * BC 0A, whose four unused bits are the 0 of 0A. */
static void test_unused_after_fill(void) {
	static const uint8_t good[2] = {0xbc, 0x0a};
	static const uint8_t bad[2] = {0xbc, 0x1a};

	CHECK(read_filled(good, true) == 0);
	CHECK(read_filled(bad, true) == XTCE_PK_UNUSED);
	/* Checked most significant bit first, the value's own bits fail. */
	CHECK(read_filled(good, false) == XTCE_PK_UNUSED);
}

/** Checks checksum fields with an include condition: GatedSum, GatedCheck
 * and GatedCrc, there only when GuardOn is true, and GatedCheck only when
 * GatedData isn't 0 too. An absent one is neither computed nor checked; a
 * present one that doesn't match fails. */
static void test_gated_checksums(void) {
	static const uint8_t all[] = {
		0x0a, 0xa9, 0xc0, 0x2a, 0x00, 0x08, 0x01, 0x12, 0x34, 0x47,
		0x05, 0x1b, 0x77, 0xa2, 0xd0};
	static const uint8_t none[] = {
		0x0a, 0xa9, 0xc0, 0x2a, 0x00, 0x03, 0x00, 0x12, 0x34, 0x77};
	static const uint8_t no_check[] = {
		0x0a, 0xa9, 0xc0, 0x2a, 0x00, 0x07, 0x01, 0x12, 0x34, 0x47,
		0x00, 0x77, 0x72, 0x8e};
	static const struct {
		size_t at;
		const char* field;
	} bad[] = {{9, "GatedSum"}, {11, "GatedCheck"}, {14, "GatedCrc"}};
	uint8_t flipped[sizeof all];
	demo_Gated p, back;
	size_t k;

	demo_Gated_init(&p);
	p.sec_hdr_flag = true;
	p.seq_flags = demo_SeqFlagsType_UNSEGMENTED;
	p.seq_count = 42;
	p.packet_length = 8;
	p.guard_on = true;
	p.block_data = 0x1234;
	p.has_gated_data = true;
	p.gated_data = 5;
	p.guard_end = 0x77;
	CHECK(strcmp(ENCODE(demo_Gated, &p), "Ok") == 0 && len == sizeof all
	      && memcmp(buf, all, len) == 0);
	CHECK(demo_Gated_decode(&back, all, sizeof all, &err) == 0
	      && back.has_gated_data && back.gated_data == 5);
	p.packet_length = 7;
	p.gated_data = 0;
	CHECK(strcmp(ENCODE(demo_Gated, &p), "Ok") == 0
	      && len == sizeof no_check
	      && memcmp(buf, no_check, len) == 0);
	CHECK(demo_Gated_decode(&back, no_check, sizeof no_check, &err)
	      == 0 && back.gated_data == 0);
	p.packet_length = 3;
	p.guard_on = false;
	p.has_gated_data = false;
	CHECK(strcmp(ENCODE(demo_Gated, &p), "Ok") == 0 && len == sizeof none
	      && memcmp(buf, none, len) == 0);
	CHECK(demo_Gated_decode(&back, none, sizeof none, &err) == 0
	      && !back.guard_on && !back.has_gated_data);
	for (k = 0; k < sizeof bad / sizeof bad[0]; k++) {
		memcpy(flipped, all, sizeof all);
		flipped[bad[k].at] ^= 1;
		CHECK(strcmp(xtce_pk_error_kind(demo_Gated_decode(&back,
				flipped, sizeof flipped, &err)),
			     "BadChecksum") == 0
		      && strcmp(err.field, bad[k].field) == 0);
	}
}

/** Counts the frames a stream gives.
 *
 * @param ctx    The count, an int.
 * @param frame  The frame's bytes, unused.
 * @param len    How many there are, unused. */
static void count_frame(void* ctx, const uint8_t* frame, size_t len) {
	(void)frame;
	(void)len;
	++*(int*)ctx;
}

/** Checks that a generated stream's synchronizer gives its status: three
 * Downlink frames lock it, the first marker being found in Search and
 * Verify needing two more (verifyToLockGoodFrames is 2; Q-frames-1), and
 * the next one's sync marker, with the byte after it that its 1-bit
 * aperture reaches, gives the third, whose marker locked it, under
 * frames-given:from-locking-frame (the first two, found in Search and
 * Verify, aren't given); three frames' worth of zeros, with no markers,
 * send it through Check back to Search, where AutoInvert
 * (badFramesToAutoInvert is 3) inverts it. */
static void test_stream_status(void) {
	static demo_DownlinkStream dl;
	uint8_t lock[53] = {0}, loss[48] = {0};
	static const uint8_t marker[4] = {0x1a, 0xcf, 0xfc, 0x1d};
	xtce_pk_sync_status st;
	int frames = 0;

	memcpy(lock, marker, 4);
	memset(lock + 4, 0x11, 12);
	memcpy(lock + 16, marker, 4);
	memset(lock + 20, 0x22, 12);
	memcpy(lock + 32, marker, 4);
	memset(lock + 36, 0x33, 12);
	memcpy(lock + 48, marker, 4);
	demo_DownlinkStream_init(&dl);
	st = xtce_pk_frame_sync_status(&dl.sync);
	CHECK(st.state == XTCE_PK_SEARCH && st.entered[XTCE_PK_LOCK] == 0);
	CHECK(demo_DownlinkStream_push(&dl, lock, sizeof lock, count_frame,
				       &frames, NULL) == XTCE_PK_OK);
	CHECK(frames == 1);
	st = xtce_pk_frame_sync_status(&dl.sync);
	CHECK(st.state == XTCE_PK_LOCK && st.entered[XTCE_PK_VERIFY] == 1
	      && st.entered[XTCE_PK_LOCK] == 1
	      && st.entered[XTCE_PK_CHECK] == 0);
	CHECK(demo_DownlinkStream_push(&dl, loss, sizeof loss, count_frame,
				       &frames, NULL) == XTCE_PK_OK);
	st = xtce_pk_frame_sync_status(&dl.sync);
	CHECK(st.state == XTCE_PK_SEARCH && st.entered[XTCE_PK_SEARCH] == 1
	      && st.entered[XTCE_PK_CHECK] == 1 && st.inverted);
}

/** The demo's Descramble: XORs each byte with 0x55.
 *
 * @param ctx      Unused.
 * @param data     The bytes to descramble.
 * @param len      How many there are.
 * @param out      Called with the descrambled bytes.
 * @param out_ctx  What `out` is given first.
 * @return         True: it can always descramble. */
static bool descramble(void* ctx, const uint8_t* data, size_t len,
		       void (*out)(void*, const uint8_t*, size_t),
		       void* out_ctx) {
	uint8_t buf[64];
	(void)ctx;
	while (len) {
		size_t n = len < sizeof buf ? len : sizeof buf, i;
		for (i = 0; i < n; ++i) buf[i] = (uint8_t)(data[i] ^ 0x55);
		out(out_ctx, buf, n);
		data += n;
		len -= n;
	}
	return true;
}

/** The demo's Invert: the bit's complement.
 *
 * @param bit  The bit.
 * @param out  Where its complement goes.
 * @return     True. */
static bool invert_ok(uint8_t bit, uint8_t* out) {
	*out = (uint8_t)(bit ^ 1);
	return true;
}

/** An Invert that can't say what a bit is once inverted.
 *
 * @param bit  Unused.
 * @param out  Left alone.
 * @return     False. */
static bool invert_fails(uint8_t bit, uint8_t* out) {
	(void)bit;
	(void)out;
	return false;
}

/** An Invert that answers 2, which is no bit.
 *
 * @param bit  Unused.
 * @param out  Where 2 goes.
 * @return     True. */
static bool invert_two(uint8_t bit, uint8_t* out) {
	(void)bit;
	*out = 2;
	return true;
}

/** Pushes the demo's scrambled, inverted Clear frames into a generated
 * Clear stream, and into one fed through Nested, with an Invert.
 *
 * @param inv     The Invert.
 * @param code    The code each push must give.
 * @param frames  Where the frames Clear finds are counted.
 * @param err     Where Clear's error goes.
 * @param nerr    Where Nested's error goes. */
static void push_clear(bool (*inv)(uint8_t, uint8_t*), int code,
		       int* frames, xtce_pk_error* err, xtce_pk_error* nerr) {
	static const uint8_t data[] = {
		0x69, 0x0f, 0x3c, 0xf0, 0x7e, 0xe0, 0xf2, 0x95,
		0x69, 0x0f, 0x3c, 0xf0, 0xba, 0xaa, 0x05, 0x65,
		0x69, 0x0f, 0x3c, 0xf0, 0xf6, 0x49, 0x6c, 0x55,
		0x69, 0x0f, 0x3c, 0xf0, 0x19, 0x7f, 0x0a, 0x2b,
		0x69, 0x0f, 0x3c, 0xf0, 0xe2, 0xbf, 0x31, 0x9f,
		0x69, 0x0f, 0x3c, 0xf0, 0x83, 0x58, 0x3e, 0xcc};
	static demo_ClearStream clear;
	static demo_NestedStream nested;
	int none = 0;

	demo_ClearStream_init(&clear, descramble, NULL, inv);
	CHECK(demo_ClearStream_push(&clear, data, sizeof data, count_frame,
				    frames, err) == code);
	demo_NestedStream_init(&nested, descramble, NULL, inv);
	CHECK(demo_NestedStream_push(&nested, data, sizeof data, count_frame,
				     &none, nerr) == code);
}

/** Checks that a generated stream whose InvertAlgorithm can't answer, or
 * answers neither 0 nor 1, stops with an error naming the stream and
 * the algorithm, through a stream it feeds too, rather than going on
 * with the bit's complement. */
static void test_invert_failure(void) {
	xtce_pk_error err, nerr;
	char msg[512];
	int frames = 0;

	push_clear(invert_ok, XTCE_PK_OK, &frames, &err, &nerr);
	CHECK(frames > 0);
	push_clear(invert_fails, XTCE_PK_INVERT_FAILED, &frames, &err, &nerr);
	xtce_pk_error_message(&err, msg, sizeof msg);
	CHECK(strstr(msg, "/Demo/Clear") != NULL
	      && strstr(msg, "InvertAlgorithm Invert") != NULL);
	CHECK(nerr.code == XTCE_PK_INVERT_FAILED);
	xtce_pk_error_message(&nerr, msg, sizeof msg);
	CHECK(strstr(msg, "/Demo/Clear") != NULL);
	push_clear(invert_two, XTCE_PK_INVERT_ANSWER, &frames, &err, &nerr);
	xtce_pk_error_message(&err, msg, sizeof msg);
	CHECK(err.word == 2 && strstr(msg, "answered 2") != NULL);
}

/** Runs the tests.
 *
 * @return  EXIT_SUCCESS if every check passes, else EXIT_FAILURE. */
int main(void) {
	demo_Housekeeping hk, hk2;
	demo_ScienceHousekeeping sci;
	demo_CCSDSPacketKind kind;
	demo_Thermal thermal;
	demo_Event ev, bad, back, timed, untimed;
	demo_Reboot cmd;
	demo_CCSDSCommandKind cmd_kind;
	demo_SetMode set;
	size_t full_len;
	char hex[128];
	xtce_pk_text t;
	int i;

	/* Decoding fills these; zero them so the compiler sees them set. */
	test_rounding();
	test_member_alarms();
	test_raw_comparisons();
	test_gated_checksums();
	test_gap_filled_later();
	test_unused_after_fill();
	test_stream_status();
	test_invert_failure();
	demo_CCSDSPacketKind_init(&kind);
	demo_CCSDSCommandKind_init(&cmd_kind);
	demo_Housekeeping_init(&hk2);
	demo_Event_init(&back);

	/* Constants inherited from restriction criteria are written. */
	hk = housekeeping();
	CHECK(strcmp(ENCODE(demo_Housekeeping, &hk), "Ok") == 0);
	CHECK(len == demo_Housekeeping_MAX_BYTES);
	CHECK(buf[0] == 0x08 && buf[1] == 0x64);
	CHECK(demo_CCSDSPacketKind_decode(&kind, buf, len, &err) == 0);
	CHECK(kind.tag == demo_CCSDSPacketKind_Housekeeping_tag);
	CHECK(fabs(kind.u.Housekeeping.temperature - 25.0) < 0.5);
	CHECK(kind.u.Housekeeping.trim == -3);

	/* Dispatch to a derived container. */
	demo_ScienceHousekeeping_init(&sci);
	sci.temperature = 20.0;
	sci.science_count = UINT64_MAX;
	CHECK(strcmp(ENCODE(demo_ScienceHousekeeping, &sci), "Ok") == 0);
	CHECK(demo_CCSDSPacketKind_decode(&kind, buf, len, &err) == 0);
	CHECK(kind.tag == demo_CCSDSPacketKind_ScienceHousekeeping_tag);
	/* Its base container's entries end before the packet does:
	 * decoding ignores the bytes after them, and PacketLength, an
	 * ordinary field. */
	CHECK(demo_Housekeeping_decode(&hk2, buf, len, &err) == 0 &&
	      hk2.seq_count == sci.seq_count);

	/* Encoding errors. */
	sci.temperature = 45.0;
	CHECK(strcmp(ENCODE(demo_ScienceHousekeeping, &sci), "Mismatch") == 0);
	hk = housekeeping();
	hk.seq_count = 1 << 14;
	CHECK(strcmp(ENCODE(demo_Housekeeping, &hk), "OutOfRange") == 0);
	hk = housekeeping();
	hk.temperature = 150.0;
	CHECK(strcmp(ENCODE(demo_Housekeeping, &hk), "Calibration") == 0);
	hk = housekeeping();
	hk.offset = -2048;
	CHECK(strcmp(ENCODE(demo_Housekeeping, &hk), "OutOfRange") == 0);
	demo_Thermal_init(&thermal);
	CHECK(strcmp(ENCODE(demo_Thermal, &thermal), "NotInvertible") == 0);
	hk = housekeeping();
	CHECK(demo_Housekeeping_encode(&hk, buf, 3, &len, &err) ==
	      XTCE_PK_NO_SPACE);

	/* Strings and binary. */
	demo_Event_init(&ev);
	SET_STR(ev.origin, "ORBIT");
	SET_STR(ev.message, "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");
	SET_STR(ev.source, "abc");
	ev.data_.data[0] = 1;
	ev.data_.data[1] = 2;
	ev.data_.data[2] = 3;
	ev.data_.data[3] = 4;
	CHECK(strcmp(ENCODE(demo_Event, &ev), "Ok") == 0);
	CHECK(demo_Event_decode(&back, buf, len, &err) == 0 &&
	      same_event(&back, &ev));
	bad = ev;
	bad.message.len = 33; /* more than the field holds */
	CHECK(strcmp(ENCODE(demo_Event, &bad), "TooLong") == 0);
	bad = ev;
	SET_STR(bad.origin, "NINE BYT");
	bad.origin.data[8] = 'E';
	bad.origin.len = 9;
	CHECK(strcmp(ENCODE(demo_Event, &bad), "TooLong") == 0);
	bad = ev;
	SET_STR(bad.origin, "a\0b");
	CHECK(strcmp(ENCODE(demo_Event, &bad), "InvalidString") == 0);
	bad = ev;
	SET_STR(bad.origin, "\xff");
	CHECK(strcmp(ENCODE(demo_Event, &bad), "InvalidString") == 0);

	/* Each argument starts with its initialValue, else its type's. */
	{
		static demo_Preset pre;
		demo_Preset_init(&pre);
		CHECK(pre.preset_count == 5 && pre.preset_own == 6 &&
		      pre.preset_level == 2.5 && pre.preset_mode == 1 &&
		      pre.preset_flag && pre.preset_pair.first == 9 &&
		      pre.preset_pair.second == 7 &&
		      pre.preset_pair_own.first == 9 &&
		      pre.preset_pair_own.second == 4);
		CHECK(pre.preset_list.len == 3 &&
		      pre.preset_list.data[0] == 1 &&
		      pre.preset_list.data[1] == 2 &&
		      pre.preset_list.data[2] == 3);
		/* A fixed-size array whose elements have starting values
		 * starts full. */
		CHECK(pre.preset_fill.len == 2 &&
		      pre.preset_fill.data[0].first == 9 &&
		      pre.preset_fill.data[0].second == 7 &&
		      pre.preset_fill.data[1].first == 9 &&
		      pre.preset_fill.data[1].second == 7);
		CHECK(pre.preset_name.len == 4 &&
		      memcmp(pre.preset_name.data, "ab\tc", 4) == 0);
		CHECK(memcmp(pre.preset_tag.data, "\x00\xbe\xef", 3) == 0);
		CHECK(strcmp(ENCODE(demo_Preset, &pre), "Ok") == 0);
		t = xtce_pk_text_init(hex, sizeof hex);
		xtce_pk_text_bytes(&t, buf + 7, len - 7);
		CHECK(strcmp(hex, "0x050640200000010004616209630100beef0907"
				  "090401020309070907") == 0);
	}

	/* One whose elements have no starting values starts empty. */
	{
		static demo_Samples sam;
		demo_Samples_init(&sam);
		CHECK(sam.valid.len == 0);
	}

	/* Commands. */
	demo_Reboot_init(&cmd);
	cmd.seq_count = 6;
	cmd.packet_length = 10;
	cmd.delay = 30.0;
	cmd.force = true;
	SET_STR(cmd.reason, "maint");
	CHECK(strcmp(ENCODE(demo_Reboot, &cmd), "Ok") == 0);
	t = xtce_pk_text_init(hex, sizeof hex);
	xtce_pk_text_bytes(&t, buf, len);
	CHECK(strcmp(hex, "0x112cc006000a02012c0100056d61696e74") == 0);
	CHECK(demo_CCSDSCommandKind_decode(&cmd_kind, buf, len, &err) == 0);
	CHECK(cmd_kind.tag == demo_CCSDSCommandKind_Reboot_tag);
	CHECK(cmd_kind.u.Reboot.force && cmd_kind.u.Reboot.reason.len == 5);

	/* The packet length is an ordinary field: encoding writes what the
	 * program sets, and decoding gives what the packet holds without
	 * checking it against the packet's size. */
	{
		uint8_t pk[sizeof buf + 2];
		demo_Reboot r2;
		demo_Reboot_init(&r2);
		r2.packet_length = 1234;
		SET_STR(r2.reason, "maint");
		CHECK(strcmp(ENCODE(demo_Reboot, &r2), "Ok") == 0);
		CHECK(len == 17 && buf[4] == 0x04 && buf[5] == 0xd2);
		/* Bytes after the packet's entries are ignored. */
		memcpy(pk, buf, len);
		pk[len] = pk[len + 1] = 0xee;
		CHECK(demo_Reboot_decode(&r2, pk, len + 2, &err) == 0 &&
		      r2.reason.len == 5 && r2.packet_length == 1234);
		/* Data that ends inside the entries is too short. */
		CHECK(demo_Reboot_decode(&r2, pk, len - 2, &err) ==
		      XTCE_PK_TRUNCATED);
	}

	/* A mode no label lists is refused, as --resolve-open
	 * unlisted-enum:runtime-error, the default, asks. */
	demo_SetMode_init(&set);
	set.mode = 9;
	CHECK(demo_ModeArgType_label(set.mode) == NULL);
	CHECK(strcmp(ENCODE(demo_SetMode, &set), "InvalidValue") == 0);

	/* An IndirectParameterRefEntry: DwellSel chooses DwellTemp, which
	 * is written; a value given for DwellVolt, which it didn't choose,
	 * would be lost, which --resolve-open excluded-value:runtime-error,
	 * the default, refuses (undefined 97). */
	{
		demo_Dwell d, d2;
		demo_Dwell_init(&d);
		d.dwell_sel = demo_DwellSelType_DWELL_TEMP;
		d.has_dwell_temp = true;
		d.dwell_temp = -5;
		d.dwell_alias_sel = demo_DwellAliasSelType_V1;
		d.has_dwell_volt2 = true;
		d.dwell_volt2 = 3;
		d.dwell_end = 9;
		CHECK(strcmp(ENCODE(demo_Dwell, &d), "Ok") == 0);
		CHECK(demo_Dwell_decode(&d2, buf, len, &err) == 0 &&
		      d2.has_dwell_temp && d2.dwell_temp == -5 &&
		      !d2.has_dwell_volt);
		d.has_dwell_volt = true;
		d.dwell_volt = 7;
		CHECK(strcmp(ENCODE(demo_Dwell, &d), "Excluded") == 0);
		CHECK(err.field && strcmp(err.field, "DwellVolt") == 0);
		CHECK(err.detail &&
		      strstr(err.detail, "chose parameter /Demo/DwellTemp")
		      != NULL);
		d.has_dwell_volt = false;
		d.has_dwell_temp2 = true;
		CHECK(strcmp(ENCODE(demo_Dwell, &d), "Excluded") == 0);
		CHECK(err.field && strcmp(err.field, "DwellTemp") == 0);
	}

	/* Include conditions. */
	demo_Event_init(&timed);
	timed.sec_hdr_flag = true;
	timed.has_coarse_time = true;
	timed.coarse_time = 1.6e9;
	timed.has_fine_time = true;
	timed.fine_time = 0.5;
	CHECK(strcmp(ENCODE(demo_Event, &timed), "Ok") == 0);
	full_len = len;
	CHECK(demo_Event_decode(&back, buf, len, &err) == 0 &&
	      back.has_fine_time && back.fine_time == 0.5);
	untimed = timed;
	untimed.sec_hdr_flag = false;
	/* The time stamp given would be lost: refused, as --resolve-open
	 * excluded-value:runtime-error, the default, asks (undefined 97). */
	CHECK(strcmp(ENCODE(demo_Event, &untimed), "Excluded") == 0);
	CHECK(err.code == XTCE_PK_EXCLUDED);
	CHECK(err.field && strcmp(err.field, "CoarseTime") == 0);
	CHECK(err.detail &&
	      strcmp(err.detail, "its include condition "
		     "/Demo/SecHdrFlag == true doesn't hold") == 0);
	{
		char msg[512];
		xtce_pk_error_message(&err, msg, sizeof msg);
		CHECK(strstr(msg, "excluded-value:ignore") != NULL);
	}
	/* The examples' error text, given a buffer too small for the
	 * message: it says so and gives the whole message's length, as
	 * xtce_pk_error_message does (examples/error-text.h). */
	{
		char whole[512], small[48], tiny[8], one[1];
		int need = example_error_text(&err, whole, sizeof whole);
		char want[64];

		CHECK(need > 0 && (size_t)need < sizeof whole);
		CHECK(strlen(whole) == (size_t)need);
		CHECK(example_error_text(&err, small, sizeof small) == need);
		snprintf(want, sizeof want, "[cut short: %d characters in all]",
			 need);
		CHECK(strlen(small) == sizeof small - 1);
		CHECK(strstr(small, want) != NULL);
		/* What is left of the message still starts it. */
		CHECK(strncmp(small, whole, 8) == 0);
		/* A buffer too small for the note holds its beginning. */
		CHECK(example_error_text(&err, tiny, sizeof tiny) == need);
		CHECK(strlen(tiny) == sizeof tiny - 1 &&
		      strncmp(tiny, "...[cut", 7) == 0);
		CHECK(example_error_text(&err, one, sizeof one) == need);
		CHECK(one[0] == '\0');
	}
	untimed.has_coarse_time = false;
	CHECK(strcmp(ENCODE(demo_Event, &untimed), "Excluded") == 0);
	CHECK(err.field && strcmp(err.field, "FineTime") == 0);
	untimed.has_fine_time = false;
	CHECK(strcmp(ENCODE(demo_Event, &untimed), "Ok") == 0);
	CHECK(len + 6 == full_len);
	CHECK(demo_Event_decode(&back, buf, len, &err) == 0 &&
	      !back.has_coarse_time);
	timed.has_fine_time = false;
	CHECK(strcmp(ENCODE(demo_Event, &timed), "Missing") == 0);
	CHECK(err.field && strcmp(err.field, "FineTime") == 0);

	/* Arrays, repeated entries and sizes from other fields. */
	{
		demo_Samples s, s2;
		static const uint8_t hello[] = {
			0x08, 0xfa, 0xc0, 0x2a, 0x00, 0x13, 0x03, 0x00, 0x01,
			0xff, 0xfe, 0x7f, 0xff, 0x12, 0x34, 0x56, 0x8a, 0x0a,
			0xd0, 0xca, 0xd8, 0xd8, 0xde, 0x05, 0xbd, 0x5a,
		};
		size_t i;
		char msg[128];
		demo_Samples_init(&s);
		s.sec_hdr_flag = true;
		s.readings.len = 2;
		s.readings.data[0] = -1;
		s.readings.data[1] = 7;
		s.has_grid = true;
		s.grid.len = 6;
		for (i = 0; i < 6; ++i) s.grid.data[i] = (uint8_t)(i + 1);
		s.valid.len = 4;
		s.valid.data[0] = s.valid.data[3] = true;
		s.label_size = 4;
		SET_STR(s.label_, "abc");
		s.payload.len = 1;
		s.payload.data[0] = 0x5a;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "Ok") == 0);
		CHECK(demo_Samples_decode(&s2, buf, len, &err) == 0);
		CHECK(s2.readings.len == 2 && s2.readings.data[0] == -1 &&
		      s2.readings.data[1] == 7);
		CHECK(s2.has_grid && s2.grid.len == 6 && s2.grid.data[5] == 6);
		CHECK(s2.valid.len == 4 && s2.valid.data[0] &&
		      !s2.valid.data[1] && s2.valid.data[3]);
		CHECK(strcmp(s2.label_.data, "abc") == 0 &&
		      s2.payload.len == 1 && s2.payload.data[0] == 0x5a);
		/* SampleCount and PayloadSize come from the data, which must
		 * fit them. */
		CHECK(buf[6] == 2);
		s.readings.len = 3;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "Ok") == 0);
		CHECK(demo_Samples_decode(&s2, buf, len, &err) == 0 &&
		      s2.readings.len == 3);
		s.readings.len = 7; /* SampleCount's ValidRange allows 6 */
		CHECK(strcmp(ENCODE(demo_Samples, &s), "BadSize") == 0);
		xtce_pk_error_message(&err, msg, sizeof msg);
		CHECK(strcmp(msg, "invalid size or count for Readings") == 0);
		s.readings.len = 2;
		s.payload.len = 0;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "Ok") == 0);
		s.payload.len = 9; /* PayloadSize's ValidRange allows 8 */
		CHECK(strcmp(ENCODE(demo_Samples, &s), "BadSize") == 0);
		s.payload.len = 1;
		/* A count that the application sets must still match its data.
		 */
		s.valid.len = 1;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "BadSize") == 0);
		s.valid.len = 4;
		/* beyond its ValidRange, which bounds the label */
		s.label_size = 11;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "OutOfRange") == 0);
		s.label_size = 4;
		SET_STR(s.label_, "abcde");
		CHECK(strcmp(ENCODE(demo_Samples, &s), "TooLong") == 0);
		/* A label that fills its size leaves no room for its
		 * terminator, which must lie within it, under --resolve-open
		 * missing-terminator:runtime-error, the default; and a packet
		 * whose label holds none within its size is refused. */
		SET_STR(s.label_, "abcd");
		CHECK(strcmp(ENCODE(demo_Samples, &s), "TooLong") == 0);
		/* Its label is "hello" in a size of 5 bytes. */
		CHECK(demo_Samples_decode(&s2, hello, sizeof hello, &err) ==
		      XTCE_PK_UNTERMINATED);
		CHECK(strcmp(err.field, "Label") == 0);
		xtce_pk_error_message(&err, msg, sizeof msg);
		CHECK(strstr(msg, "termination character") != NULL);
		SET_STR(s.label_, "abc");
		s.has_grid = false;
		CHECK(strcmp(ENCODE(demo_Samples, &s), "Missing") == 0);
	}
	{
		demo_Upload up, up2;
		demo_Upload_init(&up);
		up.words.len = 3;
		up.words.data[0] = 1;
		up.words.data[2] = 3;
		up.gains.len = 2;
		up.gains.data[0] = 1.0;
		up.gains.data[1] = 2.5;
		up.tag_size = 4;
		SET_STR(up.tag, "ab");
		CHECK(strcmp(ENCODE(demo_Upload, &up), "Ok") == 0);
		CHECK(demo_Upload_decode(&up2, buf, len, &err) == 0);
		CHECK(up2.words.len == 3 && up2.words.data[2] == 3 &&
		      up2.gains.data[1] == 2.5);
		CHECK(strcmp(up2.tag.data, "ab") == 0);
		up.gains.len = 1;
		CHECK(strcmp(ENCODE(demo_Upload, &up), "BadSize") == 0);
	}

	/* Aggregates. */
	{
		demo_Targets t, t2;
		demo_Goto g, g2;
		demo_Targets_init(&t);
		t.sec_hdr_flag = true;
		t.start.x = 1;
		t.start.y = -1;
		t.targets.len = 1;
		t.targets.data[0].id_ = 3;
		t.targets.data[0].mode = demo_ModeType_SAFE;
		SET_STR(t.targets.data[0].name_, "a");
		t.targets.data[0].where_.x = 2;
		t.targets.data[0].where_.y = 3;
		t.targets.data[0].weight0 = 1;
		t.targets.data[0].weight1 = 2;
		t.has_home = true;
		t.home.x = 4;
		t.home.y = 5;
		CHECK(strcmp(ENCODE(demo_Targets, &t), "Ok") == 0);
		CHECK(demo_Targets_decode(&t2, buf, len, &err) == 0);
		CHECK(t2.start.y == -1 && t2.targets.len == 1 &&
		      t2.targets.data[0].where_.y == 3);
		CHECK(strcmp(t2.targets.data[0].name_.data, "a") == 0 &&
		      t2.targets.data[0].weight1 == 2);
		CHECK(t2.has_home && t2.home.x == 4);
		/* Members are checked like fields. */
		t.targets.data[0].id_ = 16;
		CHECK(strcmp(ENCODE(demo_Targets, &t), "OutOfRange") == 0);
		t.targets.data[0].id_ = 3;
		t.targets.data[0].weight1 = 16;
		CHECK(strcmp(ENCODE(demo_Targets, &t), "OutOfRange") == 0);
		t.targets.data[0].weight1 = 2;
		t.has_home = false;
		CHECK(strcmp(ENCODE(demo_Targets, &t), "Missing") == 0);

		demo_Goto_init(&g);
		g.waypoint.north = 1.5;
		g.waypoint.east = 2.0;
		g.waypoint.hold = true;
		CHECK(strcmp(ENCODE(demo_Goto, &g), "Ok") == 0);
		CHECK(demo_Goto_decode(&g2, buf, len, &err) == 0 &&
		      g2.waypoint.north == 1.5 && g2.waypoint.hold);
	}

	/* Calibrated integers and sizes from the packet length. */
	{
		static demo_Dump d, d2;
		static demo_Poke p, p2;
		static const uint8_t body[] = {0x7d, 0x0c, 7, 8};
		demo_Dump_init(&d);
		d.sec_hdr_flag = true;
		d.packet_length = 3;
		d.board_temp = 25;
		d.record_count = 2;
		d.records.len = 2;
		d.records.data[0] = 7;
		d.records.data[1] = 8;
		CHECK(strcmp(ENCODE(demo_Dump, &d), "Ok") == 0);
		/* Raw values: 25 = -100 + 125 and 2 = -4 + 12 / 2. */
		CHECK(len == 10 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Dump_decode(&d2, buf, len, &err) == 0);
		CHECK(d2.board_temp == 25 && d2.record_count == 2 &&
		      d2.records.data[1] == 8 && d2.packet_length == 3);
		d.record_count = 200; /* raw 408 does not fit 8 bits */
		CHECK(strcmp(ENCODE(demo_Dump, &d), "OutOfRange") == 0);
		d.record_count = 3;
		CHECK(strcmp(ENCODE(demo_Dump, &d), "BadSize") == 0);

		/* 21 needs raw 5.5, which rounds to 6 and decodes as 22.
		 * Data's size is PacketLength's, which encoding works out
		 * from it. */
		demo_Poke_init(&p);
		p.level = 21;
		p.data_.len = 2;
		p.data_.data[0] = 0xbe;
		p.data_.data[1] = 0xef;
		CHECK(strcmp(ENCODE(demo_Poke, &p), "Ok") == 0);
		CHECK(buf[4] == 0 && buf[5] == 3);
		CHECK(demo_Poke_decode(&p2, buf, len, &err) == 0 &&
		      p2.level == 22 && p2.data_.len == 2 &&
		      p2.data_.data[1] == 0xef);
	}

	/* Repeated containers and container sizes. */
	{
		static demo_Log l, l2;
		static const uint8_t body[] = {0x02, 0x30, 0x48, 0xd0,
					       0x00, 0xf3, 0xff, 0xfc,
					       0x00, 0x80, 0x00};
		demo_Log_init(&l);
		l.sec_hdr_flag = true;
		l.log_record.len = 2;
		l.log_record.data[0].channel = 3;
		l.log_record.data[0].reading = 0x1234;
		l.log_record.data[1].channel = 15;
		l.log_record.data[1].reading = -1;
		l.closed = true;
		CHECK(strcmp(ENCODE(demo_Log, &l), "Ok") == 0);
		/* Each record is 4 + 2 + 16 bits padded to 32; the trailer 1
		 * padded to 16. */
		CHECK(len == 17 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Log_decode(&l2, buf, len, &err) == 0);
		CHECK(l2.log_record.len == 2 &&
		      l2.log_record.data[1].reading == -1 && l2.closed);
		/* Padding must be there, though its value is ignored. */
		{
			CHECK(demo_Log_decode(&l2, buf, len - 1, &err) ==
			      XTCE_PK_TRUNCATED);
		}
		l.log_record.len = 7; /* LogCount's ValidRange allows 6 */
		CHECK(strcmp(ENCODE(demo_Log, &l), "BadSize") == 0);
		/* XTCE: a RepeatEntry Count "must be positive". */
		l.log_record.len = 0;
		CHECK(strcmp(ENCODE(demo_Log, &l), "BadSize") == 0);
		{
			uint8_t pk[9];
			memcpy(pk, buf, 6);
			pk[4] = 0;
			pk[5] = 2;
			pk[6] = 0x00;
			pk[7] = 0x80;
			pk[8] = 0x00;
			CHECK(demo_Log_decode(&l2, pk, sizeof pk, &err) ==
			      XTCE_PK_BAD_SIZE);
		}
	}

	/* Sizes from each copy of a repeated container. */
	{
		static demo_Batches b, b2;
		static const uint8_t body[] = {0x02, 0x2a, 0xab, 0xb0};
		demo_Batches_init(&b);
		b.sec_hdr_flag = true;
		b.batch.len = 2;
		b.batch.data[0].batch_size = 2;
		b.batch.data[0].batch_values.len = 2;
		b.batch.data[0].batch_values.data[0] = 0xaa;
		b.batch.data[0].batch_values.data[1] = 0xbb;
		CHECK(strcmp(ENCODE(demo_Batches, &b), "Ok") == 0);
		CHECK(len == 10 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Batches_decode(&b2, buf, len, &err) == 0);
		CHECK(b2.batch.len == 2 &&
		      b2.batch.data[0].batch_values.data[1] == 0xbb &&
		      b2.batch.data[1].batch_values.len == 0);
		/* Each copy's size must match its own values. */
		b.batch.data[1].batch_size = 1;
		CHECK(strcmp(ENCODE(demo_Batches, &b), "BadSize") == 0);
	}

	/* Booleans and strings with other encodings. */
	{
		static demo_Reply rp, rp2;
		static const uint8_t body[] = {'y', 'e', 's', 0,    'A',
					       'B', 'C', 2,   0xc3, 0xa9};
		demo_Reply_init(&rp);
		rp.sec_hdr_flag = true;
		rp.answer = true;
		SET_STR(rp.code, "ABC");
		rp.note_size = 2;
		SET_STR(rp.note, "\xc3\xa9");
		CHECK(strcmp(ENCODE(demo_Reply, &rp), "Ok") == 0);
		CHECK(len == 16 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Reply_decode(&rp2, buf, len, &err) == 0);
		CHECK(rp2.answer && strcmp(rp2.code.data, "ABC") == 0 &&
		      strcmp(rp2.note.data, "\xc3\xa9") == 0);
		rp.answer = false;
		CHECK(strcmp(ENCODE(demo_Reply, &rp), "Ok") == 0 &&
		      memcmp(buf + 6, "no\0\0", 4) == 0);
		/* Strings encoded as binary fill their field exactly. */
		SET_STR(rp.code, "AB");
		CHECK(strcmp(ENCODE(demo_Reply, &rp), "OutOfRange") == 0);
		SET_STR(rp.code, "ABC");
		rp.code.data[1] = (char)0xff;
		CHECK(strcmp(ENCODE(demo_Reply, &rp), "InvalidString") == 0);
		SET_STR(rp.code, "ABC");
		SET_STR(rp.note, "e");
		CHECK(strcmp(ENCODE(demo_Reply, &rp), "BadSize") == 0);
	}

	/* Lookups and locations from other values. */
	{
		static demo_Frame fr, fr2;
		static demo_Tune tu, tu2;
		static const uint8_t body[] = {0x01, 0x3a, 0xbc, 0xd1};
		demo_Frame_init(&fr);
		fr.sec_hdr_flag = true;
		fr.frame_kind = 1;
		fr.frame_gap = 3;
		fr.frame_body.len = 2;
		fr.frame_body.data[0] = 0xab;
		fr.frame_body.data[1] = 0xcd;
		fr.frame_end = true;
		CHECK(strcmp(ENCODE(demo_Frame, &fr), "Ok") == 0);
		/* Kind 1 means a 2-byte body; FrameEnd comes 3 bits after it.
		 */
		CHECK(len == 10 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Frame_decode(&fr2, buf, len, &err) == 0 &&
		      fr2.frame_body.len == 2 && fr2.frame_end);
		fr.frame_kind = 2;
		CHECK(strcmp(ENCODE(demo_Frame, &fr), "BadSize") == 0);

		demo_Tune_init(&tu);
		tu.mode = demo_ModeArgType_SCIENCE;
		tu.setting.len = 3;
		CHECK(strcmp(ENCODE(demo_Tune, &tu), "Ok") == 0);
		CHECK(demo_Tune_decode(&tu2, buf, len, &err) == 0 &&
		      tu2.setting.len == 3);
		tu.mode = demo_ModeArgType_NOMINAL; /* the default of 1 byte */
		CHECK(strcmp(ENCODE(demo_Tune, &tu), "BadSize") == 0);
	}

	/* References to aggregate members. */
	{
		static demo_Route ro, ro2;
		static demo_Plan pl, pl2;
		static const uint8_t body[] = {0x23, 1, 2, 3, 9};
		demo_Route_init(&ro);
		ro.sec_hdr_flag = true;
		ro.route_hdr.kind = 2;
		ro.route_hdr.count = 3;
		ro.stops.len = 3;
		ro.stops.data[0] = 1;
		ro.stops.data[1] = 2;
		ro.stops.data[2] = 3;
		ro.has_detour = true;
		ro.detour = 9;
		CHECK(strcmp(ENCODE(demo_Route, &ro), "Ok") == 0);
		CHECK(len == 11 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Route_decode(&ro2, buf, len, &err) == 0 &&
		      ro2.stops.len == 3 && ro2.has_detour && ro2.detour == 9);
		/* RouteHdr.Kind 2 includes the detour, and RouteHdr.Count
		 * counts the stops. */
		ro.has_detour = false;
		CHECK(strcmp(ENCODE(demo_Route, &ro), "Missing") == 0);
		ro.route_hdr.kind = 1;
		CHECK(strcmp(ENCODE(demo_Route, &ro), "Ok") == 0 && len == 10);
		ro.route_hdr.count = 2;
		CHECK(strcmp(ENCODE(demo_Route, &ro), "BadSize") == 0);

		demo_Plan_init(&pl);
		pl.leg.mode = demo_ModeArgType_NOMINAL;
		pl.leg.count = 2;
		pl.points.len = 2;
		pl.points.data[0] = 10;
		pl.points.data[1] = 20;
		CHECK(strcmp(ENCODE(demo_Plan, &pl), "Ok") == 0);
		CHECK(demo_Plan_decode(&pl2, buf, len, &err) == 0 &&
		      pl2.leg.count == 2 && pl2.points.data[1] == 20);
	}

	/* Boolean expressions. */
	{
		static demo_Gate g, g2;
		static demo_Open o, o2;
		/* GateSpan is there when GateLo < GateHi, or both are zero. */
		demo_Gate_init(&g);
		g.sec_hdr_flag = true;
		g.gate_lo = 1;
		g.gate_hi = 2;
		g.has_gate_span = true;
		g.gate_span = 0xabcd;
		CHECK(strcmp(ENCODE(demo_Gate, &g), "Ok") == 0 && len == 10);
		CHECK(demo_Gate_decode(&g2, buf, len, &err) == 0 &&
		      g2.has_gate_span && g2.gate_span == 0xabcd);
		g.gate_lo = 0;
		g.gate_hi = 0;
		CHECK(strcmp(ENCODE(demo_Gate, &g), "Ok") == 0 && len == 10);
		/* Neither: GateSpan is left out, and a value given for it
		 * refused (undefined 97). */
		g.gate_lo = 3;
		CHECK(strcmp(ENCODE(demo_Gate, &g), "Excluded") == 0);
		g.has_gate_span = false;
		CHECK(strcmp(ENCODE(demo_Gate, &g), "Ok") == 0 && len == 8);
		CHECK(demo_Gate_decode(&g2, buf, len, &err) == 0 &&
		      !g2.has_gate_span);

		/* Data is 2 bytes when Lo < Hi. */
		demo_Open_init(&o);
		o.lo = 1;
		o.hi = 2;
		o.data_.len = 2;
		CHECK(strcmp(ENCODE(demo_Open, &o), "Ok") == 0);
		CHECK(demo_Open_decode(&o2, buf, len, &err) == 0 &&
		      o2.data_.len == 2);
		o.lo = 2;
		CHECK(strcmp(ENCODE(demo_Open, &o), "BadSize") == 0);
	}

	/* References to array elements. */
	{
		static demo_ProbeOne pr;
		static demo_CCSDSPacketKind pk;
		static const uint8_t body[] = {0x12, 0x35, 0x20,
					       0xab, 0xcd, 0x77};
		demo_ProbeOne_init(&pr);
		pr.sec_hdr_flag = true;
		pr.probes.len = 2;
		pr.probes.data[0].id_ = 1;
		pr.probes.data[0].gain0 = 2;
		pr.probes.data[0].gain1 = 3;
		pr.probes.data[1].id_ = 5;
		pr.probes.data[1].gain0 = 2;
		pr.probe_data.len = 2;
		pr.probe_data.data[0] = 0xab;
		pr.probe_data.data[1] = 0xcd;
		pr.probe_note = 0x77;
		CHECK(strcmp(ENCODE(demo_ProbeOne, &pr), "Ok") == 0);
		CHECK(len == 12 && memcmp(buf + 6, body, sizeof body) == 0);
		/* Probes[0].Id == 1 picks ProbeOne; Probes[1].Gain0 sizes
		 * the data. */
		CHECK(demo_CCSDSPacketKind_decode(&pk, buf, len, &err) == 0 &&
		      pk.tag == demo_CCSDSPacketKind_ProbeOne_tag);
		CHECK(pk.u.ProbeOne.probe_note == 0x77 &&
		      pk.u.ProbeOne.probe_data.len == 2);
		pr.probes.data[0].id_ = 4;
		CHECK(strcmp(ENCODE(demo_ProbeOne, &pr), "Mismatch") == 0);
		/* The criterion indexes Probes, so its length is checked first.
		 */
		pr.probes.len = 0;
		CHECK(strcmp(ENCODE(demo_ProbeOne, &pr), "BadSize") == 0);
	}

	/* Elements of arrays whose count varies. */
	{
		static demo_Tally t, back;
		static const uint8_t body[] = {0x02, 0x02, 0x07,
					       0xab, 0xcd, 0x55};
		static const uint8_t one[] = {0x09, 0x72, 0xc0, 0x2a,
					      0x00, 0x01, 0x01, 0x00};
		static const uint8_t none[] = {0x09, 0x72, 0xc0, 0x2a,
					       0x00, 0x00, 0x00};
		demo_Tally_init(&t);
		t.sec_hdr_flag = true;
		t.tallies.len = 2;
		t.tallies.data[0] = 2;
		t.tallies.data[1] = 7;
		t.tally_data.len = 2;
		t.tally_data.data[0] = 0xab;
		t.tally_data.data[1] = 0xcd;
		t.has_tally_extra = true;
		t.tally_extra = 0x55;
		CHECK(strcmp(ENCODE(demo_Tally, &t), "Ok") == 0);
		CHECK(len == 12 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_Tally_decode(&back, buf, len, &err) == 0 &&
		      back.has_tally_extra && back.tally_extra == 0x55);
		/* Tallies[1] == 7 includes the extra, so with one tally the
		 * element it reads is missing. */
		t.tallies.len = 1;
		t.tallies.data[0] = 0;
		t.tally_data.len = 0;
		CHECK(strcmp(ENCODE(demo_Tally, &t), "BadSize") == 0 &&
		      strcmp(err.field, "Tallies") == 0);
		/* Tallies[0] sizes the data, so without tallies it is missing
		 * too. */
		t.tallies.len = 0;
		CHECK(strcmp(ENCODE(demo_Tally, &t), "BadSize") == 0);
		/* TallyCount is computed from the length of Tallies, and
		 * TallyCount >= 3 includes TallyMore. */
		t.tallies.len = 3;
		t.tallies.data[0] = 0;
		t.tallies.data[1] = 7;
		t.tallies.data[2] = 1;
		t.has_tally_more = true;
		t.tally_more = 0x66;
		CHECK(strcmp(ENCODE(demo_Tally, &t), "Ok") == 0);
		CHECK(len == 12 && buf[6] == 3 && buf[11] == 0x66);
		CHECK(demo_Tally_decode(&back, buf, len, &err) == 0 &&
		      back.has_tally_more && back.tally_more == 0x66);
		t.has_tally_more = false;
		CHECK(strcmp(ENCODE(demo_Tally, &t), "Missing") == 0);
		/* Decoding fails the same way. */
		CHECK(demo_Tally_decode(&back, one, sizeof one, &err) ==
			      XTCE_PK_BAD_SIZE &&
		      strcmp(err.field, "Tallies") == 0);
		CHECK(demo_Tally_decode(&back, none, sizeof none, &err) ==
		      XTCE_PK_BAD_SIZE);
	}

	/* Array subsets. */
	{
		static demo_MatrixMiddle mm, mm2;
		static demo_Fill fi, fi2;
		static const uint8_t body[] = {0x17, 0x26, 0xab};
		/* Rows 1..2 and columns 1..2 of the 3x4 Matrix; Matrix[1][2] is
		 * the second of them. */
		demo_MatrixMiddle_init(&mm);
		mm.sec_hdr_flag = true;
		mm.matrix.len = 4;
		mm.matrix.data[0] = 1;
		mm.matrix.data[1] = 7;
		mm.matrix.data[2] = 2;
		mm.matrix.data[3] = 6;
		mm.has_matrix_note = true;
		mm.matrix_note = 0xab;
		CHECK(strcmp(ENCODE(demo_MatrixMiddle, &mm), "Ok") == 0);
		CHECK(len == 9 && memcmp(buf + 6, body, sizeof body) == 0);
		CHECK(demo_MatrixMiddle_decode(&mm2, buf, len, &err) == 0 &&
		      mm2.has_matrix_note && mm2.matrix.data[3] == 6);

		/* Slots 2..Last: encoding sets Last to the last index. */
		demo_Fill_init(&fi);
		fi.slots.len = 2;
		fi.slots.data[0] = 0xaa;
		fi.slots.data[1] = 0xbb;
		CHECK(strcmp(ENCODE(demo_Fill, &fi), "Ok") == 0);
		CHECK(demo_Fill_decode(&fi2, buf, len, &err) == 0 &&
		      fi2.slots.len == 2 && fi2.slots.data[1] == 0xbb);
		fi.slots.len = 4; /* Last's ValidRange allows 4, three slots */
		CHECK(strcmp(ENCODE(demo_Fill, &fi), "BadSize") == 0);
	}

	/* Decode errors carry a message. */
	{
		char msg[128];
		CHECK(demo_Housekeeping_decode(&hk2, buf, 2, &err) ==
		      XTCE_PK_TRUNCATED);
		xtce_pk_error_message(&err, msg, sizeof msg);
		CHECK(strncmp(msg, "packet too short for ", 21) == 0);
	}

	/* Byte and zero writes, aligned and unaligned, overwrite bits written
	 * before a seek back, as in the Rust runtime's test. */
	{
		static const uint8_t ff[6] = {0xff, 0xff, 0xff,
					      0xff, 0xff, 0xff};
		static const uint8_t ab[2] = {0x12, 0x34}, c = 0xab;
		static const uint8_t expect[6] = {0x12, 0x34, 0xb5,
						  0x60, 0x00, 0x0f};
		uint8_t out[8];
		xtce_pk_writer w = xtce_pk_writer_init(out, sizeof out, &err);
		CHECK(xtce_pk_write_bytes(&w, ff, 6) == 0);
		CHECK(xtce_pk_write_seek(&w, 0, 0, "x") == 0);
		CHECK(xtce_pk_write_bytes(&w, ab, 2) == 0);
		CHECK(xtce_pk_write_be(&w, 3, 5) == 0);
		CHECK(xtce_pk_write_bytes(&w, &c, 1) == 0);
		CHECK(xtce_pk_write_zeros(&w, 13) == 0);
		CHECK(xtce_pk_write_be(&w, 4, 0) == 0);
		CHECK(w.len == 6 && memcmp(out, expect, 6) == 0);
		w = xtce_pk_writer_init(out, sizeof out, &err);
		CHECK(xtce_pk_write_be(&w, 4, 0xf) == 0);
		CHECK(xtce_pk_write_zeros(&w, 2) == 0);
		CHECK(xtce_pk_write_skip(&w, 18, "x") == 0);
		CHECK(xtce_pk_write_zeros(&w, 0) == 0);
		CHECK(xtce_pk_write_bytes(&w, ab, 0) == 0);
		CHECK(w.len == 1 && out[0] == 0xf0);
		/* The aligned paths check the capacity. */
		w = xtce_pk_writer_init(out, sizeof out, &err);
		CHECK(xtce_pk_write_bytes(&w, ff, 6) == 0);
		CHECK(xtce_pk_write_bytes(&w, ff, 6) == XTCE_PK_NO_SPACE);
		CHECK(xtce_pk_write_zeros(&w, 24) == XTCE_PK_NO_SPACE);
		CHECK(xtce_pk_write_zeros(&w, 16) == 0 && w.len == 8);
	}

	/* binary32 rounds like Rust's `as f32` and Python's struct: values just
	 * above FLT_MAX round down to it, and half an ulp above rounds to
	 * infinity. */
	CHECK(xtce_pk_float_to_raw(3.4028235e38, 32) == 0x7f7fffff);
	CHECK(xtce_pk_float_to_raw(-3.4028235e38, 32) == 0xff7fffff);
	CHECK(xtce_pk_float_to_raw(3.4028235677973362e38, 32) == 0x7f7fffff);
	CHECK(xtce_pk_float_to_raw(3.4028235677973366e38, 32) == 0x7f800000);
	CHECK(xtce_pk_float_to_raw(1e39, 32) == 0x7f800000);
	CHECK(xtce_pk_float_to_raw(-1e39, 32) == 0xff800000);
	CHECK(xtce_pk_float_to_raw(1.5, 32) == 0x3fc00000);

	/* Decoding and re-encoding is a fixed point; the buffers are reused. */
	for (i = 0; i < 100; ++i) {
		uint8_t copy[sizeof buf];
		size_t n;
		hk = housekeeping();
		CHECK(strcmp(ENCODE(demo_Housekeeping, &hk), "Ok") == 0);
		memcpy(copy, buf, len);
		n = len;
		CHECK(demo_CCSDSPacketKind_decode(&kind, copy, n, &err) == 0);
		CHECK(strcmp(ENCODE(demo_CCSDSPacketKind, &kind), "Ok") == 0);
		CHECK(len == n && memcmp(copy, buf, n) == 0);
	}

	/* Parity is a kind of its own, and a kind the generator never
	 * writes is refused rather than taken for it. */
	{
		static const uint8_t seven = 0x07;
		xtce_pk_checksum_spec spec;
		uint64_t sum = 2;
		memset(&spec, 0, sizeof spec);
		spec.kind = XTCE_PK_PARITY;
		CHECK(xtce_pk_checksum(&spec, &seven, 0, 8, "f", &err,
				       &sum) == 0 &&
		      sum == 1);
		spec.odd = true;
		CHECK(xtce_pk_checksum(&spec, &seven, 0, 8, "f", &err,
				       &sum) == 0 &&
		      sum == 0);
		spec.kind = -1;
		CHECK(xtce_pk_checksum(&spec, &seven, 0, 8, "f", &err,
				       &sum) == XTCE_PK_NO_ALGORITHM);
	}

	/* A batch refuses a buffer too small for its length; packets added
	 * to it are decoded back in order, and one that doesn't fit is
	 * refused, leaving the batch as it was. */
	{
		static uint8_t space[XTCE_PK_BATCH_LENGTH_BYTES +
				     2 * demo_Housekeeping_MAX_BYTES];
		xtce_pk_batch b;
		demo_Housekeeping first, second;
		size_t n;
		demo_Housekeeping_init(&first);
		demo_Housekeeping_init(&second);
		CHECK(xtce_pk_batch_init(&b, space,
					 XTCE_PK_BATCH_LENGTH_BYTES - 1,
					 &err) == XTCE_PK_NO_SPACE);
		CHECK(xtce_pk_batch_init(&b, NULL, sizeof space, &err) ==
		      XTCE_PK_NO_SPACE);
		CHECK(xtce_pk_batch_init(&b, space, sizeof space, &err) ==
		      0);
		hk = housekeeping();
		CHECK(demo_Housekeeping_batch_add(&hk, &b, &err) == 0);
		hk.seq_count = 43;
		CHECK(demo_Housekeeping_batch_add(&hk, &b, &err) == 0);
		CHECK(demo_Housekeeping_batch_add(&hk, &b, &err) ==
		      XTCE_PK_NO_SPACE);
		CHECK(b.len == sizeof space);
		CHECK(xtce_pk_batch_length(&b, &n, &err) == 0 &&
		      n == 2 * demo_Housekeeping_MAX_BYTES);
		CHECK(demo_Housekeeping_batch_next(&first, &b, &err) == 0 &&
		      first.seq_count == 42);
		CHECK(demo_Housekeeping_batch_next(&second, &b, &err) == 0 &&
		      second.seq_count == 43);
		CHECK(xtce_pk_batch_remaining(&b) == 0);
		CHECK(xtce_pk_batch_finish(&b, &err) == 0);
	}

	/* A batch received whole, or read length first, decodes the same
	 * as the one sent; one whose length doesn't match its bytes, or
	 * that ends early, is refused and left empty. */
	{
		static uint8_t sent[XTCE_PK_BATCH_LENGTH_BYTES +
				    2 * demo_Housekeeping_MAX_BYTES];
		static uint8_t space[sizeof sent];
		xtce_pk_batch out, in;
		demo_Housekeeping got;
		source src;
		demo_Housekeeping_init(&got);
		CHECK(xtce_pk_batch_init(&out, sent, sizeof sent, &err) ==
		      0);
		hk = housekeeping();
		CHECK(demo_Housekeeping_batch_add(&hk, &out, &err) == 0);
		hk.seq_count = 43;
		CHECK(demo_Housekeeping_batch_add(&hk, &out, &err) == 0);
		CHECK(xtce_pk_batch_init(&in, space, sizeof space, &err) ==
		      0);

		memcpy(space, sent, out.len);
		CHECK(xtce_pk_batch_received(&in, out.len, &err) == 0);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 42);
		CHECK(xtce_pk_batch_finish(&in, &err) ==
		      XTCE_PK_BAD_LENGTH);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 43);
		CHECK(xtce_pk_batch_finish(&in, &err) == 0);

		memcpy(space, sent, out.len);
		CHECK(xtce_pk_batch_received(&in, out.len - 1, &err) ==
		      XTCE_PK_BAD_LENGTH);
		CHECK(in.len == XTCE_PK_BATCH_LENGTH_BYTES);
		CHECK(xtce_pk_batch_received(&in, 2, &err) ==
		      XTCE_PK_BAD_LENGTH);

		CHECK(xtce_pk_batch_load(&in, sent, out.len, &err) == 0);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 42);
		CHECK(xtce_pk_batch_load(&in, sent, out.len - 1, &err) ==
		      XTCE_PK_BAD_LENGTH);
		CHECK(xtce_pk_batch_load(&in, sent, 2, &err) ==
		      XTCE_PK_BAD_LENGTH);
		CHECK(in.len == out.len &&
		      in.pos == out.len - demo_Housekeeping_MAX_BYTES);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 43);
		CHECK(xtce_pk_batch_finish(&in, &err) == 0);
		CHECK(xtce_pk_batch_init(&in, space, out.len - 1, &err) ==
		      0);
		CHECK(xtce_pk_batch_load(&in, sent, out.len, &err) ==
		      XTCE_PK_BAD_LENGTH);
		CHECK(xtce_pk_batch_init(&in, space, sizeof space, &err) ==
		      0);

		src.at = sent;
		src.left = out.len;
		CHECK(xtce_pk_batch_read(&in, source_read, &src, &err) ==
		      0);
		CHECK(in.len == out.len && src.left == 0);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 42);
		CHECK(demo_Housekeeping_batch_next(&got, &in, &err) == 0 &&
		      got.seq_count == 43);
		CHECK(xtce_pk_batch_finish(&in, &err) == 0);

		src.at = sent;
		src.left = out.len - 1;
		CHECK(xtce_pk_batch_read(&in, source_read, &src, &err) ==
		      XTCE_PK_TRUNCATED);
		CHECK(in.len == XTCE_PK_BATCH_LENGTH_BYTES);
	}

	/* Every bit and byte order, against the rule worked out bit by bit;
	 * and the Green Book's own example, a 24-bit value least
	 * significant bit first with bytes most significant first, each
	 * byte reversed in the stream, and the demo's BitA. */
	CHECK(run_orders() == 0);
	{
		static const uint8_t be3[3] = {2, 1, 0};
		uint8_t o[4];
		xtce_pk_writer w = xtce_pk_writer_init(o, sizeof o, &err);
		xtce_pk_write_ordered(&w, 24, true, XTCE_PK_LIST, be3, 0,
				      0x010203);
		CHECK(w.len == 3 && o[0] == 0x80 && o[1] == 0x40 &&
		      o[2] == 0xc0);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		xtce_pk_write_ordered(&w, 3, true, XTCE_PK_LITTLE, NULL, 0, 5);
		xtce_pk_write_be(&w, 13, 0x1abc);
		CHECK(w.len == 2 && o[0] == 0xba && o[1] == 0xbc);
	}

	/* Yamcs's little-endian layout gives the values Yamcs gave for
	 * tests/interop's orders.xtce, and writes them back as they were. */
	{
		static const unsigned sizes[8] = {3, 13, 12, 4, 8, 16, 5, 11};
		static const uint64_t yamcs[8] = {0x1,  0x460,  0x745, 0x6,
						  0x89, 0xcdab, 0xf,   0xf};
		static const uint8_t data[9] = {0x01, 0x23, 0x45, 0x67, 0x89,
						0xab, 0xcd, 0xef, 0x01};
		uint8_t o[9];
		uint64_t v;
		int i;
		xtce_pk_reader r = xtce_pk_reader_init(data, 9, &err);
		xtce_pk_writer w = xtce_pk_writer_init(o, sizeof o, &err);
		for (i = 0; i < 8; ++i) {
			CHECK(xtce_pk_read_le_yamcs(&r, sizes[i], "f", &v) ==
				      0 &&
			      v == yamcs[i]);
			CHECK(xtce_pk_write_le_yamcs(&w, sizes[i], yamcs[i]) ==
			      0);
		}
		CHECK(w.len == 9 && memcmp(o, data, 9) == 0);
	}

	/* space_packet_parser's little-endian layout gives the values it
	 * gave for tests/interop's orders.xtce. */
	{
		static const unsigned sizes[8] = {3, 13, 12, 4, 8, 16, 5, 11};
		static const uint64_t spp[8] = {0x0,  0x2301, 0x5604, 0x7,
						0x89, 0xcdab, 0x1d,   0x107};
		static const uint8_t data[9] = {0x01, 0x23, 0x45, 0x67, 0x89,
						0xab, 0xcd, 0xef, 0x01};
		uint8_t o[9];
		uint64_t v;
		int i;
		xtce_pk_reader r = xtce_pk_reader_init(data, 9, &err);
		xtce_pk_writer w;
		for (i = 0; i < 8; ++i)
			CHECK(xtce_pk_read_le_spp(&r, sizes[i], "f", &v) == 0 &&
			      v == spp[i]);
		/* 13 bits read as 0x2301 (0x0123 swapped), but none as
		 * 0x00ff, whose bytes swapped need 16 bits. */
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_le_spp(&w, 13, 0x2301, "f") == 0);
		CHECK(xtce_pk_write_le_spp(&w, 13, 0x00ff, "f") ==
		      XTCE_PK_OUT_OF_RANGE);
		r = xtce_pk_reader_init(o, w.len, &err);
		CHECK(xtce_pk_read_le_spp(&r, 13, "f", &v) == 0 && v == 0x2301);
	}

	/* A fixed-size string with neither a terminator nor a size tag is
	 * the whole field, zeros too; one the spec needn't fill (must_fill
	 * false), if shorter, is followed by zeros. */
	{
		static const uint8_t data[4] = {0x41, 0x42, 0x00, 0x43};
		xtce_pk_string_spec spec = {true, 32, 32, false,
					    NULL, 0,  0,  XTCE_PK_UTF8, false,
					    XTCE_PK_TAG_BYTES, false, false,
					    false};
		char out[8];
		size_t n;
		uint8_t o[4];
		xtce_pk_reader r = xtce_pk_reader_init(data, 4, &err);
		xtce_pk_writer w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_read_string(&r, &spec, "f", out, sizeof out,
					  &n) == 0 &&
		      n == 4 && memcmp(out, data, 4) == 0);
		CHECK(xtce_pk_write_string(&w, &spec, out, 4, "f") == 0 &&
		      w.len == 4 && memcmp(o, data, 4) == 0);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &spec, "AB", 2, "f") == 0 &&
		      w.len == 4 && memcmp(o, "AB\0\0", 4) == 0);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &spec, "ABCDE", 5, "f") ==
		      XTCE_PK_TOO_LONG);
	}

	/* The flags the readings of undefined 12 and contradictory 73 set:
	 * a fixed string that must fill its field, a size tag counting bits
	 * and a terminator that always follows the string. */
	{
		static const uint8_t term[1] = {0};
		xtce_pk_string_spec fill = {
			true,  32,    32,   false, NULL, 0, 0, XTCE_PK_UTF8,
			false, XTCE_PK_TAG_BYTES, true, false, false};
		xtce_pk_string_spec bits = {
			false, 48,    48,   false, NULL, 0, 8, XTCE_PK_UTF8,
			false, XTCE_PK_TAG_BITS, false, false, false};
		xtce_pk_string_spec ends = {
			true,  40,    40,   true,  term, 1, 0, XTCE_PK_UTF8,
			false, XTCE_PK_TAG_BYTES, false, true, false};
		char out[8];
		size_t n;
		uint8_t o[5];
		xtce_pk_reader r;
		xtce_pk_writer w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &fill, "AB", 2, "f") ==
		      XTCE_PK_OUT_OF_RANGE);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &fill, "ABCD", 4, "f") == 0 &&
		      w.len == 4);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &bits, "ABCD", 4, "f") == 0 &&
		      w.len == 5 && memcmp(o, "\x20" "ABCD", 5) == 0);
		r = xtce_pk_reader_init(o, 5, &err);
		CHECK(xtce_pk_read_string(&r, &bits, "f", out, sizeof out,
					  &n) == 0 &&
		      n == 4 && memcmp(out, "ABCD", 4) == 0);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &ends, "ABCD", 4, "f") == 0 &&
		      w.len == 5 && memcmp(o, "ABCD", 5) == 0);
		w = xtce_pk_writer_init(o, sizeof o, &err);
		CHECK(xtce_pk_write_string(&w, &ends, "ABCDE", 5, "f") ==
		      XTCE_PK_TOO_LONG);
		/* No terminator where one must follow. */
		r = xtce_pk_reader_init((const uint8_t *)"ABCDE", 5, &err);
		CHECK(xtce_pk_read_string(&r, &ends, "f", out, sizeof out,
					  &n) == XTCE_PK_UNTERMINATED);
	}

	{
		/* SegHalf's bytes around SegGap, there only when SegSel is
		 * 1. */
		static const uint8_t chosen[] = {0x09, 0xcd, 0xc0, 0x2a, 0x00,
						 0x03, 0x01, 0x12, 0xab, 0x34};
		demo_SegChosen sc;
		CHECK(demo_SegChosen_decode(&sc, chosen, sizeof chosen,
					    &err) == 0);
		CHECK(sc.seg_sel == 1 && sc.has_seg_half &&
		      sc.seg_half == 0x1234 && sc.has_seg_gap &&
		      sc.seg_gap == 0xab);
		CHECK(strcmp(ENCODE(demo_SegChosen, &sc), "Ok") == 0);
		CHECK(len == sizeof chosen &&
		      memcmp(buf, chosen, len) == 0);
		sc.has_seg_half = false;
		CHECK(strcmp(ENCODE(demo_SegChosen, &sc), "Missing") == 0 &&
		      strcmp(err.field, "SegHalf") == 0);
	}

	{
		/* SegN's halves around SegNMid count SegItems, at most
		 * 2. */
		static const uint8_t counted[] = {0x09, 0xce, 0xc0, 0x2a, 0x00,
						  0x03, 0x0a, 0xb2, 5, 6};
		demo_SegCount sn;
		CHECK(demo_SegCount_decode(&sn, counted, sizeof counted,
					   &err) == 0);
		CHECK(sn.seg_n_mid == 0xab && sn.seg_items.len == 2 &&
		      sn.seg_items.data[0] == 5 && sn.seg_items.data[1] == 6);
		CHECK(strcmp(ENCODE(demo_SegCount, &sn), "Ok") == 0);
		CHECK(len == sizeof counted &&
		      memcmp(buf, counted, len) == 0);
		/* Too many items fail as with a count that isn't in
		 * segments; the encoder reads no element past the
		 * capacity. */
		sn.seg_items.len = 3;
		CHECK(strcmp(ENCODE(demo_SegCount, &sn), "BadSize") == 0 &&
		      strcmp(err.field, "SegItems") == 0);
	}

	if (failures) return EXIT_FAILURE;
	printf("packet_test: all checks passed\n");
	return EXIT_SUCCESS;
}
