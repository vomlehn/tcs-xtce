/* Decodes and re-encodes the packet vectors in tests/mission/vectors.txt.
 *
 * For each vector prints `<description of the decoded packet> | <hex of the
 * re-encoded packet>`, with `error:<kind>` in place of either on failure.  The
 * Rust and Python versions of this tool print identical output.  The Makefile
 * builds this file both as C and as C++.
 *
 * Usage: packet_tool VECTORS
 */
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DEMO_HOOKS
#include "mission/demo.h"

/* No fused multiply-adds in the transforms here either, so that they round
 * as the Rust and Python ones do, as the generated header says. */
#if defined(__clang__)
#pragma clang fp contract(off)
#elif defined(__GNUC__)
#pragma GCC optimize("fp-contract=off")
#endif

#ifdef TCSXTCE_COUNT_ALLOCATIONS
/* The allocations made through the C library's allocators, which the
 * linker's --wrap option (given by cpp/Makefile to the C build) sends
 * through the wrappers here: libtcsxtce's, being Rust's, among them. */
static size_t allocations;

/** The C library's malloc, which the linker names so.
 *
 * @param n  The bytes wanted.
 * @return   The memory, or NULL. */
void* __real_malloc(size_t n);
/** The C library's calloc.
 *
 * @param n     The elements wanted.
 * @param size  The bytes of each.
 * @return      The memory, or NULL. */
void* __real_calloc(size_t n, size_t size);
/** The C library's realloc.
 *
 * @param p  The memory to resize, or NULL.
 * @param n  The bytes wanted.
 * @return   The memory, or NULL. */
void* __real_realloc(void* p, size_t n);
/** The C library's posix_memalign.
 *
 * @param p      Filled in with the memory.
 * @param align  The alignment wanted.
 * @param n      The bytes wanted.
 * @return       0, or an error number. */
int __real_posix_memalign(void** p, size_t align, size_t n);
/** The C library's aligned_alloc.
 *
 * @param align  The alignment wanted.
 * @param n      The bytes wanted.
 * @return       The memory, or NULL. */
void* __real_aligned_alloc(size_t align, size_t n);

/** Counts an allocation and makes it as malloc does.
 *
 * @param n  The bytes wanted.
 * @return   The memory, or NULL. */
void* __wrap_malloc(size_t n) {
	++allocations;
	return __real_malloc(n);
}

/** Counts an allocation and makes it as calloc does.
 *
 * @param n     The elements wanted.
 * @param size  The bytes of each.
 * @return      The memory, zeroed, or NULL. */
void* __wrap_calloc(size_t n, size_t size) {
	++allocations;
	return __real_calloc(n, size);
}

/** Counts an allocation and makes it as realloc does.
 *
 * @param p  The memory to resize, or NULL.
 * @param n  The bytes wanted.
 * @return   The memory, or NULL. */
void* __wrap_realloc(void* p, size_t n) {
	++allocations;
	return __real_realloc(p, n);
}

/** Counts an allocation and makes it as posix_memalign does.
 *
 * @param p      Filled in with the memory.
 * @param align  The alignment wanted.
 * @param n      The bytes wanted.
 * @return       0, or an error number. */
int __wrap_posix_memalign(void** p, size_t align, size_t n) {
	++allocations;
	return __real_posix_memalign(p, align, n);
}

/** Counts an allocation and makes it as aligned_alloc does.
 *
 * @param align  The alignment wanted.
 * @param n      The bytes wanted.
 * @return       The memory, or NULL. */
void* __wrap_aligned_alloc(size_t align, size_t n) {
	++allocations;
	return __real_aligned_alloc(align, n);
}
#define ALLOCATIONS() allocations
#else
#define ALLOCATIONS() ((size_t)0)
#endif

/** Exits with status 1 if anything was allocated since `before`.
 *
 * @param before  ALLOCATIONS() before.
 * @param what    What was being done, for the message. */
static void no_allocation(size_t before, const char* what) {
	if (ALLOCATIONS() != before) {
		fprintf(stderr, "%s a packet allocated heap memory\n", what);
		exit(1);
	}
}

/* Buffers for the largest packet and description, allocated once. */
static uint8_t input[4096];
/* Room for any packet, a transformed one's work space included. */
static uint8_t output[demo_CCSDSPacketKind_MAX_BYTES >
				      demo_CCSDSCommandKind_MAX_BYTES
			      ? demo_CCSDSPacketKind_MAX_BYTES
			      : demo_CCSDSCommandKind_MAX_BYTES];
static char text[8192];

/* The demo mission's custom algorithms, the same in every version of this
 * tool. */

/** The IsEven criterion: whether HkA is even.
 *
 * @param in   The inputs.
 * @param out  Receives whether it is.
 * @return     True: it can always say. */
static bool is_even(const demo_is_even_inputs* in, bool* out) {
	*out = in->hk_a % 2 == 0;
	return true;
}

/** Reads a Constant's text as a number.
 *
 * @param s  The text, not NUL-terminated.
 * @param n  Its bytes.
 * @return   The number, or NaN if the text is no number or too long. */
static double constant(const char* s, size_t n) {
	char buf[64];
	char* end;
	double x;
	if (n >= sizeof buf) return NAN;
	memcpy(buf, s, n);
	buf[n] = 0;
	x = strtod(buf, &end);
	/* All of the text must be the number: 10O is no number. */
	return n > 0 && *end == 0 && !isspace((unsigned char)buf[0]) ? x
								      : NAN;
}

/** The MinMax algorithm: the smallest and largest of its inputs.
 *
 * @param in   The inputs: HkA, HkC and the Constant ten.
 * @param out  Filled in with the smallest, then the largest.
 * @return     True: it always succeeds. */
static bool min_max(const demo_min_max_inputs* in, double* out) {
	double v[3];
	size_t i;
	v[0] = in->hk_a;
	v[1] = in->hk_c;
	v[2] = constant(in->ten, in->ten_len);
	out[0] = HUGE_VAL;
	out[1] = -HUGE_VAL;
	for (i = 0; i < 3; ++i) {
		if (v[i] < out[0]) out[0] = v[i];
		if (v[i] > out[1]) out[1] = v[i];
	}
	return true;
}

/** The Bands alarm: HkA's level, in bands of 50.
 *
 * @param in   The inputs.
 * @param out  Receives the level.
 * @return     True: it can always give one. */
static bool bands(const demo_bands_inputs* in, uint8_t* out) {
	*out = (uint8_t)(in->a / 50);
	return true;
}

/** The Total algorithm: the sum of its inputs, b as 1000 when it is
 * absent, the answer as the length of its text and the code as its bytes'
 * sum.
 *
 * @param in   The inputs.
 * @param out  Where the sum goes.
 * @return     Whether the Constant two is a number, which it is. */
static bool total(const demo_total_inputs* in, double* out) {
	double two = constant(in->two, in->two_len);
	double sum;
	size_t i;
	if (isnan(two)) return false;
	sum = in->a + (in->has_b ? in->b : 1000) + in->probe->id_
	      + in->probe->gain0 + in->probe->gain1 + (double)in->answer_len
	      + two;
	for (i = 0; i < in->items_len; ++i) sum += in->items[i];
	for (i = 0; i < in->code_len; ++i) sum += in->code[i];
	*out = sum;
	return true;
}

/** The Twice checksum algorithm: twice the sum of the bytes checked.
 *
 * @param data   The packet.
 * @param start  The first bit checked; only whole bytes count.
 * @param end    The bit after the last one checked.
 * @param out    Receives twice the sum of the bytes from start / 8 to
 *               end / 8.
 * @return       True: it can always compute it. */
static bool twice(const uint8_t* data, size_t start, size_t end,
		  uint64_t* out) {
	uint64_t sum = 0;
	size_t i;
	for (i = start / 8; i < end / 8; ++i) sum += data[i];
	*out = 2 * sum;
	return true;
}

/* The demo's transforms: Expand doubles every byte, Shrink takes every
 * other one (and gives nothing when a pair differs); Mask and Unmask are XOR
 * 0x5A. */

/** The Expand transform: doubles every byte.
 *
 * @param in   The bytes to transform.
 * @param n    How many there are.
 * @param out  Where the result goes.
 * @param cap  How many bytes `out` holds.
 * @return     The result's length, 2 * n; more than `cap`, writing
 *             nothing, if it doesn't fit. */
static size_t expand(const uint8_t* in, size_t n, uint8_t* out, size_t cap) {
	size_t i;
	if (2 * n > cap) return 2 * n; /* the room it needs */
	for (i = 0; i < n; ++i) out[2 * i] = out[2 * i + 1] = in[i];
	return 2 * n;
}

/** The Shrink transform, Expand's inverse: takes every other byte.
 *
 * @param in        The bytes to transform.
 * @param n         How many there are; all are used.
 * @param consumed  Filled in with how many bytes of `in` were used.
 * @param out       Where the result goes.
 * @param cap       How many bytes `out` holds.
 * @return          The result's length, n / 2; more than `cap`, writing
 *                  nothing, if it doesn't fit; XTCE_PK_NO_TRANSFORM if `n`
 *                  is odd or a pair of bytes differs. */
static size_t shrink(const uint8_t* in, size_t n, size_t* consumed,
		     uint8_t* out, size_t cap) {
	size_t i;
	if (n % 2) return XTCE_PK_NO_TRANSFORM;
	for (i = 0; i < n / 2; ++i)
		if (in[2 * i] != in[2 * i + 1]) return XTCE_PK_NO_TRANSFORM;
	*consumed = n;
	if (n / 2 > cap) return n / 2; /* the room it needs */
	for (i = 0; i < n / 2; ++i) out[i] = in[2 * i];
	return n / 2;
}

/** The Mask transform: XORs every byte with 0x5A.
 *
 * @param in   The bytes to transform.
 * @param n    How many there are.
 * @param out  Where the result goes.
 * @param cap  How many bytes `out` holds.
 * @return     The result's length, `n`; more than `cap`, writing nothing,
 *             if it doesn't fit. */
static size_t mask(const uint8_t* in, size_t n, uint8_t* out, size_t cap) {
	size_t i;
	if (n > cap) return n;
	for (i = 0; i < n; ++i) out[i] = (uint8_t)(in[i] ^ 0x5A);
	return n;
}

static size_t unmask(const uint8_t* in, size_t n, size_t* consumed,
		     uint8_t* out, size_t cap) {
	*consumed = n;
	return mask(in, n, out, cap);
}

/* Stuff and Unstuff frame bytes with their length; MsFrom and MsTo are
 * milliseconds in four bytes, VarFrom and VarTo milliseconds in a
 * varint. */

/** The Stuff transform: prefixes the bytes with their length in a byte.
 *
 * @param in   The bytes to transform.
 * @param n    How many there are, at most 255.
 * @param out  Where the result goes.
 * @param cap  How many bytes `out` holds.
 * @return     The result's length, n + 1; more than `cap`, writing
 *             nothing, if it doesn't fit; XTCE_PK_NO_TRANSFORM if `n` is
 *             more than 255. */
static size_t stuff(const uint8_t* in, size_t n, uint8_t* out, size_t cap) {
	if (n > 255) return XTCE_PK_NO_TRANSFORM;
	if (n + 1 > cap) return n + 1; /* the room it needs */
	out[0] = (uint8_t)n;
	memcpy(out + 1, in, n);
	return n + 1;
}

/** The Unstuff transform, Stuff's inverse: takes the bytes that a leading
 * length byte counts.
 *
 * @param in        The bytes to transform, starting with the length.
 * @param n         How many there are.
 * @param consumed  Filled in with how many bytes of `in` were used, the
 *                  length byte included.
 * @param out       Where the result goes.
 * @param cap       How many bytes `out` holds.
 * @return          The result's length; more than `cap`, writing nothing,
 *                  if it doesn't fit; XTCE_PK_NO_TRANSFORM if `in` is
 *                  shorter than the length says. */
static size_t unstuff(const uint8_t* in, size_t n, size_t* consumed,
		      uint8_t* out, size_t cap) {
	size_t k;
	if (!n || n <= in[0]) return XTCE_PK_NO_TRANSFORM;
	k = in[0];
	*consumed = k + 1;
	if (k > cap) return k; /* the room it needs */
	memcpy(out, in + 1, k);
	return k;
}

/** Converts seconds to whole milliseconds, rounding halves up.
 *
 * @param s  The seconds.
 * @param v  Filled in with the milliseconds.
 * @return   True, or false if they are outside 0 to 2^32 - 1. */
static bool ms(double s, uint32_t* v) {
	double x = floor(s * 1000.0 + 0.5);
	if (!(x >= 0.0 && x < 4294967296.0)) return false;
	*v = (uint32_t)x;
	return true;
}

/** The MsFrom time transform: milliseconds in four big-endian bytes.
 *
 * @param in        The bytes.
 * @param n         How many there are.
 * @param consumed  Filled in with how many were used, 4.
 * @param s         Filled in with the time in seconds.
 * @return          True, or false if there are fewer than four bytes. */
static bool ms_from(const uint8_t* in, size_t n, size_t* consumed,
		    double* s) {
	if (n < 4) return false;
	*consumed = 4;
	*s = (double)((uint32_t)in[0] << 24 | (uint32_t)in[1] << 16
		      | (uint32_t)in[2] << 8 | in[3]) / 1000.0;
	return true;
}

/** The MsTo time transform, MsFrom's inverse.
 *
 * @param s    The time in seconds.
 * @param out  Where the four bytes go.
 * @param cap  How many bytes `out` holds.
 * @return     4; more than `cap`, writing nothing, if they don't fit;
 *             XTCE_PK_NO_TRANSFORM if the milliseconds don't fit 32
 *             bits. */
static size_t ms_to(double s, uint8_t* out, size_t cap) {
	uint32_t v;
	if (!ms(s, &v)) return XTCE_PK_NO_TRANSFORM;
	if (cap < 4) return 4; /* the room it needs */
	out[0] = (uint8_t)(v >> 24);
	out[1] = (uint8_t)(v >> 16);
	out[2] = (uint8_t)(v >> 8);
	out[3] = (uint8_t)v;
	return 4;
}

/** The VarFrom time transform: milliseconds in a little-endian base-128
 * varint of up to five bytes.
 *
 * @param in        The bytes.
 * @param n         How many there are.
 * @param consumed  Filled in with how many the varint used.
 * @param s         Filled in with the time in seconds.
 * @return          True, or false if no varint ends within the first five
 *                  bytes or `n`. */
static bool var_from(const uint8_t* in, size_t n, size_t* consumed,
		     double* s) {
	uint64_t v = 0;
	size_t i;
	for (i = 0; i < n && i < 5; ++i) {
		v |= (uint64_t)(in[i] & 0x7F) << (7 * i);
		if (!(in[i] & 0x80)) {
			*consumed = i + 1;
			*s = (double)v / 1000.0;
			return true;
		}
	}
	return false;
}

/** The VarTo time transform, VarFrom's inverse.
 *
 * @param s    The time in seconds.
 * @param out  Where the varint goes.
 * @param cap  How many bytes `out` holds.
 * @return     The varint's length; more than `cap`, writing nothing, if it
 *             doesn't fit; XTCE_PK_NO_TRANSFORM if the milliseconds don't
 *             fit 32 bits. */
static size_t var_to(double s, uint8_t* out, size_t cap) {
	uint8_t buf[5];
	uint32_t v;
	size_t n = 0;
	if (!ms(s, &v)) return XTCE_PK_NO_TRANSFORM;
	while (v >= 0x80) {
		buf[n++] = (uint8_t)((v & 0x7F) | 0x80);
		v >>= 7;
	}
	buf[n++] = (uint8_t)v;
	if (n > cap) return n; /* the room it needs */
	memcpy(out, buf, n);
	return n;
}

static xtce_pk_alarm alarms[64];
static xtce_pk_alarm monitored[64];
static demo_AlarmMonitor mon;
static double now; /* the index of the vector */
static char other[8192];

/** Prints ` | alarms: field=level, ...` for a packet with alarms, and
 * ` | monitor: ...` when the monitor's levels are others.
 *
 * @param a            The packet's alarms.
 * @param n            How many there are; nothing is printed if none.
 * @param monitored_n  How many alarms the monitor gave, in `monitored`. */
static void print_alarms(const xtce_pk_alarm* a, size_t n,
			 size_t monitored_n) {
	if (!n) return;
	xtce_pk_describe_alarms(a, n, text, sizeof text);
	printf(" | alarms: %s", text);
	xtce_pk_describe_alarms(monitored, monitored_n, other, sizeof other);
	if (strcmp(text, other) != 0) printf(" | monitor: %s", other);
}

static xtce_pk_validity validity[64];

/** Prints ` | validity: field=valid, ...` for a packet with
 * ValidityConditions.
 *
 * @param n  How many fields there are, in `validity`; nothing is printed if
 *           none. */
static void print_validity(size_t n) {
	if (!n) return;
	xtce_pk_describe_validity(validity, n, text, sizeof text);
	printf(" | validity: %s", text);
}

static xtce_pk_output outputs[64];

/* Prints ` | derived: output=value, ...` for a packet that triggers
 * MathAlgorithms. */
static void print_outputs(size_t n) {
	if (!n) return;
	xtce_pk_describe_outputs(outputs, n, text, sizeof text);
	printf(" | derived: %s", text);
}

/* Set once a packet doesn't read back from its description. */
static bool unparsed;

/** Checks that a packet read back from its description, in `text`, has
 * the same description, now in `other`; prints both on standard error and
 * records the failure if not.
 *
 * @param code  What _parse returned.
 * @param e     The error _parse gave, if `code` isn't 0.
 * @param n     The length of the description of the packet read back. */
static void check_parse(int code, const xtce_pk_scan_error* e, size_t n) {
	static char why[512];
	if (code == 0 && n < sizeof other && strcmp(text, other) == 0) return;
	if (code) xtce_pk_scan_error_message(e, why, sizeof why);
	fprintf(stderr, "parse: %s\n  %s%s\n", text,
		code ? "" : "reads back as: ", code ? why : other);
	unparsed = true;
}

static void print_hex(const uint8_t* b, size_t n) {
	size_t i;
	for (i = 0; i < n; ++i) printf("%02x", b[i]);
}

/* Prints one result line; `decode`, `encode` and `describe` are the
 * generated functions for one packet type, `packet` a value of that type. */
#define RUN(type, len)                                                      \
	do {                                                                \
		type packet;                                                \
		static type again_;                                         \
		xtce_pk_scan_error scan_err;                                \
		xtce_pk_error err;                                          \
		size_t out_len;                                             \
		size_t n_monitored = 0;                                     \
		size_t n_alarms = 0, n_valid = 0, n_outputs = 0;            \
		size_t before = ALLOCATIONS();                              \
		int failed;                                                 \
		type##_init(&packet);                                       \
		failed = type##_decode(&packet, input, (len), &err);        \
		no_allocation(before, "decoding");                          \
		if (failed) {                                               \
			printf("error:%s | -\n",                            \
			       xtce_pk_error_kind(err.code));               \
			break;                                              \
		}                                                           \
		if (type##_describe(&packet, text, sizeof text) >=          \
		    sizeof text) {                                          \
			fprintf(stderr, "description too long\n");          \
			exit(1);                                            \
		}                                                           \
		no_allocation(before, "describing");                        \
		before = ALLOCATIONS();                                     \
		/* Parsed first: a call's arguments may be made in any      \
		 * order. */                                                \
		failed = type##_parse(&again_, text, strlen(text),          \
				      &scan_err);                           \
		check_parse(failed, &scan_err,                              \
			    type##_describe(&again_, other, sizeof other)); \
		no_allocation(before, "parsing");                           \
		printf("%s | ", text);                                      \
		before = ALLOCATIONS();                                     \
		failed = type##_encode(&packet, output, sizeof output,      \
				       &out_len, &err);                     \
		no_allocation(before, "encoding");                          \
		if (failed) {                                               \
			printf("error:%s", xtce_pk_error_kind(err.code));   \
		} else {                                                    \
			print_hex(output, out_len);                         \
		}                                                           \
		if (type##_monitor(&packet, &mon, now, monitored,           \
				   &n_monitored, &err)) {                   \
			fprintf(stderr, "monitoring failed: %s\n",          \
				xtce_pk_error_kind(err.code));              \
			exit(1);                                            \
		}                                                           \
		if (type##_alarms(&packet, alarms, &n_alarms, &err)         \
		    || type##_validity(&packet, validity, &n_valid, &err)   \
		    || type##_algorithms(&packet, outputs, &n_outputs,      \
					 &err)) {                           \
			fprintf(stderr, "judging failed: %s\n",             \
				xtce_pk_error_kind(err.code));              \
			exit(1);                                            \
		}                                                           \
		print_alarms(alarms, n_alarms, n_monitored);                \
		print_validity(n_valid);                                    \
		print_outputs(n_outputs);                                   \
		printf("\n");                                               \
	} while (0)

/** Decodes, describes and re-encodes each vector in a file, printing a
 * line for each.
 *
 * @param argc  The number of arguments, 2.
 * @param argv  The arguments: the vectors file's path.
 * @return      0; 1 if the file can't be opened or a vector's kind is
 *              unknown; 2 for a usage error.  A description too long for
 *              its buffer exits with status 1. */
int main(int argc, char** argv) {
	FILE* in;
	static char line[16384];
	if (argc != 2) {
		fprintf(stderr, "usage: packet_tool VECTORS\n");
		return 2;
	}
	in = fopen(argv[1], "r");
	if (!in) {
		perror(argv[1]);
		return 1;
	}
	demo_AlarmMonitor_init(&mon);
	demo_hook_is_even = is_even;
	demo_hook_min_max = min_max;
	demo_hook_bands = bands;
	demo_hook_total = total;
	demo_hook_twice = twice;
	demo_hook_expand = expand;
	demo_hook_shrink = shrink;
	demo_hook_mask = mask;
	demo_hook_unmask = unmask;
	demo_hook_stuff = stuff;
	demo_hook_unstuff = unstuff;
	demo_hook_ms_from = ms_from;
	demo_hook_ms_to = ms_to;
	demo_hook_var_from = var_from;
	demo_hook_var_to = var_to;
	while (fgets(line, sizeof line, in)) {
		char kind[16], hex[sizeof line];
		size_t n = 0, i;
		static unsigned index;
		char* hash = strchr(line, '#');
		if (hash) *hash = 0;
		if (sscanf(line, "%15s %s", kind, hex) != 2) continue;
		now = index++;
		for (i = 0; hex[i] && hex[i + 1] && n < sizeof input; i += 2) {
			char byte[3] = {hex[i], hex[i + 1], 0};
			input[n++] = (uint8_t)strtoul(byte, NULL, 16);
		}
		if (strcmp(kind, "tm") == 0) {
			RUN(demo_CCSDSPacketKind, n);
		} else if (strcmp(kind, "tc") == 0) {
			RUN(demo_CCSDSCommandKind, n);
		} else if (strcmp(kind, "hk") == 0) {
			RUN(demo_Housekeeping, n);
		} else {
			fprintf(stderr, "unknown vector kind %s\n", kind);
			return 1;
		}
	}
	fclose(in);
	return unparsed ? 1 : 0;
}
