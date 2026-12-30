/* Finds the frames of the demo mission's streams, as tests/stream_check.sh
 * asks: each line of the file it is given is a stream's name and the next
 * bytes of that stream in hex, and it prints `<stream>:` then the frames
 * those bytes complete, in hex, or ` -`.  Each stream keeps its state from
 * line to line.  Compiled as C and as C++; the Rust and Python versions of
 * this tool print identical output.
 *
 * Usage: stream_tool STREAMS */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DEMO_HOOKS /* this file defines the hooks of the demo mission */
#include "mission/demo.h"

static demo_DownlinkStream downlink;
static demo_UplinkStream uplink;
static demo_DeepStream deep;
static demo_BeaconStream beacon;
static demo_RelayStream relay;
static demo_ScrambledStream scrambled;
static demo_ClearStream clear;
static demo_NestedStream nested;
static demo_VeiledStream veiled;
static demo_UnveiledStream unveiled;

/** XORs each byte with a key, giving out each run of the bytes it
 * makes: what each XOR stream decoder of the demo does.
 *
 * @param k        The key.
 * @param data     The bytes.
 * @param len      How many there are.
 * @param out      Called with each run of the bytes it makes, in order.
 * @param out_ctx  What `out` is given as its first argument. */
static void xor_pieces(uint8_t k, const uint8_t* data, size_t len,
	void (*out)(void*, const uint8_t*, size_t), void* out_ctx) {
	uint8_t buf[64];
	while (len) {
		size_t n = len < sizeof buf ? len : sizeof buf, i;
		for (i = 0; i < n; ++i) buf[i] = (uint8_t)(data[i] ^ k);
		out(out_ctx, buf, n);
		data += n;
		len -= n;
	}
}

/** The demo's Descramble: XORs each byte with 0x55.
 *
 * @param ctx      Unused.
 * @param data     The bytes to descramble.
 * @param len      How many there are.
 * @param out      Called with each run of descrambled bytes, in order.
 * @param out_ctx  What `out` is given as its first argument.
 * @return         True: it can always descramble. */
static bool descramble(void* ctx, const uint8_t* data, size_t len,
		       void (*out)(void*, const uint8_t*, size_t),
		       void* out_ctx) {
	(void)ctx;
	xor_pieces(0x55, data, len, out, out_ctx);
	return true;
}

/** The demo's Invert: the bit's complement, as AutoInvert does without it.
 *
 * @param bit  The bit.
 * @param out  Where its complement goes.
 * @return     True: it always answers. */
static bool invert(uint8_t bit, uint8_t* out) {
	*out = (uint8_t)(bit ^ 1);
	return true;
}

/** Reads a Constant's text as a whole number.
 *
 * @param text  The Constant's text, not terminated.
 * @param len   Its length.
 * @return      Its value. */
static unsigned constant(const char* text, size_t len) {
	unsigned v = 0;
	size_t i;
	for (i = 0; i < len; ++i)
		v = v * 10 + (unsigned)(text[i] - '0');
	return v;
}

/** The demo's Unveil: XORs each byte with the Constant mask it is given.
 *
 * @param in       The Constants: the mask.
 * @param ctx      Unused.
 * @param data     The bytes to unveil.
 * @param len      How many there are.
 * @param out      Called with each run of unveiled bytes, in order.
 * @param out_ctx  What `out` is given as its first argument.
 * @return         True: it can always unveil. */
static bool unveil(const demo_veiled_decode_inputs* in, void* ctx,
	const uint8_t* data, size_t len,
	void (*out)(void*, const uint8_t*, size_t), void* out_ctx) {
	(void)ctx;
	xor_pieces((uint8_t)constant(in->mask, in->mask_len), data, len, out,
		out_ctx);
	return true;
}

/** The demo's Turn: the bit XOR the Constant ones it is given, 1.
 *
 * @param in   The Constants: ones.
 * @param bit  The bit.
 * @param out  Where what the bit is once inverted goes.
 * @return     True: it always answers. */
static bool turn(const demo_unveiled_invert_inputs* in, uint8_t bit,
		 uint8_t* out) {
	*out = (uint8_t)(bit ^ constant(in->ones, in->ones_len));
	return true;
}

static uint8_t input[65536];
static int frames;

/** Prints a frame a stream found, in hex after a space, and counts it.
 *
 * @param ctx    Unused.
 * @param frame  The frame's bytes.
 * @param len    How many there are. */
static void take(void* ctx, const uint8_t* frame, size_t len) {
	size_t i;
	(void)ctx;
	printf(" ");
	for (i = 0; i < len; ++i) printf("%02x", frame[i]);
	++frames;
}

/** Pushes the bytes of each line of a file into the stream it names,
 * printing the frames they complete.
 *
 * @param argc  The number of arguments, 2.
 * @param argv  The arguments: the streams file's path.
 * @return      0; 1 if the file can't be opened, names an unknown
 *              stream, or a stream fails; 2 for a usage error. */
int main(int argc, char** argv) {
	static char line[1 << 18];
	FILE* in;
	if (argc != 2) {
		fprintf(stderr, "usage: stream_tool STREAMS\n");
		return 2;
	}
	in = fopen(argv[1], "r");
	if (!in) {
		perror(argv[1]);
		return 1;
	}
	demo_DownlinkStream_init(&downlink);
	demo_UplinkStream_init(&uplink);
	demo_DeepStream_init(&deep);
	demo_BeaconStream_init(&beacon);
	demo_RelayStream_init(&relay);
	demo_ScrambledStream_init(&scrambled, descramble, NULL);
	demo_ClearStream_init(&clear, descramble, NULL, invert);
	demo_NestedStream_init(&nested, descramble, NULL, invert);
	demo_VeiledStream_init(&veiled, unveil, NULL);
	demo_UnveiledStream_init(&unveiled, unveil, NULL, turn);
	while (fgets(line, sizeof line, in)) {
		static char name[16], hex[sizeof line];
		size_t n = 0, i;
		xtce_pk_error err;
		int rc;
		char* hash = strchr(line, '#');
		if (hash) *hash = 0;
		if (sscanf(line, "%15s %s", name, hex) != 2) continue;
		for (i = 0; hex[i] && hex[i + 1] && n < sizeof input; i += 2) {
			char byte[3] = {hex[i], hex[i + 1], 0};
			input[n++] = (uint8_t)strtoul(byte, NULL, 16);
		}
		printf("%s:", name);
		frames = 0;
		if (strcmp(name, "downlink") == 0) {
			rc = demo_DownlinkStream_push(&downlink, input, n,
						      take, NULL, &err);
		} else if (strcmp(name, "uplink") == 0) {
			rc = demo_UplinkStream_push(&uplink, input, n, take,
						    NULL, &err);
		} else if (strcmp(name, "deep") == 0) {
			rc = demo_DeepStream_push(&deep, input, n, take, NULL,
						  &err);
		} else if (strcmp(name, "beacon") == 0) {
			rc = demo_BeaconStream_push(&beacon, input, n, take,
						    NULL, &err);
		} else if (strcmp(name, "relay") == 0) {
			rc = demo_RelayStream_push(&relay, input, n, take,
						   NULL, &err);
		} else if (strcmp(name, "scrambled") == 0) {
			rc = demo_ScrambledStream_push(&scrambled, input, n,
						       take, NULL, &err);
		} else if (strcmp(name, "clear") == 0) {
			rc = demo_ClearStream_push(&clear, input, n, take,
						   NULL, &err);
		} else if (strcmp(name, "nested") == 0) {
			rc = demo_NestedStream_push(&nested, input, n, take,
						    NULL, &err);
		} else if (strcmp(name, "veiled") == 0) {
			rc = demo_VeiledStream_push(&veiled, input, n, take,
						    NULL, &err);
		} else if (strcmp(name, "unveiled") == 0) {
			rc = demo_UnveiledStream_push(&unveiled, input, n,
						      take, NULL, &err);
		} else {
			fprintf(stderr, "unknown stream %s\n", name);
			return 1;
		}
		if (rc != XTCE_PK_OK) {
			char msg[512];
			xtce_pk_error_message(&err, msg, sizeof msg);
			fprintf(stderr, "%s: %s\n", name, msg);
			return 1;
		}
		if (!frames) printf(" -");
		printf("\n");
	}
	fclose(in);
	return 0;
}
