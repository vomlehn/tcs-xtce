/* Tests the C interface to the run-time codec on the demo mission: every
 * vector of tests/mission/vectors.txt unpacks, and packs again to the
 * bytes the generated codecs give, with the demo's custom algorithms
 * supplied as C functions; and lookups, values, alarms and a stream work
 * as the Rust tests find them.
 *
 * Usage: dyn_test MISSION_DIR */

/* scandir() and alphasort(), which read the demo's readings, are
 * POSIX.1-2008's, which -std=c11 leaves out unless asked for. */
#define _POSIX_C_SOURCE 200809L

#include <ctype.h>
#include <dirent.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "tcsxtce.h"

/** The checks that failed. */
static int failures;

/** Records a check.
 *
 * @param ok    Whether it held.
 * @param what  What it checked. */
static void check(int ok, const char *what)
{
	if (!ok) {
		fprintf(stderr, "FAIL: %s\n", what);
		failures++;
	}
}

/** Records a check that a call succeeded, with its message if not.
 *
 * @param r     What the call gave.
 * @param m     The mission it was given, or NULL.
 * @param what  What it checked.
 * @return      Whether it succeeded. */
static int ok(xtce_dyn_result r, const xtce_dyn_mission *m, const char *what)
{
	char msg[256];

	if (r.status == XTCE_DYN_STATUS_OK)
		return 1;
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	fprintf(stderr, "FAIL: %s: %s\n", what, msg);
	failures++;
	return 0;
}

/** Gets a slot's raw value, recording a failed call as ok() does.
 *
 * @param m     The mission.
 * @param s     The store.
 * @param h     The slot.
 * @param d     Where the value goes.
 * @param what  What is got, for a failure's message.
 * @return      Whether the call succeeded and the slot has a raw value
 *              (XTCE_DYN_RAW_VALUE). */
static int has_raw(const xtce_dyn_mission *m, xtce_dyn_store *s,
		   xtce_dyn_slot h, xtce_dyn_datum *d, const char *what)
{
	xtce_dyn_raw_state state = XTCE_DYN_RAW_UNSET;

	return ok(xtce_dyn_store_get_raw(m, s, h, d, &state), m, what)
	       && state == XTCE_DYN_RAW_VALUE;
}

/** Says whether the whole message of a read error holds some text, and
 * frees it.
 *
 * @param e     The read error, or NULL.
 * @param text  The text.
 * @return      Whether it holds it; 0 for no read error. */
static int read_error_says(xtce_dyn_read_error *e, const char *text)
{
	char buf[4096];
	int found;

	if (e == NULL)
		return 0;
	xtce_dyn_read_error_text(e, buf, sizeof buf, NULL);
	found = strstr(buf, text) != NULL;
	xtce_dyn_read_error_free(e);
	return found;
}

/** Reads a whole file.
 *
 * @param path  Its path.
 * @param len   Where its length goes.
 * @return      Its bytes, to free, or NULL. */
static unsigned char *slurp(const char *path, size_t *len)
{
	FILE *f = fopen(path, "rb");
	unsigned char *b;
	long n;

	if (f == NULL)
		return NULL;
	fseek(f, 0, SEEK_END);
	n = ftell(f);
	fseek(f, 0, SEEK_SET);
	b = malloc((size_t)n + 1);
	if (b != NULL && fread(b, 1, (size_t)n, f) != (size_t)n) {
		free(b);
		b = NULL;
	}
	fclose(f);
	if (b != NULL) {
		b[n] = 0;
		*len = (size_t)n;
	}
	return b;
}

/** Reads the --resolve-open readings of one file, one a line, as the
 * Makefile reads them: lines starting with # and empty lines left out,
 * the rest joined with commas.
 *
 * @param path  The file.
 * @return      The readings, to free, or NULL. */
static char *readings_in(const char *path)
{
	size_t len, i, o = 0;
	unsigned char *text;
	char *out;
	int start = 1, skip = 0;

	text = slurp(path, &len);
	if (text == NULL)
		return NULL;
	out = malloc(len + 1);
	if (out == NULL) {
		free(text);
		return NULL;
	}
	for (i = 0; i < len; i++) {
		char c = (char)text[i];

		if (start) {
			skip = c == '#' || c == '\n';
			if (!skip && o > 0)
				out[o++] = ',';
			start = 0;
		}
		if (c == '\n')
			start = 1;
		else if (!skip)
			out[o++] = c;
	}
	out[o] = '\0';
	free(text);
	return out;
}

/** Says whether a directory entry is a file of readings, by its name
 * ending in .txt.
 *
 * @param e  The entry.
 * @return   Nonzero if it is. */
static int is_readings_file(const struct dirent *e)
{
	size_t n = strlen(e->d_name);

	return n > 4 && strcmp(e->d_name + n - 4, ".txt") == 0;
}

/** Joins more --resolve-open readings to some, after a comma, in room
 * sized from both: the demo's readings grow as issues are added, and
 * outgrew the fixed buffers that once held them.
 *
 * @param readings  The readings.
 * @param more      The readings to add.
 * @return          The joined readings, to free, or NULL. */
static char *readings_with(const char *readings, const char *more)
{
	size_t n = strlen(readings) + 1 + strlen(more) + 1;
	char *out = malloc(n);

	if (out != NULL)
		snprintf(out, n, "%s,%s", readings, more);
	return out;
}

/** Reads the --resolve-open readings a mission is read with, as the
 * Makefile reads them: from a file of one reading a line, or from every
 * *.txt file of a directory, in the order of their names (the demo's,
 * one file an issue); lines starting with # and empty lines left out,
 * the rest joined with commas.
 *
 * @param dir   The directory of the demo mission's files.
 * @param name  The file or directory there, such as demo-resolve-open.
 * @return      The readings, to free, or NULL. */
static char *readings_of(const char *dir, const char *name)
{
	char path[4096], file[4096 + 256];
	struct dirent **list;
	char *out, *one, *both;
	int n, i, failed = 0;

	snprintf(path, sizeof path, "%s/%s", dir, name);
	n = scandir(path, &list, is_readings_file, alphasort);
	if (n < 0)
		return readings_in(path);
	out = calloc(1, 1);
	failed = out == NULL;
	for (i = 0; i < n; i++) {
		if (!failed) {
			snprintf(file, sizeof file, "%s/%s", path,
				 list[i]->d_name);
			one = readings_in(file);
			if (one == NULL) {
				failed = 1;
			} else if (one[0] == '\0') {
				free(one);
			} else if (out[0] == '\0') {
				free(out);
				out = one;
			} else {
				both = readings_with(out, one);
				free(one);
				free(out);
				out = both;
				failed = out == NULL;
			}
		}
		free(list[i]);
	}
	free(list);
	if (failed) {
		free(out);
		return NULL;
	}
	return out;
}

/** Reads hexadecimal.
 *
 * @param h    The digits, ended by a space, a NUL or a newline.
 * @param out  Where the bytes go.
 * @param cap  The room there.
 * @return     How many bytes. */
static size_t unhex(const char *h, unsigned char *out, size_t cap)
{
	size_t n = 0;
	unsigned int x;

	while (n < cap && sscanf(h, "%2x", &x) == 1 && h[0] != ' ') {
		out[n++] = (unsigned char)x;
		h += 2;
	}
	return n;
}

/* --- the demo's custom algorithms, as examples/packet_tool.rs has them */

/** Gives an input as a number, as the demo's algorithms take them.
 *
 * @param in  The inputs.
 * @param i   The input's place.
 * @return    The number: a Constant's text read as one, a boolean as 0
 *            or 1, and NaN for an absent input or one that is no
 *            number. */
static double number(const xtce_dyn_inputs *in, size_t i)
{
	xtce_dyn_input at = xtce_dyn_input_at(i);
	xtce_dyn_datum d;
	uint8_t wide[16];
	char text[64], *end;
	double x;
	bool has = false;

	if (xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has).status
		    != XTCE_DYN_STATUS_OK
	    || !has)
		return NAN;
	switch (d.kind) {
	case XTCE_DYN_KIND_INT:
	case XTCE_DYN_KIND_ENUM:
		return (double)d.i;
	case XTCE_DYN_KIND_FLOAT:
	case XTCE_DYN_KIND_TIME:
		return d.f;
	case XTCE_DYN_KIND_BOOL:
		return d.b ? 1.0 : 0.0;
	case XTCE_DYN_KIND_STR:
		/* All of the text must be the number: 10O is no number. */
		if (d.len == 0 || d.len >= sizeof text)
			return NAN;
		memcpy(text, d.bytes, d.len);
		text[d.len] = 0;
		x = strtod(text, &end);
		return *end == 0 && !isspace((unsigned char)text[0]) ? x : NAN;
	default:
		return NAN;
	}
}


/** Whether check_inputs has run, on IsEven's first call. */
static int inputs_checked;

/** Checks what the calls that read a custom algorithm's inputs give for
 * IsEven's: HkA alone.
 *
 * @param in  The inputs. */
static void check_inputs(const xtce_dyn_inputs *in)
{
	xtce_dyn_input at = xtce_dyn_input_at(0), deep;
	xtce_dyn_datum d;
	xtce_bytes_ref name;
	xtce_dyn_result r;
	uint8_t wide[16];
	size_t i = 1, n = 1;
	bool has = false;

	check(xtce_dyn_inputs_len(in) == 1, "IsEven has one input");
	ok(xtce_dyn_inputs_name(in, 0, &name, &has), NULL, "an input's name");
	check(has && name.len == 3 && memcmp(name.ptr, "HkA", 3) == 0,
	      "IsEven's input is HkA");
	ok(xtce_dyn_inputs_name(in, 1, &name, &has), NULL, "no input's name");
	check(!has && name.len == 0, "IsEven has no second input");
	ok(xtce_dyn_inputs_index(in, "HkA", &i, &has), NULL, "an input found");
	check(has && i == 0, "IsEven's input HkA is its first");
	r = xtce_dyn_inputs_index(in, NULL, &i, &has);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_BAD_NAME,
	      "no input is found by a NULL name");
	ok(xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has), NULL,
	   "an input's value");
	check(has && d.kind == XTCE_DYN_KIND_INT, "HkA is given as an integer");
	ok(xtce_dyn_input_len(in, &at, &n, &has), NULL, "a single value's len");
	check(has && n == 0, "a single value has no elements");
	deep = at;
	deep.depth = XTCE_DYN_INPUT_DEPTH;
	r = xtce_dyn_input_child(&deep, 0, &deep);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_INPUT_DEPTH,
	      "a place can take no more than XTCE_DYN_INPUT_DEPTH steps");
	ok(xtce_dyn_input_child(&at, 0, &deep), NULL, "a step into a value");
	r = xtce_dyn_input_get(in, &deep, wide, sizeof wide, &d, &has);
	check(r.status == XTCE_DYN_STATUS_OK && !has,
	      "a single value has no element to give");
}

/** Whether the first input is even; on its first call, checks its
 * inputs with check_inputs.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives whether it is.
 * @return     True: it can always say. */
static bool is_even(void *ctx, const xtce_dyn_inputs *in, bool *out)
{
	(void)ctx;
	if (!inputs_checked) {
		inputs_checked = 1;
		check_inputs(in);
	}
	*out = (long long)number(in, 0) % 2 == 0;
	return true;
}

/** Whether MinMax has been called, and its inputs checked. */
static int min_max_checked;

/** Checks what the calls that read a custom algorithm's inputs give for
 * MinMax's: HkA, HkC and the Constant ten, "10".
 *
 * @param in  The inputs. */
static void check_min_max_inputs(const xtce_dyn_inputs *in)
{
	xtce_dyn_input at = xtce_dyn_input_at(2);
	xtce_dyn_datum d;
	xtce_bytes_ref name;
	uint8_t wide[16];
	size_t i = 0;
	bool has = false;

	check(xtce_dyn_inputs_len(in) == 3, "MinMax has three inputs");
	ok(xtce_dyn_inputs_name(in, 1, &name, &has), NULL, "an input's name");
	check(has && name.len == 3 && memcmp(name.ptr, "HkC", 3) == 0,
	      "MinMax's second input is HkC");
	ok(xtce_dyn_inputs_index(in, "ten", &i, &has), NULL, "an input found");
	check(has && i == 2, "MinMax's input ten is its third");
	ok(xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has), NULL,
	   "a Constant's value");
	check(has && d.kind == XTCE_DYN_KIND_STR && d.len == 2
		      && memcmp(d.bytes, "10", 2) == 0,
	      "a Constant is given as its text");
}

/** The least and greatest inputs.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Where the two go.
 * @param m    The room there.
 * @return     True. */
static bool min_max(void *ctx, const xtce_dyn_inputs *in, double *out,
		    size_t m)
{
	size_t i, n = xtce_dyn_inputs_len(in);

	(void)ctx;
	(void)m;
	if (!min_max_checked) {
		min_max_checked = 1;
		check_min_max_inputs(in);
	}
	out[0] = number(in, 0);
	out[1] = out[0];
	for (i = 1; i < n; i++) {
		double v = number(in, i);

		out[0] = v < out[0] ? v : out[0];
		out[1] = v > out[1] ? v : out[1];
	}
	return true;
}

/** Adds up the integers at a place among the inputs and every place
 * inside it: an array's elements and an aggregate's members.
 *
 * @param in   The inputs.
 * @param at   The place.
 * @param sum  Where the sum is added to.
 * @return     Whether every value there is an integer. */
static bool add_ints(const xtce_dyn_inputs *in, const xtce_dyn_input *at,
		     double *sum)
{
	xtce_dyn_input child;
	xtce_dyn_datum d;
	uint8_t wide[16];
	size_t k, n = 0;
	bool has = false;
	xtce_dyn_result r;

	r = xtce_dyn_input_get(in, at, wide, sizeof wide, &d, &has);
	if (r.status == XTCE_DYN_STATUS_OK)
		return has && d.kind == XTCE_DYN_KIND_INT
		       && (*sum += (double)d.i, true);
	if (r.error != XTCE_DYN_ERROR_NO_SCALAR
	    || xtce_dyn_input_len(in, at, &n, &has).status
		       != XTCE_DYN_STATUS_OK)
		return false;
	for (k = 0; k < n; k++)
		if (xtce_dyn_input_child(at, k, &child).status
			    != XTCE_DYN_STATUS_OK
		    || !add_ints(in, &child, sum))
			return false;
	return true;
}

/** The demo's Total: the sum of its inputs, b as 1000 when it is absent,
 * the answer as the length of its text and the code as its bytes' sum.
 *
 * @param ctx  Unused.
 * @param in   The inputs: a, b, items, probe, answer, code and two.
 * @param out  Where the sum goes.
 * @param m    The room there.
 * @return     Whether every input is as Total expects. */
static bool total(void *ctx, const xtce_dyn_inputs *in, double *out,
		  size_t m)
{
	static const char *const ints[] = {"a", "items", "probe"};
	xtce_dyn_input at;
	xtce_dyn_datum d;
	uint8_t wide[16];
	double sum = 0.0;
	size_t i, k;
	bool has = false;

	(void)ctx;
	(void)m;
	for (k = 0; k < 3; k++) {
		if (xtce_dyn_inputs_index(in, ints[k], &i, &has).status
			    != XTCE_DYN_STATUS_OK
		    || !has)
			return false;
		at = xtce_dyn_input_at(i);
		if (!add_ints(in, &at, &sum))
			return false;
	}
	xtce_dyn_inputs_index(in, "b", &i, &has);
	at = xtce_dyn_input_at(i);
	xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has);
	sum += has ? (double)d.i : 1000.0;
	xtce_dyn_inputs_index(in, "answer", &i, &has);
	at = xtce_dyn_input_at(i);
	xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has);
	if (!has || d.kind != XTCE_DYN_KIND_STR)
		return false;
	sum += (double)d.len;
	xtce_dyn_inputs_index(in, "code", &i, &has);
	at = xtce_dyn_input_at(i);
	xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has);
	if (!has || d.kind != XTCE_DYN_KIND_BINARY)
		return false;
	for (k = 0; k < d.len; k++)
		sum += d.bytes[k];
	xtce_dyn_inputs_index(in, "two", &i, &has);
	sum += number(in, i);
	*out = sum;
	return !isnan(sum);
}

/** The first input's alarm level, in bands of 50.
 *
 * @param ctx  Unused.
 * @param in   The inputs.
 * @param out  Receives the level.
 * @return     True: it can always give one. */
static bool bands(void *ctx, const xtce_dyn_inputs *in, uint8_t *out)
{
	(void)ctx;
	*out = (uint8_t)(number(in, 0) / 50.0);
	return true;
}

/** Twice the sum of the bytes covered.
 *
 * @param ctx    Unused.
 * @param d      The data.
 * @param len    Its bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the checksum.
 * @return       True: it can always compute it. */
static bool twice(void *ctx, const uint8_t *d, size_t len, size_t start,
		  size_t end, uint64_t *out)
{
	uint64_t s = 0;
	size_t i;

	(void)ctx;
	(void)len;
	for (i = start / 8; i < end / 8; i++)
		s += d[i];
	*out = 2 * s;
	return true;
}

/** Doubles every byte.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      True. */
static bool expand(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		   size_t cap, size_t *made)
{
	size_t i;

	(void)ctx;
	*made = 2 * n;
	if (2 * n > cap)
		return true;
	for (i = 0; i < n; i++) {
		out[2 * i] = b[i];
		out[2 * i + 1] = b[i];
	}
	return true;
}

/** Takes every other byte; nothing when a pair differs.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param took  Where the bytes taken go.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      Whether they decode. */
static bool shrink(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		   size_t cap, size_t *took, size_t *made)
{
	size_t i;

	(void)ctx;
	if (n % 2 != 0)
		return false;
	for (i = 0; i < n; i += 2)
		if (b[i] != b[i + 1])
			return false;
	*took = n;
	*made = n / 2;
	if (n / 2 > cap)
		return true;
	for (i = 0; i < n / 2; i++)
		out[i] = b[2 * i];
	return true;
}

/** XORs every byte with 0x5A.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param made  Where the bytes made go.
 * @return      True. */
static bool mask(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		 size_t cap, size_t *made)
{
	size_t i;

	(void)ctx;
	for (i = 0; i < n && i < cap; i++)
		out[i] = b[i] ^ 0x5A;
	*made = n;
	return true;
}

/** XORs every byte with 0x5A, decoding.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param took  Where the bytes taken go.
 * @param made  Where the bytes made go.
 * @return      True. */
static bool unmask(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		   size_t cap, size_t *took, size_t *made)
{
	size_t i;

	(void)ctx;
	for (i = 0; i < n && i < cap; i++)
		out[i] = b[i] ^ 0x5A;
	*took = n;
	*made = n;
	return true;
}

/** Frames bytes with their length.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      Whether they encode: no more than 255. */
static bool stuff(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		  size_t cap, size_t *made)
{
	(void)ctx;
	if (n > 255)
		return false;
	*made = n + 1;
	if (n + 1 > cap)
		return true;
	out[0] = (uint8_t)n;
	memcpy(out + 1, b, n);
	return true;
}

/** Takes bytes framed with their length.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param took  Where the bytes taken go.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      Whether they decode. */
static bool unstuff(void *ctx, const uint8_t *b, size_t n, uint8_t *out,
		    size_t cap, size_t *took, size_t *made)
{
	size_t k;

	(void)ctx;
	if (n == 0)
		return false;
	k = b[0];
	if (n <= k)
		return false;
	*took = k + 1;
	*made = k;
	if (k > cap)
		return true;
	memcpy(out, b + 1, k);
	return true;
}

/** Seconds as whole milliseconds.
 *
 * @param s   The seconds.
 * @param ms  Where the milliseconds go.
 * @return    Whether they lie in 0 to 2^32 - 1. */
static bool to_ms(double s, uint32_t *ms)
{
	double v = s * 1000.0 + 0.5;

	v = v < 0 ? -1 : (double)(long long)v;
	if (!(v >= 0.0 && v < 4294967296.0))
		return false;
	*ms = (uint32_t)v;
	return true;
}

/** Reads milliseconds in four bytes.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param took  Where the bytes taken go.
 * @param s     Where the seconds go.
 * @return      Whether there are four. */
static bool ms_from(void *ctx, const uint8_t *b, size_t n, size_t *took,
		    double *s)
{
	(void)ctx;
	if (n < 4)
		return false;
	*took = 4;
	*s = (double)((uint32_t)b[0] << 24 | (uint32_t)b[1] << 16
		      | (uint32_t)b[2] << 8 | b[3]) / 1000.0;
	return true;
}

/** Writes milliseconds in four bytes.
 *
 * @param ctx   Unused.
 * @param s     The seconds.
 * @param out   Where the bytes go.
 * @param cap   The room there.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      Whether the seconds encode. */
static bool ms_to(void *ctx, double s, uint8_t *out, size_t cap,
		  size_t *made)
{
	uint32_t v;

	(void)ctx;
	if (!to_ms(s, &v))
		return false;
	*made = 4;
	if (cap < 4)
		return true;
	out[0] = (uint8_t)(v >> 24);
	out[1] = (uint8_t)(v >> 16);
	out[2] = (uint8_t)(v >> 8);
	out[3] = (uint8_t)v;
	return true;
}

/** Reads milliseconds in a varint.
 *
 * @param ctx   Unused.
 * @param b     The bytes.
 * @param n     How many.
 * @param took  Where the bytes taken go.
 * @param s     Where the seconds go.
 * @return      Whether a varint ends in five bytes. */
static bool var_from(void *ctx, const uint8_t *b, size_t n, size_t *took,
		     double *s)
{
	uint64_t v = 0;
	size_t i;

	(void)ctx;
	for (i = 0; i < n && i < 5; i++) {
		v |= (uint64_t)(b[i] & 0x7F) << (7 * i);
		if ((b[i] & 0x80) == 0) {
			*took = i + 1;
			*s = (double)v / 1000.0;
			return true;
		}
	}
	return false;
}

/** Writes milliseconds in a varint.
 *
 * @param ctx   Unused.
 * @param s     The seconds.
 * @param out   Where the bytes go.
 * @param cap   The room there.
 * @param made  Where the bytes made, or the room needed, go.
 * @return      Whether the seconds encode. */
static bool var_to(void *ctx, double s, uint8_t *out, size_t cap,
		   size_t *made)
{
	uint32_t v;
	uint8_t buf[5];
	size_t n = 0;

	(void)ctx;
	if (!to_ms(s, &v))
		return false;
	while (v >= 0x80) {
		buf[n++] = (uint8_t)((v & 0x7F) | 0x80);
		v >>= 7;
	}
	buf[n++] = (uint8_t)v;
	*made = n;
	if (n <= cap)
		memcpy(out, buf, n);
	return true;
}

/** XORs each byte with a key, giving the codec what it decodes in
 * pieces: what each XOR stream decoder of the demo does.
 *
 * @param key  The key.
 * @param b    The bytes.
 * @param n    How many. */
static void xor_pieces(uint8_t key, const uint8_t *b, size_t n)
{
	uint8_t buf[64];
	size_t i, k;

	for (i = 0; i < n; i += k) {
		for (k = 0; k < sizeof buf && i + k < n; k++)
			buf[k] = b[i + k] ^ key;
		check(xtce_dyn_emit(buf, k), "a decoder is running");
	}
}

/** XORs each byte with 0x55, giving the codec what it decodes in
 * pieces.
 *
 * @param ctx  Unused.
 * @param b    The bytes.
 * @param n    How many.
 * @return     True: it can always descramble. */
static bool descramble(void *ctx, const uint8_t *b, size_t n)
{
	(void)ctx;
	xor_pieces(0x55, b, n);
	return true;
}

/** Flips a bit.
 *
 * @param ctx  Unused.
 * @param bit  The bit.
 * @param out  Where the other bit goes.
 * @return     True: it always answers. */
static bool invert(void *ctx, uint8_t bit, uint8_t *out)
{
	(void)ctx;
	*out = bit ^ 1;
	return true;
}

/** XORs each byte with the Constant mask it is given, 0x0F, giving the
 * codec what it decodes in pieces: the demo's Unveil.
 *
 * @param ctx  Unused.
 * @param in   Its Constants: the mask.
 * @param b    The bytes.
 * @param n    How many.
 * @return     True: it can always unveil. */
static bool unveil(void *ctx, const xtce_dyn_inputs *in, const uint8_t *b,
		   size_t n)
{
	(void)ctx;
	xor_pieces((uint8_t)number(in, 0), b, n);
	return true;
}

/** XORs a bit with the Constant ones it is given, 1: the demo's Turn.
 *
 * @param ctx  Unused.
 * @param in   Its Constants: ones.
 * @param bit  The bit.
 * @param out  Where the bit once inverted goes.
 * @return     True: it always answers. */
static bool turn(void *ctx, const xtce_dyn_inputs *in, uint8_t bit,
		 uint8_t *out)
{
	(void)ctx;
	*out = bit ^ (uint8_t)number(in, 0);
	return true;
}

/** Counts the contexts freed. */
static int freed;

/** Frees a context: counts it.
 *
 * @param ctx  The context. */
static void free_ctx(void *ctx)
{
	(void)ctx;
	freed++;
}

/** Supplies the demo mission's custom algorithms.
 *
 * @param m  The mission. */
static void set_algorithms(xtce_dyn_mission *m)
{
	xtce_dyn_result r;
	char msg[128], why[256];
	size_t len = 0;

	ok(xtce_dyn_set_criterion(m, "IsEven", is_even, NULL, free_ctx,
				  NULL, 0, NULL), m, "IsEven");
	ok(xtce_dyn_set_outputs(m, "MinMax", min_max, NULL, NULL,
				NULL, 0, NULL), m, "MinMax");
	ok(xtce_dyn_set_alarm(m, "Bands", bands, NULL, NULL,
			      NULL, 0, NULL), m, "Bands");
	ok(xtce_dyn_set_outputs(m, "Total", total, NULL, NULL,
				NULL, 0, NULL), m, "Total");
	ok(xtce_dyn_set_checksum(m, "Twice", twice, NULL, NULL,
				 NULL, 0, NULL), m, "Twice");
	ok(xtce_dyn_set_binary_to(m, "Expand", expand, NULL, NULL,
				  NULL, 0, NULL), m, "Expand");
	ok(xtce_dyn_set_binary_from(m, "Shrink", shrink, NULL, NULL,
				    NULL, 0, NULL), m, "Shrink");
	ok(xtce_dyn_set_binary_to(m, "Mask", mask, NULL, NULL,
				  NULL, 0, NULL), m, "Mask");
	ok(xtce_dyn_set_binary_from(m, "Unmask", unmask, NULL, NULL,
				    NULL, 0, NULL), m, "Unmask");
	ok(xtce_dyn_set_binary_to(m, "Stuff", stuff, NULL, NULL,
				  NULL, 0, NULL), m, "Stuff");
	ok(xtce_dyn_set_binary_from(m, "Unstuff", unstuff, NULL, NULL,
				    NULL, 0, NULL), m, "Unstuff");
	ok(xtce_dyn_set_time_from(m, "MsFrom", ms_from, NULL, NULL,
				  NULL, 0, NULL), m, "MsFrom");
	ok(xtce_dyn_set_time_to(m, "MsTo", ms_to, NULL, NULL,
				NULL, 0, NULL), m, "MsTo");
	ok(xtce_dyn_set_time_from(m, "VarFrom", var_from, NULL, NULL,
				  NULL, 0, NULL), m, "VarFrom");
	ok(xtce_dyn_set_time_to(m, "VarTo", var_to, NULL, NULL,
				NULL, 0, NULL), m, "VarTo");
	ok(xtce_dyn_set_stream_decode(m, "Descramble", descramble, NULL, NULL,
				      NULL, 0, NULL), m, "Descramble");
	ok(xtce_dyn_set_bit_invert(m, "Invert", invert, NULL, NULL,
				   NULL, 0, NULL), m, "Invert");
	/* Turn has Constants, so it must be given them. */
	r = xtce_dyn_set_bit_invert(m, "Turn", invert, NULL, NULL,
				    why, sizeof why, &len);
	check(r.status != XTCE_DYN_STATUS_OK
	      && strstr(why, "xtce_dyn_set_bit_invert_in") != NULL, why);
	ok(xtce_dyn_set_stream_decode_in(m, "Unveil", unveil, NULL, NULL,
					 NULL, 0, NULL), m, "Unveil");
	ok(xtce_dyn_set_bit_invert_in(m, "Turn", turn, NULL, NULL,
				      NULL, 0, NULL), m, "Turn");
	r = xtce_dyn_set_criterion(m, "/Demo/Nothing", is_even, NULL, NULL,
				   why, sizeof why, &len);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_LOOKUP
	      && r.error == XTCE_DYN_ERROR_NOT_FOUND
	      && strcmp(msg, "no such algorithm") == 0,
	      "an algorithm the mission lacks");
	check(strstr(why, "/Demo/Nothing") != NULL && len == strlen(why),
	      why);
}

/** Checks that the run-time codec refuses an enumerated value that no
 * label lists, the Targets packet's mode of 40, unless --resolve-open
 * unlisted-enum:accept was given.
 *
 * @param docs      The demo mission's document.
 * @param readings  The readings it is read with, which give
 *                  unlisted-enum:runtime-error. */
static void run_unlisted(xtce_dyn_document *docs, const char *readings)
{
	static const char *hex =
		"0904c02a001c0064ff9c02102616c70686100000affec34f2800ffff"
		"00010f0007fff9";
	char *accept;
	const char *flags[2];
	unsigned char data[64];
	size_t n = unhex(hex, data, sizeof data);
	int i;

	/* The mission's alarms on enumerations whose encodings hold values
	 * no label lists take defaultAlarmLevel, as tcs-xtce 0 read them
	 * (undefined 46). */
	accept = readings_with(readings,
		"unlisted-enum:accept,unlisted-enum-alarm:default-level");
	check(accept != NULL, "room for the readings that accept");
	if (accept == NULL)
		return;
	flags[0] = readings;
	flags[1] = accept;

	for (i = 0; i < 2; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_scratch *scratch = NULL;
		xtce_dyn_node root, got;
		xtce_dyn_result r;
		char msg[128];

		if (!ok(xtce_dyn_mission_read_resolved(docs, 1, flags[i],
						       &m, NULL),
			NULL, flags[i]))
			continue;
		ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
		ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Demo/CCSDSPacket",
				      &root, NULL, 0, NULL),
		   m, "the telemetry root");
		r = xtce_dyn_unpack(m, root, data, n, scratch, &got);
		xtce_dyn_describe(&r, m, msg, sizeof msg);
		if (i == 0)
			check(r.status != XTCE_DYN_STATUS_OK
			      && strstr(msg, "not a value") != NULL,
			      "a mode no label lists is refused");
		else
			check(r.status == XTCE_DYN_STATUS_OK,
			      "a mode no label lists is accepted");
		xtce_dyn_scratch_free(scratch);
		xtce_dyn_mission_free(m);
	}
	free(accept);
}

/** Shows values as their types' NumberFormats ask (incomplete 11): Volts,
 * a float shown with no fraction digits, under
 * --resolve-open number-format-rounding:half-even, so 2.5 is 2 and 3.5
 * is 4; Count, shown with five digits, so 42 is 00042; and Plain, with
 * no ToString.  NaN and too small a buffer are refused. */
static void run_number_format(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Nf\"><TelemetryMetaData><ParameterTypeSet>\n"
		"<FloatParameterType name=\"Volts\" sizeInBits=\"64\">"
		"<FloatDataEncoding sizeInBits=\"64\"/><ToString>"
		"<NumberFormat maximumFractionDigits=\"0\"/></ToString>"
		"</FloatParameterType>\n"
		"<IntegerParameterType name=\"Count\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"16\"/><ToString>"
		"<NumberFormat minimumIntegerDigits=\"5\"/></ToString>"
		"</IntegerParameterType>\n"
		"<IntegerParameterType name=\"Plain\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"</ParameterTypeSet>\n<ParameterSet>"
		"<Parameter name=\"V\" parameterTypeRef=\"Volts\"/>"
		"<Parameter name=\"N\" parameterTypeRef=\"Count\"/>"
		"<Parameter name=\"P\" parameterTypeRef=\"Plain\"/>"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>\n";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_type volts, count, plain;
	xtce_dyn_datum v;
	xtce_dyn_result r;
	char text[16];
	size_t len = 0;

	docs[0] = XTCE_DYN_DOC("nf.xtce", doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(
			docs, 1, "number-format-rounding:half-even", &m, NULL),
		NULL, "read the NumberFormat mission"))
		return;
	ok(xtce_dyn_parameter_type(m, xtce_dyn_top(m), "/Nf/Volts", &volts,
				   NULL, 0, NULL),
	   m, "Volts");
	ok(xtce_dyn_parameter_type(m, xtce_dyn_top(m), "/Nf/Count", &count,
				   NULL, 0, NULL),
	   m, "Count");
	ok(xtce_dyn_parameter_type(m, xtce_dyn_top(m), "/Nf/Plain", &plain,
				   NULL, 0, NULL),
	   m, "Plain");
	memset(&v, 0, sizeof v);
	v.kind = XTCE_DYN_KIND_FLOAT;
	v.f = 2.5;
	ok(xtce_dyn_type_format(m, volts, &v, text, sizeof text, &len), m,
	   "format 2.5");
	check(len == 1 && strcmp(text, "2") == 0, "2.5 is shown as 2");
	v.f = 3.5;
	ok(xtce_dyn_type_format(m, volts, &v, text, sizeof text, &len), m,
	   "format 3.5");
	check(strcmp(text, "4") == 0, "3.5 is shown as 4");
	v.f = NAN;
	r = xtce_dyn_type_format(m, volts, &v, text, sizeof text, &len);
	check(r.error == XTCE_DYN_ERROR_FORMAT
	      && r.packet == XTCE_PK_UNFORMATTABLE && text[0] == 0,
	      "NaN is refused");
	{
		char msg[256];

		xtce_dyn_describe(&r, m, msg, sizeof msg);
		check(strstr(msg, "NaN") != NULL, "the message names NaN");
	}
	v.kind = XTCE_DYN_KIND_INT;
	v.i = 42;
	ok(xtce_dyn_type_format(m, count, &v, text, sizeof text, &len), m,
	   "format 42");
	check(strcmp(text, "00042") == 0, "42 is shown as 00042");
	r = xtce_dyn_type_format(m, count, &v, text, 5, &len);
	check(r.error == XTCE_DYN_ERROR_FORMAT
	      && r.packet == XTCE_PK_NO_SPACE, "too small a buffer");
	r = xtce_dyn_type_format(m, plain, &v, text, sizeof text, &len);
	check(r.error == XTCE_DYN_ERROR_NO_FORMAT, "Plain has no format");
	v.kind = XTCE_DYN_KIND_BOOL;
	r = xtce_dyn_type_format(m, count, &v, text, sizeof text, &len);
	check(r.error == XTCE_DYN_ERROR_NO_FORMAT, "a bool isn't a number");
	xtce_dyn_mission_free(m);
}

/** Gives the Units of a slot's type (xtce_dyn_unit_count, xtce_dyn_unit
 * and xtce_dyn_unit_text): Plain's Unit gives no attributes, so it has
 * the schema's defaults, power 1, factor "1" and form calibrated, and no
 * description; Given's gives them all; Accel's three keep their order;
 * Derived inherits its base type's; None has none.  A place past the
 * last Unit, a text that isn't a Unit's and too small a buffer are
 * refused or cut short as the other texts are. */
static void run_units(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"U\"><TelemetryMetaData><ParameterTypeSet>\n"
		"<IntegerParameterType name=\"Plain\">"
		"<UnitSet><Unit>m</Unit></UnitSet>"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"<FloatParameterType name=\"Given\"><UnitSet>"
		"<Unit power=\"-2\" factor=\"1E3\" description=\"per area\""
		" form=\"raw\">m</Unit></UnitSet>"
		"<FloatDataEncoding sizeInBits=\"32\"/></FloatParameterType>\n"
		"<FloatParameterType name=\"Accel\"><UnitSet>"
		"<Unit>m</Unit><Unit power=\"-2\" form=\"uncalibrated\">s"
		"</Unit><Unit factor=\"0.5\" description=\"\">kg</Unit>"
		"</UnitSet>"
		"<FloatDataEncoding sizeInBits=\"32\"/></FloatParameterType>\n"
		"<IntegerParameterType name=\"Derived\" baseType=\"Plain\"/>\n"
		"<IntegerParameterType name=\"None\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"</ParameterTypeSet>\n<ParameterSet>"
		"<Parameter name=\"PlainP\" parameterTypeRef=\"Plain\"/>"
		"<Parameter name=\"GivenP\" parameterTypeRef=\"Given\"/>"
		"<Parameter name=\"AccelP\" parameterTypeRef=\"Accel\"/>"
		"<Parameter name=\"DerivedP\" parameterTypeRef=\"Derived\"/>"
		"<Parameter name=\"NoneP\" parameterTypeRef=\"None\"/>"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>\n";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_slot plain, given, accel, derived, none;
	xtce_dyn_unit_info u;
	xtce_dyn_result r;
	char text[32];
	size_t len = 0;

	docs[0] = XTCE_DYN_DOC("units.xtce", doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, NULL, &m, NULL), NULL,
		"read the units mission"))
		return;
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/U/PlainP", &plain, NULL,
			      0, NULL),
	   m, "PlainP");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/U/GivenP", &given, NULL,
			      0, NULL),
	   m, "GivenP");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/U/AccelP", &accel, NULL,
			      0, NULL),
	   m, "AccelP");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/U/DerivedP", &derived,
			      NULL, 0, NULL),
	   m, "DerivedP");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/U/NoneP", &none, NULL, 0,
			      NULL),
	   m, "NoneP");

	check(xtce_dyn_unit_count(m, plain) == 1, "Plain has one Unit");
	check(ok(xtce_dyn_unit(m, plain, 0, &u), m, "Plain's Unit")
	      && u.power == 1.0 && u.form == XTCE_DYN_UNIT_FORM_CALIBRATED
	      && !u.has_description,
	      "Plain's Unit has the schema's defaults");
	check(ok(xtce_dyn_unit_text(m, plain, 0, XTCE_DYN_TEXT_UNIT, text,
				    sizeof text, &len),
		 m, "Plain's Unit's text")
	      && len == 1 && strcmp(text, "m") == 0, "Plain is in m");
	check(ok(xtce_dyn_unit_text(m, plain, 0, XTCE_DYN_TEXT_FACTOR, text,
				    sizeof text, &len),
		 m, "Plain's factor")
	      && strcmp(text, "1") == 0, "Plain's factor is 1");
	check(ok(xtce_dyn_unit_text(m, plain, 0, XTCE_DYN_TEXT_DESCRIPTION,
				    text, sizeof text, &len),
		 m, "Plain's description")
	      && len == 0 && text[0] == 0, "Plain has no description");

	check(ok(xtce_dyn_unit(m, given, 0, &u), m, "Given's Unit")
	      && u.power == -2.0 && u.form == XTCE_DYN_UNIT_FORM_RAW
	      && u.has_description,
	      "Given's Unit keeps its power and form");
	check(ok(xtce_dyn_unit_text(m, given, 0, XTCE_DYN_TEXT_FACTOR, text,
				    sizeof text, &len),
		 m, "Given's factor")
	      && strcmp(text, "1E3") == 0, "Given's factor is 1E3 as written");
	check(ok(xtce_dyn_unit_text(m, given, 0, XTCE_DYN_TEXT_DESCRIPTION,
				    text, sizeof text, &len),
		 m, "Given's description")
	      && strcmp(text, "per area") == 0, "Given's description");

	check(xtce_dyn_unit_count(m, accel) == 3, "Accel has three Units");
	check(ok(xtce_dyn_unit_text(m, accel, 1, XTCE_DYN_TEXT_UNIT, text,
				    sizeof text, &len),
		 m, "Accel's second Unit")
	      && strcmp(text, "s") == 0, "Accel's Units keep their order");
	check(ok(xtce_dyn_unit(m, accel, 1, &u), m, "Accel's s")
	      && u.form == XTCE_DYN_UNIT_FORM_UNCALIBRATED,
	      "Accel's s is uncalibrated");
	check(ok(xtce_dyn_unit(m, accel, 2, &u), m, "Accel's kg")
	      && u.has_description,
	      "an empty description is told from none");

	check(xtce_dyn_unit_count(m, derived) == 1
	      && ok(xtce_dyn_unit_text(m, derived, 0, XTCE_DYN_TEXT_UNIT,
				       text, sizeof text, &len),
		    m, "Derived's Unit")
	      && strcmp(text, "m") == 0,
	      "Derived inherits its base type's Unit");
	check(xtce_dyn_unit_count(m, none) == 0, "None has no Units");

	r = xtce_dyn_unit(m, plain, 1, &u);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_UNIT,
	      "a place past the last Unit is refused");
	r = xtce_dyn_unit_text(m, plain, 0, XTCE_DYN_TEXT_TIME, text,
			       sizeof text, &len);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_TEXT,
	      "a text that isn't a Unit's is refused");
	check(ok(xtce_dyn_unit_text(m, given, 0, XTCE_DYN_TEXT_DESCRIPTION,
				    text, 4, &len),
		 m, "a short buffer")
	      && len == 8 && strcmp(text, "per") == 0,
	      "a text is cut short to fit, its whole length given");
	xtce_dyn_mission_free(m);
}

/* A mission with an item of each kind the metadata covers, for
 * run_metadata: each attribute left out in one place and given in
 * another. */
static const char metadata_doc[] =
	"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
	" name=\"M\" systemType=\"assetGroup\" assetType=\"fleet\">"
	"<AncillaryDataSet><AncillaryData name=\"owner\">ops"
	"</AncillaryData></AncillaryDataSet>"
	"<Header validationStatus=\"Working\"/>"
	"<TelemetryMetaData><ParameterTypeSet>\n"
	"<IntegerParameterType name=\"Plain\"><AncillaryDataSet>"
	"<AncillaryData name=\"a\"> x </AncillaryData>"
	"<AncillaryData name=\"b\" mimeType=\"text/html\" href=\"\">y"
	"</AncillaryData></AncillaryDataSet>"
	"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>\n"
	"<IntegerParameterType name=\"Wide\" sizeInBits=\"64\">"
	"<IntegerDataEncoding sizeInBits=\"16\"/></IntegerParameterType>\n"
	"<StringParameterType name=\"Narrow\" characterWidth=\"8\">"
	"<StringDataEncoding encoding=\"UTF-8\"><Variable"
	" maxSizeInBits=\"64\"><TerminationChar>00</TerminationChar>"
	"</Variable></StringDataEncoding></StringParameterType>\n"
	"<StringParameterType name=\"Open\">"
	"<StringDataEncoding encoding=\"UTF-8\"><Variable"
	" maxSizeInBits=\"64\"><TerminationChar>00</TerminationChar>"
	"</Variable></StringDataEncoding></StringParameterType>\n"
	"</ParameterTypeSet>\n<ParameterSet>"
	"<Parameter name=\"PlainP\" parameterTypeRef=\"Plain\">"
	"<ParameterProperties/></Parameter>"
	"<Parameter name=\"WideP\" parameterTypeRef=\"Wide\">"
	"<ParameterProperties dataSource=\"ground\" readOnly=\"true\""
	" persistence=\"false\"/></Parameter>"
	"<Parameter name=\"NarrowP\" parameterTypeRef=\"Narrow\"/>"
	"<Parameter name=\"OpenP\" parameterTypeRef=\"Open\"/>"
	"</ParameterSet>\n<ContainerSet><SequenceContainer name=\"P\">"
	"<AncillaryDataSet><AncillaryData name=\"k\">base"
	"</AncillaryData></AncillaryDataSet>"
	"<EntryList><ParameterRefEntry parameterRef=\"PlainP\"/>"
	"<ParameterRefEntry parameterRef=\"WideP\"/>"
	"<ParameterRefEntry parameterRef=\"NarrowP\"/>"
	"<ParameterRefEntry parameterRef=\"OpenP\"/>"
	"</EntryList></SequenceContainer>\n"
	"<SequenceContainer name=\"D\">"
	"<AncillaryDataSet><AncillaryData name=\"k\">own"
	"</AncillaryData></AncillaryDataSet><EntryList/>"
	"<BaseContainer containerRef=\"P\"/></SequenceContainer>"
	"</ContainerSet>\n"
	"<AlgorithmSet><CustomAlgorithm name=\"Plain\">"
	"<AlgorithmText>x</AlgorithmText></CustomAlgorithm>"
	"<CustomAlgorithm name=\"Given\" thread=\"true\">"
	"<AlgorithmText language=\"lua\">y</AlgorithmText>"
	"</CustomAlgorithm><CustomAlgorithm name=\"Bare\"/>"
	"</AlgorithmSet></TelemetryMetaData>\n"
	"<CommandMetaData><MetaCommandSet>"
	"<MetaCommand name=\"BaseC\" abstract=\"true\">"
	"<AncillaryDataSet><AncillaryData name=\"k\">base"
	"</AncillaryData></AncillaryDataSet></MetaCommand>"
	"<MetaCommand name=\"C\"><AncillaryDataSet>"
	"<AncillaryData name=\"k\">own</AncillaryData></AncillaryDataSet>"
	"<BaseMetaCommand metaCommandRef=\"BaseC\"/></MetaCommand>"
	"</MetaCommandSet></CommandMetaData>\n"
	"<SpaceSystem name=\"Sub\"/></SpaceSystem>\n";

/** Reads metadata_doc with tcs-xtce 0's resolutions and then one more.
 *
 * @param extra  The further resolution, or "" for none.
 * @return       The mission, or NULL if it can't be read. */
static xtce_dyn_mission *metadata_mission(const char *extra)
{
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	char resolve[128];

	snprintf(resolve, sizeof resolve, "all:tcsxtce-0%s%s",
		 *extra ? "," : "", extra);
	docs[0] = XTCE_DYN_DOC("metadata.xtce", metadata_doc,
			       sizeof metadata_doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, resolve, &m, NULL),
		NULL, "read the metadata mission"))
		return NULL;
	return m;
}

/** Gives a parameter's slot in metadata_doc.
 *
 * @param m     The mission.
 * @param path  The parameter's path.
 * @return      Its slot. */
static xtce_dyn_slot metadata_slot(const xtce_dyn_mission *m,
				   const char *path)
{
	xtce_dyn_slot s = { 0, 0 };

	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), path, &s, NULL, 0, NULL), m,
	   path);
	return s;
}

/** Gives a named item of metadata_doc.
 *
 * @param m     The mission.
 * @param kind  Its kind.
 * @param path  Its path.
 * @return      Its handle. */
static xtce_dyn_item metadata_item(const xtce_dyn_mission *m,
				   xtce_dyn_item_kind kind, const char *path)
{
	xtce_dyn_item i = { 0, 0 };

	ok(xtce_dyn_find_item(m, xtce_dyn_top(m), kind, path, &i, NULL, 0,
			      NULL),
	   m, path);
	return i;
}

/** Checks what a SpaceSystem says of itself
 * (xtce_dyn_space_system_details and _text): M gives its systemType and
 * assetType and a Header without a classification, so it is
 * NotClassified; Sub gives none of them, so it has the defaults and no
 * classification; the top has none.
 *
 * @param m The mission metadata_mission read.
 */
static void run_space_system_info(const xtce_dyn_mission *m)
{
	xtce_dyn_space ss, sub;
	xtce_dyn_space_system_info v;
	xtce_dyn_result r;
	char text[32];
	size_t len = 0;

	ok(xtce_dyn_space_system(m, xtce_dyn_top(m), "/M", &ss, NULL, 0,
				 NULL),
	   m, "/M");
	ok(xtce_dyn_space_system(m, xtce_dyn_top(m), "/M/Sub", &sub, NULL, 0,
				 NULL),
	   m, "/M/Sub");
	check(ok(xtce_dyn_space_system_details(m, ss, &v), m, "M's info")
	      && v.system_type == XTCE_DYN_SYSTEM_TYPE_ASSET_GROUP
	      && v.has_classification,
	      "M keeps its systemType and has a Header");
	check(ok(xtce_dyn_space_system_text(m, ss,
					    XTCE_DYN_TEXT_CLASSIFICATION, text,
					    sizeof text, &len),
		 m, "M's classification")
	      && strcmp(text, "NotClassified") == 0,
	      "a Header without a classification is NotClassified");
	check(ok(xtce_dyn_space_system_text(m, ss, XTCE_DYN_TEXT_ASSET_TYPE,
					    text, sizeof text, &len),
		 m, "M's assetType")
	      && strcmp(text, "fleet") == 0, "M keeps its assetType");
	check(ok(xtce_dyn_space_system_details(m, sub, &v), m, "Sub's info")
	      && v.system_type == XTCE_DYN_SYSTEM_TYPE_UNKNOWN
	      && !v.has_classification,
	      "Sub has the default systemType and no classification");
	check(ok(xtce_dyn_space_system_text(m, sub, XTCE_DYN_TEXT_ASSET_TYPE,
					    text, sizeof text, &len),
		 m, "Sub's assetType")
	      && strcmp(text, "unknown") == 0, "Sub's assetType is unknown");
	r = xtce_dyn_space_system_details(m, xtce_dyn_top(m), &v);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_TOP,
	      "the top says nothing of itself");
}

/** Checks the AncillaryData of items (xtce_dyn_find_item,
 * xtce_dyn_ancillary and _text): Plain's two keep their order, the first
 * taking the default mimeType and no href, the second an empty href told
 * from none; M's is its own; a parameter without any has none.
 *
 * @param m The mission metadata_mission read.
 */
static void run_ancillary(const xtce_dyn_mission *m)
{
	xtce_dyn_item plain, space, wide, bad;
	xtce_dyn_ancillary_info a;
	xtce_dyn_result r;
	char text[32];
	size_t len = 0;

	plain = metadata_item(m, XTCE_DYN_ITEM_PARAMETER_TYPE, "/M/Plain");
	space = metadata_item(m, XTCE_DYN_ITEM_SPACE_SYSTEM, "/M");
	wide = metadata_item(m, XTCE_DYN_ITEM_PARAMETER, "/M/WideP");
	check(xtce_dyn_ancillary_count(m, plain) == 2, "Plain has two");
	check(ok(xtce_dyn_ancillary(m, plain, 0, &a), m, "Plain's first")
	      && !a.has_href, "Plain's first has no href");
	check(ok(xtce_dyn_ancillary_text(m, plain, 0,
					 XTCE_DYN_TEXT_ANCILLARY_VALUE, text,
					 sizeof text, &len),
		 m, "Plain's first value")
	      && strcmp(text, " x ") == 0, "a value is kept as written");
	check(ok(xtce_dyn_ancillary_text(m, plain, 0, XTCE_DYN_TEXT_MIME_TYPE,
					 text, sizeof text, &len),
		 m, "Plain's first mimeType")
	      && strcmp(text, "text/plain") == 0, "the default mimeType");
	check(ok(xtce_dyn_ancillary(m, plain, 1, &a), m, "Plain's second")
	      && a.has_href, "an empty href is told from none");
	check(ok(xtce_dyn_ancillary_text(m, plain, 1,
					 XTCE_DYN_TEXT_ANCILLARY_NAME, text,
					 sizeof text, &len),
		 m, "Plain's second name")
	      && strcmp(text, "b") == 0, "the AncillaryData keep their order");
	check(ok(xtce_dyn_ancillary_text(m, plain, 1, XTCE_DYN_TEXT_MIME_TYPE,
					 text, sizeof text, &len),
		 m, "Plain's second mimeType")
	      && strcmp(text, "text/html") == 0, "a given mimeType is kept");
	check(xtce_dyn_ancillary_count(m, space) == 1
	      && ok(xtce_dyn_ancillary_text(m, space, 0,
					    XTCE_DYN_TEXT_ANCILLARY_VALUE,
					    text, sizeof text, &len),
		    m, "M's")
	      && strcmp(text, "ops") == 0, "a SpaceSystem has its own");
	check(xtce_dyn_ancillary_count(m, wide) == 0, "WideP has none");
	r = xtce_dyn_ancillary(m, plain, 2, &a);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_ANCILLARY,
	      "a place past the last is refused");
	r = xtce_dyn_ancillary_text(m, plain, 0, XTCE_DYN_TEXT_UNIT, text,
				    sizeof text, &len);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_TEXT,
	      "a text that isn't an AncillaryData's is refused");
	r = xtce_dyn_find_item(m, xtce_dyn_top(m), 99, "/M/Plain", &bad, NULL,
			       0, NULL);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_ITEM_KIND,
	      "a kind that isn't one is refused");
	r = xtce_dyn_find_item(m, xtce_dyn_top(m), XTCE_DYN_ITEM_PARAMETER,
			       "/M/Plain", &bad, NULL, 0, NULL);
	check(r.status == XTCE_DYN_STATUS_LOOKUP,
	      "a parameter type isn't found as a parameter");
}

/** Checks that a derived container and a derived meta-command have their
 * own AncillaryData and then their base's, as the Green Book's Tables 4-19
 * and 4-20 have them (incomplete 33), the same name kept twice.
 *
 * @param m The mission metadata_mission read.
 */
static void run_inherited_ancillary(const xtce_dyn_mission *m)
{
	static const char *const paths[] = { "/M/D", "/M/C" };
	static const xtce_dyn_item_kind kinds[] = {
		XTCE_DYN_ITEM_CONTAINER, XTCE_DYN_ITEM_META_COMMAND
	};
	static const char *const want[] = { "own", "base" };
	size_t k, i;

	for (k = 0; k < 2; k++) {
		xtce_dyn_item h = metadata_item(m, kinds[k], paths[k]);

		check(xtce_dyn_ancillary_count(m, h) == 2,
		      "its own AncillaryData and its base's");
		for (i = 0; i < 2; i++) {
			char text[16];
			size_t len = 0;

			check(ok(xtce_dyn_ancillary_text(
					 m, h, i, XTCE_DYN_TEXT_ANCILLARY_VALUE,
					 text, sizeof text, &len),
				 m, paths[k])
			      && strcmp(text, want[i]) == 0,
			      "its own first, then its base's");
		}
	}
}

/** Checks ParameterProperties and algorithms' information: PlainP's
 * properties give nothing, so take the defaults; WideP's give all;
 * NarrowP has none; algorithm Plain takes the defaults, Given keeps its
 * own, and Bare has no AlgorithmText; and each refuses an item of
 * another kind.
 *
 * @param m The mission metadata_mission read.
 */
static void run_properties_and_algorithms(const xtce_dyn_mission *m)
{
	xtce_dyn_parameter_properties_info p;
	xtce_dyn_algorithm_info a;
	xtce_dyn_result r;
	char text[32];
	size_t len = 0;
	xtce_dyn_item plain = metadata_item(m, XTCE_DYN_ITEM_PARAMETER,
					    "/M/PlainP");
	xtce_dyn_item wide = metadata_item(m, XTCE_DYN_ITEM_PARAMETER,
					   "/M/WideP");
	xtce_dyn_item narrow = metadata_item(m, XTCE_DYN_ITEM_PARAMETER,
					     "/M/NarrowP");
	xtce_dyn_item alg = metadata_item(m, XTCE_DYN_ITEM_ALGORITHM,
					  "/M/Plain");
	xtce_dyn_item given = metadata_item(m, XTCE_DYN_ITEM_ALGORITHM,
					    "/M/Given");
	xtce_dyn_item bare = metadata_item(m, XTCE_DYN_ITEM_ALGORITHM,
					   "/M/Bare");

	check(ok(xtce_dyn_parameter_properties(m, plain, &p), m, "PlainP's")
	      && p.present && !p.has_data_source && !p.read_only
	      && p.persistence,
	      "ParameterProperties left out take the defaults");
	check(ok(xtce_dyn_parameter_properties(m, wide, &p), m, "WideP's")
	      && p.present && p.has_data_source
	      && p.data_source == XTCE_DYN_DATA_SOURCE_GROUND && p.read_only
	      && !p.persistence,
	      "ParameterProperties given are kept");
	check(ok(xtce_dyn_parameter_properties(m, narrow, &p), m, "NarrowP's")
	      && !p.present, "a parameter without them has none");
	r = xtce_dyn_parameter_properties(m, alg, &p);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NOT_PARAMETER,
	      "an algorithm has no ParameterProperties");

	check(ok(xtce_dyn_algorithm_details(m, alg, &a), m, "Plain's info")
	      && a.has_thread && !a.thread && a.has_text,
	      "an algorithm's thread is false by default");
	check(ok(xtce_dyn_algorithm_text(m, alg, XTCE_DYN_TEXT_LANGUAGE, text,
					 sizeof text, &len),
		 m, "Plain's language")
	      && strcmp(text, "pseudo") == 0, "the default language");
	check(ok(xtce_dyn_algorithm_details(m, given, &a), m, "Given's info")
	      && a.thread, "a given thread is kept");
	check(ok(xtce_dyn_algorithm_text(m, given, XTCE_DYN_TEXT_LANGUAGE,
					 text, sizeof text, &len),
		 m, "Given's language")
	      && strcmp(text, "lua") == 0, "a given language is kept");
	check(ok(xtce_dyn_algorithm_text(m, given,
					 XTCE_DYN_TEXT_ALGORITHM_TEXT, text,
					 sizeof text, &len),
		 m, "Given's text")
	      && strcmp(text, "y") == 0, "an AlgorithmText's text");
	check(ok(xtce_dyn_algorithm_details(m, bare, &a), m, "Bare's info")
	      && !a.has_text, "Bare has no AlgorithmText");
	r = xtce_dyn_algorithm_details(m, plain, &a);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NOT_ALGORITHM,
	      "a parameter is no algorithm");
}

/** Checks an integer type's own sizeInBits and a string type's
 * characterWidth: Narrow's given width is given, and Open, which gives
 * none, holds all of Unicode, as the Green Book says. */
static void run_type_metadata(void)
{
	xtce_dyn_mission *m = metadata_mission("");
	xtce_dyn_character_width_info w;
	xtce_dyn_result r;
	int64_t bits = 0;

	if (m == NULL)
		return;
	check(ok(xtce_dyn_integer_size(m, metadata_slot(m, "/M/PlainP"),
				       &bits),
		 m, "PlainP's size")
	      && bits == 32, "an integer type's size is 32 by default");
	check(ok(xtce_dyn_integer_size(m, metadata_slot(m, "/M/WideP"),
				       &bits),
		 m, "WideP's size")
	      && bits == 64, "an integer type's own size, not its encoding's");
	r = xtce_dyn_integer_size(m, metadata_slot(m, "/M/NarrowP"), &bits);
	check(r.error == XTCE_DYN_ERROR_NOT_INTEGER,
	      "a string has no integer size");
	check(ok(xtce_dyn_character_width(m, metadata_slot(m, "/M/NarrowP"),
					  &w),
		 m, "Narrow's width")
	      && w.kind == XTCE_DYN_CHARACTER_WIDTH_BITS && w.bits == 8,
	      "a given width is given");
	r = xtce_dyn_character_width(m, metadata_slot(m, "/M/PlainP"), &w);
	check(r.error == XTCE_DYN_ERROR_NOT_STRING,
	      "an integer has no character width");
	check(ok(xtce_dyn_character_width(m, metadata_slot(m, "/M/OpenP"),
					  &w),
		 m, "Open's width")
	      && w.kind == XTCE_DYN_CHARACTER_WIDTH_UNICODE && w.bits == 0,
	      "an absent width is all of Unicode");
	xtce_dyn_mission_free(m);
}

/** Checks the metadata beyond units: what SpaceSystems say of
 * themselves, AncillaryData, ParameterProperties, algorithms, and types'
 * sizes and widths. */
static void run_metadata(void)
{
	xtce_dyn_mission *m = metadata_mission("");

	if (m != NULL) {
		run_space_system_info(m);
		run_ancillary(m);
		run_inherited_ancillary(m);
		run_properties_and_algorithms(m);
		xtce_dyn_mission_free(m);
	}
	run_type_metadata();
}

/* Containers whose checks name no field: Crc's CRC, all its attributes
 * left out, and Par's Parity, counted from the end, and CRC, reflecting
 * both ways; and Placed, whose sum8 Checksum and XOR name theirs. */
static const char checks_doc[] =
	"<SpaceSystem name=\"Demo\" "
	"xmlns=\"http://www.omg.org/spec/XTCE/20250214\"><TelemetryMetaData>"
	"<ParameterTypeSet>"
	"<IntegerParameterType name=\"U32\" signed=\"false\" sizeInBits=\"32\">"
	"<IntegerDataEncoding sizeInBits=\"32\"/></IntegerParameterType>"
	"<IntegerParameterType name=\"U8\" signed=\"false\" sizeInBits=\"8\">"
	"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>"
	"</ParameterTypeSet><ParameterSet>"
	"<Parameter name=\"d\" parameterTypeRef=\"U32\"/>"
	"<Parameter name=\"s\" parameterTypeRef=\"U8\"/>"
	"<Parameter name=\"t\" parameterTypeRef=\"U8\"/>"
	"</ParameterSet><ContainerSet>"
	"<SequenceContainer name=\"Crc\"><BinaryEncoding><ErrorDetectCorrect>"
	"<CRC width=\"8\"><Polynomial>07</Polynomial></CRC>"
	"</ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/></EntryList>"
	"</SequenceContainer>"
	"<SequenceContainer name=\"Par\"><BinaryEncoding><ErrorDetectCorrect>"
	"<Parity type=\"Even\" reference=\"end\"/>"
	"<CRC width=\"8\" reflectData=\"true\" reflectRemainder=\"true\">"
	"<Polynomial>07</Polynomial></CRC>"
	"</ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/></EntryList>"
	"</SequenceContainer>"
	"<SequenceContainer name=\"Placed\"><BinaryEncoding>"
	"<ErrorDetectCorrect><Checksum name=\"sum8\" parameterRef=\"s\"/>"
	"<XOR parameterRef=\"t\"/></ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/>"
	"<ParameterRefEntry parameterRef=\"s\"/>"
	"<ParameterRefEntry parameterRef=\"t\"/></EntryList>"
	"</SequenceContainer>"
	"</ContainerSet></TelemetryMetaData></SpaceSystem>\n";

/** Reads one document with --resolve-open readings.
 *
 * @param name     The document's name, for messages.
 * @param doc      The document.
 * @param len      Its length.
 * @param resolve  The readings.
 * @param m        Where the mission goes.
 * @return         What reading it gave. */
static xtce_dyn_result read_one(const char *name, const char *doc,
				size_t len, const char *resolve,
				xtce_dyn_mission **m)
{
	xtce_dyn_document docs[1];

	docs[0] = XTCE_DYN_DOC(name, doc, len);
	return xtce_dyn_mission_read_resolved(docs, 1, resolve, m, NULL);
}

/** Checks a container's checks (xtce_dyn_container_check and _text):
 * under check-location:ignore, Crc's and Par's, which name no field, are
 * given as written with the schema's defaults filled in; Placed's give
 * their fields' slots and the Checksum's name; past the last is an
 * error; and under check-location:reject the document is refused. */
static void run_container_checks(void)
{
	xtce_dyn_mission *m = NULL;
	xtce_dyn_node crc, par, placed;
	xtce_dyn_container_check_info c;
	xtce_dyn_slot s;
	xtce_dyn_result r;
	char text[16];
	size_t len = 0;

	r = read_one("checks.xtce", checks_doc, sizeof checks_doc - 1,
		     "check-location:reject,checksum-sum:octets,"
		     "check-span:to-field",
		     &m);
	check(r.status == XTCE_DYN_STATUS_READ && m == NULL,
	      "an unplaced check is refused under check-location:reject");
	xtce_dyn_mission_free(m);
	m = NULL;
	if (!ok(read_one("checks.xtce", checks_doc, sizeof checks_doc - 1,
			 "check-location:ignore,checksum-sum:octets,"
			 "check-span:to-field",
			 &m),
		NULL, "read the checks"))
		return;
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Demo/Crc", &crc, NULL, 0,
			      NULL),
	   m, "/Demo/Crc");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Demo/Par", &par, NULL, 0,
			      NULL),
	   m, "/Demo/Par");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Demo/Placed", &placed,
			      NULL, 0, NULL),
	   m, "/Demo/Placed");
	check(xtce_dyn_container_check_count(m, crc) == 1, "Crc has one");
	check(ok(xtce_dyn_container_check(m, crc, 0, &c), m, "Crc's check")
	      && c.algorithm == XTCE_DYN_EDC_CRC
	      && c.reference == XTCE_DYN_REFERENCE_START && c.has_reflect
	      && !c.reflect_data && !c.reflect_remainder && !c.has_parameter,
	      "Crc's CRC has the defaults and no field");
	check(ok(xtce_dyn_container_check_text(m, crc, 0, XTCE_DYN_TEXT_NAME,
					       text, sizeof text, &len),
		 m, "Crc's name")
	      && len == 0, "a CRC has no Checksum name");
	check(xtce_dyn_container_check_count(m, par) == 2, "Par has two");
	check(ok(xtce_dyn_container_check(m, par, 0, &c), m, "Par's first")
	      && c.algorithm == XTCE_DYN_EDC_PARITY
	      && c.reference == XTCE_DYN_REFERENCE_END && !c.has_reflect,
	      "Par's Parity counts from the end and has no reflection");
	check(ok(xtce_dyn_container_check(m, par, 1, &c), m, "Par's second")
	      && c.algorithm == XTCE_DYN_EDC_CRC && c.has_reflect
	      && c.reflect_data && c.reflect_remainder,
	      "Par's CRC reflects both ways");
	r = xtce_dyn_container_check(m, par, 2, &c);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_CHECK, "past the last check");
	r = xtce_dyn_container_check_text(m, par, 0, XTCE_DYN_TEXT_BY, text,
					  sizeof text, &len);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_TEXT, "a check has no BY");
	check(ok(xtce_dyn_container_check(m, placed, 0, &c), m,
		 "Placed's first")
	      && c.algorithm == XTCE_DYN_EDC_CHECKSUM && c.has_parameter
	      && ok(xtce_dyn_entry(m, placed, "s", &s, NULL, 0, NULL), m, "s")
	      && c.parameter.index == s.index,
	      "Placed's Checksum is in s");
	check(ok(xtce_dyn_container_check_text(m, placed, 0,
					       XTCE_DYN_TEXT_NAME, text,
					       sizeof text, &len),
		 m, "Placed's Checksum's name")
	      && strcmp(text, "sum8") == 0, "the Checksum is sum8");
	check(ok(xtce_dyn_container_check(m, placed, 1, &c), m,
		 "Placed's second")
	      && c.algorithm == XTCE_DYN_EDC_XOR && c.has_parameter
	      && ok(xtce_dyn_entry(m, placed, "t", &s, NULL, 0, NULL), m, "t")
	      && c.parameter.index == s.index,
	      "Placed's XOR is in t");
	xtce_dyn_mission_free(m);
}

/** Checks the values included containers' ArgumentAssignments assign
 * (xtce_dyn_included_assignment and _text), in the demo mission:
 * SetLimits holds Limits' container plainly, whose LimitKind the codec
 * writes under every reading, then where Both holds, whose LimitKind the
 * application sets under included-assignment:checked and the codec
 * writes under fixed.
 *
 * @param docs      The demo mission's document.
 * @param readings  Its --resolve-open readings, which say checked. */
static void run_included_assignments(const xtce_dyn_document *docs,
				     const char *readings)
{
	static const char *const reading[2] = { "checked", "fixed" };
	xtce_dyn_mission *m = NULL;
	xtce_dyn_node sl, mode;
	xtce_dyn_included_assignment_info a;
	xtce_dyn_slot s;
	xtce_dyn_result r;
	char resolve[4096], text[64];
	size_t len = 0;
	int k;

	for (k = 0; k < 2; k++) {
		int fixed = k == 1;

		snprintf(resolve, sizeof resolve,
			 "%s,included-assignment:%s", readings, reading[k]);
		m = NULL;
		if (!ok(xtce_dyn_mission_read_resolved(docs, 1, resolve, &m,
						       NULL),
			NULL, reading[k]))
			continue;
		ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Demo/SetLimits",
					 &sl, NULL, 0, NULL),
		   m, "/Demo/SetLimits");
		check(xtce_dyn_included_assignment_count(m, sl) == 2,
		      "SetLimits has two");
		check(ok(xtce_dyn_included_assignment(m, sl, 0, &a), m,
			 "the plain copy's")
		      && a.set_by == XTCE_DYN_SET_BY_CODEC && !a.has_slot,
		      "the plain copy's LimitKind is the codec's");
		check(ok(xtce_dyn_included_assignment_text(
				 m, sl, 0, XTCE_DYN_TEXT_ARGUMENT, text,
				 sizeof text, &len),
			 m, "its argument")
		      && strcmp(text, "LimitsContainer[0].LimitKind") == 0,
		      "the plain copy's is named through the includes");
		check(ok(xtce_dyn_included_assignment_text(
				 m, sl, 0, XTCE_DYN_TEXT_BY, text,
				 sizeof text, &len),
			 m, "its meta-command")
		      && strcmp(text, "/Demo/Limits") == 0,
		      "Limits assigns it");
		check(ok(xtce_dyn_included_assignment_text(
				 m, sl, 0, XTCE_DYN_TEXT_VALUE, text,
				 sizeof text, &len),
			 m, "its value")
		      && strcmp(text, "7") == 0, "it is assigned 7");
		check(ok(xtce_dyn_included_assignment(m, sl, 1, &a), m,
			 "the conditional copy's")
		      && a.set_by == (fixed ? XTCE_DYN_SET_BY_CODEC
					    : XTCE_DYN_SET_BY_APPLICATION)
		      && a.has_slot == !fixed,
		      fixed ? "under fixed the codec writes it"
			    : "under checked the application sets it");
		if (!fixed)
			check(ok(xtce_dyn_entry(m, sl,
						"LimitsContainer[1].LimitKind",
						&s, NULL, 0, NULL),
				 m, "its slot")
			      && a.slot.index == s.index,
			      "the slot is the copy's");
		r = xtce_dyn_included_assignment(m, sl, 2, &a);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT,
		      "past the last included assignment");
		r = xtce_dyn_included_assignment_text(
			m, sl, 0, XTCE_DYN_TEXT_NAME, text, sizeof text, &len);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_NO_TEXT,
		      "an included assignment has no NAME");
		ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Demo/Limits",
					 &mode, NULL, 0, NULL),
		   m, "/Demo/Limits");
		check(xtce_dyn_included_assignment_count(m, mode) == 0,
		      "Limits includes none");
		xtce_dyn_mission_free(m);
	}
}

/** One reading of a mission tried by run_readings_batch2: the mission's
 * file, the --resolve-open readings it is read with, and what reading it
 * gives. */
typedef struct batch2_case {
	/* The file, in the missions' directory. */
	const char *file;
	/* The readings it is read with, or NULL for the defaults. */
	const char *readings;
	/* NULL if it is read, else text the refusal holds. */
	const char *refusal;
} batch2_case;

/** Reads the missions of the --resolve-open readings check-order
 * (undefined 140), auto-invert-count and auto-invert-lock-loss
 * (ambiguous 114) and message-match-layout (incomplete 21) through the C
 * interface, under each reading: each reading that accepts a mission
 * reads it, and each that refuses it refuses it as unsupported, naming
 * the issue or the reading. Under message-match-layout:each-candidate,
 * messages whose containers lay out the value compared each themselves
 * are told apart.
 *
 * @param dir  The directory of the missions' files. */
static void run_readings_batch2(const char *dir)
{
	/* The crc-init reading the check-order missions are read with, as
	 * their CRCs start from FFFF (ambiguous 21). */
#define CRC_INIT "crc-init:direct-register"
	static const batch2_case cases[] = {
		{"check-order.xtce", "check-span:to-field," CRC_INIT,
		 "undefined 140"},
		{"check-order.xtce", "check-span:to-field," CRC_INIT ","
		 "check-order:document-order", "check-order:document-order"},
		{"check-order.xtce", "check-span:to-field," CRC_INIT ","
		 "check-order:field-order", NULL},
		{"check-order.xtce", "check-span:to-field," CRC_INIT ","
		 "check-order:as-received", NULL},
		{"check-order-tail.xtce",
		 "check-span:exclude-field," CRC_INIT ","
		 "check-order:document-order", NULL},
		{"check-order-tail.xtce",
		 "check-span:exclude-field," CRC_INIT ","
		 "check-order:field-order", "check-span:exclude-field"},
		{"auto-invert.xtce", "sync-check:consecutive,"
		 "auto-invert-lock-loss:keep", "ambiguous 114"},
		{"auto-invert.xtce", "sync-check:consecutive,"
		 "auto-invert-count:failed-verify", "ambiguous 114"},
		{"auto-invert.xtce", "sync-check:consecutive,"
		 "auto-invert-count:bits-searched,auto-invert-lock-loss:keep",
		 NULL},
		{"auto-invert.xtce", "sync-check:consecutive,"
		 "auto-invert-count:failed-verify,"
		 "auto-invert-lock-loss:revert", NULL},
		{"message-match-layout.xtce", NULL, "incomplete 21"},
		{"message-match-layout.xtce",
		 "message-match-layout:shared-base",
		 "message-match-layout:each-candidate"},
		{"message-match-layout.xtce",
		 "message-match-layout:each-candidate", NULL},
	};
#undef CRC_INIT
	static const uint8_t ox[2] = {1, 7}, sb[2] = {2, 9};
	size_t i;

	for (i = 0; i < sizeof cases / sizeof cases[0]; i++) {
		const batch2_case *c = &cases[i];
		char path[4096], what[4096];
		unsigned char *doc;
		size_t len;
		xtce_dyn_document docs[1];
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_scratch *scratch = NULL;
		xtce_dyn_node from, got;
		xtce_dyn_result r;

		snprintf(path, sizeof path, "%s/%s", dir, c->file);
		snprintf(what, sizeof what, "%s under %s", c->file,
			 c->readings != NULL ? c->readings : "the defaults");
		doc = slurp(path, &len);
		check(doc != NULL, path);
		if (doc == NULL)
			continue;
		docs[0] = XTCE_DYN_DOC(c->file, doc, len);
		r = xtce_dyn_mission_read_resolved(docs, 1, c->readings, &m,
						   &why);
		if (c->refusal != NULL) {
			check(r.error == XTCE_DYN_ERROR_MODEL_UNSUPPORTED
			      && m == NULL
			      && read_error_says(why, c->refusal), what);
			free(doc);
			continue;
		}
		if (!ok(r, NULL, what)) {
			xtce_dyn_read_error_free(why);
			free(doc);
			continue;
		}
		if (strcmp(c->file, "message-match-layout.xtce") == 0) {
			char name[64];

			ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
			ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Msg/Own/CX",
					      &from, NULL, 0, NULL),
			   m, "CX");
			ok(xtce_dyn_classify(m, from, ox, sizeof ox, scratch,
					     &got),
			   m, "classifying 01 07 from CX");
			xtce_dyn_path_of_node(m, got, name, sizeof name);
			check(strcmp(name, "/Msg/Own/OX") == 0, name);
			ok(xtce_dyn_container(m, xtce_dyn_top(m),
					      "/Msg/Shared/Hdr", &from, NULL, 0,
					      NULL),
			   m, "Hdr");
			ok(xtce_dyn_classify(m, from, sb, sizeof sb, scratch,
					     &got),
			   m, "classifying 02 09 from Hdr");
			xtce_dyn_path_of_node(m, got, name, sizeof name);
			check(strcmp(name, "/Msg/Shared/SB") == 0, name);
			xtce_dyn_scratch_free(scratch);
		}
		xtce_dyn_mission_free(m);
		free(doc);
	}
}

/** Recognises a packet from a container that isn't abstract (ambiguous
 * 24): Header, holding an 8-bit kind, and Body, derived from it where
 * kind is 1, adding an 8-bit x. Under non-abstract-base:both, 01 aa is
 * Body to xtce_dyn_classify, and Header too; xtce_dyn_unpack decodes it
 * as Header, the container it is given, where trailing-data:ignore-trailing
 * leaves the byte after it; without it, the default refuses that byte
 * (undefined 92), naming the settings as a C program writes them. */
static void run_non_abstract_base(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData>\n"
		"<ParameterTypeSet><IntegerParameterType name=\"U8\""
		" signed=\"false\"><IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet>\n"
		"<ParameterSet>"
		"<Parameter name=\"kind\" parameterTypeRef=\"U8\"/>"
		"<Parameter name=\"x\" parameterTypeRef=\"U8\"/>"
		"</ParameterSet>\n"
		"<ContainerSet><SequenceContainer name=\"Header\"><EntryList>"
		"<ParameterRefEntry parameterRef=\"kind\"/></EntryList>"
		"</SequenceContainer>\n"
		"<SequenceContainer name=\"Body\"><EntryList>"
		"<ParameterRefEntry parameterRef=\"x\"/></EntryList>"
		"<BaseContainer containerRef=\"Header\"><RestrictionCriteria>"
		"<Comparison parameterRef=\"kind\" value=\"1\"/>"
		"</RestrictionCriteria></BaseContainer></SequenceContainer>\n"
		"</ContainerSet></TelemetryMetaData></SpaceSystem>\n";
	static const uint8_t data[2] = {0x01, 0xaa};
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_node header, body, got, also;

	docs[0] = XTCE_DYN_DOC("sat.xtce", doc, sizeof doc - 1);
	/* The byte after Header's is Body's x, which unpacking as Header
	 * leaves (undefined 92). */
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
					       "non-abstract-base:both,"
					       "trailing-data:ignore-trailing",
					       &m, NULL),
		NULL, "a base that isn't abstract, read as both"))
		return;
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/Header", &header,
			      NULL, 0, NULL),
	   m, "Header");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/Body", &body, NULL,
			      0, NULL),
	   m, "Body");
	ok(xtce_dyn_unpack(m, header, data, sizeof data, scratch, &got), m,
	   "unpacking from Header");
	check(got.index == header.index, "unpack decodes as Header");
	ok(xtce_dyn_classify(m, header, data, sizeof data, scratch, &got), m,
	   "classifying from Header");
	check(got.index == body.index, "classify recognises Body");
	check(xtce_dyn_also_count(m, got) == 1, "Body is one more container");
	also = xtce_dyn_also(m, got, 0);
	check(also.index == header.index, "Body is Header too");
	also = xtce_dyn_also(m, got, 1);
	check(also.index == SIZE_MAX, "past the end is no node");
	check(xtce_dyn_also_count(m, header) == 0, "Header is no other");
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
	m = NULL;
	scratch = NULL;
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
					       "non-abstract-base:both", &m,
					       NULL),
		NULL, "a base that isn't abstract, trailing bytes refused"))
		return;
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/Header", &header,
			      NULL, 0, NULL),
	   m, "Header");
	{
		char msg[1024];
		xtce_dyn_result r = xtce_dyn_unpack(m, header, data,
						    sizeof data, scratch,
						    &got);

		xtce_dyn_describe(&r, m, msg, sizeof msg);
		check(r.status == XTCE_DYN_STATUS_PACKET
		      && r.packet == XTCE_PK_TRAILING
		      && strstr(msg, "the resolve argument "
				"\"trailing-data:ignore-trailing\"") != NULL
		      && strstr(msg, "--resolve-open") == NULL
		      && strstr(msg, "Resolutions::parse") == NULL,
		      msg);
	}
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
}

/** The parts of a document run_string_escapes reads: command Go sends a
 * 64-bit UTF-8 string argument S, whose type T's initialValue goes
 * between the two. */
static const char escapes_head[] =
	"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
	" name=\"Sat\"><CommandMetaData><ArgumentTypeSet>"
	"<StringArgumentType name=\"T\" initialValue=\"";
static const char escapes_tail[] =
	"\"><StringDataEncoding encoding=\"UTF-8\"><SizeInBits><Fixed>"
	"<FixedValue>64</FixedValue></Fixed><TerminationChar>00"
	"</TerminationChar></SizeInBits></StringDataEncoding>"
	"</StringArgumentType></ArgumentTypeSet><MetaCommandSet>"
	"<MetaCommand name=\"Go\"><ArgumentList>"
	"<Argument name=\"S\" argumentTypeRef=\"T\"/></ArgumentList>"
	"<CommandContainer name=\"GoC\"><EntryList>"
	"<ArgumentRefEntry argumentRef=\"S\"/></EntryList>"
	"</CommandContainer></MetaCommand></MetaCommandSet>"
	"</CommandMetaData></SpaceSystem>";

/** Reads the document of run_string_escapes with an initialValue, T's
 * size counting its terminator (string-size-includes:counted-in, since
 * undefined 12 is refused by default).
 *
 * @param value    The initialValue, as written in the document.
 * @param resolve  Further --resolve-open readings, or NULL.
 * @param m        Where the mission goes, NULL if refused.
 * @param why      Where the read error goes, NULL if read.
 * @return         What reading it gave. */
static xtce_dyn_result read_escapes(const char *value, const char *resolve,
				    xtce_dyn_mission **m,
				    xtce_dyn_read_error **why)
{
	static char doc[2048];
	char all[256];
	xtce_dyn_document docs[1];

	snprintf(doc, sizeof doc, "%s%s%s", escapes_head, value, escapes_tail);
	snprintf(all, sizeof all, "string-size-includes:counted-in%s%s",
		resolve ? "," : "", resolve ? resolve : "");
	docs[0] = XTCE_DYN_DOC("sat.xtce", doc, strlen(doc));
	*m = NULL;
	*why = NULL;
	return xtce_dyn_mission_read_resolved(docs, 1, all, m, why);
}

/** Reads a string initialValue's \u escape as C reads a universal
 * character name (ISO/IEC 9899:2024, 6.4.3), with no option, the Element
 * Description settling that \u is an escape (undefined 23, contradictory
 * 41): Go packs "a\u00e9\u0041" as aéA in UTF-8. Escapes C refuses, too
 * few digits and a surrogate, are refused, saying so, and \U is refused
 * unless string-escapes:full-escapes is given, naming that argument. */
static void run_string_escapes(void)
{
	static const uint8_t want[8] = {'a', 0xc3, 0xa9, 'A', 0, 0, 0, 0};
	static const char *const resolves[] = {
		NULL, "string-escapes:full-escapes"};
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_node go;
	xtce_bytes_ref out;
	size_t i;

	for (i = 0; i < sizeof resolves / sizeof resolves[0]; i++) {
		if (!ok(read_escapes("a\\u00e9\\u0041", resolves[i], &m, &why),
			NULL, "a \\u escape"))
			continue;
		ok(xtce_dyn_store_new(m, &store), m, "a store");
		ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Go", &go,
					 NULL, 0, NULL),
		   m, "Go");
		check(ok(xtce_dyn_pack(m, go, store, &out), m, "pack Go")
		      && out.len == sizeof want
		      && memcmp(out.ptr, want, sizeof want) == 0,
		      "\\u00e9 is packed as e acute in UTF-8");
		xtce_dyn_store_free(store);
		store = NULL;
		xtce_dyn_mission_free(m);
	}
	read_escapes("\\u0e9", NULL, &m, &why);
	check(m == NULL
	      && read_error_says(why, "\\u0e9, with 3 hexadecimal digits at "
				 "the end of the value, where \\u takes "
				 "exactly four"),
	      "too few digits are refused");
	read_escapes("\\uD800", NULL, &m, &why);
	check(m == NULL
	      && read_error_says(why, "\\uD800, naming D800, a surrogate "
				 "code point"),
	      "a surrogate is refused");
	read_escapes("\\U0001F600", NULL, &m, &why);
	check(m == NULL
	      && read_error_says(why, "the resolve argument "
				 "\"string-escapes:full-escapes\""),
	      "\\U is refused, naming the argument that reads it");
	xtce_dyn_mission_free(m);
}

/** Packs an abstract container, which is refused, and checks that the
 * message names no setting, as none packs it (contradictory 61). */
static void run_abstract_packing(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ContainerSet>"
		"<SequenceContainer name=\"A\" abstract=\"true\"><EntryList/>"
		"</SequenceContainer></ContainerSet></TelemetryMetaData>"
		"</SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_node a;
	xtce_dyn_result r;
	xtce_bytes_ref out;
	char msg[1024];

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, NULL, &m, NULL), NULL,
		"an abstract container"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/A", &a, NULL, 0,
			      NULL),
	   m, "/Sat/A");
	r = xtce_dyn_pack(m, a, store, &out);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.error == XTCE_DYN_ERROR_UNSUPPORTED
	      && strstr(msg, "/Sat/A is abstract") != NULL
	      && strstr(msg, "(contradictory 61") != NULL
	      && strstr(msg, "abstract-packet") == NULL
	      && strstr(msg, "--resolve-open") == NULL
	      && strstr(msg, "Resolutions::parse") == NULL,
	      msg);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Reads a mission with an issue in each of two containers, each
 * holding a parameter that doesn't exist, which are refused as issues,
 * each saying where its container is: the result the first, at line 3,
 * column 3, and the read error both, the second at line 6. */
static void run_issue(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\">\n"
		"<TelemetryMetaData><ContainerSet>\n"
		"  <SequenceContainer name=\"P\"><EntryList>\n"
		"  <ParameterRefEntry parameterRef=\"Nope\"/></EntryList>\n"
		"  </SequenceContainer>\n"
		"  <SequenceContainer name=\"Q\"><EntryList>\n"
		"  <ParameterRefEntry parameterRef=\"Gone\"/></EntryList>\n"
		"  </SequenceContainer>\n"
		"</ContainerSet></TelemetryMetaData></SpaceSystem>\n";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_issue second;
	xtce_dyn_result r;
	char name[64], text[1024];
	size_t len = 0;

	docs[0] = XTCE_DYN_DOC("sat.xtce", doc, sizeof doc - 1);
	r = xtce_dyn_mission_read(docs, 1, &m, &why);
	check(r.error == XTCE_DYN_ERROR_MODEL_INVALID && m == NULL
	      && why != NULL, "an issue is refused as one");
	check(r.document == 0 && r.line == 3 && r.column == 3
	      && r.issues == 2, "the result says where the first issue is");
	if (why == NULL)
		return;
	check(xtce_dyn_read_error_issues(why) == 2, "two issues");
	check(ok(xtce_dyn_read_error_issue(why, 1, &second), NULL,
		 "the second issue")
	      && second.document == 0 && second.line == 6
	      && second.column == 3, "the second issue says where it is");
	r = xtce_dyn_read_error_issue(why, 2, &second);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_ISSUE, "no third issue");
	check(ok(xtce_dyn_read_error_name(why, 1, name, sizeof name, &len),
		 NULL, "the second issue's name")
	      && strcmp(name, "sat.xtce") == 0 && len == strlen(name),
	      "the issue names its document");
	check(ok(xtce_dyn_read_error_message(why, 0, text, sizeof text,
					     NULL),
		 NULL, "the first issue's message")
	      && strstr(text, "unresolved parameter") != NULL
	      && strstr(text, "sat.xtce") == NULL,
	      "an issue's message says what, not where");
	check(read_error_says(why, "sat.xtce: 3:3: unresolved parameter"),
	      "the whole message says where the first container is");
}

/** Reads a document in no namespace, which is refused unless Yamcs's
 * reading is copied: the refusal names the argument of this library that
 * relaxes it, not the tcs-xtce program's option. */
static void run_setting_named_as_argument(void)
{
	static const char doc[] =
		"<SpaceSystem name=\"S\"><TelemetryMetaData/></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *why = NULL;
	char text[1024];

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	xtce_dyn_mission_read(docs, 1, &m, &why);
	check(m == NULL && why != NULL, "a document in no namespace");
	if (why == NULL)
		return;
	check(ok(xtce_dyn_read_error_message(why, 0, text, sizeof text,
					     NULL),
		 NULL, "the issue's message")
	      && strstr(text, "the matched argument "
			      "\"element-namespace:yamcs\"") != NULL
	      && strstr(text, "--match-implementation") == NULL,
	      text);
	check(read_error_says(why, "the matched argument "
				   "\"element-namespace:yamcs\""),
	      "the whole message names the argument too");
	xtce_dyn_mission_free(m);
}

/** Looks a name up from a SpaceSystem below the one that has it, as each
 * --resolve-open name-scope reading says (contradictory 29): upward finds
 * it, reject, the default, refuses it, saying why, and local doesn't find
 * it. */
static void run_name_scope(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"U8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"U8\"/>"
		"</ParameterSet></TelemetryMetaData>"
		"<SpaceSystem name=\"Sub\"/></SpaceSystem>";
	static const char *const scopes[] = {
		"name-scope:upward", "", "name-scope:local",
	};
	xtce_dyn_document docs[1];
	size_t i;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	for (i = 0; i < sizeof scopes / sizeof scopes[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_space sub;
		xtce_dyn_slot slot;
		xtce_dyn_result r;
		char why[512];
		size_t len = 0;
		const char *resolve = *scopes[i] ? scopes[i] : NULL;

		if (!ok(xtce_dyn_mission_read_resolved(docs, 1, resolve, &m,
							NULL),
			NULL, scopes[i]))
			continue;
		ok(xtce_dyn_space_system(m, xtce_dyn_top(m), "Sat/Sub", &sub,
					 NULL, 0, NULL),
		   m, "Sat/Sub");
		r = xtce_dyn_parameter(m, sub, "X", &slot, why, sizeof why,
				       &len);
		if (i == 0)
			check(r.status == XTCE_DYN_STATUS_OK,
			      "upward finds a name in an enclosing one");
		else if (i == 1)
			check(r.status == XTCE_DYN_STATUS_LOOKUP
			      && r.error == XTCE_DYN_ERROR_UNUSABLE
			      && strstr(why, "the resolve argument "
					"\"name-scope:reject\" rejects it")
				 != NULL
			      && strstr(why, "--resolve-open") == NULL
			      && strstr(why, "contradictory 29") != NULL,
			      why);
		else
			check(r.status == XTCE_DYN_STATUS_LOOKUP
			      && r.error == XTCE_DYN_ERROR_NOT_FOUND
			      && strstr(why, "looked for /Sat/Sub/X") != NULL,
			      why);
		xtce_dyn_mission_free(m);
	}
}

/** Sets a negative value of an unsigned calibrated integer type, a raw
 * value of 256 for its 8-bit encoding, and 300 for an uncalibrated 8-bit
 * one, each refused when it is set, saying the slot, the value, the range
 * and why: rather than encoded as a raw value that decodes to another
 * value, or refused only when packed. */
static void run_range(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"I\" signed=\"false\""
		" sizeInBits=\"8\"><IntegerDataEncoding sizeInBits=\"8\">"
		"<DefaultCalibrator><PolynomialCalibrator>"
		"<Term coefficient=\"-10\" exponent=\"0\"/>"
		"<Term coefficient=\"1\" exponent=\"1\"/>"
		"</PolynomialCalibrator></DefaultCalibrator>"
		"</IntegerDataEncoding></IntegerParameterType>"
		"<IntegerParameterType name=\"U8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"I\"/>"
		"<Parameter name=\"Y\" parameterTypeRef=\"U8\"/>"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_slot slot;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	char msg[512];

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
						"calibrated-rounding:half-up",
						&m, NULL),
		NULL, "an unsigned calibrated type"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/X", &slot, NULL, 0,
			      NULL),
	   m, "/Sat/X");
	d = xtce_dyn_int_datum(-1);
	r = xtce_dyn_store_set(m, store, slot, &d);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_RANGE && r.n == 8
	      && r.packet == XTCE_DYN_RANGE_UNSIGNED_TYPE
	      && r.got_kind == XTCE_DYN_GOT_INT
	      && r.got_i == -1
	      && strstr(msg, "/Sat/X: -1 is negative, but its type is "
			"unsigned: an unsigned 8-bit integer") == msg
	      && strstr(msg, "holds 0 to 255") != NULL,
	      msg);
	d = xtce_dyn_int_datum(0);
	ok(xtce_dyn_store_set(m, store, slot, &d), m, "0 is in range");
	/* A raw value is checked against the encoding when it is set too. */
	d = xtce_dyn_int_datum(256);
	r = xtce_dyn_store_set_raw(m, store, slot, &d);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_RANGE && r.n == 8
	      && r.packet == XTCE_DYN_RANGE_UNSIGNED && r.got_i == 256
	      && strstr(msg, "/Sat/X: 256 is more than its encoding "
			"holds") == msg
	      && strstr(msg, "holds 0 to 255") != NULL,
	      msg);
	d = xtce_dyn_int_datum(255);
	ok(xtce_dyn_store_set_raw(m, store, slot, &d), m, "raw 255 fits");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/Y", &slot, NULL, 0,
			      NULL),
	   m, "/Sat/Y");
	d = xtce_dyn_int_datum(300);
	r = xtce_dyn_store_set(m, store, slot, &d);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_RANGE && r.n == 8
	      && r.packet == XTCE_DYN_RANGE_UNSIGNED && r.got_i == 300
	      && strstr(msg, "/Sat/Y: 300 is more than its encoding "
			"holds") == msg
	      && strstr(msg, "holds 0 to 255") != NULL,
	      msg);
	d = xtce_dyn_int_datum(255);
	ok(xtce_dyn_store_set(m, store, slot, &d), m, "255 is in range");
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Sets a float type held in an 8-bit unsigned IntegerDataEncoding
 * without a calibrator: its raw value is the integer the encoding holds,
 * XTCE_DYN_KIND_INT, as the Rust store gives it, and a value the encoding
 * can't hold is refused with XTCE_DYN_ERROR_SET_RANGE when it is set. */
static void run_float_int_raw(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<FloatParameterType name=\"F\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</FloatParameterType>"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"F\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<EntryList><ParameterRefEntry parameterRef=\"X\"/>"
		"</EntryList></SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_slot slot;
	xtce_dyn_node p;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	xtce_bytes_ref out;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	/* How a float is rounded to the integer is open (undefined 14). */
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
						"calibrated-rounding:half-up",
						&m, NULL),
		NULL, "a float in an integer encoding"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/X", &slot, NULL, 0,
			      NULL),
	   m, "/Sat/X");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	d = xtce_dyn_float_datum(42.0);
	ok(xtce_dyn_store_set(m, store, slot, &d), m, "42.0 is set");
	check(has_raw(m, store, slot, &d, "its raw value")
	      && d.kind == XTCE_DYN_KIND_INT && d.i == 42,
	      "the raw value of 42.0 is the integer 42");
	check(ok(xtce_dyn_pack(m, p, store, &out), m, "pack 42.0")
	      && out.len == 1 && out.ptr[0] == 42,
	      "42.0 is packed as 42");
	d = xtce_dyn_float_datum(256.0);
	r = xtce_dyn_store_set(m, store, slot, &d);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_RANGE,
	      "256.0 is more than the encoding holds");
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Sets a float type with a calibrator, 2x + 1, held in an 8-bit unsigned
 * IntegerDataEncoding: until a packet holding it is unpacked, its raw
 * value is XTCE_DYN_RAW_NOT_YET_ENCODED, as the Rust store's is
 * RawValue::NotYetEncoded, not its engineering value; once one is, it is
 * the integer the packet held. Packing it from its engineering value
 * inverts the calibrator, under calibrator-inverse:invert (undefined
 * 158). */
static void run_not_yet_encoded_raw(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<FloatParameterType name=\"F\" sizeInBits=\"64\">"
		"<IntegerDataEncoding sizeInBits=\"8\"><DefaultCalibrator>"
		"<PolynomialCalibrator>"
		"<Term coefficient=\"1\" exponent=\"0\"/>"
		"<Term coefficient=\"2\" exponent=\"1\"/>"
		"</PolynomialCalibrator></DefaultCalibrator>"
		"</IntegerDataEncoding></FloatParameterType>"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"F\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<EntryList><ParameterRefEntry parameterRef=\"X\"/>"
		"</EntryList></SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_slot slot;
	xtce_dyn_node p, got;
	xtce_dyn_datum d;
	xtce_dyn_raw_state state = XTCE_DYN_RAW_VALUE;
	xtce_bytes_ref out;
	uint8_t packet[1];

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
					       "all:tcsxtce-0,"
					       "calibrator-inverse:invert",
					       &m, NULL),
		NULL, "a calibrated float"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/X", &slot, NULL, 0,
			      NULL),
	   m, "/Sat/X");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	check(ok(xtce_dyn_store_get_raw(m, store, slot, &d, &state), m,
		 "an unset raw value")
	      && state == XTCE_DYN_RAW_UNSET,
	      "an unset slot has no raw value");
	d = xtce_dyn_float_datum(7.0);
	ok(xtce_dyn_store_set(m, store, slot, &d), m, "7.0 is set");
	check(ok(xtce_dyn_store_get_raw(m, store, slot, &d, &state), m,
		 "a raw value not yet encoded")
	      && state == XTCE_DYN_RAW_NOT_YET_ENCODED,
	      "a calibrated value set has no raw value until unpacked");
	/* out holds bytes only if packing succeeded: without them there is
	 * nothing to unpack, and reading out.ptr would read no packet. */
	if (!ok(xtce_dyn_pack(m, p, store, &out), m, "pack 7.0")
	    || out.len != 1) {
		check(0, "7.0 is packed into the one byte that the rest of "
			 "this case unpacks; it is skipped");
		goto done;
	}
	check(out.ptr[0] == 3, "7.0 is packed as 3");
	packet[0] = out.ptr[0];
	ok(xtce_dyn_unpack(m, p, packet, sizeof packet, scratch, &got), m,
	   "unpack P");
	ok(xtce_dyn_commit(store, scratch), m, "commit P");
	check(has_raw(m, store, slot, &d, "an unpacked raw value")
	      && d.kind == XTCE_DYN_KIND_INT && d.i == 3,
	      "the unpacked raw value is 3");
done:
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Reads a raw comparison (useCalibratedValue="false") of a local
 * parameter whose type has no data encoding under each reading of
 * --resolve-open raw-no-encoding (incomplete 31): refused by default;
 * under calibrated-as-raw, the comparison reads the calibrated value, as
 * the Rust and Python codecs give it. */
static void run_raw_no_encoding(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"C\" signed=\"false\""
		" sizeInBits=\"8\"/></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"N\" parameterTypeRef=\"C\">"
		"<ParameterProperties dataSource=\"local\"/></Parameter>"
		"</ParameterSet></TelemetryMetaData><CommandMetaData>"
		"<MetaCommandSet><MetaCommand name=\"Cmd\">"
		"<CommandContainer name=\"CmdC\"><EntryList/>"
		"</CommandContainer><VerifierSet>"
		"<CompleteVerifier name=\"Done\">"
		"<Comparison parameterRef=\"N\" value=\"6\""
		" useCalibratedValue=\"false\"/>"
		"<CheckWindow timeToStartChecking=\"PT0S\""
		" timeToStopChecking=\"PT10S\"/>"
		"</CompleteVerifier></VerifierSet></MetaCommand>"
		"</MetaCommandSet></CommandMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_node cmd;
	xtce_dyn_condition_info c;
	xtce_dyn_result r;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	r = xtce_dyn_mission_read_resolved(docs, 1, NULL, &m, &why);
	check(r.error == XTCE_DYN_ERROR_MODEL_UNSUPPORTED && m == NULL
	      && read_error_says(why, "raw-no-encoding:reject"),
	      "a raw comparison of a value without an encoding is refused");
	if (!ok(xtce_dyn_mission_read_resolved(
			docs, 1, "raw-no-encoding:calibrated-as-raw", &m, NULL),
		NULL, "raw-no-encoding:calibrated-as-raw"))
		return;
	ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Cmd", &cmd, NULL,
				 0, NULL),
	   m, "/Sat/Cmd");
	check(ok(xtce_dyn_verifier_condition(m, cmd, 0, 0, &c), m,
		 "the comparison")
	      && c.kind == XTCE_DYN_CONDITION_COMPARE
	      && c.op == XTCE_DYN_OP_EQ && c.left.calibrated,
	      "calibrated-as-raw compares the calibrated value");
	xtce_dyn_mission_free(m);
}

/** Sets a raw value outside its type's ValidRange, 0 to 100: refused
 * with XTCE_DYN_ERROR_SET_OUT_OF_RANGE by default; taken and packed as it
 * is once xtce_dyn_store_skip_raw_range_check() skips the check, and
 * refused when packed once the check is made again. A raw value its 8-bit
 * encoding doesn't hold is refused whether or not the check is skipped. */
static void run_raw_range(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"I\" signed=\"true\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"<ValidRange minInclusive=\"0\" maxInclusive=\"100\"/>"
		"</IntegerParameterType>"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"I\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<EntryList><ParameterRefEntry parameterRef=\"X\"/>"
		"</EntryList></SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_slot slot;
	xtce_dyn_node p;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	xtce_bytes_ref out;
	int skip;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
						"valid-range:runtime-error",
						&m, NULL),
		NULL, "a ranged type"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/X", &slot, NULL, 0,
			      NULL),
	   m, "/Sat/X");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	check(!xtce_dyn_store_skips_raw_range_check(store),
	      "the range check is made by default");
	d = xtce_dyn_int_datum(101);
	r = xtce_dyn_store_set_raw(m, store, slot, &d);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_OUT_OF_RANGE,
	      "raw 101 is outside the range");
	d = xtce_dyn_int_datum(100);
	ok(xtce_dyn_store_set_raw(m, store, slot, &d), m, "raw 100 is in it");
	xtce_dyn_store_skip_raw_range_check(store, true);
	check(xtce_dyn_store_skips_raw_range_check(store), "the check skipped");
	d = xtce_dyn_int_datum(127);
	ok(xtce_dyn_store_set_raw(m, store, slot, &d), m,
	   "raw 127 taken with the check skipped");
	check(ok(xtce_dyn_pack(m, p, store, &out), m, "pack raw 127")
	      && out.len == 1 && out.ptr[0] == 127,
	      "raw 127 packed as it is");
	xtce_dyn_store_skip_raw_range_check(store, false);
	r = xtce_dyn_pack(m, p, store, &out);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.packet == XTCE_PK_OUT_OF_RANGE,
	      "raw 127 refused when packed with the check made");
	for (skip = 0; skip < 2; skip++) {
		xtce_dyn_store_skip_raw_range_check(store, skip != 0);
		d = xtce_dyn_int_datum(256);
		r = xtce_dyn_store_set_raw(m, store, slot, &d);
		check(r.status == XTCE_DYN_STATUS_SET
		      && r.error == XTCE_DYN_ERROR_SET_RANGE,
		      "raw 256 is more than the encoding holds");
	}
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Packs a container whose base's RestrictionCriteria fixes Apid at 5,
 * with Apid left unset, under each reading of --resolve-open
 * restriction-encode (incomplete 7): fill-missing packs 5, and reject,
 * the default, and must-give refuse it with XTCE_DYN_ERROR_NOT_GIVEN.
 * Apid set to 5 packs under every reading. */
static void run_restriction_encode(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"U8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"Apid\" parameterTypeRef=\"U8\"/>"
		"<Parameter name=\"V\" parameterTypeRef=\"U8\"/>"
		"</ParameterSet><ContainerSet>"
		"<SequenceContainer name=\"Header\" abstract=\"true\">"
		"<EntryList><ParameterRefEntry parameterRef=\"Apid\"/>"
		"</EntryList></SequenceContainer>"
		"<SequenceContainer name=\"Hk\"><EntryList>"
		"<ParameterRefEntry parameterRef=\"V\"/></EntryList>"
		"<BaseContainer containerRef=\"Header\"><RestrictionCriteria>"
		"<Comparison parameterRef=\"Apid\" value=\"5\"/>"
		"</RestrictionCriteria></BaseContainer></SequenceContainer>"
		"</ContainerSet></TelemetryMetaData></SpaceSystem>";
	/* Each reading, and whether it packs Apid unset. */
	static const struct {
		/* The --resolve-open value. */
		const char *resolve;
		/* Whether Apid left unset is packed as 5. */
		bool fills;
	} cases[] = {
		{"", false},
		{"restriction-encode:fill-missing", true},
		{"restriction-encode:must-give", false},
		{"restriction-encode:reject", false},
	};
	xtce_dyn_document docs[1];
	size_t i;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	for (i = 0; i < sizeof cases / sizeof cases[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_store *store = NULL;
		xtce_dyn_slot apid, v;
		xtce_dyn_node hk;
		xtce_dyn_datum d;
		xtce_dyn_result r;
		xtce_bytes_ref out;
		char msg[1024];

		if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
						       cases[i].resolve[0]
						       ? cases[i].resolve
						       : NULL, &m, NULL),
			NULL, cases[i].resolve))
			continue;
		ok(xtce_dyn_store_new(m, &store), m, "a store");
		ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/Apid", &apid,
				      NULL, 0, NULL),
		   m, "/Sat/Apid");
		ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/V", &v, NULL,
				      0, NULL),
		   m, "/Sat/V");
		ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/Hk", &hk,
				      NULL, 0, NULL),
		   m, "/Sat/Hk");
		d = xtce_dyn_int_datum(9);
		ok(xtce_dyn_store_set(m, store, v, &d), m, "V");
		r = xtce_dyn_pack(m, hk, store, &out);
		if (cases[i].fills) {
			check(ok(r, m, cases[i].resolve) && out.len == 2
			      && out.ptr[0] == 5 && out.ptr[1] == 9,
			      "fill-missing packs Apid unset as 5");
		} else {
			xtce_dyn_describe(&r, m, msg, sizeof msg);
			check(r.status == XTCE_DYN_STATUS_PACKET
			      && r.error == XTCE_DYN_ERROR_NOT_GIVEN
			      && strstr(msg, "/Sat/Apid isn't set") == msg
			      && strstr(msg, "/Sat/Hk requires") != NULL
			      /* Settings as a C program writes them. */
			      && strstr(msg, "the resolve argument "
					"\"restriction-encode:fill-missing\"")
				 != NULL
			      && strstr(msg, "--resolve-open") == NULL
			      && strstr(msg, "Resolutions::parse") == NULL,
			      msg);
		}
		d = xtce_dyn_int_datum(5);
		ok(xtce_dyn_store_set(m, store, apid, &d), m, "Apid");
		r = xtce_dyn_pack(m, hk, store, &out);
		check(ok(r, m, cases[i].resolve) && out.len == 2
		      && out.ptr[0] == 5 && out.ptr[1] == 9,
		      "Apid set to 5 packs under every reading");
		xtce_dyn_store_free(store);
		xtce_dyn_mission_free(m);
	}
}

/** Packs a container whose XOR check's field is K, with K unset and
 * set (undefined 93): encoding always computes K, as XTCE says the field
 * holds the check computed, so K unset is computed, K set to the value
 * computed is taken, and K set to another is refused with
 * XTCE_DYN_ERROR_COMPUTED. */
static void run_check_encode(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"U8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"A\" parameterTypeRef=\"U8\"/>"
		"<Parameter name=\"K\" parameterTypeRef=\"U8\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<BinaryEncoding><ErrorDetectCorrect>"
		"<XOR parameterRef=\"K\"/></ErrorDetectCorrect>"
		"</BinaryEncoding><EntryList>"
		"<ParameterRefEntry parameterRef=\"A\"/>"
		"<ParameterRefEntry parameterRef=\"K\"/></EntryList>"
		"</SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>";
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_slot a, k;
	xtce_dyn_node p;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	xtce_bytes_ref out;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, NULL, &m, NULL), NULL,
		"the check's mission"))
		return;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/A", &a, NULL, 0,
			      NULL),
	   m, "/Sat/A");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/K", &k, NULL, 0,
			      NULL),
	   m, "/Sat/K");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	d = xtce_dyn_int_datum(0x5a);
	ok(xtce_dyn_store_set(m, store, a, &d), m, "A");
	r = xtce_dyn_pack(m, p, store, &out);
	check(ok(r, m, "K unset") && out.len == 2 && out.ptr[1] == 0x5a,
	      "K unset is computed");
	ok(xtce_dyn_store_set(m, store, k, &d), m, "K");
	r = xtce_dyn_pack(m, p, store, &out);
	check(ok(r, m, "K set") && out.len == 2 && out.ptr[1] == 0x5a,
	      "K set to the value computed is taken");
	d = xtce_dyn_int_datum(0x11);
	ok(xtce_dyn_store_set(m, store, k, &d), m, "K");
	r = xtce_dyn_pack(m, p, store, &out);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == XTCE_DYN_ERROR_COMPUTED,
	      "K set to another value is refused");
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Unpacks a packet of two times held as integers, one scaled and
 * offset and one in plain seconds, and checks that each one's raw value
 * is the count the packet held, not its seconds; then sets those counts
 * raw and packs them again. */
static void run_time_raw(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<AbsoluteTimeParameterType name=\"Stamp\">"
		"<Encoding scale=\"0.5\" offset=\"10\">"
		"<IntegerDataEncoding sizeInBits=\"16\"/></Encoding>"
		"<ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>"
		"</AbsoluteTimeParameterType>"
		"<RelativeTimeParameterType name=\"Span\"><Encoding>"
		"<IntegerDataEncoding sizeInBits=\"16\"/></Encoding>"
		"</RelativeTimeParameterType>"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"At\" parameterTypeRef=\"Stamp\"/>"
		"<Parameter name=\"For\" parameterTypeRef=\"Span\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<EntryList><ParameterRefEntry parameterRef=\"At\"/>"
		"<ParameterRefEntry parameterRef=\"For\"/></EntryList>"
		"</SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>";
	static const uint8_t data[4] = {0, 4, 0, 7};
	static const char *const names[2] = {"At", "For"};
	static const int64_t counts[2] = {4, 7};
	static const double seconds[2] = {12.0, 7.0};
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_node node, got;
	xtce_dyn_slots slots;
	xtce_dyn_slot slot[2];
	xtce_dyn_datum d;
	xtce_bytes_ref out;
	bool has;
	size_t i;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, "all:tcsxtce-0", &m,
					       NULL),
		NULL, "times held as integers"))
		return;
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &node, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	for (i = 0; i < 2; i++) {
		ok(xtce_dyn_entry_slots(m, node, names[i], &slots, NULL, 0,
					NULL),
		   m, names[i]);
		slot[i] = xtce_dyn_slots_get(slots, 0);
	}
	ok(xtce_dyn_unpack(m, node, data, sizeof data, scratch, &got), m,
	   "unpacking the times");
	ok(xtce_dyn_commit(store, scratch), m, "committing the times");
	for (i = 0; i < 2; i++) {
		check(has_raw(m, store, slot[i], &d, "a time's raw value")
		      && d.kind == XTCE_DYN_KIND_INT && d.i == counts[i],
		      "a time's raw value is the count the packet held");
		ok(xtce_dyn_store_get(m, store, slot[i], &d, &has), m,
		   "a time's value");
		check(has && d.kind == XTCE_DYN_KIND_TIME
			      && d.f == seconds[i],
		      "a time's value is its seconds");
	}
	xtce_dyn_store_free(store);
	store = NULL;
	ok(xtce_dyn_store_new(m, &store), m, "another store");
	for (i = 0; i < 2; i++) {
		d = xtce_dyn_int_datum(counts[i]);
		ok(xtce_dyn_store_set_raw(m, store, slot[i], &d), m,
		   "a time's count set raw");
	}
	if (ok(xtce_dyn_pack(m, node, store, &out), m, "packing the counts"))
		check(out.len == sizeof data
			      && memcmp(out.ptr, data, sizeof data) == 0,
		      "the counts set raw are packed as they are");
	xtce_dyn_store_free(store);
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
}

/** Runs every vector: unpacks it, and packs it again to the bytes the
 * generated codecs give.
 *
 * @param m    The mission.
 * @param dir  The directory of the demo mission's files. */
static void run_vectors(xtce_dyn_mission *m, const char *dir)
{
	char path[4096];
	size_t vlen, elen;
	unsigned char *vectors, *expected;
	char *v, *e, *vnext, *enext;
	xtce_dyn_space top = xtce_dyn_top(m);
	xtce_dyn_node roots[3];
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_store *store = NULL;
	unsigned char data[70000], want[70000];
	int matched = 0;

	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, top, "/Demo/CCSDSPacket", &roots[0], NULL, 0,
			      NULL),
	   m, "the telemetry root");
	ok(xtce_dyn_meta_command(m, top, "/Demo/CCSDSCommand", &roots[1],
				 NULL, 0, NULL),
	   m, "the command root");
	ok(xtce_dyn_container(m, top, "/Demo/Housekeeping", &roots[2], NULL, 0,
			      NULL),
	   m, "Housekeeping");
	snprintf(path, sizeof path, "%s/vectors.txt", dir);
	vectors = slurp(path, &vlen);
	snprintf(path, sizeof path, "%s/vectors.expected", dir);
	expected = slurp(path, &elen);
	check(vectors != NULL && expected != NULL, "the vector files");
	if (vectors == NULL || expected == NULL)
		return;
	for (v = (char *)vectors, e = (char *)expected; *v && *e;
	     v = vnext, e = enext) {
		char kind[8], *hex, *again;
		size_t n, wn;
		xtce_dyn_node root, got;
		xtce_bytes_ref out;
		xtce_dyn_result r;
		int same;

		vnext = strchr(v, '\n');
		enext = strchr(e, '\n');
		if (vnext == NULL || enext == NULL)
			break;
		*vnext++ = 0;
		*enext++ = 0;
		if (sscanf(v, "%7s", kind) != 1 || kind[0] == '#') {
			enext = e;
			continue;
		}
		root = strcmp(kind, "tm") == 0 ? roots[0]
		       : strcmp(kind, "tc") == 0 ? roots[1] : roots[2];
		hex = strchr(v, ' ');
		while (hex != NULL && *hex == ' ')
			hex++;
		n = unhex(hex, data, sizeof data);
		again = strstr(e, " | ");
		again = again != NULL ? again + 3 : e;
		r = xtce_dyn_unpack(m, root, data, n, scratch, &got);
		if (strncmp(e, "error:", 6) == 0) {
			check(r.status != 0, v);
			matched += r.status != 0;
			continue;
		}
		if (!ok(r, m, v))
			continue;
		/* A store of its own, so that nothing an earlier packet
		 * set is packed. */
		xtce_dyn_store_free(store);
		store = NULL;
		ok(xtce_dyn_store_new(m, &store), m, "a store");
		ok(xtce_dyn_commit(store, scratch), m, "commit");
		r = xtce_dyn_pack(m, got, store, &out);
		if (strncmp(again, "error:", 6) == 0) {
			check(r.status != 0, v);
			matched += r.status != 0;
			continue;
		}
		wn = unhex(again, want, sizeof want);
		same = r.status == 0 && out.len == wn
		       && memcmp(out.ptr, want, wn) == 0;
		check(same, v);
		matched += same;
	}
	printf("dyn_test: %d vectors unpack and pack as expected\n", matched);
	check(inputs_checked, "IsEven was called, and its inputs checked");
	check(matched > 290, "the vectors");
	free(vectors);
	free(expected);
	xtce_dyn_store_free(store);
	xtce_dyn_scratch_free(scratch);
}

/** Counts alarm levels.
 *
 * @param ctx      The count.
 * @param pattern  The value's name, `[]` where each index goes.
 * @param len      Its length.
 * @param index    Its indices.
 * @param rank     How many there are.
 * @param level    Its level. */
static void count_level(void *ctx, const char *pattern, size_t len,
			const unsigned *index, size_t rank, int level)
{
	(void)pattern;
	(void)len;
	(void)index;
	(void)rank;
	(void)level;
	(*(int *)ctx)++;
}

/* The outputs of Hooked's algorithms, as xtce_dyn_derived gives them. */
struct outputs {
	/* How many outputs were given. */
	int count;
	/* Whether HkMin has a value. */
	bool has_min;
	/* HkMin's value. */
	double min;
	/* Whether HkMax has a value. */
	bool has_max;
	/* HkMax's value. */
	double max;
};

/** Keeps the outputs of Hooked's algorithms, which are doubles.
 *
 * @param ctx   The outputs.
 * @param name  The output's name, without a NUL.
 * @param len   Its bytes.
 * @param v     Its value. */
static void keep_output(void *ctx, const char *name, size_t len,
			const xtce_dyn_output *v)
{
	struct outputs *o = ctx;
	bool present = v->present && v->form == XTCE_PK_OUTPUT_FLOAT;

	o->count++;
	if (len == 5 && memcmp(name, "HkMin", 5) == 0) {
		o->has_min = present;
		o->min = v->value;
	} else if (len == 5 && memcmp(name, "HkMax", 5) == 0) {
		o->has_max = present;
		o->max = v->value;
	}
}

/** Keeps the output of Typed's Total, a double, in `min`.
 *
 * @param ctx   The outputs.
 * @param name  The output's name, without a NUL.
 * @param len   Its bytes.
 * @param v     Its value. */
static void keep_total(void *ctx, const char *name, size_t len,
		       const xtce_dyn_output *v)
{
	struct outputs *o = ctx;

	o->count++;
	if (len == 7 && memcmp(name, "TyTotal", 7) == 0) {
		o->has_min = v->present && v->form == XTCE_PK_OUTPUT_FLOAT;
		o->min = v->value;
	}
}

/* A field's name and the value a callback gave it. */
struct field_value {
	/* The field's name. */
	const char *name;
	/* What it was given, or 99 if nothing. */
	int value;
};

/** Keeps the value a callback gives one field.
 *
 * @param ctx   The field_value.
 * @param name  A field's name, without a NUL.
 * @param len   Its bytes.
 * @param v     Its validity or alarm level. */
static void keep_field(void *ctx, const char *name, size_t len, int v)
{
	struct field_value *f = ctx;

	if (strlen(f->name) == len && memcmp(f->name, name, len) == 0)
		f->value = v;
}

/* An alarm's name and the level a callback gave it. */
struct alarm_value {
	/* The value's name with its indices, such as "AlSamples[1]". */
	const char *name;
	/* Its level, or 99 if none was given. */
	int level;
};

/** Keeps the level a callback gives one alarm, its name made from its
 * pattern and indices.
 *
 * @param ctx      The alarm_value.
 * @param pattern  The value's name, `[]` where each index goes, without a
 *                 NUL.
 * @param len      Its bytes.
 * @param index    Its indices.
 * @param rank     How many there are.
 * @param level    Its level. */
static void keep_level(void *ctx, const char *pattern, size_t len,
		       const unsigned *index, size_t rank, int level)
{
	struct alarm_value *a = ctx;
	xtce_pk_alarm al = {0};
	char p[64], name[80];

	if (len >= sizeof p || rank > XTCE_PK_MAX_RANK)
		return;
	memcpy(p, pattern, len);
	p[len] = 0;
	al.pattern = p;
	al.rank = (uint8_t)rank;
	memcpy(al.index, index, rank * sizeof *index);
	if (xtce_pk_alarm_text(&al, name, sizeof name) < sizeof name
	    && strcmp(name, a->name) == 0)
		a->level = level;
}

/** Reads the mission of run_command_alarm_check under a reading of
 * --resolve-open command-alarm-check (undefined 153).
 *
 * @param doc      The document.
 * @param len      Its bytes.
 * @param reading  The reading, such as "command-alarm-check:on-set", or
 *                 NULL for the default.
 * @param m        Where the mission goes.
 * @return         The result of reading it. */
static xtce_dyn_result read_command_alarm(const char *doc, size_t len,
					  const char *reading,
					  xtce_dyn_mission **m)
{
	xtce_dyn_document docs[1];

	docs[0] = XTCE_DYN_DOC("cac.xtce", doc, len);
	return xtce_dyn_mission_read_resolved(docs, 1, reading, m, NULL);
}

/** Checks --resolve-open command-alarm-check (undefined 153) through the
 * C bridge: Lvl, of a CommandMetaData's parameter type with a warning
 * outside 0 to 10, is set by Cmd's ParameterToSet and packed by Cmd.
 * The default, reject, refuses the document; on-set says the
 * ParameterToSet's alarm is checked (check_alarm) and
 * xtce_dyn_set_alarms gives Lvl's level as set; decode-only says it
 * isn't, and refuses xtce_dyn_set_alarms, naming on-set. */
static void run_command_alarm_check(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><CommandMetaData><ParameterTypeSet>\n"
		"<IntegerParameterType name=\"Level\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/><DefaultAlarm>"
		"<StaticAlarmRanges rangeForm=\"outside\">"
		"<WarningRange minInclusive=\"0\" maxInclusive=\"10\"/>"
		"</StaticAlarmRanges></DefaultAlarm></IntegerParameterType>\n"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"Lvl\" parameterTypeRef=\"Level\"/>"
		"</ParameterSet><ArgumentTypeSet>"
		"<IntegerArgumentType name=\"A8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerArgumentType>"
		"</ArgumentTypeSet><MetaCommandSet>\n"
		"<MetaCommand name=\"Cmd\"><ArgumentList>"
		"<Argument name=\"Op\" argumentTypeRef=\"A8\""
		" initialValue=\"0\"/>"
		"</ArgumentList>"
		"<CommandContainer name=\"CmdC\"><EntryList>"
		"<ArgumentRefEntry argumentRef=\"Op\"/>"
		"<ParameterRefEntry parameterRef=\"Lvl\"/>"
		"</EntryList></CommandContainer><ParameterToSetList>"
		"<ParameterToSet parameterRef=\"Lvl\"><NewValue>5</NewValue>"
		"</ParameterToSet></ParameterToSetList></MetaCommand>\n"
		"</MetaCommandSet></CommandMetaData></SpaceSystem>\n";
	static const char *const readings[2] = {
		"command-alarm-check:on-set", "command-alarm-check:decode-only"
	};
	xtce_dyn_mission *m = NULL;
	size_t i;

	check(read_command_alarm(doc, sizeof doc - 1, NULL, &m).status
	      != XTCE_DYN_STATUS_OK,
	      "command-alarm-check:reject refuses the document");
	xtce_dyn_mission_free(m);
	for (i = 0; i < 2; i++) {
		int on_set = i == 0;
		xtce_dyn_parameter_to_set_info s;
		struct alarm_value lvl = {"Lvl", 99};
		xtce_dyn_store *store = NULL;
		xtce_dyn_node cmd;
		xtce_dyn_slot op, slot;
		xtce_dyn_datum d;
		xtce_dyn_result r;
		char msg[512];

		m = NULL;
		if (!ok(read_command_alarm(doc, sizeof doc - 1, readings[i],
					   &m),
			NULL, readings[i]))
			continue;
		if (!ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Cmd",
					      &cmd, NULL, 0, NULL),
			m, "Cmd")
		    || !ok(xtce_dyn_argument(m, cmd, "Op", &op, NULL, 0, NULL),
			   m, "Op")
		    || !ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/Lvl",
					      &slot, NULL, 0, NULL),
			   m, "Lvl")
		    || !ok(xtce_dyn_store_new(m, &store), m, "a store")) {
			xtce_dyn_mission_free(m);
			continue;
		}
		check(ok(xtce_dyn_parameter_to_set(m, cmd, 0, &s), m,
			 "Lvl's ParameterToSet")
		      && s.check_alarm == on_set,
		      on_set ? "on-set checks a ParameterToSet's alarm"
			     : "decode-only doesn't check its alarm");
		memset(&d, 0, sizeof d);
		d.kind = XTCE_DYN_KIND_INT;
		d.i = 1;
		ok(xtce_dyn_store_set(m, store, op, &d), m, "set Op");
		d.i = 11;
		ok(xtce_dyn_store_set(m, store, slot, &d), m, "set Lvl");
		r = xtce_dyn_set_alarms(m, cmd, store, keep_level, &lvl);
		if (on_set) {
			check(ok(r, m, "the alarms of values set")
			      && lvl.level == XTCE_PK_WARNING,
			      "on-set: Lvl set to 11 is at warning");
		} else {
			xtce_dyn_describe(&r, m, msg, sizeof msg);
			check(r.status == XTCE_DYN_STATUS_UNSUPPORTED
			      && lvl.level == 99
			      && strstr(msg, "command-alarm-check:on-set")
			      && strstr(msg, "undefined 153"),
			      "decode-only refuses the alarms of values set");
		}
		xtce_dyn_store_free(store);
		xtce_dyn_mission_free(m);
	}
}

/** Counts frames.
 *
 * @param ctx    The count.
 * @param frame  The frame.
 * @param len    Its bytes. */
static void count_frame(void *ctx, const uint8_t *frame, size_t len)
{
	(void)frame;
	(void)len;
	(*(int *)ctx)++;
}

/** The frames a stream gives: how many, and the first. */
struct frames {
	/* How many frames. */
	int count;
	/* The first frame's bytes, as many as fit. */
	uint8_t first[16];
	/* How many bytes the first frame has. */
	size_t first_len;
};

/** Keeps a frame a stream gives: counts it, and keeps the first.
 *
 * @param ctx    The struct frames.
 * @param frame  The frame's bytes.
 * @param len    How many. */
static void keep_frame(void *ctx, const uint8_t *frame, size_t len)
{
	struct frames *f = ctx;

	if (f->count++ == 0) {
		f->first_len = len;
		memcpy(f->first, frame, len < sizeof f->first
			       ? len : sizeof f->first);
	}
}

/** Checks that stream algorithms with Constants are given them: Veiled's
 * bytes CC AA 99 55 0E 0D 0C 0B, XORed with Unveil's mask 0x0F, are
 * C3 A5 96 5A 01 02 03 04; and Unveiled finds Clear's frames, inverted
 * and veiled, once Turn, given ones, inverts the bits back: the first of
 * the two given is C3 A5 96 5A B3 D5 A0 81, as Verify needs a pattern of
 * its own after the one Search found (Q-frames-1).
 *
 * @param m  The demo mission, its algorithms set. */
static void run_constants(xtce_dyn_mission *m)
{
	static const uint8_t veiled[] = {0xcc, 0xaa, 0x99, 0x55,
					 0x0e, 0x0d, 0x0c, 0x0b};
	static const uint8_t clear[] = {0xc3, 0xa5, 0x96, 0x5a,
					0x01, 0x02, 0x03, 0x04};
	static const uint8_t found[] = {0xc3, 0xa5, 0x96, 0x5a,
					0xb3, 0xd5, 0xa0, 0x81};
	static const char *unveiled =
		"335566aa24baa8cf335566aae0f05f3f335566aaac13360f"
		"335566aa43255071335566aab8e56bc5335566aad9026496";
	uint8_t data[64];
	size_t n = unhex(unveiled, data, sizeof data);
	xtce_dyn_deframer *d = NULL;
	struct frames f = {0};

	if (ok(xtce_dyn_stream(m, "/Demo/Veiled", &d, NULL, 0, NULL), m,
	       "Veiled")) {
		ok(xtce_dyn_deframer_push(d, veiled, sizeof veiled,
					  keep_frame, &f, NULL, 0, NULL),
		   m, "Veiled's push");
		check(f.count == 1 && f.first_len == sizeof clear
		      && memcmp(f.first, clear, sizeof clear) == 0,
		      "Veiled's bytes unveiled with the mask");
		xtce_pk_sync_status none = {0};
		check(!xtce_dyn_deframer_status(d, 0, &none),
		      "a CustomStream has no synchronizer status");
		xtce_dyn_deframer_free(d);
	}
	memset(&f, 0, sizeof f);
	if (ok(xtce_dyn_stream(m, "/Demo/Unveiled", &d, NULL, 0, NULL), m,
	       "Unveiled")) {
		ok(xtce_dyn_deframer_push(d, data, n, keep_frame, &f, NULL, 0,
					  NULL),
		   m, "Unveiled's push");
		check(f.count == 2 && f.first_len == sizeof found
		      && memcmp(f.first, found, sizeof found) == 0,
		      "Unveiled's frames found once Turn inverts");
		xtce_pk_sync_status st = {0};
		check(xtce_dyn_deframer_status(d, 0, &st)
		      && st.state == XTCE_PK_LOCK && st.inverted
		      && st.entered[XTCE_PK_LOCK] == 1
		      && st.entered[XTCE_PK_SEARCH] == 0,
		      "Unveiled's synchronizer locked, inverted, once");
		check(!xtce_dyn_deframer_status(d, 1, &st),
		      "no synchronizer status past Unveiled's");
		xtce_dyn_deframer_free(d);
	}
}

/** An InvertAlgorithm that can't say what a bit is once inverted.
 *
 * @param ctx  Unused.
 * @param bit  The bit.
 * @param out  Left alone.
 * @return     False. */
static bool invert_fails(void *ctx, uint8_t bit, uint8_t *out)
{
	(void)ctx;
	(void)bit;
	(void)out;
	return false;
}

/** An InvertAlgorithm with inputs that answers 2, which is no bit.
 *
 * @param ctx  Unused.
 * @param in   Unused.
 * @param bit  The bit.
 * @param out  Where 2 goes.
 * @return     True. */
static bool turn_two(void *ctx, const xtce_dyn_inputs *in, uint8_t bit,
		     uint8_t *out)
{
	(void)ctx;
	(void)in;
	(void)bit;
	*out = 2;
	return true;
}

/** A DecodingAlgorithm that can't decode what it is given.
 *
 * @param ctx  Unused.
 * @param b    The bytes.
 * @param n    How many.
 * @return     False. */
static bool descramble_fails(void *ctx, const uint8_t *b, size_t n)
{
	(void)ctx;
	(void)b;
	(void)n;
	return false;
}

/** Pushes bytes into a stream of the mission, which must fail as an
 * InvertAlgorithm or a DecodingAlgorithm fails.
 *
 * @param m       The mission.
 * @param path    The stream.
 * @param hex     The bytes, in hex.
 * @param packet  The XTCE_PK_ code expected: XTCE_PK_DECODE_FAILED for
 *                a DecodingAlgorithm, and otherwise an InvertAlgorithm's.
 * @param depth   Which stream's algorithm fails: 0 for the one pushed to.
 * @param named   The stream the message must name, whose algorithm fails.
 * @param words   Text the message must hold.
 * @param what    What is checked, to report. */
static void push_fails(xtce_dyn_mission *m, const char *path,
		       const char *hex, int packet, size_t depth,
		       const char *named, const char *words, const char *what)
{
	bool decode = packet == XTCE_PK_DECODE_FAILED;
	uint8_t data[128];
	size_t n = unhex(hex, data, sizeof data), len = 0;
	char why[512] = "", msg[512] = "";
	xtce_dyn_deframer *d = NULL;
	struct frames f = {0};
	xtce_dyn_result r;

	if (!ok(xtce_dyn_stream(m, path, &d, NULL, 0, NULL), m, path))
		return;
	r = xtce_dyn_deframer_push(d, data, n, keep_frame, &f, why,
				   sizeof why, &len);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == (decode ? XTCE_DYN_ERROR_DECODE
				    : XTCE_DYN_ERROR_INVERT)
	      && r.packet == packet && r.at == depth && len == strlen(why)
	      && strstr(why, named) != NULL && strstr(why, words) != NULL
	      && strstr(msg, decode ? "DecodingAlgorithm" : "InvertAlgorithm")
			 != NULL,
	      what);
	if (packet == XTCE_PK_INVERT_ANSWER)
		check(r.got_i == 2 && strstr(why, "answered 2") != NULL,
		      "the answer 2 is named");
	xtce_dyn_deframer_free(d);
}

/** Checks that an InvertAlgorithm that can't answer, or answers neither
 * 0 nor 1, stops its stream with an error naming the stream and the
 * algorithm, rather than the stream going on with the bit's complement,
 * as does a DecodingAlgorithm that can't decode its bytes, rather than
 * the stream going on without them, and then sets the demo's own
 * functions back.
 *
 * @param m  The demo mission, its algorithms set and no stream made. */
static void run_invert_failures(xtce_dyn_mission *m)
{
	static const char *clear =
		"690f3cf07ee0f295690f3cf0baaa0565690f3cf0f6496c55"
		"690f3cf0197f0a2b690f3cf0e2bf319f690f3cf083583ecc";
	static const char *unveiled =
		"335566aa24baa8cf335566aae0f05f3f335566aaac13360f"
		"335566aa43255071335566aab8e56bc5335566aad9026496";

	ok(xtce_dyn_set_bit_invert(m, "Invert", invert_fails, NULL, NULL,
				   NULL, 0, NULL), m, "Invert failing");
	push_fails(m, "/Demo/Clear", clear, XTCE_PK_INVERT_FAILED, 0,
		   "/Demo/Clear", "InvertAlgorithm Invert",
		   "Invert's false stops Clear");
	push_fails(m, "/Demo/Nested", clear, XTCE_PK_INVERT_FAILED, 1,
		   "/Demo/Clear", "InvertAlgorithm Invert",
		   "Invert's false stops Nested, a stream deep");
	ok(xtce_dyn_set_bit_invert(m, "Invert", invert, NULL, NULL,
				   NULL, 0, NULL), m, "Invert");
	ok(xtce_dyn_set_bit_invert_in(m, "Turn", turn_two, NULL, NULL,
				      NULL, 0, NULL), m, "Turn answering 2");
	push_fails(m, "/Demo/Unveiled", unveiled, XTCE_PK_INVERT_ANSWER, 0,
		   "/Demo/Unveiled", "InvertAlgorithm Turn",
		   "Turn's answer of 2 is refused");
	ok(xtce_dyn_set_bit_invert_in(m, "Turn", turn, NULL, NULL,
				      NULL, 0, NULL), m, "Turn");
	ok(xtce_dyn_set_stream_decode(m, "Descramble", descramble_fails, NULL,
				      NULL, NULL, 0, NULL),
	   m, "Descramble failing");
	push_fails(m, "/Demo/Scrambled", clear, XTCE_PK_DECODE_FAILED, 0,
		   "/Demo/Scrambled", "Descramble",
		   "Descramble's false stops Scrambled");
	ok(xtce_dyn_set_stream_decode(m, "Descramble", descramble, NULL, NULL,
				      NULL, 0, NULL), m, "Descramble");
}

/** Gives the first input of a custom algorithm as a byte, the key the
 * assigned demo's Keyed algorithms are given.
 *
 * @param in  The inputs.
 * @return    The key. */
static uint8_t key_of(const xtce_dyn_inputs *in)
{
	return (uint8_t)number(in, 0);
}

/** XORs every byte with the key: Unkey and Unseal.
 *
 * @param ctx   Unused.
 * @param in    The inputs: the key first.
 * @param b     The bytes on the wire.
 * @param n     How many.
 * @param out   Where the bytes go.
 * @param cap   The room there.
 * @param took  Where how many it took goes.
 * @param made  Where how many it made goes.
 * @return      Whether there was room. */
static bool unkey(void *ctx, const xtce_dyn_inputs *in, const uint8_t *b,
		  size_t n, uint8_t *out, size_t cap, size_t *took,
		  size_t *made)
{
	size_t i;

	(void)ctx;
	*took = *made = n;
	if (n > cap)
		return true;
	for (i = 0; i < n; i++)
		out[i] = b[i] ^ key_of(in);
	return true;
}

/** XORs every byte with the key: Key and Seal.
 *
 * @param ctx   Unused.
 * @param in    The inputs: the key first.
 * @param b     The bytes.
 * @param n     How many.
 * @param out   Where the bytes on the wire go.
 * @param cap   The room there.
 * @param made  Where how many it made goes.
 * @return      Whether there was room. */
static bool key(void *ctx, const xtce_dyn_inputs *in, const uint8_t *b,
		size_t n, uint8_t *out, size_t cap, size_t *made)
{
	size_t took;

	return unkey(ctx, in, b, n, out, cap, &took, made);
}

/** Takes a byte as the key plus the seconds over the step: Unclock.
 *
 * @param ctx   Unused.
 * @param in    The inputs: the key, and the Constant step.
 * @param b     The bytes on the wire.
 * @param n     How many.
 * @param took  Where how many it took goes.
 * @param s     Where the seconds go.
 * @return      Whether there was a byte. */
static bool unclock(void *ctx, const xtce_dyn_inputs *in, const uint8_t *b,
		    size_t n, size_t *took, double *s)
{
	(void)ctx;
	if (n < 1)
		return false;
	*took = 1;
	*s = (uint8_t)(b[0] - key_of(in)) * number(in, 1);
	return true;
}

/** Writes the seconds over the step, plus the key, as a byte: Clock.
 *
 * @param ctx   Unused.
 * @param in    The inputs: the key, and the Constant step.
 * @param s     The seconds.
 * @param out   Where the byte goes.
 * @param cap   The room there.
 * @param made  Where how many it made goes.
 * @return      Always true. */
static bool clock_(void *ctx, const xtce_dyn_inputs *in, double s,
		   uint8_t *out, size_t cap, size_t *made)
{
	(void)ctx;
	*made = 1;
	if (cap >= 1)
		out[0] = (uint8_t)((unsigned)(s / number(in, 1)) + key_of(in));
	return true;
}

/** Sums the bytes covered, the key and the bias: KeySum.
 *
 * @param ctx    Unused.
 * @param in     The inputs: the key, and the Constant bias.
 * @param data   The packet.
 * @param len    Its bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the sum.
 * @return       True: it can always compute it. */
static bool key_sum(void *ctx, const xtce_dyn_inputs *in,
		    const uint8_t *data, size_t len, size_t start,
		    size_t end, uint64_t *out)
{
	uint64_t sum = key_of(in) + (uint64_t)number(in, 1);
	size_t i;

	(void)ctx;
	for (i = start / 8; i < end / 8 && i < len; i++)
		sum += data[i];
	*out = sum;
	return true;
}

/** Reads the assigned demo mission with the options
 * tests/mission/demo-assigned.options gives, as the Makefile does.
 *
 * @param dir  The directory of the demo missions' files.
 * @return     The mission, or NULL if it couldn't be read. */
static xtce_dyn_mission *read_assigned(const char *dir)
{
	static char resolve[4096], matched[1024];
	char path[4096], *line, *next;
	size_t len, olen;
	unsigned char *doc, *opts;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;

	snprintf(path, sizeof path, "%s/demo-assigned.options", dir);
	opts = slurp(path, &olen);
	snprintf(path, sizeof path, "%s/demo-assigned.xtce", dir);
	doc = slurp(path, &len);
	check(opts != NULL && doc != NULL, path);
	if (opts == NULL || doc == NULL) {
		free(opts);
		free(doc);
		return NULL;
	}
	resolve[0] = matched[0] = 0;
	for (line = (char *)opts; *line; line = next) {
		char *buf, *value = strchr(line, ' ');

		next = strchr(line, '\n');
		if (next)
			*next++ = 0;
		else
			next = line + strlen(line);
		if (!value)
			continue;
		*value++ = 0;
		buf = strcmp(line, "--resolve-open") == 0 ? resolve
		      : strcmp(line, "--match-implementation") == 0 ? matched
		      : NULL;
		check(buf != NULL, line);
		if (!buf)
			continue;
		if (*buf)
			strcat(buf, ",");
		strcat(buf, value);
	}
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	ok(xtce_dyn_mission_read_match(docs, 1, resolve, matched, 0, NULL,
				       &m, NULL), NULL, "demo-assigned");
	free(opts);
	free(doc);
	return m;
}

/** Sets the value of a parameter in a store.
 *
 * @param m      The mission.
 * @param store  The store.
 * @param name   The parameter's name.
 * @param d      The value. */
static void set_param(xtce_dyn_mission *m, xtce_dyn_store *store,
		      const char *name, xtce_dyn_datum d)
{
	xtce_dyn_slot slot;

	if (ok(xtce_dyn_parameter(m, xtce_dyn_top(m), name, &slot, NULL, 0,
				  NULL), m, name))
		ok(xtce_dyn_store_set(m, store, slot, &d), m, name);
}

/** Checks that transforms and a checksum are given their inputs: Keyed's
 * KeyK 0x10 is the key, KeyB 01 02 is 11 12 on the wire, KeyT 6 s is
 * 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the sum of 10 11
 * 12 13 15, 5B, plus the key and the bias 3: 6E.  SetSealed's SealData
 * A0 0B is XORed with SealKey 0F on the wire: AF 04.
 *
 * @param dir  The directory of the demo missions' files. */
static void run_given(const char *dir)
{
	static const uint8_t blob[] = {1, 2}, sealed[] = {0xa0, 0x0b};
	static const uint8_t want[] = {0x10, 0x11, 0x12, 0x13, 0x15, 0x6e};
	static const uint8_t bad[] = {0x10, 0x11, 0x12, 0x13, 0x15, 0x6f};
	static const uint8_t cmd_want[] = {0x0f, 0xaf, 0x04};
	xtce_dyn_mission *m = read_assigned(dir);
	xtce_dyn_store *store = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_node keyed, cmd, got;
	xtce_dyn_slot slot;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	xtce_bytes_ref out;

	if (!m)
		return;
	ok(xtce_dyn_set_binary_from_in(m, "Unkey", unkey, NULL, NULL,
				       NULL, 0, NULL), m, "Unkey");
	ok(xtce_dyn_set_binary_to_in(m, "Key", key, NULL, NULL,
				     NULL, 0, NULL), m, "Key");
	ok(xtce_dyn_set_binary_from_in(m, "Unseal", unkey, NULL, NULL,
				       NULL, 0, NULL), m, "Unseal");
	ok(xtce_dyn_set_binary_to_in(m, "Seal", key, NULL, NULL,
				     NULL, 0, NULL), m, "Seal");
	ok(xtce_dyn_set_time_from_in(m, "Unclock", unclock, NULL, NULL,
				     NULL, 0, NULL), m, "Unclock");
	ok(xtce_dyn_set_time_to_in(m, "Clock", clock_, NULL, NULL,
				   NULL, 0, NULL), m, "Clock");
	ok(xtce_dyn_set_checksum_in(m, "KeySum", key_sum, NULL, NULL,
				    NULL, 0, NULL), m, "KeySum");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Asg/Keyed", &keyed,
			      NULL, 0, NULL), m, "Keyed");
	set_param(m, store, "/Asg/KeyK", xtce_dyn_int_datum(0x10));
	set_param(m, store, "/Asg/KeyB", xtce_dyn_bytes_datum(
			  XTCE_DYN_KIND_BINARY, blob, sizeof blob));
	set_param(m, store, "/Asg/KeyT", xtce_dyn_time_datum(6.0));
	set_param(m, store, "/Asg/KeyC", xtce_dyn_int_datum(5));
	check(ok(xtce_dyn_pack(m, keyed, store, &out), m, "pack Keyed")
	      && out.len == sizeof want
	      && memcmp(out.ptr, want, sizeof want) == 0,
	      "Keyed packed with its inputs");
	ok(xtce_dyn_unpack(m, keyed, want, sizeof want, scratch, &got), m,
	   "unpack Keyed");
	ok(xtce_dyn_commit(store, scratch), m, "commit");
	ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Asg/KeyT", &slot, NULL,
			      0, NULL), m, "KeyT");
	{
		bool has = false;

		check(ok(xtce_dyn_store_get(m, store, slot, &d, &has), m,
			 "get KeyT")
		      && has && d.f == 6.0, "KeyT unpacked with its inputs");
	}
	r = xtce_dyn_unpack(m, keyed, bad, sizeof bad, scratch, &got);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.packet == XTCE_PK_BAD_CHECKSUM, "KeyS 6F is refused");
	xtce_dyn_store_free(store);
	store = NULL;
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Asg/SetSealed", &cmd,
				 NULL, 0, NULL), m, "SetSealed");
	if (ok(xtce_dyn_entry(m, cmd, "SealKey", &slot, NULL, 0, NULL), m,
	       "SealKey")) {
		d = xtce_dyn_int_datum(0x0f);
		ok(xtce_dyn_store_set(m, store, slot, &d), m, "SealKey");
	}
	if (ok(xtce_dyn_entry(m, cmd, "SealData", &slot, NULL, 0, NULL), m,
	       "SealData")) {
		d = xtce_dyn_bytes_datum(XTCE_DYN_KIND_BINARY, sealed,
					 sizeof sealed);
		ok(xtce_dyn_store_set(m, store, slot, &d), m, "SealData");
	}
	check(ok(xtce_dyn_pack(m, cmd, store, &out), m, "pack SetSealed")
	      && out.len == sizeof cmd_want
	      && memcmp(out.ptr, cmd_want, sizeof cmd_want) == 0,
	      "SetSealed packed with its argument input");
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** The kind of U's value that peek was given, or -1 before it is. */
static int peeked_kind = -1;

/** The float U's value was, if peek was given a float. */
static double peeked_f;

/** Keeps the value of U it is given, its only input, and gives the
 * checksum 7: Peek.
 *
 * @param ctx    Unused.
 * @param in     The inputs: U.
 * @param data   The packet.
 * @param len    Its bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives 7.
 * @return       True: it can always give it. */
static bool peek(void *ctx, const xtce_dyn_inputs *in,
		 const uint8_t *data, size_t len, size_t start, size_t end,
		 uint64_t *out)
{
	xtce_dyn_input at = xtce_dyn_input_at(0);
	xtce_dyn_datum d;
	uint8_t wide[32];
	bool has = false;

	(void)ctx;
	(void)data;
	(void)len;
	(void)start;
	(void)end;
	if (xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has).status
		    == XTCE_DYN_STATUS_OK
	    && has) {
		peeked_kind = (int)d.kind;
		peeked_f = d.f;
	}
	*out = 7;
	return true;
}

/** Says whether a datum is the wide integer 2^127 + 5: its bytes, least
 * significant first, 05, fourteen zeros, 80, then zeros for its sign.
 *
 * @param kind   The datum's kind.
 * @param bytes  Its bytes.
 * @param len    How many.
 * @return       Whether it is. */
static int is_2_127_plus_5(int kind, const uint8_t *bytes, size_t len)
{
	size_t i;

	if (kind != XTCE_DYN_KIND_BIG || len < 17 || bytes[0] != 5
	    || bytes[15] != 0x80)
		return 0;
	for (i = 1; i < len; i++)
		if (i != 15 && bytes[i] != 0)
			return 0;
	return 1;
}

/** Checks that a raw value of 2^127 or more, for U, a float halved from
 * a 128-bit unsigned encoding, is packed as it is, is given as its
 * engineering value to Peek, the custom algorithm of P's checksum S,
 * while P is packed, and is given back whole after packing and after
 * unpacking. */
static void run_raw_u128(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<FloatParameterType name=\"UT\" sizeInBits=\"64\">"
		"<IntegerDataEncoding sizeInBits=\"128\"><DefaultCalibrator>"
		"<PolynomialCalibrator>"
		"<Term coefficient=\"0.5\" exponent=\"1\"/>"
		"</PolynomialCalibrator></DefaultCalibrator>"
		"</IntegerDataEncoding></FloatParameterType>"
		"<IntegerParameterType name=\"ST\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"U\" parameterTypeRef=\"UT\"/>"
		"<Parameter name=\"S\" parameterTypeRef=\"ST\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<BinaryEncoding><ErrorDetectCorrect>"
		"<Checksum name=\"custom\" parameterRef=\"S\">"
		"<InputAlgorithm name=\"Peek\"><InputSet>"
		"<InputParameterInstanceRef parameterRef=\"U\""
		" inputName=\"u\"/></InputSet></InputAlgorithm></Checksum>"
		"</ErrorDetectCorrect></BinaryEncoding><EntryList>"
		"<ParameterRefEntry parameterRef=\"U\"/>"
		"<ParameterRefEntry parameterRef=\"S\"/></EntryList>"
		"</SequenceContainer></ContainerSet></TelemetryMetaData>"
		"</SpaceSystem>";
	/* U's 16 bytes, 80, fourteen zeros, 05, most significant first,
	 * then S's 7. */
	static const uint8_t want[17] = {0x80, [15] = 5, [16] = 7};
	/* 2^127 + 5, least significant byte first, with a zero for its
	 * sign. */
	static const uint8_t raw[17] = {5, [15] = 0x80};
	xtce_dyn_document docs[1];
	xtce_bytes_ref out;
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_node p, got;
	xtce_dyn_slot u;
	xtce_dyn_datum d;

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
					       "wide-calibration:double,"
					       "calibrated-rounding:half-up",
					       &m, NULL),
		NULL, "read the raw U mission"))
		return;
	ok(xtce_dyn_set_checksum_in(m, "Peek", peek, NULL, NULL, NULL, 0,
				    NULL), m, "Peek");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL), m, "P");
	ok(xtce_dyn_entry(m, p, "U", &u, NULL, 0, NULL), m, "U");
	d = xtce_dyn_bytes_datum(XTCE_DYN_KIND_BIG, raw, sizeof raw);
	ok(xtce_dyn_store_set_raw(m, store, u, &d), m, "set U's raw value");
	check(ok(xtce_dyn_pack(m, p, store, &out), m, "pack P")
	      && out.len == sizeof want
	      && memcmp(out.ptr, want, sizeof want) == 0,
	      "U's raw value 2^127 + 5 packed as it is");
	/* Peek reads U's engineering value, as decoding gives it: half of
	 * 2^127 + 5, which is 2^126 as a double. */
	check(peeked_kind == XTCE_DYN_KIND_FLOAT && peeked_f == 0x1p126,
	      "Peek given U's engineering value, 2^126");
	check(has_raw(m, store, u, &d, "get U's raw value")
	      && is_2_127_plus_5((int)d.kind, d.bytes, d.len),
	      "U's raw value given back after packing");
	ok(xtce_dyn_unpack(m, p, want, sizeof want, scratch, &got), m,
	   "unpack P");
	ok(xtce_dyn_commit(store, scratch), m, "commit P");
	check(has_raw(m, store, u, &d, "get U's unpacked raw value")
	      && is_2_127_plus_5((int)d.kind, d.bytes, d.len),
	      "U's raw value given back after unpacking");
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/** Checks that packing fails where Peek's input reads the engineering
 * value of U, set raw to 100, which calibrates to 1000, more than U's
 * 8-bit unsigned type holds: the result names U, its raw value and the
 * input. */
static void run_raw_input_refused(void)
{
	static const char doc[] =
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"UT\" signed=\"false\""
		" sizeInBits=\"8\">"
		"<IntegerDataEncoding sizeInBits=\"8\"><DefaultCalibrator>"
		"<PolynomialCalibrator>"
		"<Term coefficient=\"10\" exponent=\"1\"/>"
		"</PolynomialCalibrator></DefaultCalibrator>"
		"</IntegerDataEncoding></IntegerParameterType>"
		"<IntegerParameterType name=\"ST\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"U\" parameterTypeRef=\"UT\"/>"
		"<Parameter name=\"S\" parameterTypeRef=\"ST\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<BinaryEncoding><ErrorDetectCorrect>"
		"<Checksum name=\"custom\" parameterRef=\"S\">"
		"<InputAlgorithm name=\"Peek\"><InputSet>"
		"<InputParameterInstanceRef parameterRef=\"U\""
		" inputName=\"u\"/></InputSet></InputAlgorithm></Checksum>"
		"</ErrorDetectCorrect></BinaryEncoding><EntryList>"
		"<ParameterRefEntry parameterRef=\"U\"/>"
		"<ParameterRefEntry parameterRef=\"S\"/></EntryList>"
		"</SequenceContainer></ContainerSet></TelemetryMetaData>"
		"</SpaceSystem>";
	static const char said[] =
		"/Sat/U is set raw, to 100, which gives no engineering value "
		"of its type";
	xtce_dyn_document docs[1];
	xtce_bytes_ref out;
	xtce_dyn_mission *m = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_node p;
	xtce_dyn_slot u;
	xtce_dyn_datum d;
	xtce_dyn_result r;
	char text[1024];

	docs[0] = XTCE_DYN_DOC(NULL, doc, sizeof doc - 1);
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1,
					       "calibrated-rounding:half-up",
					       &m, NULL),
		NULL, "read the tenfold U mission"))
		return;
	ok(xtce_dyn_set_checksum_in(m, "Peek", peek, NULL, NULL, NULL, 0,
				    NULL), m, "Peek");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL), m, "P");
	ok(xtce_dyn_entry(m, p, "U", &u, NULL, 0, NULL), m, "U");
	d.kind = XTCE_DYN_KIND_INT;
	d.i = 100;
	ok(xtce_dyn_store_set_raw(m, store, u, &d), m, "set U's raw 100");
	r = xtce_dyn_pack(m, p, store, &out);
	xtce_dyn_describe(&r, m, text, sizeof text);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == XTCE_DYN_ERROR_RAW_INPUT
	      && r.got_kind == XTCE_DYN_GOT_INT && r.got_i == 100
	      && strncmp(text, said, sizeof said - 1) == 0
	      && strstr(text, "but input u of the algorithm Peek reads its "
			      "engineering value") != NULL,
	      text);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
}

/* What a callback was given, as text: each name and value, after a comma
 * but the first. */
struct named_text {
	/* The text, NUL-terminated. */
	char text[256];
	/* Its length. */
	size_t len;
};

/** Adds a name and a number to a named_text.
 *
 * @param t     The named_text.
 * @param name  The name, without a NUL.
 * @param len   Its bytes.
 * @param v     The number. */
static void add_named(struct named_text *t, const char *name, size_t len,
		      double v)
{
	int n = snprintf(t->text + t->len, sizeof t->text - t->len,
			 "%s%.*s=%g", t->len ? "," : "", (int)len, name, v);

	if (n > 0 && (size_t)n < sizeof t->text - t->len)
		t->len += (size_t)n;
}

/** Keeps an output's name and value, as xtce_dyn_derived gives them.
 *
 * @param ctx   The named_text.
 * @param name  The output's name, without a NUL.
 * @param len   Its bytes.
 * @param v     Its value. */
static void keep_named_output(void *ctx, const char *name, size_t len,
			      const xtce_dyn_output *v)
{
	add_named(ctx, name, len, v->present ? v->value : -1.0);
}

/** Keeps a field's name and validity, as xtce_dyn_validity gives them.
 *
 * @param ctx    The named_text.
 * @param name   The field's name, without a NUL.
 * @param len    Its bytes.
 * @param valid  Its validity. */
static void keep_named_validity(void *ctx, const char *name, size_t len,
				int valid)
{
	add_named(ctx, name, len, valid);
}

/** Checks that algorithm outputs and fields' validity are reported by
 * their XTCE names, not by the identifiers generated code gives them,
 * which differ for names reserved there (w, r, value, len) or not in snake
 * case (seqCount, upTime, W).
 *
 * @param dir  The directory of the demo missions' files. */
static void run_derived_names(const char *dir)
{
	static const unsigned char packet[] = {1, 7, 9};
	char path[4096];
	size_t len;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_node p, got;
	struct named_text outputs = {{0}, 0}, valid = {{0}, 0};

	snprintf(path, sizeof path, "%s/derived-names.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(path, doc, len);
	if (ok(xtce_dyn_mission_read(docs, 1, &m, NULL), NULL,
	       "read derived-names.xtce")) {
		ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
		ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL,
				      0, NULL), m, "P");
		ok(xtce_dyn_unpack(m, p, packet, sizeof packet, scratch, &got),
		   m, "unpack P");
		ok(xtce_dyn_derived(m, scratch, keep_named_output, &outputs),
		   m, "derived");
		ok(xtce_dyn_validity(m, scratch, keep_named_validity, &valid),
		   m, "validity");
		check(strcmp(outputs.text,
			     "w=2,r=3,seqCount=4,value=5,W=6") == 0,
		      outputs.text);
		check(strcmp(valid.text, "len=1,upTime=1") == 0, valid.text);
	}
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
	free(doc);
}

/** Seen's function for validity-withhold.xtce: X times 100, or 0.5 when
 * it isn't given X.
 *
 * @param ctx  Unused.
 * @param in   The inputs: x.
 * @param out  Where Saw goes.
 * @param m    How many outputs: 1.
 * @return     True: it always gives Saw. */
static bool seen(void *ctx, const xtce_dyn_inputs *in, double *out, size_t m)
{
	double x = number(in, 0);

	(void)ctx;
	(void)m;
	*out = isnan(x) ? 0.5 : x * 100.0;
	return true;
}

/** Checks what a false ValidityCondition does to what its value feeds
 * (undefined 119) under each reading of --resolve-open validity-effect
 * and withheld-input, on validity-withhold.xtce, as
 * rust/tests/validity_withhold.rs does in the other forms: the packet
 * 00 01 09 07 03 holds M 0, so X is invalid. Outputs absent show as -1.
 *
 * @param dir  The directory of the missions' files. */
static void run_validity_withhold(const char *dir)
{
	static const unsigned char packet[] = {0, 1, 9, 7, 3};
	static const char base[] = "calibrated-rounding:half-up";
	/* Each reading, and the validity, level of Y, W and outputs it
	 * gives. */
	static const struct {
		/* The readings, after base. */
		const char *flags;
		/* X's and Z's validity. */
		const char *valid;
		/* Y's level. */
		int level;
		/* W. */
		double w;
		/* Sum and Saw. */
		const char *outputs;
	} cases[] = {
		{"validity-effect:no-alarm", "X=0,Z=1", XTCE_PK_CRITICAL, 30.0,
		 "Sum=2,Saw=100"},
		{"validity-effect:withhold,withheld-input:absent", "X=0,Z=-1",
		 XTCE_PK_WARNING, 30.0, "Sum=-1,Saw=0.5"},
		{"validity-effect:withhold,withheld-input:skip", "X=0,Z=-1",
		 XTCE_PK_WARNING, 30.0, "Sum=-1,Saw=-1"},
		{"validity-effect:withhold-calibration,withheld-input:absent",
		 "X=0,Z=-1", XTCE_PK_WARNING, 3.0, "Sum=-1,Saw=0.5"},
	};
	char path[4096], flags[256];
	size_t len, i;
	unsigned char *doc;
	xtce_dyn_document docs[1];

	snprintf(path, sizeof path, "%s/validity-withhold.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(path, doc, len);
	for (i = 0; i < sizeof cases / sizeof cases[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_scratch *scratch = NULL;
		xtce_dyn_store *store = NULL;
		xtce_dyn_node p, got;
		xtce_dyn_slot w;
		xtce_dyn_datum d;
		bool has = false;
		struct alarm_value y = {"Y", 99};
		struct named_text outputs = {{0}, 0}, valid = {{0}, 0};

		snprintf(flags, sizeof flags, "%s,%s", base, cases[i].flags);
		if (!ok(xtce_dyn_mission_read_resolved(docs, 1, flags, &m,
						       NULL),
			NULL, flags))
			continue;
		ok(xtce_dyn_set_outputs(m, "Seen", seen, NULL, NULL, NULL, 0,
					NULL),
		   m, "set Seen");
		ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
		ok(xtce_dyn_store_new(m, &store), m, "a store");
		ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL,
				      0, NULL), m, "P");
		ok(xtce_dyn_parameter(m, xtce_dyn_top(m), "/Sat/W", &w, NULL,
				      0, NULL), m, "W");
		ok(xtce_dyn_unpack(m, p, packet, sizeof packet, scratch, &got),
		   m, "unpack P");
		ok(xtce_dyn_validity(m, scratch, keep_named_validity, &valid),
		   m, "validity");
		ok(xtce_dyn_alarms(m, scratch, keep_level, &y), m,
		   "alarms");
		ok(xtce_dyn_derived(m, scratch, keep_named_output, &outputs),
		   m, "derived");
		ok(xtce_dyn_commit(store, scratch), m, "commit");
		ok(xtce_dyn_store_get(m, store, w, &d, &has), m, "get W");
		check(strcmp(valid.text, cases[i].valid) == 0, valid.text);
		check(y.level == cases[i].level, flags);
		check(has && d.kind == XTCE_DYN_KIND_FLOAT
		      && d.f == cases[i].w, flags);
		check(strcmp(outputs.text, cases[i].outputs) == 0,
		      outputs.text);
		xtce_dyn_store_free(store);
		xtce_dyn_scratch_free(scratch);
		xtce_dyn_mission_free(m);
	}
	{
		/* The default refuses X's condition. */
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;

		check(xtce_dyn_mission_read_resolved(docs, 1, base, &m, &why)
				      .status != XTCE_DYN_STATUS_OK
			      && read_error_says(why, "validity-effect:reject"),
		      "the default refuses X's ValidityCondition");
		xtce_dyn_mission_free(m);
	}
	free(doc);
}

/** Checks lookups, values, alarms and a stream.
 *
 * @param m  The mission. */
static void run_interface(xtce_dyn_mission *m)
{
	static const char hk[] =
		"0864c02a001201a04e2805dc040302013fc00000fffe8050fc";
	xtce_dyn_space top = xtce_dyn_top(m);
	xtce_dyn_node root, got;
	xtce_dyn_slot seq, mode;
	xtce_dyn_type ta, tb;
	int safe = 0;
	bool has = true;
	xtce_dyn_slots probes;
	xtce_dyn_datum d;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_deframer *dl = NULL;
	xtce_dyn_result r;
	unsigned char data[64];
	char path[256];
	size_t n = unhex(hk, data, sizeof data);
	xtce_bytes_ref out;
	int count = 0, frames = 0;
	static const uint8_t frame[] = {
		0x1a, 0xcf, 0xfc, 0x1d, 0x01, 0x11, 0x11, 0x11, 0x11, 0x11,
		0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
	};

	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, top, "/Demo/CCSDSPacket", &root, NULL, 0,
			      NULL),
	   m, "root");
	ok(xtce_dyn_parameter(m, top, "/Demo/SeqCount", &seq, NULL, 0, NULL),
	   m, "SeqCount");
	ok(xtce_dyn_parameter(m, top, "/Demo/Mode", &mode, NULL, 0, NULL), m,
	   "Mode");
	{
		/* The result's own message names what wasn't found; the
		 * lookup's names the path too, and is cut short to fit
		 * as snprintf does, with the bytes the whole takes. */
		char why[256], small[8];
		size_t len = 0, cut = 0;

		r = xtce_dyn_parameter(m, top, "/Demo/NoSuch", &seq, why,
				       sizeof why, &len);
		xtce_dyn_describe(&r, m, path, sizeof path);
		check(r.status == XTCE_DYN_STATUS_LOOKUP
		      && r.error == XTCE_DYN_ERROR_NOT_FOUND
		      && strcmp(path, "no such parameter") == 0,
		      "a missing parameter");
		check(strstr(why, "/Demo/NoSuch") != NULL
		      && len == strlen(why), why);
		xtce_dyn_parameter(m, top, "/Demo/NoSuch", &seq, small,
				   sizeof small, &cut);
		check(cut == len && strncmp(small, why, 7) == 0
		      && small[7] == 0, "a lookup's message cut short");
		ok(xtce_dyn_parameter(m, top, "/Demo/SeqCount", &seq, why,
				      sizeof why, &len),
		   m, "SeqCount");
		check(len == 0 && why[0] == 0, "no message on success");
	}
	ok(xtce_dyn_parameter(m, top, "/Demo/SeqCount", &seq, NULL, 0, NULL),
	   m, "SeqCount again");
	check(ok(xtce_dyn_parameter_slots(m, top, "/Demo/Probes", &probes,
					  NULL, 0, NULL),
		 m, "Probes")
	      && probes.count == 6, "6 probes");
	xtce_dyn_path_of_slot(m, xtce_dyn_slots_get(probes, 4), path,
			      sizeof path);
	check(strcmp(path, "/Demo/Probes[1].Gain0") == 0, path);
	check(ok(xtce_dyn_slot_type(m, xtce_dyn_slots_get(probes, 4), &ta),
		 m, "an element's type")
	      && ok(xtce_dyn_slot_type(m, xtce_dyn_slots_get(probes, 5),
				       &tb), m, "an element's type")
	      && ta.index == tb.index, "two members of one type");
	ok(xtce_dyn_slot_type(m, mode, &ta), m, "Mode's type");
	xtce_dyn_type_kind(m, ta, path, sizeof path);
	check(strcmp(path, "enum") == 0, path);
	for (size_t i = 0; i < xtce_dyn_type_label_count(m, ta); i++) {
		int64_t v = -1;

		xtce_dyn_type_label(m, ta, i, path, sizeof path, &v);
		if (strcmp(path, "Safe") == 0 && v == 0)
			safe = 1;
	}
	check(safe, "Mode's label Safe is 0");
	check(!xtce_dyn_type_calibrated(m, ta), "Mode isn't calibrated");
	tb.index = SIZE_MAX;
	check(xtce_dyn_type_kind(m, tb, path, sizeof path) == 0
	      && xtce_dyn_type_label_count(m, tb) == 0, "not a type");
	check(ok(xtce_dyn_store_get(m, store, seq, &d, &has), m, "get")
	      && !has, "nothing yet");
	{
		/* Its first 6 bytes are too few; PacketLength is an
		 * ordinary field, so it doesn't say how many more there
		 * are. */
		xtce_dyn_measured what;
		size_t count;

		check(ok(xtce_dyn_measure(m, root, data, 6, scratch, &what,
					  &count), m, "measure")
		      && what == XTCE_DYN_MEASURED_NEED && count > 0,
		      "measure a header");
		check(ok(xtce_dyn_measure(m, root, data, n, scratch, &what,
					  &count), m, "measure")
		      && what == XTCE_DYN_MEASURED_LENGTH && count == n,
		      "measure a packet");
	}
	ok(xtce_dyn_unpack(m, root, data, n, scratch, &got), m, "unpack");
	xtce_dyn_path_of_node(m, got, path, sizeof path);
	check(strcmp(path, "/Demo/Housekeeping") == 0, path);
	ok(xtce_dyn_commit(store, scratch), m, "commit");
	check(ok(xtce_dyn_store_get(m, store, seq, &d, &has), m, "get")
	      && has && d.kind == XTCE_DYN_KIND_INT && d.i == 42,
	      "SeqCount is 42");
	{
		/* APID, which Housekeeping's restriction criteria fix,
		 * keeps the raw value the packet held, as any entry does. */
		xtce_dyn_slot apid;

		ok(xtce_dyn_parameter(m, top, "/Demo/APID", &apid, NULL, 0,
				      NULL),
		   m, "APID");
		check(has_raw(m, store, apid, &d, "get_raw")
		      && d.kind == XTCE_DYN_KIND_INT && d.i == 100,
		      "a fixed APID's raw value is 100");
	}
	{
		/* A boolean's raw value is its encoded value: the integer an
		 * integer encoding holds, or the text a string encoding
		 * holds, not true or false. */
		xtce_dyn_slot flag, answer;

		ok(xtce_dyn_parameter(m, top, "/Demo/SecHdrFlag", &flag, NULL,
				      0, NULL),
		   m, "SecHdrFlag");
		check(has_raw(m, store, flag, &d, "get_raw")
		      && d.kind == XTCE_DYN_KIND_INT && d.i == 1,
		      "a boolean's raw value is the integer 1");
		ok(xtce_dyn_parameter(m, top, "/Demo/Answer", &answer, NULL, 0,
				      NULL),
		   m, "Answer");
		d.kind = XTCE_DYN_KIND_BOOL;
		d.b = true;
		ok(xtce_dyn_store_set(m, store, answer, &d), m, "set Answer");
		check(has_raw(m, store, answer, &d, "get_raw")
		      && d.kind == XTCE_DYN_KIND_STR && d.len == 3
		      && memcmp(d.bytes, "yes", 3) == 0,
		      "a boolean held as text's raw value is its text");
		xtce_dyn_store_clear(m, store, answer);
	}
	d.kind = XTCE_DYN_KIND_ENUM;
	d.i = 99;
	r = xtce_dyn_store_set(m, store, mode, &d);
	xtce_dyn_describe(&r, m, path, sizeof path);
	check(r.status == XTCE_DYN_STATUS_SET
	      && strcmp(path, "the value is out of range, has a character "
				"whose code point its type's "
				"SizeRangeInCharacters doesn't allow, or "
				"doesn't match its type's "
				"restrictionPattern") == 0,
	      "Mode 99 is refused");
	d.kind = XTCE_DYN_KIND_INT;
	d.i = 7;
	ok(xtce_dyn_store_set(m, store, seq, &d), m, "SeqCount 7");
	ok(xtce_dyn_pack(m, got, store, &out), m, "pack");
	check(ok(xtce_dyn_unpack(m, root, out.ptr, out.len, scratch, &got),
		 m, "unpack")
	      && ok(xtce_dyn_commit(store, scratch), m, "commit")
	      && ok(xtce_dyn_store_get(m, store, seq, &d, &has), m, "get")
	      && has && d.i == 7,
	      "SeqCount 7 packed");
	/* A packet cut short names the field it ends in. */
	r = xtce_dyn_unpack(m, root, data, n - 1, scratch, &got);
	xtce_dyn_describe(&r, m, path, sizeof path);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == XTCE_DYN_ERROR_PACKET
	      && r.packet == XTCE_PK_TRUNCATED
	      && strstr(path, "packet too short") != NULL,
	      "a packet cut short");
	ok(xtce_dyn_unpack(m, root, data, n, scratch, &got), m, "unpack");
	/* Housekeeping has no alarms of its own. */
	check(ok(xtce_dyn_alarms(m, scratch, count_level, &count), m,
		 "alarms")
	      && count == 0, "no alarms");
	{
		/* Alarmed with AlOpt 5: AlTemp's ValidityCondition, AlOpt
		 * over 6, doesn't hold, so its alarm has no level; with
		 * AlOpt 9 it holds; with no AlOpt it can't be told. */
		static const char *const alarmed[] = {
			"09fec02a0010007fc000000a4f4b000001000000050000",
			"09fec02a001002421600009645525200010178030907d0",
			"09fec02a000f0342820000056f6b3132000a141e03e8",
		};
		static const int valid[] = {0, 1, -1};
		static const int level[] = {-1, XTCE_PK_WARNING,
					    XTCE_PK_CRITICAL};

		/* AlSamples' elements, each its own: 120 is over 100. */
		static const int second[] = {XTCE_PK_NORMAL,
					     XTCE_PK_WARNING,
					     XTCE_PK_NORMAL};

		for (int i = 0; i < 3; i++) {
			struct field_value v = {"AlTemp", 99};
			struct alarm_value l = {"AlTemp", 99};
			struct alarm_value e = {"AlSamples[1]", 99};
			size_t k = unhex(alarmed[i], data, sizeof data);

			ok(xtce_dyn_unpack(m, root, data, k, scratch, &got),
			   m, "unpack Alarmed");
			ok(xtce_dyn_validity(m, scratch, keep_field, &v), m,
			   "validity");
			ok(xtce_dyn_alarms(m, scratch, keep_level, &l), m,
			   "alarms");
			ok(xtce_dyn_alarms(m, scratch, keep_level, &e), m,
			   "alarms");
			check(v.value == valid[i], "AlTemp's validity");
			check(l.level == level[i], "AlTemp's alarm");
			check(e.level == second[i], "AlSamples[1]'s alarm");
		}
	}
	{
		/* Hooked: HkA 100, HkC 3, so MinMax, of them and the
		 * Constant ten, gives 3 and 100. */
		unsigned char hooked[16];
		size_t hn = unhex("0a1cc02a0003640307dc", hooked,
				  sizeof hooked);
		struct outputs o = {0};

		ok(xtce_dyn_unpack(m, root, hooked, hn, scratch, &got), m,
		   "unpack Hooked");
		ok(xtce_dyn_derived(m, scratch, keep_output, &o), m,
		   "derived");
		check(o.count == 2 && o.has_min && o.min == 3.0 && o.has_max
			      && o.max == 100.0,
		      "Hooked's MinMax gives 3 and 100");
		check(min_max_checked,
		      "MinMax was called, and its inputs checked");
	}
	{
		/* Typed, whose Total walks an array and an aggregate:
		 * 1+5+6+6+3+294+2. */
		unsigned char typed[32];
		size_t tn = unhex("0ab3c02a000d0105010203123079657300616263",
				  typed, sizeof typed);
		struct outputs o = {0};

		ok(xtce_dyn_unpack(m, root, typed, tn, scratch, &got), m,
		   "unpack Typed");
		ok(xtce_dyn_derived(m, scratch, keep_total, &o), m,
		   "derived");
		check(o.count == 1 && o.has_min && o.min == 317.0,
		      "Typed's Total gives 317");
	}
	ok(xtce_dyn_stream(m, "/Demo/Downlink", &dl, NULL, 0, NULL), m,
	   "Downlink");
	/* The stream keeps the mission while it lives. */
	xtce_dyn_store_free(store);
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
	/* Search finds the first frame's sync, Verify the next two's, the
	 * third locking the stream (verifyToLockGoodFrames is 2), and the
	 * fourth's sync gives the third. */
	for (int i = 0; i < 4; i++)
		ok(xtce_dyn_deframer_push(dl, frame, sizeof frame,
					  count_frame, &frames, NULL, 0, NULL),
		   NULL, "Downlink's push");
	check(frames > 0, "frames from Downlink");
	xtce_dyn_deframer_free(dl);
	check(freed == 1, "IsEven's context is freed with the mission");
}

/** Reads the copies of the demo mission's Pairs command, which repeats a
 * container, through their slots, and packs copies set only in part.
 *
 * @param m  The mission. */
static void run_copies(xtce_dyn_mission *m)
{
	static const char pairs[] = "112ec00500071002010203040506";
	xtce_dyn_space top = xtce_dyn_top(m);
	xtce_dyn_node root, got;
	xtce_dyn_slots copies;
	xtce_dyn_slot b;
	xtce_dyn_datum d;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_result r;
	xtce_bytes_ref out;
	unsigned char data[32];
	char path[256];
	bool has = false;
	size_t n = unhex(pairs, data, sizeof data);

	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_meta_command(m, top, "/Demo/CCSDSCommand", &root, NULL,
				 0, NULL),
	   m, "CCSDSCommand");
	ok(xtce_dyn_unpack(m, root, data, n, scratch, &got), m, "Pairs");
	ok(xtce_dyn_commit(store, scratch), m, "commit");
	check(ok(xtce_dyn_entry_slots(m, got, "Pair", &copies, NULL, 0,
				      NULL),
		 m, "Pair")
	      && copies.count == 8, "8 slots of Pair");
	b = xtce_dyn_slots_get(copies, 3);
	xtce_dyn_path_of_slot(m, b, path, sizeof path);
	check(strcmp(path, "/Demo/Pairs#Pair[1].PairB") == 0, path);
	check(ok(xtce_dyn_store_get(m, store, b, &d, &has), m, "get")
	      && has && d.i == 0x0506, "Pair[1].PairB is 0x0506");
	ok(xtce_dyn_entry(m, got, "Pair[2].PairA", &b, NULL, 0, NULL), m,
	   "Pair[2].PairA");
	d.kind = XTCE_DYN_KIND_INT;
	d.i = 9;
	ok(xtce_dyn_store_set(m, store, b, &d), m, "Pair[2].PairA 9");
	r = xtce_dyn_pack(m, got, store, &out);
	xtce_dyn_describe(&r, m, path, sizeof path);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == XTCE_DYN_ERROR_COPIES
	      && r.packet == XTCE_DYN_COPIES_PARTIAL
	      && strstr(path, "/Demo/Pairs#Pair[2].PairB has no value")
			 == path,
	      path);
	/* A copy that breaks its container's criteria is named, with the
	 * criterion; C's result has no room for the value. */
	n = unhex("112ec003000b130207ffff000107006400c8", data, sizeof data);
	ok(xtce_dyn_unpack(m, root, data, n, scratch, &got), m,
	   "SetManyLimits");
	ok(xtce_dyn_commit(store, scratch), m, "commit");
	ok(xtce_dyn_entry(m, got, "LimitsContainer[1].LimitKind", &b, NULL,
			  0, NULL),
	   m, "LimitKind");
	d.kind = XTCE_DYN_KIND_INT;
	d.i = 3;
	ok(xtce_dyn_store_set(m, store, b, &d), m, "LimitKind 3");
	r = xtce_dyn_pack(m, got, store, &out);
	xtce_dyn_describe(&r, m, path, sizeof path);
	check(r.error == XTCE_DYN_ERROR_REQUIRES
	      && r.got_kind == XTCE_DYN_GOT_INT && r.got_i == 3
	      && strcmp(path, "/Demo/SetManyLimits#LimitsContainer[1]"
			      ".LimitKind is 3, but /Demo/Limits requires "
			      "LimitKind = 7") == 0,
	      path);
	/* Unpacking a copy that breaks them names it too. */
	n = unhex("112ec003000b130207ffff000108006400c8", data, sizeof data);
	r = xtce_dyn_unpack(m, root, data, n, scratch, &got);
	xtce_dyn_describe_in(&r, m, NULL, scratch, path, sizeof path);
	check(r.error == XTCE_DYN_ERROR_REQUIRES && r.got_i == 8
	      && strcmp(path, "/Demo/SetManyLimits#LimitsContainer[1]"
			      ".LimitKind is 8, but /Demo/Limits requires "
			      "LimitKind = 7") == 0,
	      path);
	xtce_dyn_store_free(store);
	xtce_dyn_scratch_free(scratch);
}

/** Checks the slots of an array whose size varies in a dimension inside
 * another: TwoRows, two rows of TwoRowCols bytes, has a slot for each
 * element of its largest, two rows of five, named by XTCE's indices;
 * rows set to different lengths fail with BadSize.
 *
 * @param m  The mission. */
static void run_two_rows(xtce_dyn_mission *m)
{
	static const char two[] = "0a4ec02a00070301020304050955";
	xtce_dyn_space top = xtce_dyn_top(m);
	xtce_dyn_node root, got;
	xtce_dyn_slots rows;
	xtce_dyn_slot s;
	xtce_dyn_datum d;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_result r;
	xtce_bytes_ref out;
	unsigned char data[32], want[32];
	char path[256];
	bool has = false;
	size_t n = unhex(two, data, sizeof data), wn;

	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_container(m, top, "/Demo/CCSDSPacket", &root, NULL, 0,
			      NULL),
	   m, "root");
	ok(xtce_dyn_unpack(m, root, data, n, scratch, &got), m, "TwoRows");
	ok(xtce_dyn_commit(store, scratch), m, "commit");
	check(ok(xtce_dyn_parameter_slots(m, top, "/Demo/TwoRows", &rows,
					  NULL, 0, NULL),
		 m, "TwoRows")
	      && rows.count == 10, "10 slots of TwoRows");
	xtce_dyn_path_of_slot(m, xtce_dyn_slots_get(rows, 7), path,
			      sizeof path);
	check(strcmp(path, "/Demo/TwoRows[1][2]") == 0, path);
	check(ok(xtce_dyn_store_get(m, store, xtce_dyn_slots_get(rows, 7),
				    &d, &has), m, "get")
	      && has && d.i == 9, "TwoRows[1][2] is 9");
	check(ok(xtce_dyn_store_get(m, store, xtce_dyn_slots_get(rows, 3),
				    &d, &has), m, "get")
	      && !has, "no TwoRows[0][3]");
	check(ok(xtce_dyn_pack(m, got, store, &out), m, "pack")
	      && out.len == n && memcmp(out.ptr, data, n) == 0,
	      "TwoRows packs again");
	ok(xtce_dyn_parameter(m, top, "/Demo/TwoRows[0][3]", &s, NULL, 0,
			      NULL),
	   m, "TwoRows[0][3]");
	d.kind = XTCE_DYN_KIND_INT;
	d.i = 7;
	ok(xtce_dyn_store_set(m, store, s, &d), m, "TwoRows[0][3] 7");
	r = xtce_dyn_pack(m, got, store, &out);
	check(r.status == XTCE_DYN_STATUS_PACKET
	      && r.error == XTCE_DYN_ERROR_PACKET
	      && r.packet == XTCE_PK_BAD_SIZE, "rows of two lengths");
	ok(xtce_dyn_parameter(m, top, "/Demo/TwoRows[1][3]", &s, NULL, 0,
			      NULL),
	   m, "TwoRows[1][3]");
	d.i = 8;
	ok(xtce_dyn_store_set(m, store, s, &d), m, "TwoRows[1][3] 8");
	/* The packet's length, which the program sets. */
	ok(xtce_dyn_parameter(m, top, "/Demo/PacketLength", &s, NULL, 0,
			      NULL),
	   m, "PacketLength");
	d.i = 9;
	ok(xtce_dyn_store_set(m, store, s, &d), m, "PacketLength 9");
	wn = unhex("0a4ec02a000904010203070405090855", want, sizeof want);
	check(ok(xtce_dyn_pack(m, got, store, &out), m, "pack")
	      && out.len == wn && memcmp(out.ptr, want, wn) == 0,
	      "four columns");
	xtce_dyn_store_free(store);
	xtce_dyn_scratch_free(scratch);
}

/** Checks the values that slots of the demo mission's commands must
 * hold: each copy's LimitKind in SetManyLimits, SetLimits' conditional
 * copy's, SetMode's APID, and a slot that nothing fixes.
 *
 * @param m  The mission. */
static void run_required(xtce_dyn_mission *m)
{
	static const struct {
		const char *cmd, *slot;
		bool has;
		int64_t value;
	} want[] = {
		{"/Demo/SetManyLimits", "LimitsContainer[0].LimitKind", true,
		 7},
		{"/Demo/SetManyLimits", "LimitsContainer[1].LimitKind", true,
		 7},
		{"/Demo/SetManyLimits", "LimitsContainer[0].Lo", false, 0},
		{"/Demo/SetLimits", "LimitKind", true, 7},
		{"/Demo/SetLimits", "Lo", false, 0},
		{"/Demo/SetMode", "APID", true, 0x12c},
	};
	xtce_dyn_space top = xtce_dyn_top(m);
	size_t i;

	for (i = 0; i < sizeof want / sizeof want[0]; i++) {
		xtce_dyn_node cmd;
		xtce_dyn_slot h;
		xtce_dyn_datum d;
		bool has = !want[i].has;

		ok(xtce_dyn_meta_command(m, top, want[i].cmd, &cmd, NULL, 0,
					 NULL),
		   m, want[i].cmd);
		ok(xtce_dyn_entry(m, cmd, want[i].slot, &h, NULL, 0, NULL),
		   m, want[i].slot);
		check(ok(xtce_dyn_required(m, cmd, h, &d, &has), m,
			 "required")
		      && has == want[i].has
		      && (!has || (d.kind == XTCE_DYN_KIND_INT
				   && d.i == want[i].value)),
		      want[i].slot);
	}
}

/** Encodes and decodes lone values of the demo mission's parameter
 * types: two probes of a 4-bit Id and two 4-bit gains, and an
 * enumeration.
 *
 * @param m  The mission. */
static void run_values(xtce_dyn_mission *m)
{
	xtce_dyn_space top = xtce_dyn_top(m);
	xtce_dyn_type probes, u4, elem, mode;
	xtce_dyn_value_space *s = NULL;
	xtce_dyn_datum vals[6], got[6];
	xtce_dyn_result r;
	uint8_t out[8];
	size_t n = 0, used = 0, plen = 0;
	char path[64];
	int64_t v = -1;

	ok(xtce_dyn_parameter_type(m, top, "/Demo/ProbesType", &probes, NULL,
				   0, NULL),
	   m, "ProbesType");
	check(xtce_dyn_parameter_type(m, top, "/Demo/NoSuchType", &u4, NULL, 0,
				      NULL).status
	      == XTCE_DYN_STATUS_LOOKUP, "a missing type");
	ok(xtce_dyn_parameter_type(m, top, "/Demo/U4", &u4, NULL, 0, NULL), m,
	   "U4");
	ok(xtce_dyn_argument_type(m, top, "/Demo/SettingType", &mode, NULL, 0,
				  NULL),
	   m, "the argument type SettingType");
	check(xtce_dyn_type_kind(m, mode, path, sizeof path) == 6
	      && strcmp(path, "binary") == 0, "SettingType is binary");
	check(xtce_dyn_parameter_type(m, top, "/Demo/SettingType", &mode, NULL,
				      0, NULL).status
	      == XTCE_DYN_STATUS_LOOKUP,
	      "an argument type isn't a parameter type");
	check(xtce_dyn_argument_type(m, top, "/Demo/ProbesType", &mode, NULL,
				     0, NULL).status
	      == XTCE_DYN_STATUS_LOOKUP,
	      "a parameter type isn't an argument type");
	check(xtce_dyn_value_count(m, probes, &n) && n == 6, "6 scalars");
	check(xtce_dyn_max_encoded_bytes(m, probes, &n) && n == 3,
	      "3 bytes");
	check(ok(xtce_dyn_value_type(m, probes, 4, &elem, path, sizeof path,
				     &plen), m, "a scalar")
	      && strcmp(path, "[1].Gain0") == 0 && plen == 9
	      && elem.index == u4.index, path);
	check(xtce_dyn_value_type(m, probes, 6, &elem, path, sizeof path,
				  &plen).status == XTCE_DYN_STATUS_ARGUMENT,
	      "past the last scalar");
	check(ok(xtce_dyn_value_space_new(m, probes, &s), m, "storage")
	      && s != NULL, "storage");
	for (int i = 0; i < 6; i++)
		vals[i] = xtce_dyn_int_datum(i + 1);
	check(ok(xtce_dyn_encode(m, probes, s, vals, 6, out, sizeof out, &n),
		 m, "encode")
	      && n == 3 && out[0] == 0x12 && out[1] == 0x34
	      && out[2] == 0x56, "the probes encode");
	check(ok(xtce_dyn_decode(m, probes, s, out, n, got, 6, &used), m,
		 "decode")
	      && used == 3 && got[5].kind == XTCE_DYN_KIND_INT
	      && got[5].i == 6, "the probes decode");
	r = xtce_dyn_encode(m, probes, s, vals, 5, out, sizeof out, &n);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_COUNT && r.n == 6,
	      "too few scalars");
	r = xtce_dyn_encode(m, probes, s, vals, 6, out, 2, &n);
	xtce_dyn_describe(&r, m, path, sizeof path);
	check(r.status == XTCE_DYN_STATUS_SET
	      && r.error == XTCE_DYN_ERROR_SET_SHORT && r.n == 3
	      && strcmp(path, "the value needs 3 bytes") == 0,
	      "too little room");
	vals[0].i = 16;
	check(xtce_dyn_encode(m, probes, s, vals, 6, out, sizeof out,
			      &n).status == XTCE_DYN_STATUS_SET,
	      "16 doesn't fit 4 bits");
	check(xtce_dyn_decode(m, probes, s, out, 2, got, 6, &used).status
	      == XTCE_DYN_STATUS_PACKET, "too few bytes");
	r = xtce_dyn_encode(m, u4, s, vals, 1, out, sizeof out, &n);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_OTHER_TYPE,
	      "storage of another type");
	xtce_dyn_value_space_free(s);

	ok(xtce_dyn_parameter_type(m, top, "/Demo/ModeType", &mode, NULL, 0,
				   NULL),
	   m, "ModeType");
	xtce_dyn_type_label(m, mode, 0, path, sizeof path, &v);
	s = NULL;
	ok(xtce_dyn_value_space_new(m, mode, &s), m, "storage");
	vals[0] = xtce_dyn_enum_datum(v);
	check(ok(xtce_dyn_encode(m, mode, s, vals, 1, out, sizeof out, &n),
		 m, "encode")
	      && ok(xtce_dyn_decode(m, mode, s, out, n, got, 1, &used), m,
		    "decode")
	      && got[0].kind == XTCE_DYN_KIND_ENUM && got[0].i == v, path);
	xtce_dyn_value_space_free(s);

	/* A type whose count another value gives can't be decoded alone. */
	{
		xtce_dyn_type batch;
		char msg[256];

		ok(xtce_dyn_parameter_type(m, top, "/Demo/BatchValuesType",
					   &batch, NULL, 0, NULL),
		   m, "BatchValuesType");
		s = NULL;
		ok(xtce_dyn_value_space_new(m, batch, &s), m, "storage");
		r = xtce_dyn_decode(m, batch, s, out, 2, got, 6, &used);
		xtce_dyn_describe(&r, m, msg, sizeof msg);
		check(r.status == XTCE_DYN_STATUS_UNSUPPORTED
		      && r.error == XTCE_DYN_ERROR_UNSUPPORTED
		      && r.at == SIZE_MAX
		      && strstr(msg, "/Demo/BatchValuesType: a size or "
				     "count of it is another value's")
				 != NULL,
		      msg);
		xtce_dyn_value_space_free(s);
	}
}

/** Checks each algorithm the mission needs has its function.
 *
 * @param m  The mission. */
static void run_algorithms(const xtce_dyn_mission *m)
{
	size_t i, count = xtce_dyn_algorithm_count(m);
	size_t name_len = 0, kind_len = 0;
	char name[128], kind[32];
	bool set = false;

	for (i = 0; i < count; i++)
		check(ok(xtce_dyn_algorithm(m, i, name, sizeof name,
					    &name_len, kind, sizeof kind,
					    &kind_len, &set),
			 m, "an algorithm")
		      && set && name_len == strlen(name)
		      && kind_len == strlen(kind),
		      name);
	/* Measured without room, as snprintf does. */
	check(ok(xtce_dyn_algorithm(m, 0, NULL, 0, &name_len, NULL, 0,
				    &kind_len, NULL),
		 m, "an algorithm measured")
	      && name_len > 0 && kind_len > 0, "an algorithm's lengths");
	check(xtce_dyn_algorithm(m, count, name, sizeof name, NULL, kind,
				 sizeof kind, NULL, &set).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM, "past the last algorithm");
}

/* --- a meta-command's data, from commanding.xtce -------------------- */

/** Says whether a call that wrote a text succeeded and wrote the one
 * expected, its length given rightly.
 *
 * @param r     What the call gave.
 * @param buf   The text it wrote.
 * @param len   The bytes it said the text takes.
 * @param want  The text expected.
 * @return      Whether it did. */
static int wrote(xtce_dyn_result r, const char *buf, size_t len,
		 const char *want)
{
	return r.status == XTCE_DYN_STATUS_OK && strcmp(buf, want) == 0
	       && len == strlen(want);
}

/* Which of a meta-command's items says() asks a text of. */
enum item {
	/* A verifier. */
	VERIFIER,
	/* A node of a verifier's condition. */
	VERIFIER_NODE,
	/* A significance. */
	SIGNIFICANCE,
	/* A transmission constraint. */
	CONSTRAINT,
	/* A node of a transmission constraint's condition. */
	CONSTRAINT_NODE,
	/* The Interlock. */
	INTERLOCK,
	/* A parameter to set. */
	TO_SET,
	/* An item of a parameter to set's derivation. */
	POSTFIX,
	/* An alarm suspension. */
	SUSPENSION
};

/** Says whether a text of one of a meta-command's verifiers, nodes of a
 * verifier's condition, significances, transmission constraints,
 * Interlock, parameters to set, items of a derivation or alarm
 * suspensions is the one expected.
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param of     Which kind of item.
 * @param i      Its place, or its owner's; ignored for the Interlock.
 * @param k      The place of a node or an item of a derivation in its
 *               owner; ignored for the others.
 * @param which  Which text: an XTCE_DYN_TEXT_ code.
 * @param want   The text expected.
 * @return       Whether it is. */
static int says(const xtce_dyn_mission *m, xtce_dyn_node h, enum item of,
		size_t i, size_t k, xtce_dyn_text which, const char *want)
{
	char buf[64];
	size_t len = 0;
	xtce_dyn_result r = { 0 };

	switch (of) {
	case VERIFIER:
		r = xtce_dyn_verifier_text(m, h, i, which, buf, sizeof buf,
					   &len);
		break;
	case VERIFIER_NODE:
		r = xtce_dyn_verifier_condition_text(m, h, i, k, which, buf,
						     sizeof buf, &len);
		break;
	case SIGNIFICANCE:
		r = xtce_dyn_significance_text(m, h, i, which, buf,
					       sizeof buf, &len);
		break;
	case CONSTRAINT:
		r = xtce_dyn_constraint_text(m, h, i, which, buf, sizeof buf,
					     &len);
		break;
	case CONSTRAINT_NODE:
		r = xtce_dyn_constraint_condition_text(m, h, i, k, which, buf,
						       sizeof buf, &len);
		break;
	case INTERLOCK:
		r = xtce_dyn_interlock_text(m, h, which, buf, sizeof buf,
					    &len);
		break;
	case TO_SET:
		r = xtce_dyn_parameter_to_set_text(m, h, i, which, buf,
						   sizeof buf, &len);
		break;
	case POSTFIX:
		r = xtce_dyn_parameter_to_set_postfix_text(m, h, i, k, which,
							   buf, sizeof buf,
							   &len);
		break;
	case SUSPENSION:
		r = xtce_dyn_alarm_suspension_text(m, h, i, which, buf,
						   sizeof buf, &len);
		break;
	}
	return wrote(r, buf, len, want);
}

/** Checks the nodes of the complete verifier's condition, an OR of a
 * comparison with a value and an AND of a comparison with a parameter
 * and one with a value, given in pre-order.
 *
 * @param m    The mission.
 * @param cmd  The meta-command.
 * @param i    The complete verifier's place. */
static void check_done_condition(const xtce_dyn_mission *m,
				 xtce_dyn_node cmd, size_t i)
{
	static const xtce_dyn_condition_kind kinds[5] = {
		XTCE_DYN_CONDITION_ANY, XTCE_DYN_CONDITION_COMPARE,
		XTCE_DYN_CONDITION_ALL, XTCE_DYN_CONDITION_COMPARE,
		XTCE_DYN_CONDITION_COMPARE
	};
	static const size_t children[5] = { 2, 0, 2, 0, 0 };
	xtce_dyn_condition_info c;
	size_t k;

	for (k = 0; k < 5; k++)
		check(ok(xtce_dyn_verifier_condition(m, cmd, i, k, &c), m,
			 "a node of the complete verifier's condition")
		      && c.kind == kinds[k] && c.children == children[k],
		      "the complete verifier's condition, in pre-order");
	xtce_dyn_verifier_condition(m, cmd, i, 1, &c);
	check(c.op == XTCE_DYN_OP_EQ && c.operand == XTCE_DYN_OPERAND_VALUE
	      && c.left.instance == 0 && c.left.calibrated
	      && says(m, cmd, VERIFIER_NODE, i, 1, XTCE_DYN_TEXT_LEFT_PARAMETER,
		      "/Sat/Mode")
	      && says(m, cmd, VERIFIER_NODE, i, 1, XTCE_DYN_TEXT_VALUE, "On")
	      && says(m, cmd, VERIFIER_NODE, i, 1,
		      XTCE_DYN_TEXT_RIGHT_PARAMETER, ""),
	      "Mode == On");
	xtce_dyn_verifier_condition(m, cmd, i, 3, &c);
	check(c.op == XTCE_DYN_OP_LT && c.operand == XTCE_DYN_OPERAND_PARAMETER
	      && c.left.instance == -1 && !c.left.calibrated
	      && c.right.instance == 0 && c.right.calibrated
	      && says(m, cmd, VERIFIER_NODE, i, 3, XTCE_DYN_TEXT_LEFT_PARAMETER,
		      "/Sat/T")
	      && says(m, cmd, VERIFIER_NODE, i, 3,
		      XTCE_DYN_TEXT_RIGHT_PARAMETER,
			   "/Sat/F")
	      && says(m, cmd, VERIFIER_NODE, i, 3, XTCE_DYN_TEXT_VALUE, ""),
	      "the raw T before < F");
	xtce_dyn_verifier_condition(m, cmd, i, 4, &c);
	check(c.op == XTCE_DYN_OP_NE
	      && says(m, cmd, VERIFIER_NODE, i, 4, XTCE_DYN_TEXT_VALUE,
		      "false"),
	      "On != false");
	check(xtce_dyn_verifier_condition(m, cmd, i, 5, &c).error
	      == XTCE_DYN_ERROR_NO_CONDITION, "past the last node");
	check(xtce_dyn_verifier_condition_text(m, cmd, i, 0,
					       XTCE_DYN_TEXT_REASON, NULL, 0,
					       NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "a significance's text of a node");
}

/** Checks a meta-command's verifiers, as commanding.xtce gives them: one
 * of each kind of condition.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_verifiers(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	xtce_dyn_verifier_info v;
	xtce_dyn_condition_info c;
	char name[16], value[16];
	size_t name_len = 0, value_len = 0;
	xtce_dyn_result r;

	check(xtce_dyn_verifier_count(m, cmd) == 5, "five verifiers");
	check(ok(xtce_dyn_verifier(m, cmd, 0, &v), m, "the first verifier")
	      && v.stage == XTCE_DYN_STAGE_ACCEPTED
	      && v.window == XTCE_DYN_WINDOW_TIMES && v.has_start
	      && v.relative_to == XTCE_DYN_RELATIVE_TIME_LAST_VERIFIER_PASSED
	      && v.conditions == 1 && v.arguments == 0 && !v.has_returns
	      && v.percent == XTCE_DYN_PERCENT_NONE
	      && says(m, cmd, VERIFIER, 0, 0, XTCE_DYN_TEXT_NAME, "")
	      && says(m, cmd, VERIFIER, 0, 0, XTCE_DYN_TEXT_BY, "/Sat/Sub/Cmd")
	      && says(m, cmd, VERIFIER, 0, 0, XTCE_DYN_TEXT_START, "PT1S")
	      && says(m, cmd, VERIFIER, 0, 0, XTCE_DYN_TEXT_STOP, "PT5S"),
	      "the accepted verifier");
	check(ok(xtce_dyn_verifier_condition(m, cmd, 0, 0, &c), m,
		 "its condition")
	      && c.kind == XTCE_DYN_CONDITION_CONTAINER && c.children == 0
	      && says(m, cmd, VERIFIER_NODE, 0, 0, XTCE_DYN_TEXT_NAME,
		      "/Sat/Ack"),
	      "a container's arrival");
	check(ok(xtce_dyn_verifier(m, cmd, 1, &v), m, "the second verifier")
	      && v.stage == XTCE_DYN_STAGE_EXECUTION && v.has_start
	      && v.relative_to == XTCE_DYN_RELATIVE_COMMAND_RELEASE
	      && v.percent == XTCE_DYN_PERCENT_PARAMETER && v.slope == 0.5
	      && v.intercept == 0.0 && v.percent_parameter.calibrated
	      && says(m, cmd, VERIFIER, 1, 0, XTCE_DYN_TEXT_NAME, "Going")
	      && says(m, cmd, VERIFIER, 1, 0, XTCE_DYN_TEXT_START, "PT0S")
	      && says(m, cmd, VERIFIER, 1, 0, XTCE_DYN_TEXT_PERCENT_PARAMETER,
		      "/Sat/T"),
	      "an execution verifier with a percentage from a parameter");
	check(ok(xtce_dyn_verifier_condition(m, cmd, 1, 0, &c), m,
		 "its condition")
	      && c.kind == XTCE_DYN_CONDITION_CHANGE && c.delta == 2.5
	      && says(m, cmd, VERIFIER_NODE, 1, 0, XTCE_DYN_TEXT_LEFT_PARAMETER,
		      "/Sat/F"),
	      "a change in a parameter");
	check(ok(xtce_dyn_verifier(m, cmd, 2, &v), m, "the third verifier")
	      && v.percent == XTCE_DYN_PERCENT_FIXED
	      && v.percent_fixed == 50.0
	      && ok(xtce_dyn_verifier_condition(m, cmd, 2, 0, &c), m,
		    "its condition")
	      && c.kind == XTCE_DYN_CONDITION_ALGORITHM
	      && says(m, cmd, VERIFIER_NODE, 2, 0, XTCE_DYN_TEXT_NAME,
		      "Halfway"),
	      "a fixed percentage and an algorithm");
	check(ok(xtce_dyn_verifier(m, cmd, 3, &v), m, "the fourth verifier")
	      && v.stage == XTCE_DYN_STAGE_COMPLETE
	      && v.window == XTCE_DYN_WINDOW_ALGORITHMS
	      && v.relative_to == XTCE_DYN_RELATIVE_NONE && v.conditions == 5
	      && v.arguments == 1 && v.has_returns
	      && says(m, cmd, VERIFIER, 3, 0, XTCE_DYN_TEXT_START, "StartAt")
	      && says(m, cmd, VERIFIER, 3, 0, XTCE_DYN_TEXT_STOP, "StopAt")
	      && says(m, cmd, VERIFIER, 3, 0, XTCE_DYN_TEXT_RETURNS_PARAMETER,
		      "/Sat/T")
	      && says(m, cmd, VERIFIER, 3, 0, XTCE_DYN_TEXT_RETURNS_PATH, ""),
	      "the complete verifier");
	r = xtce_dyn_verifier_argument(m, cmd, 3, 0, name, sizeof name,
				       &name_len, value, sizeof value,
				       &value_len);
	check(wrote(r, name, name_len, "Op")
	      && wrote(r, value, value_len, "3"), "an argument restriction");
	check(xtce_dyn_verifier_argument(m, cmd, 3, 1, NULL, 0, NULL, NULL,
					 0, NULL).error
	      == XTCE_DYN_ERROR_NO_RESTRICTION, "past the last restriction");
	check_done_condition(m, cmd, 3);
	check(ok(xtce_dyn_verifier(m, cmd, 4, &v), m, "the last verifier")
	      && v.stage == XTCE_DYN_STAGE_FAILED && v.conditions == 2
	      && ok(xtce_dyn_verifier_condition(m, cmd, 4, 1, &c), m,
		    "its comparison")
	      && c.op == XTCE_DYN_OP_GE
	      && says(m, cmd, VERIFIER_NODE, 4, 1, XTCE_DYN_TEXT_VALUE, "9"),
	      "a ComparisonList");
	/* Measured without room, as snprintf does. */
	check(ok(xtce_dyn_verifier_text(m, cmd, 0, XTCE_DYN_TEXT_BY, NULL, 0,
					&name_len),
		 m, "a text measured")
	      && name_len == strlen("/Sat/Sub/Cmd"), "a text's length");
	r = xtce_dyn_verifier(m, cmd, 5, &v);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_NO_VERIFIER,
	      "past the last verifier");
	check(xtce_dyn_verifier_text(m, cmd, 0, XTCE_DYN_TEXT_REASON, NULL,
				     0, NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "a significance's text of a verifier");
}

/** Says whether one of a custom algorithm's inputs is a parameter's or a
 * constant's, as expected, by its numbers and its texts, read with the
 * matching _input and _input_text functions through `read`.
 *
 * @param r      What giving its numbers gave.
 * @param a      Its numbers.
 * @param kind   The XTCE_DYN_ALGORITHM_INPUT_ code expected.
 * @param texts  Its texts XTCE_DYN_TEXT_NAME, _PARAMETER and _VALUE, as
 *               written by the _input_text function, in that order.
 * @param lens   The bytes each of those texts was said to take.
 * @param want   The texts expected, in the same order.
 * @return       Whether it is. */
static int input_is(xtce_dyn_result r, xtce_dyn_algorithm_input_info a,
		    xtce_dyn_algorithm_input_kind kind, char texts[3][16],
		    const size_t lens[3], const char *const want[3])
{
	int j;

	if (r.status != XTCE_DYN_STATUS_OK || a.kind != kind)
		return 0;
	for (j = 0; j < 3; j++)
		if (strcmp(texts[j], want[j]) != 0
		    || lens[j] != strlen(want[j]))
			return 0;
	return 1;
}

/** Checks the inputs of the custom algorithms of a meta-command's
 * verifiers, as commanding.xtce gives them: Halfway's InputSet, of a
 * parameter's earlier value and a constant, the StartCheck's of a raw
 * value, a StopTime with none; and that a failed verifier gives its
 * ReturnParmRef.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_algorithm_inputs(const xtce_dyn_mission *m,
				   xtce_dyn_node cmd)
{
	static const xtce_dyn_text which[3] = {
		XTCE_DYN_TEXT_NAME, XTCE_DYN_TEXT_PARAMETER, XTCE_DYN_TEXT_VALUE
	};
	static const char *const t[3] = { "t", "/Sat/T", "" };
	static const char *const k[3] = { "k", "", "2" };
	static const char *const f[3] = { "F", "/Sat/F", "" };
	xtce_dyn_verifier_info v;
	xtce_dyn_condition_info c;
	xtce_dyn_algorithm_input_info a;
	xtce_dyn_result r;
	char texts[3][16];
	size_t lens[3];
	size_t j;
	int i;

	check(ok(xtce_dyn_verifier_condition(m, cmd, 2, 0, &c), m,
		 "Halfway's node")
	      && c.inputs == 2, "Halfway's two inputs");
	for (j = 0; j < 2; j++) {
		r = xtce_dyn_verifier_condition_input(m, cmd, 2, 0, j, &a);
		for (i = 0; i < 3; i++)
			xtce_dyn_verifier_condition_input_text(
				m, cmd, 2, 0, j, which[i], texts[i],
				sizeof texts[i], &lens[i]);
		check(input_is(r, a,
			       j == 0 ? XTCE_DYN_ALGORITHM_INPUT_PARAMETER
				      : XTCE_DYN_ALGORITHM_INPUT_CONSTANT,
			       texts, lens, j == 0 ? t : k)
		      && a.parameter.instance == (j == 0 ? -1 : 0)
		      && a.parameter.calibrated == (j == 0),
		      j == 0 ? "the earlier T, as t" : "the constant k, 2");
	}
	check(xtce_dyn_verifier_condition_input(m, cmd, 2, 0, 2, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, "past Halfway's inputs");
	check(xtce_dyn_verifier_condition_input_text(m, cmd, 2, 0, 0,
						     XTCE_DYN_TEXT_REASON,
						     NULL, 0, NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "a significance's text of an input");
	check(xtce_dyn_verifier_condition_input(m, cmd, 0, 0, 0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
	      "a container's node has no inputs");
	check(ok(xtce_dyn_verifier(m, cmd, 3, &v), m, "the complete verifier")
	      && v.start_inputs == 1 && v.stop_inputs == 0,
	      "a StartCheck of one input, a StopTime of none");
	r = xtce_dyn_verifier_window_input(m, cmd, 3, XTCE_DYN_CHECK_START, 0,
					   &a);
	for (i = 0; i < 3; i++)
		xtce_dyn_verifier_window_input_text(m, cmd, 3,
						    XTCE_DYN_CHECK_START, 0,
						    which[i], texts[i],
						    sizeof texts[i], &lens[i]);
	check(input_is(r, a, XTCE_DYN_ALGORITHM_INPUT_PARAMETER, texts, lens,
		       f)
	      && a.parameter.instance == 0 && !a.parameter.calibrated,
	      "the StartCheck's raw F");
	check(xtce_dyn_verifier_window_input(m, cmd, 3, XTCE_DYN_CHECK_STOP,
					     0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, "a StopTime of no inputs");
	check(xtce_dyn_verifier_window_input(m, cmd, 3, 7, 0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, "a check that isn't one");
	check(xtce_dyn_verifier_window_input(m, cmd, 0, XTCE_DYN_CHECK_START,
					     0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
	      "a CheckWindow has no inputs");
	check(xtce_dyn_significance_condition_input(m, cmd, 1, 0, 0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT
	      && xtce_dyn_constraint_condition_input(m, cmd, 1, 1, 0, &a).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
	      "comparisons in a context and a constraint have no inputs");
	check(xtce_dyn_significance_condition_input_text(
		      m, cmd, 1, 0, 0, XTCE_DYN_TEXT_NAME, NULL, 0, NULL).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT
	      && xtce_dyn_constraint_condition_input_text(
		      m, cmd, 1, 1, 0, XTCE_DYN_TEXT_NAME, NULL, 0, NULL).error
	      == XTCE_DYN_ERROR_NO_ALGORITHM_INPUT,
	      "nor their texts");
	check(ok(xtce_dyn_verifier(m, cmd, 4, &v), m, "the failed verifier")
	      && v.has_returns && v.returns.calibrated
	      && says(m, cmd, VERIFIER, 4, 0, XTCE_DYN_TEXT_RETURNS_PARAMETER,
		      "/Sat/F"),
	      "a failed verifier's ReturnParmRef");
}

/** Checks a meta-command's significances, as commanding.xtce gives them:
 * its own default and context ones, then its base's default.  The context
 * one gives no reasonForWarning, and Ping's default gives one empty, which
 * has_reason tells apart.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_significance(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	/* Its own default and its ContextSignificance: Base's default,
	 * which its own overrides, isn't in force, and so isn't given. */
	static const xtce_dyn_level levels[2] = {
		XTCE_DYN_LEVEL_NORMAL, XTCE_DYN_LEVEL_CRITICAL
	};
	static const char *const by[2] = { "/Sat/Sub/Cmd", "/Sat/Sub/Cmd" };
	static const char *const reasons[2] = { "own", "" };
	static const char *const at_risk[2] = { "/Sat/Sub", "/Sat/Sub" };
	xtce_dyn_significance_info s;
	xtce_dyn_condition_info c;
	xtce_dyn_node ping;
	char buf[64];
	size_t i, len = 0;
	bool has = false;
	xtce_dyn_result r;

	check(xtce_dyn_significance_count(m, cmd) == 2, "two significances");
	for (i = 0; i < 2; i++) {
		int texts =
			says(m, cmd, SIGNIFICANCE, i, 0, XTCE_DYN_TEXT_BY,
			     by[i])
			&& says(m, cmd, SIGNIFICANCE, i, 0,
				XTCE_DYN_TEXT_REASON,
					     reasons[i])
			&& says(m, cmd, SIGNIFICANCE, i, 0,
				XTCE_DYN_TEXT_AT_RISK,
					     at_risk[i]);

		check(ok(xtce_dyn_significance(m, cmd, i, &s), m,
			 "a significance")
		      && s.level == levels[i] && s.has_context == (i == 1)
		      && s.has_reason == (i != 1)
		      && s.conditions == (i == 1 ? 1u : 0u) && texts,
		      "a significance's numbers and texts");
	}
	if (ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Ping", &ping,
				     NULL, 0, NULL),
	       m, "Ping"))
		check(ok(xtce_dyn_significance(m, ping, 0, &s), m,
			 "Ping's significance")
		      && s.has_reason
		      && says(m, ping, SIGNIFICANCE, 0, 0,
			      XTCE_DYN_TEXT_REASON, ""),
		      "a reasonForWarning given empty is given");
	r = xtce_dyn_significance_condition_text(m, cmd, 1, 0,
						 XTCE_DYN_TEXT_VALUE, buf,
						 sizeof buf, &len);
	check(ok(xtce_dyn_significance_condition(m, cmd, 1, 0, &c), m,
		 "a context's condition")
	      && c.kind == XTCE_DYN_CONDITION_COMPARE && c.op == XTCE_DYN_OP_EQ
	      && wrote(r, buf, len, "4"),
	      "T == 4");
	check(xtce_dyn_significance_condition(m, cmd, 0, 0, &c).error
	      == XTCE_DYN_ERROR_NO_CONDITION, "a default has no condition");
	check(xtce_dyn_significance(m, cmd, 2, &s).error
	      == XTCE_DYN_ERROR_NO_SIGNIFICANCE,
	      "past the last significance");
	check(xtce_dyn_significance_text(m, cmd, 0, XTCE_DYN_TEXT_NAME, NULL,
					 0, NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "a verifier's text of a significance");
	i = 99;
	check(ok(xtce_dyn_default_significance(m, cmd, &i, &has), m,
		 "the default significance")
	      && has && i == 0, "its own default");
	/* The nearest DefaultSignificance alone, as the Element
	 * Description's Table 4-20 says (incomplete 27). */
	i = 99;
	check(xtce_dyn_default_significance_count(m, cmd) == 1
	      && ok(xtce_dyn_default_significance_at(m, cmd, 0, &i), m,
		    "the first default significance")
	      && i == 0, "one default significance, its own");
	check(xtce_dyn_default_significance_at(m, cmd, 1, NULL).error
	      == XTCE_DYN_ERROR_NO_SIGNIFICANCE,
	      "past the last default significance");
}

/** Checks a meta-command's transmission constraints, as commanding.xtce
 * gives them: its own, a ComparisonList with an argument restriction and a
 * timeOut, then its base's, a comparison.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_constraints(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	xtce_dyn_constraint_info c;
	xtce_dyn_condition_info n;
	char name[16], value[16];
	size_t name_len = 0, value_len = 0;
	xtce_dyn_result r;

	check(xtce_dyn_constraint_count(m, cmd) == 2, "two constraints");
	check(ok(xtce_dyn_constraint(m, cmd, 0, &c), m, "the base's")
	      && c.conditions == 1 && c.arguments == 0 && !c.has_time_out
	      && !c.suspendable && !c.send_when_true
	      && says(m, cmd, CONSTRAINT, 0, 0, XTCE_DYN_TEXT_BY, "/Sat/Base")
	      && says(m, cmd, CONSTRAINT, 0, 0, XTCE_DYN_TEXT_TIME_OUT, ""),
	      "the base's constraint, first");
	check(ok(xtce_dyn_constraint(m, cmd, 1, &c), m, "its own constraint")
	      && c.conditions == 3 && c.arguments == 1 && c.has_time_out
	      && c.suspendable && !c.send_when_true
	      && says(m, cmd, CONSTRAINT, 1, 0, XTCE_DYN_TEXT_BY,
		      "/Sat/Sub/Cmd")
	      && says(m, cmd, CONSTRAINT, 1, 0, XTCE_DYN_TEXT_TIME_OUT,
		      "PT3S"),
	      "its own constraint's numbers and texts");
	check(ok(xtce_dyn_constraint_condition(m, cmd, 1, 0, &n), m,
		 "its condition's root")
	      && n.kind == XTCE_DYN_CONDITION_ALL && n.children == 2
	      && ok(xtce_dyn_constraint_condition(m, cmd, 1, 2, &n), m,
		    "its second comparison")
	      && n.kind == XTCE_DYN_CONDITION_COMPARE && n.op == XTCE_DYN_OP_LT
	      && says(m, cmd, CONSTRAINT_NODE, 1, 2,
		      XTCE_DYN_TEXT_LEFT_PARAMETER, "/Sat/T")
	      && says(m, cmd, CONSTRAINT_NODE, 1, 2, XTCE_DYN_TEXT_VALUE, "2"),
	      "a ComparisonList: T < 2 second");
	check(xtce_dyn_constraint_condition(m, cmd, 1, 3, &n).error
	      == XTCE_DYN_ERROR_NO_CONDITION, "past the last node");
	r = xtce_dyn_constraint_argument(m, cmd, 1, 0, name, sizeof name,
					 &name_len, value, sizeof value,
					 &value_len);
	check(wrote(r, name, name_len, "Op")
	      && wrote(r, value, value_len, "7"), "an argument restriction");
	check(xtce_dyn_constraint_argument(m, cmd, 1, 1, NULL, 0, NULL, NULL,
					   0, NULL).error
	      == XTCE_DYN_ERROR_NO_RESTRICTION, "past the last restriction");
	check(xtce_dyn_constraint(m, cmd, 2, &c).error
	      == XTCE_DYN_ERROR_NO_CONSTRAINT, "past the last constraint");
	check(xtce_dyn_constraint_text(m, cmd, 0, XTCE_DYN_TEXT_SCOPE, NULL, 0,
				       NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "an Interlock's text of a constraint");
}

/** Checks contradictory 64 on commanding.xtce, read with its readings:
 * --match-implementation constraint-sense:yamcs gives each constraint as
 * holding the command until its condition is true, as Yamcs does, where
 * the default, checked by check_constraints, holds it while its condition
 * is true; and constraint-sense is no longer an issue --resolve-open
 * names.
 *
 * @param docs      The document.
 * @param readings  Its readings, a --resolve-open value. */
static void check_constraint_sense(xtce_dyn_document *docs,
				   const char *readings)
{
	char resolve[2048];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_node cmd;
	xtce_dyn_constraint_info c;
	xtce_dyn_result r;

	snprintf(resolve, sizeof resolve,
		 "%s,constraint-sense:block-when-true", readings);
	r = xtce_dyn_mission_read_resolved(docs, 1, resolve, &m, NULL);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT && m == NULL,
	      "constraint-sense is not a --resolve-open issue");
	r = xtce_dyn_mission_read_match(docs, 1, readings,
					"constraint-sense:yamcs", 0, NULL, &m,
					NULL);
	if (!ok(r, NULL, "read with constraint-sense:yamcs"))
		return;
	check(ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Sub/Cmd",
				       &cmd, NULL, 0, NULL),
		 m, "the meta-command")
	      && ok(xtce_dyn_constraint(m, cmd, 0, &c), m, "the base's")
	      && c.send_when_true
	      && ok(xtce_dyn_constraint(m, cmd, 1, &c), m, "its own")
	      && c.send_when_true,
	      "constraint-sense:yamcs: held until true");
	xtce_dyn_mission_free(m);
}

/** Checks a meta-command's Interlock, as commanding.xtce gives it.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_interlock(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	xtce_dyn_interlock_info il;
	bool has = false;

	check(ok(xtce_dyn_interlock(m, cmd, &il, &has), m, "the Interlock")
	      && has && il.wait_for == XTCE_DYN_VERIFICATION_EXECUTING
	      && il.has_percent && il.percent == 75.0 && il.suspendable
	      && says(m, cmd, INTERLOCK, 0, 0, XTCE_DYN_TEXT_BY,
		      "/Sat/Sub/Cmd")
	      && says(m, cmd, INTERLOCK, 0, 0, XTCE_DYN_TEXT_SCOPE, "/Sat"),
	      "the Interlock's numbers and texts");
	check(xtce_dyn_interlock_text(m, cmd, XTCE_DYN_TEXT_TIME, NULL, 0,
				      NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT, "a suspension's text of an Interlock");
}

/** Checks a meta-command's parameters to set, as commanding.xtce gives
 * them: one to a NewValue, then one by a derivation of every kind of
 * item.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_parameters_to_set(const xtce_dyn_mission *m,
				    xtce_dyn_node cmd)
{
	static const xtce_dyn_postfix_kind kinds[7] = {
		XTCE_DYN_POSTFIX_THIS, XTCE_DYN_POSTFIX_PARAMETER,
		XTCE_DYN_POSTFIX_OPERATOR, XTCE_DYN_POSTFIX_ARGUMENT,
		XTCE_DYN_POSTFIX_OPERATOR, XTCE_DYN_POSTFIX_VALUE,
		XTCE_DYN_POSTFIX_OPERATOR
	};
	xtce_dyn_parameter_to_set_info s;
	xtce_dyn_postfix_info p;
	size_t k;

	check(xtce_dyn_parameter_to_set_count(m, cmd) == 2,
	      "two parameters to set");
	check(ok(xtce_dyn_parameter_to_set(m, cmd, 0, &s), m,
		 "the first parameter to set")
	      && s.value == XTCE_DYN_SET_VALUE && s.postfix == 0
	      && s.set_on == XTCE_DYN_VERIFICATION_ACCEPTED
	      && !s.has_failed_when && s.failed_when == 0
	      && s.parameter.instance == 0 && s.parameter.calibrated
	      && says(m, cmd, TO_SET, 0, 0, XTCE_DYN_TEXT_BY, "/Sat/Sub/Cmd")
	      && says(m, cmd, TO_SET, 0, 0, XTCE_DYN_TEXT_PARAMETER,
		      "/Sat/Mode")
	      && says(m, cmd, TO_SET, 0, 0, XTCE_DYN_TEXT_PATH, "")
	      && says(m, cmd, TO_SET, 0, 0, XTCE_DYN_TEXT_VALUE, "On"),
	      "Mode set to On once accepted");
	check(xtce_dyn_parameter_to_set_postfix(m, cmd, 0, 0, &p).error
	      == XTCE_DYN_ERROR_NO_POSTFIX, "a NewValue has no derivation");
	check(ok(xtce_dyn_parameter_to_set(m, cmd, 1, &s), m,
		 "the second parameter to set")
	      && s.value == XTCE_DYN_SET_DERIVATION && s.postfix == 7
	      && s.set_on == XTCE_DYN_VERIFICATION_EXECUTING
	      && !s.has_failed_when
	      && says(m, cmd, TO_SET, 1, 0, XTCE_DYN_TEXT_PARAMETER, "/Sat/T")
	      && says(m, cmd, TO_SET, 1, 0, XTCE_DYN_TEXT_VALUE, ""),
	      "T set by a derivation once executing");
	for (k = 0; k < 7; k++)
		check(ok(xtce_dyn_parameter_to_set_postfix(m, cmd, 1, k, &p),
			 m, "an item of the derivation")
		      && p.kind == kinds[k],
		      "the derivation, in postfix order");
	xtce_dyn_parameter_to_set_postfix(m, cmd, 1, 1, &p);
	check(p.parameter.instance == -1 && !p.parameter.calibrated
	      && says(m, cmd, POSTFIX, 1, 1, XTCE_DYN_TEXT_PARAMETER,
		      "/Sat/F")
	      && says(m, cmd, POSTFIX, 1, 1, XTCE_DYN_TEXT_OPERATOR, ""),
	      "the raw F before");
	check(says(m, cmd, POSTFIX, 1, 2, XTCE_DYN_TEXT_OPERATOR, "+")
	      && says(m, cmd, POSTFIX, 1, 3, XTCE_DYN_TEXT_ARGUMENT, "Op")
	      && says(m, cmd, POSTFIX, 1, 5, XTCE_DYN_TEXT_VALUE, "2")
	      && says(m, cmd, POSTFIX, 1, 0, XTCE_DYN_TEXT_VALUE, ""),
	      "the items' texts");
	check(xtce_dyn_parameter_to_set_postfix(m, cmd, 1, 7, &p).error
	      == XTCE_DYN_ERROR_NO_POSTFIX, "past the last item");
	check(xtce_dyn_parameter_to_set_postfix_text(m, cmd, 1, 0,
						     XTCE_DYN_TEXT_BY, NULL, 0,
						     NULL).error
	      == XTCE_DYN_ERROR_NO_TEXT,
	      "a parameter to set's text of an item");
	check(xtce_dyn_parameter_to_set(m, cmd, 2, &s).error
	      == XTCE_DYN_ERROR_NO_PARAMETER_TO_SET,
	      "past the last parameter to set");
}

/** Checks a meta-command's alarm suspensions, as commanding.xtce gives
 * them.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_suspensions(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	xtce_dyn_suspension_info a;

	check(xtce_dyn_alarm_suspension_count(m, cmd) == 2,
	      "two alarm suspensions");
	check(ok(xtce_dyn_alarm_suspension(m, cmd, 0, &a), m,
		 "the first suspension")
	      && a.trigger_on == XTCE_DYN_VERIFICATION_EXECUTING
	      && a.parameter.calibrated
	      && says(m, cmd, SUSPENSION, 0, 0, XTCE_DYN_TEXT_BY,
		      "/Sat/Sub/Cmd")
	      && says(m, cmd, SUSPENSION, 0, 0, XTCE_DYN_TEXT_PARAMETER,
		      "/Sat/T")
	      && says(m, cmd, SUSPENSION, 0, 0, XTCE_DYN_TEXT_TIME, "PT10S"),
	      "T's alarms suspended for 10 s once executing");
	check(ok(xtce_dyn_alarm_suspension(m, cmd, 1, &a), m,
		 "the second suspension")
	      && a.trigger_on == XTCE_DYN_VERIFICATION_RELEASE
	      && says(m, cmd, SUSPENSION, 1, 0, XTCE_DYN_TEXT_TIME, "PT1S"),
	      "F's alarms suspended from release, by default");
	check(xtce_dyn_alarm_suspension(m, cmd, 2, &a).error
	      == XTCE_DYN_ERROR_NO_SUSPENSION, "past the last suspension");
}

/** Says whether two handles are of the same node.
 *
 * @param a  One.
 * @param b  The other.
 * @return   Whether they are. */
static int same_node(xtce_dyn_node a, xtce_dyn_node b)
{
	return a.mission == b.mission && a.index == b.index;
}

/* The packets of a block, as xtce_dyn_pack_block gives them. */
struct packets {
	/* Their bytes, one packet after another. */
	unsigned char bytes[16];
	/* How many bytes of `bytes` are used. */
	size_t used;
	/* Where each packet ends in `bytes`. */
	size_t ends[4];
	/* How many packets there are. */
	size_t count;
};

/** Keeps a packet of a block, as an xtce_dyn_packet_fn.
 *
 * @param ctx     The struct packets to keep it in.
 * @param packet  Its bytes.
 * @param len     How many there are. */
static void keep_packet(void *ctx, const uint8_t *packet, size_t len)
{
	struct packets *p = ctx;

	if (p->count == sizeof p->ends / sizeof p->ends[0]
	    || len > sizeof p->bytes - p->used) {
		check(false, "a block's packets fit");
		return;
	}
	memcpy(p->bytes + p->used, packet, len);
	p->used += len;
	p->ends[p->count++] = p->used;
}

/** Checks that xtce_dyn_pack_block packs commanding.xtce's Sat/Sub/Seq as
 * a packet for each step, as commanding-resolve-open.txt reads it, and
 * that it refuses a block handle of no mission, and the message of a
 * step's value that can't be given.
 *
 * @param m      The mission.
 * @param seq    The block Sat/Sub/Seq.
 * @param other  A block handle of no mission. */
static void check_pack_block(const xtce_dyn_mission *m, xtce_dyn_block seq,
			     xtce_dyn_block other)
{
	static const unsigned char want[3] = { 5, 0, 6 };
	struct packets p = { { 0 }, 0, { 0 }, 0 };
	xtce_dyn_result r = { 0 };
	size_t step = 0;
	char msg[160];

	check(ok(xtce_dyn_pack_block(m, seq, keep_packet, &p, &step), m,
		 "packing the block")
	      && step == SIZE_MAX && p.count == 3 && p.ends[0] == 1
	      && p.ends[1] == 2 && p.ends[2] == 3
	      && memcmp(p.bytes, want, sizeof want) == 0,
	      "a packet for each step: Op 5, Ping, Op 6");
	p.count = 0;
	check(xtce_dyn_pack_block(m, other, keep_packet, &p, &step).error
	      == XTCE_DYN_ERROR_FOREIGN && step == SIZE_MAX && p.count == 0,
	      "packing a block handle of no mission");
	/* The message of a value a step gives that can't be given, which
	 * reading the mission refuses first, so made here: block 7, step
	 * 2, value 1. */
	r.status = XTCE_DYN_STATUS_SET;
	r.error = XTCE_DYN_ERROR_BLOCK_STEP_VALUE;
	r.at = 7;
	r.n = 1;
	xtce_dyn_describe(&r, NULL, msg, sizeof msg);
	check(strcmp(msg, "a value step 2 of a BlockMetaCommand gives can't "
		     "be given to its argument (block number 7 of the "
		     "mission, value number 1; give the mission for their "
		     "names)") == 0,
	      "the message of a step's value");
}

/** Checks the durations commanding.xtce gives: a CheckWindow's times, a
 * transmission constraint's timeOut and an alarm suspension's
 * suspenseTime, each read into its parts and length.
 *
 * @param m    The mission.
 * @param cmd  The meta-command. */
static void check_durations(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	xtce_dyn_duration d;

	check(ok(xtce_dyn_verifier_duration(m, cmd, 0, XTCE_DYN_CHECK_START,
					    &d),
		 m, "the accepted verifier's start")
	      && !d.negative && d.seconds == 1 && d.nanoseconds == 0
	      && d.fixed && d.fixed_seconds == 1 && d.fixed_nanoseconds == 0,
	      "a window starting at 1 s");
	check(ok(xtce_dyn_verifier_duration(m, cmd, 0, XTCE_DYN_CHECK_STOP,
					    &d),
		 m, "the accepted verifier's stop")
	      && d.fixed && d.fixed_seconds == 5,
	      "a window stopping at 5 s");
	check(ok(xtce_dyn_verifier_duration(m, cmd, 1, XTCE_DYN_CHECK_STOP,
					    &d),
		 m, "the execution verifier's stop")
	      && d.minutes == 1 && d.seconds == 0 && d.fixed
	      && d.fixed_seconds == 60,
	      "a window stopping at a minute");
	/* No timeToStartChecking: the window's origin, PT0S, under
	 * check-window-start:window-origin (undefined 144). */
	check(ok(xtce_dyn_verifier_duration(m, cmd, 1, XTCE_DYN_CHECK_START,
					    &d),
		 m, "the execution verifier's start")
	      && !d.negative && d.seconds == 0 && d.fixed
	      && d.fixed_seconds == 0 && d.fixed_nanoseconds == 0,
	      "a start not given is the window's origin");
	check(xtce_dyn_verifier_duration(m, cmd, 3, XTCE_DYN_CHECK_STOP, &d)
	      .error == XTCE_DYN_ERROR_NO_DURATION, "a window of algorithms");
	check(xtce_dyn_verifier_duration(m, cmd, 0, 2, &d).error
	      == XTCE_DYN_ERROR_NO_DURATION, "an end that isn't known");
	/* The base's constraint comes first, with no timeOut, then the
	 * command's own, with 3 s (contradictory 90). */
	check(ok(xtce_dyn_constraint_time_out(m, cmd, 1, &d), m,
		 "the constraint's timeOut")
	      && d.fixed && d.fixed_seconds == 3,
	      "a timeOut of 3 s");
	check(xtce_dyn_constraint_time_out(m, cmd, 0, &d).error
	      == XTCE_DYN_ERROR_NO_DURATION, "a constraint with no timeOut");
	check(ok(xtce_dyn_alarm_suspension_time(m, cmd, 0, &d), m,
		 "the suspension's time")
	      && d.fixed && d.fixed_seconds == 10,
	      "alarms suspended for 10 s");
	check(xtce_dyn_alarm_suspension_time(m, cmd, 2, &d).error
	      == XTCE_DYN_ERROR_NO_SUSPENSION, "past the last suspension");
}

/** Checks commanding.xtce's BlockMetaCommand Sat/Sub/Seq, which sends
 * Cmd, Ping by the name Sat/Sub's MetaCommandRef gives it, and Cmd again;
 * and that Ping is found by that name.
 *
 * @param m    The mission.
 * @param cmd  The meta-command Sat/Sub/Cmd. */
static void check_blocks(const xtce_dyn_mission *m, xtce_dyn_node cmd)
{
	static const char *const ops[3] = { "5", NULL, "6" };
	xtce_dyn_node ping, by_ref;
	xtce_dyn_block seq, other = { 0, 0 };
	xtce_dyn_block_step_info st;
	char name[16], value[16], path[32];
	size_t i, name_len = 0, value_len = 0, len = 0;
	xtce_dyn_result r;

	if (!ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Ping", &ping,
				      NULL, 0, NULL),
		m, "Ping")
	    || !ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Sub/Ping",
					 &by_ref, NULL, 0, NULL),
		   m, "Ping by the name a MetaCommandRef gives it"))
		return;
	check(same_node(ping, by_ref), "a MetaCommandRef names Ping");
	if (!ok(xtce_dyn_block_meta_command(m, xtce_dyn_top(m), "/Sat/Sub/Seq",
					    &seq, NULL, 0, NULL),
		m, "the block"))
		return;
	r = xtce_dyn_block_path(m, seq, path, sizeof path, &len);
	check(wrote(r, path, len, "/Sat/Sub/Seq"), "the block's path");
	check(xtce_dyn_block_step_count(m, seq) == 3, "three steps");
	for (i = 0; i < 3; i++) {
		check(ok(xtce_dyn_block_step(m, seq, i, &st), m, "a step")
		      && same_node(st.command, i == 1 ? ping : cmd)
		      && st.arguments == (ops[i] == NULL ? 0u : 1u),
		      "Cmd, Ping, Cmd");
		if (ops[i] == NULL)
			continue;
		r = xtce_dyn_block_step_argument(m, seq, i, 0, name,
						 sizeof name, &name_len, value,
						 sizeof value, &value_len);
		check(wrote(r, name, name_len, "Op")
		      && wrote(r, value, value_len, ops[i]),
		      "a step's value of Op");
	}
	check(xtce_dyn_block_step_argument(m, seq, 1, 0, NULL, 0, NULL, NULL,
					   0, NULL).error
	      == XTCE_DYN_ERROR_NO_STEP_ARGUMENT, "past a step's last value");
	check(xtce_dyn_block_step(m, seq, 3, &st).error
	      == XTCE_DYN_ERROR_NO_STEP, "past the last step");
	check(xtce_dyn_block_step(m, other, 0, &st).error
	      == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_block_path(m, other, NULL, 0, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_block_step_count(m, other) == 0,
	      "a block handle of no mission");
	check_pack_block(m, seq, other);
	check(xtce_dyn_block_meta_command(m, xtce_dyn_top(m), "/Sat/Sub/Cmd",
					  &seq, NULL, 0, NULL).status
	      == XTCE_DYN_STATUS_LOOKUP, "a meta-command isn't a block");
}

/** Checks what the C interface gives of commanding.xtce's meta-command
 * Sat/Sub/Cmd: its verifiers, significances, transmission constraints,
 * Interlock, parameters to set and alarm suspensions, as data, and the
 * block that sends it; and that a container has none, and a handle of no
 * mission is refused.
 *
 * @param dir  The directory of the demo mission's files. */
static void run_commanding(const char *dir)
{
	char path[4096], msg[128], *readings;
	size_t len, i = 99;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_node cmd, ack, other = { 0, 0 };
	xtce_dyn_verifier_info v;
	xtce_dyn_result r;
	bool has = true;

	snprintf(path, sizeof path, "%s/commanding.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	readings = readings_of(dir, "commanding-resolve-open.txt");
	check(readings != NULL, "commanding.xtce's readings");
	if (readings == NULL ||
	    !ok(xtce_dyn_mission_read_resolved(docs, 1, readings, &m, NULL),
		NULL, "read commanding.xtce")) {
		free(readings);
		free(doc);
		return;
	}
	check_constraint_sense(docs, readings);
	free(readings);
	if (ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Sub/Cmd", &cmd,
				     NULL, 0, NULL),
	       m, "the meta-command")) {
		check_verifiers(m, cmd);
		check_algorithm_inputs(m, cmd);
		check_significance(m, cmd);
		check_constraints(m, cmd);
		check_interlock(m, cmd);
		check_parameters_to_set(m, cmd);
		check_suspensions(m, cmd);
		check_durations(m, cmd);
		check_blocks(m, cmd);
	}
	if (ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/Ack", &ack, NULL,
				  0, NULL),
	       m, "the container")) {
		check(xtce_dyn_verifier_count(m, ack) == 0
		      && xtce_dyn_significance_count(m, ack) == 0,
		      "a container has no verifiers or significances");
		check(ok(xtce_dyn_default_significance(m, ack, &i, &has), m,
			 "a container's default significance")
		      && !has && i == 99, "a container has none");
		check(xtce_dyn_default_significance_count(m, ack) == 0,
		      "a container has no default significances");
		check(xtce_dyn_constraint_count(m, ack) == 0
		      && xtce_dyn_parameter_to_set_count(m, ack) == 0
		      && xtce_dyn_alarm_suspension_count(m, ack) == 0,
		      "a container has no constraints, parameters to set or "
		      "alarm suspensions");
		has = true;
		check(ok(xtce_dyn_interlock(m, ack, NULL, &has), m,
			 "a container's Interlock")
		      && !has
		      && xtce_dyn_interlock_text(m, ack, XTCE_DYN_TEXT_BY, NULL,
						 0, NULL).error
			 == XTCE_DYN_ERROR_NO_INTERLOCK,
		      "a container has no Interlock");
	}
	r = xtce_dyn_verifier(m, other, 0, &v);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(r.status == XTCE_DYN_STATUS_ARGUMENT
	      && r.error == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_verifier_count(m, other) == 0
	      && xtce_dyn_default_significance(m, other, NULL, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_default_significance_count(m, other) == 0
	      && xtce_dyn_default_significance_at(m, other, 0, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_constraint(m, other, 0, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_interlock(m, other, NULL, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_parameter_to_set(m, other, 0, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN
	      && xtce_dyn_alarm_suspension(m, other, 0, NULL).error
		 == XTCE_DYN_ERROR_FOREIGN,
	      "a handle of no mission");
	r = xtce_dyn_verifier(m, ack, 0, &v);
	xtce_dyn_describe(&r, m, msg, sizeof msg);
	check(strstr(msg, "no verifier of the meta-command") != NULL, msg);
	xtce_dyn_mission_free(m);
	free(doc);
}

/** Reads set-on-failed.xtce with the --resolve-open readings given, and
 * gives the first parameter to set of one of its meta-commands, the one
 * at failed, and that the second, at complete, has no failed_when.
 *
 * @param docs     The document.
 * @param resolve  The readings, a --resolve-open value.
 * @param name     The meta-command's qualified name.
 * @param out      Where the first parameter to set's numbers go.
 * @return         Whether the document was read and both were given. */
static bool failed_to_set(xtce_dyn_document *docs, const char *resolve,
			  const char *name, xtce_dyn_parameter_to_set_info *out)
{
	xtce_dyn_mission *m = NULL;
	xtce_dyn_node cmd;
	xtce_dyn_parameter_to_set_info other;
	bool got;

	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, resolve, &m, NULL),
		NULL, resolve))
		return false;
	got = ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), name, &cmd, NULL,
				       0, NULL),
		 m, name)
	      && ok(xtce_dyn_parameter_to_set(m, cmd, 0, out), m,
		    "the parameter to set at failed")
	      && out->set_on == XTCE_DYN_VERIFICATION_FAILED
	      && ok(xtce_dyn_parameter_to_set(m, cmd, 1, &other), m,
		    "the parameter to set at complete")
	      && other.set_on == XTCE_DYN_VERIFICATION_COMPLETE
	      && !other.has_failed_when;
	xtce_dyn_mission_free(m);
	return got;
}

/** Checks the readings of --resolve-open set-on-failed (undefined 154)
 * and set-on-failed-unverified (undefined 155) on set-on-failed.xtce:
 * each one's reject, the default, refuses it, and each reading that
 * accepts it gives its failed_when, XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER
 * for Checked, which has a FailedVerifier, and XTCE_DYN_FAILED_WHEN_NEVER
 * or XTCE_DYN_FAILED_WHEN_AT_RELEASE for Unchecked, which hasn't.
 *
 * @param dir  The directory of the demo mission's files. */
static void run_set_on_failed(const char *dir)
{
	static const char on[] = "set-on-failed:failed-verifier";
	char path[4096];
	size_t len;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *err = NULL;
	xtce_dyn_parameter_to_set_info s;
	xtce_dyn_result r;

	snprintf(path, sizeof path, "%s/set-on-failed.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	r = xtce_dyn_mission_read(docs, 1, &m, &err);
	check(r.status == XTCE_DYN_STATUS_READ && m == NULL,
	      "set-on-failed:reject refuses a parameter to set at failed");
	xtce_dyn_read_error_free(err);
	err = NULL;
	r = xtce_dyn_mission_read_resolved(docs, 1, on, &m, &err);
	check(r.status == XTCE_DYN_STATUS_READ && m == NULL,
	      "set-on-failed-unverified:reject refuses one on a command "
	      "without a FailedVerifier");
	xtce_dyn_read_error_free(err);
	check(failed_to_set(docs,
			    "set-on-failed:failed-verifier,"
			    "set-on-failed-unverified:never",
			    "/Sat/Checked", &s)
	      && s.has_failed_when
	      && s.failed_when == XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER,
	      "set-on-failed:failed-verifier: made when the FailedVerifier "
	      "passes");
	check(failed_to_set(docs,
			    "set-on-failed:failed-verifier,"
			    "set-on-failed-unverified:never",
			    "/Sat/Unchecked", &s)
	      && s.has_failed_when
	      && s.failed_when == XTCE_DYN_FAILED_WHEN_NEVER,
	      "set-on-failed-unverified:never: never made");
	check(failed_to_set(docs,
			    "set-on-failed:failed-verifier,"
			    "set-on-failed-unverified:assumed",
			    "/Sat/Unchecked", &s)
	      && s.has_failed_when
	      && s.failed_when == XTCE_DYN_FAILED_WHEN_AT_RELEASE,
	      "set-on-failed-unverified:assumed: made at release");
	free(doc);
}

/** Reads a float value of a slot of calibrator-this.xtce.
 *
 * @param m      The mission.
 * @param store  The store it is in.
 * @param slot   The slot.
 * @param want   The value it should hold.
 * @return       Whether it holds it. */
static bool calibrator_this_is(const xtce_dyn_mission *m,
			       xtce_dyn_store *store,
			       xtce_dyn_slot slot, double want)
{
	xtce_dyn_datum d;
	bool has = false;

	return ok(xtce_dyn_store_get(m, store, slot, &d, &has), m, "a value")
	       && has && d.kind == XTCE_DYN_KIND_FLOAT && d.f == want;
}

/** Checks --match-implementation calibrator-this:yamcs (ambiguous 5) on
 * calibrator-this.xtce, whose calibrators use a ThisParameterOperand in
 * each kind of place: without it, --resolve-open calibrated-self:reject,
 * the default, refuses the document, naming the departure; with it, the
 * operand is the raw value being calibrated, as Yamcs 5.14.2 reads it, in
 * a parameter's type, a shared type, a ContextCalibrator, an aggregate's
 * member, an array's element and an argument's type.
 *
 * @param dir  The directory of the demo mission's files. */
static void run_calibrator_this(const char *dir)
{
	static const char readings[] =
		"calibrated-rounding:half-up,argument-no-value:zero";
	static const uint8_t packet[8] = { 1, 2, 3, 4, 5, 6, 7, 8 };
	static const uint8_t command[1] = { 3 };
	static const struct {
		const char *path;
		double want;
	} values[] = {
		{ "/Sat/X", 9.0 },     { "/Sat/Y", 13.0 },
		{ "/Sat/K", 40.0 },    { "/Sat/G.Hi", 25.0 },
		{ "/Sat/R[0]", 29.0 }, { "/Sat/R[1]", 33.0 },
	};
	char path[4096];
	size_t len, i;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *err = NULL;
	xtce_dyn_store *store = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_node p, c, got;
	xtce_dyn_slot slot;
	xtce_dyn_result r;

	snprintf(path, sizeof path, "%s/calibrator-this.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	r = xtce_dyn_mission_read_resolved(docs, 1, readings, &m, &err);
	check(r.status != XTCE_DYN_STATUS_OK && m == NULL
	      && read_error_says(err, "calibrator-this:yamcs"),
	      "calibrated-self:reject refuses a calibrator's "
	      "ThisParameterOperand, naming calibrator-this:yamcs");
	if (!ok(xtce_dyn_mission_read_match(docs, 1, readings,
					    "calibrator-this:yamcs", 0, NULL,
					    &m, NULL),
		NULL, "read with calibrator-this:yamcs")) {
		free(doc);
		return;
	}
	ok(xtce_dyn_store_new(m, &store), m, "a store");
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL, 0,
			      NULL),
	   m, "/Sat/P");
	ok(xtce_dyn_unpack(m, p, packet, sizeof packet, scratch, &got), m,
	   "unpack P");
	ok(xtce_dyn_commit(store, scratch), m, "commit P");
	for (i = 0; i < sizeof values / sizeof values[0]; i++) {
		ok(xtce_dyn_parameter(m, xtce_dyn_top(m), values[i].path,
				      &slot, NULL, 0, NULL),
		   m, values[i].path);
		check(calibrator_this_is(m, store, slot, values[i].want),
		      values[i].path);
	}
	ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/C", &c, NULL, 0,
				 NULL),
	   m, "/Sat/C");
	ok(xtce_dyn_unpack(m, c, command, sizeof command, scratch, &got), m,
	   "unpack C");
	ok(xtce_dyn_commit(store, scratch), m, "commit C");
	ok(xtce_dyn_argument(m, c, "A", &slot, NULL, 0, NULL), m, "C's A");
	check(calibrator_this_is(m, store, slot, 13.0),
	      "an argument's calibrator calibrates the raw value");
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_store_free(store);
	xtce_dyn_mission_free(m);
	free(doc);
}

/** Checks --resolve-open stage-without-verifier (incomplete 12) on
 * interlock-no-verifier.xtce, whose meta-command Hold has no verifiers
 * and an Interlock waiting for complete: reject, the default, refuses it,
 * naming the Interlock and the setting; assumed reads the Interlock as
 * given.
 *
 * @param dir  The directory of the demo mission's files. */
static void run_interlock_no_verifier(const char *dir)
{
	char path[4096];
	size_t len;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *err = NULL;
	xtce_dyn_node cmd;
	xtce_dyn_interlock_info il;
	bool has = false;
	bool said;
	xtce_dyn_result r;

	snprintf(path, sizeof path, "%s/interlock-no-verifier.xtce", dir);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return;
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	r = xtce_dyn_mission_read(docs, 1, &m, &err);
	said = read_error_says(err, "its Interlock (given by /Sat/Hold) "
				    "waits for the stage "
				    "verificationToWaitFor=\"complete\"");
	check(r.status == XTCE_DYN_STATUS_READ && m == NULL && said,
	      "stage-without-verifier:reject refuses an Interlock of a "
	      "command without verifiers");
	if (ok(xtce_dyn_mission_read_resolved(docs, 1,
					      "stage-without-verifier:assumed",
					      &m, NULL),
	       NULL, "stage-without-verifier:assumed")) {
		check(ok(xtce_dyn_meta_command(m, xtce_dyn_top(m), "/Sat/Hold",
					       &cmd, NULL, 0, NULL),
			 m, "/Sat/Hold")
		      && ok(xtce_dyn_interlock(m, cmd, &il, &has), m,
			    "the Interlock")
		      && has && il.wait_for == XTCE_DYN_VERIFICATION_COMPLETE,
		      "stage-without-verifier:assumed reads the Interlock");
		xtce_dyn_mission_free(m);
	}
	free(doc);
}

/* The levels of X and Y in one packet of percent-change-baseline.xtce. */
typedef int level_pair[2];

/* The levels a packet's alarms are given, in order. */
struct levels {
	/* How many were given. */
	size_t n;
	/* Each level, the first two kept. */
	int level[2];
};

/** Keeps a level, as xtce_dyn_monitor_alarms gives it.
 *
 * @param ctx      The struct levels.
 * @param pattern  The value's name, `[]` where each index goes.
 * @param len      Its length.
 * @param index    Its indices.
 * @param rank     How many there are.
 * @param level    Its level. */
static void keep_pair_level(void *ctx, const char *pattern, size_t len,
		       const unsigned *index, size_t rank, int level)
{
	struct levels *l = (struct levels *)ctx;

	(void)pattern;
	(void)len;
	(void)index;
	(void)rank;
	if (l->n < 2)
		l->level[l->n] = level;
	l->n++;
}

/** Checks the levels of X and Y, as percentages of their earlier samples,
 * in a run of packets of the mission of
 * tests/mission/percent-change-baseline.xtce read with some readings
 * (incomplete 22).
 *
 * @param doc       The mission.
 * @param readings  The --resolve-open value it is read with.
 * @param values    The value of X in each packet, and of Y too where `y`
 *                  is NULL.
 * @param y         The value of Y in each packet, or NULL.
 * @param n         How many packets there are.
 * @param want      The levels of X and Y in each packet; -1 for no level.
 *                  Where X has none, the monitor fails with
 *                  XTCE_PK_PERCENT_OF_ZERO naming X, having still given
 *                  every level, and the run goes on. */
static void percent_run(const char *doc, const char *readings,
			const int8_t *values, const int8_t *y, size_t n,
			const level_pair *want)
{
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_scratch *scratch = NULL;
	xtce_dyn_monitor *mon = NULL;
	xtce_dyn_node p, got;
	size_t i;

	docs[0] = XTCE_DYN_DOC(NULL, doc, strlen(doc));
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, readings, &m, NULL),
		NULL, readings))
		return;
	ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
	ok(xtce_dyn_monitor_new(m, &mon), m, "a monitor");
	ok(xtce_dyn_container(m, xtce_dyn_top(m), "/PercentBaseline/P", &p,
			      NULL, 0, NULL),
	   m, "P");
	for (i = 0; i < n; i++) {
		const uint8_t data[2] = {(uint8_t)values[i],
					 (uint8_t)(y != NULL ? y[i]
						   : values[i])};
		struct levels l = {0, {0, 0}};
		xtce_dyn_result r;

		if (!ok(xtce_dyn_unpack(m, p, data, sizeof data, scratch,
					&got),
			m, "unpacking P"))
			break;
		r = xtce_dyn_monitor_alarms(m, scratch, mon, (double)i,
					    keep_pair_level, &l);
		check(l.n == 2 && l.level[0] == want[i][0]
		      && l.level[1] == want[i][1],
		      readings);
		if (want[i][0] == -1) {
			char msg[1024];

			check(r.status == XTCE_DYN_STATUS_PACKET
			      && r.packet == XTCE_PK_PERCENT_OF_ZERO,
			      readings);
			/* The message names the settings as a C program
			 * writes them, not the library's or the tcs-xtce
			 * program's. */
			xtce_dyn_describe(&r, m, msg, sizeof msg);
			check(strstr(msg, "the resolve argument "
				     "\"percent-change-baseline-zero:error\"")
			      != NULL
			      && strstr(msg, "the resolve argument "
					"\"percent-change-baseline-zero:"
					"no-alarm\"") != NULL
			      && strstr(msg, "--resolve-open") == NULL
			      && strstr(msg, "Resolutions::parse") == NULL,
			      msg);
			check(strstr(msg, "the alarm of X") != NULL, msg);
			continue;
		}
		if (!ok(r, m, readings))
			break;
	}
	xtce_dyn_monitor_free(mon);
	xtce_dyn_scratch_free(scratch);
	xtce_dyn_mission_free(m);
}

/** Checks what a change alarm's percentage of an earlier sample of 0 or
 * below is under each reading of percent-change-baseline-zero
 * (incomplete 22), that its reject refuses the mission, that a negative
 * sample's sign makes no difference, as the ranges compare the
 * percentage's absolute value (contradictory 27), that the issue
 * percent-change-baseline-negative which read the sign is gone, and
 * that an empty --resolve-open value or item is refused.
 *
 * @param dir  The directory of the test missions. */
static void run_percent_change_baseline(const char *dir)
{
	static const int8_t values[] = {0, 5, 0, 0, -10, -5};
	static const int8_t negative[] = {-10, -5};
	/* Q394: X's rise from 0 can't be judged, but Y's fall from 10 to 5,
	 * 50% as an absolute value, is. */
	static const int8_t x_from_0[] = {0, 5};
	static const int8_t y_from_10[] = {10, 5};
	enum { N = XTCE_PK_NORMAL, W = XTCE_PK_WARNING, F = -1 };
	/* A change from 0 fails, but its sample is recorded (Q404): 0 after
	 * 5 is judged, and -5 after -10, each a warning as an absolute
	 * value. */
	static const level_pair fails[] = {
		{N, N}, {F, F}, {W, W}, {F, F}, {F, F}, {W, W},
	};
	static const level_pair others_judged[] = {{N, N}, {F, W}};
	static const level_pair absolute[] = {{N, N}, {W, W}};
	static const level_pair no_alarm[] = {
		{N, N}, {N, N}, {W, W}, {N, N}, {N, N}, {W, W},
	};
	static const level_pair infinite[] = {
		{N, N}, {W, W}, {W, W}, {N, N}, {W, W}, {W, W},
	};
	static const char *const empty[] = {
		"name-scope:local,,overlap:overwrite",
		",name-scope:local",
		"name-scope:local,",
		"",
	};
	static const char *const empty_match[] = {
		"bit-order:yamcs,,json-initial:yamcs",
		",bit-order:yamcs",
		"bit-order:yamcs,",
		"",
	};
	/* An --allow-behaviour value that is refused, and what its message
	 * says. */
	static const struct {
		const char *value;
		const char *says;
	} bad_allow[] = {
		{ "", "a value is empty" },
		{ "alarms,,verifiers", "item 2" },
		{ "alarm", "'alarm' is not a kind of behaviour" },
		{ "alarms ,verifiers", "item 1, column 7: a space comes "
				       "before the comma" },
		{ "alarms,  verifiers", "item 2, column 9: a space starts "
					"the item" },
		{ "alarms,\tverifiers", "item 2, column 8: a tab starts "
					"the item" },
		{ " alarms", "item 1, column 1: a space starts the item" },
		{ "alarms ", "item 1, column 7: a space ends the value" },
		{ "ala rms", "item 1, column 4: a space is inside the item" },
	};
	static const char *const good_allow[] = {
		"alarms", "alarms,verifiers", "alarms, verifiers", "all",
	};
	char path[4096];
	size_t len, i;
	unsigned char *raw;
	char *doc;
	xtce_dyn_document docs[1];

	snprintf(path, sizeof path, "%s/percent-change-baseline.xtce", dir);
	raw = slurp(path, &len);
	check(raw != NULL, path);
	if (raw == NULL)
		return;
	doc = (char *)malloc(len + 1);
	check(doc != NULL, "room for the mission");
	if (doc == NULL) {
		free(raw);
		return;
	}
	memcpy(doc, raw, len);
	doc[len] = '\0';
	free(raw);
	docs[0] = XTCE_DYN_DOC(NULL, doc, len);
	{
		static const char named[] =
			"what the change is when that sample is 0 (incomplete "
			"22)";
		static const char gone[] =
			"no issue 'percent-change-baseline-negative'";
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_resolved(
			docs, 1, "change-too-few:normal", &m, &why);

		check(r.status != XTCE_DYN_STATUS_OK && m == NULL
		      && read_error_says(why, named),
		      named);
		xtce_dyn_mission_free(m);
		m = NULL;
		why = NULL;
		r = xtce_dyn_mission_read_resolved(
			docs, 1,
			"change-too-few:normal,"
			"percent-change-baseline-zero:infinite,"
			"percent-change-baseline-negative:absolute",
			&m, &why);
		check(r.status != XTCE_DYN_STATUS_OK && m == NULL
		      && read_error_says(why, gone),
		      gone);
		xtce_dyn_mission_free(m);
	}
	percent_run(doc,
		    "change-too-few:normal,"
		    "percent-change-baseline-zero:tcsxtce-0",
		    values, NULL, 6, fails);
	percent_run(doc,
		    "change-too-few:normal,"
		    "percent-change-baseline-zero:tcsxtce-0",
		    x_from_0, y_from_10, 2, others_judged);
	percent_run(doc, "change-too-few:normal,"
			 "all:tcsxtce-0",
		    negative, NULL, 2, absolute);
	percent_run(doc,
		    "change-too-few:normal,"
		    "percent-change-baseline-zero:no-alarm",
		    values, NULL, 6, no_alarm);
	/* The last reading of an issue wins: reject, then infinite. */
	percent_run(doc,
		    "change-too-few:normal,"
		    "percent-change-baseline-zero:reject,"
		    "percent-change-baseline-zero:infinite",
		    values, NULL, 6, infinite);
	for (i = 0; i < sizeof empty_match / sizeof empty_match[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_match(
			docs, 1, NULL, empty_match[i], 0, NULL, &m, &why);

		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_MATCH && m == NULL
		      && read_error_says(why, *empty_match[i]
					       ? "is empty"
					       : "a value is empty"),
		      "an empty --match-implementation value or item");
	}
	for (i = 0; i < sizeof good_allow / sizeof good_allow[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_allow(
			docs, 1,
			"change-too-few:normal,"
			"percent-change-baseline-zero:infinite",
			NULL, good_allow[i], 0, NULL, &m, &why);

		check(r.status == XTCE_DYN_STATUS_OK && m != NULL
		      && why == NULL, good_allow[i]);
		xtce_dyn_mission_free(m);
	}
	for (i = 0; i < sizeof bad_allow / sizeof bad_allow[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_allow(
			docs, 1, NULL, NULL, bad_allow[i].value, 0, NULL, &m,
			&why);

		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_ALLOW && m == NULL
		      && read_error_says(why, bad_allow[i].says),
		      bad_allow[i].value);
	}
	for (i = 0; i < sizeof empty / sizeof empty[0]; i++) {
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_resolved(
			docs, 1, empty[i], &m, &why);

		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_RESOLVE && m == NULL
		      && read_error_says(why, *empty[i] ? "is empty"
						      : "a value is empty"),
		      "an empty --resolve-open value or item");
	}
	{
		/* A schema directory without the schema leaves it to be
		 * found where it is otherwise, as --schema-dir does. */
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r = xtce_dyn_mission_read_schema(
			docs, 1,
			"change-too-few:normal,"
			"percent-change-baseline-zero:infinite",
			NULL, "all", 0, NULL, "/nonexistent/tcs-xtce-schemas",
			&m, &why);

		check(r.status == XTCE_DYN_STATUS_OK && m != NULL
		      && why == NULL,
		      "a schema directory without the schema");
		xtce_dyn_mission_free(m);
	}
	{
		/* A document the XTCE 1.3 schema refuses is refused as it is
		 * read, saying where; read_error_says frees the error. */
		static const char bad[] =
			"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/"
			"20250214\" name=\"S\"><TelemetryMetaData>"
			"<ParameterTypeSet><IntegerParameterType name=\"T\">"
			"<IntegerDataEncoding sizeInBits=\"0\"/>"
			"</IntegerParameterType></ParameterTypeSet>"
			"</TelemetryMetaData></SpaceSystem>";
		xtce_dyn_document one[1];
		xtce_dyn_mission *m = NULL;
		xtce_dyn_read_error *why = NULL;
		xtce_dyn_result r;

		one[0] = XTCE_DYN_DOC("bad.xtce", bad, sizeof bad - 1);
		r = xtce_dyn_mission_read_schema(one, 1, NULL, NULL, NULL, 0,
						 NULL, NULL, &m, &why);
		check(r.status == XTCE_DYN_STATUS_READ && m == NULL
		      && read_error_says(why, "less than 1"),
		      "a document the schema refuses");
	}
	free(doc);
}

/** Runs the tests.
 *
 * @param argc  The arguments' count.
 * @param argv  The arguments: the demo mission's directory.
 * @return      0 if every check held, 1 if not. */
int main(int argc, char **argv)
{
	char path[4096];
	size_t len;
	unsigned char *doc;
	xtce_dyn_document docs[1];
	xtce_dyn_mission *m = NULL;
	xtce_dyn_read_error *why = NULL;
	xtce_dyn_result r;
	char *readings;

	if (argc != 2) {
		fprintf(stderr, "usage: dyn_test MISSION_DIR\n");
		return 2;
	}
	snprintf(path, sizeof path, "%s/demo.xtce", argv[1]);
	doc = slurp(path, &len);
	check(doc != NULL, path);
	if (doc == NULL)
		return 1;
	docs[0] = XTCE_DYN_DOC(path, doc, len);
	readings = readings_of(argv[1], "demo-resolve-open");
	check(readings != NULL, "the demo's readings");
	if (readings == NULL)
		return 1;
	if (!ok(xtce_dyn_mission_read_resolved(docs, 1, readings, &m, NULL),
		NULL, "read"))
		return 1;
	{
		/* Setup's designations: dynamic allocations, and a flag
		 * that isn't known. */
		xtce_dyn_mission *dm = NULL;

		check(ok(xtce_dyn_mission_read_opts(
				 docs, 1, readings,
				 XTCE_DYN_DYNAMIC_ALLOCATIONS, &dm, NULL),
			 NULL, "read with dynamic allocations")
		      && dm != NULL, "a dynamic mission");
		xtce_dyn_mission_free(dm);
		dm = NULL;
		r = xtce_dyn_mission_read_opts(docs, 1, readings, 2u, &dm,
					       NULL);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_FLAGS && dm == NULL,
		      "an unknown flag");
	}
	{
		/* --resolve-open values, known and not; a later one for an
		 * issue wins. */
		xtce_dyn_mission *rm = NULL;
		char *later = readings_with(readings, "overlap:runtime-error");

		check(later != NULL, "room for the later readings");
		if (later == NULL)
			return 1;
		check(ok(xtce_dyn_mission_read_resolved(
				 docs, 1, later, &rm, NULL),
			 NULL, "read resolved")
		      && rm != NULL, "a mission");
		free(later);
		xtce_dyn_mission_free(rm);
		rm = NULL;
		r = xtce_dyn_mission_read_resolved(docs, 1, "overlap:maybe",
						   &rm, &why);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_RESOLVE && rm == NULL
		      && read_error_says(why, "no resolution"),
		      "an unknown resolution");
	}
	{
		/* A leap-seconds.list: the published one reads; one whose
		 * hash doesn't match is refused, saying why. */
		static const char damaged[] = "#$\t1\n#@\t2\n"
					      "2272060800\t10\n"
					      "#h\t0 0 0 0 0\n";
		xtce_dyn_mission *lm = NULL;

		check(ok(xtce_dyn_mission_read_leap(docs, 1, readings, 0, NULL,
						    &lm, NULL),
			 NULL, "read with the table built in")
		      && lm != NULL, "a mission");
		xtce_dyn_mission_free(lm);
		lm = NULL;
		r = xtce_dyn_mission_read_leap(docs, 1, readings, 0, damaged,
					       &lm, &why);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_LEAP && lm == NULL
		      && read_error_says(why, "hash doesn't match"),
		      "a damaged leap-seconds.list");
	}
	{
		/* A --match-implementation value is read, and one that
		 * isn't known is refused, saying why. */
		xtce_dyn_mission *mm = NULL;

		check(ok(xtce_dyn_mission_read_match(docs, 1, readings,
						     "container-size:yamcs", 0,
						     NULL, &mm, NULL),
			 NULL, "read matching Yamcs")
		      && mm != NULL, "a mission");
		xtce_dyn_mission_free(mm);
		mm = NULL;
		r = xtce_dyn_mission_read_match(docs, 1, readings,
						"container-size:spp",
						0, NULL, &mm, &why);
		check(r.status == XTCE_DYN_STATUS_ARGUMENT
		      && r.error == XTCE_DYN_ERROR_MATCH && mm == NULL
		      && read_error_says(why, "no implementation 'spp'"),
		      "an unknown implementation");
	}
	run_unlisted(docs, readings);
	run_issue();
	run_non_abstract_base();
	run_abstract_packing();
	run_string_escapes();
	run_readings_batch2(argv[1]);
	run_number_format();
	run_command_alarm_check();
	run_units();
	run_metadata();
	run_container_checks();
	run_included_assignments(docs, readings);
	run_name_scope();
	run_percent_change_baseline(argv[1]);
	run_setting_named_as_argument();
	run_range();
	run_raw_range();
	run_float_int_raw();
	run_not_yet_encoded_raw();
	run_raw_no_encoding();
	run_restriction_encode();
	run_check_encode();
	run_time_raw();
	free(doc);
	free(readings);
	check(!xtce_dyn_emit("x", 1), "no decoder runs to take bytes");
	set_algorithms(m);
	run_algorithms(m);
	run_vectors(m, argv[1]);
	run_values(m);
	run_copies(m);
	run_constants(m);
	run_invert_failures(m);
	run_given(argv[1]);
	run_raw_u128();
	run_raw_input_refused();
	run_derived_names(argv[1]);
	run_validity_withhold(argv[1]);
	run_two_rows(m);
	run_required(m);
	run_interface(m);
	run_commanding(argv[1]);
	run_set_on_failed(argv[1]);
	run_interlock_no_verifier(argv[1]);
	run_calibrator_this(argv[1]);
	if (failures != 0) {
		fprintf(stderr, "dyn_test: %d checks failed\n", failures);
		return 1;
	}
	printf("dyn_test: all checks hold\n");
	return 0;
}
