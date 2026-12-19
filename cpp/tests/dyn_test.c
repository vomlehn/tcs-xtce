/* Tests the C interface to the run-time codec on the demo mission: every
 * vector of tests/mission/vectors.txt unpacks, and packs again to the
 * bytes the generated codecs give, with the demo's custom algorithms
 * supplied as C functions; and lookups, values, alarms and a stream work
 * as the Rust tests find them.
 *
 * Usage: dyn_test MISSION_DIR */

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

/** Whether the first input is even.
 *
 * @param ctx  Unused.
 * @param v    The inputs.
 * @param n    How many.
 * @return     Whether it is. */
static bool is_even(void *ctx, const double *v, size_t n)
{
        (void)ctx;
        (void)n;
        return (long long)v[0] % 2 == 0;
}

/** The least and greatest inputs.
 *
 * @param ctx  Unused.
 * @param v    The inputs.
 * @param n    How many.
 * @param out  Where the two go.
 * @param m    The room there.
 * @return     True. */
static bool min_max(void *ctx, const double *v, size_t n, double *out,
                    size_t m)
{
        size_t i;

        (void)ctx;
        (void)m;
        out[0] = v[0];
        out[1] = v[0];
        for (i = 1; i < n; i++) {
                out[0] = v[i] < out[0] ? v[i] : out[0];
                out[1] = v[i] > out[1] ? v[i] : out[1];
        }
        return true;
}

/** The first input's alarm level, in bands of 50.
 *
 * @param ctx  Unused.
 * @param v    The inputs.
 * @param n    How many.
 * @return     The level. */
static uint8_t bands(void *ctx, const double *v, size_t n)
{
        (void)ctx;
        (void)n;
        return (uint8_t)(v[0] / 50.0);
}

/** Twice the sum of the bytes covered.
 *
 * @param ctx    Unused.
 * @param d      The data.
 * @param len    Its bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @return       The checksum. */
static uint64_t twice(void *ctx, const uint8_t *d, size_t len, size_t start,
                      size_t end)
{
        uint64_t s = 0;
        size_t i;

        (void)ctx;
        (void)len;
        for (i = start / 8; i < end / 8; i++)
                s += d[i];
        return 2 * s;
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

/** XORs each byte with 0x55, giving the codec what it decodes in
 * pieces.
 *
 * @param ctx  Unused.
 * @param b    The bytes.
 * @param n    How many. */
static void descramble(void *ctx, const uint8_t *b, size_t n)
{
        uint8_t buf[64];
        size_t i, k;

        (void)ctx;
        for (i = 0; i < n; i += k) {
                for (k = 0; k < sizeof buf && i + k < n; k++)
                        buf[k] = b[i + k] ^ 0x55;
                check(xtce_dyn_emit(buf, k), "a decoder is running");
        }
}

/** Flips a bit.
 *
 * @param ctx  Unused.
 * @param bit  The bit.
 * @return     The other bit. */
static uint8_t invert(void *ctx, uint8_t bit)
{
        (void)ctx;
        return bit ^ 1;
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

        ok(xtce_dyn_set_criterion(m, "/Demo/IsEven", is_even, NULL, free_ctx,
                                  NULL, 0, NULL), m, "IsEven");
        ok(xtce_dyn_set_outputs(m, "/Demo/MinMax", min_max, NULL, NULL,
                                NULL, 0, NULL), m, "MinMax");
        ok(xtce_dyn_set_alarm(m, "/Demo/Bands", bands, NULL, NULL,
                              NULL, 0, NULL), m, "Bands");
        ok(xtce_dyn_set_checksum(m, "/Demo/Twice", twice, NULL, NULL,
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
 * @param docs  The demo mission's document. */
static void run_unlisted(xtce_bytes_ref *docs)
{
        static const char *hex =
                "0904c02a001c0064ff9c02102616c70686100000affec34f2800ffff"
                "00010f0007fff9";
        static const char *flags[2] = { "", "unlisted-enum:accept" };
        unsigned char data[64];
        size_t n = unhex(hex, data, sizeof data);
        int i;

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
}

/** Reads a mission with a mistake in it, a container holding a parameter
 * that doesn't exist, which is refused as one, saying where the container
 * is. */
static void run_mistake(void)
{
        static const char doc[] =
                "<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20180204\""
                " name=\"Sat\">\n"
                "<TelemetryMetaData><ContainerSet>\n"
                "  <SequenceContainer name=\"P\"><EntryList>\n"
                "  <ParameterRefEntry parameterRef=\"Nope\"/></EntryList>\n"
                "  </SequenceContainer>\n"
                "</ContainerSet></TelemetryMetaData></SpaceSystem>\n";
        xtce_bytes_ref docs[1];
        xtce_dyn_mission *m = NULL;
        xtce_parse_error why;
        xtce_dyn_result r;

        docs[0] = XTCE_REF(doc, sizeof doc - 1);
        r = xtce_dyn_mission_read(docs, 1, &m, &why);
        check(r.error == XTCE_DYN_ERROR_MODEL_INVALID && m == NULL,
              "a mistake is refused as one");
        check(strstr(why.message, "document 1: 3:3: unresolved parameter")
              != NULL, "the mistake says where its container is");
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
        d.kind = XTCE_DYN_KIND_ENUM;
        d.i = 99;
        r = xtce_dyn_store_set(m, store, mode, &d);
        xtce_dyn_describe(&r, m, path, sizeof path);
        check(r.status == XTCE_DYN_STATUS_SET
              && strcmp(path, "the value is out of range") == 0,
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
        ok(xtce_dyn_stream(m, "/Demo/Downlink", &dl, NULL, 0, NULL), m,
           "Downlink");
        /* The stream keeps the mission while it lives. */
        xtce_dyn_store_free(store);
        xtce_dyn_scratch_free(scratch);
        xtce_dyn_mission_free(m);
        for (int i = 0; i < 3; i++)
                xtce_dyn_deframer_push(dl, frame, sizeof frame, count_frame,
                                       &frames);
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
 * @param ctx      The named_text.
 * @param name     The output's name, without a NUL.
 * @param len      Its bytes.
 * @param present  Whether it has a value.
 * @param value    The value. */
static void keep_named_output(void *ctx, const char *name, size_t len,
                              bool present, double value)
{
        add_named(ctx, name, len, present ? value : -1.0);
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
        xtce_bytes_ref docs[1];
        xtce_dyn_mission *m = NULL;
        xtce_dyn_scratch *scratch = NULL;
        xtce_dyn_node p, got;
        struct named_text outputs = {{0}, 0}, valid = {{0}, 0};

        snprintf(path, sizeof path, "%s/derived-names.xtce", dir);
        doc = slurp(path, &len);
        check(doc != NULL, path);
        if (doc == NULL)
                return;
        docs[0] = XTCE_REF(doc, len);
        if (ok(xtce_dyn_mission_read(docs, 1, &m, NULL), NULL,
               "read derived-names.xtce")) {
                ok(xtce_dyn_scratch_new(m, &scratch), m, "a scratch");
                ok(xtce_dyn_container(m, xtce_dyn_top(m), "/Sat/P", &p, NULL,
                                      0, NULL),
                   m, "P");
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
        xtce_bytes_ref docs[1];
        xtce_dyn_mission *m = NULL;
        xtce_parse_error why;
        xtce_dyn_result r;

        if (argc != 2) {
                fprintf(stderr, "usage: dyn_test MISSION_DIR\n");
                return 2;
        }
        snprintf(path, sizeof path, "%s/demo.xtce", argv[1]);
        doc = slurp(path, &len);
        check(doc != NULL, path);
        if (doc == NULL)
                return 1;
        docs[0] = XTCE_REF(doc, len);
        if (!ok(xtce_dyn_mission_read(docs, 1, &m, NULL), NULL, "read"))
                return 1;
        {
                /* Setup's designations: dynamic allocations, and a flag
                 * that isn't known. */
                xtce_dyn_mission *dm = NULL;

                check(ok(xtce_dyn_mission_read_opts(
                                 docs, 1, NULL, XTCE_DYN_DYNAMIC_ALLOCATIONS,
                                 &dm, NULL),
                         NULL, "read with dynamic allocations")
                      && dm != NULL, "a dynamic mission");
                xtce_dyn_mission_free(dm);
                dm = NULL;
                r = xtce_dyn_mission_read_opts(docs, 1, NULL, 2u, &dm, NULL);
                check(r.status == XTCE_DYN_STATUS_ARGUMENT
                      && r.error == XTCE_DYN_ERROR_FLAGS && dm == NULL,
                      "an unknown flag");
        }
        {
                /* --resolve-open values, known and not. */
                xtce_dyn_mission *rm = NULL;

                check(ok(xtce_dyn_mission_read_resolved(
                                 docs, 1, "overlap:refuse", &rm, NULL),
                         NULL, "read resolved")
                      && rm != NULL, "a mission");
                xtce_dyn_mission_free(rm);
                rm = NULL;
                r = xtce_dyn_mission_read_resolved(docs, 1, "overlap:maybe",
                                                   &rm, &why);
                check(r.status == XTCE_DYN_STATUS_ARGUMENT
                      && r.error == XTCE_DYN_ERROR_RESOLVE && rm == NULL
                      && strstr(why.message, "no resolution") != NULL,
                      "an unknown resolution");
        }
        run_unlisted(docs);
        run_mistake();
        free(doc);
        check(!xtce_dyn_emit("x", 1), "no decoder runs to take bytes");
        set_algorithms(m);
        run_algorithms(m);
        run_vectors(m, argv[1]);
        run_values(m);
        run_copies(m);
        run_two_rows(m);
        run_required(m);
        run_interface(m);
        run_derived_names(argv[1]);
        if (failures != 0) {
                fprintf(stderr, "dyn_test: %d checks failed\n", failures);
                return 1;
        }
        printf("dyn_test: all checks hold\n");
        return 0;
}
