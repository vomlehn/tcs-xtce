/* Tests the C interface to the current value table (CVT) on
 * tests/mission/cvt.xtce: making a table, each field of an entry, the
 * decoding and encoding that read it, setting values and who may, earlier
 * values, saving and restoring, and each refusal with its message.  The
 * Makefile builds this file both as C and as C++.
 *
 * Usage: cvt_test MISSION_DIR */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "tcsxtce.h"

/** The checks that failed. */
static int failures;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether it held.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
static void check(int ok, const char *what, int line)
{
	if (!ok) {
		fprintf(stderr, "cvt_test.c:%d: check failed: %s\n", line,
			what);
		failures++;
	}
}
#define CHECK(x) check((x) ? 1 : 0, #x, __LINE__)

/** The mission's text, read once from MISSION_DIR/cvt.xtce. */
static char *text;
/** The bytes of the mission's text. */
static size_t text_len;

/** Reads the mission's text.
 *
 * @param dir  The directory holding cvt.xtce.
 * @return     Whether it was read. */
static int load(const char *dir)
{
	char path[1024];
	FILE *f;
	long n;

	snprintf(path, sizeof path, "%s/cvt.xtce", dir);
	f = fopen(path, "rb");
	if (f == NULL) {
		fprintf(stderr, "cvt_test: can't open %s\n", path);
		return 0;
	}
	fseek(f, 0, SEEK_END);
	n = ftell(f);
	fseek(f, 0, SEEK_SET);
	text = (char *)malloc((size_t)n + 1);
	text_len = text == NULL ? 0 : fread(text, 1, (size_t)n, f);
	fclose(f);
	return text != NULL && text_len == (size_t)n;
}

/** The --resolve-open readings the mission is read with, as cvt.xtce
 * says. */
#define READINGS \
	"no-value-yet-decode:false,string-fixed-padding:keep-padding"

/** The mission, read with READINGS. */
static xtce_dyn_mission *m;

/** Reads the mission.
 *
 * @return  Whether it was read. */
static int read_mission(void)
{
	xtce_dyn_document docs[1];
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_result r;

	docs[0] = XTCE_DYN_DOC("cvt.xtce", text, text_len);
	r = xtce_dyn_mission_read_resolved(docs, 1, READINGS, &m, &why);
	if (r.status != XTCE_DYN_STATUS_OK) {
		char msg[2048];
		size_t len = 0;
		xtce_dyn_read_error_text(why, msg, sizeof msg, &len);
		fprintf(stderr, "cvt_test: cvt.xtce: %s\n", msg);
		xtce_dyn_read_error_free(why);
		return 0;
	}
	return 1;
}

/** Gives a parameter's slot.
 *
 * @param name  Its name in SpaceSystem Cvt.
 * @return      Its slot. */
static xtce_dyn_slot slot(const char *name)
{
	char path[64];
	xtce_dyn_slot h;

	memset(&h, 0, sizeof h);
	snprintf(path, sizeof path, "/Cvt/%s", name);
	CHECK(xtce_dyn_parameter(m, xtce_dyn_top(m), path, &h, NULL, 0, NULL)
		      .status == XTCE_DYN_STATUS_OK);
	return h;
}

/** Gives a container.
 *
 * @param name  Its name in SpaceSystem Cvt.
 * @return      The container. */
static xtce_dyn_node container(const char *name)
{
	char path[64];
	xtce_dyn_node n;

	memset(&n, 0, sizeof n);
	snprintf(path, sizeof path, "/Cvt/%s", name);
	CHECK(xtce_dyn_container(m, xtce_dyn_top(m), path, &n, NULL, 0, NULL)
		      .status == XTCE_DYN_STATUS_OK);
	return n;
}

/** Makes a table.
 *
 * @return  The table, to free with xtce_dyn_cvt_free. */
static xtce_dyn_cvt *table(void)
{
	xtce_dyn_cvt *t = NULL;

	CHECK(xtce_dyn_cvt_new(m, &t).status == XTCE_DYN_STATUS_OK);
	return t;
}

/** Unpacks a packet of a container, reading the table, and commits it.
 *
 * @param t     The table.
 * @param name  The container's name.
 * @param data  The packet.
 * @param len   Its bytes.
 * @param time  The time to commit it with. */
static void commit(xtce_dyn_cvt *t, const char *name, const uint8_t *data,
		   size_t len, int64_t time)
{
	xtce_dyn_scratch *s = NULL;

	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_unpack_with(m, container(name), data, len, t, s, NULL)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_cvt_commit(t, s, time).status == XTCE_DYN_STATUS_OK);
	xtce_dyn_scratch_free(s);
}

/** Commits a packet of A.
 *
 * @param t     The table.
 * @param q     Q's value.
 * @param n     N's value.
 * @param time  The time to commit it with. */
static void commit_a(xtce_dyn_cvt *t, uint8_t q, uint8_t n, int64_t time)
{
	uint8_t a[6] = {0, 0, 'a', 'b', 'c', 'd'};

	a[0] = q;
	a[1] = n;
	commit(t, "A", a, sizeof a, time);
}

/** Gives an integer value of an entry.
 *
 * @param t     The table.
 * @param name  The parameter's name.
 * @return      Its value, or -1 while it has none. */
static int64_t int_of(xtce_dyn_cvt *t, const char *name)
{
	xtce_dyn_table_entry e;

	CHECK(xtce_dyn_cvt_entry(t, slot(name), &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	return e.state == XTCE_DYN_STATE_UNSET ? -1 : e.value.i;
}

/** Gives the message of a result, naming things in the mission.
 *
 * @param r    The result.
 * @param buf  Where the message goes.
 * @param cap  Its bytes.
 * @return     buf. */
static const char *said(xtce_dyn_result r, char *buf, size_t cap)
{
	xtce_dyn_describe(&r, m, buf, cap);
	return buf;
}

/** A new table holds each initialValue, and nothing else. */
static void new_table_holds_initial_values(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_table_entry e;

	CHECK(xtce_dyn_cvt_entry(t, slot("S"), &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.state == XTCE_DYN_STATE_INITIAL);
	CHECK(e.value.kind == XTCE_DYN_KIND_INT && e.value.i == 5);
	CHECK(e.origin == XTCE_DYN_ORIGIN_NONE && e.node.mission == 0);
	CHECK(e.time == 0 && e.sequence == 0);
	CHECK(xtce_dyn_cvt_entry(t, slot("Q"), &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.state == XTCE_DYN_STATE_UNSET);
	CHECK(e.raw_state == XTCE_DYN_RAW_UNSET);
	CHECK(e.validity == XTCE_DYN_VALIDITY_UNJUDGED);
	xtce_dyn_cvt_free(t);
}

/** A commit records each field of an entry: the value and raw value, the
 * packet's container, the time and the sequence. */
static void commit_records_each_field(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_table_entry e;
	xtce_dyn_node a = container("A");
	uint8_t buf[16];

	commit_a(t, 7, 1, 100);
	CHECK(xtce_dyn_cvt_entry(t, slot("Q"), &e, buf, sizeof buf).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.state == XTCE_DYN_STATE_RECORDED);
	CHECK(e.value.i == 7);
	CHECK(e.raw_state == XTCE_DYN_RAW_VALUE && e.raw.i == 7);
	CHECK(e.origin == XTCE_DYN_ORIGIN_PACKET);
	CHECK(e.node.mission == a.mission && e.node.index == a.index);
	CHECK(e.time == 100 && e.sequence == 1);
	CHECK(e.need == 0);
	commit_a(t, 8, 1, 200);
	CHECK(xtce_dyn_cvt_entry(t, slot("Q"), &e, buf, sizeof buf).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.value.i == 8 && e.time == 200 && e.sequence == 2);
	xtce_dyn_cvt_free(t);
}

/** A string's bytes, its value's then its raw value's, go into the buffer
 * given; one too small is refused, saying how many bytes they take. */
static void entry_bytes_go_into_the_buffer(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_table_entry e;
	xtce_dyn_result r;
	uint8_t buf[8];
	char msg[256];

	commit_a(t, 0, 0, 1);
	CHECK(xtce_dyn_cvt_entry(t, slot("T"), &e, buf, sizeof buf).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.value.kind == XTCE_DYN_KIND_STR && e.value.len == 4);
	CHECK(memcmp(e.value.bytes, "abcd", 4) == 0);
	CHECK(e.value.bytes == buf);
	CHECK(e.raw.kind == XTCE_DYN_KIND_STR && e.raw.len == 4);
	CHECK(e.raw.bytes == buf + 4);
	CHECK(e.need == 8);
	r = xtce_dyn_cvt_entry(t, slot("T"), &e, buf, 5);
	CHECK(r.status == XTCE_DYN_STATUS_ARGUMENT);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_ENTRY_ROOM && r.n == 8);
	CHECK(e.need == 8 && e.sequence == 1);
	CHECK(strstr(said(r, msg, sizeof msg), "take 8 bytes") != NULL);
	xtce_dyn_cvt_free(t);
}

/** A wide integer's bytes go into the buffer too. */
static void wide_integer_bytes_go_into_the_buffer(void)
{
	static const uint8_t big[17] = {1, 0, 0, 0, 0, 0, 0, 0,
					0, 0, 0, 0, 0, 0, 0, 0x80, 0};
	xtce_dyn_cvt *t = table();
	xtce_dyn_datum d = xtce_dyn_bytes_datum(XTCE_DYN_KIND_BIG, big,
						 sizeof big);
	xtce_dyn_table_entry e;
	uint8_t buf[64];

	CHECK(xtce_dyn_cvt_set(t, slot("W"), &d, 5,
			       XTCE_DYN_ORIGIN_OPERATOR).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_cvt_entry(t, slot("W"), &e, buf, sizeof buf).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.value.kind == XTCE_DYN_KIND_BIG && e.value.bytes == buf);
	CHECK(e.value.len >= 17 && memcmp(e.value.bytes, big, 17) == 0);
	/* Uncalibrated, so its raw value is the value. */
	CHECK(e.raw_state == XTCE_DYN_RAW_VALUE);
	CHECK(e.raw.kind == XTCE_DYN_KIND_BIG);
	CHECK(e.raw.bytes == buf + e.value.len);
	CHECK(e.need == e.value.len + e.raw.len);
	xtce_dyn_cvt_free(t);
}

/** Unpacking and classifying read Q from the table: B holds Y only when
 * Q is 1. */
static void decoding_reads_the_table(void)
{
	static const uint8_t alone[] = {9};
	static const uint8_t both[] = {9, 4};
	xtce_dyn_cvt *t = table();
	xtce_dyn_scratch *s = NULL;
	xtce_dyn_node b = container("B");
	xtce_dyn_node got;

	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	/* No Q yet: the condition is false. */
	CHECK(xtce_dyn_unpack_with(m, b, alone, sizeof alone, t, s, &got)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(got.index == b.index);
	commit_a(t, 1, 0, 1);
	CHECK(xtce_dyn_unpack_with(m, b, alone, sizeof alone, t, s, &got)
		      .status != XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_unpack_with(m, b, both, sizeof both, t, s, &got)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_classify_with(m, b, both, sizeof both, t, s, &got)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_cvt_commit(t, s, 2).status == XTCE_DYN_STATUS_OK);
	CHECK(int_of(t, "Y") == 4);
	xtce_dyn_scratch_free(s);
	xtce_dyn_cvt_free(t);
}

/** Without the table, a packet whose condition reads it is refused as
 * needing the _with function. */
static void decoding_without_the_table_is_refused(void)
{
	static const uint8_t alone[] = {9};
	xtce_dyn_scratch *s = NULL;
	xtce_dyn_result r;
	char msg[512];

	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	r = xtce_dyn_unpack(m, container("B"), alone, sizeof alone, s, NULL);
	CHECK(r.status == XTCE_DYN_STATUS_UNSUPPORTED);
	CHECK(strstr(said(r, msg, sizeof msg), "unpack_with") != NULL);
	xtce_dyn_scratch_free(s);
}

/** Measuring reads the table as unpacking does. */
static void measuring_reads_the_table(void)
{
	static const uint8_t first[] = {9};
	xtce_dyn_cvt *t = table();
	xtce_dyn_scratch *s = NULL;
	xtce_dyn_measured what = XTCE_DYN_MEASURED_NOT;
	size_t count = 0;

	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_measure_with(m, container("B"), first, sizeof first,
				    t, s, &what, &count)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(what == XTCE_DYN_MEASURED_LENGTH && count == 1);
	commit_a(t, 1, 0, 1);
	CHECK(xtce_dyn_measure_with(m, container("B"), first, sizeof first,
				    t, s, &what, &count)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(what == XTCE_DYN_MEASURED_NEED && count == 1);
	xtce_dyn_scratch_free(s);
	xtce_dyn_cvt_free(t);
}

/** Packing reads the table as unpacking does. */
static void packing_reads_the_table(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_store *s = NULL;
	xtce_dyn_datum x = xtce_dyn_int_datum(9);
	xtce_dyn_datum y = xtce_dyn_int_datum(4);
	xtce_bytes_ref out;

	CHECK(xtce_dyn_store_new(m, &s).status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_store_set(m, s, slot("X"), &x).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_pack_with(m, container("B"), s, t, &out).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(out.len == 1 && out.ptr[0] == 9);
	/* A Y given where the table says it is left out would be lost. */
	CHECK(xtce_dyn_store_set(m, s, slot("Y"), &y).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_pack_with(m, container("B"), s, t, &out).status
	      == XTCE_DYN_STATUS_PACKET);
	commit_a(t, 1, 0, 1);
	CHECK(xtce_dyn_pack_with(m, container("B"), s, t, &out).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(out.len == 2 && out.ptr[0] == 9 && out.ptr[1] == 4);
	xtce_dyn_store_free(s);
	xtce_dyn_cvt_free(t);
}

/** A set records the value, its origin and time, and its raw value as a
 * store's set gives it. */
static void set_records_its_origin(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_datum d = xtce_dyn_int_datum(3);
	xtce_dyn_table_entry e;

	CHECK(xtce_dyn_cvt_set(t, slot("Q"), &d, 50,
			       XTCE_DYN_ORIGIN_OPERATOR).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_cvt_entry(t, slot("Q"), &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.value.i == 3 && e.origin == XTCE_DYN_ORIGIN_OPERATOR);
	CHECK(e.time == 50 && e.sequence == 1);
	/* Uncalibrated, so its raw value is the value, as a store's set
	 * gives it. */
	CHECK(e.raw_state == XTCE_DYN_RAW_VALUE && e.raw.i == 3);
	CHECK(e.node.mission == 0);
	xtce_dyn_cvt_free(t);
}

/** Only the data source may set a readOnly parameter. */
static void read_only_is_set_by_its_data_source(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_datum d = xtce_dyn_int_datum(3);
	xtce_dyn_result r;
	char msg[512];

	r = xtce_dyn_cvt_set(t, slot("R"), &d, 1, XTCE_DYN_ORIGIN_OPERATOR);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_READ_ONLY);
	said(r, msg, sizeof msg);
	CHECK(strncmp(msg, "/Cvt/R: ", 8) == 0);
	CHECK(strstr(msg, "readOnly") != NULL);
	CHECK(int_of(t, "R") == -1);
	CHECK(xtce_dyn_cvt_set(t, slot("R"), &d, 1,
			       XTCE_DYN_ORIGIN_DATA_SOURCE).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(int_of(t, "R") == 3);
	xtce_dyn_cvt_free(t);
}

/** A set as a packet, as a restore or with no origin is refused. */
static void set_refuses_other_origins(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_datum d = xtce_dyn_int_datum(3);
	xtce_dyn_result r;
	char msg[512];

	r = xtce_dyn_cvt_set(t, slot("Q"), &d, 1, XTCE_DYN_ORIGIN_PACKET);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_ORIGIN);
	CHECK(strstr(said(r, msg, sizeof msg), "committing the packet")
	      != NULL);
	r = xtce_dyn_cvt_set(t, slot("Q"), &d, 1, XTCE_DYN_ORIGIN_RESTORE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_ORIGIN);
	CHECK(strstr(said(r, msg, sizeof msg), "a save's") != NULL);
	r = xtce_dyn_cvt_set(t, slot("Q"), &d, 1, 99);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_ORIGIN && r.n == 99);
	CHECK(strstr(said(r, msg, sizeof msg), "99 isn't an origin") != NULL);
	CHECK(int_of(t, "Q") == -1);
	xtce_dyn_cvt_free(t);
}

/** A value the slot can't hold is refused, and the table is unchanged. */
static void set_refuses_a_value_the_slot_cant_hold(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_datum d = xtce_dyn_bytes_datum(XTCE_DYN_KIND_STR, "x", 1);
	xtce_dyn_result r;

	r = xtce_dyn_cvt_set(t, slot("Q"), &d, 1, XTCE_DYN_ORIGIN_OPERATOR);
	CHECK(r.status == XTCE_DYN_STATUS_SET);
	CHECK(r.error == XTCE_DYN_ERROR_SET_KIND);
	CHECK(int_of(t, "Q") == -1);
	CHECK(xtce_dyn_cvt_set(t, slot("Q"), NULL, 1,
			       XTCE_DYN_ORIGIN_OPERATOR).status
	      == XTCE_DYN_STATUS_ARGUMENT);
	xtce_dyn_cvt_free(t);
}

/** A commit of a scratch holding no packet is refused. */
static void commit_needs_a_packet(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_scratch *s = NULL;
	xtce_dyn_result r;
	char msg[512];

	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	r = xtce_dyn_cvt_commit(t, s, 1);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_NO_PACKET);
	CHECK(strstr(said(r, msg, sizeof msg), "nothing to commit") != NULL);
	xtce_dyn_scratch_free(s);
	xtce_dyn_cvt_free(t);
}

/** The table keeps the one value of N before its latest that H's
 * condition reads, and no more. */
static void earlier_values_come_from_the_ring(void)
{
	static const uint8_t both[] = {9, 4};
	xtce_dyn_cvt *t = table();
	xtce_dyn_scratch *s = NULL;
	xtce_dyn_table_entry e;
	xtce_dyn_result r;
	char msg[512];

	CHECK(xtce_dyn_cvt_earlier(t, slot("N"), 1, &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.state == XTCE_DYN_STATE_UNSET);
	commit_a(t, 0, 1, 10);
	commit_a(t, 0, 2, 20);
	CHECK(xtce_dyn_cvt_earlier(t, slot("N"), 1, &e, NULL, 0).status
	      == XTCE_DYN_STATUS_OK);
	CHECK(e.value.i == 1 && e.time == 10 && e.sequence == 1);
	CHECK(xtce_dyn_scratch_new(m, &s).status == XTCE_DYN_STATUS_OK);
	CHECK(xtce_dyn_unpack_with(m, container("H"), both, sizeof both, t,
				   s, NULL)
		      .status == XTCE_DYN_STATUS_OK);
	r = xtce_dyn_cvt_earlier(t, slot("N"), 2, &e, NULL, 0);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_NOT_KEPT && r.n == 2);
	said(r, msg, sizeof msg);
	CHECK(strncmp(msg, "/Cvt/N: ", 8) == 0);
	CHECK(e.state == XTCE_DYN_STATE_UNSET);
	r = xtce_dyn_cvt_earlier(t, slot("N"), 0, &e, NULL, 0);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_NOT_KEPT && r.n == 0);
	r = xtce_dyn_cvt_earlier(t, slot("Q"), 1, &e, NULL, 0);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_NOT_KEPT);
	xtce_dyn_scratch_free(s);
	xtce_dyn_cvt_free(t);
}

/** A slot of another mission is refused. */
static void another_missions_slot_is_refused(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_slot h = slot("Q");
	xtce_dyn_table_entry e;

	h.mission += 1;
	CHECK(xtce_dyn_cvt_entry(t, h, &e, NULL, 0).status
	      == XTCE_DYN_STATUS_ARGUMENT);
	CHECK(xtce_dyn_cvt_earlier(t, h, 1, &e, NULL, 0).status
	      == XTCE_DYN_STATUS_ARGUMENT);
	xtce_dyn_cvt_free(t);
}

/** Saves a table.
 *
 * @param t    The table.
 * @param len  Set to the save's bytes.
 * @return     The save, to free with free(). */
static uint8_t *save(xtce_dyn_cvt *t, size_t *len)
{
	size_t cap = xtce_dyn_cvt_save_size(t);
	uint8_t *buf = (uint8_t *)malloc(cap);

	*len = 0;
	CHECK(buf != NULL);
	if (buf != NULL)
		CHECK(xtce_dyn_cvt_save(t, buf, cap, len).status
		      == XTCE_DYN_STATUS_OK);
	CHECK(*len > 0 && *len <= cap);
	return buf;
}

/** A save restores each persistent entry with its record, of origin
 * restore, and leaves out a parameter whose persistence is false. */
static void save_and_restore(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_cvt *back = NULL;
	xtce_dyn_datum d = xtce_dyn_int_datum(6);
	xtce_dyn_table_entry e;
	uint8_t buf[8];
	uint8_t *bytes;
	size_t len;
	char why[256];
	size_t why_len = 1;

	commit_a(t, 7, 1, 100);
	CHECK(xtce_dyn_cvt_set(t, slot("V"), &d, 1,
			       XTCE_DYN_ORIGIN_OPERATOR).status
	      == XTCE_DYN_STATUS_OK);
	bytes = save(t, &len);
	CHECK(xtce_dyn_cvt_restored(m, bytes, len, &back, why,
				    sizeof why, &why_len)
		      .status == XTCE_DYN_STATUS_OK);
	CHECK(back != NULL && why_len == 0);
	if (back != NULL) {
		CHECK(xtce_dyn_cvt_entry(back, slot("Q"), &e, NULL, 0).status
		      == XTCE_DYN_STATUS_OK);
		CHECK(e.value.i == 7 && e.raw.i == 7);
		CHECK(e.origin == XTCE_DYN_ORIGIN_RESTORE);
		CHECK(e.time == 100 && e.sequence == 1);
		CHECK(xtce_dyn_cvt_entry(back, slot("T"), &e, buf, sizeof buf)
			      .status == XTCE_DYN_STATUS_OK);
		CHECK(e.value.len == 4
		      && memcmp(e.value.bytes, "abcd", 4) == 0);
		CHECK(int_of(back, "V") == -1);
		CHECK(int_of(back, "S") == 5);
	}
	free(bytes);
	xtce_dyn_cvt_free(back);
	xtce_dyn_cvt_free(t);
}

/** A buffer too small for a save is refused, saying how large it must
 * be. */
static void save_needs_room(void)
{
	xtce_dyn_cvt *t = table();
	uint8_t small[4];
	size_t len = 1;
	xtce_dyn_result r;
	char msg[512];

	commit_a(t, 7, 1, 100);
	r = xtce_dyn_cvt_save(t, small, sizeof small, &len);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_TOO_SMALL);
	CHECK(r.n > sizeof small && r.n <= xtce_dyn_cvt_save_size(t));
	CHECK(len == 0);
	CHECK(strstr(said(r, msg, sizeof msg), "save size") != NULL);
	xtce_dyn_cvt_free(t);
}

/** Restores bytes expecting a refusal.
 *
 * @param bytes  The bytes.
 * @param len    How many.
 * @param why    Where the whole message goes.
 * @param cap    Its bytes.
 * @return       The result. */
static xtce_dyn_result refused(const uint8_t *bytes, size_t len, char *why,
			       size_t cap)
{
	xtce_dyn_cvt *back = NULL;
	xtce_dyn_result r = xtce_dyn_cvt_restored(m, bytes, len, &back,
						  why, cap, NULL);

	CHECK(r.status != XTCE_DYN_STATUS_OK && back == NULL);
	xtce_dyn_cvt_free(back);
	return r;
}

/** Bytes that aren't a save of the mission's table are refused, each
 * saying why. */
static void restore_refuses_what_isnt_a_save(void)
{
	xtce_dyn_cvt *t = table();
	uint8_t *bytes;
	size_t len;
	xtce_dyn_result r;
	char why[512];
	char msg[512];

	bytes = save(t, &len);
	bytes[0] ^= 1;
	r = refused(bytes, len, why, sizeof why);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_FORMAT);
	CHECK(r.n == 0 && r.packet == XTCE_DYN_SAVE_MARK);
	CHECK(strstr(why, "at byte 0") != NULL);
	CHECK(strcmp(said(r, msg, sizeof msg), why) == 0);
	bytes[0] ^= 1;
	/* The version follows the 8 bytes of the mark. */
	bytes[8] ^= 1;
	r = refused(bytes, len, why, sizeof why);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_VERSION);
	CHECK(r.got_i == 2 && r.n != 2);
	CHECK(strstr(why, "version 2") != NULL);
	bytes[8] ^= 1;
	/* The digest follows the 2 bytes of the version. */
	bytes[10] ^= 1;
	r = refused(bytes, len, why, sizeof why);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_DIGEST);
	CHECK(strstr(why, "its digest is") != NULL);
	CHECK(strstr(said(r, msg, sizeof msg), "isn't the mission's, which is")
	      != NULL);
	bytes[10] ^= 1;
	r = refused(bytes, len - 1, why, sizeof why);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_FORMAT);
	CHECK(r.packet == XTCE_DYN_SAVE_SHORT);
	free(bytes);
	xtce_dyn_cvt_free(t);
}

/** Reads the mission as xtce_dyn_mission_read_table does, with READINGS
 * and any more readings given.
 *
 * @param more     Readings after READINGS, starting with a comma, or "".
 * @param rooms    The rooms, or NULL for none.
 * @param n_rooms  How many.
 * @param depth    The history depth.
 * @param out      Where the mission goes; NULL on failure.
 * @param msg      Where the whole message goes on failure.
 * @param cap      Its bytes.
 * @return         The result. */
static xtce_dyn_result read_table(const char *more,
				  const xtce_dyn_session_room *rooms,
				  size_t n_rooms, uint32_t depth,
				  xtce_dyn_mission **out, char *msg, size_t cap)
{
	xtce_dyn_document docs[1];
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_result r;
	char readings[256];
	size_t len = 0;

	snprintf(readings, sizeof readings, "%s%s", READINGS, more);
	docs[0] = XTCE_DYN_DOC("cvt.xtce", text, text_len);
	r = xtce_dyn_mission_read_table(docs, 1, readings, NULL, NULL, 0,
					NULL, NULL, rooms, n_rooms, depth,
					out, &why);
	msg[0] = '\0';
	if (why != NULL)
		xtce_dyn_read_error_text(why, msg, cap, &len);
	xtce_dyn_read_error_free(why);
	return r;
}

/** A save made under other --resolve-open readings is refused, naming
 * the point and both readings. */
static void restore_refuses_a_save_under_other_readings(void)
{
	xtce_dyn_cvt *t = table();
	xtce_dyn_mission *other = NULL;
	xtce_dyn_cvt *back = NULL;
	uint8_t *bytes;
	size_t len;
	xtce_dyn_result r;
	char why[1024];
	char msg[1024];

	r = read_table(",withheld-across-packets:no-value", NULL, 0,
		       XTCE_DYN_HISTORY_DEPTH, &other, msg, sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_OK);
	bytes = save(t, &len);
	r = xtce_dyn_cvt_restored(other, bytes, len, &back, why, sizeof why,
				  NULL);
	CHECK(r.status == XTCE_DYN_STATUS_TABLE && back == NULL);
	CHECK(r.error == XTCE_DYN_ERROR_CVT_READINGS);
	CHECK(r.n != SIZE_MAX);
	CHECK(strstr(why, "withheld-across-packets:no-value") != NULL);
	CHECK(strstr(why, "withheld-across-packets:reject") != NULL);
	xtce_dyn_describe(&r, other, msg, sizeof msg);
	CHECK(strstr(msg, "withheld-across-packets's") != NULL);
	free(bytes);
	xtce_dyn_cvt_free(back);
	xtce_dyn_cvt_free(t);
	xtce_dyn_mission_free(other);
}

/** The history depth bounds the earlier values a condition may read:
 * cvt.xtce reads the value of N one before the latest. */
static void history_depth_bounds_an_earlier_instance(void)
{
	xtce_dyn_mission *got = NULL;
	xtce_dyn_result r;
	char msg[2048];

	r = read_table("", NULL, 0, 1, &got, msg, sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_OK);
	xtce_dyn_mission_free(got);
	got = NULL;
	r = read_table("", NULL, 0, 0, &got, msg, sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_READ && got == NULL);
	CHECK(strstr(msg, "history_depth") != NULL);
}

/** A room for a path that names no parameter, or for one whose value
 * takes none, is refused, and so is a path given twice. */
static void rooms_are_checked(void)
{
	xtce_dyn_session_room rooms[2];
	xtce_dyn_mission *got = NULL;
	xtce_dyn_result r;
	char msg[2048];

	rooms[0].path = "/Cvt/Nope";
	rooms[0].bytes = 4;
	r = read_table("", rooms, 1, XTCE_DYN_HISTORY_DEPTH, &got, msg,
		       sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_READ && got == NULL);
	CHECK(strstr(msg, "the rooms argument names /Cvt/Nope") != NULL);
	/* T is a string with an encoding, which bounds it. */
	rooms[0].path = "/Cvt/T";
	r = read_table("", rooms, 1, XTCE_DYN_HISTORY_DEPTH, &got, msg,
		       sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_READ && got == NULL);
	CHECK(strstr(msg, "Leave /Cvt/T out") != NULL);
	rooms[1] = rooms[0];
	r = read_table("", rooms, 2, XTCE_DYN_HISTORY_DEPTH, &got, msg,
		       sizeof msg);
	CHECK(r.status == XTCE_DYN_STATUS_ARGUMENT && got == NULL);
	CHECK(r.error == XTCE_DYN_ERROR_ROOM_TWICE && r.n == 1);
	CHECK(strstr(msg, "names parameter /Cvt/T") != NULL);
}

/** Runs every test.
 *
 * @param argc  The number of arguments.
 * @param argv  The program's name and the mission's directory.
 * @return      0 if every check held, 1 otherwise. */
int main(int argc, char **argv)
{
	if (argc != 2) {
		fprintf(stderr, "usage: cvt_test MISSION_DIR\n");
		return 2;
	}
	if (!load(argv[1]) || !read_mission())
		return 1;
	new_table_holds_initial_values();
	commit_records_each_field();
	entry_bytes_go_into_the_buffer();
	wide_integer_bytes_go_into_the_buffer();
	decoding_reads_the_table();
	decoding_without_the_table_is_refused();
	measuring_reads_the_table();
	packing_reads_the_table();
	set_records_its_origin();
	read_only_is_set_by_its_data_source();
	set_refuses_other_origins();
	set_refuses_a_value_the_slot_cant_hold();
	commit_needs_a_packet();
	earlier_values_come_from_the_ring();
	another_missions_slot_is_refused();
	save_and_restore();
	save_needs_room();
	restore_refuses_what_isnt_a_save();
	restore_refuses_a_save_under_other_readings();
	history_depth_bounds_an_earlier_instance();
	rooms_are_checked();
	xtce_dyn_mission_free(m);
	free(text);
	if (failures != 0) {
		fprintf(stderr, "cvt_test: %d checks failed\n", failures);
		return 1;
	}
	printf("cvt_test: all checks passed\n");
	return 0;
}
