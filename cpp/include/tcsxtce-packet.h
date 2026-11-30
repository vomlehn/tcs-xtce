/* Runtime for packet codecs generated from a mission's XTCE document.
 *
 * tcs-xtce (python/tcs_xtce/compiler) turns the containers and
 * meta-commands of a mission database into C structs and functions.  The
 * generated code reads packets with an xtce_pk_reader and writes them with
 * an xtce_pk_writer into a buffer the caller owns; this header provides
 * those and the integer, float, string and calibration helpers they call.
 * It mirrors tcsxtce::packet in Rust and tcsxtce.packet in Python.
 *
 * The header needs only tcsxtce-bnum.h, beside it, and the C standard library
 * (link with -lm), and compiles both as C11 and as C++.  Nothing is
 * allocated: callers preallocate buffers, typically of the generated
 * *_MAX_BYTES size, and reuse them for every packet.
 *
 * Every fallible function returns 0 (XTCE_PK_OK) on success or an error code,
 * and fills in the xtce_pk_error it was given (which may be NULL).
 *
 * Giving the same values as Rust and Python means rounding each product
 * before it is added to: a fused multiply-add, which C compilers may make
 * of a * b + c on a processor that has one, rounds once and can give a
 * different value.  So the header turns that contraction off for its own
 * code, with GCC's and clang's pragmas, and puts it back as it was at its
 * end; generated headers do the same.  Clang ignores its pragma when
 * -ffp-contract=fast is given, so don't build code that includes this
 * header with that option.
 */
#ifndef TCSXTCE_PACKET_H
#define TCSXTCE_PACKET_H

#include <float.h>
#include <math.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "tcsxtce-bnum.h"

/* No fused multiply-adds in this header's code: see the top. */
#if defined(__clang__)
#pragma float_control(push)
#pragma clang fp contract(off)
#elif defined(__GNUC__)
#pragma GCC push_options
#pragma GCC optimize("fp-contract=off")
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* Why a packet could not be decoded or encoded.  The kind names returned by
 * xtce_pk_error_kind() are the same in every runtime, except NoSpace, which
 * only the C runtime has (the output buffer is smaller than the packet). */
enum {
        XTCE_PK_OK = 0,
        XTCE_PK_TRUNCATED,
        XTCE_PK_BAD_POSITION,
        XTCE_PK_NO_MATCH,
        XTCE_PK_MISMATCH,
        XTCE_PK_OUT_OF_RANGE,
        XTCE_PK_INVALID_STRING,
        XTCE_PK_TOO_LONG,
        XTCE_PK_CALIBRATION,
        XTCE_PK_NOT_INVERTIBLE,
        XTCE_PK_MISSING,
        XTCE_PK_BAD_SIZE,
        XTCE_PK_BAD_LENGTH,
        XTCE_PK_INVALID_VALUE,
        XTCE_PK_BAD_CHECKSUM,
        XTCE_PK_NO_ALGORITHM,
        XTCE_PK_UNUSED,
        XTCE_PK_NO_SPACE,
};

/* `field` names the field or container involved and `detail` holds the
 * criterion of a Mismatch; both point at string constants. */
typedef struct xtce_pk_error {
        int code;
        const char* field;
        const char* detail;
} xtce_pk_error;

/** Names an error code as every runtime names it.
 *
 * @param code  An XTCE_PK_* error code.
 * @return      The kind's name, such as "Truncated", a string constant;
 *              "Unknown" if `code` is not an error code. */
static inline const char* xtce_pk_error_kind(int code) {
        static const char* const kinds[] = {
                "Ok",          "Truncated",     "BadPosition",   "NoMatch",
                "Mismatch",    "OutOfRange",    "InvalidString", "TooLong",
                "Calibration", "NotInvertible", "Missing",       "BadSize",
                "BadLength",   "InvalidValue",  "BadChecksum",   "NoAlgorithm",
                "Unused",      "NoSpace"};
        return code >= 0 && code <= XTCE_PK_NO_SPACE ? kinds[code] : "Unknown";
}

/** Writes an error's message into a buffer, as snprintf does.
 *
 * @param e    The error to describe.
 * @param buf  Where to write the message, NUL-terminated.
 * @param cap  The size of `buf` in bytes.
 * @return     The message's length, as snprintf returns it: more than
 *             `cap` - 1 if it was cut short. */
static inline int xtce_pk_error_message(const xtce_pk_error* e, char* buf,
                                        size_t cap) {
        const char* f = e->field ? e->field : "";
        switch (e->code) {
                case XTCE_PK_OK:
                        return snprintf(buf, cap, "no error");
                case XTCE_PK_TRUNCATED:
                        return snprintf(buf, cap, "packet too short for %s", f);
                case XTCE_PK_BAD_POSITION:
                        return snprintf(buf, cap,
                                        "%s is placed before the packet start",
                                        f);
                case XTCE_PK_NO_MATCH:
                        return snprintf(buf, cap,
                                        "no container derived from %s matches",
                                        f);
                case XTCE_PK_MISMATCH:
                        return snprintf(buf, cap, "%s requires %s", f,
                                        e->detail ? e->detail : "");
                case XTCE_PK_OUT_OF_RANGE:
                        return snprintf(buf, cap,
                                        "value of %s is outside its valid "
                                        "range or encoding",
                                        f);
                case XTCE_PK_INVALID_STRING:
                        return snprintf(buf, cap, "invalid string in %s", f);
                case XTCE_PK_TOO_LONG:
                        return snprintf(buf, cap,
                                        "%s is too long for its encoding", f);
                case XTCE_PK_CALIBRATION:
                        return snprintf(buf, cap,
                                        "%s is outside its calibration range",
                                        f);
                case XTCE_PK_NOT_INVERTIBLE:
                        return snprintf(buf, cap,
                                        "the calibrator of %s cannot be "
                                        "inverted for encoding",
                                        f);
                case XTCE_PK_MISSING:
                        return snprintf(
                                buf, cap,
                                "%s has no value, but its include "
                                "condition requires one",
                                f);
                case XTCE_PK_BAD_SIZE:
                        return snprintf(buf, cap,
                                        "invalid size or count for %s", f);
                case XTCE_PK_BAD_LENGTH:
                        return snprintf(
                                buf, cap,
                                "%s does not match the length of the packet",
                                f);
                case XTCE_PK_INVALID_VALUE:
                        return snprintf(buf, cap,
                                        "the bits of %s are not a value of "
                                        "its encoding",
                                        f);
                case XTCE_PK_BAD_CHECKSUM:
                        return snprintf(buf, cap,
                                        "%s does not match the data it checks",
                                        f);
                case XTCE_PK_NO_ALGORITHM:
                        return snprintf(buf, cap,
                                        "no function is registered for the "
                                        "custom algorithm %s",
                                        f);
                case XTCE_PK_UNUSED:
                        return snprintf(buf, cap,
                                        "bits that no entry occupies, at %s, "
                                        "aren't zero",
                                        f);
                case XTCE_PK_NO_SPACE:
                        return snprintf(buf, cap,
                                        "output buffer too small for %s", f);
        }
        return snprintf(buf, cap, "unknown error %d", e->code);
}

/** Records an error and returns its code, for `return xtce_pk_fail(...)`.
 *
 * @param e       The error to fill in, or NULL to record nothing.
 * @param code    The XTCE_PK_* error code.
 * @param field   The field or container involved, a string constant.
 * @param detail  The criterion of a Mismatch, a string constant, or NULL.
 * @return        `code`. */
static inline int xtce_pk_fail(xtce_pk_error* e, int code, const char* field,
                               const char* detail) {
        if (e) {
                e->code = code;
                e->field = field;
                e->detail = detail;
        }
        return code;
}

/* Returns from the enclosing function if `expr` reports an error. */
#define XTCE_PK_TRY(expr)                            \
        do {                                         \
                int xtce_pk_rc_ = (expr);            \
                if (xtce_pk_rc_) return xtce_pk_rc_; \
        } while (0)

/* Zero initializer for any struct; `{0}` draws warnings in C++ and `{}`
 * needs C23. */
#ifdef __cplusplus
#define XTCE_PK_ZERO \
        {            \
        }
#else
#define XTCE_PK_ZERO {0}
#endif

static inline uint64_t xtce_pk_mask(unsigned bits) {
        return bits >= 64 ? ~(uint64_t)0 : ((uint64_t)1 << bits) - 1;
}

/** Finds the bit position `offset` bits from `base`.
 *
 * @param base    The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The field placed there, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with the position on success.
 * @return        0, or XTCE_PK_BAD_POSITION if the position is before the
 *                start of the packet. */
static inline int xtce_pk_position(size_t base, int64_t offset, const char* f,
                                   xtce_pk_error* err, size_t* out) {
        int64_t p = (int64_t)base + offset;
        if (p < 0) return xtce_pk_fail(err, XTCE_PK_BAD_POSITION, f, NULL);
        *out = (size_t)p;
        return 0;
}

/** Reverses the order of the bytes of a field.
 *
 * @param v     The field's value, in its low `bits` bits.
 * @param bits  The field's size in bits, a multiple of 8 up to 64.
 * @return      `v` with its low `bits` / 8 bytes in reverse order. */
static inline uint64_t xtce_pk_swap_bytes(uint64_t v, unsigned bits) {
        uint64_t out = 0;
        unsigned i;
        for (i = 0; i < bits / 8; ++i)
                out = (out << 8) | ((v >> (8 * i)) & 0xff);
        return out;
}

/* --- reading -----------------------------------------------------------------
 */

/* Reads big-endian bit fields from `len` bytes at `data`; `pos` is in bits,
 * and `end` is the furthest bit read.  `lsb` reads strings and binary data
 * least significant bit first (see xtce_pk_read_set_lsb). */
typedef struct xtce_pk_reader {
        const uint8_t* data;
        size_t len;
        size_t pos;
        size_t end;
        xtce_pk_error* err;
        bool lsb;
        /* Whether bits no entry occupies must be zero (see
         * xtce_pk_read_set_check_unused). */
        bool check_unused;
} xtce_pk_reader;

/** Makes a reader of a packet, positioned at its first bit.
 *
 * @param data  The packet's bytes, which must outlive the reader.
 * @param len   The packet's length in bytes.
 * @param err   Where the reader records errors, or NULL.
 * @return      The reader. */
static inline xtce_pk_reader xtce_pk_reader_init(const uint8_t* data,
                                                 size_t len,
                                                 xtce_pk_error* err) {
        xtce_pk_reader r;
        r.data = data;
        r.len = len;
        r.pos = 0;
        r.end = 0;
        r.err = err;
        r.lsb = false;
        r.check_unused = false;
        return r;
}

static inline void xtce_pk_read_moved(xtce_pk_reader* r) {
        if (r->end < r->pos) r->end = r->pos;
}

/* Checks the bits that no entry occupies when `check`, for --resolve-open
 * unused-bits:check: padding, gaps that locations leave, and the bits
 * after the last entry in its byte must be zero. */
static inline void xtce_pk_read_set_check_unused(xtce_pk_reader* r,
                                                 bool check) {
        r->check_unused = check;
}

/** Checks that bits no entry occupies are zero, when asked to.
 *
 * @param r     The reader.
 * @param from  The first of them, in bits.
 * @param to    The bit after the last of them.
 * @param f     What they are before, for the error.
 * @return      0, or XTCE_PK_UNUSED if one is not zero. */
static inline int xtce_pk_read_unused(const xtce_pk_reader* r, size_t from,
                                      size_t to, const char* f) {
        size_t k;
        if (!r->check_unused) return 0;
        if (to > r->len * 8) to = r->len * 8;
        for (k = from; k < to; ++k)
                if ((r->data[k / 8] >> (7 - k % 8)) & 1)
                        return xtce_pk_fail(r->err, XTCE_PK_UNUSED, f, NULL);
        return 0;
}

/** Moves to `offset` bits from `start`.  Bits skipped over count as part
 * of the packet, as the writer fills them.
 *
 * @param r       The reader.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0; XTCE_PK_BAD_POSITION if that is before the packet's
 *                start; or XTCE_PK_UNUSED if bits skipped over aren't
 *                zero when xtce_pk_read_set_check_unused asks. */
static inline int xtce_pk_read_seek(xtce_pk_reader* r, size_t start,
                                    int64_t offset, const char* f) {
        size_t p;
        XTCE_PK_TRY(xtce_pk_position(start, offset, f, r->err, &p));
        XTCE_PK_TRY(xtce_pk_read_unused(r, r->end > r->pos ? r->end : r->pos,
                                        p, f));
        r->pos = p;
        xtce_pk_read_moved(r);
        return 0;
}

static inline int xtce_pk_read_skip(xtce_pk_reader* r, int64_t offset,
                                    const char* f) {
        return xtce_pk_read_seek(r, r->pos, offset, f);
}

/** As xtce_pk_read_seek, but fails with BAD_POSITION before the current
 * position: an entry located from the end of a container whose size
 * another value gives, which must not overlap the entries before it.
 *
 * @param r       The reader.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, or XTCE_PK_BAD_POSITION. */
static inline int xtce_pk_read_seek_ahead(xtce_pk_reader* r, size_t start,
                                          int64_t offset, const char* f) {
        size_t p;
        XTCE_PK_TRY(xtce_pk_position(start, offset, f, r->err, &p));
        if (p < r->pos)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_POSITION, f, NULL);
        XTCE_PK_TRY(xtce_pk_read_unused(r, r->end > r->pos ? r->end : r->pos,
                                        p, f));
        r->pos = p;
        xtce_pk_read_moved(r);
        return 0;
}

/** Moves to `back` bits before the end of the packet, which must not be
 * before the current position.
 *
 * @param r     The reader.
 * @param back  How many bits before the end of the packet to move to.
 * @param f     The entry being located, for the error.
 * @return      0, or XTCE_PK_BAD_POSITION if that is before the start of
 *              the packet or the current position. */
static inline int xtce_pk_read_seek_end(xtce_pk_reader* r, size_t back,
                                        const char* f) {
        size_t bits = r->len * 8;
        if (back > bits || bits - back < r->pos)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_POSITION, f, NULL);
        XTCE_PK_TRY(xtce_pk_read_unused(r, r->end > r->pos ? r->end : r->pos,
                                        bits - back, f));
        r->pos = bits - back;
        xtce_pk_read_moved(r);
        return 0;
}

static inline int xtce_pk_read_need(const xtce_pk_reader* r, size_t bits,
                                    const char* f) {
        if (r->pos + bits > r->len * 8)
                return xtce_pk_fail(r->err, XTCE_PK_TRUNCATED, f, NULL);
        return 0;
}

/** Reads an unsigned big-endian field at the current position.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the field's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_bits(xtce_pk_reader* r, unsigned bits,
                                    const char* f, uint64_t* out) {
        uint64_t v = 0;
        unsigned left = bits;
        XTCE_PK_TRY(xtce_pk_read_need(r, bits, f));
        while (left > 0) {
                uint8_t byte = r->data[r->pos / 8];
                unsigned avail = 8 - (unsigned)(r->pos % 8);
                unsigned take = avail < left ? avail : left;
                v = (v << take) |
                    ((byte >> (avail - take)) & xtce_pk_mask(take));
                r->pos += take;
                left -= take;
        }
        xtce_pk_read_moved(r);
        *out = v;
        return 0;
}

/* Like xtce_pk_read_bits, with the bytes swapped when `le` is set. */
static inline int xtce_pk_read_uint(xtce_pk_reader* r, unsigned bits, bool le,
                                    const char* f, uint64_t* out) {
        XTCE_PK_TRY(xtce_pk_read_bits(r, bits, f, out));
        if (le) *out = xtce_pk_swap_bytes(*out, bits);
        return 0;
}

/* How the groups of 8 bits of a field combine (see xtce_pk_read_ordered):
 * the first group most significant (big endian), least significant (little
 * endian), or each (whole) byte's significance from a list, as an XTCE byte
 * order list gives it. */
enum { XTCE_PK_BIG = 0, XTCE_PK_LITTLE, XTCE_PK_LIST };

/** ORs `v` << `shift` into a 128-bit value; bits shifted past bit 127 are
 * lost.
 *
 * @param hi     The value's high 64 bits, updated.
 * @param lo     The value's low 64 bits, updated.
 * @param v      The bits to OR in.
 * @param shift  How far to shift them left; 128 or more ORs nothing. */
static inline void xtce_pk_or128(uint64_t* hi, uint64_t* lo, uint64_t v,
                                 unsigned shift) {
        if (shift >= 128) return;
        if (shift >= 64) {
                *hi |= v << (shift - 64);
        } else {
                *lo |= v << shift;
                if (shift) *hi |= v >> (64 - shift);
        }
}

/** Shifts a 128-bit value right.
 *
 * @param hi     The value's high 64 bits.
 * @param lo     The value's low 64 bits.
 * @param shift  How far to shift it right, in bits.
 * @return       The low 64 bits of the shifted value. */
static inline uint64_t xtce_pk_shr128(uint64_t hi, uint64_t lo,
                                      unsigned shift) {
        if (shift >= 128) return 0;
        if (shift >= 64) return hi >> (shift - 64);
        if (shift == 0) return lo;
        return (lo >> shift) | (hi << (64 - shift));
}

/** Reads an unsigned field of up to 128 bits in any bit and byte order.
 *
 * The field's bits are taken in groups of 8 (the last may be shorter),
 * numbered as CCSDS numbers them: from the most significant bit of each
 * byte, the first bit sent first.  Within a group, `lsb` false makes the
 * group's first bit its most significant, and `lsb` true its least
 * significant.  `order` combines the groups.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, 1 to 128.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes, the
 *               first group's first; otherwise unused and may be NULL.
 * @param f      The field, for the error.
 * @param hi     Filled in with the value's high 64 bits.
 * @param lo     Filled in with the value's low 64 bits.
 * @return       0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_ordered(xtce_pk_reader* r, unsigned bits,
                                       bool lsb, int order,
                                       const uint8_t* list, const char* f,
                                       uint64_t* hi, uint64_t* lo) {
        uint8_t g[16];
        unsigned n[16], k = 0, j, shift = 0, total = 0;
        size_t q;
        XTCE_PK_TRY(xtce_pk_read_need(r, bits, f));
        q = r->pos;
        while (total < bits) {
                unsigned len = bits - total < 8 ? bits - total : 8, i;
                uint8_t v = 0;
                for (i = 0; i < len; ++i) {
                        uint8_t byte = r->data[(q + i) / 8];
                        if (lsb)
                                v |= (uint8_t)(((byte >> (7 - (q + i) % 8)) &
                                                1) << i);
                        else
                                v = (uint8_t)((v << 1) |
                                              ((byte >> (7 - (q + i) % 8)) &
                                               1));
                }
                g[k] = v;
                n[k++] = len;
                q += len;
                total += len;
        }
        r->pos = q;
        xtce_pk_read_moved(r);
        *hi = *lo = 0;
        for (j = 0; j < k; ++j) {
                if (order == XTCE_PK_BIG) {
                        total -= n[j];
                        xtce_pk_or128(hi, lo, g[j], total);
                } else if (order == XTCE_PK_LITTLE) {
                        xtce_pk_or128(hi, lo, g[j], shift);
                        shift += n[j];
                } else {
                        xtce_pk_or128(hi, lo, g[j], 8u * list[j]);
                }
        }
        return 0;
}

/* xtce_pk_read_ordered for fields of at most 64 bits. */
static inline int xtce_pk_read_ordered64(xtce_pk_reader* r, unsigned bits,
                                         bool lsb, int order,
                                         const uint8_t* list, const char* f,
                                         uint64_t* out) {
        uint64_t hi;
        return xtce_pk_read_ordered(r, bits, lsb, order, list, f, &hi, out);
}

/** Reverses the bytes of a value of `bits` bits, padded to whole bytes,
 * as space_packet_parser does to read a little-endian value.
 *
 * @param v     The value, in the low 8 * ceil(bits / 8) bits.
 * @param bits  Its size in bits, 1 to 64.
 * @return      The value with those bytes in the other order. */
static inline uint64_t xtce_pk_swap_padded(uint64_t v, unsigned bits) {
        unsigned n = (bits + 7) / 8, i;
        uint64_t out = 0;
        for (i = 0; i < n; ++i)
                out = out << 8 | ((v >> (8 * i)) & 0xff);
        return out;
}

/** Reads a little-endian field as Yamcs lays one out, for --resolve-open
 * little-endian:yamcs: bit i of the value is bit p + i of the packet,
 * counted from the least significant end of each byte, as C bit fields are
 * on a little-endian machine.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_yamcs(xtce_pk_reader* r, unsigned bits,
                                     const char* f, uint64_t* out) {
        unsigned i;
        uint64_t v = 0;
        XTCE_PK_TRY(xtce_pk_read_need(r, bits, f));
        for (i = 0; i < bits; ++i) {
                size_t k = r->pos + i;
                v |= (uint64_t)((r->data[k / 8] >> (k % 8)) & 1) << i;
        }
        r->pos += bits;
        xtce_pk_read_moved(r);
        *out = v;
        return 0;
}

/** Reads a little-endian field as space_packet_parser reads one, for
 * --resolve-open little-endian:spp: the field as a big-endian bit string,
 * then its bytes, padded to whole bytes, reversed.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the value, which may need more than `bits`
 *              bits.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_spp(xtce_pk_reader* r, unsigned bits,
                                   const char* f, uint64_t* out) {
        uint64_t v;
        XTCE_PK_TRY(xtce_pk_read_bits(r, bits, f, &v));
        *out = xtce_pk_swap_padded(v, bits);
        return 0;
}

/* The end of the packet in bits: the end of the last byte read. */
static inline size_t xtce_pk_read_packet_end(const xtce_pk_reader* r) {
        return (r->end + 7) / 8 * 8;
}

/** Skips padding, which must be in the packet.
 *
 * @param r     The reader.
 * @param bits  How many bits of padding to skip.
 * @param f     The padding's entry, for the error.
 * @return      0; XTCE_PK_TRUNCATED if the packet ends first; or
 *              XTCE_PK_UNUSED if the padding isn't zero when
 *              xtce_pk_read_set_check_unused asks. */
static inline int xtce_pk_read_pad(xtce_pk_reader* r, size_t bits,
                                   const char* f) {
        XTCE_PK_TRY(xtce_pk_read_need(r, bits, f));
        XTCE_PK_TRY(xtce_pk_read_unused(r, r->pos, r->pos + bits, f));
        r->pos += bits;
        xtce_pk_read_moved(r);
        return 0;
}

/* A FromBinaryTransformAlgorithm that makes bytes: puts what it makes of
 * the first of the `n` bytes at `in` into the `cap` bytes at `out`, sets
 * *consumed to how many it took, and returns how many bytes it made (more
 * than `cap` when they don't fit, having written nothing), or
 * XTCE_PK_NO_TRANSFORM if it can't. */
typedef size_t (*xtce_pk_binary_from_fn)(const uint8_t* in, size_t n,
                                         size_t* consumed, uint8_t* out,
                                         size_t cap);
/* A ToBinaryTransformAlgorithm that makes bytes of bytes: puts what it
 * makes of the `n` bytes at `in` into the `cap` bytes at `out`, and
 * returns how many bytes that is (more than `cap` when it doesn't fit,
 * having written nothing), or XTCE_PK_NO_TRANSFORM if it can't. */
typedef size_t (*xtce_pk_binary_to_fn)(const uint8_t* in, size_t n,
                                       uint8_t* out, size_t cap);
/* A FromBinaryTransformAlgorithm that makes a time: sets *consumed to how
 * many of the `n` bytes at `in` it took and *s to the time they hold, in
 * seconds, and returns true, or false if it can't. */
typedef bool (*xtce_pk_time_from_fn)(const uint8_t* in, size_t n,
                                     size_t* consumed, double* s);
/* A ToBinaryTransformAlgorithm that encodes the time `s`, in seconds:
 * puts its bytes into the `cap` bytes at `out` and returns how many it
 * wrote (more than `cap` when they don't fit, having written nothing), or
 * XTCE_PK_NO_TRANSFORM if it can't. */
typedef size_t (*xtce_pk_time_to_fn)(double s, uint8_t* out, size_t cap);
#define XTCE_PK_NO_TRANSFORM ((size_t)-1)

/** Finds the next `raw` whole bytes (the rest of the packet unless
 * `has_raw`), which must start on a byte boundary, without reading them.
 *
 * @param r        The reader.
 * @param has_raw  Whether `raw` gives the number of bytes.
 * @param raw      The number of bytes when `has_raw`; otherwise unused.
 * @param f        The field, for the error.
 * @param out      Filled in with where the bytes start in the packet.
 * @param n        Filled in with how many bytes there are.
 * @return         0, XTCE_PK_BAD_POSITION if the position is not on a byte
 *                 boundary, or XTCE_PK_TRUNCATED if the packet is shorter
 *                 than `raw` bytes. */
static inline int xtce_pk_read_offer(const xtce_pk_reader* r, bool has_raw,
                                     size_t raw, const char* f,
                                     const uint8_t** out, size_t* n) {
        size_t start = r->pos / 8;
        if (r->pos % 8)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_POSITION, f, NULL);
        if (!has_raw) raw = r->len > start ? r->len - start : 0;
        if (start > r->len || raw > r->len - start)
                return xtce_pk_fail(r->err, XTCE_PK_TRUNCATED, f, NULL);
        *out = r->data + start;
        *n = raw;
        return 0;
}

/** Moves past the bytes a transform took of those xtce_pk_read_offer gave.
 *
 * @param r        The reader.
 * @param k        How many bytes the transform took.
 * @param n        How many bytes xtce_pk_read_offer gave.
 * @param has_raw  Whether the field's size is given, in which case the
 *                 transform must take all `raw` bytes.
 * @param raw      The field's size in bytes when `has_raw`.
 * @param f        The field, for the error.
 * @return         0, or XTCE_PK_BAD_SIZE if `k` is more than `n` or, when
 *                 `has_raw`, isn't `raw`. */
static inline int xtce_pk_read_took(xtce_pk_reader* r, size_t k, size_t n,
                                    bool has_raw, size_t raw, const char* f) {
        if (k > n || (has_raw && k != raw))
                return xtce_pk_fail(r->err, XTCE_PK_BAD_SIZE, f, NULL);
        r->pos += 8 * k;
        xtce_pk_read_moved(r);
        return 0;
}

/** Reads data that a transform decodes: offers it the next `raw` bytes
 * (the rest of the packet unless `has_raw`) and moves past those it says
 * it takes, which must be all `raw` of them when `has_raw`.
 *
 * @param r        The reader.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      The encoded size in bytes when `has_raw`.
 * @param out      Where the transform puts the bytes it makes.
 * @param cap      The size of `out` in bytes.
 * @param f        The field, for the error.
 * @param len      Filled in with how many bytes the transform made.
 * @return         0; XTCE_PK_NOT_INVERTIBLE if `fn` is NULL;
 *                 XTCE_PK_INVALID_VALUE if the transform can't decode the
 *                 data; XTCE_PK_TOO_LONG if what it makes doesn't fit in
 *                 `cap` bytes; or an error from xtce_pk_read_offer or
 *                 xtce_pk_read_took. */
static inline int xtce_pk_read_binary_from(xtce_pk_reader* r,
                                           xtce_pk_binary_from_fn fn,
                                           bool has_raw, size_t raw,
                                           uint8_t* out, size_t cap,
                                           const char* f, size_t* len) {
        const uint8_t* data;
        size_t n, k = 0, m;
        /* NULL when the document gives only the other way. */
        if (!fn) return xtce_pk_fail(r->err, XTCE_PK_NOT_INVERTIBLE, f, NULL);
        XTCE_PK_TRY(xtce_pk_read_offer(r, has_raw, raw, f, &data, &n));
        m = fn(data, n, &k, out, cap);
        if (m == XTCE_PK_NO_TRANSFORM)
                return xtce_pk_fail(r->err, XTCE_PK_INVALID_VALUE, f, NULL);
        if (m > cap) return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
        XTCE_PK_TRY(xtce_pk_read_took(r, k, n, has_raw, raw, f));
        *len = m;
        return 0;
}

/** Reads a time that a transform decodes, as xtce_pk_read_binary_from
 * reads bytes.
 *
 * @param r        The reader.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      The encoded size in bytes when `has_raw`.
 * @param f        The field, for the error.
 * @param s        Filled in with the time, in seconds.
 * @return         0; XTCE_PK_NOT_INVERTIBLE if `fn` is NULL;
 *                 XTCE_PK_INVALID_VALUE if the transform can't decode the
 *                 data; or an error from xtce_pk_read_offer or
 *                 xtce_pk_read_took. */
static inline int xtce_pk_read_time_from(xtce_pk_reader* r,
                                         xtce_pk_time_from_fn fn,
                                         bool has_raw, size_t raw,
                                         const char* f, double* s) {
        const uint8_t* data;
        size_t n, k = 0;
        if (!fn) return xtce_pk_fail(r->err, XTCE_PK_NOT_INVERTIBLE, f, NULL);
        XTCE_PK_TRY(xtce_pk_read_offer(r, has_raw, raw, f, &data, &n));
        if (!fn(data, n, &k, s))
                return xtce_pk_fail(r->err, XTCE_PK_INVALID_VALUE, f, NULL);
        return xtce_pk_read_took(r, k, n, has_raw, raw, f);
}

/** Finds where the container that a length field measures ends:
 * `v` - `adjust` bytes after the field, which was just read.
 *
 * @param r       The reader, just past the length field.
 * @param v       The length field's value.
 * @param adjust  What to subtract from `v` to get the bytes after the
 *                field.
 * @param f       The length field, for the error.
 * @param end     Filled in with the end, in bytes from the packet's start.
 * @return        0, or XTCE_PK_BAD_LENGTH if `v` is too large or
 *                `v` - `adjust` is negative. */
static inline int xtce_pk_read_span_end(const xtce_pk_reader* r, uint64_t v,
                                        int64_t adjust, const char* f,
                                        int64_t* end) {
        if (v > (uint64_t)INT64_MAX / 2 ||
            (int64_t)v - adjust < 0)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_LENGTH, f, NULL);
        *end = (int64_t)((r->pos + 7) / 8) + (int64_t)v - adjust;
        return 0;
}

/* Fails with BAD_LENGTH unless the container that `f` measures ends at byte
 * `end`, here. */
static inline int xtce_pk_read_check_span(const xtce_pk_reader* r,
                                          int64_t end, const char* f) {
        if ((int64_t)((r->pos + 7) / 8) != end)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_LENGTH, f, NULL);
        return 0;
}

/** Ends the packet where the packet length field `f`, whose value `v` was
 * just read, says: `v` - `adjust` bytes after the field.
 *
 * @param r       The reader, just past the length field; its length is
 *                set to the packet's end.
 * @param v       The length field's value.
 * @param adjust  What to subtract from `v` to get the bytes after the
 *                field; may be negative.
 * @param f       The length field, for the error.
 * @return        0; XTCE_PK_BAD_LENGTH if `v` is less than `adjust`; or
 *                XTCE_PK_TRUNCATED if the data is shorter. */
static inline int xtce_pk_read_limit(xtce_pk_reader* r, uint64_t v,
                                     int64_t adjust, const char* f) {
        size_t start = (r->pos + 7) / 8;
        uint64_t after;
        if (adjust >= 0) {
                if (v < (uint64_t)adjust)
                        return xtce_pk_fail(r->err, XTCE_PK_BAD_LENGTH, f,
                                            NULL);
                after = v - (uint64_t)adjust;
        } else {
                uint64_t a = 0 - (uint64_t)adjust;
                if (v > UINT64_MAX - a)
                        return xtce_pk_fail(r->err, XTCE_PK_TRUNCATED, f, NULL);
                after = v + a;
        }
        if (after > r->len - start)
                return xtce_pk_fail(r->err, XTCE_PK_TRUNCATED, f, NULL);
        r->len = start + (size_t)after;
        return 0;
}

/* The bytes of the packet read so far, up to the furthest bit read. */
static inline size_t xtce_pk_read_used(const xtce_pk_reader* r) {
        return (r->end + 7) / 8;
}

/** Gives the bytes of the packet read so far, as xtce_pk_read_used does,
 * after checking, when asked to, that the bits after the last entry in
 * its byte are zero.
 *
 * @param r     The reader.
 * @param f     The packet, for the error.
 * @param used  Filled in with the bytes.
 * @return      0, or XTCE_PK_UNUSED if one of those bits is not zero. */
static inline int xtce_pk_read_used_checked(const xtce_pk_reader* r,
                                            const char* f, size_t* used) {
        XTCE_PK_TRY(xtce_pk_read_unused(r, r->end, (r->end + 7) / 8 * 8, f));
        *used = xtce_pk_read_used(r);
        return 0;
}

/* Checks that the packet's entries reach the end that the packet length
 * field `f` gave. */
static inline int xtce_pk_read_finish(const xtce_pk_reader* r, const char* f) {
        if ((r->end + 7) / 8 != r->len)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_LENGTH, f, NULL);
        return 0;
}

/** Finds the bytes from the current position to `tail` bits before the
 * end of the packet, for a field that takes the rest of it but the `tail`
 * bits of the entries after it.
 *
 * @param r     The reader.
 * @param max   The most bytes the field may have.
 * @param tail  The size in bits of the entries after the field.
 * @param f     The field, for the error.
 * @param out   Filled in with the field's size in bytes.
 * @return      0, or XTCE_PK_BAD_SIZE unless the bits are whole bytes, at
 *              most `max` of them. */
static inline int xtce_pk_read_rest(const xtce_pk_reader* r, size_t max,
                                    size_t tail, const char* f, size_t* out) {
        size_t bits = r->len * 8 > r->pos + tail ? r->len * 8 - r->pos - tail
                                                 : 0;
        if (bits % 8 || bits / 8 > max)
                return xtce_pk_fail(r->err, XTCE_PK_BAD_SIZE, f, NULL);
        *out = bits / 8;
        return 0;
}

/** Finds the size of the CCSDS packet that starts here, from its packet
 * length field, for an embedded packet (Yamcs:EmbeddedTc).  The reader
 * does not move.
 *
 * @param r     The reader, at the embedded packet's first bit.
 * @param max   The most bytes the embedded packet may have.
 * @param f     The field holding the packet, for the error.
 * @param out   Filled in with the embedded packet's size in bytes.
 * @return      0; XTCE_PK_TRUNCATED if the packet ends before the length
 *              field does; or XTCE_PK_TOO_LONG if the embedded packet is
 *              more than `max` bytes. */
static inline int xtce_pk_read_embedded(const xtce_pk_reader* r, size_t max,
                                        const char* f, size_t* out) {
        xtce_pk_reader p = *r;
        uint64_t v;
        XTCE_PK_TRY(xtce_pk_read_pad(&p, 32, f));
        XTCE_PK_TRY(xtce_pk_read_uint(&p, 16, false, f, &v));
        if (v + 7 > max)
                return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
        *out = (size_t)v + 7;
        return 0;
}

/* Reads the bytes of strings and binary data, and their size tags, least
 * significant bit first when `lsb`: each byte is a group of 8 bits read as
 * xtce_pk_read_ordered reads one, so its first bit is its least
 * significant, wherever it starts. */
static inline void xtce_pk_read_set_lsb(xtce_pk_reader* r, bool lsb) {
        r->lsb = lsb;
}

/** Reads a string's size tag in the reader's bit order (see
 * xtce_pk_read_set_lsb).
 *
 * @param r     The reader.
 * @param bits  The tag's size in bits, 1 to 64.
 * @param f     The string, for the error.
 * @param out   Filled in with the tag's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_tag(xtce_pk_reader* r, unsigned bits,
                                   const char* f, uint64_t* out) {
        if (r->lsb)
                return xtce_pk_read_ordered64(r, bits, true, XTCE_PK_BIG,
                                              NULL, f, out);
        return xtce_pk_read_bits(r, bits, f, out);
}

/** Reads bytes of a string or binary data in the reader's bit order (see
 * xtce_pk_read_set_lsb).
 *
 * @param r     The reader.
 * @param n     How many bytes to read.
 * @param f     The field, for the error.
 * @param out   Filled in with the `n` bytes.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_bytes(xtce_pk_reader* r, size_t n, const char* f,
                                     uint8_t* out) {
        size_t i;
        XTCE_PK_TRY(xtce_pk_read_need(r, n * 8, f));
        if (r->pos % 8 == 0 && !r->lsb) {
                if (n) memcpy(out, r->data + r->pos / 8, n);
                r->pos += n * 8;
                xtce_pk_read_moved(r);
                return 0;
        }
        for (i = 0; i < n; ++i) {
                uint64_t b;
                XTCE_PK_TRY(xtce_pk_read_tag(r, 8, f, &b));
                out[i] = (uint8_t)b;
        }
        return 0;
}

/** Puts a value's encoding, which its segments gathered into one integer,
 * at the start of a buffer, first bit first.
 *
 * @param b      Filled in with 8 bytes, the encoding's first bit the first
 *               byte's most significant.
 * @param raw    The encoding, its last bit least significant.
 * @param total  The encoding's size in bits, 1 to 64. */
static inline void xtce_pk_segment_bytes(uint8_t* b, uint64_t raw,
                                         unsigned total) {
        uint64_t v = raw << (64 - total);
        unsigned i;
        for (i = 0; i < 8; ++i)
                b[i] = (uint8_t)(v >> (56 - 8 * i));
}

/** Gets the encoding at the start of a buffer, as xtce_pk_segment_bytes
 * puts it there.
 *
 * @param b      The 8 bytes holding the encoding.
 * @param total  The encoding's size in bits, 1 to 64.
 * @return       The encoding, its last bit least significant. */
static inline uint64_t xtce_pk_segment_bits(const uint8_t* b, unsigned total) {
        uint64_t v = 0;
        unsigned i;
        for (i = 0; i < 8; ++i)
                v = (v << 8) | b[i];
        return v >> (64 - total);
}

/* --- writing
 * ------------------------------------------------------------------- */

/* Writes big-endian bit fields into `cap` bytes at `buf`.  `len` grows (zero
 * filled) to cover the furthest bit written.  `lsb` writes strings and
 * binary data least significant bit first (see xtce_pk_write_set_lsb). */
typedef struct xtce_pk_writer {
        uint8_t* buf;
        size_t cap;
        size_t len;
        size_t pos;
        xtce_pk_error* err;
        bool lsb;
} xtce_pk_writer;

/** Makes a writer into a buffer the caller owns, positioned at its first
 * bit, with nothing written.
 *
 * @param buf  The buffer, which must outlive the writer.
 * @param cap  The size of `buf` in bytes.
 * @param err  Where the writer records errors, or NULL.
 * @return     The writer. */
static inline xtce_pk_writer xtce_pk_writer_init(uint8_t* buf, size_t cap,
                                                 xtce_pk_error* err) {
        xtce_pk_writer w;
        w.buf = buf;
        w.cap = cap;
        w.len = 0;
        w.pos = 0;
        w.err = err;
        w.lsb = false;
        return w;
}

static inline int xtce_pk_write_seek(xtce_pk_writer* w, size_t start,
                                     int64_t offset, const char* f) {
        return xtce_pk_position(start, offset, f, w->err, &w->pos);
}

static inline int xtce_pk_write_skip(xtce_pk_writer* w, int64_t offset,
                                     const char* f) {
        return xtce_pk_position(w->pos, offset, f, w->err, &w->pos);
}

/** As xtce_pk_write_seek, but fails with BAD_POSITION before the current
 * position, as xtce_pk_read_seek_ahead does.
 *
 * @param w       The writer.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, or XTCE_PK_BAD_POSITION. */
static inline int xtce_pk_write_seek_ahead(xtce_pk_writer* w, size_t start,
                                           int64_t offset, const char* f) {
        size_t p;
        XTCE_PK_TRY(xtce_pk_position(start, offset, f, w->err, &p));
        if (p < w->pos)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_POSITION, f, NULL);
        w->pos = p;
        return 0;
}

/* Moves forward the fewest bits (zeros) that put the end of the packet,
 * `back` bits on, on a byte boundary: where decoding finds an entry located
 * from the packet's end. */
static inline int xtce_pk_write_seek_tail(xtce_pk_writer* w, size_t back) {
        w->pos += (8 - (w->pos + back) % 8) % 8;
        return 0;
}

/** Writes an unsigned big-endian field at the current position, extending
 * the packet (zero filled) to cover it.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value, in its low `bits` bits; higher bits are ignored.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_bits(xtce_pk_writer* w, unsigned bits,
                                     uint64_t v) {
        size_t end = (w->pos + bits + 7) / 8;
        unsigned left = bits;
        if (end > w->cap)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < end) {
                memset(w->buf + w->len, 0, end - w->len);
                w->len = end;
        }
        while (left > 0) {
                unsigned avail = 8 - (unsigned)(w->pos % 8);
                unsigned take = avail < left ? avail : left;
                uint8_t chunk =
                        (uint8_t)((v >> (left - take)) & xtce_pk_mask(take));
                unsigned shift = avail - take;
                uint8_t m = (uint8_t)(xtce_pk_mask(take) << shift);
                uint8_t* b = &w->buf[w->pos / 8];
                *b = (uint8_t)((*b & ~m) | (chunk << shift));
                w->pos += take;
                left -= take;
        }
        return 0;
}

/** Writes a little-endian field as Yamcs lays one out, as
 * xtce_pk_read_yamcs reads it.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value; only its low `bits` bits are written.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_yamcs(xtce_pk_writer* w, unsigned bits,
                                      uint64_t v) {
        size_t end = (w->pos + bits + 7) / 8;
        unsigned i;
        if (end > w->cap)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < end) {
                memset(w->buf + w->len, 0, end - w->len);
                w->len = end;
        }
        for (i = 0; i < bits; ++i) {
                size_t k = w->pos + i;
                unsigned bit = (unsigned)(v >> i) & 1;
                w->buf[k / 8] = (uint8_t)((w->buf[k / 8] & ~(1u << (k % 8))) |
                                          bit << (k % 8));
        }
        w->pos += bits;
        return 0;
}

/** Writes a little-endian field as space_packet_parser would read it, as
 * xtce_pk_read_spp reads it.  space_packet_parser can't encode, so this is
 * the inverse of its reading, where there is one.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value.
 * @param f     The field, for the error.
 * @return      0; XTCE_PK_OUT_OF_RANGE if no `bits` bits read as `v`; or
 *              XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_spp(xtce_pk_writer* w, unsigned bits,
                                    uint64_t v, const char* f) {
        unsigned n = (bits + 7) / 8;
        uint64_t s = xtce_pk_swap_padded(v, bits);
        if (bits < 64 && ((n < 8 && v >> (8 * n)) || s >> bits))
                return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        return xtce_pk_write_bits(w, bits, s);
}

/** Writes the low `bits` bits of `v`, big endian, or little endian (whole
 * bytes only) when `le`.
 *
 * @param w     The writer.
 * @param bits  The bits of the field: past 64, `v` with zeros above it, for
 *              a packet length or checksum field of more than 64 bits.
 * @param le    Whether the field is little endian.
 * @param v     The value.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_uint(xtce_pk_writer* w, unsigned bits, bool le,
                                     uint64_t v) {
        unsigned k, n;
        if (bits <= 64)
                return xtce_pk_write_bits(w, bits,
                                          le ? xtce_pk_swap_bytes(v, bits) : v);
        if (le)
                XTCE_PK_TRY(
                        xtce_pk_write_bits(w, 64, xtce_pk_swap_bytes(v, 64)));
        for (k = bits - 64; k > 0; k -= n) {
                n = k < 64 ? k : 64;
                XTCE_PK_TRY(xtce_pk_write_bits(w, n, 0));
        }
        if (!le) XTCE_PK_TRY(xtce_pk_write_bits(w, 64, v));
        return 0;
}

/** Writes the low `bits` bits of a 128-bit value in the bit and byte order
 * that xtce_pk_read_ordered reads.
 *
 * @param w      The writer.
 * @param bits   The field's size in bits, 1 to 128.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes, the
 *               first group's first; otherwise unused and may be NULL.
 * @param hi     The value's high 64 bits.
 * @param lo     The value's low 64 bits.
 * @return       0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_ordered(xtce_pk_writer* w, unsigned bits,
                                        bool lsb, int order,
                                        const uint8_t* list, uint64_t hi,
                                        uint64_t lo) {
        size_t end = (w->pos + bits + 7) / 8, q = w->pos;
        unsigned k = (bits + 7) / 8, j, before = 0;
        if (end > w->cap)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < end) {
                memset(w->buf + w->len, 0, end - w->len);
                w->len = end;
        }
        for (j = 0; j < k; ++j) {
                unsigned n = (j + 1) * 8 <= bits ? 8 : bits % 8, i, shift;
                uint8_t g;
                if (order == XTCE_PK_BIG)
                        shift = bits - before - n;
                else if (order == XTCE_PK_LITTLE)
                        shift = before;
                else
                        shift = 8u * list[j];
                g = (uint8_t)(xtce_pk_shr128(hi, lo, shift) &
                              xtce_pk_mask(n));
                for (i = 0; i < n; ++i) {
                        unsigned bit =
                                lsb ? (g >> i) & 1 : (g >> (n - 1 - i)) & 1;
                        unsigned at = 7 - (unsigned)((q + i) % 8);
                        uint8_t* b = &w->buf[(q + i) / 8];
                        *b = (uint8_t)((*b & ~(1u << at)) | (bit << at));
                }
                q += n;
                before += n;
        }
        w->pos = q;
        return 0;
}

/** Gets bytes of the buffer to fill in directly, extending the packet's
 * length (zero filled) to cover them.
 *
 * @param w      The writer.
 * @param start  The first byte's offset in the buffer.
 * @param n      How many bytes.
 * @return       The bytes, or NULL, after failing with XTCE_PK_NO_SPACE,
 *               if they don't fit. */
static inline uint8_t* xtce_pk_write_span(xtce_pk_writer* w, size_t start,
                                          size_t n) {
        if (n > w->cap || start > w->cap - n) {
                xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
                return NULL;
        }
        if (w->len < start + n) {
                memset(w->buf + w->len, 0, start + n - w->len);
                w->len = start + n;
        }
        return w->buf + start;
}

/* Writes the bytes of strings and binary data, and their size tags, least
 * significant bit first when `lsb`, as xtce_pk_read_set_lsb reads them. */
static inline void xtce_pk_write_set_lsb(xtce_pk_writer* w, bool lsb) {
        w->lsb = lsb;
}

/** Writes a string's size tag in the writer's bit order (see
 * xtce_pk_write_set_lsb).
 *
 * @param w     The writer.
 * @param bits  The tag's size in bits, 1 to 64.
 * @param v     The tag's value.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_tag(xtce_pk_writer* w, unsigned bits,
                                    uint64_t v) {
        if (w->lsb)
                return xtce_pk_write_ordered(w, bits, true, XTCE_PK_BIG, NULL,
                                             0, v);
        return xtce_pk_write_bits(w, bits, v);
}

/** Writes whole bytes, which need not be byte aligned, in the writer's bit
 * order (see xtce_pk_write_set_lsb).
 *
 * @param w     The writer.
 * @param data  The bytes.
 * @param n     How many bytes.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold them. */
static inline int xtce_pk_write_bytes(xtce_pk_writer* w, const uint8_t* data,
                                      size_t n) {
        size_t i;
        uint8_t* out;
        if (w->pos % 8 || w->lsb) {
                for (i = 0; i < n; ++i)
                        XTCE_PK_TRY(xtce_pk_write_tag(w, 8, data[i]));
                return 0;
        }
        if (n == 0) return 0;
        out = xtce_pk_write_span(w, w->pos / 8, n);
        if (!out) return XTCE_PK_NO_SPACE;
        memcpy(out, data, n);
        w->pos += n * 8;
        return 0;
}

/** Replaces the bytes written from bit `start`, on a byte boundary, with
 * what a transform makes of them.  It works in the buffer, past what is
 * written, so the buffer needs `cap` bytes more.
 *
 * @param w        The writer.
 * @param start    The bit the bytes to transform start at.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         0; XTCE_PK_NOT_INVERTIBLE if `fn` is NULL;
 *                 XTCE_PK_NO_SPACE if the buffer lacks `cap` bytes more;
 *                 XTCE_PK_INVALID_VALUE if the transform can't encode the
 *                 bytes; XTCE_PK_TOO_LONG if it makes more than `cap`; or
 *                 XTCE_PK_BAD_SIZE if it makes other than `raw` bytes when
 *                 `has_raw`. */
static inline int xtce_pk_write_transform(xtce_pk_writer* w, size_t start,
                                          xtce_pk_binary_to_fn fn,
                                          bool has_raw, size_t raw,
                                          size_t cap, const char* f) {
        size_t a = start / 8, b = (w->pos + 7) / 8, n;
        if (!fn) return xtce_pk_fail(w->err, XTCE_PK_NOT_INVERTIBLE, f, NULL);
        if (b > w->cap || cap > w->cap - b)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < b) {
                memset(w->buf + w->len, 0, b - w->len);
                w->len = b;
        }
        n = fn(w->buf + a, b - a, w->buf + b, cap);
        if (n == XTCE_PK_NO_TRANSFORM)
                return xtce_pk_fail(w->err, XTCE_PK_INVALID_VALUE, f, NULL);
        if (n > cap) return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
        if (has_raw && n != raw)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_SIZE, f, NULL);
        memmove(w->buf + a, w->buf + b, n);
        w->len = a + n;
        w->pos = 8 * (a + n);
        return 0;
}

/** Writes an embedded CCSDS packet (Yamcs:EmbeddedTc), with its packet
 * length field set to its size.
 *
 * @param w     The writer.
 * @param data  The embedded packet's bytes; its length field is ignored.
 * @param n     How many bytes there are, at least 7.
 * @param max   The most bytes the embedded packet may have.
 * @param f     The field holding the packet, for the error.
 * @return      0; XTCE_PK_TOO_LONG if `n` is more than `max`;
 *              XTCE_PK_BAD_SIZE if `n` is less than 7 or too large for
 *              the length field; or XTCE_PK_NO_SPACE when the buffer can't
 *              hold it. */
static inline int xtce_pk_write_embedded(xtce_pk_writer* w,
                                         const uint8_t* data, size_t n,
                                         size_t max, const char* f) {
        uint8_t len[2];
        if (n > max) return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
        if (n < 7 || n - 7 > 0xFFFF)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_SIZE, f, NULL);
        len[0] = (uint8_t)((n - 7) >> 8);
        len[1] = (uint8_t)(n - 7);
        XTCE_PK_TRY(xtce_pk_write_bytes(w, data, 4));
        XTCE_PK_TRY(xtce_pk_write_bytes(w, len, 2));
        return xtce_pk_write_bytes(w, data + 6, n - 6);
}

/** Writes what a transform makes of some bytes, as xtce_pk_write_transform
 * does, on a byte boundary.
 *
 * @param w        The writer.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param data     The bytes to transform.
 * @param n        How many bytes.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         0, XTCE_PK_BAD_POSITION if the position is not on a byte
 *                 boundary, or an error from xtce_pk_write_bytes or
 *                 xtce_pk_write_transform. */
static inline int xtce_pk_write_binary_to(xtce_pk_writer* w,
                                          xtce_pk_binary_to_fn fn,
                                          const uint8_t* data, size_t n,
                                          bool has_raw, size_t raw,
                                          size_t cap, const char* f) {
        size_t start = w->pos;
        if (w->pos % 8)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_POSITION, f, NULL);
        XTCE_PK_TRY(xtce_pk_write_bytes(w, data, n));
        return xtce_pk_write_transform(w, start, fn, has_raw, raw, cap, f);
}

/** Writes what a transform makes of a time, on a byte boundary.
 *
 * @param w        The writer.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param s        The time, in seconds.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         0; XTCE_PK_NOT_INVERTIBLE if `fn` is NULL;
 *                 XTCE_PK_BAD_POSITION if the position is not on a byte
 *                 boundary; XTCE_PK_NO_SPACE if the buffer lacks `cap`
 *                 bytes there; XTCE_PK_INVALID_VALUE if the transform
 *                 can't encode the time; XTCE_PK_TOO_LONG if it makes more
 *                 than `cap` bytes; or XTCE_PK_BAD_SIZE if it makes other
 *                 than `raw` when `has_raw`. */
static inline int xtce_pk_write_time_to(xtce_pk_writer* w,
                                        xtce_pk_time_to_fn fn, double s,
                                        bool has_raw, size_t raw, size_t cap,
                                        const char* f) {
        size_t a = w->pos / 8, n;
        if (!fn) return xtce_pk_fail(w->err, XTCE_PK_NOT_INVERTIBLE, f, NULL);
        if (w->pos % 8)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_POSITION, f, NULL);
        if (a > w->cap || cap > w->cap - a)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < a) {
                memset(w->buf + w->len, 0, a - w->len);
                w->len = a;
        }
        n = fn(s, w->buf + a, cap);
        if (n == XTCE_PK_NO_TRANSFORM)
                return xtce_pk_fail(w->err, XTCE_PK_INVALID_VALUE, f, NULL);
        if (n > cap) return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
        if (has_raw && n != raw)
                return xtce_pk_fail(w->err, XTCE_PK_BAD_SIZE, f, NULL);
        w->len = a + n;
        w->pos = 8 * (a + n);
        return 0;
}

/** Fills in a length field that measures an included container that ends
 * here: the bytes after the field plus `adjust`.  The position is kept.
 *
 * @param w       The writer, at the end of the container.
 * @param at      The bit the length field starts at.
 * @param bits    The length field's size in bits.
 * @param le      Whether the length field is little endian.
 * @param adjust  What to add to the bytes after the field.
 * @param f       The length field, for the error.
 * @return        0, or XTCE_PK_OUT_OF_RANGE if the value is negative or
 *                doesn't fit in `bits` bits. */
static inline int xtce_pk_patch_span(xtce_pk_writer* w, size_t at,
                                     unsigned bits, bool le, int64_t adjust,
                                     const char* f) {
        int64_t v = (int64_t)((w->pos + 7) / 8) -
                    (int64_t)((at + bits + 7) / 8) + adjust;
        size_t end = w->pos;
        if (v < 0 || (uint64_t)v > xtce_pk_mask(bits))
                return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        w->pos = at;
        XTCE_PK_TRY(xtce_pk_write_uint(w, bits, le, (uint64_t)v));
        w->pos = end;
        return 0;
}

/** Fills in a packet length field once the whole packet is written: the
 * number of bytes after the field plus `adjust`.  The position is kept.
 *
 * @param w       The writer, the whole packet written.
 * @param at      The bit the length field starts at.
 * @param bits    The length field's size in bits.
 * @param le      Whether the length field is little endian.
 * @param adjust  What to add to the bytes after the field; may be
 *                negative.
 * @param f       The length field, for the error.
 * @return        0, or XTCE_PK_OUT_OF_RANGE if the value is negative or
 *                doesn't fit in `bits` bits. */
static inline int xtce_pk_patch_length(xtce_pk_writer* w, size_t at,
                                       unsigned bits, bool le, int64_t adjust,
                                       const char* f) {
        size_t after = w->len - (at + bits + 7) / 8, end = w->pos;
        uint64_t v;
        if (adjust >= 0) {
                v = (uint64_t)after + (uint64_t)adjust;
                if (v < (uint64_t)after)
                        return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, f,
                                            NULL);
        } else {
                uint64_t a = 0 - (uint64_t)adjust;
                if ((uint64_t)after < a)
                        return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, f,
                                            NULL);
                v = (uint64_t)after - a;
        }
        if (v > xtce_pk_mask(bits))
                return xtce_pk_fail(w->err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        w->pos = at;
        XTCE_PK_TRY(xtce_pk_write_uint(w, bits, le, v));
        w->pos = end;
        return 0;
}

/** Writes zero bits, overwriting whatever a seek left there.
 *
 * @param w     The writer.
 * @param bits  How many zero bits to write.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold them. */
static inline int xtce_pk_write_zeros(xtce_pk_writer* w, size_t bits) {
        size_t lead = (8 - w->pos % 8) % 8, whole;
        uint8_t* out;
        if (lead > bits) lead = bits;
        if (lead) XTCE_PK_TRY(xtce_pk_write_bits(w, (unsigned)lead, 0));
        whole = (bits - lead) / 8;
        if (whole) {
                out = xtce_pk_write_span(w, w->pos / 8, whole);
                if (!out) return XTCE_PK_NO_SPACE;
                memset(out, 0, whole);
                w->pos += whole * 8;
        }
        if ((bits - lead) % 8)
                XTCE_PK_TRY(xtce_pk_write_bits(w, (unsigned)((bits - lead) % 8),
                                               0));
        return 0;
}

/* --- error detection
 * ------------------------------------------------------------- */

/* XTCE ErrorDetectCorrect algorithms; the manual describes each. */
enum {
        XTCE_PK_CRC = 0,
        XTCE_PK_SUM,      /* bytes summed, modulo 2^bits */
        XTCE_PK_UNIX_SUM, /* the BSD sum checksum */
        XTCE_PK_FLETCHER, /* Fletcher's checksum of `bits` bits */
        XTCE_PK_ADLER32,
        XTCE_PK_LUHN, /* check digits of decimal digits, one per 4 bits */
        XTCE_PK_VERHOEFF,
        XTCE_PK_DAMM,
        XTCE_PK_XOR,    /* the exclusive or of `bits`-bit words */
        XTCE_PK_PARITY, /* the parity bit; `odd` for odd parity */
        XTCE_PK_CUSTOM, /* the application's function `custom` */
};

/* A custom checksum: the value of the bits from `start` to `end` of the
 * packet at `data`. */
typedef uint64_t (*xtce_pk_checksum_fn)(const uint8_t* data, size_t start,
                                        size_t end);

typedef struct xtce_pk_checksum_spec {
        int kind;
        unsigned bits; /* CRC width, or the bits of a sum, Fletcher or XOR */
        uint64_t poly, init, final_xor;
        bool reflect_data, reflect_remainder, odd;
        xtce_pk_checksum_fn custom;
} xtce_pk_checksum_spec;

static const uint8_t xtce_pk_verhoeff_d[10][10] = {
        {0, 1, 2, 3, 4, 5, 6, 7, 8, 9}, {1, 2, 3, 4, 0, 6, 7, 8, 9, 5},
        {2, 3, 4, 0, 1, 7, 8, 9, 5, 6}, {3, 4, 0, 1, 2, 8, 9, 5, 6, 7},
        {4, 0, 1, 2, 3, 9, 5, 6, 7, 8}, {5, 9, 8, 7, 6, 0, 4, 3, 2, 1},
        {6, 5, 9, 8, 7, 1, 0, 4, 3, 2}, {7, 6, 5, 9, 8, 2, 1, 0, 4, 3},
        {8, 7, 6, 5, 9, 3, 2, 1, 0, 4}, {9, 8, 7, 6, 5, 4, 3, 2, 1, 0}};
static const uint8_t xtce_pk_verhoeff_p[8][10] = {
        {0, 1, 2, 3, 4, 5, 6, 7, 8, 9}, {1, 5, 7, 6, 2, 8, 3, 0, 9, 4},
        {5, 8, 0, 3, 7, 9, 6, 1, 4, 2}, {8, 9, 1, 6, 0, 4, 3, 5, 2, 7},
        {9, 4, 5, 3, 1, 2, 6, 8, 7, 0}, {4, 2, 8, 6, 5, 7, 3, 9, 0, 1},
        {2, 7, 9, 3, 8, 0, 6, 4, 1, 5}, {7, 0, 4, 6, 9, 1, 3, 2, 5, 8}};
static const uint8_t xtce_pk_verhoeff_inv[10] = {0, 4, 3, 2, 1,
                                                 5, 6, 7, 8, 9};
static const uint8_t xtce_pk_damm[10][10] = {
        {0, 3, 1, 7, 5, 9, 8, 6, 4, 2}, {7, 0, 9, 2, 1, 5, 4, 8, 6, 3},
        {4, 2, 0, 6, 8, 7, 1, 3, 5, 9}, {1, 7, 5, 0, 9, 8, 3, 4, 2, 6},
        {6, 1, 2, 3, 0, 4, 5, 9, 7, 8}, {3, 6, 7, 4, 2, 0, 9, 5, 8, 1},
        {5, 8, 6, 9, 7, 2, 0, 1, 3, 4}, {8, 9, 4, 5, 3, 6, 2, 0, 1, 7},
        {9, 4, 3, 8, 6, 1, 7, 2, 0, 5}, {2, 5, 8, 1, 4, 3, 6, 7, 9, 0}};

/** Gets a word of data for a checksum, stopping at bit `end` and padding
 * with zero bits.
 *
 * @param data   The packet.
 * @param q      The bit the word starts at.
 * @param end    The bit past the last the checksum covers.
 * @param width  The word's size in bits, 1 to 64.
 * @param n      Filled in with the number of data bits in the word.
 * @return       The word, its first bit most significant. */
static inline uint64_t xtce_pk_word_at(const uint8_t* data, size_t q,
                                       size_t end, unsigned width,
                                       unsigned* n) {
        uint64_t w = 0;
        unsigned i;
        *n = end - q < width ? (unsigned)(end - q) : width;
        for (i = 0; i < *n; ++i)
                w = (w << 1) | ((data[(q + i) / 8] >> (7 - (q + i) % 8)) & 1);
        return w << (width - *n);
}

/** Reverses the order of the low bits of a value, as reflected CRCs need.
 *
 * @param v     The value.
 * @param bits  How many of its low bits to reverse, up to 64.
 * @return      Those bits in reverse order; higher bits of `v` are
 *              dropped. */
static inline uint64_t xtce_pk_reflect(uint64_t v, unsigned bits) {
        uint64_t r = 0;
        unsigned i;
        for (i = 0; i < bits; ++i) r = (r << 1) | ((v >> i) & 1);
        return r;
}

/** Computes an XTCE ErrorDetectCorrect algorithm over bits of a packet.
 *
 * @param s      The algorithm and its parameters.
 * @param data   The packet.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers; before `start`, none.
 * @param f      The checksum field, for the error.
 * @param err    The error to fill in, or NULL.
 * @param out    Filled in with the checksum.
 * @return       0; XTCE_PK_INVALID_VALUE if a Luhn, Verhoeff or Damm
 *               digit is not a decimal digit; or XTCE_PK_NO_ALGORITHM if
 *               XTCE_PK_CUSTOM has no function or `s->kind` is no kind
 *               this runtime has. */
static inline int xtce_pk_checksum(const xtce_pk_checksum_spec* s,
                                   const uint8_t* data, size_t start,
                                   size_t end, const char* f,
                                   xtce_pk_error* err, uint64_t* out) {
        size_t q, k, n;
        unsigned got;
        uint64_t c = 0, a = 0, b = 0, w;
        if (end < start) end = start;
        switch (s->kind) {
                case XTCE_PK_CRC: {
                        uint64_t top = (uint64_t)1 << (s->bits - 1);
                        uint64_t m = xtce_pk_mask(s->bits);
                        c = s->init;
                        for (q = start; q < end; q += got) {
                                unsigned i;
                                w = xtce_pk_word_at(data, q, end, 8, &got) >>
                                    (8 - got);
                                if (s->reflect_data)
                                        w = xtce_pk_reflect(w, got);
                                for (i = got; i-- > 0;) {
                                        bool carry = ((c & top) != 0) !=
                                                     (((w >> i) & 1) != 0);
                                        c = (c << 1) & m;
                                        if (carry) c ^= s->poly;
                                }
                        }
                        if (s->reflect_remainder)
                                c = xtce_pk_reflect(c, s->bits);
                        *out = c ^ s->final_xor;
                        return 0;
                }
                case XTCE_PK_SUM:
                        for (q = start; q < end; q += got)
                                c += xtce_pk_word_at(data, q, end, 8, &got);
                        *out = c & xtce_pk_mask(s->bits);
                        return 0;
                case XTCE_PK_UNIX_SUM:
                        for (q = start; q < end; q += got)
                                c = ((c >> 1) + ((c & 1) << 15) +
                                     xtce_pk_word_at(data, q, end, 8, &got)) &
                                    0xffff;
                        *out = c;
                        return 0;
                case XTCE_PK_FLETCHER: {
                        unsigned half = s->bits / 2;
                        uint64_t m = xtce_pk_mask(half);
                        for (q = start; q < end; q += got) {
                                a = (a + xtce_pk_word_at(data, q, end, half,
                                                         &got)) %
                                    m;
                                b = (b + a) % m;
                        }
                        *out = (b << half) | a;
                        return 0;
                }
                case XTCE_PK_ADLER32:
                        a = 1;
                        for (q = start; q < end; q += got) {
                                a = (a + xtce_pk_word_at(data, q, end, 8,
                                                         &got)) %
                                    65521;
                                b = (b + a) % 65521;
                        }
                        *out = (b << 16) | a;
                        return 0;
                case XTCE_PK_LUHN:
                case XTCE_PK_VERHOEFF:
                case XTCE_PK_DAMM:
                        /* Decimal digits, one in every 4 bits, counted from
                         * the right for Luhn and Verhoeff. */
                        n = (end - start + 3) / 4;
                        for (k = 0; k < n; ++k) {
                                size_t i = n - 1 - k; /* from the right */
                                uint64_t d = xtce_pk_word_at(
                                        data,
                                        s->kind == XTCE_PK_VERHOEFF
                                                ? start + 4 * i
                                                : start + 4 * k,
                                        end, 4, &got);
                                if (d > 9)
                                        return xtce_pk_fail(
                                                err, XTCE_PK_INVALID_VALUE, f,
                                                NULL);
                                if (s->kind == XTCE_PK_LUHN) {
                                        if (i % 2 == 0) {
                                                d *= 2;
                                                if (d > 9) d -= 9;
                                        }
                                        c += d;
                                } else if (s->kind == XTCE_PK_VERHOEFF) {
                                        c = xtce_pk_verhoeff_d
                                                [c][xtce_pk_verhoeff_p
                                                            [(k + 1) % 8][d]];
                                } else {
                                        c = xtce_pk_damm[c][d];
                                }
                        }
                        if (s->kind == XTCE_PK_LUHN)
                                *out = (10 - c % 10) % 10;
                        else if (s->kind == XTCE_PK_VERHOEFF)
                                *out = xtce_pk_verhoeff_inv[c];
                        else
                                *out = c;
                        return 0;
                case XTCE_PK_CUSTOM:
                        if (!s->custom)
                                return xtce_pk_fail(err, XTCE_PK_NO_ALGORITHM,
                                                    f, NULL);
                        *out = s->custom(data, start, end);
                        return 0;
                case XTCE_PK_XOR:
                        for (q = start; q < end; q += got)
                                c ^= xtce_pk_word_at(data, q, end, s->bits,
                                                     &got);
                        *out = c;
                        return 0;
                case XTCE_PK_PARITY:
                        c = s->odd;
                        for (q = start; q < end; q += got) {
                                w = xtce_pk_word_at(data, q, end, 8, &got);
                                for (; w; w &= w - 1) ++c;
                        }
                        *out = c & 1;
                        return 0;
                default:
                        /* Not from the generator, which writes only the
                         * kinds above: a spec built or damaged by hand. */
                        return xtce_pk_fail(err, XTCE_PK_NO_ALGORITHM, f,
                                            "unknown checksum kind");
        }
}

/* The checksum spec of the bits from start to end of the packet read, into
 * *out. */
static inline int xtce_pk_read_checksum(const xtce_pk_reader* r,
                                        const xtce_pk_checksum_spec* spec,
                                        size_t start, size_t end,
                                        const char* f, uint64_t* out) {
        return xtce_pk_checksum(spec, r->data, start, end, f, r->err, out);
}

/* The end of the packet written so far, in bits. */
static inline size_t xtce_pk_write_packet_end(const xtce_pk_writer* w) {
        return w->len * 8;
}

/** Fills in a checksum field: the checksum of the bits from `start` to
 * `end`, its low `bits` bits.  The position is kept.
 *
 * @param w      The writer.
 * @param spec   The algorithm and its parameters.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param at     The bit the checksum field starts at.
 * @param bits   The checksum field's size in bits.
 * @param le     Whether the checksum field is little endian.
 * @param f      The checksum field, for the error.
 * @return       0, or an error from xtce_pk_checksum or
 *               xtce_pk_write_uint. */
static inline int xtce_pk_patch_checksum(xtce_pk_writer* w,
                                         const xtce_pk_checksum_spec* spec,
                                         size_t start, size_t end, size_t at,
                                         unsigned bits, bool le,
                                         const char* f) {
        uint64_t v;
        size_t pos = w->pos;
        XTCE_PK_TRY(xtce_pk_checksum(spec, w->buf, start, end, f, w->err, &v));
        w->pos = at;
        XTCE_PK_TRY(xtce_pk_write_uint(w, bits, le, v & xtce_pk_mask(bits)));
        w->pos = pos;
        return 0;
}

/** Copies the bytes written from bit `start`, on a byte boundary, to the
 * position: transformed data before its transform, for
 * xtce_pk_patch_transformed_checksum.
 *
 * @param w      The writer.
 * @param start  Where they start, in bits.
 * @param out    Where they go.
 * @param cap    The bytes at `out`.
 * @param n      Filled in with how many there are.
 * @param f      The transformed data, for the error.
 * @return       0, or XTCE_PK_TOO_LONG if there are more than `cap`. */
static inline int xtce_pk_write_copy_out(const xtce_pk_writer* w,
                                         size_t start, uint8_t* out,
                                         size_t cap, size_t* n,
                                         const char* f) {
        size_t a = start / 8, b = (w->pos + 7) / 8, have;
        if (b - a > cap)
                return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
        /* Bits passed over but not written are zeros, as the transform
         * would read them. */
        have = w->len >= b ? b - a : w->len > a ? w->len - a : 0;
        memcpy(out, w->buf + a, have);
        memset(out + have, 0, b - a - have);
        *n = b - a;
        return 0;
}

/** Fills in a checksum field in transformed data with the checksum of bits
 * after that data: puts it in the data's bytes before the transform,
 * transforms them again and writes what that makes in their place, which
 * has to be the same size.  The position is kept.
 *
 * @param w      The writer.
 * @param spec   The algorithm and its parameters.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param plain  The data's bytes before the transform, as
 *               xtce_pk_write_copy_out gave them.
 * @param n      How many there are.
 * @param at     The checksum field's position in `plain`, in bits.
 * @param bits   The checksum field's size in bits.
 * @param le     Whether the checksum field is little endian.
 * @param t      Where the transformed data is, in bits.
 * @param fn     The transform, or NULL if the document gives only the
 *               other direction.
 * @param raw    The data's size on the wire, in bytes.
 * @param cap    The most bytes the transform may make.
 * @param f      The checksum field, for the error.
 * @return       0; an error from xtce_pk_checksum; XTCE_PK_NO_SPACE if the
 *               buffer can't hold the bytes and what the transform makes
 *               after the packet; or XTCE_PK_NOT_INVERTIBLE,
 *               XTCE_PK_INVALID_VALUE, XTCE_PK_TOO_LONG or XTCE_PK_BAD_SIZE
 *               as for xtce_pk_write_transform. */
static inline int xtce_pk_patch_transformed_checksum(
        xtce_pk_writer* w, const xtce_pk_checksum_spec* spec, size_t start,
        size_t end, const uint8_t* plain, size_t n, size_t at, unsigned bits,
        bool le, size_t t, xtce_pk_binary_to_fn fn, size_t raw, size_t cap,
        const char* f) {
        uint64_t v;
        size_t len = w->len, pos = w->pos, m;
        int rc;
        XTCE_PK_TRY(xtce_pk_checksum(spec, w->buf, start, end, f, w->err, &v));
        if (!fn) return xtce_pk_fail(w->err, XTCE_PK_NOT_INVERTIBLE, f, NULL);
        if (len > w->cap || n > w->cap - len || cap > w->cap - len - n)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        /* The bytes go after the packet, so the field is written in them as
         * it was the first time, and what the transform makes after them. */
        memcpy(w->buf + len, plain, n);
        w->len = len + n;
        w->pos = 8 * len + at;
        rc = xtce_pk_write_uint(w, bits, le, v & xtce_pk_mask(bits));
        m = rc ? 0 : fn(w->buf + len, n, w->buf + len + n, cap);
        w->len = len;
        w->pos = pos;
        if (rc) return rc;
        if (m == XTCE_PK_NO_TRANSFORM)
                return xtce_pk_fail(w->err, XTCE_PK_INVALID_VALUE, f, NULL);
        if (m > cap) return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
        if (m != raw) return xtce_pk_fail(w->err, XTCE_PK_BAD_SIZE, f, NULL);
        memmove(w->buf + t / 8, w->buf + len + n, m);
        return 0;
}

/* --- integers
 * ------------------------------------------------------------------- */

enum {
        XTCE_PK_UNSIGNED,
        XTCE_PK_TWOS_COMPLEMENT,
        XTCE_PK_SIGN_MAGNITUDE,
        XTCE_PK_ONES_COMPLEMENT
};

/** Gets the value of a raw integer field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size in bits, 1 to 64.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @return      The field's value; an unsigned field's value as it is. */
static inline int64_t xtce_pk_to_signed(uint64_t raw, unsigned bits, int enc) {
        bool sign = (raw >> (bits - 1)) & 1;
        uint64_t low = raw & xtce_pk_mask(bits - 1);
        switch (enc) {
                case XTCE_PK_TWOS_COMPLEMENT:
                        return (int64_t)(sign && bits < 64
                                                 ? (raw | ~xtce_pk_mask(bits))
                                                 : raw);
                case XTCE_PK_SIGN_MAGNITUDE:
                        return sign ? -(int64_t)low : (int64_t)low;
                case XTCE_PK_ONES_COMPLEMENT:
                        return sign ? -(int64_t)(~raw & xtce_pk_mask(bits - 1))
                                    : (int64_t)low;
        }
        return (int64_t)raw;
}

/** Makes the raw field of an unsigned value.
 *
 * @param v     The value.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the raw field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `v` doesn't fit in `bits`
 *              bits. */
static inline int xtce_pk_from_unsigned(uint64_t v, unsigned bits,
                                        const char* f, xtce_pk_error* err,
                                        uint64_t* out) {
        if (v > xtce_pk_mask(bits))
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        *out = v;
        return 0;
}

/** Makes the raw field of a signed value in an integer encoding.
 *
 * @param v     The value.
 * @param bits  The field's size in bits, 1 to 64.
 * @param enc   The field's integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the raw field, in its low `bits` bits.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the encoding can't hold `v`
 *              in `bits` bits. */
static inline int xtce_pk_from_signed(int64_t v, unsigned bits, int enc,
                                      const char* f, xtce_pk_error* err,
                                      uint64_t* out) {
        uint64_t limit = xtce_pk_mask(bits - 1);
        uint64_t m;
        switch (enc) {
                case XTCE_PK_UNSIGNED:
                        if (v < 0)
                                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE,
                                                    f, NULL);
                        return xtce_pk_from_unsigned((uint64_t)v, bits, f, err,
                                                     out);
                case XTCE_PK_TWOS_COMPLEMENT:
                        if (v < -(int64_t)limit - 1 ||
                            (v > 0 && (uint64_t)v > limit)) {
                                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE,
                                                    f, NULL);
                        }
                        *out = (uint64_t)v & xtce_pk_mask(bits);
                        return 0;
        }
        m = v < 0 ? (uint64_t)0 - (uint64_t)v : (uint64_t)v;
        if (m > limit) return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (v >= 0) {
                *out = m;
        } else if (enc == XTCE_PK_SIGN_MAGNITUDE) {
                *out = ((uint64_t)1 << (bits - 1)) | m;
        } else {
                *out = ~m & xtce_pk_mask(bits);
        }
        return 0;
}

static inline double xtce_pk_int_to_double(uint64_t raw, unsigned bits,
                                           int enc) {
        if (enc == XTCE_PK_UNSIGNED) return (double)raw;
        return (double)xtce_pk_to_signed(raw, bits, enc);
}

/* How a value is rounded to an integer: half away from zero (tcs-xtce's
 * rounding:half-away); half up, towards +infinity, with negatives made 0
 * for an unsigned integer, as Java's Math.round and Yamcs's calibrators
 * do; or towards zero, as a Java cast does. */
#define XTCE_PK_ROUND_HALF_AWAY 0
#define XTCE_PK_ROUND_HALF_UP 1
#define XTCE_PK_ROUND_TRUNC 2

/** Rounds a value to an integer.
 *
 * @param x         The value.
 * @param mode      How: XTCE_PK_ROUND_HALF_AWAY, XTCE_PK_ROUND_HALF_UP or
 *                  XTCE_PK_ROUND_TRUNC.
 * @param unsigned_ Whether the integer is unsigned, which makes a finite
 *                  negative value 0 with XTCE_PK_ROUND_HALF_UP.
 * @return          The integer, as a double; an infinity or NaN stays
 *                  one. */
static inline double xtce_pk_rounded(double x, int mode, bool unsigned_) {
        double i;
        if (mode == XTCE_PK_ROUND_TRUNC) return trunc(x);
        if (mode != XTCE_PK_ROUND_HALF_UP) return round(x);
        if (unsigned_ && isfinite(x) && x < 0) return 0.0;
        i = floor(x);
        return x - i >= 0.5 ? i + 1.0 : i;
}

/** Rounds an engineering value to a raw integer field.
 *
 * @param x     The engineering value, after any inverse calibrator.
 * @param bits  The field's size in bits, 1 to 64.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param mode  How it is rounded (see xtce_pk_rounded).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the raw field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE unless the field holds the
 *              rounded value. */
static inline int xtce_pk_double_to_int(double x, unsigned bits, int enc,
                                        int mode, const char* f,
                                        xtce_pk_error* err, uint64_t* out) {
        double r = xtce_pk_rounded(x, mode, enc == XTCE_PK_UNSIGNED);
        if (!isfinite(r) || fabs(r) >= 18446744073709551616.0)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (enc == XTCE_PK_UNSIGNED) {
                if (r < 0)
                        return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
                return xtce_pk_from_unsigned((uint64_t)r, bits, f, err, out);
        }
        if (r < -9223372036854775808.0 || r >= 9223372036854775808.0) {
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        }
        return xtce_pk_from_signed((int64_t)r, bits, enc, f, err, out);
}

/** Gets the value of a BCD field.  Packed BCD has a decimal digit in every
 * 4 bits, and (unpacked) BCD one in the low 4 bits of every byte, whose
 * high 4 bits are zero; the first digit is the most significant.
 *
 * @param raw     The field, in its low `bits` bits.
 * @param bits    The field's size in bits.
 * @param packed  Whether it is packed BCD.
 * @param f       The field, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with the value.
 * @return        0, or XTCE_PK_INVALID_VALUE for any bits that are not
 *                BCD. */
static inline int xtce_pk_bcd_decode(uint64_t raw, unsigned bits, bool packed,
                                     const char* f, xtce_pk_error* err,
                                     uint64_t* out) {
        unsigned width = packed ? 4 : 8, shift = bits;
        uint64_t v = 0;
        while (shift >= width) {
                uint64_t d;
                shift -= width;
                d = (raw >> shift) & xtce_pk_mask(width);
                if (d > 9)
                        return xtce_pk_fail(err, XTCE_PK_INVALID_VALUE, f,
                                            NULL);
                v = v * 10 + d;
        }
        *out = v;
        return 0;
}

/** Makes the BCD field holding a value, as xtce_pk_bcd_decode reads it.
 *
 * @param v       The value.
 * @param bits    The field's size in bits.
 * @param packed  Whether it is packed BCD.
 * @param f       The field, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with the field.
 * @return        0, or XTCE_PK_OUT_OF_RANGE unless the field's digits
 *                hold `v`. */
static inline int xtce_pk_bcd_encode(uint64_t v, unsigned bits, bool packed,
                                     const char* f, xtce_pk_error* err,
                                     uint64_t* out) {
        unsigned width = packed ? 4 : 8, digits = bits / width, i;
        uint64_t limit = 1, raw = 0;
        for (i = 0; i < digits && i < 19; ++i) limit *= 10;
        if (digits < 20 && v >= limit)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        for (i = 0; i < digits; ++i) {
                raw |= (v % 10) << (i * width);
                v /= 10;
        }
        *out = raw;
        return 0;
}

/** Rounds a calibrated value to an integer in a range.
 *
 * @param y     The calibrated value.
 * @param lo    The smallest integer allowed; one of 0 or more is unsigned.
 * @param lim   The integer just above the largest allowed.
 * @param mode  How it is rounded (see xtce_pk_rounded).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the rounded value.
 * @return      0, or XTCE_PK_OUT_OF_RANGE unless it is from `lo` up to but
 *              not including `lim`. */
static inline int xtce_pk_round_to_int(double y, double lo, double lim,
                                       int mode, const char* f,
                                       xtce_pk_error* err, double* out) {
        double r = xtce_pk_rounded(y, mode, lo >= 0);
        if (!(r >= lo && r < lim))
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        *out = r;
        return 0;
}

/* Three-way comparisons of integers of different signedness. */
static inline int xtce_pk_cmp_u(uint64_t a, uint64_t b) {
        return a < b ? -1 : a > b;
}
static inline int xtce_pk_cmp_i(int64_t a, int64_t b) {
        return a < b ? -1 : a > b;
}
/* Three-way comparisons of a signed and an unsigned value. */
static inline int xtce_pk_cmp_iu(int64_t a, uint64_t b) {
        return a < 0 ? -1 : xtce_pk_cmp_u((uint64_t)a, b);
}
static inline int xtce_pk_cmp_ui(uint64_t a, int64_t b) {
        return -xtce_pk_cmp_iu(b, a);
}

/* --- integers of more than 64 bits -------------------------------------------
 *
 * They are tcsxtce-bnum.h integers: generated structs of `bytes`, least
 * significant first and two's complement when signed, of 16 bytes up to
 * 128 bits and of whole bytes beyond.  A raw field of `bits` bits is held
 * the same way, unsigned. */

/* The bytes of a 64-bit integer, to compare it with a wider one. */
typedef struct xtce_pk_le64 {
        uint8_t bytes[8];
} xtce_pk_le64;

static inline xtce_pk_le64 xtce_pk_le64_u(uint64_t v) {
        xtce_pk_le64 r;
        xtce_bn_from_u64(r.bytes, 8, v);
        return r;
}

static inline xtce_pk_le64 xtce_pk_le64_i(int64_t v) {
        xtce_pk_le64 r;
        xtce_bn_from_i64(r.bytes, 8, v);
        return r;
}

/* The significance of the lowest bit of group `j`, of `len` bits, of a
 * field of `bits` bits, the groups before which have `done` bits. */
static inline unsigned xtce_pk_group_shift(unsigned bits, unsigned done,
                                           unsigned len, unsigned j,
                                           int order, const uint8_t* list) {
        if (order == XTCE_PK_BIG) return bits - done - len;
        if (order == XTCE_PK_LITTLE) return done;
        return 8u * list[j];
}

/** Reads an unsigned field of more than 64 bits, in the bit and byte order
 * that xtce_pk_read_ordered reads.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, at most 8 * `n`.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes;
 *               otherwise unused and may be NULL.
 * @param f      The field, for the error.
 * @param out    Filled in with the field, least significant byte first.
 * @param n      The size of `out` in bytes.
 * @return       0, or XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_wide(xtce_pk_reader* r, unsigned bits,
                                    bool lsb, int order, const uint8_t* list,
                                    const char* f, uint8_t* out, size_t n) {
        unsigned done = 0, j = 0;
        size_t q;
        XTCE_PK_TRY(xtce_pk_read_need(r, bits, f));
        memset(out, 0, n);
        q = r->pos;
        while (done < bits) {
                unsigned len = bits - done < 8 ? bits - done : 8, i;
                unsigned at = xtce_pk_group_shift(bits, done, len, j, order,
                                                  list);
                for (i = 0; i < len; ++i) {
                        size_t p = q + i;
                        unsigned bit = (r->data[p / 8] >> (7 - p % 8)) & 1;
                        /* The group's first bit is its least significant
                         * when lsb. */
                        unsigned k = at + (lsb ? i : len - 1 - i);
                        out[k / 8] = (uint8_t)(out[k / 8] | bit << (k % 8));
                }
                q += len;
                done += len;
                ++j;
        }
        r->pos = q;
        xtce_pk_read_moved(r);
        return 0;
}

/** Writes the low bits of a wide integer in the order xtce_pk_read_wide
 * reads.
 *
 * @param w      The writer.
 * @param bits   The field's size in bits.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes;
 *               otherwise unused and may be NULL.
 * @param v      The integer, least significant byte first, of at least
 *               `bits` bits.
 * @return       0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_wide(xtce_pk_writer* w, unsigned bits,
                                     bool lsb, int order, const uint8_t* list,
                                     const uint8_t* v) {
        size_t end = (w->pos + bits + 7) / 8, q = w->pos;
        unsigned done = 0, j = 0;
        if (end > w->cap)
                return xtce_pk_fail(w->err, XTCE_PK_NO_SPACE, "packet", NULL);
        if (w->len < end) {
                memset(w->buf + w->len, 0, end - w->len);
                w->len = end;
        }
        while (done < bits) {
                unsigned len = bits - done < 8 ? bits - done : 8, i;
                unsigned at = xtce_pk_group_shift(bits, done, len, j, order,
                                                  list);
                for (i = 0; i < len; ++i) {
                        unsigned k = at + (lsb ? i : len - 1 - i);
                        unsigned bit = (v[k / 8] >> (k % 8)) & 1;
                        unsigned sh = 7 - (unsigned)((q + i) % 8);
                        uint8_t* b = &w->buf[(q + i) / 8];
                        *b = (uint8_t)((*b & ~(1u << sh)) | (bit << sh));
                }
                q += len;
                done += len;
                ++j;
        }
        w->pos = q;
        return 0;
}

/* Clears the bits of the `n`-byte integer at `v` from bit `k` up. */
static inline void xtce_pk_wide_keep(uint8_t* v, size_t n, unsigned k) {
        unsigned drop = (unsigned)(8 * n) - k;
        xtce_bn_unbounded_shl(v, v, n, drop);
        xtce_bn_unbounded_shr(v, v, n, false, drop);
}

/** Converts a wide raw field to its value in place, as xtce_pk_to_signed
 * does.
 *
 * @param v     The raw field, least significant byte first; replaced by
 *              its value, two's complement.
 * @param n     The size of `v` in bytes.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on). */
static inline void xtce_pk_wide_to_signed(uint8_t* v, size_t n, unsigned bits,
                                          int enc) {
        unsigned k = (unsigned)(8 * n) - bits;
        if (enc == XTCE_PK_UNSIGNED || !xtce_bn_bit(v, n, bits - 1)) return;
        if (enc == XTCE_PK_TWOS_COMPLEMENT) {
                xtce_bn_wrapping_shl(v, v, n, k);
                xtce_bn_wrapping_shr(v, v, n, true, k);
                return;
        }
        if (enc == XTCE_PK_ONES_COMPLEMENT) xtce_bn_not(v, v, n);
        xtce_pk_wide_keep(v, n, bits - 1);
        xtce_bn_wrapping_neg(v, v, n);
}

/* Checks that the unsigned integer in the `n` bytes at `v` fits in `bits`
 * bits. */
static inline int xtce_pk_wide_from_unsigned(const uint8_t* v, size_t n,
                                             unsigned bits, const char* f,
                                             xtce_pk_error* err) {
        if (xtce_bn_bit_width(v, n) > bits)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        return 0;
}

/** Converts a wide signed value to its raw field in place, as
 * xtce_pk_from_signed does.
 *
 * @param v     The value, two's complement, least significant byte
 *              first; replaced by the raw field.
 * @param n     The size of `v` in bytes.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the encoding can't hold the
 *              value in `bits` bits. */
static inline int xtce_pk_wide_from_signed(uint8_t* v, size_t n,
                                           unsigned bits, int enc,
                                           const char* f, xtce_pk_error* err) {
        bool neg = xtce_bn_is_negative(v, n, true);
        unsigned top = (unsigned)(8 * n) - bits + 1;
        if (enc == XTCE_PK_UNSIGNED) {
                if (neg)
                        return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f,
                                            NULL);
                return xtce_pk_wide_from_unsigned(v, n, bits, f, err);
        }
        if (enc == XTCE_PK_TWOS_COMPLEMENT) {
                /* It fits if the bits from its sign bit up are all the
                 * same. */
                if ((neg ? xtce_bn_leading_ones(v, n)
                         : xtce_bn_leading_zeros(v, n)) < top)
                        return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f,
                                            NULL);
                xtce_pk_wide_keep(v, n, bits);
                return 0;
        }
        xtce_bn_unsigned_abs(v, v, n, true);
        if (xtce_bn_leading_zeros(v, n) < top)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (!neg) return 0;
        if (enc == XTCE_PK_SIGN_MAGNITUDE) {
                xtce_bn_set_bit(v, n, bits - 1, true);
        } else {
                xtce_bn_not(v, v, n);
                xtce_pk_wide_keep(v, n, bits);
        }
        return 0;
}

/** xtce_pk_int_to_double for a raw field of more than 64 bits: rounded to
 * the nearest double, ties to even, as bnum converts.
 *
 * @param raw      The raw field, least significant byte first.
 * @param n        The bytes at `raw` and at `scratch`.
 * @param bits     The bits of the field.
 * @param enc      Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param scratch  Room for the field's value, `n` bytes.
 * @return         The value as a double. */
static inline double xtce_pk_wide_to_double(const uint8_t* raw, size_t n,
                                            unsigned bits, int enc,
                                            uint8_t* scratch) {
        if (enc == XTCE_PK_UNSIGNED) return xtce_bn_to_f64(raw, n, false);
        memcpy(scratch, raw, n);
        xtce_pk_wide_to_signed(scratch, n, bits, enc);
        return xtce_bn_to_f64(scratch, n, true);
}

/** xtce_pk_double_to_int for a raw field of more than 64 bits: rounds an
 * engineering value to the field.
 *
 * @param x     The engineering value, after any inverse calibrator.
 * @param bits  The bits of the field.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param mode  How it is rounded (see xtce_pk_rounded).
 * @param f     The field's name, for errors.
 * @param err   Where an error is described.
 * @param out   The raw field, least significant byte first.
 * @param n     The bytes at `out`.
 * @return      0, or XTCE_PK_OUT_OF_RANGE (after filling in `err`) unless
 *              the field holds the rounded value. */
static inline int xtce_pk_double_to_wide(double x, unsigned bits, int enc,
                                         int mode, const char* f,
                                         xtce_pk_error* err, uint8_t* out,
                                         size_t n) {
        double r = xtce_pk_rounded(x, mode, enc == XTCE_PK_UNSIGNED);
        /* 2 to the power of the bits in `n` bytes, past any double from
         * 1024. */
        double lim = 8 * n < 1024 ? ldexp(1.0, (int)(8 * n)) : INFINITY;
        if (!isfinite(r))
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (enc == XTCE_PK_UNSIGNED) {
                if (r < 0 || r >= lim)
                        return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
                xtce_bn_from_f64(out, n, false, r);
                return xtce_pk_wide_from_unsigned(out, n, bits, f, err);
        }
        if (r < -lim / 2 || r >= lim / 2)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        xtce_bn_from_f64(out, n, true, r);
        return xtce_pk_wide_from_signed(out, n, bits, enc, f, err);
}

/** xtce_pk_bcd_decode for a raw field of more than 64 bits, in place.
 *
 * @param v        The raw field, least significant byte first; replaced
 *                 by its value.
 * @param n        The size of `v` and of `scratch` in bytes.
 * @param bits     The field's size in bits.
 * @param packed   Whether it is packed BCD.
 * @param f        The field, for the error.
 * @param err      The error to fill in, or NULL.
 * @param scratch  Working room, `n` bytes.
 * @return         0, or XTCE_PK_INVALID_VALUE for any bits that are not
 *                 BCD. */
static inline int xtce_pk_wide_bcd_decode(uint8_t* v, size_t n,
                                          unsigned bits, bool packed,
                                          const char* f, xtce_pk_error* err,
                                          uint8_t* scratch) {
        unsigned width = packed ? 4 : 8, shift = bits;
        memcpy(scratch, v, n);
        memset(v, 0, n);
        while (shift >= width) {
                unsigned d = 0, i;
                shift -= width;
                for (i = 0; i < width; ++i)
                        d |= (unsigned)xtce_bn_bit(scratch, n, shift + i) << i;
                if (d > 9)
                        return xtce_pk_fail(err, XTCE_PK_INVALID_VALUE, f,
                                            NULL);
                (void)xtce_bn_mul_small(v, v, n, 10, d);
        }
        return 0;
}

/** xtce_pk_bcd_encode for an unsigned value of more than 64 bits, in
 * place.
 *
 * @param v        The value, least significant byte first; replaced by
 *                 the BCD field.
 * @param n        The size of `v` and of `scratch` in bytes.
 * @param bits     The field's size in bits.
 * @param packed   Whether it is packed BCD.
 * @param f        The field, for the error.
 * @param err      The error to fill in, or NULL.
 * @param scratch  Working room, `n` bytes.
 * @return         0, or XTCE_PK_OUT_OF_RANGE unless the field's digits
 *                 hold the value. */
static inline int xtce_pk_wide_bcd_encode(uint8_t* v, size_t n,
                                          unsigned bits, bool packed,
                                          const char* f, xtce_pk_error* err,
                                          uint8_t* scratch) {
        unsigned width = packed ? 4 : 8, i, k;
        memcpy(scratch, v, n);
        memset(v, 0, n);
        for (i = 0; i < bits / width; ++i) {
                uint32_t d = xtce_bn_div_small(scratch, scratch, n, 10);
                for (k = 0; k < 4; ++k)
                        if ((d >> k) & 1)
                                xtce_bn_set_bit(v, n, i * width + k, true);
        }
        /* Whatever is left is more than the digits hold. */
        if (!xtce_bn_is_zero(scratch, n))
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        return 0;
}

/* --- floats
 * ----------------------------------------------------------------------- */

/** Gets the value of a raw IEEE 754 binary32 or binary64 field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  32, or anything else for 64.
 * @return      The value. */
static inline double xtce_pk_float_from_raw(uint64_t raw, unsigned bits) {
        if (bits == 32) {
                uint32_t u = (uint32_t)raw;
                float v;
                memcpy(&v, &u, 4);
                return v;
        } else {
                double v;
                memcpy(&v, &raw, 8);
                return v;
        }
}

/** Makes the raw IEEE 754 binary32 or binary64 field of a value.
 *
 * @param x     The value; for 32 bits it is rounded to nearest, ties to
 *              even, as Rust's `as f32` does.
 * @param bits  32, or anything else for 64.
 * @return      The raw field, in its low `bits` bits. */
static inline uint64_t xtce_pk_float_to_raw(double x, unsigned bits) {
        if (bits == 32) {
                /* Like Rust's `as f32`: round to nearest, ties to even.  Finite
                 * values from half an ulp above FLT_MAX (0x1.ffffffp+127) up
                 * round to infinity; smaller ones above FLT_MAX round to
                 * FLT_MAX.  Both are handled here because converting an
                 * out-of-range double to float is undefined in C. */
                float v;
                if (isfinite(x) && fabs(x) >= 0x1.ffffffp+127) {
                        v = x > 0 ? INFINITY : -INFINITY;
                } else if (isfinite(x) && fabs(x) > FLT_MAX) {
                        v = x > 0 ? FLT_MAX : -FLT_MAX;
                } else {
                        v = (float)x;
                }
                uint32_t u;
                memcpy(&u, &v, 4);
                return u;
        } else {
                uint64_t u;
                memcpy(&u, &x, 8);
                return u;
        }
}

/* Floating-point encodings of XTCE's FloatDataEncoding: IEEE 754 (16, 32, 64,
 * 80 or 128 bits), MIL-STD-1750A (32 or 48), DEC (32 for F_floating, 64 for
 * D_floating), IBM hexadecimal (32, 64 or 128) and TI TMS320C3x (16, 32 or
 * 40).  Raw values of more than 64 bits are passed as (hi, lo). */
enum {
        XTCE_PK_IEEE = 0,
        XTCE_PK_MIL1750A,
        XTCE_PK_DEC,
        XTCE_PK_IBM,
        XTCE_PK_TI,
};

/** Counts the leading zero bits of a value.
 *
 * @param v  The value.
 * @return   The number of leading zero bits, 64 for 0. */
static inline int xtce_pk_clz64(uint64_t v) {
        int n = 0;
        if (!v) return 64;
        while (!(v >> 63)) {
                v <<= 1;
                ++n;
        }
        return n;
}

/** Divides by a power of two, rounding to the nearest integer, ties to
 * even.
 *
 * @param m       The value to divide.
 * @param shift   The power of two; when negative, `m` is multiplied by
 *                2^-`shift` instead.
 * @param sticky  Whether nonzero bits follow `m`, which breaks a tie
 *                upwards.
 * @return        `m` / 2^`shift`, rounded; 0 when `shift` is more than 64. */
static inline uint64_t xtce_pk_round_shift(uint64_t m, int shift,
                                           bool sticky) {
        uint64_t q, r, half;
        if (shift <= 0) return m << -shift;
        if (shift > 64) return 0;
        if (shift == 64) {
                q = 0;
                r = m;
                half = (uint64_t)1 << 63;
        } else {
                q = m >> shift;
                r = m & xtce_pk_mask((unsigned)shift);
                half = (uint64_t)1 << (shift - 1);
        }
        return q + (r > half || (r == half && (sticky || (q & 1))));
}

/** Makes the double nearest (-1)^`neg` * (`m` + a fraction if `sticky`) *
 * 2^`e`, ties to even.
 *
 * @param neg     Whether the value is negative.
 * @param m       Its significand.
 * @param e       The power of two it is scaled by.
 * @param sticky  Whether a nonzero fraction follows `m`.
 * @return        The double, infinite when too large and a signed zero
 *                when `m` is 0. */
static inline double xtce_pk_make_double(bool neg, uint64_t m, int e,
                                         bool sticky) {
        double sign = neg ? -1.0 : 1.0, d;
        int top, low;
        uint64_t q, bits;
        if (!m) return 0.0 * sign;
        top = e + 63 - xtce_pk_clz64(m); /* m * 2^e < 2^(top + 1) */
        if (top > 1023) return HUGE_VAL * sign;
        low = (top > -1022 ? top : -1022) - 52;
        q = xtce_pk_round_shift(m, low - e, sticky);
        if (q >> 53) {
                q >>= 1;
                ++low;
        }
        if (!(q >> 52)) {
                bits = q; /* subnormal */
        } else {
                int biased = low + 52 + 1023;
                if (biased >= 2047) return HUGE_VAL * sign;
                bits = ((uint64_t)biased << 52) | (q & xtce_pk_mask(52));
        }
        memcpy(&d, &bits, 8);
        return d * sign;
}

/** xtce_pk_make_double for a 128-bit significand.
 *
 * @param neg  Whether the value is negative.
 * @param hi   The significand's high 64 bits.
 * @param lo   Its low 64 bits.
 * @param e    The power of two it is scaled by.
 * @return     The nearest double, ties to even. */
static inline double xtce_pk_make_double128(bool neg, uint64_t hi,
                                            uint64_t lo, int e) {
        int n;
        if (!hi) return xtce_pk_make_double(neg, lo, e, false);
        n = 64 - xtce_pk_clz64(hi); /* the top 64 bits, and a sticky bit */
        if (n == 64)
                return xtce_pk_make_double(neg, hi, e + 64, lo != 0);
        return xtce_pk_make_double(neg, (hi << (64 - n)) | (lo >> n), e + n,
                                   (lo & xtce_pk_mask((unsigned)n)) != 0);
}

/** Splits a finite nonzero double into a 53-bit significand and an
 * exponent: |`x`| == `m` * 2^`e`.
 *
 * @param x      The value, finite and not zero.
 * @param m      Filled in with the significand, with its bit 52 set.
 * @param e      Filled in with the exponent.
 * @param power  Filled in with whether |`x`| is a power of two. */
static inline void xtce_pk_magnitude(double x, uint64_t* m, int* e,
                                     bool* power) {
        uint64_t b;
        int exp, shift;
        memcpy(&b, &x, 8);
        exp = (int)((b >> 52) & 0x7ff);
        *m = b & xtce_pk_mask(52);
        if (exp) {
                *m |= (uint64_t)1 << 52;
                *e = exp - 1075;
        } else {
                *e = -1074;
        }
        shift = xtce_pk_clz64(*m) - 11; /* to 53 bits */
        *m <<= shift;
        *e -= shift;
        *power = *m == (uint64_t)1 << 52;
}

static inline int64_t xtce_pk_sign_extend(uint64_t v, unsigned bits) {
        return (v >> (bits - 1)) & 1 ? (int64_t)(v | ~xtce_pk_mask(bits))
                                      : (int64_t)v;
}

/** Gets the value of an IEEE 754 binary float field, rounded to the
 * nearest double.
 *
 * @param hi    For 80 bits, the sign and exponent in its low 16 bits; for
 *              128, the high 64 bits of the field; otherwise unused.
 * @param lo    The rest of the field: the significand of an 80-bit field,
 *              the low 64 bits of a 128-bit one, or all of a smaller one.
 * @param bits  The field's size: 16, 32, 64, 80 or 128.
 * @return      The value, which may be infinite or NaN. */
static inline double xtce_pk_ieee_decode(uint64_t hi, uint64_t lo,
                                         unsigned bits) {
        unsigned ebits = bits == 16 ? 5 : bits == 32 ? 8 : bits == 64 ? 11 : 15;
        unsigned fbits = bits == 16 ? 10 : bits == 32 ? 23 : 52;
        int bias = (1 << (ebits - 1)) - 1, exp;
        bool neg;
        uint64_t frac;
        if (bits == 80) {
                neg = (hi >> 15) & 1;
                exp = (int)(hi & 0x7fff);
                if (exp == 0x7fff) {
                        if (lo & xtce_pk_mask(63)) return NAN;
                        return neg ? -HUGE_VAL : HUGE_VAL;
                }
                return xtce_pk_make_double(neg, lo, (exp ? exp : 1) - bias - 63,
                                           false);
        }
        if (bits == 128) {
                uint64_t fhi = hi & xtce_pk_mask(48);
                neg = hi >> 63;
                exp = (int)((hi >> 48) & 0x7fff);
                if (exp == 0x7fff) {
                        if (fhi || lo) return NAN;
                        return neg ? -HUGE_VAL : HUGE_VAL;
                }
                if (exp) fhi |= (uint64_t)1 << 48;
                return xtce_pk_make_double128(neg, fhi, lo,
                                              (exp ? exp : 1) - bias - 112);
        }
        neg = (lo >> (bits - 1)) & 1;
        exp = (int)((lo >> fbits) & xtce_pk_mask(ebits));
        frac = lo & xtce_pk_mask(fbits);
        if (exp == (1 << ebits) - 1) {
                if (frac) return NAN;
                return neg ? -HUGE_VAL : HUGE_VAL;
        }
        if (!exp) return xtce_pk_make_double(neg, frac, 1 - bias - (int)fbits,
                                             false);
        return xtce_pk_make_double(neg, frac | ((uint64_t)1 << fbits),
                                   exp - bias - (int)fbits, false);
}

/** Makes the IEEE 754 binary float field nearest a double, ties to even,
 * overflowing to infinity.
 *
 * @param x     The value.
 * @param bits  The field's size: 16, 32, 64, 80 or 128.
 * @param hi    Filled in as xtce_pk_ieee_decode takes `hi`.
 * @param lo    Filled in as xtce_pk_ieee_decode takes `lo`. */
static inline void xtce_pk_ieee_encode(double x, unsigned bits, uint64_t* hi,
                                       uint64_t* lo) {
        uint64_t m, q;
        int e, low, p, bias, top;
        unsigned ebits, fbits;
        bool power, neg = signbit(x) != 0;
        *hi = *lo = 0;
        if (bits == 80 || bits == 128) {
                /* Every double is a normal number in these formats. */
                uint64_t sign = neg ? 0x8000 : 0, biased;
                if (bits == 128) sign <<= 48;
                if (isnan(x)) {
                        if (bits == 80) {
                                *hi = 0x7fff | sign;
                                *lo = (uint64_t)3 << 62;
                        } else {
                                *hi = sign | ((uint64_t)0x7fff << 48) |
                                      ((uint64_t)1 << 47);
                        }
                        return;
                }
                if (isinf(x)) {
                        if (bits == 80) {
                                *hi = 0x7fff | sign;
                                *lo = (uint64_t)1 << 63;
                        } else {
                                *hi = sign | ((uint64_t)0x7fff << 48);
                        }
                        return;
                }
                if (x == 0) {
                        *hi = sign;
                        return;
                }
                xtce_pk_magnitude(x, &m, &e, &power);
                biased = (uint64_t)(e + 52 + 16383);
                if (bits == 80) {
                        *hi = sign | biased;
                        *lo = m << 11;
                } else {
                        m &= xtce_pk_mask(52); /* the fraction, 112 bits */
                        *hi = sign | (biased << 48) | (m >> 4);
                        *lo = m << 60;
                }
                return;
        }
        ebits = bits == 16 ? 5 : bits == 32 ? 8 : 11;
        fbits = bits == 16 ? 10 : bits == 32 ? 23 : 52;
        top = (1 << ebits) - 1;
        if (isnan(x)) {
                *lo = ((uint64_t)neg << (bits - 1)) | ((uint64_t)top << fbits) |
                      ((uint64_t)1 << (fbits - 1));
                return;
        }
        if (isinf(x)) {
                *lo = ((uint64_t)neg << (bits - 1)) | ((uint64_t)top << fbits);
                return;
        }
        if (x == 0) {
                *lo = (uint64_t)neg << (bits - 1);
                return;
        }
        bias = (1 << (ebits - 1)) - 1;
        p = (int)fbits + 1;
        xtce_pk_magnitude(x, &m, &e, &power);
        low = (e + 52 > 1 - bias ? e + 52 : 1 - bias) - (p - 1);
        q = xtce_pk_round_shift(m, low - e, false);
        if (q >> p) {
                q >>= 1;
                ++low;
        }
        *lo = (uint64_t)neg << (bits - 1);
        if (!(q >> (p - 1))) {
                *lo |= q; /* subnormal */
                return;
        }
        if (low + p - 1 + bias >= top) {
                *lo |= (uint64_t)top << fbits;
                return;
        }
        *lo |= ((uint64_t)(low + p - 1 + bias) << fbits) |
               (q & xtce_pk_mask(fbits));
}

/** Gets the value of a MIL-STD-1750A float field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 32, or anything else for 48.
 * @return      The value, rounded to the nearest double. */
static inline double xtce_pk_mil1750a_decode(uint64_t raw, unsigned bits) {
        uint64_t mant;
        unsigned mbits = bits == 32 ? 24 : 40;
        int64_t m, exp;
        if (bits == 32) {
                mant = raw >> 8;
                exp = xtce_pk_sign_extend(raw & 0xff, 8);
        } else {
                mant = ((raw >> 24) << 16) | (raw & 0xffff);
                exp = xtce_pk_sign_extend((raw >> 16) & 0xff, 8);
        }
        m = xtce_pk_sign_extend(mant, mbits);
        return xtce_pk_make_double(m < 0, m < 0 ? (uint64_t)-m : (uint64_t)m,
                                   (int)exp - (int)(mbits - 1), false);
}

/** Makes the MIL-STD-1750A float field nearest a value, encoding values
 * too small to normalize unnormalized.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, or anything else for 48.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
static inline int xtce_pk_mil1750a_encode(double x, unsigned bits,
                                          const char* f, xtce_pk_error* err,
                                          uint64_t* out) {
        unsigned mbits = bits == 32 ? 24 : 40;
        int fb = (int)mbits - 1, e, top, exp;
        uint64_t m, mag, mant;
        bool power;
        *out = 0;
        if (x == 0) return 0;
        xtce_pk_magnitude(x, &m, &e, &power);
        top = e + 52;
        if (x > 0) {
                exp = top + 1;
                mag = xtce_pk_round_shift(m, exp - fb - e, false);
                if (mag == (uint64_t)1 << fb) {
                        mag >>= 1;
                        ++exp;
                }
                mant = mag;
        } else {
                /* Negative mantissas are normalized to [-1, -1/2). */
                exp = power ? top : top + 1;
                mag = xtce_pk_round_shift(m, exp - fb - e, false);
                if (mag == (uint64_t)1 << (fb - 1)) {
                        mag = (uint64_t)1 << fb;
                        --exp;
                }
                mant = 0 - mag;
        }
        if (exp > 127) return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (exp < -128) {
                /* Too small to normalize: unnormalized at the smallest
                 * exponent. */
                exp = -128;
                mag = xtce_pk_round_shift(m, exp - fb - e, false);
                mant = x > 0 ? mag : 0 - mag;
        }
        mant &= xtce_pk_mask(mbits);
        if (bits == 32)
                *out = (mant << 8) | ((uint64_t)exp & 0xff);
        else
                *out = ((mant >> 16) << 24) | (((uint64_t)exp & 0xff) << 16) |
                       (mant & 0xffff);
        return 0;
}

/** Gets the value of a DEC float field (F_floating or D_floating).
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 32, or anything else for 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value, rounded to the nearest double.
 * @return      0, or XTCE_PK_INVALID_VALUE for a reserved operand. */
static inline int xtce_pk_dec_decode(uint64_t raw, unsigned bits,
                                     const char* f, xtce_pk_error* err,
                                     double* out) {
        unsigned fb = bits == 32 ? 23 : 55;
        bool neg = (raw >> (bits - 1)) & 1;
        int exp = (int)((raw >> fb) & 0xff);
        if (!exp) {
                if (neg) /* a reserved operand */
                        return xtce_pk_fail(err, XTCE_PK_INVALID_VALUE, f,
                                            NULL);
                *out = 0.0;
                return 0;
        }
        *out = xtce_pk_make_double(
                neg, (raw & xtce_pk_mask(fb)) | ((uint64_t)1 << fb),
                exp - 129 - (int)fb, false);
        return 0;
}

/** Makes the DEC float field nearest a value; values too small for it
 * are zero.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, or anything else for 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
static inline int xtce_pk_dec_encode(double x, unsigned bits, const char* f,
                                     xtce_pk_error* err, uint64_t* out) {
        int fb = bits == 32 ? 23 : 55, e, top, exp;
        uint64_t m, q;
        bool power;
        *out = 0;
        if (x == 0) return 0;
        xtce_pk_magnitude(x, &m, &e, &power);
        top = e + 52;
        q = xtce_pk_round_shift(m, top - fb - e, false);
        if (q >> (fb + 1)) {
                q >>= 1;
                ++top;
        }
        exp = top + 129;
        if (exp > 255) return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (exp < 1) return 0;
        *out = ((uint64_t)(x < 0) << (bits - 1)) | ((uint64_t)exp << fb) |
               (q - ((uint64_t)1 << fb));
        return 0;
}

/** Gets the value of an IBM hexadecimal float field.
 *
 * @param hi    For 128 bits, the field's high 64 bits; otherwise unused.
 * @param lo    The field's low 64 bits, or all of a smaller one.
 * @param bits  The field's size: 32, 64 or 128.
 * @return      The value, rounded to the nearest double. */
static inline double xtce_pk_ibm_decode(uint64_t hi, uint64_t lo,
                                        unsigned bits) {
        uint64_t m56 = xtce_pk_mask(56);
        if (bits == 128) {
                bool neg = hi >> 63;
                int exp = (int)((hi >> 56) & 0x7f);
                /* The 112-bit fraction: 56 bits from each half. */
                uint64_t fhi = (hi & m56) >> 8;
                uint64_t flo = ((hi & 0xff) << 56) | (lo & m56);
                return xtce_pk_make_double128(neg, fhi, flo,
                                              4 * (exp - 64) - 112);
        } else {
                bool neg = (lo >> (bits - 1)) & 1;
                int exp = (int)((lo >> (bits - 8)) & 0x7f);
                return xtce_pk_make_double(neg, lo & xtce_pk_mask(bits - 8),
                                           4 * (exp - 64) - (int)(bits - 8),
                                           false);
        }
}

/** Makes the IBM hexadecimal float field nearest a value, encoding values
 * too small to normalize unnormalized.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, 64 or 128.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param hi    Filled in with a 128-bit field's high 64 bits, else 0.
 * @param lo    Filled in with the field's low 64 bits.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
static inline int xtce_pk_ibm_encode(double x, unsigned bits, const char* f,
                                     xtce_pk_error* err, uint64_t* hi,
                                     uint64_t* lo) {
        int fb = bits == 128 ? 112 : (int)bits - 8, e, h, exp, shift;
        uint64_t m, sign;
        bool power;
        *hi = *lo = 0;
        if (x == 0) return 0;
        xtce_pk_magnitude(x, &m, &e, &power);
        h = (e + 52 >= 0 ? (e + 52) / 4 : -((3 - (e + 52)) / 4)) + 1;
        shift = 4 * h - fb - e; /* the fraction is m / 2^shift */
        sign = x < 0;
        if (bits != 128) {
                uint64_t q = xtce_pk_round_shift(m, shift, false);
                if (q >> fb) {
                        q >>= 4;
                        ++h;
                }
                exp = h + 64;
                if (exp > 127)
                        return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
                if (exp < 0) {
                        /* Too small to normalize: unnormalized at the
                         * smallest exponent. */
                        exp = 0;
                        q = xtce_pk_round_shift(m, -256 - fb - e, false);
                }
                *lo = (sign << (bits - 1)) | ((uint64_t)exp << fb) | q;
                return 0;
        }
        exp = h + 64;
        if (exp > 127) return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (exp < 0) {
                /* Too small to normalize: unnormalized at the smallest
                 * exponent. */
                exp = 0;
                shift = -256 - fb - e;
        }
        {
                uint64_t qhi = 0, qlo = 0, m56 = xtce_pk_mask(56);
                /* 112 fraction bits hold all 53 of m exactly, unless it is
                 * unnormalized. */
                if (shift > 0)
                        qlo = xtce_pk_round_shift(m, shift, false);
                else
                        xtce_pk_or128(&qhi, &qlo, m, (unsigned)-shift);
                /* The low half has the sign, and a characteristic 14 less
                 * (modulo 128). */
                *hi = (sign << 63) | ((uint64_t)exp << 56) |
                      (xtce_pk_shr128(qhi, qlo, 56) & m56);
                *lo = (sign << 63) | ((uint64_t)((exp - 14) & 0x7f) << 56) |
                      (qlo & m56);
        }
        return 0;
}

/** Gets the value of a TI TMS320C3x float field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 16, 32 or 40.
 * @return      The value, rounded to the nearest double. */
static inline double xtce_pk_ti_decode(uint64_t raw, unsigned bits) {
        unsigned ebits = bits == 16 ? 4 : 8;
        unsigned fb = bits == 16 ? 11 : bits == 32 ? 23 : 31;
        int exp = (int)xtce_pk_sign_extend(raw >> (fb + 1), ebits);
        uint64_t frac = raw & xtce_pk_mask(fb);
        if (exp == -(1 << (ebits - 1))) return 0.0;
        if ((raw >> fb) & 1) /* (-2 + frac) * 2^exp */
                return xtce_pk_make_double(true, ((uint64_t)2 << fb) - frac,
                                           exp - (int)fb, false);
        return xtce_pk_make_double(false, ((uint64_t)1 << fb) | frac,
                                   exp - (int)fb, false);
}

/** Makes the TI TMS320C3x float field nearest a value; values too small
 * for it are its zero.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 16, 32 or 40.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
static inline int xtce_pk_ti_encode(double x, unsigned bits, const char* f,
                                    xtce_pk_error* err, uint64_t* out) {
        unsigned ebits = bits == 16 ? 4 : 8;
        int fb = bits == 16 ? 11 : bits == 32 ? 23 : 31;
        int lo = -(1 << (ebits - 1)), e, top, exp; /* lo: the zero exponent */
        uint64_t m, q, sign, frac, emask = xtce_pk_mask(ebits);
        uint64_t zero = ((uint64_t)lo & emask) << (fb + 1);
        bool power;
        *out = zero;
        if (x == 0) return 0;
        xtce_pk_magnitude(x, &m, &e, &power);
        top = e + 52;
        if (x > 0) {
                exp = top;
                q = xtce_pk_round_shift(m, exp - fb - e, false);
                if (q >> (fb + 1)) {
                        q >>= 1;
                        ++exp;
                }
                sign = 0;
                frac = q - ((uint64_t)1 << fb);
        } else {
                /* |x| / 2^exp is in (1, 2]: x == (-2 + frac) * 2^exp. */
                exp = power ? top - 1 : top;
                q = xtce_pk_round_shift(m, exp - fb - e, false);
                if (q == (uint64_t)1 << fb) {
                        --exp;
                        q = (uint64_t)2 << fb;
                }
                sign = 1;
                frac = ((uint64_t)2 << fb) - q;
        }
        if (exp > -lo - 1)
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        if (exp <= lo) return 0;
        *out = (((uint64_t)exp & emask) << (fb + 1)) | (sign << fb) | frac;
        return 0;
}

/** Gets the value of a float field, rounded to the nearest double.
 *
 * @param fmt   Its encoding, XTCE_PK_IEEE and so on.
 * @param bits  The field's size in bits.
 * @param hi    The high 64 bits of a field of more than 64 bits (see
 *              xtce_pk_ieee_decode).
 * @param lo    The rest of the field.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value.
 * @return      0, or XTCE_PK_INVALID_VALUE for a DEC reserved operand. */
static inline int xtce_pk_float_decode(int fmt, unsigned bits, uint64_t hi,
                                       uint64_t lo, const char* f,
                                       xtce_pk_error* err, double* out) {
        switch (fmt) {
                case XTCE_PK_IEEE:
                        *out = xtce_pk_ieee_decode(hi, lo, bits);
                        return 0;
                case XTCE_PK_MIL1750A:
                        *out = xtce_pk_mil1750a_decode(lo, bits);
                        return 0;
                case XTCE_PK_DEC:
                        return xtce_pk_dec_decode(lo, bits, f, err, out);
                case XTCE_PK_IBM:
                        *out = xtce_pk_ibm_decode(hi, lo, bits);
                        return 0;
                default:
                        *out = xtce_pk_ti_decode(lo, bits);
                        return 0;
        }
}

/** Makes the float field nearest `x` (ties to even), as
 * xtce_pk_float_decode reads it.  IEEE formats overflow to infinity; the
 * others, which have no infinity or NaN, encode values too small for them
 * as zero.
 *
 * @param fmt   The encoding, XTCE_PK_IEEE and so on.
 * @param bits  The field's size in bits.
 * @param x     The value.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param hi    Filled in as xtce_pk_float_decode takes `hi`.
 * @param lo    Filled in as xtce_pk_float_decode takes `lo`.
 * @return      0, or XTCE_PK_OUT_OF_RANGE, in the formats other than
 *              IEEE, for values too large for them and for infinities and
 *              NaN. */
static inline int xtce_pk_float_encode(int fmt, unsigned bits, double x,
                                       const char* f, xtce_pk_error* err,
                                       uint64_t* hi, uint64_t* lo) {
        *hi = 0;
        if (fmt == XTCE_PK_IEEE) {
                xtce_pk_ieee_encode(x, bits, hi, lo);
                return 0;
        }
        if (!isfinite(x))
                return xtce_pk_fail(err, XTCE_PK_OUT_OF_RANGE, f, NULL);
        switch (fmt) {
                case XTCE_PK_MIL1750A:
                        return xtce_pk_mil1750a_encode(x, bits, f, err, lo);
                case XTCE_PK_DEC:
                        return xtce_pk_dec_encode(x, bits, f, err, lo);
                case XTCE_PK_IBM:
                        return xtce_pk_ibm_encode(x, bits, f, err, hi, lo);
                default:
                        return xtce_pk_ti_encode(x, bits, f, err, lo);
        }
}

/* --- calibrators
 * ------------------------------------------------------------------- */

typedef struct xtce_pk_term {
        double coefficient;
        int exponent;
} xtce_pk_term;

typedef struct xtce_pk_point {
        double raw;
        double calibrated;
} xtce_pk_point;

/** Applies a polynomial calibrator.
 *
 * @param x      The raw value.
 * @param terms  The polynomial's terms.
 * @param n      How many terms there are.
 * @return       The sum of each term's coefficient times `x` to its
 *               exponent. */
static inline double xtce_pk_polynomial(double x, const xtce_pk_term* terms,
                                        size_t n) {
        double y = 0.0;
        size_t i;
        for (i = 0; i < n; ++i) {
                const xtce_pk_term* t = &terms[i];
                y += t->exponent == 0 ? t->coefficient
                     : t->exponent == 1
                             ? t->coefficient * x
                             : t->coefficient * pow(x, (double)t->exponent);
        }
        return y;
}

static inline double xtce_pk_polynomial_inverse(double y, double intercept,
                                                double slope) {
        return (y - intercept) / slope;
}

static inline double xtce_pk_lerp(double x, double x0, double y0, double x1,
                                  double y1) {
        return y0 + (x - x0) * (y1 - y0) / (x1 - x0);
}

/** Applies a spline calibrator whose segments all have one order.
 *
 * @param x            The raw value.
 * @param p            The spline's points, in increasing order of raw
 *                     value.
 * @param n            How many points there are, at least 2.
 * @param order        The spline's order: 0 holds each point's value up to
 *                     the next point; any other order interpolates
 *                     linearly.
 * @param extrapolate  Whether to extend the first or last segment to a
 *                     value outside the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the calibrated value.
 * @return             0, or XTCE_PK_CALIBRATION if `x` is outside the
 *                     points and `extrapolate` is false. */
static inline int xtce_pk_spline(double x, const xtce_pk_point* p, size_t n,
                                 unsigned order, bool extrapolate,
                                 const char* f, xtce_pk_error* err,
                                 double* out) {
        size_t i;
        if (x < p[0].raw || x > p[n - 1].raw) {
                if (!extrapolate)
                        return xtce_pk_fail(err, XTCE_PK_CALIBRATION, f, NULL);
                if (order == 0) {
                        *out = x < p[0].raw ? p[0].calibrated
                                            : p[n - 1].calibrated;
                } else if (x < p[0].raw) {
                        *out = xtce_pk_lerp(x, p[0].raw, p[0].calibrated,
                                            p[1].raw, p[1].calibrated);
                } else {
                        *out = xtce_pk_lerp(x, p[n - 2].raw,
                                            p[n - 2].calibrated, p[n - 1].raw,
                                            p[n - 1].calibrated);
                }
                return 0;
        }
        for (i = 0; i + 1 < n; ++i) {
                if (x < p[i + 1].raw) {
                        *out = order == 0 ? p[i].calibrated
                                          : xtce_pk_lerp(x, p[i].raw,
                                                         p[i].calibrated,
                                                         p[i + 1].raw,
                                                         p[i + 1].calibrated);
                        return 0;
                }
        }
        *out = p[n - 1].calibrated;
        return 0;
}

/** Applies a spline whose segments have their own orders: the segment from
 * point i has order orders[i], and one of order k interpolates through
 * k + 1 points, starting at point i or as close after it as the points
 * allow.  Outside the points, the first or last segment extrapolates.
 *
 * @param x            The raw value.
 * @param p            The spline's points, in increasing order of raw
 *                     value.
 * @param n            How many points there are, at least 2.
 * @param orders       Each segment's order, one per point.
 * @param extrapolate  Whether to extrapolate to a value outside the
 *                     points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the calibrated value.
 * @return             0, or XTCE_PK_CALIBRATION if `x` is outside the
 *                     points and `extrapolate` is false. */
static inline int xtce_pk_spline_orders(double x, const xtce_pk_point* p,
                                        size_t n, const unsigned* orders,
                                        bool extrapolate, const char* f,
                                        xtce_pk_error* err, double* out) {
        size_t i = 0, k, j, m, q;
        double y = 0.0;
        if ((x < p[0].raw || x > p[n - 1].raw) && !extrapolate)
                return xtce_pk_fail(err, XTCE_PK_CALIBRATION, f, NULL);
        while (i < n - 2 && x >= p[i + 1].raw) ++i;
        k = orders[i];
        if (k == 0) {
                *out = x >= p[n - 1].raw ? p[n - 1].calibrated
                                         : p[i].calibrated;
                return 0;
        }
        if (k > n - 1) k = n - 1;
        j = i < n - 1 - k ? i : n - 1 - k;
        for (m = j; m <= j + k; ++m) {
                double t = p[m].calibrated;
                for (q = j; q <= j + k; ++q)
                        if (q != m)
                                t *= (x - p[q].raw) / (p[m].raw - p[q].raw);
                y += t;
        }
        *out = y;
        return 0;
}

/* Operators of a MathOperationCalibrator, for xtce_pk_math; +, - and * are
 * written as plain arithmetic. */
enum {
        XTCE_PK_OP_DIV = 0,
        XTCE_PK_OP_MOD,
        XTCE_PK_OP_POW,
        XTCE_PK_OP_REV_POW,
        XTCE_PK_OP_LN,
        XTCE_PK_OP_LOG10,
        XTCE_PK_OP_EXP,
        XTCE_PK_OP_INV,
        XTCE_PK_OP_FACTORIAL,
        XTCE_PK_OP_TAN,
        XTCE_PK_OP_COS,
        XTCE_PK_OP_SIN,
        XTCE_PK_OP_ATAN,
        XTCE_PK_OP_ATAN2,
        XTCE_PK_OP_ACOS,
        XTCE_PK_OP_ASIN,
        XTCE_PK_OP_TANH,
        XTCE_PK_OP_COSH,
        XTCE_PK_OP_SINH,
        XTCE_PK_OP_ATANH,
        XTCE_PK_OP_ACOSH,
        XTCE_PK_OP_ASINH,
        XTCE_PK_OP_SHL,
        XTCE_PK_OP_SHR,
        XTCE_PK_OP_BIT_AND,
        XTCE_PK_OP_BIT_OR,
        XTCE_PK_OP_BIT_XOR,
        XTCE_PK_OP_BIT_NOT,
        XTCE_PK_OP_AND,
        XTCE_PK_OP_OR,
        XTCE_PK_OP_NOT,
        XTCE_PK_OP_ABS,
        XTCE_PK_OP_EUCLID_DIV,
        XTCE_PK_OP_TRUNC,
        XTCE_PK_OP_GT,
        XTCE_PK_OP_GE,
        XTCE_PK_OP_LT,
        XTCE_PK_OP_LE,
        XTCE_PK_OP_EQ,
        XTCE_PK_OP_NE,
        XTCE_PK_OP_MIN,
        XTCE_PK_OP_MAX,
};

/** Truncates a double to a 64-bit integer.
 *
 * @param x    The value.
 * @param out  Filled in with `x` truncated toward zero.
 * @return     True, or false if `x` is not finite or out of range. */
static inline bool xtce_pk_to_i64(double x, int64_t* out) {
        if (!isfinite(x) || x < -9223372036854775808.0 ||
            x >= 9223372036854775808.0)
                return false;
        *out = (int64_t)trunc(x);
        return true;
}

/** Applies a MathOperationCalibrator operator; identical in every runtime.
 *
 * @param op  The operator, XTCE_PK_OP_DIV and so on.
 * @param a   The first operand, the only one of a unary operator.
 * @param b   The second operand; ignored by unary operators.
 * @return    The result: NaN where the operation has none, and 1.0 or 0.0
 *            for comparisons and logical operators.  Bitwise operators
 *            work on the operands truncated to 64-bit integers. */
static inline double xtce_pk_math(int op, double a, double b) {
        int64_t i, j;
        double m, r;
        switch (op) {
                case XTCE_PK_OP_DIV:
                        return a / b;
                case XTCE_PK_OP_MOD:
                        m = b != 0 && isfinite(a) ? fmod(a, b) : NAN;
                        if (m != 0 && (m < 0) != (b < 0)) m += b;
                        return m;
                case XTCE_PK_OP_EUCLID_DIV:
                        if (b == 0 || !isfinite(a) || !isfinite(b)) return NAN;
                        r = fmod(a, b);
                        if (r < 0) r += fabs(b);
                        return round((a - r) / b);
                case XTCE_PK_OP_POW:
                        return pow(a, b);
                case XTCE_PK_OP_REV_POW:
                        return pow(b, a);
                case XTCE_PK_OP_LN:
                        return log(a);
                case XTCE_PK_OP_LOG10:
                        return log10(a);
                case XTCE_PK_OP_EXP:
                        return exp(a);
                case XTCE_PK_OP_INV:
                        return 1.0 / a;
                case XTCE_PK_OP_FACTORIAL: {
                        double f = 1.0;
                        unsigned k, n;
                        if (!(a >= 0) || a != floor(a)) return NAN;
                        if (a > 170) return HUGE_VAL;
                        n = (unsigned)a;
                        for (k = 2; k <= n; ++k) f *= k;
                        return f;
                }
                case XTCE_PK_OP_TAN:
                        return tan(a);
                case XTCE_PK_OP_COS:
                        return cos(a);
                case XTCE_PK_OP_SIN:
                        return sin(a);
                case XTCE_PK_OP_ATAN:
                        return atan(a);
                case XTCE_PK_OP_ATAN2:
                        return atan2(b, a);
                case XTCE_PK_OP_ACOS:
                        return acos(a);
                case XTCE_PK_OP_ASIN:
                        return asin(a);
                case XTCE_PK_OP_TANH:
                        return tanh(a);
                case XTCE_PK_OP_COSH:
                        return cosh(a);
                case XTCE_PK_OP_SINH:
                        return sinh(a);
                case XTCE_PK_OP_ATANH:
                        return atanh(a);
                case XTCE_PK_OP_ACOSH:
                        return acosh(a);
                case XTCE_PK_OP_ASINH:
                        return asinh(a);
                case XTCE_PK_OP_ABS:
                        return fabs(a);
                case XTCE_PK_OP_TRUNC:
                        return trunc(a);
                case XTCE_PK_OP_NOT:
                        return a == 0 ? 1.0 : 0.0;
                case XTCE_PK_OP_AND:
                        return a != 0 && b != 0 ? 1.0 : 0.0;
                case XTCE_PK_OP_OR:
                        return a != 0 || b != 0 ? 1.0 : 0.0;
                case XTCE_PK_OP_GT:
                        return a > b ? 1.0 : 0.0;
                case XTCE_PK_OP_GE:
                        return a >= b ? 1.0 : 0.0;
                case XTCE_PK_OP_LT:
                        return a < b ? 1.0 : 0.0;
                case XTCE_PK_OP_LE:
                        return a <= b ? 1.0 : 0.0;
                case XTCE_PK_OP_EQ:
                        return a == b ? 1.0 : 0.0;
                case XTCE_PK_OP_NE:
                        return a != b ? 1.0 : 0.0;
                case XTCE_PK_OP_MIN:
                        return b < a ? b : a;
                case XTCE_PK_OP_MAX:
                        return b > a ? b : a;
                case XTCE_PK_OP_BIT_NOT:
                        return xtce_pk_to_i64(a, &i) ? (double)~i : NAN;
        }
        if (!xtce_pk_to_i64(a, &i) || !xtce_pk_to_i64(b, &j)) return NAN;
        switch (op) {
                case XTCE_PK_OP_SHL:
                        if (j < 0 || j > 63) return NAN;
                        return (double)(int64_t)((uint64_t)i << j);
                case XTCE_PK_OP_SHR:
                        if (j < 0 || j > 63) return NAN;
                        /* Arithmetic: the sign bit fills in. */
                        return (double)(i < 0 ? ~(~i >> j) : i >> j);
                case XTCE_PK_OP_BIT_AND:
                        return (double)(i & j);
                case XTCE_PK_OP_BIT_OR:
                        return (double)(i | j);
                default:
                        return (double)(i ^ j);
        }
}

/** Inverts a linear spline calibrator, for encoding: finds the raw value
 * the first segment that reaches `y` maps to it.
 *
 * @param y            The calibrated value.
 * @param p            The spline's points.
 * @param n            How many points there are, at least 2.
 * @param extrapolate  Whether to extend the first or last segment to a
 *                     value outside the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the raw value.
 * @return             0, or XTCE_PK_CALIBRATION if no segment reaches `y`
 *                     and `extrapolate` is false. */
static inline int xtce_pk_spline_inverse(double y, const xtce_pk_point* p,
                                         size_t n, bool extrapolate,
                                         const char* f, xtce_pk_error* err,
                                         double* out) {
        size_t i;
        bool increasing;
        for (i = 0; i + 1 < n; ++i) {
                double a = p[i].calibrated, b = p[i + 1].calibrated;
                if ((a <= y && y <= b) || (b <= y && y <= a)) {
                        *out = xtce_pk_lerp(y, p[i].calibrated, p[i].raw,
                                            p[i + 1].calibrated, p[i + 1].raw);
                        return 0;
                }
        }
        if (!extrapolate)
                return xtce_pk_fail(err, XTCE_PK_CALIBRATION, f, NULL);
        increasing = p[n - 1].calibrated > p[0].calibrated;
        if ((y < p[0].calibrated) == increasing) {
                *out = xtce_pk_lerp(y, p[0].calibrated, p[0].raw,
                                    p[1].calibrated, p[1].raw);
        } else {
                *out = xtce_pk_lerp(y, p[n - 2].calibrated, p[n - 2].raw,
                                    p[n - 1].calibrated, p[n - 1].raw);
        }
        return 0;
}

/* --- sizes from other fields
 * ---------------------------------------------------------- */

/* Checks that an array whose count another field gives, and that has `len`
 * elements, has element `i`.  Fails with XTCE_PK_BAD_SIZE, naming `f`, if it
 * doesn't. */
static inline int xtce_pk_element(size_t len, size_t i, const char* f,
                                  xtce_pk_error* err) {
        return i < len ? 0 : xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
}

/* Checks that a multi-dimensional array of `len` elements, whose count
 * varies in a dimension after the first, has at least `need` in that
 * dimension, of `len / per`. */
static inline int xtce_pk_element_at(size_t len, size_t per, size_t need,
                                     const char* f, xtce_pk_error* err) {
        return len / per >= need ? 0
                                 : xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
}

/** Measures an entry of `count` pieces, for a location from an end.
 *
 * @param count  How many pieces it has.
 * @param each   The bits of each piece.
 * @param gap    The bits between each two pieces.
 * @return       Its bits: none for no pieces. */
static inline size_t xtce_pk_span_bits(size_t count, size_t each,
                                       size_t gap) {
        return count ? count * each + (count - 1) * gap : 0;
}

/** Computes a size or count that another field gives (an XTCE
 * DynamicValue): (`slope` * `x` + `intercept`) / `unit`.
 *
 * @param x          The other field's value.
 * @param slope      The linear adjustment's slope.
 * @param intercept  Its intercept.
 * @param unit       8 for a size in bits used in whole bytes, otherwise 1.
 * @param max        The largest size or count allowed.
 * @param f          The sized field, for the error.
 * @param err        The error to fill in, or NULL.
 * @param out        Filled in with the size or count.
 * @return           0, or XTCE_PK_BAD_SIZE unless the result is a whole
 *                   number from 0 to `max`. */
static inline int xtce_pk_dynamic_size(double x, double slope, double intercept,
                                       unsigned unit, size_t max, const char* f,
                                       xtce_pk_error* err, size_t* out) {
        double y = slope * x + intercept;
        double q = y / unit;
        if (!(y >= 0.0) || y != floor(y) || q != floor(q) || q > (double)max) {
                return xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
        }
        *out = (size_t)q;
        return 0;
}

/** Checks a RepeatEntry count, which XTCE says "must be positive".
 *
 * @param n    The count.
 * @param f    The repeated field, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_SIZE if `n` is 0. */
static inline int xtce_pk_positive(size_t n, const char* f,
                                   xtce_pk_error* err) {
        return n ? 0 : xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
}

/** Finds the value of the field that gives a size or count of `n` (the
 * inverse of xtce_pk_dynamic_size followed by multiplying by `factor`),
 * for encoding a field computed from the length of the value it sizes.
 *
 * @param n          The size or count.
 * @param slope      The linear adjustment's slope.
 * @param intercept  Its intercept.
 * @param unit       As xtce_pk_dynamic_size takes it.
 * @param factor     What the size or count is multiplied by to give `n`.
 * @param f          The sized value, for the error.
 * @param err        The error to fill in, or NULL.
 * @param out        Filled in with the field's value.
 * @return           0, or XTCE_PK_BAD_SIZE when no whole number gives
 *                   exactly `n`. */
static inline int xtce_pk_size_source(size_t n, double slope, double intercept,
                                      unsigned unit, size_t factor,
                                      const char* f, xtce_pk_error* err,
                                      int64_t* out) {
        if (n % factor != 0) {
                return xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
        }
        double y = (double)(n / factor) * unit;
        double v = (y - intercept) / slope;
        if (!(fabs(v) < 9.2e18)) {
                return xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
        }
        double x = floor(v + 0.5);
        /* Accept only a value that decoding maps back to exactly `n`. */
        if (slope * x + intercept != y) {
                return xtce_pk_fail(err, XTCE_PK_BAD_SIZE, f, NULL);
        }
        *out = (int64_t)x;
        return 0;
}

/* --- strings and binary
 * --------------------------------------------------------------- */

/* Character sets of XTCE's StringDataEncoding.  XTCE's UTF-16 and UTF-32
 * start with a byte order mark, and are read in the byte order it gives;
 * they are written big endian, or little endian for the _BOM_LE ones (a
 * leastSignificantByteFirst byte order). */
enum {
        XTCE_PK_UTF8 = 0,
        XTCE_PK_ASCII,
        XTCE_PK_LATIN1,
        XTCE_PK_WINDOWS1252,
        XTCE_PK_UTF16,
        XTCE_PK_UTF16BE,
        XTCE_PK_UTF16LE,
        XTCE_PK_UTF16_BOM_LE,
        /* UTF-16 as Java has it, for --resolve-open byte-order-mark:yamcs:
         * written big endian after a byte order mark, read in the order a
         * mark gives, or big endian without one. */
        XTCE_PK_UTF16_JAVA,
        XTCE_PK_UTF32,
        XTCE_PK_UTF32BE,
        XTCE_PK_UTF32LE,
        XTCE_PK_UTF32_BOM_LE,
        /* UTF-32 as Java has it: written big endian with no byte order
         * mark, read as XTCE_PK_UTF16_JAVA is. */
        XTCE_PK_UTF32_JAVA,
};

/* The bytes in one code unit of charset `cs`. */
static inline size_t xtce_pk_code_unit(int cs) {
        return cs >= XTCE_PK_UTF32 ? 4 : cs >= XTCE_PK_UTF16 ? 2 : 1;
}

/* Whether charset `cs` may start with a byte order mark, which then gives
 * its byte order, though it need not. */
static inline bool xtce_pk_optional_bom(int cs) {
        return cs == XTCE_PK_UTF16_JAVA || cs == XTCE_PK_UTF32_JAVA;
}

/* Whether charset `cs` must start with a byte order mark. */
static inline bool xtce_pk_has_bom(int cs) {
        return cs == XTCE_PK_UTF16 || cs == XTCE_PK_UTF16_BOM_LE ||
               cs == XTCE_PK_UTF32 || cs == XTCE_PK_UTF32_BOM_LE;
}

/* Whether charset `cs` is written little endian. */
static inline bool xtce_pk_little(int cs) {
        return cs == XTCE_PK_UTF16LE || cs == XTCE_PK_UTF32LE ||
               cs == XTCE_PK_UTF16_BOM_LE || cs == XTCE_PK_UTF32_BOM_LE;
}

/* Layout of a string field; at most one of terminator and size_tag_bits is
 * used.  The terminator is found only where a code unit starts.  A fixed
 * size with neither (size_tag_bits 0) is the string's own: all of its
 * bytes, zeros too. */
typedef struct xtce_pk_string_spec {
        bool has_fixed;
        size_t fixed_bits; /* bits the field always occupies, if has_fixed */
        size_t max_bits;   /* upper bound on the field's bits */
        bool has_terminator;
        const uint8_t* terminator;
        size_t term_len;
        unsigned size_tag_bits;
        int charset;
} xtce_pk_string_spec;

/** Makes the spec of a string whose size another field gives.
 *
 * @param spec   The string's spec.
 * @param bytes  The string's size in bytes.
 * @return       `spec`, with the field exactly `bytes` bytes. */
static inline xtce_pk_string_spec xtce_pk_string_spec_sized(
        const xtce_pk_string_spec* spec, size_t bytes) {
        xtce_pk_string_spec s = *spec;
        s.has_fixed = true;
        s.fixed_bits = bytes * 8;
        s.max_bits = bytes * 8;
        return s;
}

/** Checks that bytes are well-formed UTF-8 (no overlongs, surrogates or
 * values beyond U+10FFFF), matching the Rust and Python decoders.
 *
 * @param s  The bytes.
 * @param n  How many bytes there are.
 * @return   True when they are well-formed UTF-8. */
static inline bool xtce_pk_valid_utf8(const uint8_t* s, size_t n) {
        size_t i = 0;
        while (i < n) {
                unsigned c = s[i];
                size_t k, more;
                unsigned lo = 0x80, hi = 0xbf;
                if (c < 0x80) {
                        ++i;
                        continue;
                } else if (c >= 0xc2 && c <= 0xdf) {
                        more = 1;
                } else if (c >= 0xe0 && c <= 0xef) {
                        more = 2;
                        if (c == 0xe0) lo = 0xa0;
                        if (c == 0xed) hi = 0x9f;
                } else if (c >= 0xf0 && c <= 0xf4) {
                        more = 3;
                        if (c == 0xf0) lo = 0x90;
                        if (c == 0xf4) hi = 0x8f;
                } else {
                        return false;
                }
                for (k = 1; k <= more; ++k) {
                        unsigned d;
                        if (i + k >= n) return false;
                        d = s[i + k];
                        if (d < (k == 1 ? lo : 0x80) ||
                            d > (k == 1 ? hi : 0xbf))
                                return false;
                }
                i += more + 1;
        }
        return true;
}

/* Unicode code points of Windows-1252 bytes 0x80 to 0x9f; 0 for the five
 * bytes it leaves undefined. */
static const uint16_t xtce_pk_windows1252[32] = {
        0x20ac, 0,      0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021,
        0x02c6, 0x2030, 0x0160, 0x2039, 0x0152, 0,      0x017d, 0,
        0,      0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014,
        0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0,      0x017e, 0x0178};

/** Finds a string's terminator where a code unit starts.
 *
 * @param b     The string's bytes.
 * @param n     How many bytes there are.
 * @param term  The terminator's bytes.
 * @param t     How many bytes the terminator has.
 * @param unit  The bytes in one code unit.
 * @return      The first position of the terminator in `b` that starts a
 *              code unit, or `n` if there is none. */
static inline size_t xtce_pk_find_unit(const uint8_t* b, size_t n,
                                       const uint8_t* term, size_t t,
                                       size_t unit) {
        size_t i;
        for (i = 0; i + t <= n; i += unit)
                if (!memcmp(b + i, term, t)) return i;
        return n;
}

/** Reads the bytes of a string's content, before its terminator, as they
 * are in the packet.
 *
 * @param r     The reader.
 * @param spec  The string's layout.
 * @param f     The string, for the error.
 * @param b     Filled in with the content's bytes.
 * @param cap   The size of `b` in bytes.
 * @param n     Filled in with how many bytes of content there are.
 * @return      0; XTCE_PK_TOO_LONG if the content doesn't fit in `cap`
 *              bytes or its size tag exceeds the field; or
 *              XTCE_PK_TRUNCATED if the packet ends first. */
static inline int xtce_pk_read_wire(xtce_pk_reader* r,
                                    const xtce_pk_string_spec* spec,
                                    const char* f, uint8_t* b, size_t cap,
                                    size_t* n) {
        size_t start = r->pos, unit = xtce_pk_code_unit(spec->charset);
        uint64_t v;
        *n = 0;
        if (spec->has_fixed && spec->has_terminator) {
                size_t len = spec->fixed_bits / 8;
                if (len > cap)
                        return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
                XTCE_PK_TRY(xtce_pk_read_bytes(r, len, f, b));
                *n = xtce_pk_find_unit(b, len, spec->terminator,
                                       spec->term_len, unit);
        } else if (spec->has_fixed && !spec->size_tag_bits) {
                /* Neither a terminator nor a size tag: the whole field,
                 * zeros too. */
                size_t len = spec->fixed_bits / 8;
                if (len > cap)
                        return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
                XTCE_PK_TRY(xtce_pk_read_bytes(r, len, f, b));
                *n = len;
        } else if (spec->has_fixed) {
                XTCE_PK_TRY(xtce_pk_read_tag(r, spec->size_tag_bits, f, &v));
                if (v > cap || v * 8 + spec->size_tag_bits > spec->fixed_bits) {
                        return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
                }
                *n = (size_t)v;
                XTCE_PK_TRY(xtce_pk_read_bytes(r, *n, f, b));
                XTCE_PK_TRY(xtce_pk_read_seek(r, start,
                                              (int64_t)spec->fixed_bits, f));
        } else if (spec->has_terminator) {
                /* The last bytes read wait in `win` until it is clear that
                 * they don't start the terminator. */
                size_t t = spec->term_len, total = 0, wn = 0, k;
                uint8_t win[20];
                for (;;) {
                        if ((total + unit) * 8 > spec->max_bits)
                                return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f,
                                                    NULL);
                        XTCE_PK_TRY(xtce_pk_read_bytes(r, unit, f, win + wn));
                        wn += unit;
                        total += unit;
                        if (wn >= t && (total - t) % unit == 0 &&
                            !memcmp(win + wn - t, spec->terminator, t)) {
                                wn -= t;
                                break;
                        }
                        for (k = 0; wn >= t && k + t <= wn; ++k) {
                                if (*n == cap)
                                        return xtce_pk_fail(
                                                r->err, XTCE_PK_TOO_LONG, f,
                                                NULL);
                                b[(*n)++] = win[k];
                        }
                        if (k) {
                                memmove(win, win + k, wn - k);
                                wn -= k;
                        }
                }
                if (*n + wn > cap)
                        return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
                memcpy(b + *n, win, wn);
                *n += wn;
        } else {
                XTCE_PK_TRY(xtce_pk_read_tag(r, spec->size_tag_bits, f, &v));
                if (v > cap || v * 8 + spec->size_tag_bits > spec->max_bits) {
                        return xtce_pk_fail(r->err, XTCE_PK_TOO_LONG, f, NULL);
                }
                *n = (size_t)v;
                XTCE_PK_TRY(xtce_pk_read_bytes(r, *n, f, b));
        }
        return 0;
}

/** Appends a code point to a string as UTF-8.
 *
 * @param c    The code point.
 * @param out  The string.
 * @param cap  The size of `out` in bytes.
 * @param len  The string's length in bytes, increased by the bytes
 *             appended.
 * @return     True, or false, appending nothing, if `c` is not a Unicode
 *             scalar value or doesn't fit. */
static inline bool xtce_pk_put_utf8(uint32_t c, char* out, size_t cap,
                                    size_t* len) {
        uint8_t* o = (uint8_t*)out + *len;
        size_t k = c < 0x80 ? 1 : c < 0x800 ? 2 : c < 0x10000 ? 3 : 4;
        if (c > 0x10ffff || (c >= 0xd800 && c < 0xe000) || *len + k > cap)
                return false;
        if (k == 1) {
                o[0] = (uint8_t)c;
        } else if (k == 2) {
                o[0] = (uint8_t)(0xc0 | (c >> 6));
                o[1] = (uint8_t)(0x80 | (c & 0x3f));
        } else if (k == 3) {
                o[0] = (uint8_t)(0xe0 | (c >> 12));
                o[1] = (uint8_t)(0x80 | ((c >> 6) & 0x3f));
                o[2] = (uint8_t)(0x80 | (c & 0x3f));
        } else {
                o[0] = (uint8_t)(0xf0 | (c >> 18));
                o[1] = (uint8_t)(0x80 | ((c >> 12) & 0x3f));
                o[2] = (uint8_t)(0x80 | ((c >> 6) & 0x3f));
                o[3] = (uint8_t)(0x80 | (c & 0x3f));
        }
        *len += k;
        return true;
}

/** Decodes one UTF-8 sequence.
 *
 * @param s  Valid UTF-8.
 * @param i  The position of the sequence in `s`, advanced past it.
 * @return   The sequence's code point. */
static inline uint32_t xtce_pk_next_utf8(const uint8_t* s, size_t* i) {
        uint32_t c = s[*i];
        size_t more = c < 0x80 ? 0 : c < 0xe0 ? 1 : c < 0xf0 ? 2 : 3, k;
        if (more) c &= 0x3f >> more;
        for (k = 1; k <= more; ++k) c = (c << 6) | (s[*i + k] & 0x3f);
        *i += more + 1;
        return c;
}

/** Converts a string in a charset to UTF-8.  The input may lie in `out`,
 * at or after the place where its own conversion would end, as
 * xtce_pk_read_string arranges.
 *
 * @param cs   The string's charset, XTCE_PK_UTF8 and so on.
 * @param b    The string's bytes.
 * @param n    How many bytes there are.
 * @param out  Filled in with the UTF-8, not NUL-terminated.
 * @param cap  The size of `out` in bytes.
 * @param len  Filled in with the UTF-8's length in bytes.
 * @param f    The string, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0; XTCE_PK_INVALID_STRING if the bytes are not a string in
 *             `cs` or the UTF-8 doesn't fit; or XTCE_PK_TOO_LONG if
 *             UTF-8 or ASCII input doesn't fit in `cap` bytes. */
static inline int xtce_pk_decode_text(int cs, const uint8_t* b, size_t n,
                                      char* out, size_t cap, size_t* len,
                                      const char* f, xtce_pk_error* err) {
        size_t i = 0, unit = xtce_pk_code_unit(cs);
        bool le = xtce_pk_little(cs);
        *len = 0;
        if (cs == XTCE_PK_UTF8 || cs == XTCE_PK_ASCII) {
                size_t k;
                if (cs == XTCE_PK_UTF8 ? !xtce_pk_valid_utf8(b, n) : 0)
                        return xtce_pk_fail(err, XTCE_PK_INVALID_STRING, f,
                                            NULL);
                for (k = 0; cs == XTCE_PK_ASCII && k < n; ++k)
                        if (b[k] >= 0x80)
                                return xtce_pk_fail(err, XTCE_PK_INVALID_STRING,
                                                    f, NULL);
                if (n > cap)
                        return xtce_pk_fail(err, XTCE_PK_TOO_LONG, f, NULL);
                memmove(out, b, n);
                *len = n;
                return 0;
        }
        if (!xtce_pk_has_bom(cs) && !xtce_pk_optional_bom(cs)) {
                /* No mark. */
        } else if (unit == 2 && n >= 2 && b[0] == 0xfe && b[1] == 0xff) {
                i = 2;
                le = false;
        } else if (unit == 2 && n >= 2 && b[0] == 0xff && b[1] == 0xfe) {
                i = 2;
                le = true;
        } else if (unit == 4 && n >= 4 && !b[0] && !b[1] && b[2] == 0xfe &&
                   b[3] == 0xff) {
                i = 4;
                le = false;
        } else if (unit == 4 && n >= 4 && b[0] == 0xff && b[1] == 0xfe &&
                   !b[2] && !b[3]) {
                i = 4;
                le = true;
        } else if (xtce_pk_has_bom(cs)) {
                /* XTCE requires the mark. */
                return xtce_pk_fail(err, XTCE_PK_INVALID_STRING, f, NULL);
        }
        if ((n - i) % unit)
                return xtce_pk_fail(err, XTCE_PK_INVALID_STRING, f, NULL);
        while (i < n) {
                uint32_t c;
                if (unit == 1) {
                        c = b[i++];
                        if (cs == XTCE_PK_WINDOWS1252 && c >= 0x80 &&
                            c < 0xa0) {
                                c = xtce_pk_windows1252[c - 0x80];
                                if (!c) c = 0xd800; /* undefined: invalid */
                        }
                } else if (unit == 2) {
                        c = le ? b[i] | (uint32_t)b[i + 1] << 8
                               : (uint32_t)b[i] << 8 | b[i + 1];
                        i += 2;
                        if (c >= 0xd800 && c < 0xdc00 && i + 2 <= n) {
                                uint32_t d = le ? b[i] | (uint32_t)b[i + 1] << 8
                                                : (uint32_t)b[i] << 8 |
                                                          b[i + 1];
                                if (d >= 0xdc00 && d < 0xe000) {
                                        c = 0x10000 + ((c - 0xd800) << 10) +
                                            (d - 0xdc00);
                                        i += 2;
                                }
                        }
                } else {
                        c = le ? b[i] | (uint32_t)b[i + 1] << 8 |
                                         (uint32_t)b[i + 2] << 16 |
                                         (uint32_t)b[i + 3] << 24
                               : (uint32_t)b[i] << 24 |
                                         (uint32_t)b[i + 1] << 16 |
                                         (uint32_t)b[i + 2] << 8 | b[i + 3];
                        i += 4;
                }
                if (!xtce_pk_put_utf8(c, out, cap, len))
                        return xtce_pk_fail(err, XTCE_PK_INVALID_STRING, f,
                                            NULL);
        }
        return 0;
}

/** Reads a string as UTF-8.  In a charset other than UTF-8 and US-ASCII,
 * the bytes read go at the end of `out`, and convert into its start.
 *
 * @param r     The reader.
 * @param spec  The string's layout.
 * @param f     The string, for the error.
 * @param out   Filled in with the string; it holds `cap` bytes plus a
 *              terminating NUL that is always written.
 * @param cap   The most bytes of content `out` holds: at least the most
 *              UTF-8 bytes the most bytes the field holds can give, as the
 *              generated code makes it.
 * @param len   Filled in with the content's length in bytes.
 * @return      0, or an error from xtce_pk_read_wire or
 *              xtce_pk_decode_text. */
static inline int xtce_pk_read_string(xtce_pk_reader* r,
                                      const xtce_pk_string_spec* spec,
                                      const char* f, char* out, size_t cap,
                                      size_t* len) {
        size_t wire = (spec->has_fixed ? spec->fixed_bits : spec->max_bits) / 8;
        size_t n, at = 0;
        int cs = spec->charset;
        if (cs != XTCE_PK_UTF8 && cs != XTCE_PK_ASCII && wire < cap)
                at = cap - wire;
        XTCE_PK_TRY(xtce_pk_read_wire(r, spec, f, (uint8_t*)out + at, cap - at,
                                      &n));
        XTCE_PK_TRY(xtce_pk_decode_text(cs, (const uint8_t*)out + at, n, out,
                                        cap, len, f, r->err));
        out[*len] = 0;
        return 0;
}

/** Reads a string field encoded as binary: bytes that must be UTF-8.
 *
 * @param r    The reader.
 * @param n    How many bytes to read.
 * @param f    The field, for the error.
 * @param out  Filled in with the bytes, NUL-terminated; it has room for
 *             `n` + 1.
 * @param len  Filled in with `n`.
 * @return     0; XTCE_PK_TRUNCATED if the packet ends first; or
 *             XTCE_PK_INVALID_STRING if the bytes are not UTF-8. */
static inline int xtce_pk_read_utf8(xtce_pk_reader* r, size_t n, const char* f,
                                    char* out, size_t* len) {
        XTCE_PK_TRY(xtce_pk_read_bytes(r, n, f, (uint8_t*)out));
        out[n] = 0;
        *len = n;
        if (!xtce_pk_valid_utf8((const uint8_t*)out, n))
                return xtce_pk_fail(r->err, XTCE_PK_INVALID_STRING, f, NULL);
        return 0;
}

/* Writes a string field encoded as binary: the `n` bytes of UTF-8 at `s`. */
static inline int xtce_pk_write_utf8(xtce_pk_writer* w, const char* s, size_t n,
                                     const char* f) {
        if (!xtce_pk_valid_utf8((const uint8_t*)s, n))
                return xtce_pk_fail(w->err, XTCE_PK_INVALID_STRING, f, NULL);
        return xtce_pk_write_bytes(w, (const uint8_t*)s, n);
}

/** Encodes a code point in an 8-bit charset.
 *
 * @param cs  The charset: XTCE_PK_ASCII, XTCE_PK_LATIN1 or
 *            XTCE_PK_WINDOWS1252.
 * @param c   The code point.
 * @return    Its byte, or -1 if `cs` can't hold it. */
static inline int xtce_pk_byte_of(int cs, uint32_t c) {
        int i;
        if (c < 0x80) return (int)c;
        if (cs == XTCE_PK_ASCII) return -1;
        if (cs == XTCE_PK_LATIN1) return c < 0x100 ? (int)c : -1;
        if (c >= 0xa0 && c < 0x100) return (int)c;
        for (i = 0; i < 32; ++i)
                if (xtce_pk_windows1252[i] && xtce_pk_windows1252[i] == c)
                        return 0x80 + i;
        return -1;
}

/** Encodes a code point in a charset other than UTF-8.
 *
 * @param cs   The charset.
 * @param c    The code point, a Unicode scalar value.
 * @param out  Filled in with its bytes.
 * @return     How many bytes there are, or 0 if `cs` can't hold `c`. */
static inline size_t xtce_pk_char_bytes(int cs, uint32_t c, uint8_t out[4]) {
        size_t unit = xtce_pk_code_unit(cs), k;
        bool le = xtce_pk_little(cs);
        if (unit == 1) {
                int b = xtce_pk_byte_of(cs, c);
                if (b < 0) return 0;
                out[0] = (uint8_t)b;
                return 1;
        }
        if (unit == 4 || c < 0x10000) {
                for (k = 0; k < unit; ++k)
                        out[le ? k : unit - 1 - k] = (uint8_t)(c >> (8 * k));
                return unit;
        }
        c -= 0x10000;
        {
                uint32_t hi = 0xd800 + (c >> 10), lo = 0xdc00 + (c & 0x3ff);
                out[le ? 0 : 1] = (uint8_t)hi;
                out[le ? 1 : 0] = (uint8_t)(hi >> 8);
                out[le ? 2 : 3] = (uint8_t)lo;
                out[le ? 3 : 2] = (uint8_t)(lo >> 8);
        }
        return 4;
}

/** Converts a UTF-8 string to its bytes in a charset, measuring them and
 * writing them if asked.
 *
 * @param cs        The charset.
 * @param s         The string, valid UTF-8.
 * @param n         Its length in bytes.
 * @param spec      The string's layout, for its terminator.
 * @param w         The writer that gets each byte, or NULL to only
 *                  measure.
 * @param f         The string, for the error.
 * @param err       The error to fill in, or NULL.
 * @param len       Filled in with how many bytes there are in `cs`.
 * @param has_term  Filled in with whether the terminator occurs in them
 *                  where a code unit starts.
 * @return          0; XTCE_PK_INVALID_STRING if `cs` can't hold a
 *                  character of `s`; or XTCE_PK_NO_SPACE when the buffer
 *                  can't hold the bytes. */
static inline int xtce_pk_wire_bytes(int cs, const uint8_t* s, size_t n,
                                     const xtce_pk_string_spec* spec,
                                     xtce_pk_writer* w, const char* f,
                                     xtce_pk_error* err, size_t* len,
                                     bool* has_term) {
        size_t i = 0, unit = xtce_pk_code_unit(cs), t = spec->term_len, k;
        uint8_t window[16] = {0};
        bool bom = xtce_pk_has_bom(cs) || cs == XTCE_PK_UTF16_JAVA;
        *len = 0;
        *has_term = false;
        while (bom || i < n) {
                uint8_t bytes[4];
                size_t count;
                if (bom) {
                        /* XTCE's UTF-16 and UTF-32 start with the mark. */
                        count = xtce_pk_char_bytes(cs, 0xfeff, bytes);
                        bom = false;
                } else if (cs == XTCE_PK_UTF8) {
                        bytes[0] = s[i++];
                        count = 1;
                } else {
                        count = xtce_pk_char_bytes(
                                cs, xtce_pk_next_utf8(s, &i), bytes);
                        if (!count)
                                return xtce_pk_fail(err, XTCE_PK_INVALID_STRING,
                                                    f, NULL);
                }
                for (k = 0; k < count; ++k) {
                        memmove(window, window + 1, 15);
                        window[15] = bytes[k];
                        ++*len;
                        if (spec->has_terminator && *len >= t &&
                            (*len - t) % unit == 0 &&
                            !memcmp(window + 16 - t, spec->terminator, t))
                                *has_term = true;
                        if (w) XTCE_PK_TRY(xtce_pk_write_tag(w, 8, bytes[k]));
                }
        }
        return 0;
}

/** Writes a string in its field's charset and layout: with its terminator
 * (unless a fixed-size field is full) and zero padding, or after its size
 * tag.
 *
 * @param w     The writer.
 * @param spec  The string's layout.
 * @param s     The string, which must be UTF-8.
 * @param n     Its length in bytes.
 * @param f     The string, for the error.
 * @return      0; XTCE_PK_INVALID_STRING if `s` is not UTF-8, the charset
 *              can't hold it or it holds the terminator; XTCE_PK_TOO_LONG
 *              if it doesn't fit in its field or size tag (a fixed size
 *              with neither a terminator nor a size tag is the whole
 *              field: a shorter string is followed by zeros, as Yamcs
 *              writes it); or
 *              XTCE_PK_NO_SPACE when the buffer can't hold it. */
static inline int xtce_pk_write_string(xtce_pk_writer* w,
                                       const xtce_pk_string_spec* spec,
                                       const char* s, size_t n, const char* f) {
        const uint8_t* b = (const uint8_t*)s;
        size_t tag = spec->size_tag_bits, len;
        int cs = spec->charset;
        bool has_term;
        if (!xtce_pk_valid_utf8(b, n))
                return xtce_pk_fail(w->err, XTCE_PK_INVALID_STRING, f, NULL);
        XTCE_PK_TRY(xtce_pk_wire_bytes(cs, b, n, spec, NULL, f, w->err, &len,
                                       &has_term));
        if (spec->has_fixed && !spec->has_terminator && !tag) {
                /* Neither a terminator nor a size tag: the string is the
                 * whole field. */
                if (len > spec->fixed_bits / 8)
                        return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
                if (cs == XTCE_PK_UTF8)
                        XTCE_PK_TRY(xtce_pk_write_bytes(w, b, n));
                else
                        XTCE_PK_TRY(xtce_pk_wire_bytes(cs, b, n, spec, w, f,
                                                       w->err, &len,
                                                       &has_term));
                XTCE_PK_TRY(xtce_pk_write_zeros(
                        w, spec->fixed_bits - 8 * len));
        } else if (spec->has_terminator) {
                size_t room =
                        (spec->has_fixed ? spec->fixed_bits : spec->max_bits) /
                        8;
                /* A fixed-size string may fill its field; otherwise the
                 * terminator follows it. */
                size_t need = spec->has_fixed && len == room
                                      ? room
                                      : len + spec->term_len;
                if (has_term)
                        return xtce_pk_fail(w->err, XTCE_PK_INVALID_STRING, f,
                                            NULL);
                if (need > room)
                        return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
                if (cs == XTCE_PK_UTF8)
                        XTCE_PK_TRY(xtce_pk_write_bytes(w, b, n));
                else
                        XTCE_PK_TRY(xtce_pk_wire_bytes(cs, b, n, spec, w, f,
                                                       w->err, &len,
                                                       &has_term));
                if (len < room)
                        XTCE_PK_TRY(xtce_pk_write_bytes(w, spec->terminator,
                                                        spec->term_len));
                if (spec->has_fixed && need < room)
                        XTCE_PK_TRY(xtce_pk_write_zeros(w, (room - need) * 8));
        } else {
                size_t room =
                        spec->has_fixed ? spec->fixed_bits : spec->max_bits;
                if (len * 8 + tag > room ||
                    len > xtce_pk_mask(spec->size_tag_bits)) {
                        return xtce_pk_fail(w->err, XTCE_PK_TOO_LONG, f, NULL);
                }
                XTCE_PK_TRY(xtce_pk_write_tag(w, spec->size_tag_bits, len));
                if (cs == XTCE_PK_UTF8)
                        XTCE_PK_TRY(xtce_pk_write_bytes(w, b, n));
                else
                        XTCE_PK_TRY(xtce_pk_wire_bytes(cs, b, n, spec, w, f,
                                                       w->err, &len,
                                                       &has_term));
                if (spec->has_fixed)
                        XTCE_PK_TRY(xtce_pk_write_zeros(
                                w, spec->fixed_bits - tag - len * 8));
        }
        return 0;
}

/* Three-way comparison of byte strings, shorter first on a common prefix. */
static inline int xtce_pk_bytes_cmp(const void* a, size_t na, const void* b,
                                    size_t nb) {
        int c = memcmp(a, b, na < nb ? na : nb);
        if (c) return c < 0 ? -1 : 1;
        return na < nb ? -1 : na > nb;
}

/* --- canonical text (identical in every runtime)
 * ------------------------------------------ */

/* --- custom algorithms -------------------------------------------------------
 */

/* The inputs of a custom algorithm, for the functions the application
 * supplies (see the generated header's hooks). */
#define XTCE_PK_MAX_INPUTS 32
typedef struct xtce_pk_inputs {
        size_t n;
        double v[XTCE_PK_MAX_INPUTS];
} xtce_pk_inputs;

/** Makes the inputs of a custom algorithm.
 *
 * @param n    How many inputs there are; only the first
 *             XTCE_PK_MAX_INPUTS are kept.
 * @param ...  The inputs, `n` doubles.
 * @return     The inputs. */
static inline xtce_pk_inputs xtce_pk_inputs_of(size_t n, ...) {
        xtce_pk_inputs in;
        va_list ap;
        size_t i;
        memset(&in, 0, sizeof in);
        in.n = n;
        va_start(ap, n);
        for (i = 0; i < n && i < XTCE_PK_MAX_INPUTS; ++i)
                in.v[i] = va_arg(ap, double);
        va_end(ap);
        return in;
}

/* A CustomAlgorithm criterion: whether it holds. */
typedef bool (*xtce_pk_criterion_fn)(xtce_pk_inputs in);

/* A CustomAlgorithm of an AlgorithmSet: stores its outputs in `out` and
 * returns true, or returns false when it gives none. */
typedef bool (*xtce_pk_algorithm_fn)(xtce_pk_inputs in, double* out);

/* A CustomAlarm: the level, XTCE_PK_NORMAL to XTCE_PK_SEVERE. */
typedef int (*xtce_pk_alarm_fn)(xtce_pk_inputs in);

/* --- alarms ------------------------------------------------------------------
 */

/* XTCE's concern levels, least to most, and XTCE_PK_ABSENT for a field that
 * is absent. */
enum {
        XTCE_PK_ABSENT = -1,
        XTCE_PK_NORMAL,
        XTCE_PK_WATCH,
        XTCE_PK_WARNING,
        XTCE_PK_DISTRESS,
        XTCE_PK_CRITICAL,
        XTCE_PK_SEVERE
};

/* The alarm of one field: its level, or XTCE_PK_ABSENT. */
typedef struct xtce_pk_alarm {
        const char* field;
        int level;
} xtce_pk_alarm;

/** Names a concern level as XTCE does.
 *
 * @param level  The level, XTCE_PK_NORMAL to XTCE_PK_SEVERE, or
 *               XTCE_PK_ABSENT.
 * @return       Its name, such as "warning", a string constant; "none" for
 *               XTCE_PK_ABSENT or any other value. */
static inline const char* xtce_pk_alarm_name(int level) {
        static const char* const names[] = {"normal",   "watch",
                                            "warning",  "distress",
                                            "critical", "severe"};
        return level >= 0 && level <= XTCE_PK_SEVERE ? names[level] : "none";
}

/* What an alarm monitor keeps for one parameter: whether it is in alarm,
 * its runs of samples in and out of alarm, and how many of its last values
 * (kept in arrays beside it, `cap` of them) it holds. */
typedef struct xtce_pk_alarm_state {
        uint32_t violations;
        uint32_t conformances;
        int level;
        size_t len;
        size_t next;
} xtce_pk_alarm_state;

/** Finds the level to report for a sample: an alarm is raised after
 * `min_violations` samples in a row are in alarm, and cleared after
 * `min_conformance` in a row are not; in between, the last level raised
 * stands.
 *
 * @param s                The parameter's monitor state, updated.
 * @param level            The sample's own level.
 * @param min_violations   How many samples in a row must be in alarm to
 *                         raise it.
 * @param min_conformance  How many in a row must not be to clear it.
 * @return                 The level to report. */
static inline int xtce_pk_alarm_update(xtce_pk_alarm_state* s, int level,
                                       uint32_t min_violations,
                                       uint32_t min_conformance) {
        if (level > 0) {
                ++s->violations;
                s->conformances = 0;
                if (s->level > 0 || s->violations >= min_violations)
                        s->level = level;
        } else {
                ++s->conformances;
                s->violations = 0;
                if (s->level > 0 && s->conformances >= min_conformance)
                        s->level = 0;
        }
        return s->level;
}

/** Works out how much a value changed since an earlier sample: as a
 * percentage of that sample when `percent`, then per second when
 * `per_second`.
 *
 * @param s           The parameter's monitor state.
 * @param values      The samples it keeps.
 * @param times       Their times, in seconds.
 * @param cap         How many slots `values` and `times` have.
 * @param x           The new value.
 * @param t           Its time, in seconds.
 * @param k           How many samples before `x` the earlier one is.
 * @param per_second  Whether to give the change per second.
 * @param percent     Whether to give the change as a percentage.
 * @param out         Filled in with the change.
 * @return            True, or false when there is no such sample, or no
 *                    change can be worked out (no time between them, or a
 *                    percentage of 0). */
static inline bool xtce_pk_alarm_change(const xtce_pk_alarm_state* s,
                                        const double* values,
                                        const double* times, size_t cap,
                                        double x, double t, size_t k,
                                        bool per_second, bool percent,
                                        double* out) {
        size_t i;
        double then, d;
        if (k == 0 || s->len < k) return false;
        i = (s->next + cap - k) % cap;
        then = values[i];
        d = x - then;
        if (percent) {
                if (then == 0.0) return false;
                d = d / fabs(then) * 100.0;
        }
        if (per_second) {
                double dt = t - times[i];
                if (!(dt > 0.0)) return false;
                d /= dt;
        }
        *out = d;
        return true;
}

/** Remembers a sample, replacing the oldest when all slots are full.
 *
 * @param s       The parameter's monitor state, updated.
 * @param values  The samples it keeps.
 * @param times   Their times, in seconds.
 * @param cap     How many slots `values` and `times` have.
 * @param x       The sample's value.
 * @param t       Its time, in seconds. */
static inline void xtce_pk_alarm_push(xtce_pk_alarm_state* s, double* values,
                                      double* times, size_t cap, double x,
                                      double t) {
        values[s->next] = x;
        times[s->next] = t;
        s->next = (s->next + 1) % cap;
        if (s->len < cap) ++s->len;
}

/* Whether `x` lies in an alarm range; a missing bound is infinite. */
static inline bool xtce_pk_in_band(double x, bool has_lo, double lo,
                                   bool lo_incl, bool has_hi, double hi,
                                   bool hi_incl) {
        return (!has_lo || (lo_incl ? x >= lo : x > lo)) &&
               (!has_hi || (hi_incl ? x <= hi : x < hi));
}

/* An enumeration alarm: the values `lo` to `hi` raise `level`. */
typedef struct xtce_pk_label_alarm {
        int64_t lo;
        int64_t hi;
        int level;
} xtce_pk_label_alarm;

/** Finds the alarm level of an enumeration value.
 *
 * @param x       The value.
 * @param labels  The enumeration alarms.
 * @param n       How many there are.
 * @param def     The level when none holds `x`.
 * @return        The level of the first of `labels` holding `x`, else
 *                `def`. */
static inline int xtce_pk_enum_alarm(int64_t x,
                                     const xtce_pk_label_alarm* labels,
                                     size_t n, int def) {
        size_t i;
        for (i = 0; i < n; ++i)
                if (labels[i].lo <= x && x <= labels[i].hi)
                        return labels[i].level;
        return def;
}

/* An automaton over UTF-8 bytes that a string alarm's pattern compiles to:
 * state q's transitions are trans[starts[q]] to trans[starts[q + 1] - 1],
 * each taking the bytes `lo` to `hi` to state `next`. */
typedef struct xtce_pk_dfa_trans {
        uint8_t lo;
        uint8_t hi;
        uint16_t next;
} xtce_pk_dfa_trans;

typedef struct xtce_pk_dfa {
        const uint16_t* starts;
        const xtce_pk_dfa_trans* trans;
        const bool* accept;
} xtce_pk_dfa;

/** Runs a string alarm's automaton over a string.
 *
 * @param dfa  The automaton.
 * @param s    The string, UTF-8.
 * @param n    Its length in bytes.
 * @return     Whether `dfa` accepts all `n` bytes. */
static inline bool xtce_pk_dfa_match(const xtce_pk_dfa* dfa, const char* s,
                                     size_t n) {
        size_t q = 0, k;
        for (k = 0; k < n; ++k) {
                uint8_t b = (uint8_t)s[k];
                size_t i = dfa->starts[q], end = dfa->starts[q + 1];
                while (i < end && !(dfa->trans[i].lo <= b &&
                                    b <= dfa->trans[i].hi))
                        ++i;
                if (i == end) return false;
                q = dfa->trans[i].next;
        }
        return dfa->accept[q];
}

/* A string alarm: strings that `dfa` accepts raise `level`. */
typedef struct xtce_pk_pattern {
        const xtce_pk_dfa* dfa;
        int level;
} xtce_pk_pattern;

/** Finds the alarm level of a string.
 *
 * @param s         The string, UTF-8.
 * @param len       Its length in bytes.
 * @param patterns  The string alarms.
 * @param n         How many there are.
 * @param def       The level when none matches.
 * @return          The level of the first of `patterns` the string
 *                  matches, else `def`. */
static inline int xtce_pk_pattern_alarm(const char* s, size_t len,
                                        const xtce_pk_pattern* patterns,
                                        size_t n, int def) {
        size_t i;
        for (i = 0; i < n; ++i)
                if (xtce_pk_dfa_match(patterns[i].dfa, s, len))
                        return patterns[i].level;
        return def;
}

/* Accumulates text into `cap` bytes at `buf` (which may be NULL when `cap` is
 * 0), truncating what does not fit but counting it in `len`, like snprintf. */
typedef struct xtce_pk_text {
        char* buf;
        size_t cap;
        size_t len;
} xtce_pk_text;

/** Makes an empty text accumulator.
 *
 * @param buf  Where the text goes, NUL-terminated; may be NULL when `cap`
 *             is 0.
 * @param cap  The size of `buf` in bytes.
 * @return     The accumulator. */
static inline xtce_pk_text xtce_pk_text_init(char* buf, size_t cap) {
        xtce_pk_text t;
        t.buf = buf;
        t.cap = cap;
        t.len = 0;
        if (cap) buf[0] = 0;
        return t;
}

/** Appends bytes to a text, truncating what does not fit but counting it.
 *
 * @param t  The text.
 * @param s  The bytes.
 * @param n  How many bytes there are. */
static inline void xtce_pk_text_putn(xtce_pk_text* t, const char* s, size_t n) {
        if (t->len + 1 < t->cap) {
                size_t room = t->cap - 1 - t->len;
                size_t k = n < room ? n : room;
                memcpy(t->buf + t->len, s, k);
                t->buf[t->len + k] = 0;
        }
        t->len += n;
}

static inline void xtce_pk_text_puts(xtce_pk_text* t, const char* s) {
        xtce_pk_text_putn(t, s, strlen(s));
}

static inline void xtce_pk_text_putc(xtce_pk_text* t, char c) {
        xtce_pk_text_putn(t, &c, 1);
}

/** Writes `field=level` for each alarm, `none` for a field that is absent,
 * separated by ", ", as every runtime writes them, like snprintf.
 *
 * @param a    The alarms.
 * @param n    How many there are.
 * @param buf  Where the text goes, NUL-terminated; may be NULL when `cap`
 *             is 0.
 * @param cap  The size of `buf` in bytes.
 * @return     The text's whole length, which is `cap` or more if it was
 *             cut short. */
static inline size_t xtce_pk_describe_alarms(const xtce_pk_alarm* a, size_t n,
                                             char* buf, size_t cap) {
        xtce_pk_text t = xtce_pk_text_init(buf, cap);
        size_t i;
        for (i = 0; i < n; ++i) {
                if (i) xtce_pk_text_puts(&t, ", ");
                xtce_pk_text_puts(&t, a[i].field);
                xtce_pk_text_putc(&t, '=');
                xtce_pk_text_puts(&t, xtce_pk_alarm_name(a[i].level));
        }
        return t.len;
}

static inline void xtce_pk_text_int(xtce_pk_text* t, int64_t v) {
        char b[24];
        xtce_pk_text_putn(t, b,
                          (size_t)snprintf(b, sizeof b, "%lld", (long long)v));
}

/** Appends an unsigned integer in decimal.
 *
 * @param t  The text.
 * @param v  The integer. */
static inline void xtce_pk_text_uint(xtce_pk_text* t, uint64_t v) {
        char b[24];
        xtce_pk_text_putn(
                t, b,
                (size_t)snprintf(b, sizeof b, "%llu", (unsigned long long)v));
}

/** Appends the shortest round-trip form of `x` in the style of Python's
 * `repr`: fixed notation for exponents in [-4, 16), otherwise scientific
 * notation with a signed, at least two digit exponent; NaN, INF and -INF
 * otherwise.  Assumes the "C" locale.
 *
 * @param t  The text.
 * @param x  The value. */
static inline void xtce_pk_text_double(xtce_pk_text* t, double x) {
        char sci[48], digits[24];
        int prec, exp, nd = 0;
        const char* p;
        if (isnan(x)) {
                xtce_pk_text_puts(t, "NaN");
                return;
        }
        if (isinf(x)) {
                xtce_pk_text_puts(t, x > 0 ? "INF" : "-INF");
                return;
        }
        for (prec = 0; prec < 17; ++prec) {
                snprintf(sci, sizeof sci, "%.*e", prec, x);
                if (strtod(sci, NULL) == x) break;
        }
        p = sci;
        if (*p == '-') {
                xtce_pk_text_putc(t, '-');
                ++p;
        }
        for (; *p && *p != 'e'; ++p) {
                if (*p != '.') digits[nd++] = *p;
        }
        digits[nd] = 0;
        exp = atoi(p + 1);
        if (exp >= -4 && exp < 16) {
                if (exp < 0) {
                        int i;
                        xtce_pk_text_puts(t, "0.");
                        for (i = 0; i < -exp - 1; ++i)
                                xtce_pk_text_putc(t, '0');
                        xtce_pk_text_puts(t, digits);
                } else {
                        int point = exp + 1;
                        if (nd <= point) {
                                int i;
                                xtce_pk_text_puts(t, digits);
                                for (i = nd; i < point; ++i)
                                        xtce_pk_text_putc(t, '0');
                                xtce_pk_text_puts(t, ".0");
                        } else {
                                xtce_pk_text_putn(t, digits, (size_t)point);
                                xtce_pk_text_putc(t, '.');
                                xtce_pk_text_puts(t, digits + point);
                        }
                }
        } else {
                char e[8];
                xtce_pk_text_putc(t, digits[0]);
                if (nd > 1) {
                        xtce_pk_text_putc(t, '.');
                        xtce_pk_text_puts(t, digits + 1);
                }
                xtce_pk_text_putn(t, e,
                                  (size_t)snprintf(e, sizeof e, "e%c%02d",
                                                   exp < 0 ? '-' : '+',
                                                   exp < 0 ? -exp : exp));
        }
}

/* The output of one MathAlgorithm: its value, unless an input is absent. */
typedef struct xtce_pk_output {
        const char* name;
        bool present;
        double value;
} xtce_pk_output;

/** Writes `name=value` for each output, `none` for one that is absent,
 * separated by ", ", as every runtime writes them, like snprintf.
 *
 * @param o    The outputs.
 * @param n    How many there are.
 * @param buf  Where the text goes, NUL-terminated; may be NULL when `cap`
 *             is 0.
 * @param cap  The size of `buf` in bytes.
 * @return     The text's whole length, which is `cap` or more if it was
 *             cut short. */
static inline size_t xtce_pk_describe_outputs(const xtce_pk_output* o,
                                              size_t n, char* buf,
                                              size_t cap) {
        xtce_pk_text t = xtce_pk_text_init(buf, cap);
        size_t i;
        for (i = 0; i < n; ++i) {
                if (i) xtce_pk_text_puts(&t, ", ");
                xtce_pk_text_puts(&t, o[i].name);
                xtce_pk_text_putc(&t, '=');
                if (o[i].present)
                        xtce_pk_text_double(&t, o[i].value);
                else
                        xtce_pk_text_puts(&t, "none");
        }
        return t.len;
}

/** Appends a string in double quotes, with `"` and `\` escaped by a
 * backslash and control characters as `\xHH`.
 *
 * @param t  The text.
 * @param s  The string.
 * @param n  Its length in bytes. */
static inline void xtce_pk_text_str(xtce_pk_text* t, const char* s, size_t n) {
        static const char hex[] = "0123456789abcdef";
        size_t i;
        xtce_pk_text_putc(t, '"');
        for (i = 0; i < n; ++i) {
                unsigned char c = (unsigned char)s[i];
                if (c == '"') {
                        xtce_pk_text_puts(t, "\\\"");
                } else if (c == '\\') {
                        xtce_pk_text_puts(t, "\\\\");
                } else if (c < 0x20 || c == 0x7f) {
                        char e[4] = {'\\', 'x', hex[c >> 4], hex[c & 15]};
                        xtce_pk_text_putn(t, e, 4);
                } else {
                        xtce_pk_text_putc(t, (char)c);
                }
        }
        xtce_pk_text_putc(t, '"');
}

/** Appends bytes as "0x" followed by lower-case hex digits.
 *
 * @param t  The text.
 * @param b  The bytes.
 * @param n  How many bytes there are. */
static inline void xtce_pk_text_bytes(xtce_pk_text* t, const uint8_t* b,
                                      size_t n) {
        static const char hex[] = "0123456789abcdef";
        size_t i;
        xtce_pk_text_puts(t, "0x");
        for (i = 0; i < n; ++i) {
                char h[2] = {hex[b[i] >> 4], hex[b[i] & 15]};
                xtce_pk_text_putn(t, h, 2);
        }
}

/* --- streams -----------------------------------------------------------------
 */

/* How a PCM stream's levels become data bits: the level is the bit
 * (NRZL), a one is a change of level (NRZM), or a zero is (NRZS).  In the
 * bi-phase codes each bit is two half bits: in BIPHASE_L (Manchester) a
 * one is high then low and a zero low then high, so the first half is the
 * bit; in BIPHASE_M a one has a change of level in mid bit, and in
 * BIPHASE_S a zero does. */
enum {
        XTCE_PK_NRZL,
        XTCE_PK_NRZM,
        XTCE_PK_NRZS,
        XTCE_PK_BIPHASE_L,
        XTCE_PK_BIPHASE_M,
        XTCE_PK_BIPHASE_S
};

/* What xtce_pk_line_decode gives for the first half of a bi-phase bit. */
#define XTCE_PK_NO_BIT 2

typedef struct xtce_pk_line {
        int pcm;
        bool inverted;
        uint8_t prev;
        uint8_t half; /* a bi-phase bit's first half, or XTCE_PK_NO_BIT */
} xtce_pk_line;

/** Decodes one level of a PCM stream: a bi-phase bit takes two levels,
 * the stream starting on a bit's first half.
 *
 * @param l    The line's code and state, updated.
 * @param raw  The level, 0 or 1, before any inversion.
 * @return     The data bit the level completes, or XTCE_PK_NO_BIT. */
static inline uint8_t xtce_pk_line_decode(xtce_pk_line* l, uint8_t raw) {
        uint8_t level = (uint8_t)(raw ^ (l->inverted ? 1 : 0)), bit;
        if (l->pcm >= XTCE_PK_BIPHASE_L) {
                uint8_t first = l->half;
                if (first == XTCE_PK_NO_BIT) {
                        l->half = level;
                        return XTCE_PK_NO_BIT;
                }
                l->half = XTCE_PK_NO_BIT;
                if (l->pcm == XTCE_PK_BIPHASE_L)
                        bit = first;
                else if (l->pcm == XTCE_PK_BIPHASE_M)
                        bit = (uint8_t)(first ^ level);
                else
                        bit = (uint8_t)(1 ^ first ^ level);
        } else if (l->pcm == XTCE_PK_NRZM) {
                bit = (uint8_t)(level ^ l->prev);
        } else if (l->pcm == XTCE_PK_NRZS) {
                bit = (uint8_t)(1 ^ level ^ l->prev);
        } else {
                bit = level;
        }
        l->prev = level;
        return bit;
}

/* Called with each frame found: its bits, padded with zeros, in `len`
 * bytes. */
typedef void (*xtce_pk_frame_fn)(void* ctx, const uint8_t* frame, size_t len);

/* The parameters of a FixedFrameStream; see xtce_pk_frame_sync. */
typedef struct xtce_pk_frame_spec {
        size_t frame_bits;
        /* The sync pattern's `pattern_bits` bits, right-aligned in bytes,
         * most significant first; and the mask of the bits compared. */
        const uint8_t* pattern;
        const uint8_t* mask;
        unsigned pattern_bits;
        size_t location;
        unsigned max_errors;
        size_t aperture;
        unsigned verify;
        unsigned check;
        uint64_t invert_after;
        int pcm;
        bool inverted;
} xtce_pk_frame_spec;

/* Finds the frames of a FixedFrameStream in a stream of bytes, by the state
 * machine XTCE describes: in Search, it looks for the sync pattern at every
 * bit; in Verify, it needs `verify` frames in a row whose patterns are where
 * the frame length (give or take `aperture` bits) says, then it locks; in
 * Lock, it gives each frame whose pattern it found, and a missed pattern
 * sends it to Check, where `check` good patterns in a row lock it again and
 * a missed one sends it back to Search.  Searching `invert_after` bits (when
 * not 0) without finding a pattern inverts the bits.  It keeps up to `cap`
 * bits in `bits` and builds frames in `frame`; the generated stream types
 * hold both. */
typedef struct xtce_pk_frame_sync {
        const xtce_pk_frame_spec* spec;
        xtce_pk_line line;
        uint8_t* bits;
        size_t cap;
        size_t len;
        size_t base;
        int state;
        size_t pos;
        size_t first;
        size_t cur;
        bool cur_good;
        size_t last;
        unsigned good;
        uint64_t searched;
        uint8_t flip;
        /* An InvertAlgorithm: what a bit is once AutoInvert has inverted
         * the stream, in place of its complement (NULL for that). */
        uint8_t (*invert)(uint8_t bit);
        uint8_t* frame;
} xtce_pk_frame_sync;

/* A CustomStream's DecodingAlgorithm: gives `out` (with `out_ctx`) the
 * decoded bytes of the next `len` bytes of the encoded stream, in pieces of
 * any size; `ctx` is what the application gave the stream. */
typedef void (*xtce_pk_stream_decode_fn)(void* ctx, const uint8_t* data,
                                         size_t len,
                                         void (*out)(void* out_ctx,
                                                     const uint8_t* bytes,
                                                     size_t n),
                                         void* out_ctx);

enum { XTCE_PK_SEARCH, XTCE_PK_VERIFY, XTCE_PK_LOCK, XTCE_PK_CHECK };

/** Starts finding the frames of a FixedFrameStream, in Search.
 *
 * @param s      The state to set up.
 * @param spec   The stream's parameters, which must outlive `s`.
 * @param bits   Room for `cap` bits, one per byte, which must outlive `s`.
 * @param cap    How many bits `bits` holds.
 * @param frame  Room for one frame's bytes, which must outlive `s`. */
static inline void xtce_pk_frame_sync_init(xtce_pk_frame_sync* s,
                                           const xtce_pk_frame_spec* spec,
                                           uint8_t* bits, size_t cap,
                                           uint8_t* frame) {
        memset(s, 0, sizeof *s);
        s->spec = spec;
        s->line.pcm = spec->pcm;
        s->line.inverted = spec->inverted;
        s->line.half = XTCE_PK_NO_BIT;
        s->bits = bits;
        s->cap = cap;
        s->frame = frame;
        s->state = XTCE_PK_SEARCH;
}

static inline uint8_t xtce_pk_frame_bit(const xtce_pk_frame_sync* s,
                                        size_t i) {
        uint8_t b = s->bits[i - s->base];
        if (s->flip && s->invert) return s->invert(b);
        return (uint8_t)(b ^ s->flip);
}

/** Checks for the sync pattern, allowing the spec's `max_errors` wrong
 * bits.
 *
 * @param s   The state.
 * @param at  The bit, in the whole stream, the frame would start at.
 * @return    Whether the pattern is there, at its `location` in the
 *            frame. */
static inline bool xtce_pk_frame_matches(const xtce_pk_frame_sync* s,
                                         size_t at) {
        const xtce_pk_frame_spec* sp = s->spec;
        unsigned n = sp->pattern_bits, last = (n + 7) / 8 - 1, j, errors = 0;
        at += sp->location;
        for (j = 0; j < n; ++j) {
                unsigned shift = n - 1 - j;
                unsigned byte = last - shift / 8, bit = shift % 8;
                unsigned want = (sp->pattern[byte] >> bit) & 1;
                if (((sp->mask[byte] >> bit) & 1) &&
                    (unsigned)xtce_pk_frame_bit(s, at + j) != want)
                        if (++errors > sp->max_errors) return false;
        }
        return true;
}

/** Gives the frame at a position to a callback.
 *
 * @param s    The state.
 * @param at   The bit, in the whole stream, the frame starts at.
 * @param f    The callback.
 * @param ctx  What to pass `f`. */
static inline void xtce_pk_frame_emit(xtce_pk_frame_sync* s, size_t at,
                                      xtce_pk_frame_fn f, void* ctx) {
        size_t i, n = s->spec->frame_bits;
        memset(s->frame, 0, (n + 7) / 8);
        for (i = 0; i < n; ++i)
                s->frame[i / 8] |=
                        (uint8_t)(xtce_pk_frame_bit(s, at + i) << (7 - i % 8));
        f(ctx, s->frame, (n + 7) / 8);
}

/** Runs the state machine of xtce_pk_frame_sync over the bits it holds,
 * then drops the bits it no longer needs.
 *
 * @param s    The state.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`. */
static inline void xtce_pk_frame_run(xtce_pk_frame_sync* s,
                                     xtce_pk_frame_fn f, void* ctx) {
        const xtce_pk_frame_spec* sp = s->spec;
        size_t span = sp->location + sp->pattern_bits, keep;
        for (;;) {
                size_t end = s->base + s->len, next, at = 0, d;
                bool found = false;
                if (s->state == XTCE_PK_SEARCH) {
                        if (s->pos + span > end) break;
                        if (xtce_pk_frame_matches(s, s->pos)) {
                                s->first = s->last = s->cur = s->pos;
                                s->cur_good = true;
                                s->good = 1;
                                s->searched = 0;
                                s->state = sp->verify <= 1 ? XTCE_PK_LOCK
                                                           : XTCE_PK_VERIFY;
                        } else {
                                ++s->pos;
                                ++s->searched;
                                if (sp->invert_after &&
                                    s->searched >= sp->invert_after) {
                                        s->flip ^= 1;
                                        s->searched = 0;
                                }
                        }
                        continue;
                }
                next = s->cur + sp->frame_bits;
                if (next + sp->aperture + span > end) break;
                for (d = 0; d <= sp->aperture && !found; ++d) {
                        /* After the current frame's pattern, which a wide
                         * aperture could reach back to. */
                        if (d < next - s->cur &&
                            xtce_pk_frame_matches(s, next - d)) {
                                found = true;
                                at = next - d;
                        } else if (d && xtce_pk_frame_matches(s, next + d)) {
                                found = true;
                                at = next + d;
                        }
                }
                if (found) {
                        if (s->state != XTCE_PK_LOCK) {
                                unsigned need = s->state == XTCE_PK_VERIFY
                                                        ? sp->verify
                                                        : sp->check;
                                if (++s->good >= need) s->state = XTCE_PK_LOCK;
                        }
                        if (s->state == XTCE_PK_LOCK && s->cur_good)
                                xtce_pk_frame_emit(s, s->cur, f, ctx);
                        s->cur = s->last = at;
                        s->cur_good = true;
                } else if (s->state == XTCE_PK_LOCK) {
                        if (s->cur_good) xtce_pk_frame_emit(s, s->cur, f, ctx);
                        s->state = XTCE_PK_CHECK;
                        s->good = 0;
                        s->cur = next;
                        s->cur_good = false;
                } else {
                        s->pos = (s->state == XTCE_PK_VERIFY ? s->first
                                                             : s->last) + 1;
                        s->state = XTCE_PK_SEARCH;
                        s->searched = 0;
                }
        }
        keep = s->state == XTCE_PK_SEARCH   ? s->pos
               : s->state == XTCE_PK_VERIFY ? s->first
                                            : s->last;
        memmove(s->bits, s->bits + (keep - s->base), s->len - (keep - s->base));
        s->len -= keep - s->base;
        s->base = keep;
}

/** Takes the next bytes of a FixedFrameStream, and gives `f` each frame
 * they complete.
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param len   How many bytes there are.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`. */
static inline void xtce_pk_frame_sync_push(xtce_pk_frame_sync* s,
                                           const uint8_t* data, size_t len,
                                           xtce_pk_frame_fn f, void* ctx) {
        size_t i;
        int k;
        for (i = 0; i < len; ++i) {
                for (k = 7; k >= 0; --k) {
                        uint8_t b = xtce_pk_line_decode(
                                &s->line, (uint8_t)((data[i] >> k) & 1));
                        if (b == XTCE_PK_NO_BIT) continue;
                        if (s->len == s->cap) {
                                /* Never, with the capacity the generator
                                 * gives; start again rather than overrun. */
                                s->base += s->len;
                                s->len = 0;
                                s->state = XTCE_PK_SEARCH;
                                s->pos = s->base;
                        }
                        s->bits[s->len++] = b;
                }
                xtce_pk_frame_run(s, f, ctx);
        }
}

/* The parameters of a VariableFrameStream; see xtce_pk_flag_sync. */
typedef struct xtce_pk_flag_spec {
        unsigned flag_bits;
        bool flag_ones;
        size_t max_bits;
        int pcm;
        bool inverted;
} xtce_pk_flag_spec;

/* Finds the frames of a VariableFrameStream in a stream of bytes: frames lie
 * between flags, each `flag_bits` ones (or zeros, unless `flag_ones`) with a
 * bit of the other kind on either side, and a bit of the other kind is
 * stuffed into a frame after `flag_bits - 1` in a row, which this removes.
 * More than `flag_bits` in a row abort the frame, as does a frame of more
 * than `max_bits`; frames are found again from the next flag.  It keeps up
 * to `cap` bits (max_bits + flag_bits + 2) in `bits` and builds frames in
 * `frame`. */
typedef struct xtce_pk_flag_sync {
        const xtce_pk_flag_spec* spec;
        xtce_pk_line line;
        uint8_t* bits;
        size_t cap;
        size_t len;
        unsigned run;
        bool hunting;
        uint8_t* frame;
} xtce_pk_flag_sync;

/** Starts finding the frames of a VariableFrameStream, hunting for a flag.
 *
 * @param s      The state to set up.
 * @param spec   The stream's parameters, which must outlive `s`.
 * @param bits   Room for `cap` bits, one per byte, which must outlive `s`.
 * @param cap    How many bits `bits` holds: `max_bits` + `flag_bits` + 2.
 * @param frame  Room for one frame's bytes, which must outlive `s`. */
static inline void xtce_pk_flag_sync_init(xtce_pk_flag_sync* s,
                                          const xtce_pk_flag_spec* spec,
                                          uint8_t* bits, size_t cap,
                                          uint8_t* frame) {
        memset(s, 0, sizeof *s);
        s->spec = spec;
        s->line.pcm = spec->pcm;
        s->line.inverted = spec->inverted;
        s->line.half = XTCE_PK_NO_BIT;
        s->bits = bits;
        s->cap = cap;
        s->frame = frame;
        s->hunting = true;
}

/** Takes one data bit of a VariableFrameStream: drops stuffed bits, ends
 * a frame at a flag and aborts one that is too long or has more than
 * `flag_bits` in a row.
 *
 * @param s    The state.
 * @param b    The bit, 0 or 1.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`. */
static inline void xtce_pk_flag_bit(xtce_pk_flag_sync* s, uint8_t b,
                                    xtce_pk_frame_fn f, void* ctx) {
        const xtce_pk_flag_spec* sp = s->spec;
        uint8_t flag = sp->flag_ones ? 1 : 0;
        unsigned fb = sp->flag_bits;
        if (b == flag) {
                ++s->run;
                if (s->run > fb) s->hunting = true;
                if (!s->hunting) {
                        if (s->len < s->cap) s->bits[s->len] = b;
                        ++s->len;
                        if (s->len > sp->max_bits + fb + 1) s->hunting = true;
                }
                if (s->hunting) s->len = 0;
                return;
        }
        if (s->run == fb) {
                if (!s->hunting) {
                        size_t n = s->len - fb, i;
                        if (n > 0 && s->bits[n - 1] != flag) --n;
                        if (n > 0) {
                                memset(s->frame, 0, (n + 7) / 8);
                                for (i = 0; i < n; ++i)
                                        s->frame[i / 8] |= (uint8_t)(
                                                s->bits[i] << (7 - i % 8));
                                f(ctx, s->frame, (n + 7) / 8);
                        }
                }
                s->hunting = false;
                s->len = 0;
        } else if (s->run == fb - 1 && !s->hunting) {
                /* a stuffed bit */
        } else if (!s->hunting) {
                if (s->len < s->cap) s->bits[s->len] = b;
                ++s->len;
                if (s->len > sp->max_bits + fb + 1) {
                        s->hunting = true;
                        s->len = 0;
                }
        }
        s->run = 0;
}

/** Takes the next bytes of a VariableFrameStream, and gives `f` each frame
 * they complete.
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param len   How many bytes there are.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`. */
static inline void xtce_pk_flag_sync_push(xtce_pk_flag_sync* s,
                                          const uint8_t* data, size_t len,
                                          xtce_pk_frame_fn f, void* ctx) {
        size_t i;
        int k;
        for (i = 0; i < len; ++i) {
                for (k = 7; k >= 0; --k) {
                        uint8_t b = xtce_pk_line_decode(
                                &s->line, (uint8_t)((data[i] >> k) & 1));
                        if (b != XTCE_PK_NO_BIT) xtce_pk_flag_bit(s, b, f, ctx);
                }
        }
}

/* --- batches -----------------------------------------------------------------
 */

/* The bytes of the length that starts a batch. */
#define XTCE_PK_BATCH_LENGTH_BYTES 4

/* Several packets in the `cap` bytes at `buf`: the number of bytes that
 * follow, as a 32-bit big-endian integer, then the packets one after
 * another.  `len` is the size of the whole batch, length included, and
 * `pos` is where the next packet to decode starts.
 *
 * The length is always sent, so a receiver reads it and then the rest of
 * the batch: two reads however many packets there are and however their
 * sizes vary.  The packets carry no tags, so the receiver decodes them in
 * the order the sender added them, with each packet's _batch_next.  A
 * packet with a value that takes the rest of the packet, and no packet
 * length field, takes the rest of the batch, so it must come last.
 *
 * Each packet's _batch_add encodes it at the end of a batch, failing with
 * XTCE_PK_NO_SPACE if it doesn't fit, which leaves the batch as it was. */
typedef struct xtce_pk_batch {
        uint8_t* buf;
        size_t cap;
        size_t len;
        size_t pos;
} xtce_pk_batch;

/* Removes every packet. */
static inline void xtce_pk_batch_clear(xtce_pk_batch* b) {
        memset(b->buf, 0, XTCE_PK_BATCH_LENGTH_BYTES);
        b->len = XTCE_PK_BATCH_LENGTH_BYTES;
        b->pos = XTCE_PK_BATCH_LENGTH_BYTES;
}

/** Makes an empty batch in the `cap` bytes at `buf`.
 *
 * @param b    The batch.
 * @param buf  Where the batch is kept, length and packets.
 * @param cap  The bytes at `buf`: at least XTCE_PK_BATCH_LENGTH_BYTES, for
 *             the length.  Bytes past what the length can count are not
 *             used.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_NO_SPACE, leaving `b` as it was, if `buf` is
 *             NULL or `cap` is too small to hold the length. */
static inline int xtce_pk_batch_init(xtce_pk_batch* b, uint8_t* buf,
                                     size_t cap, xtce_pk_error* err) {
        if (buf == NULL || cap < XTCE_PK_BATCH_LENGTH_BYTES)
                return xtce_pk_fail(err, XTCE_PK_NO_SPACE, "batch", NULL);
        b->buf = buf;
        b->cap = cap;
        xtce_pk_batch_clear(b);
        return 0;
}

/* Where the next packet goes. */
static inline uint8_t* xtce_pk_batch_tail(const xtce_pk_batch* b) {
        return b->buf + b->len;
}

/** Finds the bytes there are for the next packet: never more than the
 * length can count.
 *
 * @param b  The batch.
 * @return   How many bytes there are at xtce_pk_batch_tail. */
static inline size_t xtce_pk_batch_room(const xtce_pk_batch* b) {
        size_t room = b->cap - b->len;
        uint64_t most = UINT64_C(0xFFFFFFFF) -
                        (uint64_t)(b->len - XTCE_PK_BATCH_LENGTH_BYTES);
        return (uint64_t)room < most ? room : (size_t)most;
}

/** Adds the packet just encoded at xtce_pk_batch_tail, updating the
 * length.
 *
 * @param b  The batch.
 * @param n  The packet's size in bytes. */
static inline void xtce_pk_batch_added(xtce_pk_batch* b, size_t n) {
        uint32_t total;
        int i;
        b->len += n;
        total = (uint32_t)(b->len - XTCE_PK_BATCH_LENGTH_BYTES);
        for (i = XTCE_PK_BATCH_LENGTH_BYTES - 1; i >= 0; --i) {
                b->buf[i] = (uint8_t)total;
                total >>= 8;
        }
}

/* The bytes of packets not yet decoded. */
static inline size_t xtce_pk_batch_remaining(const xtce_pk_batch* b) {
        return b->len - b->pos;
}

/** Checks the length at the start of the buffer.
 *
 * @param b    The batch.
 * @param n    Filled in with the number of bytes after the length.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_LENGTH if they don't fit in the buffer. */
static inline int xtce_pk_batch_length(const xtce_pk_batch* b, size_t* n,
                                       xtce_pk_error* err) {
        uint32_t v = 0;
        int i;
        for (i = 0; i < XTCE_PK_BATCH_LENGTH_BYTES; ++i)
                v = (v << 8) | b->buf[i];
        if (v > b->cap - XTCE_PK_BATCH_LENGTH_BYTES)
                return xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL);
        *n = v;
        return 0;
}

/* Reads exactly `n` bytes into `buf`, returning 0, or nonzero if it can't;
 * `ctx` is whatever the caller gave. */
typedef int (*xtce_pk_read_fn)(void* ctx, uint8_t* buf, size_t n);

/** Replaces the batch with two calls of `fn`: one for its length, one for
 * that many bytes.  On failure the batch is left empty.
 *
 * @param b    The batch.
 * @param fn   Reads the bytes.
 * @param ctx  What to pass `fn`.
 * @param err  The error to fill in, or NULL.
 * @return     0; XTCE_PK_BAD_LENGTH, before the second call, if the
 *             length is more than the buffer holds; or XTCE_PK_TRUNCATED
 *             if `fn` fails. */
static inline int xtce_pk_batch_read(xtce_pk_batch* b, xtce_pk_read_fn fn,
                                     void* ctx, xtce_pk_error* err) {
        size_t n;
        int rc;
        xtce_pk_batch_clear(b);
        if (fn(ctx, b->buf, XTCE_PK_BATCH_LENGTH_BYTES) != 0) {
                xtce_pk_batch_clear(b);
                return xtce_pk_fail(err, XTCE_PK_TRUNCATED, "batch", NULL);
        }
        rc = xtce_pk_batch_length(b, &n, err);
        if (rc == 0 && fn(ctx, b->buf + XTCE_PK_BATCH_LENGTH_BYTES, n) != 0)
                rc = xtce_pk_fail(err, XTCE_PK_TRUNCATED, "batch", NULL);
        if (rc != 0) {
                xtce_pk_batch_clear(b);
                return rc;
        }
        b->len = XTCE_PK_BATCH_LENGTH_BYTES + n;
        return 0;
}

/** Takes the bytes the caller put at the start of the buffer as a whole
 * batch received at once (a datagram, say).
 *
 * @param b    The batch.
 * @param n    How many bytes there are.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_LENGTH, leaving the batch empty, unless
 *             its length is the number of bytes after it. */
static inline int xtce_pk_batch_received(xtce_pk_batch* b, size_t n,
                                         xtce_pk_error* err) {
        size_t after;
        int rc = n < XTCE_PK_BATCH_LENGTH_BYTES || n > b->cap
                         ? xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL)
                         : xtce_pk_batch_length(b, &after, err);
        if (rc == 0 && after != n - XTCE_PK_BATCH_LENGTH_BYTES)
                rc = xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL);
        if (rc != 0) {
                xtce_pk_batch_clear(b);
                return rc;
        }
        b->len = n;
        b->pos = XTCE_PK_BATCH_LENGTH_BYTES;
        return 0;
}

/** Replaces the batch with a copy of a whole batch received elsewhere (a
 * datagram, say).  Decoding starts again at the first packet.
 *
 * @param b     The batch.
 * @param data  The batch, length first.
 * @param n     How many bytes there are at `data`.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_BAD_LENGTH, leaving the batch as it was,
 *              unless its length is the number of bytes after it and they
 *              fit in the buffer. */
static inline int xtce_pk_batch_load(xtce_pk_batch* b, const void* data,
                                     size_t n, xtce_pk_error* err) {
        const uint8_t* p = (const uint8_t*)data;
        uint32_t v = 0;
        int i;
        if (n < XTCE_PK_BATCH_LENGTH_BYTES || n > b->cap)
                return xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL);
        for (i = 0; i < XTCE_PK_BATCH_LENGTH_BYTES; ++i)
                v = (v << 8) | p[i];
        if ((uint64_t)v != (uint64_t)(n - XTCE_PK_BATCH_LENGTH_BYTES))
                return xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL);
        memmove(b->buf, p, n);
        b->len = n;
        b->pos = XTCE_PK_BATCH_LENGTH_BYTES;
        return 0;
}

/* Checks that every packet has been decoded: fails with
 * XTCE_PK_BAD_LENGTH if bytes are left over. */
static inline int xtce_pk_batch_finish(const xtce_pk_batch* b,
                                       xtce_pk_error* err) {
        if (xtce_pk_batch_remaining(b) != 0)
                return xtce_pk_fail(err, XTCE_PK_BAD_LENGTH, "batch", NULL);
        return 0;
}

#ifdef __cplusplus
}
#endif

#if defined(__clang__)
#pragma float_control(pop)
#elif defined(__GNUC__)
#pragma GCC pop_options
#endif

#endif /* TCSXTCE_PACKET_H */
