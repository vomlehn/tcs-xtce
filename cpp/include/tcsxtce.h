/* The packet runtime for C11 and C++: the functions, types, constants and
 * macros that the packet codecs tcs-xtce generates from a mission's XTCE
 * document call, and that programs using them may call too.
 *
 * tcs-xtce (python/tcs_xtce/compiler) turns the containers and
 * meta-commands of a mission database into C structs and functions.  The
 * generated code reads packets with an xtce_pk_reader and writes them with
 * an xtce_pk_writer into a buffer the caller owns; this header declares
 * those and the integer, float, string and calibration functions they
 * call, and the xtce_bn_ functions on integers of any number of bytes,
 * which mirror the Rust crate bnum.
 *
 * The functions are defined in Rust, by the crate rust/tcsxtce-c, on the
 * Rust runtime tcsxtce: link with -ltcsxtce (libtcsxtce.a or
 * libtcsxtce.so) and -lm.  The header itself holds declarations, constants
 * and macros -- but for xtce_pk_dfa_match and xtce_pk_pattern_alarm, which
 * stay here in C (see xtce_pk_dfa) -- and compiles both as C11 and as
 * C++.  Nothing is allocated:
 * callers preallocate buffers, typically of the generated *_MAX_BYTES
 * size, and reuse them for every packet.
 *
 * Every fallible xtce_pk_ function returns 0 (XTCE_PK_OK) on success or an
 * error code, and fills in the xtce_pk_error it was given (which may be
 * NULL).
 *
 * A function that takes a buffer and its size is declared taking one
 * xtce_bytes_ref or xtce_bytes_mut, which the library defines it with,
 * and a function-like macro of the same name, defined after the
 * declaration, makes that from the pointer and the size that C passes,
 * so that it is called as it always has been.  Its arguments may be
 * evaluated more than once.  Write (name)(...) to call the function
 * itself.
 *
 * Threads: the library has no state of its own, so any function may be
 * called from several threads at once on different objects.  An object
 * that a function changes -- a reader, writer, error, text, alarm state,
 * line decoder, frame or flag synchronizer, batch, or an integer being
 * written -- is used by one thread at a time; objects that functions
 * only read, such as specs, tables and the packets being decoded, may be
 * shared by any number of threads.  A function the application gives
 * (a transform, custom checksum or algorithm, or frame callback) is
 * called on the thread that called the library.
 */
#ifndef TCSXTCE_H
#define TCSXTCE_H

#include <float.h>
#include <math.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef __cplusplus
#include <initializer_list>
extern "C" {
#endif

/* --- buffers ----------------------------------------------------------- */

/* Bytes the library reads: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_bytes_ref {
        /* The first byte. */
        const uint8_t* ptr;
        /* How many bytes there are. */
        size_t len;
} xtce_bytes_ref;

/* Bytes the library writes: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_bytes_mut {
        /* The first byte. */
        uint8_t* ptr;
        /* How many bytes there are. */
        size_t len;
} xtce_bytes_mut;

/* An expression of struct type `T` from its members, in C (a compound
 * literal) and in C++. */
#ifdef __cplusplus
#define XTCE_LIT_(T, ...) (T{__VA_ARGS__})
#else
#define XTCE_LIT_(T, ...) ((T){__VA_ARGS__})
#endif

/* The `n` bytes at `p`, which isn't NULL, for the library to read. */
#define XTCE_REF(p, n) \
        XTCE_LIT_(xtce_bytes_ref, (const uint8_t*)(p), (size_t)(n))
/* The `n` bytes at `p`, which isn't NULL, for the library to write. */
#define XTCE_MUT(p, n) XTCE_LIT_(xtce_bytes_mut, (uint8_t*)(p), (size_t)(n))
/* As XTCE_REF, but `p` may be NULL, which gives no bytes.  Comparing with
 * NULL, after a cast, keeps compilers from warning when `p` is an array. */
#define XTCE_REF0(p, n)                                                \
        XTCE_LIT_(xtce_bytes_ref,                                      \
                  ((const void*)(p) != NULL) ? (const uint8_t*)(p)     \
                                             : (const uint8_t*)"",     \
                  ((const void*)(p) != NULL) ? (size_t)(n) : (size_t)0)
/* As XTCE_MUT, but `p` may be NULL, which gives no bytes. */
#define XTCE_MUT0(p, n)                                                \
        XTCE_LIT_(xtce_bytes_mut,                                      \
                  ((const void*)(p) != NULL) ? (uint8_t*)(p)           \
                                             : (uint8_t*)"",           \
                  ((const void*)(p) != NULL) ? (size_t)(n) : (size_t)0)

/* --- integers of any number of bytes ---------------------------------- */

/* Fixed-width integers of any number of bytes, which mirror the Rust crate
 * bnum (https://docs.rs/bnum), which the Rust runtime uses for integers of
 * more than 128 bits, so that C, C++ and Rust hold and compute them alike.
 * An integer is `n` bytes, least significant first, and two's complement
 * when it is signed.
 *
 * Every function is called with its integers as byte pointers, their size
 * `n` in bytes (at least 1) and whether they are signed `s`, and is named
 * after the bnum method it mirrors: xtce_bn_wrapping_add is bnum's
 * wrapping_add.  The overflowing_ functions return whether the operation
 * overflowed, and the checked_ ones whether it succeeded, leaving `out`
 * unspecified when not.  The result `out` may be one of the operands,
 * except where a function says otherwise; integers that overlap without
 * starting at the same byte are not allowed.  Shift amounts and radixes
 * are unsigned ints, as in bnum.
 *
 * Nothing is allocated; where a function needs room to work it takes a
 * `scratch` buffer of `n` bytes, which must not be one of its integers:
 * if it is, the function fails.
 *
 * Each function is declared taking slices, as the library defines it,
 * and its macro makes them from the pointers and sizes that C passes.  An
 * operand that is the output is given as no bytes, which the library
 * reads as the output, so that it is never given bytes to read that it
 * also writes. */

/* Declares `name`, an integer of `n` bytes: a struct, so that it can be
 * assigned and returned, holding them in `bytes`. */
#define XTCE_BN_TYPEDEF(name, n)    \
        typedef struct name {       \
                uint8_t bytes[n];   \
        } name

/* An expression of struct type `T` from a brace-enclosed initializer, in C
 * (a compound literal) and in C++. */
#ifdef __cplusplus
#define XTCE_BN_LIT(T, ...) (T __VA_ARGS__)
#else
#define XTCE_BN_LIT(T, ...) ((T)__VA_ARGS__)
#endif

/* Why xtce_bn_from_str_radix failed, as Rust's IntErrorKind gives it. */
enum {
        /* It parsed the text. */
        XTCE_BN_OK = 0,
        /* There was no text. */
        XTCE_BN_EMPTY,
        /* A character is no digit of the radix. */
        XTCE_BN_INVALID_DIGIT,
        /* The value is above the type's largest. */
        XTCE_BN_POS_OVERFLOW,
        /* The value is below the type's smallest. */
        XTCE_BN_NEG_OVERFLOW,
};

/* Whether `p` and `q` point at the same byte. */
#define XTCE_BN_SAME_(p, q) ((const void*)(p) == (const void*)(q))
/* The `n` bytes at `p`, an operand of a function that writes `out`: none
 * if `p` is `out`, which the library then reads in its place. */
#define XTCE_BN_IN_(p, out, n)                                           \
        XTCE_LIT_(xtce_bytes_ref,                                        \
                  XTCE_BN_SAME_(p, out) ? (const uint8_t*)""             \
                                        : (const uint8_t*)(p),           \
                  XTCE_BN_SAME_(p, out) ? (size_t)0 : (size_t)(n))
/* Whether `p` is `x`, `y` or `z`. */
#define XTCE_BN_CLASH_(p, x, y, z) \
        (XTCE_BN_SAME_(p, x) || XTCE_BN_SAME_(p, y) || XTCE_BN_SAME_(p, z))
/* The `n` bytes at `p`, which a function writes besides its output: none
 * if `p` is `x`, `y` or `z`, which the function refuses. */
#define XTCE_BN_ROOM_(p, n, x, y, z)                                     \
        XTCE_LIT_(xtce_bytes_mut,                                        \
                  XTCE_BN_CLASH_(p, x, y, z) ? (uint8_t*)""              \
                                             : (uint8_t*)(p),            \
                  XTCE_BN_CLASH_(p, x, y, z) ? (size_t)0 : (size_t)(n))
/* The output `out` of `n` bytes, which holds `a` of `na` bytes too when it
 * is `a`. */
#define XTCE_BN_OUT_(out, n, a, na)                                      \
        XTCE_MUT(out, XTCE_BN_SAME_(out, a) && (na) > (n) ? (na) : (n))

/* --- bits and constants --- */

/** Whether an integer is negative; called as (a, n, s).
 *
 * @param a  The integer.
 * @param s  Whether it is signed.
 * @return   True if it is signed and its top bit is set. */
bool xtce_bn_is_negative(xtce_bytes_ref a, bool s);
#define xtce_bn_is_negative(a, n, s) xtce_bn_is_negative(XTCE_REF(a, n), (s))

/** Whether an integer is zero; called as (a, n).
 *
 * @param a  The integer.
 * @return   True if every byte is zero. */
bool xtce_bn_is_zero(xtce_bytes_ref a);
#define xtce_bn_is_zero(a, n) xtce_bn_is_zero(XTCE_REF(a, n))

/** Whether an integer is one; called as (a, n).
 *
 * @param a  The integer.
 * @return   True if its value is 1. */
bool xtce_bn_is_one(xtce_bytes_ref a);
#define xtce_bn_is_one(a, n) xtce_bn_is_one(XTCE_REF(a, n))

/** Whether an integer is more than zero; called as (a, n, s).
 *
 * @param a  The integer.
 * @param s  Whether it is signed.
 * @return   True if it is neither negative nor zero. */
bool xtce_bn_is_positive(xtce_bytes_ref a, bool s);
#define xtce_bn_is_positive(a, n, s) xtce_bn_is_positive(XTCE_REF(a, n), (s))

/** The sign of an integer; called as (a, n, s).
 *
 * @param a  The integer.
 * @param s  Whether it is signed.
 * @return   -1, 0 or 1. */
int xtce_bn_signum(xtce_bytes_ref a, bool s);
#define xtce_bn_signum(a, n, s) xtce_bn_signum(XTCE_REF(a, n), (s))

/** Bit `k` of an integer; called as (a, n, k).
 *
 * @param a  The integer.
 * @param k  The bit's number, 0 being the least significant.
 * @return   The bit; false past the integer's top. */
bool xtce_bn_bit(xtce_bytes_ref a, unsigned k);
#define xtce_bn_bit(a, n, k) xtce_bn_bit(XTCE_REF(a, n), (k))

/** Sets or clears bit `k` of an integer, nothing past its top; called as
 * (a, n, k, value).
 *
 * @param a      The integer.
 * @param k      The bit's number, 0 being the least significant.
 * @param value  Whether to set it. */
void xtce_bn_set_bit(xtce_bytes_mut a, unsigned k, bool value);
#define xtce_bn_set_bit(a, n, k, value) \
        xtce_bn_set_bit(XTCE_MUT(a, n), (k), (value))

/** Sets an integer to zero; called as (out, n).
 *
 * @param out  The integer. */
void xtce_bn_zero(xtce_bytes_mut out);
#define xtce_bn_zero(out, n) xtce_bn_zero(XTCE_MUT(out, n))

/** Sets an integer to one; called as (out, n).
 *
 * @param out  The integer. */
void xtce_bn_one(xtce_bytes_mut out);
#define xtce_bn_one(out, n) xtce_bn_one(XTCE_MUT(out, n))

/** Sets an integer to its type's smallest value, MIN; called as (out, n,
 * s).
 *
 * @param out  The integer.
 * @param s    Whether it is signed. */
void xtce_bn_min(xtce_bytes_mut out, bool s);
#define xtce_bn_min(out, n, s) xtce_bn_min(XTCE_MUT(out, n), (s))

/** Sets an integer to its type's largest value, MAX; called as (out, n,
 * s).
 *
 * @param out  The integer.
 * @param s    Whether it is signed. */
void xtce_bn_max(xtce_bytes_mut out, bool s);
#define xtce_bn_max(out, n, s) xtce_bn_max(XTCE_MUT(out, n), (s))

/* --- conversions --- */

/** Converts an integer of `na` bytes to one of `n` bytes, as Rust's `as`
 * converts: truncated, or extended with its sign if it is signed; called
 * as (out, n, a, na, sa).
 *
 * @param out  The result, in its first `n` bytes; when `a` is the output,
 *             it holds `a` too.
 * @param n    The result's size in bytes.
 * @param a    The integer, or no bytes for the output.
 * @param na   Its size in bytes, at least 1.
 * @param sa   Whether it is signed. */
void xtce_bn_cast(xtce_bytes_mut out, size_t n, xtce_bytes_ref a, size_t na,
                  bool sa);
#define xtce_bn_cast(out, n, a, na, sa)                                    \
        xtce_bn_cast(XTCE_BN_OUT_(out, n, a, na), (n),                     \
                     XTCE_BN_IN_(a, out, na), (na), (sa))

/** Whether an integer has the same value as an integer of another size
 * and signedness: whether xtce_bn_cast keeps it; called as (a, na, sa, n,
 * s).
 *
 * @param a   The integer.
 * @param sa  Whether it is signed.
 * @param n   The size of the other integer in bytes.
 * @param s   Whether the other integer is signed.
 * @return    True if `a`'s value is in the other integer's range. */
bool xtce_bn_fits(xtce_bytes_ref a, bool sa, size_t n, bool s);
#define xtce_bn_fits(a, na, sa, n, s) \
        xtce_bn_fits(XTCE_REF(a, na), (sa), (n), (s))

/** Sets an integer to an unsigned 64-bit value, truncated; called as
 * (out, n, v).
 *
 * @param out  The integer.
 * @param v    The value. */
void xtce_bn_from_u64(xtce_bytes_mut out, uint64_t v);
#define xtce_bn_from_u64(out, n, v) xtce_bn_from_u64(XTCE_MUT(out, n), (v))

/** Sets an integer to a signed 64-bit value, truncated; called as (out,
 * n, v).
 *
 * @param out  The integer.
 * @param v    The value. */
void xtce_bn_from_i64(xtce_bytes_mut out, int64_t v);
#define xtce_bn_from_i64(out, n, v) xtce_bn_from_i64(XTCE_MUT(out, n), (v))

/** Converts an integer to a uint64_t, if it fits one; called as (a, n, s,
 * out).
 *
 * @param a    The integer.
 * @param s    Whether it is signed.
 * @param out  Where to put the value; left alone if it doesn't fit.
 * @return     Whether `a` fits a uint64_t. */
bool xtce_bn_to_u64(xtce_bytes_ref a, bool s, uint64_t* out);
#define xtce_bn_to_u64(a, n, s, out) \
        xtce_bn_to_u64(XTCE_REF(a, n), (s), (out))

/** Converts an integer to an int64_t, if it fits one; called as (a, n, s,
 * out).
 *
 * @param a    The integer.
 * @param s    Whether it is signed.
 * @param out  Where to put the value; left alone if it doesn't fit.
 * @return     Whether `a` fits an int64_t. */
bool xtce_bn_to_i64(xtce_bytes_ref a, bool s, int64_t* out);
#define xtce_bn_to_i64(a, n, s, out) \
        xtce_bn_to_i64(XTCE_REF(a, n), (s), (out))

/** Reads an integer from bytes least significant first; a signed integer
 * takes the slice's top bit as its sign, as bnum does; called as (out, n,
 * s, src, len).
 *
 * @param out  Where to put the integer, in its first `n` bytes; left
 *             alone if it doesn't fit.  When `src` is the output it holds
 *             the bytes too.
 * @param n    The integer's size in bytes, at least 1.
 * @param s    Whether the integer, and so the slice, is signed.
 * @param src  The bytes, or no bytes for the output.
 * @param len  How many there are; none is zero.
 * @return     False if the slice's value doesn't fit the integer. */
bool xtce_bn_from_le_slice(xtce_bytes_mut out, size_t n, bool s,
                           xtce_bytes_ref src, size_t len);
#define xtce_bn_from_le_slice(out, n, s, src, len)                         \
        xtce_bn_from_le_slice(XTCE_BN_OUT_(out, n, src, len), (n), (s),    \
                              XTCE_BN_IN_(src, out, len), (len))

/** Reads an integer from bytes most significant first, as
 * xtce_bn_from_le_slice does from bytes least significant first; called as
 * (out, n, s, src, len).
 *
 * @param out  Where to put the integer, in its first `n` bytes; left
 *             alone if it doesn't fit.  When `src` is the output it holds
 *             the bytes too.
 * @param n    The integer's size in bytes, at least 1.
 * @param s    Whether the integer, and so the slice, is signed.
 * @param src  The bytes, or no bytes for the output.
 * @param len  How many there are; none is zero.
 * @return     False if the slice's value doesn't fit the integer. */
bool xtce_bn_from_be_slice(xtce_bytes_mut out, size_t n, bool s,
                           xtce_bytes_ref src, size_t len);
#define xtce_bn_from_be_slice(out, n, s, src, len)                         \
        xtce_bn_from_be_slice(XTCE_BN_OUT_(out, n, src, len), (n), (s),    \
                              XTCE_BN_IN_(src, out, len), (len))

/** Reverses the order of an integer's bytes: little to big endian, or
 * back; called as (out, a, n).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output. */
void xtce_bn_swap_bytes(xtce_bytes_mut out, xtce_bytes_ref a);
#define xtce_bn_swap_bytes(out, a, n) \
        xtce_bn_swap_bytes(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n))

/** The bytes of an integer most significant first; called as (out, a, n).
 *
 * @param out  Where to put the bytes.
 * @param a    The integer, or no bytes for the output. */
void xtce_bn_to_be_bytes(xtce_bytes_mut out, xtce_bytes_ref a);
#define xtce_bn_to_be_bytes(out, a, n) \
        xtce_bn_to_be_bytes(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n))

/** Reverses the order of an integer's bits; called as (out, a, n).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output. */
void xtce_bn_reverse_bits(xtce_bytes_mut out, xtce_bytes_ref a);
#define xtce_bn_reverse_bits(out, a, n) \
        xtce_bn_reverse_bits(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n))

/* --- comparison --- */

/** Compares two integers of the same type; called as (a, b, n, s).
 *
 * @param a  The first operand.
 * @param b  The second operand, of `a`'s size.
 * @param s  Whether they are signed.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_bn_cmp(xtce_bytes_ref a, xtce_bytes_ref b, bool s);
#define xtce_bn_cmp(a, b, n, s) \
        xtce_bn_cmp(XTCE_REF(a, n), XTCE_REF(b, n), (s))

/** Compares two integers of any sizes and signedness as their values
 * compare; called as (a, na, sa, b, nb, sb).
 *
 * @param a   The first integer.
 * @param sa  Whether it is signed.
 * @param b   The second integer.
 * @param sb  Whether it is signed.
 * @return    -1, 0 or 1 as `a` is less than, equal to or greater than
 *            `b`. */
int xtce_bn_cmp_mixed(xtce_bytes_ref a, bool sa, xtce_bytes_ref b, bool sb);
#define xtce_bn_cmp_mixed(a, na, sa, b, nb, sb) \
        xtce_bn_cmp_mixed(XTCE_REF(a, na), (sa), XTCE_REF(b, nb), (sb))

/** Sets `out` to the smaller of two integers; called as (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output.
 * @param s    Whether they are signed. */
void xtce_bn_min_of(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b,
                    bool s);
#define xtce_bn_min_of(out, a, b, n, s)                                    \
        xtce_bn_min_of(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),           \
                       XTCE_BN_IN_(b, out, n), (s))

/** Sets `out` to the larger of two integers; called as (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output.
 * @param s    Whether they are signed. */
void xtce_bn_max_of(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b,
                    bool s);
#define xtce_bn_max_of(out, a, b, n, s)                                    \
        xtce_bn_max_of(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),           \
                       XTCE_BN_IN_(b, out, n), (s))

/* --- bitwise operations --- */

/** Inverts every bit of an integer; called as (out, a, n).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output. */
void xtce_bn_not(xtce_bytes_mut out, xtce_bytes_ref a);
#define xtce_bn_not(out, a, n) \
        xtce_bn_not(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n))

/** The bitwise AND of two integers; called as (out, a, b, n).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output. */
void xtce_bn_bitand(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b);
#define xtce_bn_bitand(out, a, b, n)                                       \
        xtce_bn_bitand(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),           \
                       XTCE_BN_IN_(b, out, n))

/** The bitwise OR of two integers; called as (out, a, b, n).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output. */
void xtce_bn_bitor(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b);
#define xtce_bn_bitor(out, a, b, n)                                        \
        xtce_bn_bitor(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),            \
                      XTCE_BN_IN_(b, out, n))

/** The bitwise exclusive OR of two integers; called as (out, a, b, n).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output. */
void xtce_bn_bitxor(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b);
#define xtce_bn_bitxor(out, a, b, n)                                       \
        xtce_bn_bitxor(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),           \
                       XTCE_BN_IN_(b, out, n))

/** Counts the bits of an integer that are set; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of one bits. */
unsigned xtce_bn_count_ones(xtce_bytes_ref a);
#define xtce_bn_count_ones(a, n) xtce_bn_count_ones(XTCE_REF(a, n))

/** Counts the bits of an integer that are clear; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of zero bits. */
unsigned xtce_bn_count_zeros(xtce_bytes_ref a);
#define xtce_bn_count_zeros(a, n) xtce_bn_count_zeros(XTCE_REF(a, n))

/** Counts an integer's leading (most significant) bits that equal `one`;
 * called as (a, n, one).
 *
 * @param a    The integer.
 * @param one  Whether to count ones rather than zeros.
 * @return     The number of such bits, up to 8 * `n`. */
unsigned xtce_bn_leading_(xtce_bytes_ref a, bool one);
#define xtce_bn_leading_(a, n, one) xtce_bn_leading_(XTCE_REF(a, n), (one))

/** Counts an integer's trailing (least significant) bits that equal
 * `one`; called as (a, n, one).
 *
 * @param a    The integer.
 * @param one  Whether to count ones rather than zeros.
 * @return     The number of such bits, up to 8 * `n`. */
unsigned xtce_bn_trailing_(xtce_bytes_ref a, bool one);
#define xtce_bn_trailing_(a, n, one) xtce_bn_trailing_(XTCE_REF(a, n), (one))

/** Counts an integer's leading zero bits; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of leading zeros. */
unsigned xtce_bn_leading_zeros(xtce_bytes_ref a);
#define xtce_bn_leading_zeros(a, n) xtce_bn_leading_zeros(XTCE_REF(a, n))

/** Counts an integer's leading one bits; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of leading ones. */
unsigned xtce_bn_leading_ones(xtce_bytes_ref a);
#define xtce_bn_leading_ones(a, n) xtce_bn_leading_ones(XTCE_REF(a, n))

/** Counts an integer's trailing zero bits; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of trailing zeros. */
unsigned xtce_bn_trailing_zeros(xtce_bytes_ref a);
#define xtce_bn_trailing_zeros(a, n) xtce_bn_trailing_zeros(XTCE_REF(a, n))

/** Counts an integer's trailing one bits; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of trailing ones. */
unsigned xtce_bn_trailing_ones(xtce_bytes_ref a);
#define xtce_bn_trailing_ones(a, n) xtce_bn_trailing_ones(XTCE_REF(a, n))

/** The bits needed to hold an integer as unsigned: its bits less its
 * leading zeros; called as (a, n).
 *
 * @param a  The integer.
 * @return   The number of bits. */
unsigned xtce_bn_bit_width(xtce_bytes_ref a);
#define xtce_bn_bit_width(a, n) xtce_bn_bit_width(XTCE_REF(a, n))

/** Whether an integer, as unsigned, is a power of two; called as (a, n).
 *
 * @param a  The integer.
 * @return   True if exactly one bit is set. */
bool xtce_bn_is_power_of_two(xtce_bytes_ref a);
#define xtce_bn_is_power_of_two(a, n) xtce_bn_is_power_of_two(XTCE_REF(a, n))

/* --- shifts and rotations --- */

/** Shifts an integer left by any number of bits, zeros coming in; called
 * as (out, a, n, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param k    The number of bits; 8 * `n` or more gives zero. */
void xtce_bn_shl_bits_(xtce_bytes_mut out, xtce_bytes_ref a, size_t k);
#define xtce_bn_shl_bits_(out, a, n, k) \
        xtce_bn_shl_bits_(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** Shifts an integer right by any number of bits, copies of `fill` coming
 * in; called as (out, a, n, k, fill).
 *
 * @param out   Where to put the result.
 * @param a     The integer, or no bytes for the output.
 * @param k     The number of bits; 8 * `n` or more leaves only `fill`.
 * @param fill  The byte shifted in: 0, or 0xff to extend a sign. */
void xtce_bn_shr_bits_(xtce_bytes_mut out, xtce_bytes_ref a, size_t k,
                       uint8_t fill);
#define xtce_bn_shr_bits_(out, a, n, k, fill)                              \
        xtce_bn_shr_bits_(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k),   \
                          (fill))

/** bnum's overflowing_shl: the shift is taken modulo the number of bits;
 * called as (out, a, n, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param k    The number of bits.
 * @return     Whether `k` was the number of bits or more. */
bool xtce_bn_overflowing_shl(xtce_bytes_mut out, xtce_bytes_ref a,
                             unsigned k);
#define xtce_bn_overflowing_shl(out, a, n, k) \
        xtce_bn_overflowing_shl(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** bnum's overflowing_shr: the shift is taken modulo the number of bits,
 * and a signed integer shifts in copies of its sign; called as (out, a,
 * n, s, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @param k    The number of bits.
 * @return     Whether `k` was the number of bits or more. */
bool xtce_bn_overflowing_shr(xtce_bytes_mut out, xtce_bytes_ref a, bool s,
                             unsigned k);
#define xtce_bn_overflowing_shr(out, a, n, s, k)                           \
        xtce_bn_overflowing_shr(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                (s), (k))

/** bnum's wrapping_shl; called as (out, a, n, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param k    The number of bits, taken modulo 8 * `n`. */
void xtce_bn_wrapping_shl(xtce_bytes_mut out, xtce_bytes_ref a, unsigned k);
#define xtce_bn_wrapping_shl(out, a, n, k) \
        xtce_bn_wrapping_shl(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** bnum's wrapping_shr; called as (out, a, n, s, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @param k    The number of bits, taken modulo 8 * `n`. */
void xtce_bn_wrapping_shr(xtce_bytes_mut out, xtce_bytes_ref a, bool s,
                          unsigned k);
#define xtce_bn_wrapping_shr(out, a, n, s, k)                              \
        xtce_bn_wrapping_shr(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),     \
                             (s), (k))

/** bnum's checked_shl; called as (out, a, n, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param k    The number of bits.
 * @return     False if `k` is the number of bits or more. */
bool xtce_bn_checked_shl(xtce_bytes_mut out, xtce_bytes_ref a, unsigned k);
#define xtce_bn_checked_shl(out, a, n, k) \
        xtce_bn_checked_shl(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** bnum's checked_shr; called as (out, a, n, s, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @param k    The number of bits.
 * @return     False if `k` is the number of bits or more. */
bool xtce_bn_checked_shr(xtce_bytes_mut out, xtce_bytes_ref a, bool s,
                         unsigned k);
#define xtce_bn_checked_shr(out, a, n, s, k)                               \
        xtce_bn_checked_shr(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s), \
                            (k))

/** Shifts left by any number of bits, every bit shifted out for that many
 * or more; called as (out, a, n, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param k    The number of bits. */
void xtce_bn_unbounded_shl(xtce_bytes_mut out, xtce_bytes_ref a, unsigned k);
#define xtce_bn_unbounded_shl(out, a, n, k) \
        xtce_bn_unbounded_shl(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** Shifts right by any number of bits, only copies of the sign left for
 * that many or more; called as (out, a, n, s, k).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @param k    The number of bits. */
void xtce_bn_unbounded_shr(xtce_bytes_mut out, xtce_bytes_ref a, bool s,
                           unsigned k);
#define xtce_bn_unbounded_shr(out, a, n, s, k)                             \
        xtce_bn_unbounded_shr(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),    \
                              (s), (k))

/** Rotates an integer's bits left (toward the most significant); called
 * as (out, a, n, k).
 *
 * @param out  Where to put the result; it must not be `a`.
 * @param a    The integer.
 * @param k    The number of bits, taken modulo 8 * `n`. */
void xtce_bn_rotate_left(xtce_bytes_mut out, xtce_bytes_ref a, unsigned k);
#define xtce_bn_rotate_left(out, a, n, k) \
        xtce_bn_rotate_left(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/** Rotates an integer's bits right (toward the least significant); called
 * as (out, a, n, k).
 *
 * @param out  Where to put the result; it must not be `a`.
 * @param a    The integer.
 * @param k    The number of bits, taken modulo 8 * `n`. */
void xtce_bn_rotate_right(xtce_bytes_mut out, xtce_bytes_ref a, unsigned k);
#define xtce_bn_rotate_right(out, a, n, k) \
        xtce_bn_rotate_right(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (k))

/* --- addition and subtraction --- */

/** Adds two integers and a carry, as unsigned; called as (out, a, b, n,
 * carry).
 *
 * @param out    Where to put the result.
 * @param a      The first operand, or no bytes for the output.
 * @param b      The second operand, or no bytes for the output.
 * @param carry  The carry in, 0 or 1.
 * @return       The carry out, 0 or 1. */
unsigned xtce_bn_add_(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b,
                      unsigned carry);
#define xtce_bn_add_(out, a, b, n, carry)                                  \
        xtce_bn_add_(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),             \
                     XTCE_BN_IN_(b, out, n), (carry))

/** Subtracts one integer from another, as unsigned; called as (out, a, b,
 * n).
 *
 * @param out  Where to put the result.
 * @param a    The integer subtracted from, or no bytes for the output.
 * @param b    The integer subtracted, or no bytes for the output.
 * @return     The borrow out, 0 or 1. */
unsigned xtce_bn_sub_(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b);
#define xtce_bn_sub_(out, a, b, n)                                         \
        xtce_bn_sub_(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),             \
                     XTCE_BN_IN_(b, out, n))

/** Adds two integers, wrapping on overflow; called as (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output.
 * @param s    Whether they are signed.
 * @return     Whether the sum overflowed. */
bool xtce_bn_overflowing_add(xtce_bytes_mut out, xtce_bytes_ref a,
                             xtce_bytes_ref b, bool s);
#define xtce_bn_overflowing_add(out, a, b, n, s)                           \
        xtce_bn_overflowing_add(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                XTCE_BN_IN_(b, out, n), (s))

/** Subtracts one integer from another, wrapping on overflow; called as
 * (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer subtracted from, or no bytes for the output.
 * @param b    The integer subtracted, or no bytes for the output.
 * @param s    Whether they are signed.
 * @return     Whether the difference overflowed. */
bool xtce_bn_overflowing_sub(xtce_bytes_mut out, xtce_bytes_ref a,
                             xtce_bytes_ref b, bool s);
#define xtce_bn_overflowing_sub(out, a, b, n, s)                           \
        xtce_bn_overflowing_sub(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                XTCE_BN_IN_(b, out, n), (s))

/** Negates an integer, wrapping on overflow: an unsigned integer
 * overflows unless it is zero, and a signed one only if it is MIN; called
 * as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @return     Whether the negation overflowed. */
bool xtce_bn_overflowing_neg(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_overflowing_neg(out, a, n, s) \
        xtce_bn_overflowing_neg(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** Takes an integer's absolute value, wrapping on overflow (MIN stays
 * MIN); called as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @return     Whether it overflowed, which only MIN does. */
bool xtce_bn_overflowing_abs(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_overflowing_abs(out, a, n, s) \
        xtce_bn_overflowing_abs(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** An integer's absolute value as unsigned, which always fits; called as
 * (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed. */
void xtce_bn_unsigned_abs(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_unsigned_abs(out, a, n, s) \
        xtce_bn_unsigned_abs(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** The absolute difference |a - b| of two integers, as unsigned, which
 * always fits; called as (out, a, b, n, s).
 *
 * @param out  Where to put the difference; it must not be `a` or `b`.
 * @param a    The first operand.
 * @param b    The second operand.
 * @param s    Whether they are signed. */
void xtce_bn_abs_diff(xtce_bytes_mut out, xtce_bytes_ref a, xtce_bytes_ref b,
                      bool s);
#define xtce_bn_abs_diff(out, a, b, n, s)                                  \
        xtce_bn_abs_diff(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),         \
                         XTCE_BN_IN_(b, out, n), (s))

/* --- multiplication and division --- */

/** Whether an unsigned magnitude fits a signed integer of the same size:
 * whether it is at most MAX, or at most 2^(8n-1), MIN's magnitude, if
 * `neg`; called as (a, n, neg).
 *
 * @param a    The magnitude.
 * @param neg  Whether the value is negative.
 * @return     True if the signed value fits. */
bool xtce_bn_mag_fits_(xtce_bytes_ref a, bool neg);
#define xtce_bn_mag_fits_(a, n, neg) xtce_bn_mag_fits_(XTCE_REF(a, n), (neg))

/** Negates an integer in place, ignoring overflow; called as (a, n).
 *
 * @param a  The integer. */
void xtce_bn_negate_(xtce_bytes_mut a);
#define xtce_bn_negate_(a, n) xtce_bn_negate_(XTCE_MUT(a, n))

/** Multiplies two integers, wrapping on overflow; called as (out, a, b, n,
 * s).
 *
 * @param out  Where to put the product; it must not be `a` or `b`.
 * @param a    The first operand.
 * @param b    The second operand.
 * @param s    Whether they are signed.
 * @return     Whether the product overflowed. */
bool xtce_bn_overflowing_mul(xtce_bytes_mut out, xtce_bytes_ref a,
                             xtce_bytes_ref b, bool s);
#define xtce_bn_overflowing_mul(out, a, b, n, s)                           \
        xtce_bn_overflowing_mul(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                XTCE_BN_IN_(b, out, n), (s))

/** Divides one integer by another, rounding toward zero as Rust does, so
 * that the remainder has the sign of the dividend; MIN / -1 overflows to
 * MIN, with a remainder of 0.  Apart from `q` and `a`, none of the
 * integers may be the same; called as (q, r, a, b, n, s, overflow).
 *
 * @param q         Where to put the quotient; it may be `a`.
 * @param r         Where to put the remainder; no bytes, as when it is
 *                  one of the others, fails.
 * @param a         The dividend, or no bytes for `q`.
 * @param b         The divisor, or no bytes for `q`.
 * @param s         Whether they are signed.
 * @param overflow  If not NULL, set to whether the quotient overflowed.
 * @return          False, leaving `q` and `r` unspecified, if `b` is zero
 *                  or `r` has no bytes. */
bool xtce_bn_div_rem_(xtce_bytes_mut q, xtce_bytes_mut r, xtce_bytes_ref a,
                      xtce_bytes_ref b, bool s, bool* overflow);
#define xtce_bn_div_rem_(q, r, a, b, n, s, overflow)                       \
        xtce_bn_div_rem_(XTCE_MUT(q, n), XTCE_BN_ROOM_(r, n, q, a, b),     \
                         XTCE_BN_IN_(a, q, n), XTCE_BN_IN_(b, q, n), (s),  \
                         (overflow))

/** Divides one integer by another, rounding toward zero; called as (out,
 * a, b, n, s, scratch).
 *
 * @param out      Where to put the quotient; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the remainder, `n` bytes.
 * @return         False, leaving `out` unspecified, if `b` is zero or the
 *                 quotient overflows (MIN / -1). */
bool xtce_bn_checked_div(xtce_bytes_mut out, xtce_bytes_ref a,
                         xtce_bytes_ref b, bool s, xtce_bytes_mut scratch);
#define xtce_bn_checked_div(out, a, b, n, s, scratch)                      \
        xtce_bn_checked_div(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),      \
                            XTCE_BN_IN_(b, out, n), (s),                   \
                            XTCE_BN_ROOM_(scratch, n, out, a, b))

/** Takes the remainder of dividing one integer by another, rounding
 * toward zero, so that it has the sign of `a`; called as (out, a, b, n, s,
 * scratch).
 *
 * @param out      Where to put the remainder; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the quotient, `n` bytes.
 * @return         False, leaving `out` unspecified, if `b` is zero or the
 *                 quotient overflows (MIN % -1). */
bool xtce_bn_checked_rem(xtce_bytes_mut out, xtce_bytes_ref a,
                         xtce_bytes_ref b, bool s, xtce_bytes_mut scratch);
#define xtce_bn_checked_rem(out, a, b, n, s, scratch)                      \
        xtce_bn_checked_rem(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),      \
                            XTCE_BN_IN_(b, out, n), (s),                   \
                            XTCE_BN_ROOM_(scratch, n, out, a, b))

/** bnum's overflowing_div: divides one integer by another, rounding
 * toward zero and wrapping on overflow (MIN / -1 is MIN); called as (out,
 * a, b, n, s, scratch, ok).
 *
 * @param out      Where to put the quotient; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the remainder, `n` bytes.
 * @param ok       Set to false if `b` is zero, where bnum panics, leaving
 *                 `out` unspecified; to true otherwise.
 * @return         Whether the quotient overflowed. */
bool xtce_bn_overflowing_div(xtce_bytes_mut out, xtce_bytes_ref a,
                             xtce_bytes_ref b, bool s,
                             xtce_bytes_mut scratch, bool* ok);
#define xtce_bn_overflowing_div(out, a, b, n, s, scratch, ok)              \
        xtce_bn_overflowing_div(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                XTCE_BN_IN_(b, out, n), (s),               \
                                XTCE_BN_ROOM_(scratch, n, out, a, b), (ok))

/** bnum's overflowing_rem: takes the remainder of dividing one integer by
 * another, rounding toward zero (MIN % -1 is 0, and overflowed); called as
 * (out, a, b, n, s, scratch, ok).
 *
 * @param out      Where to put the remainder; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the quotient, `n` bytes.
 * @param ok       Set to false if `b` is zero, where bnum panics, leaving
 *                 `out` unspecified; to true otherwise.
 * @return         Whether the quotient overflowed. */
bool xtce_bn_overflowing_rem(xtce_bytes_mut out, xtce_bytes_ref a,
                             xtce_bytes_ref b, bool s,
                             xtce_bytes_mut scratch, bool* ok);
#define xtce_bn_overflowing_rem(out, a, b, n, s, scratch, ok)              \
        xtce_bn_overflowing_rem(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),  \
                                XTCE_BN_IN_(b, out, n), (s),               \
                                XTCE_BN_ROOM_(scratch, n, out, a, b), (ok))

/** Divides one integer by another, Euclidean style: the remainder is
 * never negative, and a = b * q + r.  Apart from `q` and `a`, none of the
 * integers may be the same; called as (q, r, a, b, n, s, overflow).
 *
 * @param q         Where to put the quotient; it may be `a`.
 * @param r         Where to put the remainder; no bytes, as when it is
 *                  one of the others, fails.
 * @param a         The dividend, or no bytes for `q`.
 * @param b         The divisor, or no bytes for `q`.
 * @param s         Whether they are signed.
 * @param overflow  If not NULL, set to whether the quotient overflowed.
 * @return          False, leaving `q` and `r` unspecified, if `b` is zero
 *                  or `r` has no bytes. */
bool xtce_bn_div_rem_euclid_(xtce_bytes_mut q, xtce_bytes_mut r,
                             xtce_bytes_ref a, xtce_bytes_ref b, bool s,
                             bool* overflow);
#define xtce_bn_div_rem_euclid_(q, r, a, b, n, s, overflow)                \
        xtce_bn_div_rem_euclid_(XTCE_MUT(q, n),                            \
                                XTCE_BN_ROOM_(r, n, q, a, b),              \
                                XTCE_BN_IN_(a, q, n), XTCE_BN_IN_(b, q, n),\
                                (s), (overflow))

/** Divides one integer by another, Euclidean style; called as (out, a, b,
 * n, s, scratch).
 *
 * @param out      Where to put the quotient; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the remainder, `n` bytes.
 * @return         False, leaving `out` unspecified, if `b` is zero or the
 *                 quotient overflows (MIN / -1). */
bool xtce_bn_checked_div_euclid(xtce_bytes_mut out, xtce_bytes_ref a,
                                xtce_bytes_ref b, bool s,
                                xtce_bytes_mut scratch);
#define xtce_bn_checked_div_euclid(out, a, b, n, s, scratch)               \
        xtce_bn_checked_div_euclid(XTCE_MUT(out, n),                       \
                                   XTCE_BN_IN_(a, out, n),                 \
                                   XTCE_BN_IN_(b, out, n), (s),            \
                                   XTCE_BN_ROOM_(scratch, n, out, a, b))

/** Takes the Euclidean remainder, never negative, of dividing one integer
 * by another; called as (out, a, b, n, s, scratch).
 *
 * @param out      Where to put the remainder; it may be `a`, but not `b`.
 * @param a        The dividend, or no bytes for the output.
 * @param b        The divisor, or no bytes for the output.
 * @param s        Whether they are signed.
 * @param scratch  Room for the quotient, `n` bytes.
 * @return         False, leaving `out` unspecified, if `b` is zero or the
 *                 quotient overflows (MIN % -1). */
bool xtce_bn_checked_rem_euclid(xtce_bytes_mut out, xtce_bytes_ref a,
                                xtce_bytes_ref b, bool s,
                                xtce_bytes_mut scratch);
#define xtce_bn_checked_rem_euclid(out, a, b, n, s, scratch)               \
        xtce_bn_checked_rem_euclid(XTCE_MUT(out, n),                       \
                                   XTCE_BN_IN_(a, out, n),                 \
                                   XTCE_BN_IN_(b, out, n), (s),            \
                                   XTCE_BN_ROOM_(scratch, n, out, a, b))

/* --- wrapping, checked and saturating forms --- */

/** Adds, wrapping on overflow; called as (out, a, b, n).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output. */
void xtce_bn_wrapping_add(xtce_bytes_mut out, xtce_bytes_ref a,
                          xtce_bytes_ref b);
#define xtce_bn_wrapping_add(out, a, b, n)                                 \
        xtce_bn_wrapping_add(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),     \
                             XTCE_BN_IN_(b, out, n))

/** Subtracts, wrapping on overflow; called as (out, a, b, n).
 *
 * @param out  Where to put the result.
 * @param a    The integer subtracted from, or no bytes for the output.
 * @param b    The integer subtracted, or no bytes for the output. */
void xtce_bn_wrapping_sub(xtce_bytes_mut out, xtce_bytes_ref a,
                          xtce_bytes_ref b);
#define xtce_bn_wrapping_sub(out, a, b, n)                                 \
        xtce_bn_wrapping_sub(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),     \
                             XTCE_BN_IN_(b, out, n))

/** Multiplies, wrapping on overflow; called as (out, a, b, n, s).
 *
 * @param out  Where to put the product; it must not be `a` or `b`.
 * @param a    The first operand.
 * @param b    The second operand.
 * @param s    Whether they are signed. */
void xtce_bn_wrapping_mul(xtce_bytes_mut out, xtce_bytes_ref a,
                          xtce_bytes_ref b, bool s);
#define xtce_bn_wrapping_mul(out, a, b, n, s)                              \
        xtce_bn_wrapping_mul(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),     \
                             XTCE_BN_IN_(b, out, n), (s))

/** Negates, wrapping on overflow; called as (out, a, n).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output. */
void xtce_bn_wrapping_neg(xtce_bytes_mut out, xtce_bytes_ref a);
#define xtce_bn_wrapping_neg(out, a, n) \
        xtce_bn_wrapping_neg(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n))

/** Takes the absolute value, MIN staying MIN; called as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed. */
void xtce_bn_wrapping_abs(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_wrapping_abs(out, a, n, s) \
        xtce_bn_wrapping_abs(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** Adds, failing on overflow; called as (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output.
 * @param s    Whether they are signed.
 * @return     False if the sum overflowed. */
bool xtce_bn_checked_add(xtce_bytes_mut out, xtce_bytes_ref a,
                         xtce_bytes_ref b, bool s);
#define xtce_bn_checked_add(out, a, b, n, s)                               \
        xtce_bn_checked_add(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),      \
                            XTCE_BN_IN_(b, out, n), (s))

/** Subtracts, failing on overflow; called as (out, a, b, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer subtracted from, or no bytes for the output.
 * @param b    The integer subtracted, or no bytes for the output.
 * @param s    Whether they are signed.
 * @return     False if the difference overflowed. */
bool xtce_bn_checked_sub(xtce_bytes_mut out, xtce_bytes_ref a,
                         xtce_bytes_ref b, bool s);
#define xtce_bn_checked_sub(out, a, b, n, s)                               \
        xtce_bn_checked_sub(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),      \
                            XTCE_BN_IN_(b, out, n), (s))

/** Multiplies, failing on overflow; called as (out, a, b, n, s).
 *
 * @param out  Where to put the product; it must not be `a` or `b`.
 * @param a    The first operand.
 * @param b    The second operand.
 * @param s    Whether they are signed.
 * @return     False if the product overflowed. */
bool xtce_bn_checked_mul(xtce_bytes_mut out, xtce_bytes_ref a,
                         xtce_bytes_ref b, bool s);
#define xtce_bn_checked_mul(out, a, b, n, s)                               \
        xtce_bn_checked_mul(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),      \
                            XTCE_BN_IN_(b, out, n), (s))

/** Negates, failing on overflow; called as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @return     False if the negation overflowed. */
bool xtce_bn_checked_neg(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_checked_neg(out, a, n, s) \
        xtce_bn_checked_neg(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** Takes the absolute value, failing for MIN; called as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed.
 * @return     False if `a` is MIN. */
bool xtce_bn_checked_abs(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_checked_abs(out, a, n, s) \
        xtce_bn_checked_abs(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** Sets an integer to the value an overflowing operation saturates to;
 * called as (out, n, s, negative).
 *
 * @param out       Where to put it.
 * @param s         Whether it is signed.
 * @param negative  Whether the exact result is negative: MIN if so, else
 *                  MAX. */
void xtce_bn_saturate_(xtce_bytes_mut out, bool s, bool negative);
#define xtce_bn_saturate_(out, n, s, negative) \
        xtce_bn_saturate_(XTCE_MUT(out, n), (s), (negative))

/** Adds, saturating at MIN or MAX on overflow; called as (out, a, b, n,
 * s).
 *
 * @param out  Where to put the result.
 * @param a    The first operand, or no bytes for the output.
 * @param b    The second operand, or no bytes for the output.
 * @param s    Whether they are signed. */
void xtce_bn_saturating_add(xtce_bytes_mut out, xtce_bytes_ref a,
                            xtce_bytes_ref b, bool s);
#define xtce_bn_saturating_add(out, a, b, n, s)                            \
        xtce_bn_saturating_add(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),   \
                               XTCE_BN_IN_(b, out, n), (s))

/** Subtracts, saturating at MIN or MAX on overflow; called as (out, a, b,
 * n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer subtracted from, or no bytes for the output.
 * @param b    The integer subtracted, or no bytes for the output.
 * @param s    Whether they are signed. */
void xtce_bn_saturating_sub(xtce_bytes_mut out, xtce_bytes_ref a,
                            xtce_bytes_ref b, bool s);
#define xtce_bn_saturating_sub(out, a, b, n, s)                            \
        xtce_bn_saturating_sub(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),   \
                               XTCE_BN_IN_(b, out, n), (s))

/** Multiplies, saturating at MIN or MAX on overflow; called as (out, a, b,
 * n, s).
 *
 * @param out  Where to put the product; it must not be `a` or `b`.
 * @param a    The first operand.
 * @param b    The second operand.
 * @param s    Whether they are signed. */
void xtce_bn_saturating_mul(xtce_bytes_mut out, xtce_bytes_ref a,
                            xtce_bytes_ref b, bool s);
#define xtce_bn_saturating_mul(out, a, b, n, s)                            \
        xtce_bn_saturating_mul(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n),   \
                               XTCE_BN_IN_(b, out, n), (s))

/** Negates, saturating at MIN or MAX on overflow; called as (out, a, n,
 * s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed. */
void xtce_bn_saturating_neg(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_saturating_neg(out, a, n, s) \
        xtce_bn_saturating_neg(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/** Takes the absolute value, MIN giving MAX; called as (out, a, n, s).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param s    Whether it is signed. */
void xtce_bn_saturating_abs(xtce_bytes_mut out, xtce_bytes_ref a, bool s);
#define xtce_bn_saturating_abs(out, a, n, s) \
        xtce_bn_saturating_abs(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (s))

/* --- small operands --- */

/** Computes out = a * m + add, as unsigned; called as (out, a, n, m, add).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param m    The multiplier, below 2^24.
 * @param add  The addend, below 2^24.
 * @return     The carry out: what is left above the `n` bytes. */
uint32_t xtce_bn_mul_small(xtce_bytes_mut out, xtce_bytes_ref a, uint32_t m,
                           uint32_t add);
#define xtce_bn_mul_small(out, a, n, m, add)                               \
        xtce_bn_mul_small(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (m),   \
                          (add))

/** Computes out = a / d, as unsigned; called as (out, a, n, d).
 *
 * @param out  Where to put the result.
 * @param a    The integer, or no bytes for the output.
 * @param d    The divisor, from 1 to 2^24.
 * @return     The remainder. */
uint32_t xtce_bn_div_small(xtce_bytes_mut out, xtce_bytes_ref a, uint32_t d);
#define xtce_bn_div_small(out, a, n, d) \
        xtce_bn_div_small(XTCE_MUT(out, n), XTCE_BN_IN_(a, out, n), (d))

/* --- text --- */

/** Writes an integer in a radix, with lowercase digits after a '-' if
 * negative, as bnum's to_str_radix does; called as (a, n, s, radix,
 * scratch, buf, cap).
 *
 * @param a        The integer, or no bytes for `scratch`.
 * @param s        Whether it is signed.
 * @param radix    The radix, 2 to 36.
 * @param scratch  `n` bytes of room to work in; `a` is left alone unless
 *                 it is `scratch`.
 * @param buf      Where to write the text, NUL-terminated, `cap` chars;
 *                 none if it is `a` or `scratch`, and then nothing is
 *                 written.
 * @return         The text's length without the NUL; if that is `cap` or
 *                 more, `buf` was too small and holds only part of it. */
size_t xtce_bn_to_str_radix(xtce_bytes_ref a, bool s, unsigned radix,
                            xtce_bytes_mut scratch, xtce_bytes_mut buf);
#define xtce_bn_to_str_radix(a, n, s, radix, scratch, buf, cap)            \
        xtce_bn_to_str_radix(XTCE_BN_IN_(a, scratch, n), (s), (radix),     \
                             XTCE_MUT(scratch, n),                         \
                             XTCE_BN_ROOM_(buf, cap, a, scratch, a))

/** Parses an integer: an optional '+' (or, if signed, '-'), then digits
 * in a radix of either case, as bnum's from_str_radix does; called as
 * (out, n, s, str, len, radix).  Text that is `out` is an invalid digit.
 *
 * @param out    Where to put the integer; unspecified on failure.
 * @param s      Whether it is signed.
 * @param str    The text; it needn't be NUL-terminated.
 * @param radix  The radix, 2 to 36.
 * @return       XTCE_BN_OK, or why it failed: XTCE_BN_EMPTY,
 *               XTCE_BN_INVALID_DIGIT, XTCE_BN_POS_OVERFLOW or
 *               XTCE_BN_NEG_OVERFLOW. */
int xtce_bn_from_str_radix(xtce_bytes_mut out, bool s, xtce_bytes_ref str,
                           unsigned radix);
#define xtce_bn_from_str_radix(out, n, s, str, len, radix)                 \
        xtce_bn_from_str_radix(XTCE_MUT(out, n), (s),                      \
                               XTCE_BN_SAME_(str, out) ? XTCE_REF("!", 1)  \
                                                       : XTCE_REF(str, len),\
                               (radix))

/* --- floats --- */

/** Bit `k` of an integer's magnitude; called as (a, n, neg, low, k).
 *
 * @param a    The integer.
 * @param neg  Whether it is negative.
 * @param low  Its lowest set bit: past it, a negative value's magnitude
 *             is its bits inverted.
 * @param k    The bit's number.
 * @return     The magnitude's bit. */
bool xtce_bn_mag_bit_(xtce_bytes_ref a, bool neg, unsigned low, unsigned k);
#define xtce_bn_mag_bit_(a, n, neg, low, k) \
        xtce_bn_mag_bit_(XTCE_REF(a, n), (neg), (low), (k))

/** Converts an integer to a double, as bnum's `as` converts: to the
 * nearest, ties to even, and infinite past the largest double; a negative
 * value is its magnitude's negated; called as (a, n, s).
 *
 * @param a  The integer.
 * @param s  Whether it is signed.
 * @return   The double. */
double xtce_bn_to_f64(xtce_bytes_ref a, bool s);
#define xtce_bn_to_f64(a, n, s) xtce_bn_to_f64(XTCE_REF(a, n), (s))

/** Converts a double to an unsigned integer, as bnum casts it: toward
 * zero, but [1/2, 1) other than 1/2 is 1; a negative value is 0, a NaN 0
 * and anything too large MAX; called as (out, n, x).
 *
 * @param out  Where to put the integer.
 * @param x    The double. */
void xtce_bn_uint_from_f64_(xtce_bytes_mut out, double x);
#define xtce_bn_uint_from_f64_(out, n, x) \
        xtce_bn_uint_from_f64_(XTCE_MUT(out, n), (x))

/** Converts a double to an integer, as bnum's `as` converts: toward zero
 * (see xtce_bn_uint_from_f64_), saturating at MIN and MAX, and a NaN as
 * 0; called as (out, n, s, x).
 *
 * @param out  Where to put the integer.
 * @param s    Whether it is signed.
 * @param x    The double. */
void xtce_bn_from_f64(xtce_bytes_mut out, bool s, double x);
#define xtce_bn_from_f64(out, n, s, x) \
        xtce_bn_from_f64(XTCE_MUT(out, n), (s), (x))

/* --- errors ------------------------------------------------------------ */

/* Why a packet could not be decoded or encoded.  The kind names returned by
 * xtce_pk_error_kind() are the same in every runtime, except NoSpace, which
 * only the C runtime has (the output buffer is smaller than the packet). */
enum {
        /* No error. */
        XTCE_PK_OK = 0,
        /* The packet ends before a field does. */
        XTCE_PK_TRUNCATED,
        /* A field is placed before the start of the packet. */
        XTCE_PK_BAD_POSITION,
        /* No container derived from one matches. */
        XTCE_PK_NO_MATCH,
        /* A restriction criterion isn't met. */
        XTCE_PK_MISMATCH,
        /* A value is outside its range or encoding. */
        XTCE_PK_OUT_OF_RANGE,
        /* A string is invalid. */
        XTCE_PK_INVALID_STRING,
        /* A string or binary value is too long for its encoding. */
        XTCE_PK_TOO_LONG,
        /* A value is outside its calibration range. */
        XTCE_PK_CALIBRATION,
        /* A calibrator can't be inverted for encoding. */
        XTCE_PK_NOT_INVERTIBLE,
        /* A value its include condition needs is missing. */
        XTCE_PK_MISSING,
        /* A size or count is invalid. */
        XTCE_PK_BAD_SIZE,
        /* A length field doesn't match the packet. */
        XTCE_PK_BAD_LENGTH,
        /* The bits of a field are no value of its encoding. */
        XTCE_PK_INVALID_VALUE,
        /* A checksum doesn't match the data it checks. */
        XTCE_PK_BAD_CHECKSUM,
        /* No function is registered for a custom algorithm. */
        XTCE_PK_NO_ALGORITHM,
        /* Bits no entry occupies aren't zero. */
        XTCE_PK_UNUSED,
        /* The output buffer is too small for the packet. */
        XTCE_PK_NO_SPACE,
};

/* An error: what went wrong, and where. */
typedef struct xtce_pk_error {
        /* An XTCE_PK_* code. */
        int code;
        /* The field or container involved, a string constant. */
        const char* field;
        /* The criterion of a Mismatch, a string constant. */
        const char* detail;
} xtce_pk_error;

/** Names an error code as every runtime names it.
 *
 * @param code  An XTCE_PK_* error code.
 * @return      The kind's name, such as "Truncated", a string constant;
 *              "Unknown" if `code` is not an error code. */
const char* xtce_pk_error_kind(int code);

/** Writes an error's message into a buffer, as snprintf does.
 *
 * @param e    The error to describe.
 * @param buf  Where to write the message, NUL-terminated; called as
 *             (e, buf, cap), `buf` may be NULL when `cap` is 0.
 * @return     The message's length, as snprintf returns it: more than
 *             the buffer's size less one if it was cut short. */
int xtce_pk_error_message(const xtce_pk_error* e, xtce_bytes_mut buf);
#define xtce_pk_error_message(e, buf, cap) \
        xtce_pk_error_message((e), XTCE_MUT0((buf), (cap)))

/** Records an error and returns its code, for `return xtce_pk_fail(...)`.
 *
 * @param e       The error to fill in, or NULL to record nothing.
 * @param code    The XTCE_PK_* error code.
 * @param field   The field or container involved, a string constant.
 * @param detail  The criterion of a Mismatch, a string constant, or NULL.
 * @return        `code`. */
int xtce_pk_fail(xtce_pk_error* e, int code, const char* field,
                 const char* detail);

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

/* --- reading ----------------------------------------------------------- */

/* Reads big-endian bit fields from `len` bytes at `data`; `pos` is in bits,
 * and `end` is the furthest bit read.  `lsb` reads strings and binary data
 * least significant bit first (see xtce_pk_read_set_lsb).  The functions
 * that record an error through `err` take a reader that isn't const, even
 * where they don't move it. */
typedef struct xtce_pk_reader {
        /* The packet's bytes. */
        const uint8_t* data;
        /* How many bytes the packet has. */
        size_t len;
        /* The position, in bits from the start of the packet. */
        size_t pos;
        /* The furthest bit read. */
        size_t end;
        /* Where the reader records errors, or NULL. */
        xtce_pk_error* err;
        /* Whether strings and binary data are least significant bit
         * first. */
        bool lsb;
        /* Whether bits no entry occupies must be zero (see
         * xtce_pk_read_set_check_unused). */
        bool check_unused;
} xtce_pk_reader;

/** Gives a mask of the low `bits` bits.
 *
 * @param bits  How many low bits to set; 64 or more sets them all.
 * @return      The mask. */
uint64_t xtce_pk_mask(unsigned bits);

/** Finds the bit position `offset` bits from `base`.
 *
 * @param base    The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The field placed there, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with the position on success.
 * @return        0, or XTCE_PK_BAD_POSITION if the position is before the
 *                start of the packet. */
int xtce_pk_position(size_t base, int64_t offset, const char* f,
                     xtce_pk_error* err, size_t* out);

/** Reverses the order of the bytes of a field.
 *
 * @param v     The field's value, in its low `bits` bits.
 * @param bits  The field's size in bits, a multiple of 8 up to 64.
 * @return      `v` with its low `bits` / 8 bytes in reverse order. */
uint64_t xtce_pk_swap_bytes(uint64_t v, unsigned bits);

/** Makes a reader of a packet, positioned at its first bit; called as
 * (data, len, err).
 *
 * @param data  The packet's bytes, which must outlive the reader.
 * @param err   Where the reader records errors, or NULL.
 * @return      The reader. */
xtce_pk_reader xtce_pk_reader_init(xtce_bytes_ref data, xtce_pk_error* err);
#define xtce_pk_reader_init(data, len, err) \
        xtce_pk_reader_init(XTCE_REF0((data), (len)), (err))

/** Makes the reader's position the furthest bit read if it is past it.
 *
 * @param r  The reader. */
void xtce_pk_read_moved(xtce_pk_reader* r);

/** Checks the bits that no entry occupies when `check`, for --resolve-open
 * unused-bits:check: padding, gaps that locations leave, and the bits
 * after the last entry in its byte must be zero.
 *
 * @param r      The reader.
 * @param check  Whether to check them. */
void xtce_pk_read_set_check_unused(xtce_pk_reader* r, bool check);

/** Checks that bits no entry occupies are zero, when asked to.
 *
 * @param r     The reader.
 * @param from  The first of them, in bits.
 * @param to    The bit after the last of them.
 * @param f     What they are before, for the error.
 * @return      0, or XTCE_PK_UNUSED if one is not zero. */
int xtce_pk_read_unused(xtce_pk_reader* r, size_t from, size_t to,
                        const char* f);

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
int xtce_pk_read_seek(xtce_pk_reader* r, size_t start, int64_t offset,
                      const char* f);

/** Moves `offset` bits from the position, as xtce_pk_read_seek does.
 *
 * @param r       The reader.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, XTCE_PK_BAD_POSITION or XTCE_PK_UNUSED. */
int xtce_pk_read_skip(xtce_pk_reader* r, int64_t offset, const char* f);

/** As xtce_pk_read_seek, but fails with BAD_POSITION before the current
 * position: an entry located from the end of a container whose size
 * another value gives, which must not overlap the entries before it.
 *
 * @param r       The reader.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, XTCE_PK_BAD_POSITION or XTCE_PK_UNUSED. */
int xtce_pk_read_seek_ahead(xtce_pk_reader* r, size_t start, int64_t offset,
                            const char* f);

/** Moves to `back` bits before the end of the packet, which must not be
 * before the current position.
 *
 * @param r     The reader.
 * @param back  How many bits before the end of the packet to move to.
 * @param f     The entry being located, for the error.
 * @return      0, XTCE_PK_BAD_POSITION if that is before the start of the
 *              packet or the current position, or XTCE_PK_UNUSED. */
int xtce_pk_read_seek_end(xtce_pk_reader* r, size_t back, const char* f);

/** Checks that the packet has `bits` bits left after the position.
 *
 * @param r     The reader.
 * @param bits  The bits about to be read.
 * @param f     The field, for the error.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_need(xtce_pk_reader* r, size_t bits, const char* f);

/** Reads an unsigned big-endian field at the current position.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the field's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_bits(xtce_pk_reader* r, unsigned bits, const char* f,
                      uint64_t* out);

/** Reads an unsigned field as xtce_pk_read_bits does, with the bytes
 * swapped when `le`.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param le    Whether the field is little endian (whole bytes only).
 * @param f     The field, for the error.
 * @param out   Filled in with the field's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_uint(xtce_pk_reader* r, unsigned bits, bool le,
                      const char* f, uint64_t* out);

/* How the groups of 8 bits of a field combine (see xtce_pk_read_ordered):
 * the first group most significant (big endian), least significant (little
 * endian), or each (whole) byte's significance from a list, as an XTCE byte
 * order list gives it. */
enum {
        /* The first group is the most significant. */
        XTCE_PK_BIG = 0,
        /* The first group is the least significant. */
        XTCE_PK_LITTLE,
        /* A list gives each group's significance. */
        XTCE_PK_LIST
};

/** ORs `v` << `shift` into a 128-bit value; bits shifted past bit 127 are
 * lost.
 *
 * @param hi     The value's high 64 bits, updated.
 * @param lo     The value's low 64 bits, updated.
 * @param v      The bits to OR in.
 * @param shift  How far to shift them left; 128 or more ORs nothing. */
void xtce_pk_or128(uint64_t* hi, uint64_t* lo, uint64_t v, unsigned shift);

/** Shifts a 128-bit value right.
 *
 * @param hi     The value's high 64 bits.
 * @param lo     The value's low 64 bits.
 * @param shift  How far to shift it right, in bits.
 * @return       The low 64 bits of the shifted value. */
uint64_t xtce_pk_shr128(uint64_t hi, uint64_t lo, unsigned shift);

/** Reads an unsigned field of up to 128 bits in any bit and byte order.
 *
 * The field's bits are taken in groups of 8 (the last may be shorter),
 * numbered as CCSDS numbers them: from the most significant bit of each
 * byte, the first bit sent first.  Within a group, `lsb` false makes the
 * group's first bit its most significant, and `lsb` true its least
 * significant.  `order` combines the groups.  Called as (r, bits, lsb,
 * order, list, f, hi, lo), `list` may be NULL unless `order` is
 * XTCE_PK_LIST.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, 1 to 128.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes, the
 *               first group's first.
 * @param f      The field, for the error.
 * @param hi     Filled in with the value's high 64 bits.
 * @param lo     Filled in with the value's low 64 bits.
 * @return       0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_ordered(xtce_pk_reader* r, unsigned bits, bool lsb,
                         int order, xtce_bytes_ref list, const char* f,
                         uint64_t* hi, uint64_t* lo);
#define xtce_pk_read_ordered(r, bits, lsb, order, list, f, hi, lo)          \
        xtce_pk_read_ordered((r), (bits), (lsb), (order),                   \
                             XTCE_REF0((list), ((bits) + 7) / 8), (f), (hi), \
                             (lo))

/** xtce_pk_read_ordered for fields of at most 64 bits.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, 1 to 64.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @param f      The field, for the error.
 * @param out    Filled in with the value.
 * @return       0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_ordered64(xtce_pk_reader* r, unsigned bits, bool lsb,
                           int order, xtce_bytes_ref list, const char* f,
                           uint64_t* out);
#define xtce_pk_read_ordered64(r, bits, lsb, order, list, f, out)         \
        xtce_pk_read_ordered64((r), (bits), (lsb), (order),               \
                               XTCE_REF0((list), ((bits) + 7) / 8), (f), \
                               (out))

/** Reverses the bytes of a value of `bits` bits, padded to whole bytes,
 * as space_packet_parser does to read a little-endian value.
 *
 * @param v     The value, in the low 8 * ceil(bits / 8) bits.
 * @param bits  Its size in bits, 1 to 64.
 * @return      The value with those bytes in the other order. */
uint64_t xtce_pk_swap_padded(uint64_t v, unsigned bits);

/** Reads a little-endian field as Yamcs lays one out, for --resolve-open
 * little-endian:yamcs: bit i of the value is bit p + i of the packet,
 * counted from the least significant end of each byte.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_yamcs(xtce_pk_reader* r, unsigned bits, const char* f,
                       uint64_t* out);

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
int xtce_pk_read_spp(xtce_pk_reader* r, unsigned bits, const char* f,
                     uint64_t* out);

/** Gives the end of the packet in bits: the end of the last byte read.
 *
 * @param r  The reader.
 * @return   The end. */
size_t xtce_pk_read_packet_end(const xtce_pk_reader* r);

/** Skips padding, which must be in the packet.
 *
 * @param r     The reader.
 * @param bits  How many bits of padding to skip.
 * @param f     The padding's entry, for the error.
 * @return      0; XTCE_PK_TRUNCATED if the packet ends first; or
 *              XTCE_PK_UNUSED if the padding isn't zero when
 *              xtce_pk_read_set_check_unused asks. */
int xtce_pk_read_pad(xtce_pk_reader* r, size_t bits, const char* f);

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
/* What a transform returns when it can't. */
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
int xtce_pk_read_offer(xtce_pk_reader* r, bool has_raw, size_t raw,
                       const char* f, const uint8_t** out, size_t* n);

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
int xtce_pk_read_took(xtce_pk_reader* r, size_t k, size_t n, bool has_raw,
                      size_t raw, const char* f);

/** Reads data that a transform decodes: offers it the next `raw` bytes
 * (the rest of the packet unless `has_raw`) and moves past those it says
 * it takes, which must be all `raw` of them when `has_raw`.  Called as
 * (r, fn, has_raw, raw, out, cap, f, len).
 *
 * @param r        The reader.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      The encoded size in bytes when `has_raw`.
 * @param out      Where the transform puts the bytes it makes.
 * @param f        The field, for the error.
 * @param len      Filled in with how many bytes the transform made.
 * @return         0; XTCE_PK_NOT_INVERTIBLE if `fn` is NULL;
 *                 XTCE_PK_INVALID_VALUE if the transform can't decode the
 *                 data; XTCE_PK_TOO_LONG if what it makes doesn't fit in
 *                 `out`; or an error from xtce_pk_read_offer or
 *                 xtce_pk_read_took. */
int xtce_pk_read_binary_from(xtce_pk_reader* r, xtce_pk_binary_from_fn fn,
                             bool has_raw, size_t raw, xtce_bytes_mut out,
                             const char* f, size_t* len);
#define xtce_pk_read_binary_from(r, fn, has_raw, raw, out, cap, f, len) \
        xtce_pk_read_binary_from((r), (fn), (has_raw), (raw),           \
                                 XTCE_MUT0((out), (cap)), (f), (len))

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
int xtce_pk_read_time_from(xtce_pk_reader* r, xtce_pk_time_from_fn fn,
                           bool has_raw, size_t raw, const char* f,
                           double* s);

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
int xtce_pk_read_span_end(xtce_pk_reader* r, uint64_t v, int64_t adjust,
                          const char* f, int64_t* end);

/** Fails unless the container that `f` measures ends at byte `end`, here.
 *
 * @param r    The reader.
 * @param end  Where the container ends, in bytes from the packet's start.
 * @param f    The length field, for the error.
 * @return     0, or XTCE_PK_BAD_LENGTH. */
int xtce_pk_read_check_span(xtce_pk_reader* r, int64_t end, const char* f);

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
int xtce_pk_read_limit(xtce_pk_reader* r, uint64_t v, int64_t adjust,
                       const char* f);

/** Gives the bytes of the packet read so far, up to the furthest bit read.
 *
 * @param r  The reader.
 * @return   The bytes. */
size_t xtce_pk_read_used(const xtce_pk_reader* r);

/** Gives the bytes of the packet read so far, as xtce_pk_read_used does,
 * after checking, when asked to, that the bits after the last entry in
 * its byte are zero.
 *
 * @param r     The reader.
 * @param f     The packet, for the error.
 * @param used  Filled in with the bytes.
 * @return      0, or XTCE_PK_UNUSED if one of those bits is not zero. */
int xtce_pk_read_used_checked(xtce_pk_reader* r, const char* f,
                              size_t* used);

/** Checks that the packet's entries reach the end that the packet length
 * field `f` gave.
 *
 * @param r  The reader.
 * @param f  The length field, for the error.
 * @return   0, or XTCE_PK_BAD_LENGTH. */
int xtce_pk_read_finish(xtce_pk_reader* r, const char* f);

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
int xtce_pk_read_rest(xtce_pk_reader* r, size_t max, size_t tail,
                      const char* f, size_t* out);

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
int xtce_pk_read_embedded(xtce_pk_reader* r, size_t max, const char* f,
                          size_t* out);

/** Reads the bytes of strings and binary data, and their size tags, least
 * significant bit first when `lsb`: each byte is a group of 8 bits read as
 * xtce_pk_read_ordered reads one.
 *
 * @param r    The reader.
 * @param lsb  Whether to. */
void xtce_pk_read_set_lsb(xtce_pk_reader* r, bool lsb);

/** Reads a string's size tag in the reader's bit order (see
 * xtce_pk_read_set_lsb).
 *
 * @param r     The reader.
 * @param bits  The tag's size in bits, 1 to 64.
 * @param f     The string, for the error.
 * @param out   Filled in with the tag's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_tag(xtce_pk_reader* r, unsigned bits, const char* f,
                     uint64_t* out);

/** Reads bytes of a string or binary data in the reader's bit order (see
 * xtce_pk_read_set_lsb); called as (r, n, f, out).
 *
 * @param r    The reader.
 * @param f    The field, for the error.
 * @param out  Filled in with as many bytes as it holds.
 * @return     0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_bytes(xtce_pk_reader* r, const char* f, xtce_bytes_mut out);
#define xtce_pk_read_bytes(r, n, f, out) \
        xtce_pk_read_bytes((r), (f), XTCE_MUT0((out), (n)))

/** Puts a value's encoding, which its segments gathered into one integer,
 * at the start of a buffer, first bit first.
 *
 * @param b      Filled in with 8 bytes, the encoding's first bit the first
 *               byte's most significant.
 * @param raw    The encoding, its last bit least significant.
 * @param total  The encoding's size in bits, 1 to 64. */
void xtce_pk_segment_bytes(xtce_bytes_mut b, uint64_t raw, unsigned total);
#define xtce_pk_segment_bytes(b, raw, total) \
        xtce_pk_segment_bytes(XTCE_MUT((b), 8), (raw), (total))

/** Gets the encoding at the start of a buffer, as xtce_pk_segment_bytes
 * puts it there.
 *
 * @param b      The 8 bytes holding the encoding.
 * @param total  The encoding's size in bits, 1 to 64.
 * @return       The encoding, its last bit least significant. */
uint64_t xtce_pk_segment_bits(xtce_bytes_ref b, unsigned total);
#define xtce_pk_segment_bits(b, total) \
        xtce_pk_segment_bits(XTCE_REF((b), 8), (total))

/* --- writing ----------------------------------------------------------- */

/* Writes big-endian bit fields into `cap` bytes at `buf`.  `len` grows (zero
 * filled) to cover the furthest bit written.  `lsb` writes strings and
 * binary data least significant bit first (see xtce_pk_write_set_lsb). */
typedef struct xtce_pk_writer {
        /* The buffer. */
        uint8_t* buf;
        /* Its size in bytes: the most the packet may have. */
        size_t cap;
        /* The bytes of the packet written so far. */
        size_t len;
        /* The position, in bits from the start of the packet. */
        size_t pos;
        /* Where the writer records errors, or NULL. */
        xtce_pk_error* err;
        /* Whether strings and binary data are least significant bit
         * first. */
        bool lsb;
} xtce_pk_writer;

/** Makes a writer into a buffer the caller owns, positioned at its first
 * bit, with nothing written; called as (buf, cap, err).
 *
 * @param buf  The buffer, which must outlive the writer.
 * @param err  Where the writer records errors, or NULL.
 * @return     The writer. */
xtce_pk_writer xtce_pk_writer_init(xtce_bytes_mut buf, xtce_pk_error* err);
#define xtce_pk_writer_init(buf, cap, err) \
        xtce_pk_writer_init(XTCE_MUT0((buf), (cap)), (err))

/** Moves to `offset` bits from `start`.
 *
 * @param w       The writer.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, or XTCE_PK_BAD_POSITION if that is before the start
 *                of the packet. */
int xtce_pk_write_seek(xtce_pk_writer* w, size_t start, int64_t offset,
                       const char* f);

/** Moves `offset` bits from the position.
 *
 * @param w       The writer.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, or XTCE_PK_BAD_POSITION. */
int xtce_pk_write_skip(xtce_pk_writer* w, int64_t offset, const char* f);

/** As xtce_pk_write_seek, but fails with BAD_POSITION before the current
 * position, as xtce_pk_read_seek_ahead does.
 *
 * @param w       The writer.
 * @param start   The bit position the offset is from.
 * @param offset  The offset in bits, which may be negative.
 * @param f       The entry being located, for the error.
 * @return        0, or XTCE_PK_BAD_POSITION. */
int xtce_pk_write_seek_ahead(xtce_pk_writer* w, size_t start,
                             int64_t offset, const char* f);

/** Moves forward the fewest bits (zeros) that put the end of the packet,
 * `back` bits on, on a byte boundary: where decoding finds an entry
 * located from the packet's end.
 *
 * @param w     The writer.
 * @param back  The bits from here to the packet's end.
 * @return      0. */
int xtce_pk_write_seek_tail(xtce_pk_writer* w, size_t back);

/** Writes an unsigned big-endian field at the current position, extending
 * the packet (zero filled) to cover it.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value, in its low `bits` bits; higher bits are ignored.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_bits(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes a little-endian field as Yamcs lays one out, as
 * xtce_pk_read_yamcs reads it.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value; only its low `bits` bits are written.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_yamcs(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes a little-endian field as space_packet_parser would read it, as
 * xtce_pk_read_spp reads it: the inverse of its reading, where there is
 * one.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value.
 * @param f     The field, for the error.
 * @return      0; XTCE_PK_OUT_OF_RANGE if no `bits` bits read as `v`; or
 *              XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_spp(xtce_pk_writer* w, unsigned bits, uint64_t v,
                      const char* f);

/** Writes the low `bits` bits of `v`, big endian, or little endian (whole
 * bytes only) when `le`.
 *
 * @param w     The writer.
 * @param bits  The bits of the field: past 64, `v` with zeros above it, for
 *              a packet length or checksum field of more than 64 bits.
 * @param le    Whether the field is little endian.
 * @param v     The value.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_uint(xtce_pk_writer* w, unsigned bits, bool le, uint64_t v);

/** Writes the low `bits` bits of a 128-bit value in the bit and byte order
 * that xtce_pk_read_ordered reads.  Called as (w, bits, lsb, order, list,
 * hi, lo), `list` may be NULL unless `order` is XTCE_PK_LIST.
 *
 * @param w      The writer.
 * @param bits   The field's size in bits, 1 to 128.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes, the
 *               first group's first.
 * @param hi     The value's high 64 bits.
 * @param lo     The value's low 64 bits.
 * @return       0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_ordered(xtce_pk_writer* w, unsigned bits, bool lsb,
                          int order, xtce_bytes_ref list, uint64_t hi,
                          uint64_t lo);
#define xtce_pk_write_ordered(w, bits, lsb, order, list, hi, lo)         \
        xtce_pk_write_ordered((w), (bits), (lsb), (order),               \
                              XTCE_REF0((list), ((bits) + 7) / 8), (hi), \
                              (lo))

/** Gets bytes of the buffer to fill in directly, extending the packet's
 * length (zero filled) to cover them.
 *
 * @param w      The writer.
 * @param start  The first byte's offset in the buffer.
 * @param n      How many bytes.
 * @return       The bytes, or NULL, after failing with XTCE_PK_NO_SPACE,
 *               if they don't fit. */
uint8_t* xtce_pk_write_span(xtce_pk_writer* w, size_t start, size_t n);

/** Writes the bytes of strings and binary data, and their size tags, least
 * significant bit first when `lsb`, as xtce_pk_read_set_lsb reads them.
 *
 * @param w    The writer.
 * @param lsb  Whether to. */
void xtce_pk_write_set_lsb(xtce_pk_writer* w, bool lsb);

/** Writes a string's size tag in the writer's bit order (see
 * xtce_pk_write_set_lsb).
 *
 * @param w     The writer.
 * @param bits  The tag's size in bits, 1 to 64.
 * @param v     The tag's value.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_tag(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes whole bytes, which need not be byte aligned, in the writer's bit
 * order (see xtce_pk_write_set_lsb); called as (w, data, n).
 *
 * @param w     The writer.
 * @param data  The bytes.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold them. */
int xtce_pk_write_bytes(xtce_pk_writer* w, xtce_bytes_ref data);
#define xtce_pk_write_bytes(w, data, n) \
        xtce_pk_write_bytes((w), XTCE_REF0((data), (n)))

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
int xtce_pk_write_transform(xtce_pk_writer* w, size_t start,
                            xtce_pk_binary_to_fn fn, bool has_raw, size_t raw,
                            size_t cap, const char* f);

/** Writes an embedded CCSDS packet (Yamcs:EmbeddedTc), with its packet
 * length field set to its size; called as (w, data, n, max, f).
 *
 * @param w     The writer.
 * @param data  The embedded packet's bytes; its length field is ignored.
 * @param max   The most bytes the embedded packet may have.
 * @param f     The field holding the packet, for the error.
 * @return      0; XTCE_PK_TOO_LONG if it has more than `max` bytes;
 *              XTCE_PK_BAD_SIZE if it has fewer than 7 or too many for the
 *              length field; or XTCE_PK_NO_SPACE when the buffer can't
 *              hold it. */
int xtce_pk_write_embedded(xtce_pk_writer* w, xtce_bytes_ref data,
                           size_t max, const char* f);
#define xtce_pk_write_embedded(w, data, n, max, f) \
        xtce_pk_write_embedded((w), XTCE_REF0((data), (n)), (max), (f))

/** Writes what a transform makes of some bytes, as xtce_pk_write_transform
 * does, on a byte boundary; called as (w, fn, data, n, has_raw, raw, cap,
 * f).
 *
 * @param w        The writer.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param data     The bytes to transform.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         0, XTCE_PK_BAD_POSITION if the position is not on a byte
 *                 boundary, or an error from xtce_pk_write_bytes or
 *                 xtce_pk_write_transform. */
int xtce_pk_write_binary_to(xtce_pk_writer* w, xtce_pk_binary_to_fn fn,
                            xtce_bytes_ref data, bool has_raw, size_t raw,
                            size_t cap, const char* f);
#define xtce_pk_write_binary_to(w, fn, data, n, has_raw, raw, cap, f)      \
        xtce_pk_write_binary_to((w), (fn), XTCE_REF0((data), (n)),         \
                                (has_raw), (raw), (cap), (f))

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
int xtce_pk_write_time_to(xtce_pk_writer* w, xtce_pk_time_to_fn fn, double s,
                          bool has_raw, size_t raw, size_t cap,
                          const char* f);

/** Fills in a length field that measures an included container that ends
 * here: the bytes after the field plus `adjust`.  The position is kept.
 *
 * @param w       The writer, at the end of the container.
 * @param at      The bit the length field starts at.
 * @param bits    The length field's size in bits.
 * @param le      Whether the length field is little endian.
 * @param adjust  What to add to the bytes after the field.
 * @param f       The length field, for the error.
 * @return        0, XTCE_PK_OUT_OF_RANGE if the value is negative or
 *                doesn't fit in `bits` bits, or XTCE_PK_NO_SPACE. */
int xtce_pk_patch_span(xtce_pk_writer* w, size_t at, unsigned bits, bool le,
                       int64_t adjust, const char* f);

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
 * @return        0, XTCE_PK_OUT_OF_RANGE if the value is negative or
 *                doesn't fit in `bits` bits, or XTCE_PK_NO_SPACE. */
int xtce_pk_patch_length(xtce_pk_writer* w, size_t at, unsigned bits,
                         bool le, int64_t adjust, const char* f);

/** Writes zero bits, overwriting whatever a seek left there.
 *
 * @param w     The writer.
 * @param bits  How many zero bits to write.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold them. */
int xtce_pk_write_zeros(xtce_pk_writer* w, size_t bits);

/** Gives the end of the packet written so far, in bits.
 *
 * @param w  The writer.
 * @return   Eight times the bytes written. */
size_t xtce_pk_write_packet_end(const xtce_pk_writer* w);

/** Copies the bytes written from bit `start`, on a byte boundary, to the
 * position: transformed data before its transform, for
 * xtce_pk_patch_transformed_checksum.  Called as (w, start, out, cap, n,
 * f).
 *
 * @param w      The writer.
 * @param start  Where they start, in bits.
 * @param out    Where they go.
 * @param n      Filled in with how many there are.
 * @param f      The transformed data, for the error.
 * @return       0, or XTCE_PK_TOO_LONG if there are more than `out`
 *               holds. */
int xtce_pk_write_copy_out(xtce_pk_writer* w, size_t start,
                           xtce_bytes_mut out, size_t* n, const char* f);
#define xtce_pk_write_copy_out(w, start, out, cap, n, f) \
        xtce_pk_write_copy_out((w), (start), XTCE_MUT0((out), (cap)), (n), (f))

/* --- error detection --------------------------------------------------- */

/* XTCE ErrorDetectCorrect algorithms; the manual describes each. */
enum {
        /* A cyclic redundancy check. */
        XTCE_PK_CRC = 0,
        /* Bytes summed, modulo 2^bits. */
        XTCE_PK_SUM,
        /* The BSD sum checksum. */
        XTCE_PK_UNIX_SUM,
        /* Fletcher's checksum of `bits` bits. */
        XTCE_PK_FLETCHER,
        /* Adler-32. */
        XTCE_PK_ADLER32,
        /* Luhn's check digit of decimal digits, one per 4 bits. */
        XTCE_PK_LUHN,
        /* Verhoeff's check digit. */
        XTCE_PK_VERHOEFF,
        /* Damm's check digit. */
        XTCE_PK_DAMM,
        /* The exclusive or of `bits`-bit words. */
        XTCE_PK_XOR,
        /* The parity bit; `odd` for odd parity. */
        XTCE_PK_PARITY,
        /* The application's function `custom`. */
        XTCE_PK_CUSTOM,
};

/* A custom checksum: the value of the bits from `start` to `end` of the
 * packet at `data`. */
typedef uint64_t (*xtce_pk_checksum_fn)(const uint8_t* data, size_t start,
                                        size_t end);

/* An XTCE ErrorDetectCorrect algorithm and its parameters. */
typedef struct xtce_pk_checksum_spec {
        /* The algorithm, an XTCE_PK_* kind. */
        int kind;
        /* The CRC's width, or the bits of a sum, Fletcher or XOR. */
        unsigned bits;
        /* The CRC's polynomial. */
        uint64_t poly;
        /* The CRC's initial value. */
        uint64_t init;
        /* What the CRC's remainder is XORed with. */
        uint64_t final_xor;
        /* Whether the CRC reflects each byte of data. */
        bool reflect_data;
        /* Whether the CRC reflects its remainder. */
        bool reflect_remainder;
        /* Whether the parity is odd. */
        bool odd;
        /* The application's function, for XTCE_PK_CUSTOM. */
        xtce_pk_checksum_fn custom;
} xtce_pk_checksum_spec;

/** Gets a word of data for a checksum, stopping at bit `end` and padding
 * with zero bits; called as (data, q, end, width, n).
 *
 * @param data   The packet, at least to bit `end`.
 * @param q      The bit the word starts at.
 * @param end    The bit past the last the checksum covers.
 * @param width  The word's size in bits, 1 to 64.
 * @param n      Filled in with the number of data bits in the word.
 * @return       The word, its first bit most significant. */
uint64_t xtce_pk_word_at(xtce_bytes_ref data, size_t q, size_t end,
                         unsigned width, unsigned* n);
#define xtce_pk_word_at(data, q, end, width, n)                         \
        xtce_pk_word_at(XTCE_REF((data), ((end) + 7) / 8), (q), (end), \
                        (width), (n))

/** Reverses the order of the low bits of a value, as reflected CRCs need.
 *
 * @param v     The value.
 * @param bits  How many of its low bits to reverse, up to 64.
 * @return      Those bits in reverse order; higher bits of `v` are
 *              dropped. */
uint64_t xtce_pk_reflect(uint64_t v, unsigned bits);

/* The bytes that hold bits `start` up to `end`, or up to `start` if `end`
 * is before it. */
#define XTCE_PK_SPAN_BYTES_(start, end) \
        ((((end) > (start) ? (end) : (start)) + 7) / 8)

/** Computes an XTCE ErrorDetectCorrect algorithm over bits of a packet;
 * called as (s, data, start, end, f, err, out).
 *
 * @param s      The algorithm and its parameters.
 * @param data   The packet, at least to bit `end`.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers; before `start`, none.
 * @param f      The checksum field, for the error.
 * @param err    The error to fill in, or NULL.
 * @param out    Filled in with the checksum.
 * @return       0; XTCE_PK_INVALID_VALUE if a Luhn, Verhoeff or Damm
 *               digit is not a decimal digit; or XTCE_PK_NO_ALGORITHM if
 *               XTCE_PK_CUSTOM has no function or `s->kind` is no kind
 *               this runtime has. */
int xtce_pk_checksum(const xtce_pk_checksum_spec* s, xtce_bytes_ref data,
                     size_t start, size_t end, const char* f,
                     xtce_pk_error* err, uint64_t* out);
#define xtce_pk_checksum(s, data, start, end, f, err, out)               \
        xtce_pk_checksum((s),                                            \
                         XTCE_REF((data), XTCE_PK_SPAN_BYTES_(start, end)), \
                         (start), (end), (f), (err), (out))

/** Computes the checksum `spec` of the bits from `start` to `end` of the
 * packet read.
 *
 * @param r      The reader.
 * @param spec   The algorithm and its parameters.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param f      The checksum field, for the error.
 * @param out    Filled in with the checksum.
 * @return       0, or an error from xtce_pk_checksum. */
int xtce_pk_read_checksum(xtce_pk_reader* r, const xtce_pk_checksum_spec* spec,
                          size_t start, size_t end, const char* f,
                          uint64_t* out);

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
int xtce_pk_patch_checksum(xtce_pk_writer* w,
                           const xtce_pk_checksum_spec* spec, size_t start,
                           size_t end, size_t at, unsigned bits, bool le,
                           const char* f);

/** Fills in a checksum field in transformed data with the checksum of bits
 * after that data: puts it in the data's bytes before the transform,
 * transforms them again and writes what that makes in their place, which
 * has to be the same size.  The position is kept.  Called as (w, spec,
 * start, end, plain, n, at, bits, le, t, fn, raw, cap, f).
 *
 * @param w      The writer.
 * @param spec   The algorithm and its parameters.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param plain  The data's bytes before the transform, as
 *               xtce_pk_write_copy_out gave them.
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
int xtce_pk_patch_transformed_checksum(
        xtce_pk_writer* w, const xtce_pk_checksum_spec* spec, size_t start,
        size_t end, xtce_bytes_ref plain, size_t at, unsigned bits, bool le,
        size_t t, xtce_pk_binary_to_fn fn, size_t raw, size_t cap,
        const char* f);
#define xtce_pk_patch_transformed_checksum(w, spec, start, end, plain, n, at, \
                                           bits, le, t, fn, raw, cap, f)      \
        xtce_pk_patch_transformed_checksum(                                   \
                (w), (spec), (start), (end), XTCE_REF0((plain), (n)), (at),   \
                (bits), (le), (t), (fn), (raw), (cap), (f))

/* --- integers ---------------------------------------------------------- */

/* Integer encodings. */
enum {
        /* Unsigned. */
        XTCE_PK_UNSIGNED,
        /* Two's complement. */
        XTCE_PK_TWOS_COMPLEMENT,
        /* Sign and magnitude. */
        XTCE_PK_SIGN_MAGNITUDE,
        /* Ones' complement. */
        XTCE_PK_ONES_COMPLEMENT
};

/** Gets the value of a raw integer field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size in bits, 1 to 64.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @return      The field's value; an unsigned field's value as it is. */
int64_t xtce_pk_to_signed(uint64_t raw, unsigned bits, int enc);

/** Makes the raw field of an unsigned value.
 *
 * @param v     The value.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the raw field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `v` doesn't fit in `bits`
 *              bits. */
int xtce_pk_from_unsigned(uint64_t v, unsigned bits, const char* f,
                          xtce_pk_error* err, uint64_t* out);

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
int xtce_pk_from_signed(int64_t v, unsigned bits, int enc, const char* f,
                        xtce_pk_error* err, uint64_t* out);

/** Gets the value of a raw integer field as a double.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size in bits, 1 to 64.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @return      The value. */
double xtce_pk_int_to_double(uint64_t raw, unsigned bits, int enc);

/* How a value is rounded to an integer: half away from zero (tcs-xtce's
 * rounding:half-away); half up, towards +infinity, with negatives made 0
 * for an unsigned integer, as Java's Math.round and Yamcs's calibrators
 * do; or towards zero, as a Java cast does. */
#define XTCE_PK_ROUND_HALF_AWAY 0
#define XTCE_PK_ROUND_HALF_UP 1
#define XTCE_PK_ROUND_TRUNC 2

/** Rounds a value to an integer.
 *
 * @param x          The value.
 * @param mode       How: XTCE_PK_ROUND_HALF_AWAY, XTCE_PK_ROUND_HALF_UP or
 *                   XTCE_PK_ROUND_TRUNC.
 * @param unsigned_  Whether the integer is unsigned, which makes a finite
 *                   negative value 0 with XTCE_PK_ROUND_HALF_UP.
 * @return           The integer, as a double; an infinity or NaN stays
 *                   one. */
double xtce_pk_rounded(double x, int mode, bool unsigned_);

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
int xtce_pk_double_to_int(double x, unsigned bits, int enc, int mode,
                          const char* f, xtce_pk_error* err, uint64_t* out);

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
int xtce_pk_bcd_decode(uint64_t raw, unsigned bits, bool packed,
                       const char* f, xtce_pk_error* err, uint64_t* out);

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
int xtce_pk_bcd_encode(uint64_t v, unsigned bits, bool packed, const char* f,
                       xtce_pk_error* err, uint64_t* out);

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
int xtce_pk_round_to_int(double y, double lo, double lim, int mode,
                         const char* f, xtce_pk_error* err, double* out);

/** Compares two unsigned integers.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_pk_cmp_u(uint64_t a, uint64_t b);

/** Compares two signed integers.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_pk_cmp_i(int64_t a, int64_t b);

/** Compares a signed integer with an unsigned one.
 *
 * @param a  The signed one.
 * @param b  The unsigned one.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_pk_cmp_iu(int64_t a, uint64_t b);

/** Compares an unsigned integer with a signed one.
 *
 * @param a  The unsigned one.
 * @param b  The signed one.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_pk_cmp_ui(uint64_t a, int64_t b);

/** Reads an unsigned field of more than 64 bits, in the bit and byte order
 * that xtce_pk_read_ordered reads.  Called as (r, bits, lsb, order, list,
 * f, out, n), `list` may be NULL unless `order` is XTCE_PK_LIST.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, at most 8 times `out`'s size.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @param f      The field, for the error.
 * @param out    Filled in with the field, least significant byte first.
 * @return       0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_wide(xtce_pk_reader* r, unsigned bits, bool lsb, int order,
                      xtce_bytes_ref list, const char* f, xtce_bytes_mut out);
#define xtce_pk_read_wide(r, bits, lsb, order, list, f, out, n)             \
        xtce_pk_read_wide((r), (bits), (lsb), (order),                      \
                          XTCE_REF0((list), ((bits) + 7) / 8), (f),         \
                          XTCE_MUT((out), (n)))

/** Writes the low bits of a wide integer in the order xtce_pk_read_wide
 * reads.  Called as (w, bits, lsb, order, list, v), `list` may be NULL
 * unless `order` is XTCE_PK_LIST.
 *
 * @param w      The writer.
 * @param bits   The field's size in bits.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @param v      The integer, least significant byte first, of at least
 *               `bits` bits.
 * @return       0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_wide(xtce_pk_writer* w, unsigned bits, bool lsb, int order,
                       xtce_bytes_ref list, xtce_bytes_ref v);
#define xtce_pk_write_wide(w, bits, lsb, order, list, v)                    \
        xtce_pk_write_wide((w), (bits), (lsb), (order),                     \
                           XTCE_REF0((list), ((bits) + 7) / 8),             \
                           XTCE_REF((v), ((bits) + 7) / 8))

/* --- floats ------------------------------------------------------------ */

/** Gets the value of a raw IEEE 754 binary32 or binary64 field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  32, or anything else for 64.
 * @return      The value. */
double xtce_pk_float_from_raw(uint64_t raw, unsigned bits);

/** Makes the raw IEEE 754 binary32 or binary64 field of a value.
 *
 * @param x     The value; for 32 bits it is rounded to nearest, ties to
 *              even, as Rust's `as f32` does.
 * @param bits  32, or anything else for 64.
 * @return      The raw field, in its low `bits` bits. */
uint64_t xtce_pk_float_to_raw(double x, unsigned bits);

/* Floating-point encodings of XTCE's FloatDataEncoding: IEEE 754 (16, 32, 64,
 * 80 or 128 bits), MIL-STD-1750A (32 or 48), DEC (32 for F_floating, 64 for
 * D_floating), IBM hexadecimal (32, 64 or 128) and TI TMS320C3x (16, 32 or
 * 40).  Raw values of more than 64 bits are passed as (hi, lo). */
enum {
        /* IEEE 754 binary formats. */
        XTCE_PK_IEEE = 0,
        /* MIL-STD-1750A. */
        XTCE_PK_MIL1750A,
        /* DEC (VAX) F_floating and D_floating. */
        XTCE_PK_DEC,
        /* IBM hexadecimal. */
        XTCE_PK_IBM,
        /* TI TMS320C3x. */
        XTCE_PK_TI,
};

/** Counts the leading zero bits of a value.
 *
 * @param v  The value.
 * @return   The number of leading zero bits, 64 for 0. */
int xtce_pk_clz64(uint64_t v);

/** Divides by a power of two, rounding to the nearest integer, ties to
 * even.
 *
 * @param m       The value to divide.
 * @param shift   The power of two; when negative, `m` is multiplied by
 *                2^-`shift` instead.
 * @param sticky  Whether nonzero bits follow `m`, which breaks a tie
 *                upwards.
 * @return        `m` / 2^`shift`, rounded; 0 when `shift` is more than 64. */
uint64_t xtce_pk_round_shift(uint64_t m, int shift, bool sticky);

/** Makes the double nearest (-1)^`neg` * (`m` + a fraction if `sticky`) *
 * 2^`e`, ties to even.
 *
 * @param neg     Whether the value is negative.
 * @param m       Its significand.
 * @param e       The power of two it is scaled by.
 * @param sticky  Whether a nonzero fraction follows `m`.
 * @return        The double, infinite when too large and a signed zero
 *                when `m` is 0. */
double xtce_pk_make_double(bool neg, uint64_t m, int e, bool sticky);

/** xtce_pk_make_double for a 128-bit significand.
 *
 * @param neg  Whether the value is negative.
 * @param hi   The significand's high 64 bits.
 * @param lo   Its low 64 bits.
 * @param e    The power of two it is scaled by.
 * @return     The nearest double, ties to even. */
double xtce_pk_make_double128(bool neg, uint64_t hi, uint64_t lo, int e);

/** Splits a finite nonzero double into a 53-bit significand and an
 * exponent: |`x`| == `m` * 2^`e`.
 *
 * @param x      The value, finite and not zero.
 * @param m      Filled in with the significand, with its bit 52 set.
 * @param e      Filled in with the exponent.
 * @param power  Filled in with whether |`x`| is a power of two. */
void xtce_pk_magnitude(double x, uint64_t* m, int* e, bool* power);

/** Takes the low `bits` bits of a value as a two's complement number.
 *
 * @param v     The value.
 * @param bits  How many bits it has, 1 to 64.
 * @return      Its value, the top of the `bits` bits its sign. */
int64_t xtce_pk_sign_extend(uint64_t v, unsigned bits);

/** Gets the value of an IEEE 754 binary float field, rounded to the
 * nearest double.
 *
 * @param hi    For 80 bits, the sign and exponent in its low 16 bits; for
 *              128, the high 64 bits of the field; otherwise unused.
 * @param lo    The rest of the field: the significand of an 80-bit field,
 *              the low 64 bits of a 128-bit one, or all of a smaller one.
 * @param bits  The field's size: 16, 32, 64, 80 or 128.
 * @return      The value, which may be infinite or NaN. */
double xtce_pk_ieee_decode(uint64_t hi, uint64_t lo, unsigned bits);

/** Makes the IEEE 754 binary float field nearest a double, ties to even,
 * overflowing to infinity.
 *
 * @param x     The value.
 * @param bits  The field's size: 16, 32, 64, 80 or 128.
 * @param hi    Filled in as xtce_pk_ieee_decode takes `hi`.
 * @param lo    Filled in as xtce_pk_ieee_decode takes `lo`. */
void xtce_pk_ieee_encode(double x, unsigned bits, uint64_t* hi, uint64_t* lo);

/** Gets the value of a MIL-STD-1750A float field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 32, or anything else for 48.
 * @return      The value, rounded to the nearest double. */
double xtce_pk_mil1750a_decode(uint64_t raw, unsigned bits);

/** Makes the MIL-STD-1750A float field nearest a value, encoding values
 * too small to normalize unnormalized.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, or anything else for 48.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
int xtce_pk_mil1750a_encode(double x, unsigned bits, const char* f,
                            xtce_pk_error* err, uint64_t* out);

/** Gets the value of a DEC float field (F_floating or D_floating).
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 32, or anything else for 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value, rounded to the nearest double.
 * @return      0, or XTCE_PK_INVALID_VALUE for a reserved operand. */
int xtce_pk_dec_decode(uint64_t raw, unsigned bits, const char* f,
                       xtce_pk_error* err, double* out);

/** Makes the DEC float field nearest a value; values too small for it
 * are zero.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, or anything else for 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
int xtce_pk_dec_encode(double x, unsigned bits, const char* f,
                       xtce_pk_error* err, uint64_t* out);

/** Gets the value of an IBM hexadecimal float field.
 *
 * @param hi    For 128 bits, the field's high 64 bits; otherwise unused.
 * @param lo    The field's low 64 bits.
 * @param bits  The field's size: 32, 64 or 128.
 * @return      The value, rounded to the nearest double. */
double xtce_pk_ibm_decode(uint64_t hi, uint64_t lo, unsigned bits);

/** Makes the IBM hexadecimal float field nearest a value; values too small
 * for it are zero.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 32, 64 or 128.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param hi    Filled in with a 128-bit field's high 64 bits, else 0.
 * @param lo    Filled in with the field's low 64 bits.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
int xtce_pk_ibm_encode(double x, unsigned bits, const char* f,
                       xtce_pk_error* err, uint64_t* hi, uint64_t* lo);

/** Gets the value of a TI TMS320C3x float field.
 *
 * @param raw   The field, in its low `bits` bits.
 * @param bits  The field's size: 16, 32 or 40.
 * @return      The value. */
double xtce_pk_ti_decode(uint64_t raw, unsigned bits);

/** Makes the TI TMS320C3x float field nearest a value; values too small
 * for it are zero.
 *
 * @param x     The value, finite.
 * @param bits  The field's size: 16, 32 or 40.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the field.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is too large. */
int xtce_pk_ti_encode(double x, unsigned bits, const char* f,
                      xtce_pk_error* err, uint64_t* out);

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
int xtce_pk_float_decode(int fmt, unsigned bits, uint64_t hi, uint64_t lo,
                         const char* f, xtce_pk_error* err, double* out);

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
int xtce_pk_float_encode(int fmt, unsigned bits, double x, const char* f,
                         xtce_pk_error* err, uint64_t* hi, uint64_t* lo);

/* --- integers of more than 64 bits ------------------------------------ */

/* They are xtce_bn_ integers: generated structs of `bytes`, least
 * significant first and two's complement when signed, of 16 bytes up to
 * 128 bits and of whole bytes beyond.  A raw field of `bits` bits is held
 * the same way, unsigned.  As with the xtce_bn_ functions, an operand
 * that is the output is given as no bytes, and a scratch buffer must not
 * be one of the integers. */

/* The bytes of a 64-bit integer, to compare it with a wider one. */
typedef struct xtce_pk_le64 {
        /* The bytes, least significant first. */
        uint8_t bytes[8];
} xtce_pk_le64;

/** The bytes of an unsigned 64-bit integer.
 *
 * @param v  The integer.
 * @return   Its bytes, least significant first. */
xtce_pk_le64 xtce_pk_le64_u(uint64_t v);

/** The bytes of a signed 64-bit integer.
 *
 * @param v  The integer.
 * @return   Its bytes, least significant first, two's complement. */
xtce_pk_le64 xtce_pk_le64_i(int64_t v);

/** The significance of the lowest bit of group `j`, of `len` bits, of a
 * field of `bits` bits, the groups before which have `done` bits; called
 * as (bits, done, len, j, order, list), `list` NULL unless `order` is
 * XTCE_PK_LIST.
 *
 * @param bits   The field's size in bits.
 * @param done   The bits of the groups before this one.
 * @param len    The bits of this group, 1 to 8.
 * @param j      The group's index, in stream order.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes, to
 *               group `j` at least.
 * @return       The bit number, 0 for least significant, of the group's
 *               lowest bit. */
unsigned xtce_pk_group_shift(unsigned bits, unsigned done, unsigned len,
                             unsigned j, int order, xtce_bytes_ref list);
#define xtce_pk_group_shift(bits, done, len, j, order, list)               \
        xtce_pk_group_shift((bits), (done), (len), (j), (order),           \
                            XTCE_REF0((list), (j) + 1))

/** Clears the bits of an integer from bit `k` up; called as (v, n, k).
 *
 * @param v  The integer, least significant byte first.
 * @param k  The first bit to clear. */
void xtce_pk_wide_keep(xtce_bytes_mut v, unsigned k);
#define xtce_pk_wide_keep(v, n, k) xtce_pk_wide_keep(XTCE_MUT(v, n), (k))

/** Converts a wide raw field to its value in place, as xtce_pk_to_signed
 * does; called as (v, n, bits, enc).
 *
 * @param v     The raw field, least significant byte first; replaced by
 *              its value, two's complement.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on). */
void xtce_pk_wide_to_signed(xtce_bytes_mut v, unsigned bits, int enc);
#define xtce_pk_wide_to_signed(v, n, bits, enc) \
        xtce_pk_wide_to_signed(XTCE_MUT(v, n), (bits), (enc))

/** Checks that an unsigned integer fits in `bits` bits; called as (v, n,
 * bits, f, err).
 *
 * @param v     The integer, least significant byte first.
 * @param bits  The field's size in bits.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if it doesn't fit. */
int xtce_pk_wide_from_unsigned(xtce_bytes_ref v, unsigned bits,
                               const char* f, xtce_pk_error* err);
#define xtce_pk_wide_from_unsigned(v, n, bits, f, err) \
        xtce_pk_wide_from_unsigned(XTCE_REF(v, n), (bits), (f), (err))

/** Converts a wide signed value to its raw field in place, as
 * xtce_pk_from_signed does; called as (v, n, bits, enc, f, err).
 *
 * @param v     The value, two's complement, least significant byte
 *              first; replaced by the raw field.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the encoding can't hold the
 *              value in `bits` bits. */
int xtce_pk_wide_from_signed(xtce_bytes_mut v, unsigned bits, int enc,
                             const char* f, xtce_pk_error* err);
#define xtce_pk_wide_from_signed(v, n, bits, enc, f, err) \
        xtce_pk_wide_from_signed(XTCE_MUT(v, n), (bits), (enc), (f), (err))

/** xtce_pk_int_to_double for a raw field of more than 64 bits: rounded to
 * the nearest double, ties to even, as bnum converts; called as (raw, n,
 * bits, enc, scratch).
 *
 * @param raw      The raw field, least significant byte first, or no
 *                 bytes when it is `scratch`.
 * @param bits     The bits of the field.
 * @param enc      Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param scratch  Room for the field's value, `n` bytes.
 * @return         The value as a double. */
double xtce_pk_wide_to_double(xtce_bytes_ref raw, unsigned bits, int enc,
                              xtce_bytes_mut scratch);
#define xtce_pk_wide_to_double(raw, n, bits, enc, scratch)                 \
        xtce_pk_wide_to_double(XTCE_BN_IN_(raw, scratch, n), (bits), (enc),\
                               XTCE_MUT(scratch, n))

/** xtce_pk_double_to_int for a raw field of more than 64 bits: rounds an
 * engineering value to the field; called as (x, bits, enc, mode, f, err,
 * out, n).
 *
 * @param x     The engineering value, after any inverse calibrator.
 * @param bits  The bits of the field.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param mode  How it is rounded (see xtce_pk_rounded).
 * @param f     The field's name, for errors.
 * @param err   Where an error is described.
 * @param out   The raw field, least significant byte first.
 * @return      0, or XTCE_PK_OUT_OF_RANGE (after filling in `err`) unless
 *              the field holds the rounded value. */
int xtce_pk_double_to_wide(double x, unsigned bits, int enc, int mode,
                           const char* f, xtce_pk_error* err,
                           xtce_bytes_mut out);
#define xtce_pk_double_to_wide(x, bits, enc, mode, f, err, out, n)         \
        xtce_pk_double_to_wide((x), (bits), (enc), (mode), (f), (err),     \
                               XTCE_MUT(out, n))

/** xtce_pk_bcd_decode for a raw field of more than 64 bits, in place;
 * called as (v, n, bits, packed, f, err, scratch).  A `scratch` that is
 * `v` gives 0.
 *
 * @param v        The raw field, least significant byte first; replaced
 *                 by its value.
 * @param bits     The field's size in bits.
 * @param packed   Whether it is packed BCD.
 * @param f        The field, for the error.
 * @param err      The error to fill in, or NULL.
 * @param scratch  Working room, `n` bytes.
 * @return         0, or XTCE_PK_INVALID_VALUE for any bits that are not
 *                 BCD. */
int xtce_pk_wide_bcd_decode(xtce_bytes_mut v, unsigned bits, bool packed,
                            const char* f, xtce_pk_error* err,
                            xtce_bytes_mut scratch);
#define xtce_pk_wide_bcd_decode(v, n, bits, packed, f, err, scratch)       \
        xtce_pk_wide_bcd_decode(XTCE_MUT(v, n), (bits), (packed), (f),     \
                                (err), XTCE_BN_ROOM_(scratch, n, v, v, v))

/** xtce_pk_bcd_encode for an unsigned value of more than 64 bits, in
 * place; called as (v, n, bits, packed, f, err, scratch).  A `scratch`
 * that is `v` gives 0.
 *
 * @param v        The value, least significant byte first; replaced by
 *                 the BCD field.
 * @param bits     The field's size in bits.
 * @param packed   Whether it is packed BCD.
 * @param f        The field, for the error.
 * @param err      The error to fill in, or NULL.
 * @param scratch  Working room, `n` bytes.
 * @return         0, or XTCE_PK_OUT_OF_RANGE unless the field's digits
 *                 hold the value. */
int xtce_pk_wide_bcd_encode(xtce_bytes_mut v, unsigned bits, bool packed,
                            const char* f, xtce_pk_error* err,
                            xtce_bytes_mut scratch);
#define xtce_pk_wide_bcd_encode(v, n, bits, packed, f, err, scratch)       \
        xtce_pk_wide_bcd_encode(XTCE_MUT(v, n), (bits), (packed), (f),     \
                                (err), XTCE_BN_ROOM_(scratch, n, v, v, v))

/* --- calibrators ------------------------------------------------------- */

/* A term of a polynomial calibrator. */
typedef struct xtce_pk_term {
        /* The term's coefficient. */
        double coefficient;
        /* The power of the raw value it multiplies. */
        int exponent;
} xtce_pk_term;

/* A point of a spline calibrator. */
typedef struct xtce_pk_point {
        /* The raw value. */
        double raw;
        /* The calibrated value. */
        double calibrated;
} xtce_pk_point;

/* Terms the library reads: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_pk_terms_ref {
        /* The first term. */
        const xtce_pk_term* ptr;
        /* How many terms there are. */
        size_t len;
} xtce_pk_terms_ref;

/* Points the library reads: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_pk_points_ref {
        /* The first point. */
        const xtce_pk_point* ptr;
        /* How many points there are. */
        size_t len;
} xtce_pk_points_ref;

/* Unsigned ints the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_uints_ref {
        /* The first. */
        const unsigned* ptr;
        /* How many there are. */
        size_t len;
} xtce_uints_ref;

/** Evaluates a polynomial calibrator; called as (x, terms, n).
 *
 * @param x      The raw value.
 * @param terms  The polynomial's terms.
 * @return       The calibrated value. */
double xtce_pk_polynomial(double x, xtce_pk_terms_ref terms);
#define xtce_pk_polynomial(x, terms, n) \
        xtce_pk_polynomial(                 \
                (x), XTCE_LIT_(xtce_pk_terms_ref, (terms), (size_t)(n)))

/** Inverts a linear polynomial calibrator.
 *
 * @param y          The calibrated value.
 * @param intercept  The calibrator's constant term.
 * @param slope      Its linear term's coefficient.
 * @return           The raw value. */
double xtce_pk_polynomial_inverse(double y, double intercept, double slope);

/** Interpolates linearly between two points.
 *
 * @param x   Where.
 * @param x0  The first point's x.
 * @param y0  The first point's y.
 * @param x1  The second point's x.
 * @param y1  The second point's y.
 * @return    The y at `x` of the line through the points. */
double xtce_pk_lerp(double x, double x0, double y0, double x1, double y1);

/** Evaluates a spline calibrator of order 0 or 1; called as (x, p, n,
 * order, extrapolate, f, err, out).
 *
 * @param x            The raw value.
 * @param p            The points, at least two, by increasing raw value.
 * @param order        The spline's order, 0 or 1.
 * @param extrapolate  Whether to extrapolate beyond the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the calibrated value.
 * @return             0, or XTCE_PK_CALIBRATION if `x` is outside the
 *                     points and `extrapolate` is false. */
int xtce_pk_spline(double x, xtce_pk_points_ref p, unsigned order,
                   bool extrapolate, const char* f, xtce_pk_error* err,
                   double* out);
#define xtce_pk_spline(x, p, n, order, extrapolate, f, err, out)      \
        xtce_pk_spline((x),                                           \
                       XTCE_LIT_(xtce_pk_points_ref, (p), (size_t)(n)), \
                       (order), (extrapolate), (f), (err), (out))

/** Evaluates a spline calibrator whose segments have their own orders:
 * the segment from point i has order `orders[i]`, and one of order k
 * interpolates through k + 1 points.  Called as (x, p, n, orders,
 * extrapolate, f, err, out).
 *
 * @param x            The raw value.
 * @param p            The points, at least two, by increasing raw value.
 * @param orders       The order of the segment from each point.
 * @param extrapolate  Whether to extrapolate beyond the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the calibrated value.
 * @return             0, or XTCE_PK_CALIBRATION if `x` is outside the
 *                     points and `extrapolate` is false. */
int xtce_pk_spline_orders(double x, xtce_pk_points_ref p,
                          xtce_uints_ref orders, bool extrapolate,
                          const char* f, xtce_pk_error* err, double* out);
#define xtce_pk_spline_orders(x, p, n, orders, extrapolate, f, err, out) \
        xtce_pk_spline_orders(                                           \
                (x), XTCE_LIT_(xtce_pk_points_ref, (p), (size_t)(n)),    \
                XTCE_LIT_(xtce_uints_ref, (orders), (size_t)(n) - 1),    \
                (extrapolate), (f), (err), (out))

/* Operators of a MathOperationCalibrator, for xtce_pk_math; +, - and * are
 * written as plain arithmetic. */
enum {
        /* a / b */
        XTCE_PK_OP_DIV = 0,
        /* a modulo b, with the sign of b */
        XTCE_PK_OP_MOD,
        /* a to the power b */
        XTCE_PK_OP_POW,
        /* b to the power a */
        XTCE_PK_OP_REV_POW,
        /* the natural logarithm of a */
        XTCE_PK_OP_LN,
        /* the base-10 logarithm of a */
        XTCE_PK_OP_LOG10,
        /* e to the power a */
        XTCE_PK_OP_EXP,
        /* 1 / a */
        XTCE_PK_OP_INV,
        /* a! */
        XTCE_PK_OP_FACTORIAL,
        /* tan a */
        XTCE_PK_OP_TAN,
        /* cos a */
        XTCE_PK_OP_COS,
        /* sin a */
        XTCE_PK_OP_SIN,
        /* atan a */
        XTCE_PK_OP_ATAN,
        /* atan2(b, a) */
        XTCE_PK_OP_ATAN2,
        /* acos a */
        XTCE_PK_OP_ACOS,
        /* asin a */
        XTCE_PK_OP_ASIN,
        /* tanh a */
        XTCE_PK_OP_TANH,
        /* cosh a */
        XTCE_PK_OP_COSH,
        /* sinh a */
        XTCE_PK_OP_SINH,
        /* atanh a */
        XTCE_PK_OP_ATANH,
        /* acosh a */
        XTCE_PK_OP_ACOSH,
        /* asinh a */
        XTCE_PK_OP_ASINH,
        /* a << b */
        XTCE_PK_OP_SHL,
        /* a >> b, arithmetic */
        XTCE_PK_OP_SHR,
        /* a & b */
        XTCE_PK_OP_BIT_AND,
        /* a | b */
        XTCE_PK_OP_BIT_OR,
        /* a ^ b */
        XTCE_PK_OP_BIT_XOR,
        /* ~a */
        XTCE_PK_OP_BIT_NOT,
        /* a && b */
        XTCE_PK_OP_AND,
        /* a || b */
        XTCE_PK_OP_OR,
        /* !a */
        XTCE_PK_OP_NOT,
        /* |a| */
        XTCE_PK_OP_ABS,
        /* the Euclidean quotient of a and b */
        XTCE_PK_OP_EUCLID_DIV,
        /* a truncated */
        XTCE_PK_OP_TRUNC,
        /* a > b */
        XTCE_PK_OP_GT,
        /* a >= b */
        XTCE_PK_OP_GE,
        /* a < b */
        XTCE_PK_OP_LT,
        /* a <= b */
        XTCE_PK_OP_LE,
        /* a == b */
        XTCE_PK_OP_EQ,
        /* a != b */
        XTCE_PK_OP_NE,
        /* the smaller of a and b */
        XTCE_PK_OP_MIN,
        /* the larger of a and b */
        XTCE_PK_OP_MAX,
};

/** Truncates a double to a 64-bit integer.
 *
 * @param x    The double.
 * @param out  Filled in with `x` truncated.
 * @return     False, leaving `out` alone, if `x` is not finite or an
 *             int64_t can't hold it. */
bool xtce_pk_to_i64(double x, int64_t* out);

/** Applies a MathOperationCalibrator operator, as every runtime does: the
 * bitwise operators work on the operands truncated to 64-bit integers.
 *
 * @param op  The operator, XTCE_PK_OP_DIV and so on.
 * @param a   Its first operand, the top of the stack.
 * @param b   Its second operand, if it takes two.
 * @return    The result; NaN where the operator has none. */
double xtce_pk_math(int op, double a, double b);

/** Inverts a linear spline calibrator; called as (y, p, n, extrapolate, f,
 * err, out).
 *
 * @param y            The calibrated value.
 * @param p            The points.
 * @param extrapolate  Whether to extrapolate beyond the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the raw value.
 * @return             0, or XTCE_PK_CALIBRATION if `y` is outside the
 *                     points and `extrapolate` is false. */
int xtce_pk_spline_inverse(double y, xtce_pk_points_ref p, bool extrapolate,
                           const char* f, xtce_pk_error* err, double* out);
#define xtce_pk_spline_inverse(y, p, n, extrapolate, f, err, out)       \
        xtce_pk_spline_inverse(                                          \
                (y), XTCE_LIT_(xtce_pk_points_ref, (p), (size_t)(n)),    \
                (extrapolate), (f), (err), (out))

/* --- sizes from other fields ------------------------------------------- */

/** Checks that an array whose count another field gives, and that has
 * `len` elements, has element `i`.
 *
 * @param len  The array's length.
 * @param i    The element's index.
 * @param f    The array, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_SIZE. */
int xtce_pk_element(size_t len, size_t i, const char* f, xtce_pk_error* err);

/** Checks that a multi-dimensional array of `len` elements, whose count
 * varies in a dimension after the first, has at least `need` in that
 * dimension, of `len / per`.
 *
 * @param len   The array's length.
 * @param per   What the dimension's size divides it by.
 * @param need  The elements the dimension needs.
 * @param f     The array, for the error.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_BAD_SIZE. */
int xtce_pk_element_at(size_t len, size_t per, size_t need, const char* f,
                       xtce_pk_error* err);

/** Measures an entry of `count` pieces, for a location from an end.
 *
 * @param count  How many pieces it has.
 * @param each   The bits of each piece.
 * @param gap    The bits between each two pieces.
 * @return       Its bits: none for no pieces. */
size_t xtce_pk_span_bits(size_t count, size_t each, size_t gap);

/** Finds a size that a field's value gives through a linear adjustment.
 *
 * @param x          The field's value.
 * @param slope      The adjustment's slope.
 * @param intercept  Its intercept.
 * @param unit       The bits of each unit of the size.
 * @param max        The largest size allowed.
 * @param f          The sized entry, for the error.
 * @param err        The error to fill in, or NULL.
 * @param out        Filled in with the size, in units.
 * @return           0, or XTCE_PK_BAD_SIZE unless the size is a whole
 *                   number of units from 0 to `max`. */
int xtce_pk_dynamic_size(double x, double slope, double intercept,
                         unsigned unit, size_t max, const char* f,
                         xtce_pk_error* err, size_t* out);

/** Checks that a count is not zero.
 *
 * @param n    The count.
 * @param f    The counted entry, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_SIZE. */
int xtce_pk_positive(size_t n, const char* f, xtce_pk_error* err);

/** Finds the value of the field that gives an entry's size, from the size,
 * as decoding would read it back.
 *
 * @param n          The entry's size, in its own units.
 * @param slope      The size's linear adjustment's slope.
 * @param intercept  Its intercept.
 * @param unit       The bits of each unit of the size.
 * @param factor     What the field's units are multiples of.
 * @param f          The sizing field, for the error.
 * @param err        The error to fill in, or NULL.
 * @param out        Filled in with the field's value.
 * @return           0, or XTCE_PK_BAD_SIZE if no field value gives the
 *                   size exactly. */
int xtce_pk_size_source(size_t n, double slope, double intercept,
                        unsigned unit, size_t factor, const char* f,
                        xtce_pk_error* err, int64_t* out);

/* --- strings ------------------------------------------------------------ */

/* Character sets of XTCE's StringDataEncoding.  XTCE's UTF-16 and UTF-32
 * start with a byte order mark, and are read in the byte order it gives;
 * they are written big endian, or little endian for the _BOM_LE ones (a
 * leastSignificantByteFirst byte order). */
enum {
        /* UTF-8. */
        XTCE_PK_UTF8 = 0,
        /* US-ASCII. */
        XTCE_PK_ASCII,
        /* ISO-8859-1. */
        XTCE_PK_LATIN1,
        /* Windows-1252. */
        XTCE_PK_WINDOWS1252,
        /* UTF-16 with a byte order mark, written big endian. */
        XTCE_PK_UTF16,
        /* UTF-16BE. */
        XTCE_PK_UTF16BE,
        /* UTF-16LE. */
        XTCE_PK_UTF16LE,
        /* UTF-16 with a byte order mark, written little endian. */
        XTCE_PK_UTF16_BOM_LE,
        /* UTF-16 as Java has it, for --resolve-open byte-order-mark:yamcs:
         * written big endian after a byte order mark, read in the order a
         * mark gives, or big endian without one. */
        XTCE_PK_UTF16_JAVA,
        /* UTF-32 with a byte order mark, written big endian. */
        XTCE_PK_UTF32,
        /* UTF-32BE. */
        XTCE_PK_UTF32BE,
        /* UTF-32LE. */
        XTCE_PK_UTF32LE,
        /* UTF-32 with a byte order mark, written little endian. */
        XTCE_PK_UTF32_BOM_LE,
        /* UTF-32 as Java has it: written big endian with no byte order
         * mark, read as XTCE_PK_UTF16_JAVA is. */
        XTCE_PK_UTF32_JAVA,
};

/** Gives the bytes in one code unit of a charset.
 *
 * @param cs  The charset, XTCE_PK_UTF8 and so on.
 * @return    1, 2 or 4. */
size_t xtce_pk_code_unit(int cs);

/** Tells whether a charset may start with a byte order mark, which then
 * gives its byte order, though it need not.
 *
 * @param cs  The charset.
 * @return    Whether it may. */
bool xtce_pk_optional_bom(int cs);

/** Tells whether a charset must start with a byte order mark.
 *
 * @param cs  The charset.
 * @return    Whether it must. */
bool xtce_pk_has_bom(int cs);

/** Tells whether a charset is written little endian.
 *
 * @param cs  The charset.
 * @return    Whether it is. */
bool xtce_pk_little(int cs);

/* Layout of a string field; at most one of terminator and size_tag_bits is
 * used.  The terminator is found only where a code unit starts, and has at
 * most 16 bytes.  A fixed size with neither (size_tag_bits 0) is the
 * string's own: all of its bytes, zeros too. */
typedef struct xtce_pk_string_spec {
        /* Whether the field always occupies fixed_bits. */
        bool has_fixed;
        /* The bits the field always occupies, if has_fixed. */
        size_t fixed_bits;
        /* Upper bound on the field's bits. */
        size_t max_bits;
        /* Whether a terminator ends the string. */
        bool has_terminator;
        /* The terminator's bytes; NULL unless has_terminator. */
        const uint8_t* terminator;
        /* How many bytes the terminator has. */
        size_t term_len;
        /* The size of the size tag in bits, or 0 for none. */
        unsigned size_tag_bits;
        /* The charset, XTCE_PK_UTF8 and so on. */
        int charset;
} xtce_pk_string_spec;

/** Makes the spec of a string whose size another field gives.
 *
 * @param spec   The string's spec.
 * @param bytes  The string's size in bytes.
 * @return       `spec`, with the field exactly `bytes` bytes; a string
 *               with no terminator gets an empty one, not NULL. */
xtce_pk_string_spec xtce_pk_string_spec_sized(const xtce_pk_string_spec* spec,
                                              size_t bytes);

/** Checks that bytes are well-formed UTF-8 (no overlongs, surrogates or
 * values beyond U+10FFFF), matching the Rust and Python decoders; called
 * as (s, n).
 *
 * @param s  The bytes.
 * @return   True when they are well-formed UTF-8. */
bool xtce_pk_valid_utf8(xtce_bytes_ref s);
#define xtce_pk_valid_utf8(s, n) xtce_pk_valid_utf8(XTCE_REF(s, n))

/** Finds a string's terminator where a code unit starts; called as (b, n,
 * term, t, unit).
 *
 * @param b     The string's bytes.
 * @param term  The terminator's bytes.
 * @param unit  The bytes in one code unit.
 * @return      The first position of the terminator in `b` that starts a
 *              code unit, or the number of bytes in `b` if there is
 *              none. */
size_t xtce_pk_find_unit(xtce_bytes_ref b, xtce_bytes_ref term, size_t unit);
#define xtce_pk_find_unit(b, n, term, t, unit) \
        xtce_pk_find_unit(XTCE_REF(b, n), XTCE_REF(term, t), (unit))

/** Reads the bytes of a string's content, before its terminator, as they
 * are in the packet; called as (r, spec, f, b, cap, n).
 *
 * @param r     The reader.
 * @param spec  The string's layout.
 * @param f     The string, for the error.
 * @param b     Filled in with the content's bytes.
 * @param n     Filled in with how many bytes of content there are.
 * @return      0; XTCE_PK_TOO_LONG if the content doesn't fit in `b` or
 *              its size tag exceeds the field; XTCE_PK_TRUNCATED if the
 *              packet ends first; or XTCE_PK_BAD_SIZE for a terminator of
 *              more than 16 bytes. */
int xtce_pk_read_wire(xtce_pk_reader* r, const xtce_pk_string_spec* spec,
                      const char* f, xtce_bytes_mut b, size_t* n);
#define xtce_pk_read_wire(r, spec, f, b, cap, n) \
        xtce_pk_read_wire((r), (spec), (f), XTCE_MUT(b, cap), (n))

/** Appends a code point to a string as UTF-8; called as (c, out, cap,
 * len).
 *
 * @param c    The code point.
 * @param out  The string, of `cap` bytes.
 * @param len  The string's length in bytes, increased by the bytes
 *             appended.
 * @return     True, or false, appending nothing, if `c` is not a Unicode
 *             scalar value or doesn't fit. */
bool xtce_pk_put_utf8(uint32_t c, xtce_bytes_mut out, size_t* len);
#define xtce_pk_put_utf8(c, out, cap, len) \
        xtce_pk_put_utf8((c), XTCE_MUT(out, cap), (len))

/* How many bytes of UTF-8 there are up to the end of the sequence at
 * byte `i` of `s`. */
#define XTCE_PK_UTF8_END_(s, i)                           \
        ((i) + (((const uint8_t*)(s))[i] < 0x80   ? 1      \
                : ((const uint8_t*)(s))[i] < 0xe0 ? 2      \
                : ((const uint8_t*)(s))[i] < 0xf0 ? 3      \
                                                  : 4))

/** Decodes one UTF-8 sequence; called as (s, i).
 *
 * @param s  Valid UTF-8, to the end of the sequence at least.
 * @param i  The position of the sequence in `s`, advanced past it.
 * @return   The sequence's code point. */
uint32_t xtce_pk_next_utf8(xtce_bytes_ref s, size_t* i);
#define xtce_pk_next_utf8(s, i) \
        xtce_pk_next_utf8(XTCE_REF(s, XTCE_PK_UTF8_END_(s, *(i))), (i))

/** Converts a string in a charset to UTF-8; called as (cs, b, n, out, cap,
 * len, f, err).  The input must not overlap the output.
 *
 * @param cs   The string's charset, XTCE_PK_UTF8 and so on.
 * @param b    The string's bytes.
 * @param out  Filled in with the UTF-8, not NUL-terminated.
 * @param len  Filled in with the UTF-8's length in bytes.
 * @param f    The string, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0; XTCE_PK_INVALID_STRING if the bytes are not a string in
 *             `cs` or the UTF-8 doesn't fit; or XTCE_PK_TOO_LONG if UTF-8
 *             or ASCII input doesn't fit. */
int xtce_pk_decode_text(int cs, xtce_bytes_ref b, xtce_bytes_mut out,
                        size_t* len, const char* f, xtce_pk_error* err);
#define xtce_pk_decode_text(cs, b, n, out, cap, len, f, err)                \
        xtce_pk_decode_text((cs), XTCE_REF(b, n), XTCE_MUT(out, cap), (len), \
                            (f), (err))

/** Reads a string as UTF-8; called as (r, spec, f, out, cap, len), where
 * `out` holds `cap` bytes plus a terminating NUL that is always written.
 * In a charset other than UTF-8 and US-ASCII, the bytes read go at the end
 * of `out`, and convert into its start.
 *
 * @param r     The reader.
 * @param spec  The string's layout.
 * @param f     The string, for the error.
 * @param out   Filled in with the string and its NUL; `cap` is at least
 *              the most UTF-8 bytes the most bytes the field holds can
 *              give, as the generated code makes it.
 * @param len   Filled in with the content's length in bytes.
 * @return      0, or an error from xtce_pk_read_wire or
 *              xtce_pk_decode_text. */
int xtce_pk_read_string(xtce_pk_reader* r, const xtce_pk_string_spec* spec,
                        const char* f, xtce_bytes_mut out, size_t* len);
#define xtce_pk_read_string(r, spec, f, out, cap, len) \
        xtce_pk_read_string((r), (spec), (f),          \
                            XTCE_MUT(out, (size_t)(cap) + 1), (len))

/** Reads a string field encoded as binary: bytes that must be UTF-8;
 * called as (r, n, f, out, len), where `out` has room for `n` + 1 bytes.
 *
 * @param r    The reader.
 * @param f    The field, for the error.
 * @param out  Filled in with the `n` bytes, NUL-terminated.
 * @param len  Filled in with `n`.
 * @return     0; XTCE_PK_TRUNCATED if the packet ends first; or
 *             XTCE_PK_INVALID_STRING if the bytes are not UTF-8. */
int xtce_pk_read_utf8(xtce_pk_reader* r, const char* f, xtce_bytes_mut out,
                      size_t* len);
#define xtce_pk_read_utf8(r, n, f, out, len) \
        xtce_pk_read_utf8((r), (f), XTCE_MUT(out, (size_t)(n) + 1), (len))

/** Writes a string field encoded as binary: bytes of UTF-8; called as (w,
 * s, n, f).
 *
 * @param w  The writer.
 * @param s  The bytes.
 * @param f  The field, for the error.
 * @return   0; XTCE_PK_INVALID_STRING if `s` is not UTF-8; or
 *           XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_utf8(xtce_pk_writer* w, xtce_bytes_ref s, const char* f);
#define xtce_pk_write_utf8(w, s, n, f) \
        xtce_pk_write_utf8((w), XTCE_REF(s, n), (f))

/** Encodes a code point in an 8-bit charset.
 *
 * @param cs  The charset: XTCE_PK_ASCII, XTCE_PK_LATIN1 or
 *            XTCE_PK_WINDOWS1252.
 * @param c   The code point.
 * @return    Its byte, or -1 if `cs` can't hold it. */
int xtce_pk_byte_of(int cs, uint32_t c);

/** Encodes a code point in a charset other than UTF-8; called as (cs, c,
 * out), where `out` has 4 bytes.
 *
 * @param cs   The charset.
 * @param c    The code point, a Unicode scalar value.
 * @param out  Filled in with its bytes.
 * @return     How many bytes there are, or 0 if `cs` can't hold `c`. */
size_t xtce_pk_char_bytes(int cs, uint32_t c, xtce_bytes_mut out);
#define xtce_pk_char_bytes(cs, c, out) \
        xtce_pk_char_bytes((cs), (c), XTCE_MUT(out, 4))

/** Converts a UTF-8 string to its bytes in a charset, measuring them and
 * writing them if asked; called as (cs, s, n, spec, w, f, err, len,
 * has_term).
 *
 * @param cs        The charset.
 * @param s         The string, valid UTF-8.
 * @param spec      The string's layout, for its terminator.
 * @param w         The writer that gets each byte, or NULL to only
 *                  measure; it records its own errors.
 * @param f         The string, for the error.
 * @param err       The error to fill in, or NULL.
 * @param len       Filled in with how many bytes there are in `cs`.
 * @param has_term  Filled in with whether the terminator occurs in them
 *                  where a code unit starts.
 * @return          0; XTCE_PK_INVALID_STRING if `cs` can't hold a
 *                  character of `s`; XTCE_PK_BAD_SIZE for a terminator of
 *                  more than 16 bytes; or XTCE_PK_NO_SPACE when the buffer
 *                  can't hold the bytes. */
int xtce_pk_wire_bytes(int cs, xtce_bytes_ref s,
                       const xtce_pk_string_spec* spec, xtce_pk_writer* w,
                       const char* f, xtce_pk_error* err, size_t* len,
                       bool* has_term);
#define xtce_pk_wire_bytes(cs, s, n, spec, w, f, err, len, has_term)       \
        xtce_pk_wire_bytes((cs), XTCE_REF(s, n), (spec), (w), (f), (err), \
                           (len), (has_term))

/** Writes a string in its field's charset and layout: with its terminator
 * (unless a fixed-size field is full) and zero padding, or after its size
 * tag; called as (w, spec, s, n, f).
 *
 * @param w     The writer.
 * @param spec  The string's layout.
 * @param s     The string, which must be UTF-8.
 * @param f     The string, for the error.
 * @return      0; XTCE_PK_INVALID_STRING if `s` is not UTF-8, the charset
 *              can't hold it or it holds the terminator; XTCE_PK_TOO_LONG
 *              if it doesn't fit in its field or size tag (a fixed size
 *              with neither a terminator nor a size tag is the whole
 *              field: a shorter string is followed by zeros, as Yamcs
 *              writes it); XTCE_PK_BAD_SIZE for a terminator of more than
 *              16 bytes; or XTCE_PK_NO_SPACE when the buffer can't hold
 *              it. */
int xtce_pk_write_string(xtce_pk_writer* w, const xtce_pk_string_spec* spec,
                         xtce_bytes_ref s, const char* f);
#define xtce_pk_write_string(w, spec, s, n, f) \
        xtce_pk_write_string((w), (spec), XTCE_REF(s, n), (f))

/** Compares byte strings, shorter first on a common prefix; called as (a,
 * na, b, nb).
 *
 * @param a  The first.
 * @param b  The second.
 * @return   -1, 0 or 1 as `a` sorts before, with or after `b`. */
int xtce_pk_bytes_cmp(xtce_bytes_ref a, xtce_bytes_ref b);
#define xtce_pk_bytes_cmp(a, na, b, nb) \
        xtce_pk_bytes_cmp(XTCE_REF(a, na), XTCE_REF(b, nb))

/* --- custom algorithms -------------------------------------------------- */

/* Doubles the library reads: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_doubles_ref {
        /* The first. */
        const double* ptr;
        /* How many there are. */
        size_t len;
} xtce_doubles_ref;

/* Doubles the library writes: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_doubles_mut {
        /* The first. */
        double* ptr;
        /* How many there are. */
        size_t len;
} xtce_doubles_mut;

/* An array of doubles whose size its initializer gives, for
 * XTCE_DOUBLES_. */
typedef double xtce_doubles_[];

/* The doubles given, as an xtce_doubles_ref; each is evaluated once. */
#ifdef __cplusplus
#define XTCE_DOUBLES_(...)                                          \
        (xtce_doubles_ref{std::initializer_list<double>{__VA_ARGS__} \
                                  .begin(),                         \
                          sizeof(xtce_doubles_{__VA_ARGS__}) /      \
                                  sizeof(double)})
#else
#define XTCE_DOUBLES_(...)                                   \
        ((xtce_doubles_ref){(xtce_doubles_){__VA_ARGS__},    \
                            sizeof((xtce_doubles_){__VA_ARGS__}) / \
                                    sizeof(double)})
#endif

/* The most inputs of a custom algorithm that xtce_pk_inputs keeps. */
#define XTCE_PK_MAX_INPUTS 32

/* The inputs of a custom algorithm, for the functions the application
 * supplies (see the generated header's hooks). */
typedef struct xtce_pk_inputs {
        /* How many inputs there are; only the first XTCE_PK_MAX_INPUTS are
         * kept. */
        size_t n;
        /* The inputs, zeros after them. */
        double v[XTCE_PK_MAX_INPUTS];
} xtce_pk_inputs;

/** Makes the inputs of a custom algorithm; called as (n, ...), with `n`
 * doubles after `n`.
 *
 * @param args  `n`, then the inputs.
 * @return      The inputs. */
xtce_pk_inputs xtce_pk_inputs_of(xtce_doubles_ref args);
#define xtce_pk_inputs_of(...) xtce_pk_inputs_of(XTCE_DOUBLES_(__VA_ARGS__))

/* A CustomAlgorithm criterion: whether it holds. */
typedef bool (*xtce_pk_criterion_fn)(xtce_pk_inputs in);

/* A CustomAlgorithm of an AlgorithmSet: stores its outputs in `out` and
 * returns true, or returns false when it gives none. */
typedef bool (*xtce_pk_algorithm_fn)(xtce_pk_inputs in, double* out);

/* A CustomAlarm: the level, XTCE_PK_NORMAL to XTCE_PK_SEVERE. */
typedef int (*xtce_pk_alarm_fn)(xtce_pk_inputs in);

/* --- alarms ------------------------------------------------------------- */

/* XTCE's concern levels, least to most, and XTCE_PK_ABSENT for a field that
 * is absent. */
enum {
        /* The field is absent. */
        XTCE_PK_ABSENT = -1,
        /* No concern. */
        XTCE_PK_NORMAL,
        /* Watch. */
        XTCE_PK_WATCH,
        /* Warning. */
        XTCE_PK_WARNING,
        /* Distress. */
        XTCE_PK_DISTRESS,
        /* Critical. */
        XTCE_PK_CRITICAL,
        /* Severe. */
        XTCE_PK_SEVERE
};

/* The alarm of one field: its level, or XTCE_PK_ABSENT. */
typedef struct xtce_pk_alarm {
        /* The field's name, a string constant. */
        const char* field;
        /* Its level. */
        int level;
} xtce_pk_alarm;

/** Names a concern level as XTCE does.
 *
 * @param level  The level, XTCE_PK_NORMAL to XTCE_PK_SEVERE, or
 *               XTCE_PK_ABSENT.
 * @return       Its name, such as "warning", a string constant; "none" for
 *               XTCE_PK_ABSENT or any other value. */
const char* xtce_pk_alarm_name(int level);

/* What an alarm monitor keeps for one parameter: whether it is in alarm,
 * its runs of samples in and out of alarm, and how many of its last values
 * (kept in arrays beside it, `cap` of them) it holds. */
typedef struct xtce_pk_alarm_state {
        /* How many samples in a row have been in alarm. */
        uint32_t violations;
        /* How many samples in a row have not been in alarm. */
        uint32_t conformances;
        /* The level last reported. */
        int level;
        /* How many samples the arrays hold. */
        size_t len;
        /* The slot the next sample goes in. */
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
int xtce_pk_alarm_update(xtce_pk_alarm_state* s, int level,
                         uint32_t min_violations, uint32_t min_conformance);

/** Works out how much a value changed since an earlier sample: as a
 * percentage of that sample when `percent`, then per second when
 * `per_second`; called as (s, values, times, cap, x, t, k, per_second,
 * percent, out), where `values` and `times` have `cap` slots.
 *
 * @param s           The parameter's monitor state.
 * @param values      The samples it keeps.
 * @param times       Their times, in seconds.
 * @param x           The new value.
 * @param t           Its time, in seconds.
 * @param k           How many samples before `x` the earlier one is.
 * @param per_second  Whether to give the change per second.
 * @param percent     Whether to give the change as a percentage.
 * @param out         Filled in with the change.
 * @return            True, or false when there is no such sample, or no
 *                    change can be worked out (no time between them, or a
 *                    percentage of 0). */
bool xtce_pk_alarm_change(const xtce_pk_alarm_state* s,
                          xtce_doubles_ref values, xtce_doubles_ref times,
                          double x, double t, size_t k, bool per_second,
                          bool percent, double* out);
#define xtce_pk_alarm_change(s, values, times, cap, x, t, k, per_second, \
                             percent, out)                               \
        xtce_pk_alarm_change(                                            \
                (s), XTCE_LIT_(xtce_doubles_ref, (values), (size_t)(cap)), \
                XTCE_LIT_(xtce_doubles_ref, (times), (size_t)(cap)), (x), \
                (t), (k), (per_second), (percent), (out))

/** Remembers a sample, replacing the oldest when all slots are full;
 * called as (s, values, times, cap, x, t), where `values` and `times` have
 * `cap` slots.
 *
 * @param s       The parameter's monitor state, updated.
 * @param values  The samples it keeps.
 * @param times   Their times, in seconds.
 * @param x       The sample's value.
 * @param t       Its time, in seconds. */
void xtce_pk_alarm_push(xtce_pk_alarm_state* s, xtce_doubles_mut values,
                        xtce_doubles_mut times, double x, double t);
#define xtce_pk_alarm_push(s, values, times, cap, x, t)                   \
        xtce_pk_alarm_push(                                               \
                (s), XTCE_LIT_(xtce_doubles_mut, (values), (size_t)(cap)), \
                XTCE_LIT_(xtce_doubles_mut, (times), (size_t)(cap)), (x),  \
                (t))

/** Tells whether a value lies in an alarm range; a missing bound is
 * infinite.
 *
 * @param x        The value.
 * @param has_lo   Whether there is a low bound.
 * @param lo       The low bound.
 * @param lo_incl  Whether the low bound is in the range.
 * @param has_hi   Whether there is a high bound.
 * @param hi       The high bound.
 * @param hi_incl  Whether the high bound is in the range.
 * @return         Whether `x` lies in the range. */
bool xtce_pk_in_band(double x, bool has_lo, double lo, bool lo_incl,
                     bool has_hi, double hi, bool hi_incl);

/* An enumeration alarm: the values `lo` to `hi` raise `level`. */
typedef struct xtce_pk_label_alarm {
        /* The first value. */
        int64_t lo;
        /* The last value. */
        int64_t hi;
        /* The level they raise. */
        int level;
} xtce_pk_label_alarm;

/* Enumeration alarms the library reads: `len` of them at `ptr`, which is
 * never NULL. */
typedef struct xtce_pk_label_alarms_ref {
        /* The first. */
        const xtce_pk_label_alarm* ptr;
        /* How many there are. */
        size_t len;
} xtce_pk_label_alarms_ref;

/** Finds the alarm level of an enumeration value; called as (x, labels, n,
 * def).
 *
 * @param x       The value.
 * @param labels  The enumeration alarms.
 * @param def     The level when none holds `x`.
 * @return        The level of the first of `labels` holding `x`, else
 *                `def`. */
int xtce_pk_enum_alarm(int64_t x, xtce_pk_label_alarms_ref labels, int def);
#define xtce_pk_enum_alarm(x, labels, n, def)                              \
        xtce_pk_enum_alarm((x),                                            \
                           XTCE_LIT_(xtce_pk_label_alarms_ref, (labels),   \
                                     (size_t)(n)),                         \
                           (def))

/* A transition of a string alarm's automaton: it takes the bytes `lo` to
 * `hi` to state `next`. */
typedef struct xtce_pk_dfa_trans {
        /* The first byte. */
        uint8_t lo;
        /* The last byte. */
        uint8_t hi;
        /* The state they lead to. */
        uint16_t next;
} xtce_pk_dfa_trans;

/* An automaton over UTF-8 bytes that a string alarm's pattern compiles to:
 * state q's transitions are trans[starts[q]] to trans[starts[q + 1] - 1].
 * It starts in state 0. */
typedef struct xtce_pk_dfa {
        /* Where each state's transitions start, and where the last ends. */
        const uint16_t* starts;
        /* The transitions. */
        const xtce_pk_dfa_trans* trans;
        /* Whether each state accepts. */
        const bool* accept;
} xtce_pk_dfa;

/* The two functions below are the only ones still defined in this header,
 * in C: xtce_pk_dfa, which generated code lays out, holds its tables as
 * pointers with no sizes, which the Rust library can't index without
 * unsafe code.  Moving them to the library needs the sizes in xtce_pk_dfa,
 * and so a change to the generated code (packet::dfa_match is the Rust). */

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
                while (i < end &&
                       !(dfa->trans[i].lo <= b && b <= dfa->trans[i].hi))
                        ++i;
                if (i == end) return false;
                q = dfa->trans[i].next;
        }
        return dfa->accept[q];
}

/* A string alarm: strings that `dfa` accepts raise `level`. */
typedef struct xtce_pk_pattern {
        /* The automaton. */
        const xtce_pk_dfa* dfa;
        /* The level the strings it accepts raise. */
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

/* --- canonical text (identical in every runtime) ------------------------ */

/* Accumulates text into `cap` bytes at `buf`, truncating what does not fit
 * but counting it in `len`, like snprintf.  Make one with
 * xtce_pk_text_init, which never leaves `buf` NULL. */
typedef struct xtce_pk_text {
        /* Where the text goes, NUL-terminated. */
        char* buf;
        /* The size of `buf` in bytes. */
        size_t cap;
        /* The text's whole length so far, which may be `cap` or more. */
        size_t len;
} xtce_pk_text;

/* As XTCE_MUT, but `p` may be NULL when `n` is 0, which gives no bytes.
 * Unlike XTCE_MUT0 it tests `n`, not `p`, so an array draws no warning. */
#define XTCE_MUTN_(p, n)                                                \
        XTCE_LIT_(xtce_bytes_mut, (n) ? (uint8_t*)(p) : (uint8_t*)"", \
                  (size_t)(n))

/** Makes an empty text accumulator; called as (buf, cap), where `buf` may
 * be NULL when `cap` is 0.
 *
 * @param buf  Where the text goes, NUL-terminated.
 * @return     The accumulator. */
xtce_pk_text xtce_pk_text_init(xtce_bytes_mut buf);
#define xtce_pk_text_init(buf, cap) xtce_pk_text_init(XTCE_MUTN_(buf, cap))

/** Appends bytes to a text, truncating what does not fit but counting it;
 * called as (t, s, n).
 *
 * @param t  The text.
 * @param s  The bytes. */
void xtce_pk_text_putn(xtce_pk_text* t, xtce_bytes_ref s);
#define xtce_pk_text_putn(t, s, n) xtce_pk_text_putn((t), XTCE_REF(s, n))

/** Appends a NUL-terminated string to a text.
 *
 * @param t  The text.
 * @param s  The string. */
void xtce_pk_text_puts(xtce_pk_text* t, const char* s);

/** Appends a character to a text.
 *
 * @param t  The text.
 * @param c  The character. */
void xtce_pk_text_putc(xtce_pk_text* t, char c);

/** Appends a signed integer in decimal.
 *
 * @param t  The text.
 * @param v  The integer. */
void xtce_pk_text_int(xtce_pk_text* t, int64_t v);

/** Appends an unsigned integer in decimal.
 *
 * @param t  The text.
 * @param v  The integer. */
void xtce_pk_text_uint(xtce_pk_text* t, uint64_t v);

/** Appends the shortest round-trip form of `x` in the style of Python's
 * `repr`: fixed notation for exponents in [-4, 16), otherwise scientific
 * notation with a signed, at least two digit exponent; NaN, INF and -INF
 * otherwise.
 *
 * @param t  The text.
 * @param x  The value. */
void xtce_pk_text_double(xtce_pk_text* t, double x);

/** Appends a string in double quotes, with `"` and `\` escaped by a
 * backslash and control characters as `\xHH`; called as (t, s, n).
 *
 * @param t  The text.
 * @param s  The string's bytes. */
void xtce_pk_text_str(xtce_pk_text* t, xtce_bytes_ref s);
#define xtce_pk_text_str(t, s, n) xtce_pk_text_str((t), XTCE_REF(s, n))

/** Appends bytes as "0x" followed by lower-case hex digits; called as (t,
 * b, n).
 *
 * @param t  The text.
 * @param b  The bytes. */
void xtce_pk_text_bytes(xtce_pk_text* t, xtce_bytes_ref b);
#define xtce_pk_text_bytes(t, b, n) xtce_pk_text_bytes((t), XTCE_REF(b, n))

/* Alarms the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_alarms_ref {
        /* The first. */
        const xtce_pk_alarm* ptr;
        /* How many there are. */
        size_t len;
} xtce_pk_alarms_ref;

/** Writes `field=level` for each alarm, `none` for a field that is absent,
 * separated by ", ", as every runtime writes them, like snprintf; called
 * as (a, n, buf, cap), where `buf` may be NULL when `cap` is 0.
 *
 * @param a    The alarms.
 * @param buf  Where the text goes, NUL-terminated.
 * @return     The text's whole length, which is `cap` or more if it was
 *             cut short. */
size_t xtce_pk_describe_alarms(xtce_pk_alarms_ref a, xtce_bytes_mut buf);
#define xtce_pk_describe_alarms(a, n, buf, cap)                            \
        xtce_pk_describe_alarms(                                           \
                XTCE_LIT_(xtce_pk_alarms_ref, (a), (size_t)(n)),           \
                XTCE_MUTN_(buf, cap))

/* The output of one MathAlgorithm: its value, unless an input is
 * absent. */
typedef struct xtce_pk_output {
        /* The output's name, a string constant. */
        const char* name;
        /* Whether it has a value. */
        bool present;
        /* Its value, if `present`. */
        double value;
} xtce_pk_output;

/* Outputs the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_outputs_ref {
        /* The first. */
        const xtce_pk_output* ptr;
        /* How many there are. */
        size_t len;
} xtce_pk_outputs_ref;

/** Writes `name=value` for each output, `none` for one that is absent,
 * separated by ", ", as every runtime writes them, like snprintf; called
 * as (o, n, buf, cap), where `buf` may be NULL when `cap` is 0.
 *
 * @param o    The outputs.
 * @param buf  Where the text goes, NUL-terminated.
 * @return     The text's whole length, which is `cap` or more if it was
 *             cut short. */
size_t xtce_pk_describe_outputs(xtce_pk_outputs_ref o, xtce_bytes_mut buf);
#define xtce_pk_describe_outputs(o, n, buf, cap)                           \
        xtce_pk_describe_outputs(                                          \
                XTCE_LIT_(xtce_pk_outputs_ref, (o), (size_t)(n)),          \
                XTCE_MUTN_(buf, cap))

/* --- streams ----------------------------------------------------------- */

/* How a PCM stream's levels become data bits: the level is the bit
 * (NRZL), a one is a change of level (NRZM), or a zero is (NRZS).  In the
 * bi-phase codes each bit is two half bits: in BIPHASE_L (Manchester) a
 * one is high then low and a zero low then high, so the first half is the
 * bit; in BIPHASE_M a one has a change of level in mid bit, and in
 * BIPHASE_S a zero does. */
enum {
        /* The level is the bit. */
        XTCE_PK_NRZL,
        /* A one is a change of level. */
        XTCE_PK_NRZM,
        /* A zero is a change of level. */
        XTCE_PK_NRZS,
        /* Manchester: a one is high then low, a zero low then high. */
        XTCE_PK_BIPHASE_L,
        /* A one has a change of level in mid bit. */
        XTCE_PK_BIPHASE_M,
        /* A zero has a change of level in mid bit. */
        XTCE_PK_BIPHASE_S
};

/* What xtce_pk_line_decode gives for the first half of a bi-phase bit. */
#define XTCE_PK_NO_BIT 2

/* Decodes the levels of a PCM stream into data bits: its line code and
 * state. */
typedef struct xtce_pk_line {
        /* The line code, XTCE_PK_NRZL to XTCE_PK_BIPHASE_S. */
        int pcm;
        /* Whether the levels are inverted first. */
        bool inverted;
        /* The level before, for NRZM and NRZS. */
        uint8_t prev;
        /* A bi-phase bit's first half, or XTCE_PK_NO_BIT. */
        uint8_t half;
} xtce_pk_line;

/** Decodes one level of a PCM stream: a bi-phase bit takes two levels,
 * the stream starting on a bit's first half.
 *
 * @param l    The line's code and state, updated.
 * @param raw  The level, 0 or 1, before any inversion.
 * @return     The data bit the level completes, or XTCE_PK_NO_BIT. */
uint8_t xtce_pk_line_decode(xtce_pk_line* l, uint8_t raw);

/* Called with each frame found: its bits, padded with zeros, in `len`
 * bytes. */
typedef void (*xtce_pk_frame_fn)(void* ctx, const uint8_t* frame, size_t len);

/* The parameters of a FixedFrameStream; see xtce_pk_frame_sync. */
typedef struct xtce_pk_frame_spec {
        /* The frame's size in bits. */
        size_t frame_bits;
        /* The sync pattern's `pattern_bits` bits, right-aligned in
         * (pattern_bits + 7) / 8 bytes, most significant first. */
        const uint8_t* pattern;
        /* The mask of the pattern's bits compared, laid out as `pattern`. */
        const uint8_t* mask;
        /* The pattern's size in bits. */
        unsigned pattern_bits;
        /* Where the pattern is in the frame, in bits from its start. */
        size_t location;
        /* How many of the pattern's bits may be wrong. */
        unsigned max_errors;
        /* How many bits from where it should be a pattern may be found. */
        size_t aperture;
        /* How many frames in a row Verify needs. */
        unsigned verify;
        /* How many frames in a row Check needs. */
        unsigned check;
        /* How many bits Search passes before it inverts the stream; 0
         * never. */
        uint64_t invert_after;
        /* The line code, XTCE_PK_NRZL to XTCE_PK_BIPHASE_S. */
        int pcm;
        /* Whether the levels are inverted first. */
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
 * hold both.  Only `invert` is set by the application, after
 * xtce_pk_frame_sync_init; the other fields are the library's. */
typedef struct xtce_pk_frame_sync {
        /* The stream's parameters. */
        const xtce_pk_frame_spec* spec;
        /* The spec's pattern, with its length. */
        xtce_bytes_ref pattern;
        /* The spec's mask, with its length. */
        xtce_bytes_ref mask;
        /* The line decoder. */
        xtce_pk_line line;
        /* The bits kept, one per byte, and the most it keeps (`cap`). */
        xtce_bytes_mut bits;
        /* How many bits are kept. */
        size_t len;
        /* The first kept bit's position in the whole stream. */
        size_t base;
        /* XTCE_PK_SEARCH, XTCE_PK_VERIFY, XTCE_PK_LOCK or XTCE_PK_CHECK. */
        int state;
        /* Where Search looks next, in bits of the stream. */
        size_t pos;
        /* Where the frame that started Verify starts. */
        size_t first;
        /* Where the current frame starts. */
        size_t cur;
        /* Whether the current frame's pattern was found. */
        bool cur_good;
        /* Where the last frame whose pattern was found starts. */
        size_t last;
        /* How many patterns in a row have been found, in Verify or
         * Check. */
        unsigned good;
        /* How many bits Search has passed since it inverted the stream. */
        uint64_t searched;
        /* 1 if AutoInvert has inverted the stream, else 0. */
        uint8_t flip;
        /* An InvertAlgorithm: what a bit is once AutoInvert has inverted
         * the stream, in place of its complement (NULL for that). */
        uint8_t (*invert)(uint8_t bit);
        /* Where a frame's bytes are built. */
        xtce_bytes_mut frame;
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

/* The states of xtce_pk_frame_sync. */
enum {
        /* Looking for the sync pattern at every bit. */
        XTCE_PK_SEARCH,
        /* Checking the frames after a pattern found in Search. */
        XTCE_PK_VERIFY,
        /* Giving each frame whose pattern is found. */
        XTCE_PK_LOCK,
        /* Checking the frames after a pattern missed in Lock. */
        XTCE_PK_CHECK
};

/** Starts finding the frames of a FixedFrameStream, in Search; called as
 * (s, spec, bits, cap, frame).
 *
 * @param s        The state to set up.
 * @param spec     The stream's parameters, which must outlive `s`.
 * @param pattern  The spec's pattern, (pattern_bits + 7) / 8 bytes.
 * @param mask     The spec's mask, as many bytes.
 * @param bits     Room for `cap` bits, one per byte, which must outlive
 *                 `s`.
 * @param frame    Room for one frame's bytes, (frame_bits + 7) / 8, which
 *                 must outlive `s`. */
void xtce_pk_frame_sync_init(xtce_pk_frame_sync* s,
                             const xtce_pk_frame_spec* spec,
                             xtce_bytes_ref pattern, xtce_bytes_ref mask,
                             xtce_bytes_mut bits, xtce_bytes_mut frame);
#define xtce_pk_frame_sync_init(s, spec, bits, cap, frame)                 \
        xtce_pk_frame_sync_init(                                           \
                (s), (spec),                                               \
                XTCE_REF0((spec)->pattern,                                 \
                          ((spec)->pattern_bits + 7) / 8),                 \
                XTCE_REF0((spec)->mask, ((spec)->pattern_bits + 7) / 8),   \
                XTCE_MUT((bits), (cap)),                                   \
                XTCE_MUT((frame), ((spec)->frame_bits + 7) / 8))

/** Gives a kept bit, inverted if AutoInvert has inverted the stream.
 *
 * @param s  The state.
 * @param i  The bit's position in the whole stream, at least the base.
 * @return   The bit. */
uint8_t xtce_pk_frame_bit(const xtce_pk_frame_sync* s, size_t i);

/** Checks for the sync pattern, allowing the spec's `max_errors` wrong
 * bits.
 *
 * @param s   The state.
 * @param at  The bit, in the whole stream, the frame would start at.
 * @return    Whether the pattern is there, at its `location` in the
 *            frame. */
bool xtce_pk_frame_matches(const xtce_pk_frame_sync* s, size_t at);

/** Gives the frame at a position to a callback.
 *
 * @param s    The state.
 * @param at   The bit, in the whole stream, the frame starts at.
 * @param f    The callback.
 * @param ctx  What to pass `f`. */
void xtce_pk_frame_emit(xtce_pk_frame_sync* s, size_t at, xtce_pk_frame_fn f,
                        void* ctx);

/** Runs the state machine of xtce_pk_frame_sync over the bits it holds,
 * then drops the bits it no longer needs.
 *
 * @param s    The state.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`. */
void xtce_pk_frame_run(xtce_pk_frame_sync* s, xtce_pk_frame_fn f, void* ctx);

/** Takes the next bytes of a FixedFrameStream, and gives `f` each frame
 * they complete; called as (s, data, len, f, ctx).
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`. */
void xtce_pk_frame_sync_push(xtce_pk_frame_sync* s, xtce_bytes_ref data,
                             xtce_pk_frame_fn f, void* ctx);
#define xtce_pk_frame_sync_push(s, data, len, f, ctx) \
        xtce_pk_frame_sync_push((s), XTCE_REF0((data), (len)), (f), (ctx))

/* The parameters of a VariableFrameStream; see xtce_pk_flag_sync. */
typedef struct xtce_pk_flag_spec {
        /* How many flag bits in a row make a flag. */
        unsigned flag_bits;
        /* Whether the flag's bits are ones, not zeros. */
        bool flag_ones;
        /* The most bits a frame has. */
        size_t max_bits;
        /* The line code, XTCE_PK_NRZL to XTCE_PK_BIPHASE_S. */
        int pcm;
        /* Whether the levels are inverted first. */
        bool inverted;
} xtce_pk_flag_spec;

/* Finds the frames of a VariableFrameStream in a stream of bytes: frames lie
 * between flags, each `flag_bits` ones (or zeros, unless `flag_ones`) with a
 * bit of the other kind on either side, and a bit of the other kind is
 * stuffed into a frame after `flag_bits - 1` in a row, which this removes.
 * More than `flag_bits` in a row abort the frame, as does a frame of more
 * than `max_bits`; frames are found again from the next flag.  It keeps up
 * to `cap` bits (max_bits + flag_bits + 2) in `bits` and builds frames in
 * `frame`.  Its fields are the library's. */
typedef struct xtce_pk_flag_sync {
        /* The stream's parameters. */
        const xtce_pk_flag_spec* spec;
        /* The line decoder. */
        xtce_pk_line line;
        /* The bits kept, one per byte, and the most it keeps (`cap`). */
        xtce_bytes_mut bits;
        /* How many bits of the frame have been taken, counting any not
         * kept. */
        size_t len;
        /* How many flag bits in a row have been taken. */
        unsigned run;
        /* Whether it is looking for a flag, not in a frame. */
        bool hunting;
        /* Where a frame's bytes are built. */
        xtce_bytes_mut frame;
} xtce_pk_flag_sync;

/** Starts finding the frames of a VariableFrameStream, hunting for a flag;
 * called as (s, spec, bits, cap, frame).
 *
 * @param s      The state to set up.
 * @param spec   The stream's parameters, which must outlive `s`.
 * @param bits   Room for `max_bits` + `flag_bits` + 2 bits, one per byte,
 *               which must outlive `s`.
 * @param frame  Room for one frame's bytes, (max_bits + 8) / 8, which must
 *               outlive `s`. */
void xtce_pk_flag_sync_init(xtce_pk_flag_sync* s,
                            const xtce_pk_flag_spec* spec, xtce_bytes_mut bits,
                            xtce_bytes_mut frame);
#define xtce_pk_flag_sync_init(s, spec, bits, cap, frame)              \
        xtce_pk_flag_sync_init((s), (spec), XTCE_MUT((bits), (cap)),   \
                               XTCE_MUT((frame),                       \
                                        ((spec)->max_bits + 8) / 8))

/** Takes one data bit of a VariableFrameStream: drops stuffed bits, ends
 * a frame at a flag and aborts one that is too long or has more than
 * `flag_bits` in a row.
 *
 * @param s    The state.
 * @param b    The bit, 0 or 1.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`. */
void xtce_pk_flag_bit(xtce_pk_flag_sync* s, uint8_t b, xtce_pk_frame_fn f,
                      void* ctx);

/** Takes the next bytes of a VariableFrameStream, and gives `f` each frame
 * they complete; called as (s, data, len, f, ctx).
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`. */
void xtce_pk_flag_sync_push(xtce_pk_flag_sync* s, xtce_bytes_ref data,
                            xtce_pk_frame_fn f, void* ctx);
#define xtce_pk_flag_sync_push(s, data, len, f, ctx) \
        xtce_pk_flag_sync_push((s), XTCE_REF0((data), (len)), (f), (ctx))

/* --- batches ----------------------------------------------------------- */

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
        /* The buffer: the length, then the packets. */
        uint8_t* buf;
        /* The bytes at `buf`. */
        size_t cap;
        /* The size of the whole batch, length included. */
        size_t len;
        /* Where the next packet to decode starts, in bytes from `buf`. */
        size_t pos;
} xtce_pk_batch;

/** Removes every packet.
 *
 * @param b  The batch. */
void xtce_pk_batch_clear(xtce_pk_batch* b);

/** Makes an empty batch in the `cap` bytes at `buf`; called as (b, buf,
 * cap, err).
 *
 * @param b    The batch.
 * @param buf  Where the batch is kept, length and packets: at least
 *             XTCE_PK_BATCH_LENGTH_BYTES, for the length; NULL gives none.
 *             Bytes past what the length can count are not used.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_NO_SPACE, leaving `b` as it was, if `buf` is
 *             NULL or too small to hold the length. */
int xtce_pk_batch_init(xtce_pk_batch* b, xtce_bytes_mut buf,
                       xtce_pk_error* err);
#define xtce_pk_batch_init(b, buf, cap, err) \
        xtce_pk_batch_init((b), XTCE_MUT0((uint8_t*)(buf), (cap)), (err))

/** Finds where the next packet goes.
 *
 * @param b  The batch.
 * @return   The byte after the batch's last. */
uint8_t* xtce_pk_batch_tail(const xtce_pk_batch* b);

/** Finds the bytes there are for the next packet: never more than the
 * length can count.
 *
 * @param b  The batch.
 * @return   How many bytes there are at xtce_pk_batch_tail. */
size_t xtce_pk_batch_room(const xtce_pk_batch* b);

/** Adds the packet just encoded at xtce_pk_batch_tail, updating the
 * length.
 *
 * @param b  The batch.
 * @param n  The packet's size in bytes. */
void xtce_pk_batch_added(xtce_pk_batch* b, size_t n);

/** Finds the bytes of packets not yet decoded.
 *
 * @param b  The batch.
 * @return   How many there are. */
size_t xtce_pk_batch_remaining(const xtce_pk_batch* b);

/** Checks the length at the start of the buffer.
 *
 * @param b    The batch.
 * @param n    Filled in with the number of bytes after the length.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_LENGTH if they don't fit in the buffer. */
int xtce_pk_batch_length(const xtce_pk_batch* b, size_t* n,
                         xtce_pk_error* err);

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
int xtce_pk_batch_read(xtce_pk_batch* b, xtce_pk_read_fn fn, void* ctx,
                       xtce_pk_error* err);

/** Takes the bytes the caller put at the start of the buffer as a whole
 * batch received at once (a datagram, say).
 *
 * @param b    The batch.
 * @param n    How many bytes there are.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_LENGTH, leaving the batch empty, unless
 *             its length is the number of bytes after it. */
int xtce_pk_batch_received(xtce_pk_batch* b, size_t n, xtce_pk_error* err);

/** Replaces the batch with a copy of a whole batch received elsewhere (a
 * datagram, say).  Decoding starts again at the first packet; called as
 * (b, data, n, err).
 *
 * @param b     The batch.
 * @param data  The batch, length first, `n` bytes; it must not overlap
 *              the batch's buffer.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_BAD_LENGTH, leaving the batch as it was,
 *              unless its length is the number of bytes after it and they
 *              fit in the buffer. */
int xtce_pk_batch_load(xtce_pk_batch* b, xtce_bytes_ref data,
                       xtce_pk_error* err);
#define xtce_pk_batch_load(b, data, n, err) \
        xtce_pk_batch_load((b), XTCE_REF0((const void*)(data), (n)), (err))

/** Checks that every packet has been decoded.
 *
 * @param b    The batch.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_BAD_LENGTH if bytes are left over. */
int xtce_pk_batch_finish(const xtce_pk_batch* b, xtce_pk_error* err);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* TCSXTCE_H */
