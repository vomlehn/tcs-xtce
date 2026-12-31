/* The packet runtime for C11 and C++: the functions, types, constants and
 * macros that the packet codecs tcs-xtce generates from a mission's XTCE
 * document call, and that programs using them may call too.
 *
 * tcs-xtce, the parser, turns the containers and
 * meta-commands of a mission database into C structs and functions.  The
 * generated code reads packets with an xtce_pk_reader and writes them with
 * an xtce_pk_writer into a buffer the caller owns; this header declares
 * those and the integer, float, string and calibration functions they
 * call, and the xtce_u128 and xtce_i128 functions on integers of 128
 * bits, which mirror Rust's u128 and i128.
 *
 * The functions are defined in Rust, by the crate rust/tcsxtce-c, on the
 * Rust runtime tcsxtce: link with -ltcsxtce (libtcsxtce.a or
 * libtcsxtce.so) and -lm.  The header itself holds only declarations,
 * constants and macros, and compiles both as C11 and as C++.  Nothing is
 * allocated: callers preallocate buffers, typically of the generated
 * *_MAX_BYTES size, and reuse them for every packet.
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

/* --- integers of 128 bits ---------------------------------------------- */

/* Integers of 65 to 128 bits, the widest tcs-xtce holds, as two 64-bit
 * words, so that C and C++ hold them alike on every compiler (C has no
 * standard 128-bit integer).  The functions mirror Rust's u128 and i128,
 * which the Rust runtime uses for them, and compute as those do.  Nothing
 * is allocated.  An integer is passed and returned by value. */

/** An unsigned 128-bit integer: hi * 2^64 + lo. */
typedef struct xtce_u128 {
	/** The low 64 bits. */
	uint64_t lo;
	/** The high 64 bits. */
	uint64_t hi;
} xtce_u128;

/** A signed 128-bit integer, two's complement: hi * 2^64 + lo, with `hi`
 * signed. */
typedef struct xtce_i128 {
	/** The low 64 bits. */
	uint64_t lo;
	/** The high 64 bits, which hold the sign. */
	int64_t hi;
} xtce_i128;

/* An xtce_u128 or xtce_i128 constant from its high and low words. */
#define XTCE_U128_LIT(hi, lo) \
	XTCE_LIT_(xtce_u128, (uint64_t)(lo), (uint64_t)(hi))
#define XTCE_I128_LIT(hi, lo) \
	XTCE_LIT_(xtce_i128, (uint64_t)(lo), (int64_t)(hi))

/* Why parsing an integer failed, as Rust's IntErrorKind gives it. */
enum {
	/* It parsed the text. */
	XTCE_INT_OK = 0,
	/* There was no text, or only a sign. */
	XTCE_INT_EMPTY = 1,
	/* A character is no decimal digit. */
	XTCE_INT_INVALID_DIGIT = 2,
	/* The value is above the type's largest. */
	XTCE_INT_POS_OVERFLOW = 3,
	/* The value is below the type's smallest. */
	XTCE_INT_NEG_OVERFLOW = 4,
};

/** The outcome of parsing an integer. */
typedef struct xtce_int_parse {
	/** XTCE_INT_OK, or why it failed. */
	int status;
	/** For XTCE_INT_INVALID_DIGIT, the offset in bytes of the first
	 * character that is no digit; otherwise 0. */
	size_t at;
} xtce_int_parse;

/* The chars the decimal text of any 128-bit integer needs: a '-', 39
 * digits and the NUL. */
#define XTCE_INT128_STR_MAX 41

/* --- conversions --- */

/** Gives a 64-bit unsigned integer as a 128-bit one.
 *
 * @param v  The integer.
 * @return   It. */
xtce_u128 xtce_u128_from_u64(uint64_t v);

/** Gives a 64-bit signed integer as a 128-bit one.
 *
 * @param v  The integer.
 * @return   It. */
xtce_i128 xtce_i128_from_i64(int64_t v);

/** Gives an unsigned 128-bit integer as a 64-bit one, if it fits.
 *
 * @param v    The integer.
 * @param out  Filled in with it.
 * @return     False, leaving `out` alone, if it is 2^64 or more. */
bool xtce_u128_to_u64(xtce_u128 v, uint64_t* out);

/** Gives a signed 128-bit integer as a 64-bit one, if it fits.
 *
 * @param v    The integer.
 * @param out  Filled in with it.
 * @return     False, leaving `out` alone, if it is out of range. */
bool xtce_i128_to_i64(xtce_i128 v, int64_t* out);

/** Gives an unsigned 128-bit integer as a signed one, if it fits.
 *
 * @param v    The integer.
 * @param out  Filled in with it.
 * @return     False, leaving `out` alone, if it is 2^127 or more. */
bool xtce_u128_to_i128(xtce_u128 v, xtce_i128* out);

/** Gives a signed 128-bit integer as an unsigned one, if it fits.
 *
 * @param v    The integer.
 * @param out  Filled in with it.
 * @return     False, leaving `out` alone, if it is negative. */
bool xtce_i128_to_u128(xtce_i128 v, xtce_u128* out);

/** Converts an unsigned 128-bit integer to the nearest double, ties to
 * even.
 *
 * @param v  The integer.
 * @return   The double. */
double xtce_u128_to_f64(xtce_u128 v);

/** Converts a signed 128-bit integer to the nearest double, ties to even.
 *
 * @param v  The integer.
 * @return   The double. */
double xtce_i128_to_f64(xtce_i128 v);

/** Converts a double to an unsigned 128-bit integer as Rust's `as` does:
 * toward zero, saturating at 0 and 2^128 - 1, and a NaN as 0.
 *
 * @param x  The double.
 * @return   The integer. */
xtce_u128 xtce_u128_from_f64(double x);

/** Converts a double to a signed 128-bit integer as Rust's `as` does:
 * toward zero, saturating at -2^127 and 2^127 - 1, and a NaN as 0.
 *
 * @param x  The double.
 * @return   The integer. */
xtce_i128 xtce_i128_from_f64(double x);

/* --- comparison --- */

/** Compares two unsigned 128-bit integers.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_u128_cmp(xtce_u128 a, xtce_u128 b);

/** Compares two signed 128-bit integers.
 *
 * @param a  The first.
 * @param b  The second.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_i128_cmp(xtce_i128 a, xtce_i128 b);

/** Compares an unsigned and a signed 128-bit integer as their values
 * compare.
 *
 * @param a  The unsigned integer.
 * @param b  The signed one.
 * @return   -1, 0 or 1 as `a` is less than, equal to or greater than
 *           `b`. */
int xtce_u128_cmp_i128(xtce_u128 a, xtce_i128 b);

/* --- arithmetic --- */

/* The checked functions give `a` plus, minus, times, divided by (toward
 * zero) or the remainder of division (with the sign of `a`) by `b` in
 * `out` and return true, or return false, leaving `out` alone, where the
 * result doesn't fit or `b` is 0 in a division or remainder.  The
 * wrapping ones give the result modulo 2^128. */

/** Adds two integers, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The sum  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_u128_checked_add(xtce_u128 a, xtce_u128 b, xtce_u128* out);

/** Subtracts one integer from another, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The difference  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_u128_checked_sub(xtce_u128 a, xtce_u128 b, xtce_u128* out);

/** Multiplies two integers, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The product  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_u128_checked_mul(xtce_u128 a, xtce_u128 b, xtce_u128* out);

/** Divides one integer by another, toward zero, checked.
 *
 * @param a    The dividend.
 * @param b    The divisor.
 * @param out  The quotient  Left alone on failure.
 * @return     False if `b` is 0. */
bool xtce_u128_checked_div(xtce_u128 a, xtce_u128 b, xtce_u128* out);

/** Gives the remainder of dividing one integer by another, checked.
 *
 * @param a    The dividend.
 * @param b    The divisor.
 * @param out  The remainder  Left alone on failure.
 * @return     False if `b` is 0. */
bool xtce_u128_checked_rem(xtce_u128 a, xtce_u128 b, xtce_u128* out);

/** Adds two integers, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The sum. */
xtce_u128 xtce_u128_wrapping_add(xtce_u128 a, xtce_u128 b);

/** Subtracts one integer from another, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The difference. */
xtce_u128 xtce_u128_wrapping_sub(xtce_u128 a, xtce_u128 b);

/** Multiplies two integers, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The product. */
xtce_u128 xtce_u128_wrapping_mul(xtce_u128 a, xtce_u128 b);

/** Adds two integers, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The sum  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_i128_checked_add(xtce_i128 a, xtce_i128 b, xtce_i128* out);

/** Subtracts one integer from another, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The difference  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_i128_checked_sub(xtce_i128 a, xtce_i128 b, xtce_i128* out);

/** Multiplies two integers, checked.
 *
 * @param a    The first operand.
 * @param b    The second.
 * @param out  The product  Left alone on failure.
 * @return     Whether it fits. */
bool xtce_i128_checked_mul(xtce_i128 a, xtce_i128 b, xtce_i128* out);

/** Divides one integer by another, toward zero, checked.
 *
 * @param a    The dividend.
 * @param b    The divisor.
 * @param out  The quotient  Left alone on failure.
 * @return     False if `b` is 0, or for -2^127 divided by -1. */
bool xtce_i128_checked_div(xtce_i128 a, xtce_i128 b, xtce_i128* out);

/** Gives the remainder of dividing one integer by another, checked,
 * with the sign of `a`.
 *
 * @param a    The dividend.
 * @param b    The divisor.
 * @param out  The remainder  Left alone on failure.
 * @return     False if `b` is 0, or for -2^127 divided by -1. */
bool xtce_i128_checked_rem(xtce_i128 a, xtce_i128 b, xtce_i128* out);

/** Negates an integer, checked.
 *
 * @param a    The integer.
 * @param out  Its negation  Left alone on failure.
 * @return     False for -2^127, whose negation doesn't fit. */
bool xtce_i128_checked_neg(xtce_i128 a, xtce_i128* out);

/** Adds two integers, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The sum. */
xtce_i128 xtce_i128_wrapping_add(xtce_i128 a, xtce_i128 b);

/** Subtracts one integer from another, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The difference. */
xtce_i128 xtce_i128_wrapping_sub(xtce_i128 a, xtce_i128 b);

/** Multiplies two integers, modulo 2^128.
 *
 * @param a  The first operand.
 * @param b  The second.
 * @return   The product. */
xtce_i128 xtce_i128_wrapping_mul(xtce_i128 a, xtce_i128 b);

/* --- text --- */

/** Writes an unsigned 128-bit integer in decimal, NUL-terminated; called
 * as (v, buf, cap).
 *
 * @param v    The integer.
 * @param buf  Where to write it, `cap` chars; XTCE_INT128_STR_MAX are
 *             always enough.
 * @return     The text's length without the NUL, as snprintf gives it:
 *             if that is `cap` or more, `buf` was too small and holds an
 *             empty string, if it has room for one. */
size_t xtce_u128_to_str(xtce_u128 v, xtce_bytes_mut buf);
#define xtce_u128_to_str(v, buf, cap) \
	xtce_u128_to_str((v), XTCE_MUT0(buf, cap))

/** Writes a signed 128-bit integer in decimal, after a '-' if negative,
 * NUL-terminated; called as (v, buf, cap).
 *
 * @param v    The integer.
 * @param buf  Where to write it, `cap` chars; XTCE_INT128_STR_MAX are
 *             always enough.
 * @return     The text's length without the NUL, as snprintf gives it:
 *             if that is `cap` or more, `buf` was too small and holds an
 *             empty string, if it has room for one. */
size_t xtce_i128_to_str(xtce_i128 v, xtce_bytes_mut buf);
#define xtce_i128_to_str(v, buf, cap) \
	xtce_i128_to_str((v), XTCE_MUT0(buf, cap))

/** Parses an unsigned 128-bit integer in decimal, exactly: digits only,
 * with no sign, space or other character; called as (text, len, out).
 *
 * @param text  The text, `len` chars; it needn't be NUL-terminated.
 * @param out   Filled in with the integer.
 * @return      Whether it parsed, and if not why and where, leaving
 *              `out` alone. */
xtce_int_parse xtce_u128_from_str(xtce_bytes_ref text, xtce_u128* out);
#define xtce_u128_from_str(text, len, out) \
	xtce_u128_from_str(XTCE_REF0(text, len), (out))

/** Parses a signed 128-bit integer in decimal, exactly: digits, after a
 * '-' if negative, with no '+', space or other character; called as
 * (text, len, out).
 *
 * @param text  The text, `len` chars; it needn't be NUL-terminated.
 * @param out   Filled in with the integer.
 * @return      Whether it parsed, and if not why and where, leaving
 *              `out` alone. */
xtce_int_parse xtce_i128_from_str(xtce_bytes_ref text, xtce_i128* out);
#define xtce_i128_from_str(text, len, out) \
	xtce_i128_from_str(XTCE_REF0(text, len), (out))

/* --- errors ------------------------------------------------------------ */

/* Why a packet could not be decoded or encoded.  The kind names returned by
 * xtce_pk_error_kind() are the same in every runtime, except NoSpace, which
 * only the C runtime has (the output buffer is smaller than the packet). */
enum {
	/* No error. */
	XTCE_PK_OK = 0,
	/* The packet ends before a field does. */
	XTCE_PK_TRUNCATED,
	/*
	 * A field is placed before the start of the packet, or before the
	 * end of the fields before it.
	 */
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
	/* A calibrator isn't inverted for encoding: it can't be, or
	 * --resolve-open calibrator-inverse:reject refuses to (undefined
	 * 158). */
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
	/* The criteria of more than one derived container or meta-command
	 * hold, under --resolve-open derived-match:runtime-error.  Not 18,
	 * which is XTCE_DYN_PACKET_UNSET. */
	XTCE_PK_AMBIGUOUS = 19,
	/* The derived containers whose criteria hold, which --resolve-open
	 * dynamic-match:overlay lays over one another, disagree: in the bits
	 * they give where they overlap, or in the values of a parameter
	 * they both hold. */
	XTCE_PK_BAD_OVERLAY = 20,
	/* When encoding, a field has a value, but it is left out of the
	 * packet, as an include condition doesn't hold or another
	 * alternative was chosen, and the value would be lost
	 * (--resolve-open excluded-value:runtime-error). */
	XTCE_PK_EXCLUDED = 21,
	/* When decoding, a string holds no terminator within the bytes it
	 * is given, where one must end it (--resolve-open
	 * missing-terminator:runtime-error, or a fixed size its terminator
	 * always follows under string-size-includes:counted-apart). */
	XTCE_PK_UNTERMINATED = 22,
	/* When decoding, an include condition compares an argument
	 * decoding doesn't hold where the condition is, one whose entry
	 * comes after it in the command (--resolve-open
	 * forward-condition:given-value) or one no entry places
	 * (--resolve-open condition-unplaced-argument:argument-value): such
	 * a command can be built but not decoded. */
	XTCE_PK_UNDECODABLE = 23,
	/* A value can't be shown as text as its type's NumberFormat asks:
	 * under a reject reading of one of the --resolve-open settings of
	 * NumberFormat, under number-format-overflow:value-error, or at a
	 * point tcs-xtce doesn't support, such as a fraction in a base
	 * other than 10.  The error's detail says why. */
	XTCE_PK_UNFORMATTABLE = 24,
	/* An operation of a MathOperation that XTCE leaves undefined, such
	 * as / by 0, gives the value (--resolve-open
	 * undefined-arithmetic:runtime-error). */
	XTCE_PK_UNDEFINED = 25,
	/* An alarm monitor can't judge a value's ChangeAlarmRanges, whose
	 * change is a percentage of the earlier sample, as that sample is
	 * 0. */
	XTCE_PK_PERCENT_OF_ZERO = 26,
	/* When decoding a whole packet, the bytes given go on after the
	 * packet ends (--resolve-open trailing-data:runtime-error). */
	XTCE_PK_TRAILING = 27,
	/* A CRC that takes its data in little-endian words covers data
	 * that isn't a whole number of them (--resolve-open
	 * data-reflect-tail:reject): the error's bits and word say how
	 * long each is. */
	XTCE_PK_PART_WORD = 28,
	/* The document gives the field a transform algorithm only the other
	 * way: a FromBinaryTransformAlgorithm and no
	 * ToBinaryTransformAlgorithm to encode it, or the reverse to decode
	 * it. */
	XTCE_PK_ONE_WAY = 29,
	/* When decoding, the value the packet holds of a parameter whose
	 * ParameterProperties give dataSource constant, or of a member its
	 * initialValue gives, isn't what its current value, its
	 * initialValue, gives it (--resolve-open
	 * constant-changed:runtime-error, undefined 176): the error's field
	 * names the parameter or the member, such as "K.Hi", its detail is
	 * the canonical text of that value, and its found the start of the
	 * packet's. */
	XTCE_PK_CHANGED = 30,
	/* When encoding, an array argument whose size is known only when
	 * the command is sent has too few elements to hold the one an
	 * ArgumentAssignment gives a value (--resolve-open
	 * assignment-variable-element:refuse-if-short, undefined 175): the
	 * error's bits give the element's place, counted from 0, and its
	 * word the elements the array has. */
	XTCE_PK_SHORT_ARRAY = 31,
	/* When decoding or encoding, a condition reads a parameter from
	 * the current value table, which has no value of it yet
	 * (--resolve-open no-value-yet-decode:packet-error, undefined
	 * 129): the error's detail names the parameter. Only the run-time
	 * codec gives it. */
	XTCE_PK_NO_VALUE_YET = 32,
	/* When finding a stream's frames, its InvertAlgorithm reported
	 * that it can't say what a bit or level is once AutoInvert has
	 * inverted the stream: the error's field names the stream, its
	 * detail the algorithm, and its bits the bit or level it was
	 * given. */
	XTCE_PK_INVERT_FAILED = 33,
	/* When finding a stream's frames, its InvertAlgorithm answered a
	 * value that is neither 0 nor 1: the error's field names the
	 * stream, its detail the algorithm, its bits the bit or level it
	 * was given and its word the answer. */
	XTCE_PK_INVERT_ANSWER = 34,
	/* A custom algorithm in a criterion -- an include condition, a
	 * ValidityCondition, an alarm's context or condition -- reported that
	 * it can't say whether the criterion holds (its function returned
	 * false): the error's field names the algorithm. */
	XTCE_PK_CRITERION_FAILED = 35,
	/* A value's custom alarm algorithm reported that it can't give a
	 * level (its function returned false): the error's field names the
	 * value and its detail the algorithm. */
	XTCE_PK_ALARM_FAILED = 36,
	/* A value's custom alarm algorithm gave a level above 5, severe,
	 * which is no alarm level: the error's field names the value, its
	 * detail the algorithm and its bits the level it gave. */
	XTCE_PK_ALARM_LEVEL = 37,
	/* A checksum's custom algorithm reported that it can't compute the
	 * checksum (its function returned false): the error's field names the
	 * checksum field and its detail the algorithm. */
	XTCE_PK_CHECKSUM_FAILED = 38,
	/* A CustomStream's DecodingAlgorithm reported that it can't decode
	 * the bytes it was given (its function returned false), which stopped
	 * the stream: the error's field names the stream and its detail the
	 * algorithm. */
	XTCE_PK_DECODE_FAILED = 39,
	/* When finding a fixed frame stream's frames, the bytes would
	 * complete a frame whose sync pattern was found outside Lock, which
	 * --resolve-open frames-given:reject refuses: the error's field
	 * names the stream, its detail the state the pattern was found in
	 * (Search, Verify or Check), and its bits the bit of the stream the
	 * frame starts at. */
	XTCE_PK_FRAME_OUTSIDE_LOCK = 40,
	/* Binary data whose size another value gives in bits isn't whole
	 * bytes in the packet, and more of the packet follows it or measures
	 * it, which --resolve-open binary-span:reject refuses (incomplete 6):
	 * the error's field names what follows the data, or the data
	 * itself. */
	XTCE_PK_BINARY_SPAN = 41,
	/* When finding a variable frame stream's frames, the bytes complete
	 * a frame between flags longer than the largest container the
	 * stream holds, which --resolve-open frame-too-long:reject refuses
	 * (undefined 193): the error's field names the stream, and its bits
	 * the most bits a frame may have. */
	XTCE_PK_FRAME_TOO_LONG = 42,
};

/* The size of an xtce_pk_error's found: the most bytes of a value's
 * canonical text an error keeps (44), the "..." that marks a cut, and
 * the NUL after them. */
#define XTCE_PK_FOUND_SIZE 48

/* An error: what went wrong, and where. */
typedef struct xtce_pk_error {
	/* An XTCE_PK_* code. */
	int code;
	/* The field, container or stream involved, a string constant. */
	const char* field;
	/* The criterion of a Mismatch, why an Excluded's field is left
	 * out, the include condition an Undecodable can't test, why an
	 * Unformattable's value can't be shown, the operation an
	 * Undefined applies, the canonical text of the value a Changed's
	 * field must have, the parameter a NoValueYet's condition reads,
	 * the InvertAlgorithm of an InvertFailed or an InvertAnswer, the
	 * custom algorithm of an AlarmFailed, an AlarmLevel or a
	 * ChecksumFailed, the DecodingAlgorithm of a DecodeFailed, or the
	 * state a FrameOutsideLock's frame was found in, a string
	 * constant. */
	const char* detail;
	/* For XTCE_PK_PART_WORD, the bits of data the CRC covers; for
	 * XTCE_PK_SHORT_ARRAY, the place of the element assigned, counted
	 * from 0; for XTCE_PK_INVERT_FAILED and XTCE_PK_INVERT_ANSWER, the
	 * bit or level the InvertAlgorithm was given; for
	 * XTCE_PK_ALARM_LEVEL, the level the algorithm gave; for
	 * XTCE_PK_FRAME_OUTSIDE_LOCK, the bit of the stream the frame starts
	 * at; for XTCE_PK_FRAME_TOO_LONG, the most bits a frame may have; 0
	 * for the others. */
	size_t bits;
	/* For XTCE_PK_PART_WORD, the bits in each word the CRC takes its
	 * data in; for XTCE_PK_SHORT_ARRAY, the elements the array has; for
	 * XTCE_PK_INVERT_ANSWER, the InvertAlgorithm's answer; 0 for the
	 * others. */
	size_t word;
	/* For XTCE_PK_CHANGED, the start of the canonical text of the value
	 * the packet holds, "..." after it where it was cut, NUL-terminated;
	 * empty for the others. */
	uint8_t found[48];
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
 * @param detail  The criterion of a Mismatch, why an Excluded's field
 *                is left out, the include condition an Undecodable
 *                can't test, or the operation an Undefined applies, a
 *                string constant, or NULL.
 * @return        `code`. */
int xtce_pk_fail(xtce_pk_error* e, int code, const char* field,
		 const char* detail);

/* Returns from the enclosing function if `expr` reports an error. */
#define XTCE_PK_TRY(expr)                            \
	do {                                         \
		int xtce_pk_rc_ = (expr);            \
		if (xtce_pk_rc_) return xtce_pk_rc_; \
	} while (0)

/* Returns XTCE_PK_CRITERION_FAILED from the enclosing function, recording
 * it in `e` (an xtce_pk_error*, which may be NULL), when `failed` is not
 * NULL.  Generated code evaluates criteria with a `const char*`, NULL
 * at first, that the call of a custom algorithm whose function reports
 * that it can't say whether its criterion holds sets to the algorithm's
 * name, the first such only; this checks it once the criteria are
 * evaluated, so that the failure is an error, never a criterion that
 * silently doesn't hold.  No function reports such failures through
 * hidden state: the name is the caller's own variable. */
#define XTCE_PK_CRITERIA_TRY(failed, e)                                     \
	do {                                                                \
		if ((failed) != NULL)                                       \
			return xtce_pk_fail((e), XTCE_PK_CRITERION_FAILED,  \
					    (failed), NULL);                \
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

/* The most gaps a reader keeps waiting to be checked; one skipped over
 * when as many wait is checked at once. */
#define XTCE_PK_MAX_GAPS 8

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
	/* Where the reads since the last move began. */
	size_t mark;
	/* Gaps that moves skipped over, waiting to be checked once the
	 * packet is read (a later entry may fill them), as pairs of their
	 * first bit and the bit after their last; the first ngaps pairs are
	 * used. 16 is 2 * XTCE_PK_MAX_GAPS, written out so that
	 * tcsxtce-h-check can compare it with the library's. */
	size_t gaps[16];
	/* How many pairs of gaps are used. */
	size_t ngaps;
	/* The bit after the first binary data read under XTCE_PK_SPAN_REJECT
	 * whose size isn't whole bytes, or SIZE_MAX: reading past it fails
	 * with XTCE_PK_BINARY_SPAN (see xtce_pk_read_binary_span). */
	size_t open_span;
	/* Whether the reader has moved to a place found from the packet's
	 * end. */
	bool from_end;
} xtce_pk_reader;

/* How binary data whose size another value gives in bits, and which isn't
 * whole bytes in a packet, occupies the packet (incomplete 6,
 * --resolve-open binary-span), as xtce_pk_read_binary_span and
 * xtce_pk_write_binary_span take it. */
/* Only its bits: the next entry follows at once (exact-bits). */
#define XTCE_PK_SPAN_EXACT 0
/* The whole bytes that hold it: its bits, then the rest of its last byte,
 * bits no entry occupies (whole-bytes). */
#define XTCE_PK_SPAN_WHOLE 1
/* Only its bits, but anything after it, a container's size that covers
 * it, or a place from the packet's end fails with XTCE_PK_BINARY_SPAN
 * (reject). */
#define XTCE_PK_SPAN_REJECT 2
/* As XTCE_PK_SPAN_REJECT, for data that more of its own value follows, or
 * that is transformed: it fails at once. */
#define XTCE_PK_SPAN_REJECT_NOW 3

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
 * unused-bits:must-be-zero: padding, gaps that locations leave, and the bits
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

/** Moves to `back` bits before the end of the packet, which may be before
 * the position, so that bits already read are read again: for an entry
 * located from the end of a packet whose size varies, under the reading
 * that lets entries overlap.
 *
 * @param r     The reader.
 * @param back  How many bits before the end of the packet to move to.
 * @param f     The entry being located, for the error.
 * @return      0, XTCE_PK_BAD_POSITION if that is before the start of the
 *              packet, or XTCE_PK_UNUSED. */
int xtce_pk_read_seek_end_back(xtce_pk_reader* r, size_t back,
			       const char* f);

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
int xtce_pk_read_be(xtce_pk_reader* r, unsigned bits, const char* f,
		    uint64_t* out);

/** Reads an unsigned little-endian field of whole bytes at the current
 * position.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 8 to 64, a multiple of 8.
 * @param f     The field, for the error.
 * @param out   Filled in with the field's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_le(xtce_pk_reader* r, unsigned bits, const char* f,
		    uint64_t* out);

/** Reads an unsigned field as xtce_pk_read_be does, or as xtce_pk_read_le
 * does when `le`.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param le    Whether the field is little endian (whole bytes only).
 * @param f     The field, for the error.
 * @param out   Filled in with the field's value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_be_or_le(xtce_pk_reader* r, unsigned bits, bool le,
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

/** Reads a little-endian field as space_packet_parser reads one, for
 * --resolve-open partial-byte-order:padded-bytes-reversed: the field as a
 * big-endian bit string, then its bytes, padded to whole bytes, reversed.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the value, which may need more than `bits`
 *              bits.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_le_spp(xtce_pk_reader* r, unsigned bits, const char* f,
		     uint64_t* out);

/** Reads a little-endian field of up to 128 bits as space_packet_parser
 * reads one, as xtce_pk_read_le_spp does one of up to 64.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 128.
 * @param f     The field, for the error.
 * @param out   Filled in with the value; left alone on an error.
 * @return      0, XTCE_PK_TRUNCATED if the packet ends first, or
 *              XTCE_PK_BAD_SIZE for more than 128 bits. */
int xtce_pk_read_le_spp_wide(xtce_pk_reader* r, unsigned bits,
			     const char* f, xtce_u128* out);

/** Reverses the bytes of a value of `bits` bits, padded to whole bytes,
 * as space_packet_parser does to read a little-endian value.
 *
 * @param v     The value, in the low 8 * ceil(bits / 8) bits.
 * @param bits  Its size in bits, 1 to 64.
 * @return      The value with those bytes in the other order. */
uint64_t xtce_pk_swap_padded(uint64_t v, unsigned bits);

/** Reads a little-endian field as Yamcs lays one out, for
 * --match-implementation partial-byte-order:yamcs and --resolve-open
 * partial-byte-order:lsb-first-fill: bit i of the value is bit p + i of
 * the packet, counted from the least significant end of each byte.
 *
 * @param r     The reader.
 * @param bits  The field's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param out   Filled in with the value.
 * @return      0, or XTCE_PK_TRUNCATED if the packet ends first. */
int xtce_pk_read_le_yamcs(xtce_pk_reader* r, unsigned bits, const char* f,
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

/** Lays out binary data whose size another value gives in bits, just read
 * with xtce_pk_read_binary, as --resolve-open binary-span says
 * (incomplete 6) where that size isn't whole bytes: under
 * XTCE_PK_SPAN_EXACT the next entry follows at once; under
 * XTCE_PK_SPAN_WHOLE the rest of its last byte is skipped as bits no
 * entry occupies; under XTCE_PK_SPAN_REJECT reading past it, a
 * container's size that covers it, or a place from the packet's end fails
 * with XTCE_PK_BINARY_SPAN; under XTCE_PK_SPAN_REJECT_NOW it fails at
 * once.
 *
 * @param r     The reader.
 * @param bits  The data's size in bits.
 * @param mode  How it is laid out: one of the XTCE_PK_SPAN_ values.
 * @param f     The data's field, for the error.
 * @return      0; XTCE_PK_BINARY_SPAN; XTCE_PK_BAD_SIZE for data least
 *              significant bit first of more than a byte that isn't
 *              whole bytes; XTCE_PK_TRUNCATED; or XTCE_PK_UNUSED. */
int xtce_pk_read_binary_span(xtce_pk_reader* r, size_t bits, uint8_t mode,
			     const char* f);

/** Skips padding up to a position, as a container whose size varies ends.
 *
 * @param r    The reader.
 * @param end  The position, in bits from the packet's start.
 * @param f    The container, for the error.
 * @return     0; XTCE_PK_BAD_SIZE if the reader is already past `end`;
 *             XTCE_PK_TRUNCATED; or XTCE_PK_UNUSED. */
int xtce_pk_read_pad_to(xtce_pk_reader* r, size_t end, const char* f);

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
/* The forms of the four transforms above given first the `ctx` their
 * call was given, such as the inputs of their algorithm, which the
 * functions named *_ctx take. */
typedef size_t (*xtce_pk_binary_from_ctx_fn)(const void* ctx,
					     const uint8_t* in, size_t n,
					     size_t* consumed, uint8_t* out,
					     size_t cap);
typedef size_t (*xtce_pk_binary_to_ctx_fn)(const void* ctx,
					   const uint8_t* in, size_t n,
					   uint8_t* out, size_t cap);
typedef bool (*xtce_pk_time_from_ctx_fn)(const void* ctx, const uint8_t* in,
					 size_t n, size_t* consumed,
					 double* s);
typedef size_t (*xtce_pk_time_to_ctx_fn)(const void* ctx, double s,
					 uint8_t* out, size_t cap);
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
 * @return         0; XTCE_PK_ONE_WAY if `fn` is NULL;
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

/** Reads data that a transform decodes, as xtce_pk_read_binary_from does,
 * with a transform given `ctx` first.  Called as (r, fn, ctx, has_raw,
 * raw, out, cap, f, len).
 *
 * @param r        The reader.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param ctx      What `fn` is given first, such as the inputs of its
 *                 algorithm; used only during the call.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      The encoded size in bytes when `has_raw`.
 * @param out      Where the transform puts the bytes it makes.
 * @param f        The field, for the error.
 * @param len      Filled in with how many bytes the transform made.
 * @return         As xtce_pk_read_binary_from. */
int xtce_pk_read_binary_from_ctx(xtce_pk_reader* r,
				 xtce_pk_binary_from_ctx_fn fn,
				 const void* ctx, bool has_raw, size_t raw,
				 xtce_bytes_mut out, const char* f,
				 size_t* len);
#define xtce_pk_read_binary_from_ctx(r, fn, ctx, has_raw, raw, out, cap, f, \
				     len)                                  \
	xtce_pk_read_binary_from_ctx((r), (fn), (ctx), (has_raw), (raw),   \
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
 * @return         0; XTCE_PK_ONE_WAY if `fn` is NULL;
 *                 XTCE_PK_INVALID_VALUE if the transform can't decode the
 *                 data; or an error from xtce_pk_read_offer or
 *                 xtce_pk_read_took. */
int xtce_pk_read_time_from(xtce_pk_reader* r, xtce_pk_time_from_fn fn,
			   bool has_raw, size_t raw, const char* f,
			   double* s);

/** Reads a time that a transform decodes, as xtce_pk_read_time_from does,
 * with a transform given `ctx` first.
 *
 * @param r        The reader.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param ctx      What `fn` is given first, such as the inputs of its
 *                 algorithm; used only during the call.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      The encoded size in bytes when `has_raw`.
 * @param f        The field, for the error.
 * @param s        Filled in with the time, in seconds.
 * @return         As xtce_pk_read_time_from. */
int xtce_pk_read_time_from_ctx(xtce_pk_reader* r, xtce_pk_time_from_ctx_fn fn,
			       const void* ctx, bool has_raw, size_t raw,
			       const char* f, double* s);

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

/** Gives the bytes of the packet read so far, as
 * xtce_pk_read_used_checked does, for a packet whose last byte, where it
 * isn't whole, holds a value read by xtce_pk_read_le_yamcs, which fills
 * each byte from its least significant bit: the bits after the last entry
 * in that byte are then its most significant ones, and they are the ones
 * checked, when asked to, are zero.
 *
 * @param r     The reader.
 * @param f     The packet, for the error.
 * @param used  Filled in with the bytes.
 * @return      0, or XTCE_PK_UNUSED if one of those bits is not zero. */
int xtce_pk_read_used_checked_fill(xtce_pk_reader* r, const char* f,
				   size_t* used);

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
 * @param bits  The tag's size in bits, at least 1; bits above the 64
 *              that hold the value must be zero.
 * @param f     The string, for the error.
 * @param out   Filled in with the tag's value.
 * @return      0, XTCE_PK_TRUNCATED if the packet ends first, or
 *              XTCE_PK_TOO_LONG if the bits above 64 aren't zero. */
int xtce_pk_read_tag(xtce_pk_reader* r, unsigned bits, const char* f,
		     uint64_t* out);

/** Counts the bytes from the current position to the end of the packet,
 * for binary data that takes the rest of it (the Yamcs reading of a
 * SizeInBits of -1, --resolve-open negative-size:rest-of-packet).
 *
 * @param r    The reader.
 * @param max  The most bytes the field holds.
 * @param f    The field, for the error.
 * @param out  Filled in with the field's size in bytes.
 * @return     0, or XTCE_PK_BAD_SIZE unless the bits left are whole
 *             bytes, at most `max` of them. */
int xtce_pk_read_rest(xtce_pk_reader* r, size_t max, const char* f,
		      size_t* out);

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

/** Reads a binary value of any number of bits, right-aligned: its first
 * byte has zeros above the bits that don't make a whole byte; called as
 * (r, bits, f, out).
 *
 * @param r     The reader.
 * @param bits  The value's size in bits.
 * @param f     The field, for the error.
 * @param out   Filled in with the value; (bits + 7) / 8 bytes.
 * @return      0, XTCE_PK_TRUNCATED if the packet ends first, or
 *              XTCE_PK_TOO_LONG if out isn't (bits + 7) / 8 bytes. */
int xtce_pk_read_binary(xtce_pk_reader* r, size_t bits, const char* f,
			xtce_bytes_mut out);
#define xtce_pk_read_binary(r, bits, f, out) \
	xtce_pk_read_binary((r), (bits), (f), \
			    XTCE_MUT0((out), ((bits) + 7) / 8))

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
	/* The bit after the first binary data written under
	 * XTCE_PK_SPAN_REJECT whose size isn't whole bytes, or SIZE_MAX:
	 * writing past it fails with XTCE_PK_BINARY_SPAN (see
	 * xtce_pk_write_binary_span). */
	size_t open_span;
	/* Whether the writer has moved to a place found from the packet's
	 * end. */
	bool from_end;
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
 * @param bits  The bits of the field: past 64, `v` with zeros above it, for
 *              a packet length or checksum field of more than 64 bits.
 * @param v     The value, in its low `bits` bits; higher bits are ignored.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_be(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes an unsigned little-endian field of whole bytes at the current
 * position, extending the packet (zero filled) to cover it.
 *
 * @param w     The writer.
 * @param bits  The bits of the field: past 64, `v` with zeros above it.
 * @param v     The value, in its low `bits` bits; higher bits are ignored.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_le(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes a little-endian field as Yamcs lays one out, as
 * xtce_pk_read_le_yamcs reads it.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value; only its low `bits` bits are written.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_le_yamcs(xtce_pk_writer* w, unsigned bits, uint64_t v);

/** Writes a little-endian field as space_packet_parser would read it, as
 * xtce_pk_read_le_spp reads it: the inverse of its reading, where there is
 * one.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 64.
 * @param v     The value.
 * @param f     The field, for the error.
 * @return      0; XTCE_PK_OUT_OF_RANGE if no `bits` bits read as `v`; or
 *              XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_le_spp(xtce_pk_writer* w, unsigned bits, uint64_t v,
			 const char* f);

/** Writes a little-endian field of up to 128 bits as space_packet_parser
 * would read it, as xtce_pk_write_le_spp writes one of up to 64.
 *
 * @param w     The writer.
 * @param bits  The field's size in bits, 1 to 128.
 * @param v     The value.
 * @param f     The field, for the error.
 * @return      0; XTCE_PK_OUT_OF_RANGE if no `bits` bits read as `v`;
 *              XTCE_PK_NO_SPACE when the buffer can't hold it; or
 *              XTCE_PK_BAD_SIZE for more than 128 bits. */
int xtce_pk_write_le_spp_wide(xtce_pk_writer* w, unsigned bits,
			      xtce_u128 v, const char* f);

/** Writes the low `bits` bits of `v` as xtce_pk_write_be does, or as
 * xtce_pk_write_le does when `le`.
 *
 * @param w     The writer.
 * @param bits  The bits of the field: past 64, `v` with zeros above it, for
 *              a packet length or checksum field of more than 64 bits.
 * @param le    Whether the field is little endian.
 * @param v     The value.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold it. */
int xtce_pk_write_be_or_le(xtce_pk_writer* w, unsigned bits, bool le,
			  uint64_t v);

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
 * @param bits  The tag's size in bits, at least 1; bits above 64 are
 *              written as zeros.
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

/** Writes a binary value of any number of bits, held right-aligned as
 * xtce_pk_read_binary reads it; called as (w, data, n, bits, f).
 *
 * @param w     The writer.
 * @param data  The value, in (bits + 7) / 8 bytes.
 * @param bits  The value's size in bits.
 * @param f     The field, for the error.
 * @return      0, XTCE_PK_TOO_LONG if data is longer than the field's
 *              bytes, XTCE_PK_OUT_OF_RANGE if it is shorter or has a bit
 *              set above the field's bits, or XTCE_PK_NO_SPACE. */
int xtce_pk_write_binary(xtce_pk_writer* w, xtce_bytes_ref data,
			 size_t bits, const char* f);
#define xtce_pk_write_binary(w, data, n, bits, f) \
	xtce_pk_write_binary((w), XTCE_REF0((data), (n)), (bits), (f))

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
 * @return         0; XTCE_PK_ONE_WAY if `fn` is NULL;
 *                 XTCE_PK_NO_SPACE if the buffer lacks `cap` bytes more;
 *                 XTCE_PK_INVALID_VALUE if the transform can't encode the
 *                 bytes; XTCE_PK_TOO_LONG if it makes more than `cap`; or
 *                 XTCE_PK_BAD_SIZE if it makes other than `raw` bytes when
 *                 `has_raw`. */
int xtce_pk_write_transform(xtce_pk_writer* w, size_t start,
			    xtce_pk_binary_to_fn fn, bool has_raw, size_t raw,
			    size_t cap, const char* f);

/** Replaces the bytes written from bit `start` with what a transform
 * makes of them, as xtce_pk_write_transform does, with a transform given
 * `ctx` first.
 *
 * @param w        The writer.
 * @param start    The bit the bytes to transform start at.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param ctx      What `fn` is given first, such as the inputs of its
 *                 algorithm; used only during the call.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         As xtce_pk_write_transform. */
int xtce_pk_write_transform_ctx(xtce_pk_writer* w, size_t start,
				xtce_pk_binary_to_ctx_fn fn, const void* ctx,
				bool has_raw, size_t raw, size_t cap,
				const char* f);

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

/** Writes what a transform makes of some bytes, as xtce_pk_write_binary_to
 * does, with a transform given `ctx` first; called as (w, fn, ctx, data,
 * n, has_raw, raw, cap, f).
 *
 * @param w        The writer.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param ctx      What `fn` is given first, such as the inputs of its
 *                 algorithm; used only during the call.
 * @param data     The bytes to transform.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         As xtce_pk_write_binary_to. */
int xtce_pk_write_binary_to_ctx(xtce_pk_writer* w, xtce_pk_binary_to_ctx_fn fn,
				const void* ctx, xtce_bytes_ref data,
				bool has_raw, size_t raw, size_t cap,
				const char* f);
#define xtce_pk_write_binary_to_ctx(w, fn, ctx, data, n, has_raw, raw, cap, \
				    f)                                     \
	xtce_pk_write_binary_to_ctx((w), (fn), (ctx),                      \
				    XTCE_REF0((data), (n)), (has_raw),     \
				    (raw), (cap), (f))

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
 * @return         0; XTCE_PK_ONE_WAY if `fn` is NULL;
 *                 XTCE_PK_BAD_POSITION if the position is not on a byte
 *                 boundary; XTCE_PK_NO_SPACE if the buffer lacks `cap`
 *                 bytes there; XTCE_PK_INVALID_VALUE if the transform
 *                 can't encode the time; XTCE_PK_TOO_LONG if it makes more
 *                 than `cap` bytes; or XTCE_PK_BAD_SIZE if it makes other
 *                 than `raw` when `has_raw`. */
int xtce_pk_write_time_to(xtce_pk_writer* w, xtce_pk_time_to_fn fn, double s,
			  bool has_raw, size_t raw, size_t cap,
			  const char* f);

/** Writes what a transform makes of a time, as xtce_pk_write_time_to does,
 * with a transform given `ctx` first.
 *
 * @param w        The writer.
 * @param fn       The transform, or NULL when the document gives only the
 *                 other direction.
 * @param ctx      What `fn` is given first, such as the inputs of its
 *                 algorithm; used only during the call.
 * @param s        The time, in seconds.
 * @param has_raw  Whether `raw` gives the encoded size.
 * @param raw      How many bytes the transform must make when `has_raw`.
 * @param cap      The most bytes the transform may make.
 * @param f        The field, for the error.
 * @return         As xtce_pk_write_time_to. */
int xtce_pk_write_time_to_ctx(xtce_pk_writer* w, xtce_pk_time_to_ctx_fn fn,
			      const void* ctx, double s, bool has_raw,
			      size_t raw, size_t cap, const char* f);

/** Writes zero bits, overwriting whatever a seek left there.
 *
 * @param w     The writer.
 * @param bits  How many zero bits to write.
 * @return      0, or XTCE_PK_NO_SPACE when the buffer can't hold them. */
int xtce_pk_write_zeros(xtce_pk_writer* w, size_t bits);

/** Lays out binary data whose size another value gives in bits, just
 * written with xtce_pk_write_binary, as --resolve-open binary-span says
 * (incomplete 6) where that size isn't whole bytes, as
 * xtce_pk_read_binary_span reads it: under XTCE_PK_SPAN_WHOLE the rest of
 * its last byte is written as zeros.
 *
 * @param w     The writer.
 * @param bits  The data's size in bits.
 * @param mode  How it is laid out: one of the XTCE_PK_SPAN_ values.
 * @param f     The data's field, for the error.
 * @return      0; XTCE_PK_BINARY_SPAN; XTCE_PK_BAD_SIZE as
 *              xtce_pk_read_binary_span gives it; or XTCE_PK_NO_SPACE. */
int xtce_pk_write_binary_span(xtce_pk_writer* w, size_t bits, uint8_t mode,
			      const char* f);

/** Writes zero bits up to a position, as a container whose size varies
 * ends.
 *
 * @param w    The writer.
 * @param end  The position, in bits from the packet's start.
 * @param f    The container, for the error.
 * @return     0; XTCE_PK_BAD_SIZE if the writer is already past `end`; or
 *             XTCE_PK_NO_SPACE. */
int xtce_pk_write_zeros_to(xtce_pk_writer* w, size_t end, const char* f);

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

/** Starts laying a container over the containers laid from `start` so
 * far, which reach `far`, under --resolve-open dynamic-match:overlay:
 * saves their bits in `saved`, makes them zeros, and moves to `start`.
 * Called as (w, start, far, saved, cap, f).
 *
 * @param w      The writer.
 * @param start  Where the containers start, in bits.
 * @param far    Where the furthest laid so far ends, in bits; `start`
 *               when none is.
 * @param saved  Gets the bits: at least the packet's largest size.
 * @param f      The container the others derive from, for the error.
 * @return       0, or XTCE_PK_NO_SPACE if `saved` or the buffer can't
 *               hold them. */
int xtce_pk_write_overlay_open(xtce_pk_writer* w, size_t start, size_t far,
			       xtce_bytes_mut saved, const char* f);
#define xtce_pk_write_overlay_open(w, start, far, saved, cap, f)       \
	xtce_pk_write_overlay_open((w), (start), (far),                \
				   XTCE_MUT0((saved), (cap)), (f))

/** Ends laying a container that xtce_pk_write_overlay_open began: checks
 * that its bits are those saved wherever the containers laid before it
 * reached, and puts back the saved bits past its end.  Called as (w,
 * start, far, saved, cap, f).
 *
 * @param w      The writer.
 * @param start  Where the containers start, in bits.
 * @param far    Where the furthest laid before it ends, as given to
 *               xtce_pk_write_overlay_open; filled in with where the
 *               furthest laid so far ends.
 * @param saved  What xtce_pk_write_overlay_open saved.
 * @param f      The container the others derive from, for the error.
 * @return       0, XTCE_PK_BAD_OVERLAY if the containers' bits disagree
 *               where they overlap, or XTCE_PK_NO_SPACE. */
int xtce_pk_write_overlay_close(xtce_pk_writer* w, size_t start,
				size_t* far, xtce_bytes_ref saved,
				const char* f);
#define xtce_pk_write_overlay_close(w, start, far, saved, cap, f)      \
	xtce_pk_write_overlay_close((w), (start), (far),               \
				    XTCE_REF0((saved), (cap)), (f))

/* --- error detection --------------------------------------------------- */

/* XTCE ErrorDetectCorrect algorithms; the manual describes each. */
enum {
	/* A cyclic redundancy check. */
	XTCE_PK_CRC = 0,
	/* Bytes summed, modulo 2^bits. */
	XTCE_PK_SUM,
	/* The BSD sum checksum (checksum-unix-sum:bsd). */
	XTCE_PK_UNIX_SUM,
	/* Fletcher's checksum of `bits` bits, B above A
	 * (checksum-fletcher:b-first). */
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
	/* RFC 1071's ones' complement sum of `bits`-bit words, complemented
	 * (checksum-sum:ones-complement). */
	XTCE_PK_SUM_ONES,
	/* The System V sum checksum (checksum-unix-sum:sysv). */
	XTCE_PK_UNIX_SUM_SYSV,
	/* RFC 1146's Fletcher checksum of `bits` bits, A first
	 * (checksum-fletcher:a-first). */
	XTCE_PK_FLETCHER_A_FIRST,
	/* Fletcher's checksum of `bits` bits, B above A, of little-endian
	 * 16-bit words (checksum-fletcher:b-first-little-endian). */
	XTCE_PK_FLETCHER_LE,
};

/* How a CRC's data is cut into little-endian words, its data_word
 * (--resolve-open data-reflect:little-endian and data-reflect-word). */
enum {
	/* Its bytes taken in the order they come. */
	XTCE_PK_DATA_IN_ORDER = 0,
	/* Words of the CRC's width (data-reflect-word:crc-width). */
	XTCE_PK_DATA_CRC_WIDTH,
	/* One word, all the CRC covers (data-reflect-word:whole-data). */
	XTCE_PK_DATA_WHOLE_DATA,
};

/* What a CRC does with bits left over from its little-endian words, its
 * data_tail (--resolve-open data-reflect-tail). */
enum {
	/* Refused: XTCE_PK_BAD_SIZE (reject). */
	XTCE_PK_TAIL_REJECT = 0,
	/* Zeros put before them to fill a word (pad-front). */
	XTCE_PK_TAIL_PAD_FRONT,
	/* Zeros put after them to fill a word (pad-back). */
	XTCE_PK_TAIL_PAD_BACK,
	/* Taken in the order they come (leave). */
	XTCE_PK_TAIL_LEAVE,
};

/* A custom checksum: stores the value of the bits from `start` to `end`
 * of the packet at `data` in `*out` and returns true, or returns false if
 * it can't compute it, which fails the packet with
 * XTCE_PK_CHECKSUM_FAILED. */
typedef bool (*xtce_pk_checksum_fn)(const uint8_t* data, size_t start,
				    size_t end, uint64_t* out);
/* A custom checksum, as xtce_pk_checksum_fn, given first the `ctx` its
 * call was given, such as the inputs of its algorithm. */
typedef bool (*xtce_pk_checksum_ctx_fn)(const void* ctx, const uint8_t* data,
					size_t start, size_t end,
					uint64_t* out);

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
	/* Whether the CRC swaps the bytes of its remainder, after
	 * reflect_remainder's reflection if both are set; last, so that an
	 * initializer written before it was added leaves it false. */
	bool swap_remainder;
	/* How the CRC's data is cut into little-endian words, an
	 * XTCE_PK_DATA_* (--resolve-open data-reflect-word);
	 * XTCE_PK_DATA_IN_ORDER, 0, leaves its bytes in the order they
	 * come, as an initializer written before it was added does. */
	int data_word;
	/* What the CRC does with bits left over from its little-endian
	 * words, an XTCE_PK_TAIL_* (--resolve-open data-reflect-tail);
	 * unused with XTCE_PK_DATA_IN_ORDER. */
	int data_tail;
	/* The name of the custom algorithm `custom` computes, which an
	 * XTCE_PK_CHECKSUM_FAILED error gives as its detail, or NULL; last,
	 * so that an initializer written before it was added leaves it
	 * NULL. */
	const char* custom_name;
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
 *               digit is not a decimal digit; XTCE_PK_NO_ALGORITHM if
 *               XTCE_PK_CUSTOM has no function or `s->kind` is no kind
 *               this runtime has; or XTCE_PK_CHECKSUM_FAILED, naming
 *               `s->custom_name`, if the custom function returns
 *               false. */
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

/** Computes the checksum `spec` of the bits from `start` to `end` of the
 * packet read, less the `skip_bits` bits from `skip`, such as those of
 * the checksum's own field (`--resolve-open check-span:exclude-field`).
 *
 * @param r          The reader.
 * @param spec       The algorithm and its parameters; not XTCE_PK_CUSTOM.
 * @param start      The first bit the checksum covers.
 * @param end        The bit past the last it covers.
 * @param skip       The first bit left out.
 * @param skip_bits  How many bits are left out.
 * @param f          The checksum field, for the error.
 * @param out        Filled in with the checksum.
 * @return           0, or an error from xtce_pk_checksum;
 *                   XTCE_PK_NO_ALGORITHM for XTCE_PK_CUSTOM with bits
 *                   left out. */
int xtce_pk_read_checksum_skip(xtce_pk_reader* r,
			       const xtce_pk_checksum_spec* spec,
			       size_t start, size_t end, size_t skip,
			       size_t skip_bits, const char* f,
			       uint64_t* out);

/** Computes a custom checksum given `ctx` of the bits from `start` to
 * `end` of the packet read, as xtce_pk_read_checksum does one of kind
 * XTCE_PK_CUSTOM.
 *
 * @param r      The reader.
 * @param fn     The checksum, or NULL when the application hasn't set it.
 * @param ctx    What `fn` is given first, such as the inputs of its
 *               algorithm; used only during the call.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param f      The checksum field, for the error.
 * @param alg    The custom algorithm, for the error.
 * @param out    Filled in with the checksum.
 * @return       0, XTCE_PK_NO_ALGORITHM when `fn` is NULL, or
 *               XTCE_PK_CHECKSUM_FAILED, naming `f` and `alg`, when it
 *               returns false. */
int xtce_pk_read_checksum_ctx(xtce_pk_reader* r, xtce_pk_checksum_ctx_fn fn,
			      const void* ctx, size_t start, size_t end,
			      const char* f, const char* alg, uint64_t* out);

/** Reads back a field of at most 64 bits already written, such as a
 * checksum field xtce_pk_patch_checksum has filled in, for criteria that
 * read it (--resolve-open check-criteria:computed).
 *
 * @param w     The writer.
 * @param at    The field's position in bits.
 * @param bits  Its size in bits, 1 to 64.
 * @param le    Whether it is little endian, in whole bytes.
 * @return      Its value; bits past what is written read as zero. */
uint64_t xtce_pk_write_read_back(xtce_pk_writer* w, size_t at, unsigned bits,
				 bool le);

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
 *               xtce_pk_write_be_or_le. */
int xtce_pk_patch_checksum(xtce_pk_writer* w,
			   const xtce_pk_checksum_spec* spec, size_t start,
			   size_t end, size_t at, unsigned bits, bool le,
			   const char* f);

/** Fills in a checksum field: the checksum of the bits from `start` to
 * `end` less the `skip_bits` bits from `skip`, such as those of the field
 * itself (`--resolve-open check-span:exclude-field`), its low `bits`
 * bits.  The position is kept.
 *
 * @param w          The writer.
 * @param spec       The algorithm and its parameters; not XTCE_PK_CUSTOM.
 * @param start      The first bit the checksum covers.
 * @param end        The bit past the last it covers.
 * @param skip       The first bit left out.
 * @param skip_bits  How many bits are left out.
 * @param at         The bit the checksum field starts at.
 * @param bits       The checksum field's size in bits.
 * @param le         Whether the checksum field is little endian.
 * @param f          The checksum field, for the error.
 * @return           0, or an error from xtce_pk_checksum or
 *                   xtce_pk_write_be_or_le; XTCE_PK_NO_ALGORITHM for
 *                   XTCE_PK_CUSTOM with bits left out. */
int xtce_pk_patch_checksum_skip(xtce_pk_writer* w,
				const xtce_pk_checksum_spec* spec,
				size_t start, size_t end, size_t skip,
				size_t skip_bits, size_t at, unsigned bits,
				bool le, const char* f);

/** Fills in a checksum field with a custom checksum given `ctx`, as
 * xtce_pk_patch_checksum does one of kind XTCE_PK_CUSTOM.  The position
 * is kept.
 *
 * @param w      The writer.
 * @param fn     The checksum, or NULL when the application hasn't set it.
 * @param ctx    What `fn` is given first, such as the inputs of its
 *               algorithm; used only during the call.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param at     The bit the checksum field starts at.
 * @param bits   The checksum field's size in bits.
 * @param le     Whether the checksum field is little endian.
 * @param f      The checksum field, for the error.
 * @param alg    The custom algorithm, for the error.
 * @return       0, XTCE_PK_NO_ALGORITHM when `fn` is NULL,
 *               XTCE_PK_CHECKSUM_FAILED, naming `f` and `alg`, when it
 *               returns false, or an error from xtce_pk_write_be_or_le. */
int xtce_pk_patch_checksum_ctx(xtce_pk_writer* w, xtce_pk_checksum_ctx_fn fn,
			       const void* ctx, size_t start, size_t end,
			       size_t at, unsigned bits, bool le,
			       const char* f, const char* alg);


/** Fills in one segment of a checksum field split into segments: its
 * bits of the field's encoding, the low `total` bits of the checksum of
 * the bits from `start` to `end`.  The position is kept.
 *
 * @param w      The writer.
 * @param spec   The algorithm and its parameters.
 * @param start  The first bit the checksum covers.
 * @param end    The bit past the last it covers.
 * @param at     The bit the segment starts at.
 * @param bits   The segment's size in bits.
 * @param shift  How far above the end of the field's encoding its bits
 *               lie.
 * @param total  The checksum field's size in bits, 1 to 64.
 * @param le     Whether the checksum field is little endian.
 * @param f      The checksum field, for the error.
 * @return       0, or an error from xtce_pk_checksum or
 *               xtce_pk_write_be. */
int xtce_pk_patch_checksum_part(xtce_pk_writer* w,
				const xtce_pk_checksum_spec* spec,
				size_t start, size_t end, size_t at,
				unsigned bits, unsigned shift, unsigned total,
				bool le, const char* f);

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
 *               after the packet; or XTCE_PK_ONE_WAY,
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

/* --- numbers held as text --------------------------------------------- */

/* An integer or float type held as text, under --resolve-open
 * number-text:decimal-text: the text is in the lexical form of XML Schema 1.0's
 * xs:integer or xs:double, all of it, and is written in that type's
 * canonical form.  Text and buffers are passed as (pointer, length). */

/* Bytes that always hold a number's text and its NUL. */
#define XTCE_PK_NUMBER_TEXT_MAX 48

/** Reads a signed integer type's value held as text, in the lexical form
 * of xs:integer.  Called as (s, n, bits, f, err, out).
 *
 * @param text  The text, all of it the number.
 * @param bits  The type's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value.
 * @return      0, XTCE_PK_INVALID_VALUE if the text isn't of that form,
 *              or XTCE_PK_OUT_OF_RANGE if the type can't hold its value. */
int xtce_pk_int_from_text(xtce_bytes_ref text, unsigned bits, const char* f,
			  xtce_pk_error* err, int64_t* out);
#define xtce_pk_int_from_text(s, n, bits, f, err, out) \
	xtce_pk_int_from_text(XTCE_REF((s), (n)), (bits), (f), (err), (out))

/** Reads an unsigned integer type's value held as text, as
 * xtce_pk_int_from_text reads a signed one's.  Called as (s, n, bits, f,
 * err, out).
 *
 * @param text  The text, all of it the number.
 * @param bits  The type's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value.
 * @return      0, XTCE_PK_INVALID_VALUE if the text isn't of that form,
 *              or XTCE_PK_OUT_OF_RANGE if the type can't hold its value. */
int xtce_pk_uint_from_text(xtce_bytes_ref text, unsigned bits,
			   const char* f, xtce_pk_error* err, uint64_t* out);
#define xtce_pk_uint_from_text(s, n, bits, f, err, out) \
	xtce_pk_uint_from_text(XTCE_REF((s), (n)), (bits), (f), (err), (out))

/** Reads a float type's value held as text, in the lexical form of
 * xs:double.  Called as (s, n, f, err, out).
 *
 * @param text  The text, all of it the number.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value.
 * @return      0, XTCE_PK_INVALID_VALUE if the text isn't of that form,
 *              or XTCE_PK_OUT_OF_RANGE if it is a finite number too large
 *              for a double. */
int xtce_pk_float_from_text(xtce_bytes_ref text, const char* f,
			    xtce_pk_error* err, double* out);
#define xtce_pk_float_from_text(s, n, f, err, out) \
	xtce_pk_float_from_text(XTCE_REF((s), (n)), (f), (err), (out))

/** Writes a signed integer type's value as text, in the canonical form of
 * xs:integer, NUL-terminated.  Called as (v, bits, f, err, buf, cap, len).
 *
 * @param v     The value.
 * @param bits  The type's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars; XTCE_PK_NUMBER_TEXT_MAX
 *              are always enough.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the type can't hold `v`. */
int xtce_pk_int_to_text(int64_t v, unsigned bits, const char* f,
			xtce_pk_error* err, xtce_bytes_mut buf, size_t* len);
#define xtce_pk_int_to_text(v, bits, f, err, buf, cap, len)              \
	xtce_pk_int_to_text((v), (bits), (f), (err), XTCE_MUT((buf), (cap)), \
			    (len))

/** Writes an unsigned integer type's value as text, as
 * xtce_pk_int_to_text writes a signed one's.  Called as (v, bits, f, err,
 * buf, cap, len).
 *
 * @param v     The value.
 * @param bits  The type's size in bits, 1 to 64.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars; XTCE_PK_NUMBER_TEXT_MAX
 *              are always enough.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the type can't hold `v`. */
int xtce_pk_uint_to_text(uint64_t v, unsigned bits, const char* f,
			 xtce_pk_error* err, xtce_bytes_mut buf, size_t* len);
#define xtce_pk_uint_to_text(v, bits, f, err, buf, cap, len)              \
	xtce_pk_uint_to_text((v), (bits), (f), (err), XTCE_MUT((buf), (cap)), \
			     (len))

/** Writes a float type's value as text, in the canonical form of
 * xs:double, NUL-terminated.  Called as (x, buf, cap).
 *
 * @param x    The value.
 * @param buf  Where the text goes, `cap` chars; XTCE_PK_NUMBER_TEXT_MAX
 *             are always enough.
 * @return     The text's length without the NUL. */
size_t xtce_pk_float_to_text(double x, xtce_bytes_mut buf);
#define xtce_pk_float_to_text(x, buf, cap) \
	xtce_pk_float_to_text((x), XTCE_MUT((buf), (cap)))

/* numberBase: XTCE's RadixType, in the schema's order. */
#define XTCE_PK_RADIX_DECIMAL 0
#define XTCE_PK_RADIX_HEXADECIMAL 1
#define XTCE_PK_RADIX_OCTAL 2
#define XTCE_PK_RADIX_BINARY 3

/* notation: XTCE's FloatingPointNotationType. */
#define XTCE_PK_NOTATION_NORMAL 0
#define XTCE_PK_NOTATION_SCIENTIFIC 1
#define XTCE_PK_NOTATION_ENGINEERING 2

/* The readings of the --resolve-open settings of NumberFormat:
 * number-format-rounding (REJECT, HALF_EVEN, HALF_UP, TRUNCATE),
 * number-format-negative (REJECT, SIGN_MAGNITUDE, TWOS_COMPLEMENT),
 * number-format-symbols (REJECT, PERIOD_COMMA_LOWER),
 * number-format-exponent (REJECT, E_NOTATION), number-format-unbounded
 * (REJECT, SHORTEST), number-format-zero (REJECT, BY_SIGN),
 * number-format-overflow (REJECT, VALUE_ERROR, ALL_DIGITS),
 * number-format-no-integer (REJECT, BARE_FRACTION) and
 * number-format-twos-affixes (REJECT, DIGITS_ONLY). */
#define XTCE_PK_FORMAT_REJECT 0
#define XTCE_PK_FORMAT_HALF_EVEN 1
#define XTCE_PK_FORMAT_HALF_UP 2
#define XTCE_PK_FORMAT_TRUNCATE 3
#define XTCE_PK_FORMAT_SIGN_MAGNITUDE 1
#define XTCE_PK_FORMAT_TWOS_COMPLEMENT 2
#define XTCE_PK_FORMAT_PERIOD_COMMA_LOWER 1
#define XTCE_PK_FORMAT_E_NOTATION 1
#define XTCE_PK_FORMAT_SHORTEST 1
#define XTCE_PK_FORMAT_BY_SIGN 1
#define XTCE_PK_FORMAT_VALUE_ERROR 1
#define XTCE_PK_FORMAT_ALL_DIGITS 2
#define XTCE_PK_FORMAT_BARE_FRACTION 1
#define XTCE_PK_FORMAT_DIGITS_ONLY 1

/* A maximumFractionDigits or maximumIntegerDigits the document leaves
 * out: no upper bound. */
#define XTCE_PK_NO_MAXIMUM UINT64_MAX

/* How a value is shown as text: an XTCE NumberFormat, with the readings
 * of what XTCE leaves open about it.  Generated code gives one for each
 * type whose ToString has one.  It may be read from several threads at
 * once. */
typedef struct xtce_pk_number_format {
	/* numberBase, an XTCE_PK_RADIX_*. */
	int number_base;
	/* minimumFractionDigits. */
	uint64_t minimum_fraction_digits;
	/* maximumFractionDigits, or XTCE_PK_NO_MAXIMUM. */
	uint64_t maximum_fraction_digits;
	/* minimumIntegerDigits. */
	uint64_t minimum_integer_digits;
	/* maximumIntegerDigits, or XTCE_PK_NO_MAXIMUM. */
	uint64_t maximum_integer_digits;
	/* negativeSuffix, a UTF-8 string, or NULL for none. */
	const char* negative_suffix;
	/* positiveSuffix, a UTF-8 string, or NULL for none. */
	const char* positive_suffix;
	/* negativePrefix, a UTF-8 string, or NULL for none. */
	const char* negative_prefix;
	/* positivePrefix, a UTF-8 string, or NULL for none. */
	const char* positive_prefix;
	/* showThousandsGrouping. */
	bool show_thousands_grouping;
	/* notation, an XTCE_PK_NOTATION_*. */
	int notation;
	/* number-format-rounding: an XTCE_PK_FORMAT_* reading of it. */
	int rounding;
	/* number-format-negative: an XTCE_PK_FORMAT_* reading of it. */
	int negative;
	/* number-format-symbols: an XTCE_PK_FORMAT_* reading of it. */
	int symbols;
	/* number-format-exponent: an XTCE_PK_FORMAT_* reading of it. */
	int exponent;
	/* number-format-unbounded: an XTCE_PK_FORMAT_* reading of it. */
	int unbounded;
	/* number-format-zero: an XTCE_PK_FORMAT_* reading of it. */
	int zero;
	/* number-format-overflow: an XTCE_PK_FORMAT_* reading of it. */
	int overflow;
	/* number-format-no-integer: an XTCE_PK_FORMAT_* reading of it. */
	int no_integer;
	/* number-format-twos-affixes: an XTCE_PK_FORMAT_* reading of it. */
	int twos_affixes;
	/* The size a two's complement is taken at: the type's integer
	 * encoding's, or under number-format-twos-size:type-size the type's
	 * own sizeInBits; 0 for none. */
	unsigned size_in_bits;
	/* The size of the float a value is: 32 where it is single
	 * precision, whose shortest digits number-format-unbounded:shortest
	 * then shows; 64 otherwise. */
	unsigned float_bits;
} xtce_pk_number_format;

/** Shows a signed integer as text, as a NumberFormat asks,
 * NUL-terminated.  Called as (fmt, v, f, err, buf, cap, len).
 *
 * @param fmt   The format.
 * @param v     The value.
 * @param f     The parameter or argument, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      0; XTCE_PK_UNFORMATTABLE if the format can't show the
 *              value (the error's detail says why); XTCE_PK_OUT_OF_RANGE
 *              for a negative value beyond its two's complement size;
 *              XTCE_PK_NO_SPACE if `buf` is too small; or
 *              XTCE_PK_INVALID_VALUE or XTCE_PK_INVALID_STRING for a
 *              format that isn't valid. */
int xtce_pk_format_int(const xtce_pk_number_format* fmt, int64_t v,
		       const char* f, xtce_pk_error* err, xtce_bytes_mut buf,
		       size_t* len);
#define xtce_pk_format_int(fmt, v, f, err, buf, cap, len) \
	xtce_pk_format_int((fmt), (v), (f), (err),        \
			   XTCE_MUT((buf), (cap)), (len))

/** Shows an unsigned integer as text, as xtce_pk_format_int shows a
 * signed one.  Called as (fmt, v, f, err, buf, cap, len).
 *
 * @param fmt   The format.
 * @param v     The value.
 * @param f     The parameter or argument, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      As xtce_pk_format_int. */
int xtce_pk_format_uint(const xtce_pk_number_format* fmt, uint64_t v,
			const char* f, xtce_pk_error* err, xtce_bytes_mut buf,
			size_t* len);
#define xtce_pk_format_uint(fmt, v, f, err, buf, cap, len) \
	xtce_pk_format_uint((fmt), (v), (f), (err),        \
			    XTCE_MUT((buf), (cap)), (len))

/** Shows a signed 128-bit integer as text, as xtce_pk_format_int shows
 * a 64-bit one.  Called as (fmt, v, f, err, buf, cap, len).
 *
 * @param fmt   The format.
 * @param v     The value.
 * @param f     The parameter or argument, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      As xtce_pk_format_int. */
int xtce_pk_format_i128(const xtce_pk_number_format* fmt, xtce_i128 v,
			const char* f, xtce_pk_error* err, xtce_bytes_mut buf,
			size_t* len);
#define xtce_pk_format_i128(fmt, v, f, err, buf, cap, len) \
	xtce_pk_format_i128((fmt), (v), (f), (err),        \
			    XTCE_MUT((buf), (cap)), (len))

/** Shows an unsigned 128-bit integer as text, as xtce_pk_format_int
 * shows a 64-bit one.  Called as (fmt, v, f, err, buf, cap, len).
 *
 * @param fmt   The format.
 * @param v     The value.
 * @param f     The parameter or argument, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      As xtce_pk_format_int. */
int xtce_pk_format_u128(const xtce_pk_number_format* fmt, xtce_u128 v,
			const char* f, xtce_pk_error* err, xtce_bytes_mut buf,
			size_t* len);
#define xtce_pk_format_u128(fmt, v, f, err, buf, cap, len) \
	xtce_pk_format_u128((fmt), (v), (f), (err),        \
			    XTCE_MUT((buf), (cap)), (len))

/** Shows a float as text, as a NumberFormat asks, NUL-terminated.
 * Called as (fmt, x, f, err, buf, cap, len).
 *
 * @param fmt   The format.
 * @param x     The value.
 * @param f     The parameter or argument, for the error.
 * @param err   The error to fill in, or NULL.
 * @param buf   Where the text goes, `cap` chars.
 * @param len   Filled in with the text's length, without the NUL.
 * @return      As xtce_pk_format_int. */
int xtce_pk_format_float(const xtce_pk_number_format* fmt, double x,
			 const char* f, xtce_pk_error* err, xtce_bytes_mut buf,
			 size_t* len);
#define xtce_pk_format_float(fmt, x, f, err, buf, cap, len) \
	xtce_pk_format_float((fmt), (x), (f), (err),        \
			     XTCE_MUT((buf), (cap)), (len))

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
 * calibrated-rounding:half-away); half up, towards +infinity, as Java's
 * Math.round does (calibrated-rounding:half-up); towards zero, as a Java or C
 * cast does (calibrated-rounding:toward-zero); or half to even, IEEE 754's
 * default (calibrated-rounding:half-even). Under every one, a value that
 * rounds below 0 is out of range for an unsigned integer, decoded or
 * encoded. */
#define XTCE_PK_ROUND_HALF_AWAY 0
#define XTCE_PK_ROUND_HALF_UP 1
#define XTCE_PK_ROUND_TRUNC 2
#define XTCE_PK_ROUND_HALF_EVEN 3

/** Rounds a value to an integer.
 *
 * @param x     The value.
 * @param mode  How: XTCE_PK_ROUND_HALF_AWAY, XTCE_PK_ROUND_HALF_UP,
 *              XTCE_PK_ROUND_TRUNC or XTCE_PK_ROUND_HALF_EVEN.
 * @return      The integer, as a double; an infinity or NaN stays one, and
 *              one that rounds below 0 stays below 0. */
double xtce_pk_rounded(double x, int mode);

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
 *              rounded value; for an unsigned field, under every rounding,
 *              if it rounds below 0. */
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
 * @param lo    The smallest integer allowed.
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

/** Reads an unsigned field of 65 to 128 bits, in the bit and byte order
 * that xtce_pk_read_ordered reads.  Called as (r, bits, lsb, order, list,
 * f, out), `list` may be NULL unless `order` is XTCE_PK_LIST.
 *
 * @param r      The reader.
 * @param bits   The field's size in bits, at most 128.
 * @param lsb    Whether each group's first bit is its least
 *               significant.
 * @param order  XTCE_PK_BIG, XTCE_PK_LITTLE or XTCE_PK_LIST.
 * @param list   For XTCE_PK_LIST, each group's significance in bytes.
 * @param f      The field, for the error.
 * @param out    Filled in with the field; left alone on an error.
 * @return       0, XTCE_PK_TRUNCATED if the packet ends first, or
 *               XTCE_PK_BAD_SIZE for more than 128 bits. */
int xtce_pk_read_wide(xtce_pk_reader* r, unsigned bits, bool lsb, int order,
		      xtce_bytes_ref list, const char* f, xtce_u128* out);
#define xtce_pk_read_wide(r, bits, lsb, order, list, f, out)                \
	xtce_pk_read_wide((r), (bits), (lsb), (order),                      \
			  XTCE_REF0((list), ((bits) + 7) / 8), (f), (out))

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
 * @param v      The integer.
 * @return       0, XTCE_PK_NO_SPACE when the buffer can't hold it, or
 *               XTCE_PK_BAD_SIZE for more than 128 bits. */
int xtce_pk_write_wide(xtce_pk_writer* w, unsigned bits, bool lsb, int order,
		       xtce_bytes_ref list, xtce_u128 v);
#define xtce_pk_write_wide(w, bits, lsb, order, list, v)                    \
	xtce_pk_write_wide((w), (bits), (lsb), (order),                     \
			   XTCE_REF0((list), ((bits) + 7) / 8), (v))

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

/** Refuses a finite value that an IEEE 754 encoding would hold as an
 * infinity, as `--resolve-open float-overflow:reject` refuses it.
 *
 * @param x     The value, as it is to be encoded.
 * @param bits  The IEEE encoding's size in bits.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the value, unchanged.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if `x` is finite and the
 *              encoding holds it as an infinity. */
int xtce_pk_float_fit(double x, unsigned bits, const char* f,
		      xtce_pk_error* err, double* out);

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
 * @return      0, XTCE_PK_INVALID_VALUE for a DEC reserved operand, or
 *              XTCE_PK_OUT_OF_RANGE for a finite 80- or 128-bit IEEE
 *              value beyond a double's range. */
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

/* A field of 65 to 128 bits is read into an xtce_u128 and written from
 * one: its raw bits, unsigned.  These functions convert between the raw
 * field and its value, as the xtce_pk_ functions of 64 bits do. */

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

/** Converts a raw field of more than 64 bits to its signed value, as
 * xtce_pk_to_signed does.
 *
 * @param raw   The raw field.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @return      The value. */
xtce_i128 xtce_pk_wide_to_signed(xtce_u128 raw, unsigned bits, int enc);

/** Checks that an unsigned integer fits in `bits` bits.
 *
 * @param v     The integer.
 * @param bits  The field's size in bits.
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if it doesn't fit. */
int xtce_pk_wide_from_unsigned(xtce_u128 v, unsigned bits, const char* f,
			       xtce_pk_error* err);

/** Converts a signed value to its raw field of more than 64 bits, as
 * xtce_pk_from_signed does.
 *
 * @param v     The value.
 * @param bits  The field's size in bits.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param f     The field, for the error.
 * @param err   The error to fill in, or NULL.
 * @param out   Filled in with the raw field; left alone on an error.
 * @return      0, or XTCE_PK_OUT_OF_RANGE if the encoding can't hold the
 *              value in `bits` bits. */
int xtce_pk_wide_from_signed(xtce_i128 v, unsigned bits, int enc,
			     const char* f, xtce_pk_error* err,
			     xtce_u128* out);

/** xtce_pk_int_to_double for a raw field of more than 64 bits: rounded to
 * the nearest double, ties to even.
 *
 * @param raw   The raw field.
 * @param bits  The bits of the field.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @return      The value as a double. */
double xtce_pk_wide_to_double(xtce_u128 raw, unsigned bits, int enc);

/** xtce_pk_double_to_int for a raw field of more than 64 bits: rounds an
 * engineering value to the field.
 *
 * @param x     The engineering value, after any inverse calibrator.
 * @param bits  The bits of the field.
 * @param enc   Its integer encoding (XTCE_PK_UNSIGNED and so on).
 * @param mode  How it is rounded (see xtce_pk_rounded).
 * @param f     The field's name, for errors.
 * @param err   Where an error is described, or NULL.
 * @param out   Filled in with the raw field; left alone on an error.
 * @return      0, or XTCE_PK_OUT_OF_RANGE (after filling in `err`) unless
 *              the field holds the rounded value. */
int xtce_pk_double_to_wide(double x, unsigned bits, int enc, int mode,
			   const char* f, xtce_pk_error* err, xtce_u128* out);

/** xtce_pk_bcd_decode for a raw field of more than 64 bits.
 *
 * @param raw     The raw field.
 * @param bits    The field's size in bits.
 * @param packed  Whether it is packed BCD.
 * @param f       The field, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with its value, which may be `raw`'s place;
 *                left alone on an error.
 * @return        0, or XTCE_PK_INVALID_VALUE for any bits that are not
 *                BCD. */
int xtce_pk_wide_bcd_decode(xtce_u128 raw, unsigned bits, bool packed,
			    const char* f, xtce_pk_error* err,
			    xtce_u128* out);

/** xtce_pk_bcd_encode for an unsigned value of more than 64 bits.
 *
 * @param v       The value.
 * @param bits    The field's size in bits.
 * @param packed  Whether it is packed BCD.
 * @param f       The field, for the error.
 * @param err     The error to fill in, or NULL.
 * @param out     Filled in with the BCD field, which may be `v`'s place;
 *                left alone on an error.
 * @return        0, or XTCE_PK_OUT_OF_RANGE unless the field's digits
 *                hold the value. */
int xtce_pk_wide_bcd_encode(xtce_u128 v, unsigned bits, bool packed,
			    const char* f, xtce_pk_error* err,
			    xtce_u128* out);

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

/** Evaluates a polynomial calibrator, as xtce_pk_polynomial does, but with
 * CORE-MATH's powers, correctly rounded; called as (x, terms, n). Only in a
 * libtcsxtce built with its coremath-c feature: C generated with
 * --resolve-open calibration-precision:correctly-rounded calls it, and so
 * fails to link without it.
 *
 * @param x      The raw value.
 * @param terms  The polynomial's terms.
 * @return       The calibrated value. */
double xtce_pk_correctly_rounded_polynomial(double x, xtce_pk_terms_ref terms);
#define xtce_pk_correctly_rounded_polynomial(x, terms, n) \
	xtce_pk_correctly_rounded_polynomial(                 \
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

/** Evaluates a spline calibrator of order 0 or 1 as xtce_pk_spline does,
 * but where points share a raw value, the earliest of them gives the value
 * at that raw value, and the latest applies only above it (--resolve-open
 * spline-point-order:step-above); called as (x, p, n, order, extrapolate,
 * f, err, out).
 *
 * @param x            The raw value.
 * @param p            The points, at least two, sorted stably by raw
 *                     value.
 * @param order        The spline's order, 0 or 1.
 * @param extrapolate  Whether to extrapolate beyond the points.
 * @param f            The field, for the error.
 * @param err          The error to fill in, or NULL.
 * @param out          Filled in with the calibrated value.
 * @return             0, or XTCE_PK_CALIBRATION if `x` is outside the
 *                     points and `extrapolate` is false. */
int xtce_pk_spline_step_above(double x, xtce_pk_points_ref p, unsigned order,
			      bool extrapolate, const char* f,
			      xtce_pk_error* err, double* out);
#define xtce_pk_spline_step_above(x, p, n, order, extrapolate, f, err, out) \
	xtce_pk_spline_step_above(                                          \
		(x), XTCE_LIT_(xtce_pk_points_ref, (p), (size_t)(n)),       \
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
 * written as plain arithmetic, except where xtce_pk_math_defined checks
 * them. */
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
	/* a modulo b, with the sign of a, as C's fmod: % under
	 * --resolve-open modulo-sign:truncated */
	XTCE_PK_OP_REM,
	/* a + b */
	XTCE_PK_OP_ADD,
	/* a - b */
	XTCE_PK_OP_SUB,
	/* a * b */
	XTCE_PK_OP_MUL,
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

/** Applies a MathOperationCalibrator operator, as xtce_pk_math does, but
 * computing an elementary function with CORE-MATH, correctly rounded. Only
 * in a libtcsxtce built with its coremath-c feature: C generated with
 * --resolve-open calibration-precision:correctly-rounded calls it, and so
 * fails to link without it.
 *
 * @param op  The operator, XTCE_PK_OP_DIV and so on.
 * @param a   Its first operand, the top of the stack.
 * @param b   Its second operand, if it takes two.
 * @return    The result; NaN where the operator has none. */
double xtce_pk_correctly_rounded(int op, double a, double b);

/** Applies a MathOperationCalibrator operator, as xtce_pk_math does, but
 * fails where XTCE leaves the operation undefined, such as / by 0, as
 * --resolve-open undefined-arithmetic:runtime-error asks.
 *
 * @param op   The operator, XTCE_PK_OP_DIV and so on.
 * @param a    Its first operand, the top of the stack.
 * @param b    Its second operand, if it takes two.
 * @param f    The field or algorithm, for the error.
 * @param err  The error to fill in, or NULL: its detail says which
 *             operation and which operand.
 * @param out  Filled in with the result.
 * @return     0, or XTCE_PK_UNDEFINED if the operation is undefined. */
int xtce_pk_math_defined(int op, double a, double b, const char* f,
			 xtce_pk_error* err, double* out);

/** Applies a MathOperationCalibrator operator, as xtce_pk_math_defined
 * does, but computing an elementary function with CORE-MATH, correctly
 * rounded, as xtce_pk_correctly_rounded does. Only in a libtcsxtce built
 * with its coremath-c feature.
 *
 * @param op   The operator, XTCE_PK_OP_DIV and so on.
 * @param a    Its first operand, the top of the stack.
 * @param b    Its second operand, if it takes two.
 * @param f    The field or algorithm, for the error.
 * @param err  The error to fill in, or NULL.
 * @param out  Filled in with the result.
 * @return     0, or XTCE_PK_UNDEFINED if the operation is undefined. */
int xtce_pk_correctly_rounded_defined(int op, double a, double b,
				      const char* f, xtce_pk_error* err,
				      double* out);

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

/** Checks, when a command is encoded, that an array argument of `len`
 * elements, whose size is known only when the command is sent, holds the
 * element at place `i` that an ArgumentAssignment gives a value
 * (--resolve-open assignment-variable-element:refuse-if-short, undefined
 * 175).
 *
 * @param len  The array's length.
 * @param i    The element's place, counted from 0.
 * @param f    The array, for the error.
 * @param err  The error to fill in, or NULL.
 * @return     0, or XTCE_PK_SHORT_ARRAY. */
int xtce_pk_assigned_element(size_t len, size_t i, const char* f,
			     xtce_pk_error* err);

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

/* What a string's size tag counts (--resolve-open size-tag-unit,
 * undefined 12): its bytes, its bits, or its characters, a byte order
 * mark not among them. */
enum {
	/* The string's bytes, a byte order mark among them. */
	XTCE_PK_TAG_BYTES = 0,
	/* The string's bits; a tag that isn't whole bytes fails with
	 * XTCE_PK_INVALID_VALUE. */
	XTCE_PK_TAG_BITS = 1,
	/* The string's characters, a byte order mark not among them. */
	XTCE_PK_TAG_CHARACTERS = 2,
};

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
	/* UTF-16 as Java has it, for --match-implementation
	 * utf-byte-order:yamcs: written big endian after a byte order mark,
	 * read in the order a mark gives, or big endian without one. */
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
 * @return    1, 2 or 4, or 0 for a number that is no charset. */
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
	/* The charset, XTCE_PK_UTF8 and so on; reading or writing a
	 * string with any other number fails with
	 * XTCE_PK_INVALID_STRING. */
	int charset;
	/* Whether a size tag of more than a byte, least significant bit
	 * first, has its 8-bit groups combined least significant first. */
	bool tag_little;
	/* What the size tag counts: XTCE_PK_TAG_BYTES, XTCE_PK_TAG_BITS or
	 * XTCE_PK_TAG_CHARACTERS; reading or writing a string with any
	 * other number fails with XTCE_PK_INVALID_VALUE. */
	int tag_unit;
	/* Whether a fixed size with neither a terminator nor a size tag must
	 * be filled: encoding refuses a shorter string. */
	bool must_fill;
	/* Whether a terminator always follows the string, even one that
	 * fills a fixed size or a size another value gives: decoding a field
	 * without one fails with XTCE_PK_UNTERMINATED. */
	bool always_terminated;
	/* Whether another value gives the field's size, as
	 * xtce_pk_string_spec_sized makes it: the bytes after its terminator
	 * are then bits no entry occupies, which decoding checks are zero
	 * when xtce_pk_read_set_check_unused asks (undefined 6). */
	bool sized;
} xtce_pk_string_spec;

/** Makes the spec of a string whose size another field gives.
 *
 * @param spec   The string's spec.
 * @param bytes  The string's size in bytes.
 * @return       `spec`, with the field exactly `bytes` bytes and sized
 *               set; a string with no terminator gets an empty one, not
 *               NULL. */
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

/** Counts the characters (Unicode code points) of a UTF-8 string, as a
 * SizeRangeInCharacters limits them; called as (s, n).
 *
 * @param s  The string's bytes, well-formed UTF-8.
 * @return   How many characters it has. */
size_t xtce_pk_utf8_chars(xtce_bytes_ref s);
#define xtce_pk_utf8_chars(s, n) xtce_pk_utf8_chars(XTCE_REF(s, n))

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
 *              packet ends first; XTCE_PK_BAD_SIZE for a terminator of
 *              more than 16 bytes; or XTCE_PK_UNUSED if the bits left
 *              within its size after its content aren't zero when
 *              xtce_pk_read_set_check_unused asks. */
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
 * @return     0; XTCE_PK_INVALID_STRING if `cs` is no charset or the
 *             bytes are not a string in it; or XTCE_PK_TOO_LONG if the
 *             UTF-8 doesn't fit. */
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
 * @return     How many bytes there are, or 0 if `cs` can't hold `c` or
 *             is no charset. */
size_t xtce_pk_char_bytes(int cs, uint32_t c, xtce_bytes_mut out);
#define xtce_pk_char_bytes(cs, c, out) \
	xtce_pk_char_bytes((cs), (c), XTCE_MUT(out, 4))

/** Converts a UTF-8 string to its bytes in a charset, measuring them and
 * writing them if asked; called as (cs, s, n, spec, w, f, err, len,
 * has_term).
 *
 * @param cs        The charset.
 * @param s         The string, which must be UTF-8.
 * @param spec      The string's layout, for its terminator.
 * @param w         The writer that gets each byte, or NULL to only
 *                  measure; it records its own errors.
 * @param f         The string, for the error.
 * @param err       The error to fill in, or NULL.
 * @param len       Filled in with how many bytes there are in `cs`.
 * @param has_term  Filled in with whether the terminator occurs in them
 *                  where a code unit starts.
 * @return          0; XTCE_PK_INVALID_STRING if `cs` is no charset, `s`
 *                  is not UTF-8 or `cs` can't hold a character of it;
 *                  XTCE_PK_BAD_SIZE for a terminator of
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

/* The functions the application supplies for a mission's custom
 * criteria, CustomAlgorithms and CustomAlarms are of types each generated
 * header declares, one for each algorithm, given a struct of its typed
 * inputs (see the generated header's hooks). */

/* --- alarms ------------------------------------------------------------- */

/* XTCE's concern levels, least to most, XTCE_PK_ABSENT for a field that
 * is absent, and XTCE_PK_UNJUDGED, which a generated level function gives
 * for an alarm it can't judge, having recorded the error, never stored
 * as a level. */
enum {
	/* The alarm can't be judged: a change range's change is a percentage
	 * of a sample of 0, or a custom algorithm the alarm uses failed. */
	XTCE_PK_UNJUDGED = -2,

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

/* The most indices an alarm has, one for each dimension of the arrays its
 * value is in. */
#define XTCE_PK_MAX_RANK 8

/* The alarm of a value with one: a field, or a member or element inside
 * one, named by `pattern` with each `[]` holding the next of its indices
 * (xtce_pk_alarm_text writes the name); its level, or XTCE_PK_ABSENT when
 * the value is absent or its parameter's ValidityCondition doesn't hold. */
typedef struct xtce_pk_alarm {
	/* The value's name, `[]` where each index goes, such as "grid[][]"
	 * or "recs[].temp": a string constant. */
	const char* pattern;
	/* Its indices, as XTCE numbers them (each dimension from its
	 * StartingIndex), the first `rank` of them used. */
	unsigned index[XTCE_PK_MAX_RANK];
	/* How many indices it has. */
	uint8_t rank;
	/* Its level. */
	int level;
} xtce_pk_alarm;

/** Writes an alarm's name, its pattern with each `[]` holding the next of
 * its indices, such as "grid[2][5]", like snprintf; called as (a, buf,
 * cap), where `buf` may be NULL when `cap` is 0.
 *
 * @param a    The alarm.
 * @param buf  Where the name goes, NUL-terminated.
 * @return     The name's whole length, which is `cap` or more if it was
 *             cut short. */
size_t xtce_pk_alarm_text(const xtce_pk_alarm* a, xtce_bytes_mut buf);
#define xtce_pk_alarm_text(a, buf, cap) \
	xtce_pk_alarm_text((a), XTCE_MUTN_(buf, cap))

/* Unsigned ints the library writes: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_uints_mut {
	/* The first. */
	unsigned* ptr;
	/* How many there are. */
	size_t len;
} xtce_uints_mut;

/** Gives the indices of an element of an array, as XTCE numbers them:
 * each dimension's from its StartingIndex, the last dimension's changing
 * fastest; called as (i, len, sizes, starts, out, dims), where `sizes`,
 * `starts` and `out` have `dims` ints.
 *
 * @param i       The element's place among the array's elements.
 * @param len     How many elements the array holds.
 * @param sizes   Each dimension's size, 0 for the one whose size varies,
 *                which `len` gives.
 * @param starts  Each dimension's StartingIndex.
 * @param out     Gets the indices. */
void xtce_pk_alarm_index(size_t i, size_t len, xtce_uints_ref sizes,
			 xtce_uints_ref starts, xtce_uints_mut out);
#define xtce_pk_alarm_index(i, len, sizes, starts, out, dims)            \
	xtce_pk_alarm_index(                                              \
		(i), (len),                                               \
		XTCE_LIT_(xtce_uints_ref, (sizes), (size_t)(dims)),       \
		XTCE_LIT_(xtce_uints_ref, (starts), (size_t)(dims)),      \
		XTCE_LIT_(xtce_uints_mut, (out), (size_t)(dims)))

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
	/* How many samples have been recorded, for --resolve-open
	 * change-sample-span:decimate, which judges every `k`th. */
	uint64_t seen;
	/* Which of the alarm's definitions the last sample that set the
	 * level reported came from, as xtce_pk_alarm_update_from was told: a
	 * ContextAlarm's place among the alarm's, from 0, or their count for
	 * the DefaultAlarm. */
	uint32_t arm;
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

/** Finds the level to report for a sample, as xtce_pk_alarm_update does,
 * and remembers which of the alarm's definitions gave the sample its
 * level when it is in alarm and the level reported is raised, for
 * --resolve-open context-held-alarm:alarm-state.
 *
 * @param s                The parameter's monitor state, updated.
 * @param level            The sample's own level.
 * @param min_violations   How many samples in a row must be in alarm to
 *                         raise it.
 * @param min_conformance  How many in a row must not be to clear it.
 * @param arm              The definition that gave the sample its level:
 *                         a ContextAlarm's place among the alarm's, from
 *                         0, or their count for the DefaultAlarm.
 * @return                 The level to report. */
int xtce_pk_alarm_update_from(xtce_pk_alarm_state* s, int level,
			      uint32_t min_violations,
			      uint32_t min_conformance, uint32_t arm);

/** Says whether a definition of an alarm holds the alarm raised and still
 * waits for in-limits samples: the level reported is raised, the last
 * sample that set it came from that definition, and a sample in limits now
 * would leave the run of samples out of alarm short of the definition's
 * minConformance. Under --resolve-open context-held-alarm:alarm-state such
 * a context judges the sample itself.
 *
 * @param s                The parameter's monitor state.
 * @param arm              The definition: a ContextAlarm's place among the
 *                         alarm's, from 0, or their count for the
 *                         DefaultAlarm.
 * @param min_conformance  Its minConformance.
 * @return                 Whether it holds the alarm. */
bool xtce_pk_alarm_holds(const xtce_pk_alarm_state* s, uint32_t arm,
			 uint32_t min_conformance);

/* A change range's flags, or'ed, for xtce_pk_alarm_change. */
enum {
	/* The change is per second, not per sample. */
	XTCE_PK_CHANGE_PER_SECOND = 1,
	/* The change is a percentage of the earlier sample. */
	XTCE_PK_CHANGE_PERCENT = 2,
	/* The change over the `k` samples is divided by `k` (--resolve-open
	 * change-sample-span:per-sample). */
	XTCE_PK_CHANGE_PER_SAMPLE = 4,
	/* Only every `k`th sample is judged (--resolve-open
	 * change-sample-span:decimate); it outweighs
	 * XTCE_PK_CHANGE_PER_SAMPLE. */
	XTCE_PK_CHANGE_DECIMATE = 8,
	/* A percentage of an earlier sample of 0 raises nothing
	 * (--resolve-open percent-change-baseline-zero:no-alarm), rather
	 * than giving XTCE_PK_DELTA_PERCENT_OF_ZERO. */
	XTCE_PK_CHANGE_ZERO_NO_ALARM = 16,
	/* A percentage of an earlier sample of 0 is infinite, signed as the
	 * change is, and 0 for no change (--resolve-open
	 * percent-change-baseline-zero:infinite); it outweighs
	 * XTCE_PK_CHANGE_ZERO_NO_ALARM. */
	XTCE_PK_CHANGE_ZERO_INFINITE = 32,
	/* A percentage of a negative earlier sample is divided by the signed
	 * sample (--resolve-open percent-change-baseline-negative:signed),
	 * not by its absolute value. */
	XTCE_PK_CHANGE_NEGATIVE_SIGNED = 64,
};

/* What xtce_pk_alarm_change gives. */
enum {
	/* The change, in `out`. */
	XTCE_PK_DELTA_CHANGE = 0,
	/* No change can be worked out, as there is no time between the
	 * samples; the range raises nothing. */
	XTCE_PK_DELTA_UNKNOWN = 1,
	/* The sample isn't judged, as there aren't enough earlier samples
	 * yet. */
	XTCE_PK_DELTA_WAIT = 2,
	/* The change would be a percentage of a sample of 0, which has
	 * none: an error. */
	XTCE_PK_DELTA_PERCENT_OF_ZERO = 3,
	/* The sample isn't judged, as it falls between the samples judged
	 * under XTCE_PK_CHANGE_DECIMATE. */
	XTCE_PK_DELTA_SKIP = 4,
};

/** Works out how much a value changed since an earlier sample, as a
 * change range's flags say: as a percentage of the earlier sample, then
 * per sample or per second; called as (s, values, times, cap, x, t, k,
 * flags, out), where `values` and `times` have `cap` slots.
 *
 * @param s       The parameter's monitor state.
 * @param values  The samples it keeps.
 * @param times   Their times, in seconds.
 * @param x       The new value.
 * @param t       Its time, in seconds.
 * @param k       How many samples before `x` the earlier one is.
 * @param flags   XTCE_PK_CHANGE_* flags, or'ed.
 * @param out     Filled in with the change.
 * @return        XTCE_PK_DELTA_CHANGE, with the change in `out`, or why
 *                there is none: another XTCE_PK_DELTA_*. */
int xtce_pk_alarm_change(const xtce_pk_alarm_state* s,
			 xtce_doubles_ref values, xtce_doubles_ref times,
			 double x, double t, size_t k, uint32_t flags,
			 double* out);
#define xtce_pk_alarm_change(s, values, times, cap, x, t, k, flags, out) \
	xtce_pk_alarm_change(                                            \
		(s), XTCE_LIT_(xtce_doubles_ref, (values), (size_t)(cap)), \
		XTCE_LIT_(xtce_doubles_ref, (times), (size_t)(cap)), (x), \
		(t), (k), (flags), (out))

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
 * @param labels  The enumeration alarms: `n` of them, at least one.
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
 * It starts in state 0.  Generated code lays out its tables and gives
 * each one's size; no pointer is NULL, even to a table of none. */
typedef struct xtce_pk_dfa {
	/* Where each state's transitions start, and where the last ends. */
	const uint16_t* starts;
	/* How many there are: one more than the states. */
	size_t n_starts;
	/* The transitions. */
	const xtce_pk_dfa_trans* trans;
	/* How many there are. */
	size_t n_trans;
	/* Whether each state accepts. */
	const bool* accept;
	/* How many there are: one for each state. */
	size_t n_accept;
} xtce_pk_dfa;

/** Runs a string alarm's automaton over a string; called as (dfa, s, n).
 *
 * @param dfa  The automaton.
 * @param s    The string, UTF-8: `n` bytes at `s`, which isn't NULL.
 * @return     Whether `dfa` accepts all of `s`; false if `dfa` is
 *             malformed. */
bool xtce_pk_dfa_match(const xtce_pk_dfa* dfa, xtce_bytes_ref s);
#define xtce_pk_dfa_match(dfa, s, n) xtce_pk_dfa_match((dfa), XTCE_REF(s, n))

/* A string alarm: strings that `dfa` accepts raise `level`. */
typedef struct xtce_pk_pattern {
	/* The automaton. */
	const xtce_pk_dfa* dfa;
	/* The level the strings it accepts raise. */
	int level;
} xtce_pk_pattern;

/* String alarms the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_patterns_ref {
	/* The first. */
	const xtce_pk_pattern* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_patterns_ref;

/** Finds the alarm level of a string; called as (s, len, patterns, n,
 * def).
 *
 * @param s         The string, UTF-8: `len` bytes at `s`, which isn't
 *                  NULL.
 * @param patterns  The string alarms: `n` of them, at least one.
 * @param def       The level when none matches.
 * @return          The level of the first of `patterns` the string
 *                  matches, else `def`. */
int xtce_pk_pattern_alarm(xtce_bytes_ref s, xtce_pk_patterns_ref patterns,
			  int def);
#define xtce_pk_pattern_alarm(s, len, patterns, n, def)                     \
	xtce_pk_pattern_alarm(XTCE_REF(s, len),                             \
			      XTCE_LIT_(xtce_pk_patterns_ref, (patterns),   \
					(size_t)(n)),                       \
			      (def))

/* --- canonical text (identical in every runtime) ------------------------ */

/* Accumulates text into `cap` bytes at `buf`, truncating what does not fit
 * but counting it in `len`, like snprintf.  Make one with
 * xtce_pk_text_init, which never leaves `buf` NULL. */
typedef struct xtce_pk_text {
	/* Where the text goes, NUL-terminated. */
	uint8_t* buf;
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

/** Appends an enumeration's label as describe writes it: as it is, or in
 * double quotes, escaped as xtce_pk_text_str escapes, where the label
 * could be taken for something else (a number, `none`, or text with
 * other than ASCII letters, digits and `_`).
 *
 * @param t  The text.
 * @param s  The label. */
void xtce_pk_text_label(xtce_pk_text* t, const char* s);

/** Appends bytes as "0x" followed by lower-case hex digits; called as (t,
 * b, n).
 *
 * @param t  The text.
 * @param b  The bytes. */
void xtce_pk_text_bytes(xtce_pk_text* t, xtce_bytes_ref b);
#define xtce_pk_text_bytes(t, b, n) xtce_pk_text_bytes((t), XTCE_REF(b, n))

/** Checks, when decoding, that the value a packet holds of a parameter
 * whose ParameterProperties give dataSource constant is its current
 * value, its initialValue, by their canonical texts, as code generated
 * with --resolve-open constant-changed:runtime-error does (undefined
 * 176), and records an error if it isn't.
 *
 * @param t         The canonical text of the packet's value, written into
 *                  a buffer with room for more than the expected text and
 *                  more than 60 bytes; a text cut short is longer than
 *                  the expected one, and so differs.
 * @param field     The parameter's name, or the member's path, such as
 *                  "K.Hi", where its initialValue gives only some
 *                  members, each checked alone; a string constant.
 * @param expected  The canonical text of its initialValue, or of the
 *                  member's part of it, a string constant.
 * @param e         The error to fill in, or NULL to record nothing.
 * @return          0 if the texts are the same, else XTCE_PK_CHANGED. */
int xtce_pk_constant(const xtce_pk_text* t, const char* field,
		     const char* expected, xtce_pk_error* e);

/* Alarms the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_alarms_ref {
	/* The first. */
	const xtce_pk_alarm* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_alarms_ref;

/** Writes `name=level` for each alarm, `none` for a value that is absent,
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

/* The validity of one field: 1 if its ValidityCondition holds, 0 if it
 * doesn't, or XTCE_PK_ABSENT when the field or a value the condition reads
 * is absent. */
typedef struct xtce_pk_validity {
	/* The field's name, a string constant. */
	const char* field;
	/* 1, 0 or XTCE_PK_ABSENT. */
	int valid;
} xtce_pk_validity;

/* Fields' validity the library reads: `len` of them at `ptr`, which is
 * never NULL. */
typedef struct xtce_pk_validity_ref {
	/* The first. */
	const xtce_pk_validity* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_validity_ref;

/** Writes `field=valid`, `field=invalid` or `field=none` for each field
 * (`none` for XTCE_PK_ABSENT, and for any other value but 1 and 0),
 * separated by ", ", as every runtime writes them, like snprintf; called as
 * (v, n, buf, cap), where `buf` may be NULL when `cap` is 0.
 *
 * @param v    Each field's validity.
 * @param buf  Where the text goes, NUL-terminated.
 * @return     The text's whole length, which is `cap` or more if it was
 *             cut short. */
size_t xtce_pk_describe_validity(xtce_pk_validity_ref v, xtce_bytes_mut buf);
#define xtce_pk_describe_validity(v, n, buf, cap)                          \
	xtce_pk_describe_validity(                                         \
		XTCE_LIT_(xtce_pk_validity_ref, (v), (size_t)(n)),         \
		XTCE_MUTN_(buf, cap))

/* What an algorithm's output is: a double, as every output of a float
 * parameter is and every output under --resolve-open
 * algorithm-output:double; or, under algorithm-output:typed, an integer,
 * an enumeration's value and label, or a boolean. */
#define XTCE_PK_OUTPUT_FLOAT 0
#define XTCE_PK_OUTPUT_INT 1
#define XTCE_PK_OUTPUT_ENUM 2
#define XTCE_PK_OUTPUT_BOOL 3

/* The output of one MathAlgorithm or CustomAlgorithm: its value, unless
 * an input is absent or, under --resolve-open algorithm-output:typed, the
 * double the algorithm gave isn't a value of its parameter's type. */
typedef struct xtce_pk_output {
	/* The output's name, a string constant. */
	const char* name;
	/* Whether it has a value. */
	bool present;
	/* The double the algorithm gave, if `present` or `error` is set: a
	 * float's value, and what the other forms were made of. */
	double value;
	/* What it is: XTCE_PK_OUTPUT_FLOAT, XTCE_PK_OUTPUT_INT,
	 * XTCE_PK_OUTPUT_ENUM or XTCE_PK_OUTPUT_BOOL. */
	int form;
	/* An integer's value, an enumeration's value, or a boolean's 1 or 0,
	 * if `present`. */
	xtce_i128 integer;
	/* An enumeration's label, a string constant, if `present`; NULL
	 * otherwise. */
	const char* label;
	/* 0; or, when the double isn't a value of the parameter's type,
	 * XTCE_PK_OUT_OF_RANGE for an integer, or XTCE_PK_INVALID_VALUE for
	 * an enumeration no label of which lists it; XTCE_PK_CALIBRATION
	 * when the calibrator it goes through under --resolve-open
	 * algorithm-output-value:raw gives no value; or XTCE_PK_UNDEFINED
	 * when an operation computing it is undefined. */
	int error;
} xtce_pk_output;

/* A label of an enumeration: the values `lo` to `hi` are `label`. */
typedef struct xtce_pk_label {
	/* The first value. */
	int64_t lo;
	/* The last value. */
	int64_t hi;
	/* The label, a string constant. */
	const char* label;
} xtce_pk_label;

/* Labels the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_labels_ref {
	/* The first. */
	const xtce_pk_label* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_labels_ref;

/** Makes an output whose `present` and `value` are set a double, as every
 * output of a float parameter is, and every output under --resolve-open
 * algorithm-output:double: sets its `form`, `integer`, `label` and
 * `error`.
 *
 * @param o  The output. */
void xtce_pk_output_float(xtce_pk_output* o);

/** Makes the double of an output whose `present` and `value` are set an
 * integer of its parameter's type, under --resolve-open
 * algorithm-output:typed: rounded, then refused, with `error`
 * XTCE_PK_OUT_OF_RANGE and `present` false, unless it lies from `lo` to
 * `hi`.
 *
 * @param o     The output.
 * @param lo    The type's least integer, as the least double not below
 *              it.
 * @param hi    Its greatest, as the greatest double not above it.
 * @param mode  How the double is rounded, an XTCE_PK_ROUND_*. */
void xtce_pk_output_int(xtce_pk_output* o, double lo, double hi, int mode);

/** Makes the double of an output whose `present` and `value` are set a
 * value of its enumerated parameter's type, under --resolve-open
 * algorithm-output:typed: rounded, then named by the first label holding
 * it, and refused, with `error` XTCE_PK_INVALID_VALUE and `present` false,
 * if none does; called as (o, mode, labels, n).
 *
 * @param o       The output.
 * @param mode    How the double is rounded, an XTCE_PK_ROUND_*.
 * @param labels  The enumeration's labels, `n` of them, in the order it
 *                lists them. */
void xtce_pk_output_enum(xtce_pk_output* o, int mode,
			 xtce_pk_labels_ref labels);
#define xtce_pk_output_enum(o, mode, labels, n)                            \
	xtce_pk_output_enum((o), (mode),                                   \
			    XTCE_LIT_(xtce_pk_labels_ref, (labels),        \
				      (size_t)(n)))

/** Makes the double of an output whose `present` and `value` are set a
 * boolean, under --resolve-open algorithm-output:typed: true for any
 * value but 0, and refused as XTCE_PK_INVALID_VALUE if it is NaN.
 *
 * @param o  The output. */
void xtce_pk_output_bool(xtce_pk_output* o);

/** Makes an output whose double the calibrator it goes through under
 * --resolve-open algorithm-output-value:raw (undefined 100) gave no value
 * for one that failed: `error` XTCE_PK_CALIBRATION and `present` false.
 *
 * @param o     The output.
 * @param form  What it would have been, an XTCE_PK_OUTPUT_*. */
void xtce_pk_output_uncalibrated(xtce_pk_output* o, int form);

/** Makes an output one of whose operations XTCE leaves undefined, such as
 * / by 0, under --resolve-open undefined-arithmetic:runtime-error (undefined
 * 47): `error` XTCE_PK_UNDEFINED and `present` false.
 *
 * @param o     The output.
 * @param form  What it would have been, an XTCE_PK_OUTPUT_*. */
void xtce_pk_output_undefined(xtce_pk_output* o, int form);

/* Outputs the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_pk_outputs_ref {
	/* The first. */
	const xtce_pk_output* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_outputs_ref;

/** Writes `name=value` for each output, separated by ", ", as every
 * runtime writes them, like snprintf: `none` for one that is absent, an
 * integer in decimal, an enumeration's label, `true` or `false`, and
 * `error(OutOfRange)` or `error(InvalidValue)` for one that failed;
 * called as (o, n, buf, cap), where `buf` may be NULL when `cap` is 0.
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

/* --- reading canonical text back ----------------------------------------
 *
 * A generated type's T_parse reads the text its T_describe writes back
 * into a value, through these functions, which hold the grammar
 * (docs/tcs-xtce.rst, "Reading canonical text back"); generated code
 * calls them in the order of the type's fields.  A scan keeps the first
 * error it meets, and once it has one every function does nothing and
 * gives 0, false or an empty value, so generated code need not test
 * each step.  Nothing is allocated. */

/* Why a text is not one a T_describe writes, in an xtce_pk_scan_error's
 * code. */
enum {
	/* Not the exact text in `expected`, such as ", mode=". */
	XTCE_PK_SCAN_TEXT = 1,
	/* Not an integer as describe writes it (no "+", no leading zero),
	 * or one outside `lo` to `hi`, the range the field holds. */
	XTCE_PK_SCAN_INTEGER,
	/* Not a float as describe writes it: the fewest digits that read
	 * back as the same double, NaN, INF or -INF. */
	XTCE_PK_SCAN_FLOAT,
	/* Neither true nor false. */
	XTCE_PK_SCAN_BOOL,
	/* Not a string in double quotes as describe writes it. */
	XTCE_PK_SCAN_STRING,
	/* Not 0x and two lower-case hex digits a byte. */
	XTCE_PK_SCAN_BYTES,
	/* Neither a label of the enumeration `expected` nor a number. */
	XTCE_PK_SCAN_LABEL,
	/* A number the enumeration `expected` has a label for, which
	 * describe writes as the label. */
	XTCE_PK_SCAN_LISTED,
	/* The label `expected` names several values, and is not followed by
	 * "(", one of them and ")". */
	XTCE_PK_SCAN_LABEL_VALUE,
	/* Not the name of a packet of the kind `expected` and "{". */
	XTCE_PK_SCAN_PACKET,
	/* More `expected` (bytes, elements) than the field holds, `hi`. */
	XTCE_PK_SCAN_TOO_LONG,
	/* Other than the `hi` bytes the field always holds. */
	XTCE_PK_SCAN_LENGTH,
	/* Text after the value. */
	XTCE_PK_SCAN_TRAILING
};

/* The number of elements of an array, such as an enumeration's
 * _labels. */
#define XTCE_PK_COUNT(a) (sizeof(a) / sizeof((a)[0]))

/* How many bytes of the text an xtce_pk_scan_error keeps. */
#define XTCE_PK_SCAN_FOUND 24

/* Why a text is not one a T_describe writes: what was expected, where,
 * and what was there instead. */
typedef struct xtce_pk_scan_error {
	/* An XTCE_PK_SCAN_* code; 0 for none. */
	int code;
	/* Where, in bytes from the start of the text. */
	size_t at;
	/* The field, member or element being read, a string constant, or
	 * NULL. */
	const char* field;
	/* The text, enumeration, label, kind or count the code names, a
	 * string constant, or NULL. */
	const char* expected;
	/* The least integer the field holds (XTCE_PK_SCAN_INTEGER). */
	xtce_i128 lo;
	/* The greatest integer the field holds (XTCE_PK_SCAN_INTEGER), the
	 * most it holds (_TOO_LONG) or the bytes it always holds
	 * (_LENGTH). */
	xtce_u128 hi;
	/* The text from `at`: its first `found_len` bytes, not
	 * NUL-terminated. 24 is XTCE_PK_SCAN_FOUND, written out so that
	 * tcsxtce-h-check can compare it with the library's. */
	uint8_t found[24];
	/* How many bytes of `found` are kept. */
	size_t found_len;
	/* Whether the text goes on after them. */
	bool found_cut;
} xtce_pk_scan_error;

/* Reads a T_describe's text: where reading has got to, and the first
 * error met.  Used by one thread at a time. */
typedef struct xtce_pk_scan {
	/* The text. */
	const uint8_t* text;
	/* Its length in bytes. */
	size_t len;
	/* Where reading has got to, in bytes from the start. */
	size_t pos;
	/* The XTCE_PK_SCAN_* code of the first error; 0 until one. */
	int code;
	/* Where the error is described, or NULL. */
	xtce_pk_scan_error* err;
} xtce_pk_scan;

/* Names C strings the library reads: `len` of them at `ptr`, which is
 * never NULL. */
typedef struct xtce_pk_names_ref {
	/* The first. */
	const char* const* ptr;
	/* How many there are. */
	size_t len;
} xtce_pk_names_ref;

/** Makes a scan at the start of a text, with no error; called as (text,
 * len, err).
 *
 * @param text  The text, which must outlive the scan.
 * @param err   Where the first error is described, or NULL; its code is
 *              set to 0.
 * @return      The scan. */
xtce_pk_scan xtce_pk_scan_init(xtce_bytes_ref text, xtce_pk_scan_error* err);
#define xtce_pk_scan_init(text, len, err) \
	xtce_pk_scan_init(XTCE_REF0((text), (len)), (err))

/** Ends a scan: refuses text after the value.
 *
 * @param s  The scan.
 * @return   0 if the whole text was read without an error, else the
 *           XTCE_PK_SCAN_* code of the first error. */
int xtce_pk_scan_end(xtce_pk_scan* s);

/** Reads an exact text, such as a packet's name and "{".
 *
 * @param s      The scan.
 * @param lit    The text, a string constant.
 * @param field  The field it begins or ends, or NULL.
 * @return       Whether it was there and was read. */
bool xtce_pk_scan_lit(xtce_pk_scan* s, const char* lit, const char* field);

/** Reads "none", an absent optional value's text, if it is there.
 *
 * @param s  The scan.
 * @return   Whether it was read; false, reading nothing, if something
 *           else is there or after an error. */
bool xtce_pk_scan_none(xtce_pk_scan* s);

/** Reads an integer from `lo` to `hi`, as describe writes it.
 *
 * @param s      The scan.
 * @param lo     The least value the field holds.
 * @param hi     The greatest.
 * @param field  The field.
 * @return       The value; 0 after an error. */
int64_t xtce_pk_scan_int(xtce_pk_scan* s, int64_t lo, int64_t hi,
			 const char* field);

/** Reads an integer from 0 to `hi`, as describe writes it.
 *
 * @param s      The scan.
 * @param hi     The greatest value the field holds.
 * @param field  The field.
 * @return       The value; 0 after an error. */
uint64_t xtce_pk_scan_uint(xtce_pk_scan* s, uint64_t hi, const char* field);

/** Reads a signed integer of 128 bits, as describe writes it.
 *
 * @param s      The scan.
 * @param field  The field.
 * @return       The value; 0 after an error. */
xtce_i128 xtce_pk_scan_i128(xtce_pk_scan* s, const char* field);

/** Reads an unsigned integer of 128 bits, as describe writes it.
 *
 * @param s      The scan.
 * @param field  The field.
 * @return       The value; 0 after an error. */
xtce_u128 xtce_pk_scan_u128(xtce_pk_scan* s, const char* field);

/** Reads a float as describe writes it.
 *
 * @param s      The scan.
 * @param field  The field.
 * @return       The value; 0 after an error. */
double xtce_pk_scan_double(xtce_pk_scan* s, const char* field);

/** Reads true or false.
 *
 * @param s      The scan.
 * @param field  The field.
 * @return       The value; false after an error. */
bool xtce_pk_scan_bool(xtce_pk_scan* s, const char* field);

/** Reads a string in double quotes, as describe writes it, into a buffer,
 * NUL-terminated; called as (s, buf, cap, field).
 *
 * @param s      The scan.
 * @param out    The buffer: one byte more than the most the field holds.
 * @param field  The field.
 * @return       The string's length, without the NUL; 0 after an
 *               error. */
size_t xtce_pk_scan_str(xtce_pk_scan* s, xtce_bytes_mut out,
			const char* field);
#define xtce_pk_scan_str(s, buf, cap, field) \
	xtce_pk_scan_str((s), XTCE_MUT((buf), (cap)), (field))

/** Reads bytes, "0x" and two lower-case hex digits a byte, into a
 * buffer; called as (s, buf, cap, exact, field).
 *
 * @param s      The scan.
 * @param out    The buffer: the most bytes the field holds.
 * @param exact  Whether the field always holds `cap` bytes, no fewer.
 * @param field  The field.
 * @return       How many bytes were read; 0 after an error. */
size_t xtce_pk_scan_bytes(xtce_pk_scan* s, xtce_bytes_mut out, bool exact,
			  const char* field);
#define xtce_pk_scan_bytes(s, buf, cap, exact, field) \
	xtce_pk_scan_bytes((s), XTCE_MUT((buf), (cap)), (exact), (field))

/** Steps through an array's elements, after its "[": call it before each
 * one, with how many have been read.  It reads the ", " before every
 * element but the first, and the "]" at the end.
 *
 * @param s      The scan.
 * @param n      How many elements have been read.
 * @param max    The most the field holds.
 * @param field  The field.
 * @return       Whether an element follows; false at the "]", which it
 *               has read, or after an error. */
bool xtce_pk_scan_next(xtce_pk_scan* s, size_t n, size_t max,
		       const char* field);

/** Reads a label of an enumeration, with its value in parentheses where
 * it names several, if one is there; if a number is there instead,
 * checks that the enumeration has no label for it and leaves it to be
 * read as the field's integer; called as (s, labels, n, type, field,
 * out).
 *
 * @param s       The scan.
 * @param labels  The enumeration's labels, in the order it lists them.
 * @param type    The enumeration's name, a string constant.
 * @param field   The field.
 * @param out     Set to the label's value when one is read.
 * @return        Whether a label was read; false if a number follows,
 *                or after an error. */
bool xtce_pk_scan_label(xtce_pk_scan* s, xtce_pk_labels_ref labels,
			const char* type, const char* field, int64_t* out);
#define xtce_pk_scan_label(s, labels, n, type, field, out)                 \
	xtce_pk_scan_label((s),                                            \
			   XTCE_LIT_(xtce_pk_labels_ref, (labels),         \
				     (size_t)(n)),                         \
			   (type), (field), (out))

/** Finds which packet of a kind the text describes, from the name before
 * its "{", without reading it; called as (s, kind, names, n).
 *
 * @param s      The scan.
 * @param kind   The kind's name, a string constant.
 * @param names  The names of its packets, string constants.
 * @return       The index of the name; `n` after an error. */
size_t xtce_pk_scan_packet(xtce_pk_scan* s, const char* kind,
			   xtce_pk_names_ref names);
#define xtce_pk_scan_packet(s, kind, names, n)                             \
	xtce_pk_scan_packet((s), (kind),                                   \
			    XTCE_LIT_(xtce_pk_names_ref, (names),          \
				      (size_t)(n)))

/** Says whether a label of an enumeration names several values, so that
 * describe writes the value in parentheses after it; called as (labels,
 * n, label).
 *
 * @param labels  The enumeration's labels.
 * @param label   The label.
 * @return        Whether its entries hold more than one value. */
bool xtce_pk_labels_several(xtce_pk_labels_ref labels, const char* label);
#define xtce_pk_labels_several(labels, n, label)                           \
	xtce_pk_labels_several(                                            \
		XTCE_LIT_(xtce_pk_labels_ref, (labels), (size_t)(n)),      \
		(label))

/** Writes a scan error's message into a buffer, as snprintf does: where,
 * in which field, what was expected and what was found; called as (e,
 * buf, cap), where `buf` may be NULL when `cap` is 0.
 *
 * @param e    The error.
 * @param buf  Where to write the message, NUL-terminated.
 * @return     The message's length, as snprintf returns it: more than
 *             the buffer's size less one if it was cut short. */
int xtce_pk_scan_error_message(const xtce_pk_scan_error* e,
			       xtce_bytes_mut buf);
#define xtce_pk_scan_error_message(e, buf, cap) \
	xtce_pk_scan_error_message((e), XTCE_MUT0((buf), (cap)))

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
	/* Whether the stream is inverted. */
	bool inverted;
	/* What `inverted` and AutoInvert invert, as --resolve-open
	 * invert-target reads it: the decoded bits when true (decoded-bits),
	 * the levels before decoding when false (levels). */
	bool invert_bits;
	/* Whether inverting the levels inverts an NRZM or NRZS stream's
	 * starting level too, as --resolve-open
	 * start-level:before-inversion reads it, not leaves it as it is
	 * after the inversion (after-inversion). */
	bool invert_start;
	/* Whether an NRZM or NRZS stream's starting level is 1, as
	 * --resolve-open start-level-value:one reads it, not 0 (zero). */
	bool start_one;
	/* The level before, for NRZM and NRZS, after any inversion of the
	 * levels. */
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

/* Which frames a fixed frame stream gives, as --resolve-open
 * frames-given reads it: an xtce_pk_frame_spec's frames_given. */
enum {
	/* The bytes that would complete a frame whose pattern was found
	 * outside Lock stop the synchronizer with
	 * XTCE_PK_FRAME_OUTSIDE_LOCK (reject). */
	XTCE_PK_FRAMES_REJECT = 0,
	/* Only the frames whose patterns are found in Lock are given
	 * (locked-only). */
	XTCE_PK_FRAMES_LOCKED_ONLY = 1,
	/* Those, and each frame whose pattern takes the stream into Lock
	 * (from-locking-frame). */
	XTCE_PK_FRAMES_FROM_LOCKING = 2
};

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
	/* How many frames in a row Verify needs after the one Search found;
	 * 0 locks on that one. */
	unsigned verify;
	/* How many frames in a row Check needs. */
	unsigned check;
	/* With a `check` of 0, whether Check goes back to Lock at the time of
	 * the miss that took the stream there (--resolve-open
	 * check-zero:relock-at-once), not on to Search (search-at-once). */
	bool check_relock;
	/* Which frames are given (--resolve-open frames-given):
	 * XTCE_PK_FRAMES_REJECT, XTCE_PK_FRAMES_LOCKED_ONLY or
	 * XTCE_PK_FRAMES_FROM_LOCKING; any other value is read as
	 * XTCE_PK_FRAMES_REJECT. */
	int frames_given;
	/* How many bits Search passes before it inverts the stream; 0
	 * never. */
	uint64_t invert_after;
	/* The line code, XTCE_PK_NRZL to XTCE_PK_BIPHASE_S. */
	int pcm;
	/* Whether the stream is inverted. */
	bool inverted;
	/* How many times Verify fails, since the stream was last locked or
	 * inverted, before AutoInvert inverts it; 0 never. */
	unsigned invert_fails;
	/* Whether losing the lock undoes AutoInvert's inversion. */
	bool invert_revert;
	/* What `inverted` and AutoInvert invert, as --resolve-open
	 * invert-target reads it: the decoded bits when true (decoded-bits),
	 * the levels before decoding when false (levels). */
	bool invert_bits;
	/* Whether inverting the levels inverts an NRZM or NRZS stream's
	 * starting level too (--resolve-open
	 * start-level:before-inversion), not leaves it as it is after the
	 * inversion (after-inversion). */
	bool invert_start;
	/* Whether an NRZM or NRZS stream's starting level is 1
	 * (--resolve-open start-level-value:one), not 0 (zero). */
	bool start_one;
	/* The stream's qualified name, a string constant, which an error of
	 * its InvertAlgorithm names; or NULL. */
	const char* stream;
	/* The name of the stream's InvertAlgorithm, a string constant, or
	 * NULL for none. */
	const char* inverter;
} xtce_pk_frame_spec;

/* Finds the frames of a FixedFrameStream in a stream of bytes, by the state
 * machine XTCE describes: in Search, it looks for the sync pattern at every
 * bit; in Verify, it needs `verify` frames in a row after the one Search
 * found whose patterns are where the frame length (give or take `aperture`
 * bits) says, then it locks, or with a `verify` of 0 locks on the pattern
 * Search found.  It
 * gives the frames `frames_given` says: those whose patterns it found in
 * Lock, and under XTCE_PK_FRAMES_FROM_LOCKING the frame whose pattern took
 * it into Lock, each once the place of the pattern after it has come; under
 * XTCE_PK_FRAMES_REJECT a frame found outside Lock stops it.  In Lock, a
 * missed pattern sends it to Check, where `check` good patterns in a row
 * lock it again and a missed one sends it back to Search; a `check` of 0
 * goes back to Lock, or on to Search, at once, as `check_relock` says.
 * Searching `invert_after` bits (when not 0) without finding a pattern, or
 * Verify failing `invert_fails` times (when not 0), inverts the bits, and
 * losing the lock undoes that when `invert_revert` is set.  It keeps up to
 * `cap` bits in `bits` and builds frames in `frame`; the generated stream
 * types hold both.  Only `invert` is set by the application, after
 * xtce_pk_frame_sync_init; the other fields are the library's. */
/* An InvertAlgorithm: puts into *out what a bit is once AutoInvert has
 * inverted the stream, in place of its complement, or what a level is, in
 * place of its inversion, when the spec's invert_bits is false, 0 or 1, and
 * returns true, or returns false if it can't say.  False stops the
 * synchronizer with an error, as does an answer that is neither 0 nor 1. */
typedef bool (*xtce_pk_invert_fn)(uint8_t bit, uint8_t* out);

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
	/* Whether the current frame is given once the place of the pattern
	 * after it has come, as the spec's frames_given says. */
	bool cur_given;
	/* The state the current frame's pattern was found in,
	 * XTCE_PK_SEARCH to XTCE_PK_CHECK. */
	int cur_from;
	/* Where the last frame whose pattern was found starts. */
	size_t last;
	/* How many patterns in a row have been found, in Verify or
	 * Check. */
	unsigned good;
	/* How many bits Search has passed since it inverted the stream. */
	uint64_t searched;
	/* How many times Verify has failed since the stream was last locked
	 * or inverted. */
	unsigned fails;
	/* 1 if AutoInvert has inverted the stream, else 0. */
	uint8_t flip;
	/* How many times it has entered each state, indexed by
	 * XTCE_PK_SEARCH to XTCE_PK_CHECK; starting in Search isn't
	 * counted. */
	uint64_t entered[4];
	/* The stream's InvertAlgorithm, as xtce_pk_invert_fn, or NULL for
	 * the complement or the inversion. */
	xtce_pk_invert_fn invert;
	/* Where a frame's bytes are built. */
	xtce_bytes_mut frame;
} xtce_pk_frame_sync;

/* A CustomStream's DecodingAlgorithm: gives `out` (with `out_ctx`) the
 * decoded bytes of the next `len` bytes of the encoded stream, in pieces of
 * any size, and returns true, or returns false if it can't decode them,
 * which stops the stream with XTCE_PK_DECODE_FAILED; `ctx` is what the
 * application gave the stream. */
typedef bool (*xtce_pk_stream_decode_fn)(void* ctx, const uint8_t* data,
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

/* Where a FixedFrameStream's synchronizer stands between the bytes pushed
 * to it, as xtce_pk_frame_sync_status gives it. */
typedef struct xtce_pk_sync_status {
	/* XTCE_PK_SEARCH, XTCE_PK_VERIFY, XTCE_PK_LOCK or XTCE_PK_CHECK. */
	int state;
	/* In Verify or Check, the good patterns in a row found so far in
	 * that state, not counting the one Search found; 0 in Search and
	 * Lock. */
	unsigned good;
	/* Whether AutoInvert has inverted the stream. */
	bool inverted;
	/* How many times it has entered each state, indexed by
	 * XTCE_PK_SEARCH to XTCE_PK_CHECK; starting in Search isn't
	 * counted, so a caller that looks now and then can tell which
	 * changes it didn't see. */
	uint64_t entered[4];
} xtce_pk_sync_status;

/** Gives where a FixedFrameStream's synchronizer stands: its state, how
 * far Verify or Check has got, whether AutoInvert has inverted the
 * stream, and how many times it has entered each state.  It allocates
 * nothing.
 *
 * @param s  The synchronizer.
 * @return   Its status. */
xtce_pk_sync_status xtce_pk_frame_sync_status(const xtce_pk_frame_sync* s);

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
 * @param s    The state.
 * @param i    The bit's position in the whole stream, at least the base.
 * @param out  Where the bit goes.
 * @param err  Where an error is recorded, or NULL.
 * @return     XTCE_PK_OK, or XTCE_PK_INVERT_FAILED or
 *             XTCE_PK_INVERT_ANSWER when the InvertAlgorithm's answer
 *             can't be used. */
int xtce_pk_frame_bit(const xtce_pk_frame_sync* s, size_t i, uint8_t* out,
		      xtce_pk_error* err);

/** Checks for the sync pattern, allowing the spec's `max_errors` wrong
 * bits.
 *
 * @param s    The state.
 * @param at   The bit, in the whole stream, the frame would start at.
 * @param out  Where whether the pattern is there, at its `location` in
 *             the frame, goes.
 * @param err  Where an error is recorded, or NULL.
 * @return     XTCE_PK_OK, or XTCE_PK_INVERT_FAILED or
 *             XTCE_PK_INVERT_ANSWER when the InvertAlgorithm's answer
 *             can't be used. */
int xtce_pk_frame_matches(const xtce_pk_frame_sync* s, size_t at, bool* out,
			  xtce_pk_error* err);

/** Gives the frame at a position to a callback.
 *
 * @param s    The state.
 * @param at   The bit, in the whole stream, the frame starts at.
 * @param f    The callback.
 * @param ctx  What to pass `f`.
 * @param err  Where an error is recorded, or NULL.
 * @return     XTCE_PK_OK, or XTCE_PK_INVERT_FAILED or
 *             XTCE_PK_INVERT_ANSWER when the InvertAlgorithm's answer
 *             can't be used, `f` not called. */
int xtce_pk_frame_emit(xtce_pk_frame_sync* s, size_t at, xtce_pk_frame_fn f,
		       void* ctx, xtce_pk_error* err);

/** Runs the state machine of xtce_pk_frame_sync over the bits it holds,
 * then drops the bits it no longer needs.
 *
 * @param s    The state.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`.
 * @param err  Where an error is recorded, or NULL.
 * @return     XTCE_PK_OK, or XTCE_PK_INVERT_FAILED or
 *             XTCE_PK_INVERT_ANSWER when the InvertAlgorithm's answer
 *             can't be used, or XTCE_PK_FRAME_OUTSIDE_LOCK when the
 *             spec's frames_given is XTCE_PK_FRAMES_REJECT and the bits
 *             complete a frame found outside Lock, either of which
 *             stops it, keeping every bit it holds. */
int xtce_pk_frame_run(xtce_pk_frame_sync* s, xtce_pk_frame_fn f, void* ctx,
		      xtce_pk_error* err);

/** Takes the next bytes of a FixedFrameStream, and gives `f` each frame
 * they complete; called as (s, data, len, f, ctx, err).
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`.
 * @param err   Where an error is recorded, or NULL.
 * @return      XTCE_PK_OK, or XTCE_PK_INVERT_FAILED or
 *              XTCE_PK_INVERT_ANSWER when the InvertAlgorithm's answer
 *              can't be used, or XTCE_PK_FRAME_OUTSIDE_LOCK when the
 *              spec's frames_given is XTCE_PK_FRAMES_REJECT and the
 *              bytes complete a frame found outside Lock, either of
 *              which stops it: the bytes after the one it was taking
 *              are not taken. */
int xtce_pk_frame_sync_push(xtce_pk_frame_sync* s, xtce_bytes_ref data,
			    xtce_pk_frame_fn f, void* ctx, xtce_pk_error* err);
#define xtce_pk_frame_sync_push(s, data, len, f, ctx, err)               \
	xtce_pk_frame_sync_push((s), XTCE_REF0((data), (len)), (f), (ctx), \
				(err))

/* An InvertAlgorithm, as the synchronizer's `invert`, given first the
 * `ctx` its call was given, such as the inputs of its algorithm. */
typedef bool (*xtce_pk_invert_ctx_fn)(const void* ctx, uint8_t bit,
				      uint8_t* out);

/** Takes the next bytes of a FixedFrameStream, as xtce_pk_frame_sync_push
 * does, with an InvertAlgorithm given `invert_ctx` in place of the
 * synchronizer's `invert`; called as (s, data, len, f, ctx, invert,
 * invert_ctx, err).
 *
 * @param s           The state.
 * @param data        The bytes.
 * @param f           Given each frame found.
 * @param ctx         What to pass `f`.
 * @param invert      What a bit is once AutoInvert inverts the stream, or
 *                    NULL to complement it.
 * @param invert_ctx  What `invert` is given first, such as the inputs of
 *                    its algorithm; used only during the call.
 * @param err         Where an error is recorded, or NULL.
 * @return            As xtce_pk_frame_sync_push. */
int xtce_pk_frame_sync_push_ctx(xtce_pk_frame_sync* s, xtce_bytes_ref data,
				xtce_pk_frame_fn f, void* ctx,
				xtce_pk_invert_ctx_fn invert,
				const void* invert_ctx, xtce_pk_error* err);
#define xtce_pk_frame_sync_push_ctx(s, data, len, f, ctx, invert,      \
				    invert_ctx, err)                   \
	xtce_pk_frame_sync_push_ctx((s), XTCE_REF0((data), (len)), (f), \
				    (ctx), (invert), (invert_ctx), (err))

/* What a variable frame stream does with a frame longer than the largest
 * container it holds, as --resolve-open frame-too-long reads it: an
 * xtce_pk_flag_spec's too_long. */
enum {
	/* The bytes that complete such a frame stop the synchronizer with
	 * XTCE_PK_FRAME_TOO_LONG (reject). */
	XTCE_PK_LONG_REJECT = 0,
	/* The frame's first max_bits are given (truncate). */
	XTCE_PK_LONG_TRUNCATE = 1
};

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
	/* Whether the stream is inverted. */
	bool inverted;
	/* Whether `inverted` complements the decoded bits (--resolve-open
	 * invert-target:decoded-bits), not inverts the levels before
	 * decoding (levels). */
	bool invert_bits;
	/* Whether inverting the levels inverts an NRZM or NRZS stream's
	 * starting level too (--resolve-open
	 * start-level:before-inversion), not leaves it as it is after the
	 * inversion (after-inversion). */
	bool invert_start;
	/* Whether an NRZM or NRZS stream's starting level is 1
	 * (--resolve-open start-level-value:one), not 0 (zero). */
	bool start_one;
	/* What is done with a frame of more than max_bits, as
	 * --resolve-open frame-too-long reads it: XTCE_PK_LONG_REJECT or
	 * XTCE_PK_LONG_TRUNCATE; any other value is read as
	 * XTCE_PK_LONG_REJECT. */
	int too_long;
	/* The stream's qualified name, a string constant, which an error of
	 * its synchronizer names; or NULL. */
	const char* stream;
} xtce_pk_flag_spec;

/* Finds the frames of a VariableFrameStream in a stream of bytes: frames lie
 * between flags, each `flag_bits` ones (or zeros, unless `flag_ones`) with a
 * bit of the other kind on either side, and a bit of the other kind is
 * stuffed into a frame after `flag_bits - 1` in a row, which this removes.
 * More than `flag_bits` in a row abort the frame; frames are found again
 * from the next flag.  A frame of more than `max_bits` is cut to its first
 * `max_bits` or refused, as the spec's `too_long` says.  It keeps up to
 * `cap` bits (max_bits + flag_bits + 2) in `bits` and builds frames in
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
 * a frame at a flag, aborts one that has more than `flag_bits` in a row,
 * and cuts or refuses one longer than `max_bits`, as the spec's
 * `too_long` says.
 *
 * @param s    The state.
 * @param b    The bit, 0 or 1.
 * @param f    Given each frame found.
 * @param ctx  What to pass `f`.
 * @param err  Where an error is recorded, or NULL.
 * @return     XTCE_PK_OK, or XTCE_PK_FRAME_TOO_LONG when the bit ends a
 *             frame of more than max_bits and the spec's too_long is
 *             XTCE_PK_LONG_REJECT; the synchronizer goes on from the
 *             flag after the frame. */
int xtce_pk_flag_bit(xtce_pk_flag_sync* s, uint8_t b, xtce_pk_frame_fn f,
		     void* ctx, xtce_pk_error* err);

/** Takes the next bytes of a VariableFrameStream, and gives `f` each frame
 * they complete; called as (s, data, len, f, ctx, err).
 *
 * @param s     The state.
 * @param data  The bytes.
 * @param f     Given each frame found.
 * @param ctx   What to pass `f`.
 * @param err   Where an error is recorded, or NULL.
 * @return      XTCE_PK_OK, or XTCE_PK_FRAME_TOO_LONG when the bytes
 *              complete a frame of more than max_bits and the spec's
 *              too_long is XTCE_PK_LONG_REJECT, which stops it: the bits
 *              after the one that ended the frame are not taken. */
int xtce_pk_flag_sync_push(xtce_pk_flag_sync* s, xtce_bytes_ref data,
			   xtce_pk_frame_fn f, void* ctx, xtce_pk_error* err);
#define xtce_pk_flag_sync_push(s, data, len, f, ctx, err)                  \
	xtce_pk_flag_sync_push((s), XTCE_REF0((data), (len)), (f), (ctx), \
			       (err))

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

/* ======================================================================
 * libtcsxtce-parse
 *
 * What follows is libtcsxtce-parse's, not libtcsxtce's: link with
 * -ltcsxtce-parse (libtcsxtce-parse.a or libtcsxtce-parse.so), which
 * carries libtcsxtce's functions too, so that a program that reads XTCE
 * and runs generated codecs links one library.  A program that reads no
 * XTCE links libtcsxtce alone and never calls these.
 * ==================================================================== */

/* --- errors and strings ------------------------------------------------ */

/* The function succeeded. */
#define XTCE_PARSE_OK 0
/* The document couldn't be read or written, or a value given is invalid. */
#define XTCE_PARSE_FAILED (-1)
/* The size of an xtce_parse_error's message, with its NUL. */
#define XTCE_PARSE_MESSAGE_SIZE 256

/* Why a document couldn't be read or written, or its digest computed.
 * Each function that takes one fills it in when it fails, if it isn't
 * NULL.  The message is the Rust library's, which every language gives. */
typedef struct xtce_parse_error {
	/* What is wrong, NUL-terminated, cut short if need be. */
	char message[XTCE_PARSE_MESSAGE_SIZE];
	/* The 1-based line in the document, or 0 when not tied to one. */
	size_t line;
	/* The 1-based column in the document, or 0 when not tied to one or
	 * when only the line is known. */
	size_t column;
} xtce_parse_error;

/* --- digests ----------------------------------------------------------- */

/* A SHA-256 digest of what an XTCE document means.  Two programs that
 * exchange packets were built from the same packet definitions if their
 * XTCE documents have the same digest, so each can send the other its
 * digest and compare, rather than describing the data in every message.
 * Every language computes the same digest, in the Rust library
 * tcsxtce-parse, whose digest module says exactly what it covers.  In
 * short, it leaves out comments and processing instructions, whitespace
 * between elements and around text, the order of attributes, namespace
 * prefixes, and the order of the children of elements that hold unordered
 * collections (xtce_digest_unordered).
 *
 * The document is read as XML 1.0 in UTF-8.  It is an error for it to be
 * malformed, to declare another encoding, to have a DOCTYPE, or to have a
 * root element other than SpaceSystem.
 *
 * A mission whose definitions are split across several documents has one
 * digest for the set (xtce_digest_set, xtce_digest_files): the SHA-256
 * hash of the documents' encodings, sorted by their bytes and concatenated.  It
 * doesn't depend on the order the documents are given in, and the digest
 * of a set of one document is that document's digest.
 *
 * Computing a digest allocates memory, so do it at start-up, not in code
 * that must not allocate.  The functions return XTCE_PARSE_OK, or
 * XTCE_PARSE_FAILED after filling in *err (which may be NULL).  Any number
 * of threads may compute digests at once. */

/* The bytes of a digest. */
#define XTCE_DIGEST_SIZE 32
/* The size of a digest in hex: 64 hex digits and a NUL. */
#define XTCE_DIGEST_HEX_SIZE 65

/* Documents the library reads: `len` of them at `ptr`, which is never
 * NULL. */
typedef struct xtce_bytes_refs {
	/* The first document. */
	const xtce_bytes_ref* ptr;
	/* How many documents there are. */
	size_t len;
} xtce_bytes_refs;

/* NUL-terminated strings the library reads: `len` of them at `ptr`, which
 * is never NULL. */
typedef struct xtce_strings_ref {
	/* The first string. */
	const char* const* ptr;
	/* How many strings there are. */
	size_t len;
} xtce_strings_ref;

/** Computes the SHA-256 hash (FIPS 180-4) of bytes; called as (data,
 * len, out), where `data` may be NULL when `len` is 0.
 *
 * @param data  The bytes.
 * @param out   Filled in with the 32 bytes of the hash. */
void xtce_sha256(xtce_bytes_ref data, xtce_bytes_mut out);
#define xtce_sha256(data, len, out)                                       \
	xtce_sha256(XTCE_REF0((const void*)(data), (len)),               \
		    XTCE_MUT((out), XTCE_DIGEST_SIZE))

/** Writes a digest as lowercase hex; called as (d, hex).
 *
 * @param d    The 32 bytes of the digest.
 * @param hex  Filled in with 64 hex digits and a NUL. */
void xtce_digest_hex(xtce_bytes_ref d, xtce_bytes_mut hex);
#define xtce_digest_hex(d, hex)                                           \
	xtce_digest_hex(XTCE_REF((d), XTCE_DIGEST_SIZE),                 \
			XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE))

/** Computes the digest of an XTCE document, as 32 bytes: what programs
 * send each other to compare; called as (data, len, out, err).
 *
 * @param data  The document.
 * @param out   Filled in with the digest.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_bytes(xtce_bytes_ref data, xtce_bytes_mut out,
		      xtce_parse_error* err);
#define xtce_digest_bytes(data, len, out, err)                            \
	xtce_digest_bytes(XTCE_REF0((const void*)(data), (len)),         \
			  XTCE_MUT((out), XTCE_DIGEST_SIZE), (err))

/** Computes the digest of an XTCE document, as lowercase hex; called as
 * (data, len, hex, err).
 *
 * @param data  The document.
 * @param hex   Filled in with 64 hex digits and a NUL.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest(xtce_bytes_ref data, xtce_bytes_mut hex,
		xtce_parse_error* err);
#define xtce_digest(data, len, hex, err)                                  \
	xtce_digest(XTCE_REF0((const void*)(data), (len)),               \
		    XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE), (err))

/** Computes the digest of an XTCE document held as a C string, as
 * lowercase hex; called as (text, hex, err).
 *
 * @param text  The document, NUL-terminated.
 * @param hex   Filled in with 64 hex digits and a NUL.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_string(const char* text, xtce_bytes_mut hex,
		       xtce_parse_error* err);
#define xtce_digest_string(text, hex, err)                                \
	xtce_digest_string((text), XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE),\
			   (err))

/** Computes the digest of the XTCE document in a file, as 32 bytes;
 * called as (path, out, err).
 *
 * @param path  The file's name.
 * @param out   Filled in with the digest.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_file_bytes(const char* path, xtce_bytes_mut out,
			   xtce_parse_error* err);
#define xtce_digest_file_bytes(path, out, err)                            \
	xtce_digest_file_bytes((path), XTCE_MUT((out), XTCE_DIGEST_SIZE),\
			       (err))

/** Computes the digest of the XTCE document in a file, as lowercase hex;
 * called as (path, hex, err).
 *
 * @param path  The file's name.
 * @param hex   Filled in with 64 hex digits and a NUL.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_file(const char* path, xtce_bytes_mut hex,
		     xtce_parse_error* err);
#define xtce_digest_file(path, hex, err)                                  \
	xtce_digest_file((path), XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE),  \
			 (err))

/** Computes the digest of a set of XTCE documents, as 32 bytes; called as
 * (docs, n, out, err), where `docs` points to `n` xtce_bytes_ref, which
 * XTCE_REF makes.
 *
 * @param docs  The documents, in any order.
 * @param out   Filled in with the digest.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_set_bytes(xtce_bytes_refs docs, xtce_bytes_mut out,
			  xtce_parse_error* err);
#define xtce_digest_set_bytes(docs, n, out, err)                          \
	xtce_digest_set_bytes(                                            \
		XTCE_LIT_(xtce_bytes_refs, (docs), (size_t)(n)),          \
		XTCE_MUT((out), XTCE_DIGEST_SIZE), (err))

/** Computes the digest of a set of XTCE documents, as lowercase hex;
 * called as (docs, n, hex, err), as xtce_digest_set_bytes is.
 *
 * @param docs  The documents, in any order.
 * @param hex   Filled in with 64 hex digits and a NUL.
 * @param err   Filled in on failure; may be NULL.
 * @return      XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *              *err. */
int xtce_digest_set(xtce_bytes_refs docs, xtce_bytes_mut hex,
		    xtce_parse_error* err);
#define xtce_digest_set(docs, n, hex, err)                                \
	xtce_digest_set(XTCE_LIT_(xtce_bytes_refs, (docs), (size_t)(n)),  \
			XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE), (err))

/** Computes the digest of the set of XTCE documents in some files, as 32
 * bytes; called as (paths, n, out, err).
 *
 * @param paths  The files' names, in any order.
 * @param out    Filled in with the digest.
 * @param err    Filled in on failure; may be NULL.
 * @return       XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *               *err. */
int xtce_digest_files_bytes(xtce_strings_ref paths, xtce_bytes_mut out,
			    xtce_parse_error* err);
#define xtce_digest_files_bytes(paths, n, out, err)                       \
	xtce_digest_files_bytes(                                          \
		XTCE_LIT_(xtce_strings_ref, (paths), (size_t)(n)),        \
		XTCE_MUT((out), XTCE_DIGEST_SIZE), (err))

/** Computes the digest of the set of XTCE documents in some files, as
 * lowercase hex; called as (paths, n, hex, err).
 *
 * @param paths  The files' names, in any order.
 * @param hex    Filled in with 64 hex digits and a NUL.
 * @param err    Filled in on failure; may be NULL.
 * @return       XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *               *err. */
int xtce_digest_files(xtce_strings_ref paths, xtce_bytes_mut hex,
		      xtce_parse_error* err);
#define xtce_digest_files(paths, n, hex, err)                             \
	xtce_digest_files(XTCE_LIT_(xtce_strings_ref, (paths), (size_t)(n)),\
			  XTCE_MUT((hex), XTCE_DIGEST_HEX_SIZE), (err))

/** Computes the canonical encoding of an XTCE document, whose SHA-256
 * hash is its digest, copying as much of it as fits; called as (data, len, out,
 * cap, total, err), where `out` may be NULL when `cap` is 0.
 *
 * @param data   The document.
 * @param out    Where the encoding goes.
 * @param total  Set to the encoding's whole length, which is more than
 *               `cap` if it was cut short.
 * @param err    Filled in on failure; may be NULL.
 * @return       XTCE_PARSE_OK, or XTCE_PARSE_FAILED after filling in
 *               *err. */
int xtce_digest_encoding(xtce_bytes_ref data, xtce_bytes_mut out,
			 size_t* total, xtce_parse_error* err);
#define xtce_digest_encoding(data, len, out, cap, total, err)             \
	xtce_digest_encoding(XTCE_REF0((const void*)(data), (len)),      \
			     XTCE_MUTN_((out), (cap)), (total), (err))

/** Gives the name of an element whose children may come in any order
 * without changing what a document means, as every runtime lists them.
 *
 * @param i  Its place in the list, from 0.
 * @return   The name, or NULL past the end of the list. */
const char* xtce_digest_unordered(size_t i);

/* --- the XTCE tree ---------------------------------------------------- */

/* @generated-begin: the XTCE tree (make generate) */
/* @generated automatically by tcs-xtce (rust/tcs-xtce-binding) from
 * references/SpaceSystem.xsd.
 * Any changes made to this file will be lost when it is regenerated;
 * change rust/tcs-xtce-binding instead and run `make generate`.
 * tcs-xtce: https://github.com/vomlehn/tcs-xtce
 * Rust crate: https://crates.io/crates/tcs-xtce
 * The C structs of the XTCE tree, the values of its enumerations and the
 * callbacks of reading it: see rust/tcs-xtce-binding/src/emit_c.rs. */

/* The structs of the tree, declared before any holds another. */
typedef struct xtce_parameter_instance_ref_type
	xtce_parameter_instance_ref_type;
typedef struct xtce_comparison_check_choice xtce_comparison_check_choice;
typedef struct xtce_comparison_check_type xtce_comparison_check_type;
typedef struct xtce_an_ded_conditions_choice xtce_an_ded_conditions_choice;
typedef struct xtce_an_ded_conditions_type xtce_an_ded_conditions_type;
typedef struct xtce_o_red_conditions_choice xtce_o_red_conditions_choice;
typedef struct xtce_o_red_conditions_type xtce_o_red_conditions_type;
typedef struct xtce_alias_type xtce_alias_type;
typedef struct xtce_alias_set_type xtce_alias_set_type;
typedef struct xtce_ancillary_data_type xtce_ancillary_data_type;
typedef struct xtce_ancillary_data_set_type xtce_ancillary_data_set_type;
typedef struct xtce_algorithm_text_type xtce_algorithm_text_type;
typedef struct xtce_external_algorithm_type xtce_external_algorithm_type;
typedef struct xtce_external_algorithm_set_type
	xtce_external_algorithm_set_type;
typedef struct xtce_input_parameter_instance_ref_type
	xtce_input_parameter_instance_ref_type;
typedef struct xtce_constant_type xtce_constant_type;
typedef struct xtce_input_set_choice xtce_input_set_choice;
typedef struct xtce_input_set_type xtce_input_set_type;
typedef struct xtce_input_algorithm_type xtce_input_algorithm_type;
typedef struct xtce_checksum_type xtce_checksum_type;
typedef struct xtce_crc_type xtce_crc_type;
typedef struct xtce_xor_type xtce_xor_type;
typedef struct xtce_parity_type xtce_parity_type;
typedef struct xtce_error_detect_correct_choice
	xtce_error_detect_correct_choice;
typedef struct xtce_error_detect_correct_type xtce_error_detect_correct_type;
typedef struct xtce_linear_adjustment_type xtce_linear_adjustment_type;
typedef struct xtce_dynamic_value_type xtce_dynamic_value_type;
typedef struct xtce_comparison_type xtce_comparison_type;
typedef struct xtce_comparison_list_type xtce_comparison_list_type;
typedef struct xtce_boolean_expression_choice xtce_boolean_expression_choice;
typedef struct xtce_boolean_expression_type xtce_boolean_expression_type;
typedef struct xtce_discrete_lookup_choice xtce_discrete_lookup_choice;
typedef struct xtce_discrete_lookup_type xtce_discrete_lookup_type;
typedef struct xtce_discrete_lookup_list_type xtce_discrete_lookup_list_type;
typedef struct xtce_integer_value_choice xtce_integer_value_choice;
typedef struct xtce_integer_value_type xtce_integer_value_type;
typedef struct xtce_binary_data_encoding_type xtce_binary_data_encoding_type;
typedef struct xtce_spline_point_type xtce_spline_point_type;
typedef struct xtce_spline_calibrator_type xtce_spline_calibrator_type;
typedef struct xtce_term_type xtce_term_type;
typedef struct xtce_polynomial_calibrator_type xtce_polynomial_calibrator_type;
typedef struct xtce_math_operation_calibrator_choice
	xtce_math_operation_calibrator_choice;
typedef struct xtce_math_operation_calibrator_type
	xtce_math_operation_calibrator_type;
typedef struct xtce_calibrator_choice xtce_calibrator_choice;
typedef struct xtce_calibrator_type xtce_calibrator_type;
typedef struct xtce_context_match_choice xtce_context_match_choice;
typedef struct xtce_context_match_type xtce_context_match_type;
typedef struct xtce_context_calibrator_type xtce_context_calibrator_type;
typedef struct xtce_context_calibrator_list_type
	xtce_context_calibrator_list_type;
typedef struct xtce_float_data_encoding_type xtce_float_data_encoding_type;
typedef struct xtce_integer_data_encoding_type xtce_integer_data_encoding_type;
typedef struct xtce_size_in_bits_fixed_type xtce_size_in_bits_fixed_type;
typedef struct xtce_leading_size_type xtce_leading_size_type;
typedef struct xtce_size_in_bits_type xtce_size_in_bits_type;
typedef struct xtce_variable_string_choice1 xtce_variable_string_choice1;
typedef struct xtce_variable_string_choice2 xtce_variable_string_choice2;
typedef struct xtce_variable_string_type xtce_variable_string_type;
typedef struct xtce_string_data_encoding_choice
	xtce_string_data_encoding_choice;
typedef struct xtce_string_data_encoding_type xtce_string_data_encoding_type;
typedef struct xtce_encoding_choice xtce_encoding_choice;
typedef struct xtce_encoding_type xtce_encoding_type;
typedef struct xtce_reference_time_choice xtce_reference_time_choice;
typedef struct xtce_reference_time_type xtce_reference_time_type;
typedef struct xtce_absolute_time_argument_type
	xtce_absolute_time_argument_type;
typedef struct xtce_absolute_time_parameter_type
	xtce_absolute_time_parameter_type;
typedef struct xtce_container_ref_type xtce_container_ref_type;
typedef struct xtce_parameter_ref_type xtce_parameter_ref_type;
typedef struct xtce_change_value_type xtce_change_value_type;
typedef struct xtce_parameter_value_change_type
	xtce_parameter_value_change_type;
typedef struct xtce_accepted_verifier_choice1 xtce_accepted_verifier_choice1;
typedef struct xtce_check_window_type xtce_check_window_type;
typedef struct xtce_check_window_algorithms_type
	xtce_check_window_algorithms_type;
typedef struct xtce_accepted_verifier_choice2 xtce_accepted_verifier_choice2;
typedef struct xtce_argument_assignment_type xtce_argument_assignment_type;
typedef struct xtce_argument_assignment_list_type
	xtce_argument_assignment_list_type;
typedef struct xtce_accepted_verifier_type xtce_accepted_verifier_type;
typedef struct xtce_member_type xtce_member_type;
typedef struct xtce_member_list_type xtce_member_list_type;
typedef struct xtce_aggregate_argument_type xtce_aggregate_argument_type;
typedef struct xtce_aggregate_parameter_type xtce_aggregate_parameter_type;
typedef struct xtce_match_criteria_choice xtce_match_criteria_choice;
typedef struct xtce_match_criteria_type xtce_match_criteria_type;
typedef struct xtce_alarm_conditions_type xtce_alarm_conditions_type;
typedef struct xtce_multi_range_type xtce_multi_range_type;
typedef struct xtce_alarm_multi_ranges_type xtce_alarm_multi_ranges_type;
typedef struct xtce_float_range_type xtce_float_range_type;
typedef struct xtce_alarm_ranges_type xtce_alarm_ranges_type;
typedef struct xtce_custom_alarm_type xtce_custom_alarm_type;
typedef struct xtce_output_parameter_ref_type xtce_output_parameter_ref_type;
typedef struct xtce_output_set_type xtce_output_set_type;
typedef struct xtce_on_parameter_update_trigger_type
	xtce_on_parameter_update_trigger_type;
typedef struct xtce_on_container_update_trigger_type
	xtce_on_container_update_trigger_type;
typedef struct xtce_on_periodic_rate_trigger_type
	xtce_on_periodic_rate_trigger_type;
typedef struct xtce_trigger_set_choice xtce_trigger_set_choice;
typedef struct xtce_trigger_set_type xtce_trigger_set_type;
typedef struct xtce_input_output_trigger_algorithm_type
	xtce_input_output_trigger_algorithm_type;
typedef struct xtce_triggered_math_operation_choice
	xtce_triggered_math_operation_choice;
typedef struct xtce_triggered_math_operation_type
	xtce_triggered_math_operation_type;
typedef struct xtce_math_algorithm_type xtce_math_algorithm_type;
typedef struct xtce_algorithm_set_choice xtce_algorithm_set_choice;
typedef struct xtce_algorithm_set_type xtce_algorithm_set_type;
typedef struct xtce_argument_instance_ref_type xtce_argument_instance_ref_type;
typedef struct xtce_argument_comparison_check_choice1
	xtce_argument_comparison_check_choice1;
typedef struct xtce_argument_comparison_check_choice2
	xtce_argument_comparison_check_choice2;
typedef struct xtce_argument_comparison_check_type
	xtce_argument_comparison_check_type;
typedef struct xtce_argument_an_ded_conditions_choice
	xtce_argument_an_ded_conditions_choice;
typedef struct xtce_argument_an_ded_conditions_type
	xtce_argument_an_ded_conditions_type;
typedef struct xtce_argument_o_red_conditions_choice
	xtce_argument_o_red_conditions_choice;
typedef struct xtce_argument_o_red_conditions_type
	xtce_argument_o_red_conditions_type;
typedef struct xtce_argument_dynamic_value_choice
	xtce_argument_dynamic_value_choice;
typedef struct xtce_argument_dynamic_value_type
	xtce_argument_dynamic_value_type;
typedef struct xtce_argument_comparison_choice xtce_argument_comparison_choice;
typedef struct xtce_argument_comparison_type xtce_argument_comparison_type;
typedef struct xtce_argument_comparison_list_type
	xtce_argument_comparison_list_type;
typedef struct xtce_argument_boolean_expression_choice
	xtce_argument_boolean_expression_choice;
typedef struct xtce_argument_boolean_expression_type
	xtce_argument_boolean_expression_type;
typedef struct xtce_argument_input_set_choice xtce_argument_input_set_choice;
typedef struct xtce_argument_input_set_type xtce_argument_input_set_type;
typedef struct xtce_argument_input_algorithm_type
	xtce_argument_input_algorithm_type;
typedef struct xtce_argument_discrete_lookup_choice
	xtce_argument_discrete_lookup_choice;
typedef struct xtce_argument_discrete_lookup_type
	xtce_argument_discrete_lookup_type;
typedef struct xtce_argument_discrete_lookup_list_type
	xtce_argument_discrete_lookup_list_type;
typedef struct xtce_argument_location_in_container_in_bits_choice
	xtce_argument_location_in_container_in_bits_choice;
typedef struct xtce_argument_location_in_container_in_bits_type
	xtce_argument_location_in_container_in_bits_type;
typedef struct xtce_argument_integer_value_choice
	xtce_argument_integer_value_choice;
typedef struct xtce_argument_integer_value_type
	xtce_argument_integer_value_type;
typedef struct xtce_argument_repeat_type xtce_argument_repeat_type;
typedef struct xtce_argument_match_criteria_choice
	xtce_argument_match_criteria_choice;
typedef struct xtce_argument_match_criteria_type
	xtce_argument_match_criteria_type;
typedef struct xtce_argument_argument_ref_entry_type
	xtce_argument_argument_ref_entry_type;
typedef struct xtce_argument_dimension_type xtce_argument_dimension_type;
typedef struct xtce_argument_dimension_list_type
	xtce_argument_dimension_list_type;
typedef struct xtce_argument_array_argument_ref_entry_type
	xtce_argument_array_argument_ref_entry_type;
typedef struct xtce_dimension_type xtce_dimension_type;
typedef struct xtce_dimension_list_type xtce_dimension_list_type;
typedef struct xtce_argument_array_parameter_ref_entry_type
	xtce_argument_array_parameter_ref_entry_type;
typedef struct xtce_unit_type xtce_unit_type;
typedef struct xtce_unit_set_type xtce_unit_set_type;
typedef struct xtce_argument_binary_data_encoding_type
	xtce_argument_binary_data_encoding_type;
typedef struct xtce_argument_variable_string_choice1
	xtce_argument_variable_string_choice1;
typedef struct xtce_argument_variable_string_choice2
	xtce_argument_variable_string_choice2;
typedef struct xtce_argument_variable_string_type
	xtce_argument_variable_string_type;
typedef struct xtce_argument_string_data_encoding_choice
	xtce_argument_string_data_encoding_choice;
typedef struct xtce_argument_string_data_encoding_type
	xtce_argument_string_data_encoding_type;
typedef struct xtce_argument_container_ref_entry_type
	xtce_argument_container_ref_entry_type;
typedef struct xtce_argument_container_segment_ref_entry_type
	xtce_argument_container_segment_ref_entry_type;
typedef struct xtce_value_enumeration_type xtce_value_enumeration_type;
typedef struct xtce_enumeration_list_type xtce_enumeration_list_type;
typedef struct xtce_argument_fixed_value_entry_type
	xtce_argument_fixed_value_entry_type;
typedef struct xtce_number_format_type xtce_number_format_type;
typedef struct xtce_to_string_type xtce_to_string_type;
typedef struct xtce_argument_indirect_parameter_ref_entry_type
	xtce_argument_indirect_parameter_ref_entry_type;
typedef struct xtce_argument_type xtce_argument_type;
typedef struct xtce_argument_list_type xtce_argument_list_type;
typedef struct xtce_argument_math_operation_choice
	xtce_argument_math_operation_choice;
typedef struct xtce_argument_math_operation_type
	xtce_argument_math_operation_type;
typedef struct xtce_argument_parameter_ref_entry_type
	xtce_argument_parameter_ref_entry_type;
typedef struct xtce_argument_parameter_segment_ref_entry_type
	xtce_argument_parameter_segment_ref_entry_type;
typedef struct xtce_argument_stream_segment_entry_type
	xtce_argument_stream_segment_entry_type;
typedef struct xtce_integer_range_type xtce_integer_range_type;
typedef struct xtce_string_argument_choice xtce_string_argument_choice;
typedef struct xtce_string_argument_type xtce_string_argument_type;
typedef struct xtce_enumerated_argument_choice xtce_enumerated_argument_choice;
typedef struct xtce_enumerated_argument_type xtce_enumerated_argument_type;
typedef struct xtce_integer_argument_choice xtce_integer_argument_choice;
typedef struct xtce_valid_integer_range_set_type
	xtce_valid_integer_range_set_type;
typedef struct xtce_integer_argument_type xtce_integer_argument_type;
typedef struct xtce_binary_argument_choice xtce_binary_argument_choice;
typedef struct xtce_binary_argument_type xtce_binary_argument_type;
typedef struct xtce_float_argument_choice xtce_float_argument_choice;
typedef struct xtce_valid_float_range_set_type xtce_valid_float_range_set_type;
typedef struct xtce_float_argument_type xtce_float_argument_type;
typedef struct xtce_boolean_argument_choice xtce_boolean_argument_choice;
typedef struct xtce_boolean_argument_type xtce_boolean_argument_type;
typedef struct xtce_relative_time_argument_type
	xtce_relative_time_argument_type;
typedef struct xtce_array_argument_type xtce_array_argument_type;
typedef struct xtce_argument_type_set_choice xtce_argument_type_set_choice;
typedef struct xtce_argument_type_set_type xtce_argument_type_set_type;
typedef struct xtce_location_in_container_in_bits_choice
	xtce_location_in_container_in_bits_choice;
typedef struct xtce_location_in_container_in_bits_type
	xtce_location_in_container_in_bits_type;
typedef struct xtce_repeat_type xtce_repeat_type;
typedef struct xtce_time_association_type xtce_time_association_type;
typedef struct xtce_array_parameter_ref_entry_type
	xtce_array_parameter_ref_entry_type;
typedef struct xtce_array_parameter_type xtce_array_parameter_type;
typedef struct xtce_author_set_type xtce_author_set_type;
typedef struct xtce_auto_invert_type xtce_auto_invert_type;
typedef struct xtce_restriction_criteria_choice
	xtce_restriction_criteria_choice;
typedef struct xtce_restriction_criteria_type xtce_restriction_criteria_type;
typedef struct xtce_base_container_type xtce_base_container_type;
typedef struct xtce_base_meta_command_type xtce_base_meta_command_type;
typedef struct xtce_binary_alarm_choice xtce_binary_alarm_choice;
typedef struct xtce_binary_alarm_type xtce_binary_alarm_type;
typedef struct xtce_binary_context_alarm_choice
	xtce_binary_context_alarm_choice;
typedef struct xtce_binary_context_alarm_type xtce_binary_context_alarm_type;
typedef struct xtce_binary_context_alarm_list_type
	xtce_binary_context_alarm_list_type;
typedef struct xtce_binary_parameter_choice xtce_binary_parameter_choice;
typedef struct xtce_binary_parameter_type xtce_binary_parameter_type;
typedef struct xtce_meta_command_step_type xtce_meta_command_step_type;
typedef struct xtce_meta_command_step_list_type
	xtce_meta_command_step_list_type;
typedef struct xtce_block_meta_command_type xtce_block_meta_command_type;
typedef struct xtce_boolean_alarm_choice xtce_boolean_alarm_choice;
typedef struct xtce_boolean_alarm_type xtce_boolean_alarm_type;
typedef struct xtce_boolean_context_alarm_choice
	xtce_boolean_context_alarm_choice;
typedef struct xtce_boolean_context_alarm_type xtce_boolean_context_alarm_type;
typedef struct xtce_boolean_context_alarm_list_type
	xtce_boolean_context_alarm_list_type;
typedef struct xtce_boolean_parameter_choice xtce_boolean_parameter_choice;
typedef struct xtce_boolean_parameter_type xtce_boolean_parameter_type;
typedef struct xtce_change_alarm_ranges_type xtce_change_alarm_ranges_type;
typedef struct xtce_command_container_entry_list_choice
	xtce_command_container_entry_list_choice;
typedef struct xtce_command_container_entry_list_type
	xtce_command_container_entry_list_type;
typedef struct xtce_rate_in_stream_type xtce_rate_in_stream_type;
typedef struct xtce_rate_in_stream_with_stream_name_type
	xtce_rate_in_stream_with_stream_name_type;
typedef struct xtce_rate_in_stream_set_type xtce_rate_in_stream_set_type;
typedef struct xtce_container_binary_data_encoding_type
	xtce_container_binary_data_encoding_type;
typedef struct xtce_parameter_ref_entry_type xtce_parameter_ref_entry_type;
typedef struct xtce_parameter_segment_ref_entry_type
	xtce_parameter_segment_ref_entry_type;
typedef struct xtce_container_ref_entry_type xtce_container_ref_entry_type;
typedef struct xtce_container_segment_ref_entry_type
	xtce_container_segment_ref_entry_type;
typedef struct xtce_stream_segment_entry_type xtce_stream_segment_entry_type;
typedef struct xtce_indirect_parameter_ref_entry_type
	xtce_indirect_parameter_ref_entry_type;
typedef struct xtce_entry_list_choice xtce_entry_list_choice;
typedef struct xtce_entry_list_type xtce_entry_list_type;
typedef struct xtce_sequence_container_type xtce_sequence_container_type;
typedef struct xtce_command_container_set_type xtce_command_container_set_type;
typedef struct xtce_command_container_type xtce_command_container_type;
typedef struct xtce_string_parameter_choice xtce_string_parameter_choice;
typedef struct xtce_string_alarm_choice xtce_string_alarm_choice;
typedef struct xtce_string_alarm_level_type xtce_string_alarm_level_type;
typedef struct xtce_string_alarm_list_type xtce_string_alarm_list_type;
typedef struct xtce_string_alarm_type xtce_string_alarm_type;
typedef struct xtce_string_context_alarm_choice
	xtce_string_context_alarm_choice;
typedef struct xtce_string_context_alarm_type xtce_string_context_alarm_type;
typedef struct xtce_string_context_alarm_list_type
	xtce_string_context_alarm_list_type;
typedef struct xtce_string_parameter_type xtce_string_parameter_type;
typedef struct xtce_enumerated_parameter_choice
	xtce_enumerated_parameter_choice;
typedef struct xtce_enumeration_alarm_choice xtce_enumeration_alarm_choice;
typedef struct xtce_enumeration_alarm_level_type
	xtce_enumeration_alarm_level_type;
typedef struct xtce_enumeration_alarm_list_type
	xtce_enumeration_alarm_list_type;
typedef struct xtce_enumeration_alarm_type xtce_enumeration_alarm_type;
typedef struct xtce_enumeration_context_alarm_choice
	xtce_enumeration_context_alarm_choice;
typedef struct xtce_enumeration_context_alarm_type
	xtce_enumeration_context_alarm_type;
typedef struct xtce_enumeration_context_alarm_list_type
	xtce_enumeration_context_alarm_list_type;
typedef struct xtce_enumerated_parameter_type xtce_enumerated_parameter_type;
typedef struct xtce_integer_parameter_choice xtce_integer_parameter_choice;
typedef struct xtce_integer_data_valid_range_type
	xtce_integer_data_valid_range_type;
typedef struct xtce_numeric_alarm_choice xtce_numeric_alarm_choice;
typedef struct xtce_numeric_alarm_type xtce_numeric_alarm_type;
typedef struct xtce_numeric_context_alarm_choice
	xtce_numeric_context_alarm_choice;
typedef struct xtce_numeric_context_alarm_type xtce_numeric_context_alarm_type;
typedef struct xtce_numeric_context_alarm_list_type
	xtce_numeric_context_alarm_list_type;
typedef struct xtce_integer_parameter_type xtce_integer_parameter_type;
typedef struct xtce_float_parameter_choice xtce_float_parameter_choice;
typedef struct xtce_float_data_valid_range_type
	xtce_float_data_valid_range_type;
typedef struct xtce_float_parameter_type xtce_float_parameter_type;
typedef struct xtce_time_alarm_choice xtce_time_alarm_choice;
typedef struct xtce_time_alarm_ranges_type xtce_time_alarm_ranges_type;
typedef struct xtce_time_alarm_type xtce_time_alarm_type;
typedef struct xtce_time_context_alarm_choice xtce_time_context_alarm_choice;
typedef struct xtce_time_context_alarm_type xtce_time_context_alarm_type;
typedef struct xtce_time_context_alarm_list_type
	xtce_time_context_alarm_list_type;
typedef struct xtce_relative_time_parameter_type
	xtce_relative_time_parameter_type;
typedef struct xtce_parameter_type_set_choice xtce_parameter_type_set_choice;
typedef struct xtce_parameter_type_set_type xtce_parameter_type_set_type;
typedef struct xtce_physical_address_type xtce_physical_address_type;
typedef struct xtce_physical_address_set_type xtce_physical_address_set_type;
typedef struct xtce_parameter_properties_type xtce_parameter_properties_type;
typedef struct xtce_parameter_type xtce_parameter_type;
typedef struct xtce_parameter_set_choice xtce_parameter_set_choice;
typedef struct xtce_parameter_set_type xtce_parameter_set_type;
typedef struct xtce_transmission_constraint_choice
	xtce_transmission_constraint_choice;
typedef struct xtce_transmission_constraint_type
	xtce_transmission_constraint_type;
typedef struct xtce_transmission_constraint_list_type
	xtce_transmission_constraint_list_type;
typedef struct xtce_significance_type xtce_significance_type;
typedef struct xtce_context_significance_type xtce_context_significance_type;
typedef struct xtce_context_significance_list_type
	xtce_context_significance_list_type;
typedef struct xtce_interlock_type xtce_interlock_type;
typedef struct xtce_transferred_to_range_verifier_choice1
	xtce_transferred_to_range_verifier_choice1;
typedef struct xtce_transferred_to_range_verifier_choice2
	xtce_transferred_to_range_verifier_choice2;
typedef struct xtce_transferred_to_range_verifier_type
	xtce_transferred_to_range_verifier_type;
typedef struct xtce_sent_from_range_verifier_choice1
	xtce_sent_from_range_verifier_choice1;
typedef struct xtce_sent_from_range_verifier_choice2
	xtce_sent_from_range_verifier_choice2;
typedef struct xtce_sent_from_range_verifier_type
	xtce_sent_from_range_verifier_type;
typedef struct xtce_received_verifier_choice1 xtce_received_verifier_choice1;
typedef struct xtce_received_verifier_choice2 xtce_received_verifier_choice2;
typedef struct xtce_received_verifier_type xtce_received_verifier_type;
typedef struct xtce_queued_verifier_choice1 xtce_queued_verifier_choice1;
typedef struct xtce_queued_verifier_choice2 xtce_queued_verifier_choice2;
typedef struct xtce_queued_verifier_type xtce_queued_verifier_type;
typedef struct xtce_execution_verifier_choice1 xtce_execution_verifier_choice1;
typedef struct xtce_execution_verifier_choice2 xtce_execution_verifier_choice2;
typedef struct xtce_percent_complete_choice xtce_percent_complete_choice;
typedef struct xtce_percent_complete_type xtce_percent_complete_type;
typedef struct xtce_execution_verifier_type xtce_execution_verifier_type;
typedef struct xtce_complete_verifier_choice1 xtce_complete_verifier_choice1;
typedef struct xtce_complete_verifier_choice2 xtce_complete_verifier_choice2;
typedef struct xtce_complete_verifier_type xtce_complete_verifier_type;
typedef struct xtce_failed_verifier_choice1 xtce_failed_verifier_choice1;
typedef struct xtce_failed_verifier_choice2 xtce_failed_verifier_choice2;
typedef struct xtce_failed_verifier_type xtce_failed_verifier_type;
typedef struct xtce_verifier_set_type xtce_verifier_set_type;
typedef struct xtce_parameter_to_set_choice xtce_parameter_to_set_choice;
typedef struct xtce_parameter_to_set_type xtce_parameter_to_set_type;
typedef struct xtce_parameter_to_set_list_type xtce_parameter_to_set_list_type;
typedef struct xtce_parameter_to_suspend_alarms_on_type
	xtce_parameter_to_suspend_alarms_on_type;
typedef struct xtce_parameters_to_suspend_alarms_on_set_type
	xtce_parameters_to_suspend_alarms_on_set_type;
typedef struct xtce_meta_command_type xtce_meta_command_type;
typedef struct xtce_meta_command_set_choice xtce_meta_command_set_choice;
typedef struct xtce_meta_command_set_type xtce_meta_command_set_type;
typedef struct xtce_service_ref_type xtce_service_ref_type;
typedef struct xtce_fixed_frame_stream_choice xtce_fixed_frame_stream_choice;
typedef struct xtce_stream_ref_type xtce_stream_ref_type;
typedef struct xtce_sync_pattern_type xtce_sync_pattern_type;
typedef struct xtce_fixed_frame_sync_strategy_type
	xtce_fixed_frame_sync_strategy_type;
typedef struct xtce_fixed_frame_stream_type xtce_fixed_frame_stream_type;
typedef struct xtce_variable_frame_stream_choice
	xtce_variable_frame_stream_choice;
typedef struct xtce_flag_type xtce_flag_type;
typedef struct xtce_variable_frame_sync_strategy_type
	xtce_variable_frame_sync_strategy_type;
typedef struct xtce_variable_frame_stream_type xtce_variable_frame_stream_type;
typedef struct xtce_input_output_algorithm_type
	xtce_input_output_algorithm_type;
typedef struct xtce_custom_stream_type xtce_custom_stream_type;
typedef struct xtce_stream_set_choice xtce_stream_set_choice;
typedef struct xtce_stream_set_type xtce_stream_set_type;
typedef struct xtce_command_meta_data_type xtce_command_meta_data_type;
typedef struct xtce_container_ref_set_type xtce_container_ref_set_type;
typedef struct xtce_container_set_type xtce_container_set_type;
typedef struct xtce_note_set_type xtce_note_set_type;
typedef struct xtce_history_set_type xtce_history_set_type;
typedef struct xtce_header_type xtce_header_type;
typedef struct xtce_message_ref_type xtce_message_ref_type;
typedef struct xtce_message_ref_set_type xtce_message_ref_set_type;
typedef struct xtce_message_type xtce_message_type;
typedef struct xtce_message_set_type xtce_message_set_type;
typedef struct xtce_service_choice xtce_service_choice;
typedef struct xtce_service_type xtce_service_type;
typedef struct xtce_service_set_type xtce_service_set_type;
typedef struct xtce_telemetry_meta_data_type xtce_telemetry_meta_data_type;
typedef struct xtce_space_system_type xtce_space_system_type;

/* A value of the XTCE type `BasisType`: one of the XTCE_BASIS_TYPE_
 * constants. */
typedef int32_t xtce_basis_type;
/* The values of xtce_basis_type. */
enum {
	/* `perSecond`. */
	XTCE_BASIS_TYPE_PER_SECOND = 0,
	/* `perContainerUpdate`. */
	XTCE_BASIS_TYPE_PER_CONTAINER_UPDATE = 1,
};

/* A value of the XTCE type `BitOrderType`: one of the XTCE_BIT_ORDER_TYPE_
 * constants. */
typedef int32_t xtce_bit_order_type;
/* The values of xtce_bit_order_type. */
enum {
	/* `leastSignificantBitFirst`. */
	XTCE_BIT_ORDER_TYPE_LEAST_SIGNIFICANT_BIT_FIRST = 0,
	/* `mostSignificantBitFirst`. */
	XTCE_BIT_ORDER_TYPE_MOST_SIGNIFICANT_BIT_FIRST = 1,
};

/* A value of the XTCE type `ChangeBasisType`: one of the
 * XTCE_CHANGE_BASIS_TYPE_ constants. */
typedef int32_t xtce_change_basis_type;
/* The values of xtce_change_basis_type. */
enum {
	/* `absoluteChange`. */
	XTCE_CHANGE_BASIS_TYPE_ABSOLUTE_CHANGE = 0,
	/* `percentageChange`. */
	XTCE_CHANGE_BASIS_TYPE_PERCENTAGE_CHANGE = 1,
};

/* A value of the XTCE type `ChangeSpanType`: one of the
 * XTCE_CHANGE_SPAN_TYPE_ constants. */
typedef int32_t xtce_change_span_type;
/* The values of xtce_change_span_type. */
enum {
	/* `changePerSecond`. */
	XTCE_CHANGE_SPAN_TYPE_CHANGE_PER_SECOND = 0,
	/* `changePerSample`. */
	XTCE_CHANGE_SPAN_TYPE_CHANGE_PER_SAMPLE = 1,
};

/* A value of the XTCE type `CharacterWidthType`: one of the
 * XTCE_CHARACTER_WIDTH_TYPE_ constants. */
typedef int32_t xtce_character_width_type;
/* The values of xtce_character_width_type. */
enum {
	/* `8`. */
	XTCE_CHARACTER_WIDTH_TYPE_V8 = 0,
	/* `16`. */
	XTCE_CHARACTER_WIDTH_TYPE_V16 = 1,
	/* `32`. */
	XTCE_CHARACTER_WIDTH_TYPE_V32 = 2,
};

/* A value of the XTCE type `ChecksumnameType`: one of the
 * XTCE_CHECKSUMNAME_TYPE_ constants. */
typedef int32_t xtce_checksumname_type;
/* The values of xtce_checksumname_type. */
enum {
	/* `unix_sum`. */
	XTCE_CHECKSUMNAME_TYPE_UNIX_SUM = 0,
	/* `sum8`. */
	XTCE_CHECKSUMNAME_TYPE_SUM8 = 1,
	/* `sum16`. */
	XTCE_CHECKSUMNAME_TYPE_SUM16 = 2,
	/* `sum24`. */
	XTCE_CHECKSUMNAME_TYPE_SUM24 = 3,
	/* `sum32`. */
	XTCE_CHECKSUMNAME_TYPE_SUM32 = 4,
	/* `fletcher4`. */
	XTCE_CHECKSUMNAME_TYPE_FLETCHER4 = 5,
	/* `fletcher8`. */
	XTCE_CHECKSUMNAME_TYPE_FLETCHER8 = 6,
	/* `fletcher16`. */
	XTCE_CHECKSUMNAME_TYPE_FLETCHER16 = 7,
	/* `fletcher32`. */
	XTCE_CHECKSUMNAME_TYPE_FLETCHER32 = 8,
	/* `adler32`. */
	XTCE_CHECKSUMNAME_TYPE_ADLER32 = 9,
	/* `luhn`. */
	XTCE_CHECKSUMNAME_TYPE_LUHN = 10,
	/* `verhoeff`. */
	XTCE_CHECKSUMNAME_TYPE_VERHOEFF = 11,
	/* `damm`. */
	XTCE_CHECKSUMNAME_TYPE_DAMM = 12,
	/* `custom`. */
	XTCE_CHECKSUMNAME_TYPE_CUSTOM = 13,
};

/* A value of the XTCE type `ComparisonOperatorsType`: one of the
 * XTCE_COMPARISON_OPERATORS_TYPE_ constants. */
typedef int32_t xtce_comparison_operators_type;
/* The values of xtce_comparison_operators_type. */
enum {
	/* `==`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY = 0,
	/* `!=`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY2 = 1,
	/* `<`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY3 = 2,
	/* `<=`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY4 = 3,
	/* `>`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY5 = 4,
	/* `>=`. */
	XTCE_COMPARISON_OPERATORS_TYPE_EMPTY6 = 5,
};

/* A value of the XTCE type `ConcernLevelsType`: one of the
 * XTCE_CONCERN_LEVELS_TYPE_ constants. */
typedef int32_t xtce_concern_levels_type;
/* The values of xtce_concern_levels_type. */
enum {
	/* `normal`. */
	XTCE_CONCERN_LEVELS_TYPE_NORMAL = 0,
	/* `watch`. */
	XTCE_CONCERN_LEVELS_TYPE_WATCH = 1,
	/* `warning`. */
	XTCE_CONCERN_LEVELS_TYPE_WARNING = 2,
	/* `distress`. */
	XTCE_CONCERN_LEVELS_TYPE_DISTRESS = 3,
	/* `critical`. */
	XTCE_CONCERN_LEVELS_TYPE_CRITICAL = 4,
	/* `severe`. */
	XTCE_CONCERN_LEVELS_TYPE_SEVERE = 5,
};

/* A value of the XTCE type `ConsequenceLevelType`: one of the
 * XTCE_CONSEQUENCE_LEVEL_TYPE_ constants. */
typedef int32_t xtce_consequence_level_type;
/* The values of xtce_consequence_level_type. */
enum {
	/* `normal`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_NORMAL = 0,
	/* `vital`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_VITAL = 1,
	/* `critical`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_CRITICAL = 2,
	/* `forbidden`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_FORBIDDEN = 3,
	/* `user1`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_USER1 = 4,
	/* `user2`. */
	XTCE_CONSEQUENCE_LEVEL_TYPE_USER2 = 5,
};

/* A value of the XTCE type `FlagBitType`: one of the XTCE_FLAG_BIT_TYPE_
 * constants. */
typedef int32_t xtce_flag_bit_type;
/* The values of xtce_flag_bit_type. */
enum {
	/* `zeros`. */
	XTCE_FLAG_BIT_TYPE_ZEROS = 0,
	/* `ones`. */
	XTCE_FLAG_BIT_TYPE_ONES = 1,
};

/* A value of the XTCE type `FloatEncodingSizeInBitsType`: one of the
 * XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_ constants. */
typedef int32_t xtce_float_encoding_size_in_bits_type;
/* The values of xtce_float_encoding_size_in_bits_type. */
enum {
	/* `16`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V16 = 0,
	/* `32`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V32 = 1,
	/* `40`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V40 = 2,
	/* `48`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V48 = 3,
	/* `64`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V64 = 4,
	/* `80`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V80 = 5,
	/* `128`. */
	XTCE_FLOAT_ENCODING_SIZE_IN_BITS_TYPE_V128 = 6,
};

/* A value of the XTCE type `FloatEncodingType`: one of the
 * XTCE_FLOAT_ENCODING_TYPE_ constants. */
typedef int32_t xtce_float_encoding_type;
/* The values of xtce_float_encoding_type. */
enum {
	/* `IEEE754_1985`. */
	XTCE_FLOAT_ENCODING_TYPE_IEEE754_1985 = 0,
	/* `IEEE754`. */
	XTCE_FLOAT_ENCODING_TYPE_IEEE754 = 1,
	/* `MILSTD_1750A`. */
	XTCE_FLOAT_ENCODING_TYPE_MILSTD_1750_A = 2,
	/* `DEC`. */
	XTCE_FLOAT_ENCODING_TYPE_DEC = 3,
	/* `IBM`. */
	XTCE_FLOAT_ENCODING_TYPE_IBM = 4,
	/* `TI`. */
	XTCE_FLOAT_ENCODING_TYPE_TI = 5,
};

/* A value of the XTCE type `FloatSizeInBitsType`: one of the
 * XTCE_FLOAT_SIZE_IN_BITS_TYPE_ constants. */
typedef int32_t xtce_float_size_in_bits_type;
/* The values of xtce_float_size_in_bits_type. */
enum {
	/* `32`. */
	XTCE_FLOAT_SIZE_IN_BITS_TYPE_V32 = 0,
	/* `64`. */
	XTCE_FLOAT_SIZE_IN_BITS_TYPE_V64 = 1,
	/* `128`. */
	XTCE_FLOAT_SIZE_IN_BITS_TYPE_V128 = 2,
};

/* A value of the XTCE type `FloatingPointNotationType`: one of the
 * XTCE_FLOATING_POINT_NOTATION_TYPE_ constants. */
typedef int32_t xtce_floating_point_notation_type;
/* The values of xtce_floating_point_notation_type. */
enum {
	/* `normal`. */
	XTCE_FLOATING_POINT_NOTATION_TYPE_NORMAL = 0,
	/* `scientific`. */
	XTCE_FLOATING_POINT_NOTATION_TYPE_SCIENTIFIC = 1,
	/* `engineering`. */
	XTCE_FLOATING_POINT_NOTATION_TYPE_ENGINEERING = 2,
};

/* A value of the XTCE type `IntegerEncodingType`: one of the
 * XTCE_INTEGER_ENCODING_TYPE_ constants. */
typedef int32_t xtce_integer_encoding_type;
/* The values of xtce_integer_encoding_type. */
enum {
	/* `unsigned`. */
	XTCE_INTEGER_ENCODING_TYPE_UNSIGNED = 0,
	/* `signMagnitude`. */
	XTCE_INTEGER_ENCODING_TYPE_SIGN_MAGNITUDE = 1,
	/* `twosComplement`. */
	XTCE_INTEGER_ENCODING_TYPE_TWOS_COMPLEMENT = 2,
	/* `onesComplement`. */
	XTCE_INTEGER_ENCODING_TYPE_ONES_COMPLEMENT = 3,
	/* `BCD`. */
	XTCE_INTEGER_ENCODING_TYPE_BCD = 4,
	/* `packedBCD`. */
	XTCE_INTEGER_ENCODING_TYPE_PACKED_BCD = 5,
};

/* A value of the XTCE type `MathOperatorsType`: one of the
 * XTCE_MATH_OPERATORS_TYPE_ constants. */
typedef int32_t xtce_math_operators_type;
/* The values of xtce_math_operators_type. */
enum {
	/* `+`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY = 0,
	/* `-`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY2 = 1,
	/* `*`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY3 = 2,
	/* `/`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY4 = 3,
	/* `%`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY5 = 4,
	/* `^`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY6 = 5,
	/* `y^x`. */
	XTCE_MATH_OPERATORS_TYPE_YX = 6,
	/* `ln`. */
	XTCE_MATH_OPERATORS_TYPE_LN = 7,
	/* `log`. */
	XTCE_MATH_OPERATORS_TYPE_LOG = 8,
	/* `e^x`. */
	XTCE_MATH_OPERATORS_TYPE_EX = 9,
	/* `1/x`. */
	XTCE_MATH_OPERATORS_TYPE_V1_X = 10,
	/* `x!`. */
	XTCE_MATH_OPERATORS_TYPE_X = 11,
	/* `tan`. */
	XTCE_MATH_OPERATORS_TYPE_TAN = 12,
	/* `cos`. */
	XTCE_MATH_OPERATORS_TYPE_COS = 13,
	/* `sin`. */
	XTCE_MATH_OPERATORS_TYPE_SIN = 14,
	/* `atan`. */
	XTCE_MATH_OPERATORS_TYPE_ATAN = 15,
	/* `atan2`. */
	XTCE_MATH_OPERATORS_TYPE_ATAN2 = 16,
	/* `acos`. */
	XTCE_MATH_OPERATORS_TYPE_ACOS = 17,
	/* `asin`. */
	XTCE_MATH_OPERATORS_TYPE_ASIN = 18,
	/* `tanh`. */
	XTCE_MATH_OPERATORS_TYPE_TANH = 19,
	/* `cosh`. */
	XTCE_MATH_OPERATORS_TYPE_COSH = 20,
	/* `sinh`. */
	XTCE_MATH_OPERATORS_TYPE_SINH = 21,
	/* `atanh`. */
	XTCE_MATH_OPERATORS_TYPE_ATANH = 22,
	/* `acosh`. */
	XTCE_MATH_OPERATORS_TYPE_ACOSH = 23,
	/* `asinh`. */
	XTCE_MATH_OPERATORS_TYPE_ASINH = 24,
	/* `swap`. */
	XTCE_MATH_OPERATORS_TYPE_SWAP = 25,
	/* `drop`. */
	XTCE_MATH_OPERATORS_TYPE_DROP = 26,
	/* `dup`. */
	XTCE_MATH_OPERATORS_TYPE_DUP = 27,
	/* `over`. */
	XTCE_MATH_OPERATORS_TYPE_OVER = 28,
	/* `<<`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY7 = 29,
	/* `>>`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY8 = 30,
	/* `&`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY9 = 31,
	/* `|`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY10 = 32,
	/* `&&`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY11 = 33,
	/* `||`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY12 = 34,
	/* `!`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY13 = 35,
	/* `abs`. */
	XTCE_MATH_OPERATORS_TYPE_ABS = 36,
	/* `div`. */
	XTCE_MATH_OPERATORS_TYPE_DIV = 37,
	/* `int`. */
	XTCE_MATH_OPERATORS_TYPE_INT = 38,
	/* `>`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY14 = 39,
	/* `>=`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY15 = 40,
	/* `<`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY16 = 41,
	/* `<=`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY17 = 42,
	/* `==`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY18 = 43,
	/* `!=`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY19 = 44,
	/* `min`. */
	XTCE_MATH_OPERATORS_TYPE_MIN = 45,
	/* `max`. */
	XTCE_MATH_OPERATORS_TYPE_MAX = 46,
	/* `xor`. */
	XTCE_MATH_OPERATORS_TYPE_XOR = 47,
	/* `~`. */
	XTCE_MATH_OPERATORS_TYPE_EMPTY20 = 48,
};

/* A value of the XTCE type `PCMType`: one of the XTCE_PCM_TYPE_ constants. */
typedef int32_t xtce_pcm_type;
/* The values of xtce_pcm_type. */
enum {
	/* `NRZL`. */
	XTCE_PCM_TYPE_NRZL = 0,
	/* `NRZM`. */
	XTCE_PCM_TYPE_NRZM = 1,
	/* `NRZS`. */
	XTCE_PCM_TYPE_NRZS = 2,
	/* `BiPhaseL`. */
	XTCE_PCM_TYPE_BI_PHASE_L = 3,
	/* `BiPhaseM`. */
	XTCE_PCM_TYPE_BI_PHASE_M = 4,
	/* `BiPhaseS`. */
	XTCE_PCM_TYPE_BI_PHASE_S = 5,
};

/* A value of the XTCE type `ParityFormType`: one of the
 * XTCE_PARITY_FORM_TYPE_ constants. */
typedef int32_t xtce_parity_form_type;
/* The values of xtce_parity_form_type. */
enum {
	/* `Even`. */
	XTCE_PARITY_FORM_TYPE_EVEN = 0,
	/* `Odd`. */
	XTCE_PARITY_FORM_TYPE_ODD = 1,
};

/* A value of the XTCE type `RadixType`: one of the XTCE_RADIX_TYPE_
 * constants. */
typedef int32_t xtce_radix_type;
/* The values of xtce_radix_type. */
enum {
	/* `Decimal`. */
	XTCE_RADIX_TYPE_DECIMAL = 0,
	/* `Hexadecimal`. */
	XTCE_RADIX_TYPE_HEXADECIMAL = 1,
	/* `Octal`. */
	XTCE_RADIX_TYPE_OCTAL = 2,
	/* `Binary`. */
	XTCE_RADIX_TYPE_BINARY = 3,
};

/* A value of the XTCE type `RangeFormType`: one of the XTCE_RANGE_FORM_TYPE_
 * constants. */
typedef int32_t xtce_range_form_type;
/* The values of xtce_range_form_type. */
enum {
	/* `outside`. */
	XTCE_RANGE_FORM_TYPE_OUTSIDE = 0,
	/* `inside`. */
	XTCE_RANGE_FORM_TYPE_INSIDE = 1,
};

/* A value of the XTCE type `ReferenceLocationType`: one of the
 * XTCE_REFERENCE_LOCATION_TYPE_ constants. */
typedef int32_t xtce_reference_location_type;
/* The values of xtce_reference_location_type. */
enum {
	/* `containerStart`. */
	XTCE_REFERENCE_LOCATION_TYPE_CONTAINER_START = 0,
	/* `containerEnd`. */
	XTCE_REFERENCE_LOCATION_TYPE_CONTAINER_END = 1,
	/* `previousEntry`. */
	XTCE_REFERENCE_LOCATION_TYPE_PREVIOUS_ENTRY = 2,
	/* `nextEntry`. */
	XTCE_REFERENCE_LOCATION_TYPE_NEXT_ENTRY = 3,
};

/* A value of the XTCE type `ReferencePointType`: one of the
 * XTCE_REFERENCE_POINT_TYPE_ constants. */
typedef int32_t xtce_reference_point_type;
/* The values of xtce_reference_point_type. */
enum {
	/* `start`. */
	XTCE_REFERENCE_POINT_TYPE_START = 0,
	/* `end`. */
	XTCE_REFERENCE_POINT_TYPE_END = 1,
};

/* A value of the XTCE type `StringEncodingType`: one of the
 * XTCE_STRING_ENCODING_TYPE_ constants. */
typedef int32_t xtce_string_encoding_type;
/* The values of xtce_string_encoding_type. */
enum {
	/* `US-ASCII`. */
	XTCE_STRING_ENCODING_TYPE_USASCII = 0,
	/* `ISO-8859-1`. */
	XTCE_STRING_ENCODING_TYPE_ISO_8859_1 = 1,
	/* `Windows-1252`. */
	XTCE_STRING_ENCODING_TYPE_WINDOWS_1252 = 2,
	/* `UTF-8`. */
	XTCE_STRING_ENCODING_TYPE_UTF_8 = 3,
	/* `UTF-16`. */
	XTCE_STRING_ENCODING_TYPE_UTF_16 = 4,
	/* `UTF-16LE`. */
	XTCE_STRING_ENCODING_TYPE_UTF_16_LE = 5,
	/* `UTF-16BE`. */
	XTCE_STRING_ENCODING_TYPE_UTF_16_BE = 6,
	/* `UTF-32`. */
	XTCE_STRING_ENCODING_TYPE_UTF_32 = 7,
	/* `UTF-32LE`. */
	XTCE_STRING_ENCODING_TYPE_UTF_32_LE = 8,
	/* `UTF-32BE`. */
	XTCE_STRING_ENCODING_TYPE_UTF_32_BE = 9,
};

/* A value of the XTCE type `SystemTypeType`: one of the
 * XTCE_SYSTEM_TYPE_TYPE_ constants. */
typedef int32_t xtce_system_type_type;
/* The values of xtce_system_type_type. */
enum {
	/* `asset`. */
	XTCE_SYSTEM_TYPE_TYPE_ASSET = 0,
	/* `assetGroup`. */
	XTCE_SYSTEM_TYPE_TYPE_ASSET_GROUP = 1,
	/* `assetComponent`. */
	XTCE_SYSTEM_TYPE_TYPE_ASSET_COMPONENT = 2,
	/* `unknown`. */
	XTCE_SYSTEM_TYPE_TYPE_UNKNOWN = 3,
};

/* A value of the XTCE type `TelemetryDataSourceType`: one of the
 * XTCE_TELEMETRY_DATA_SOURCE_TYPE_ constants. */
typedef int32_t xtce_telemetry_data_source_type;
/* The values of xtce_telemetry_data_source_type. */
enum {
	/* `telemetered`. */
	XTCE_TELEMETRY_DATA_SOURCE_TYPE_TELEMETERED = 0,
	/* `derived`. */
	XTCE_TELEMETRY_DATA_SOURCE_TYPE_DERIVED = 1,
	/* `constant`. */
	XTCE_TELEMETRY_DATA_SOURCE_TYPE_CONSTANT = 2,
	/* `local`. */
	XTCE_TELEMETRY_DATA_SOURCE_TYPE_LOCAL = 3,
	/* `ground`. */
	XTCE_TELEMETRY_DATA_SOURCE_TYPE_GROUND = 4,
};

/* A value of the XTCE type `TimeAssociationUnitType`: one of the
 * XTCE_TIME_ASSOCIATION_UNIT_TYPE_ constants. */
typedef int32_t xtce_time_association_unit_type;
/* The values of xtce_time_association_unit_type. */
enum {
	/* `seconds`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_SECONDS = 0,
	/* `milliseconds`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_MILLISECONDS = 1,
	/* `microseconds`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_MICROSECONDS = 2,
	/* `nanoseconds`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_NANOSECONDS = 3,
	/* `picoseconds`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_PICOSECONDS = 4,
	/* `minutes`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_MINUTES = 5,
	/* `hours`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_HOURS = 6,
	/* `days`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_DAYS = 7,
	/* `months`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_MONTHS = 8,
	/* `years`. */
	XTCE_TIME_ASSOCIATION_UNIT_TYPE_YEARS = 9,
};

/* A value of the XTCE type `TimeUnitsType`: one of the XTCE_TIME_UNITS_TYPE_
 * constants. */
typedef int32_t xtce_time_units_type;
/* The values of xtce_time_units_type. */
enum {
	/* `seconds`. */
	XTCE_TIME_UNITS_TYPE_SECONDS = 0,
	/* `milliseconds`. */
	XTCE_TIME_UNITS_TYPE_MILLISECONDS = 1,
	/* `microseconds`. */
	XTCE_TIME_UNITS_TYPE_MICROSECONDS = 2,
	/* `nanoseconds`. */
	XTCE_TIME_UNITS_TYPE_NANOSECONDS = 3,
	/* `picoseconds`. */
	XTCE_TIME_UNITS_TYPE_PICOSECONDS = 4,
	/* `minutes`. */
	XTCE_TIME_UNITS_TYPE_MINUTES = 5,
	/* `hours`. */
	XTCE_TIME_UNITS_TYPE_HOURS = 6,
	/* `days`. */
	XTCE_TIME_UNITS_TYPE_DAYS = 7,
	/* `months`. */
	XTCE_TIME_UNITS_TYPE_MONTHS = 8,
	/* `years`. */
	XTCE_TIME_UNITS_TYPE_YEARS = 9,
};

/* A value of the XTCE type `TimeWindowIsRelativeToType`: one of the
 * XTCE_TIME_WINDOW_IS_RELATIVE_TO_TYPE_ constants. */
typedef int32_t xtce_time_window_is_relative_to_type;
/* The values of xtce_time_window_is_relative_to_type. */
enum {
	/* `commandRelease`. */
	XTCE_TIME_WINDOW_IS_RELATIVE_TO_TYPE_COMMAND_RELEASE = 0,
	/* `timeLastVerifierPassed`. */
	XTCE_TIME_WINDOW_IS_RELATIVE_TO_TYPE_TIME_LAST_VERIFIER_PASSED = 1,
};

/* A value of the XTCE type `UnitFormType`: one of the XTCE_UNIT_FORM_TYPE_
 * constants. */
typedef int32_t xtce_unit_form_type;
/* The values of xtce_unit_form_type. */
enum {
	/* `calibrated`. */
	XTCE_UNIT_FORM_TYPE_CALIBRATED = 0,
	/* `uncalibrated`. */
	XTCE_UNIT_FORM_TYPE_UNCALIBRATED = 1,
	/* `raw`. */
	XTCE_UNIT_FORM_TYPE_RAW = 2,
};

/* A value of the XTCE type `ValidationStatusType`: one of the
 * XTCE_VALIDATION_STATUS_TYPE_ constants. */
typedef int32_t xtce_validation_status_type;
/* The values of xtce_validation_status_type. */
enum {
	/* `Unknown`. */
	XTCE_VALIDATION_STATUS_TYPE_UNKNOWN = 0,
	/* `Working`. */
	XTCE_VALIDATION_STATUS_TYPE_WORKING = 1,
	/* `Draft`. */
	XTCE_VALIDATION_STATUS_TYPE_DRAFT = 2,
	/* `Test`. */
	XTCE_VALIDATION_STATUS_TYPE_TEST = 3,
	/* `Validated`. */
	XTCE_VALIDATION_STATUS_TYPE_VALIDATED = 4,
	/* `Released`. */
	XTCE_VALIDATION_STATUS_TYPE_RELEASED = 5,
	/* `Withdrawn`. */
	XTCE_VALIDATION_STATUS_TYPE_WITHDRAWN = 6,
};

/* A value of the XTCE type `VerifierEnumerationType`: one of the
 * XTCE_VERIFIER_ENUMERATION_TYPE_ constants. */
typedef int32_t xtce_verifier_enumeration_type;
/* The values of xtce_verifier_enumeration_type. */
enum {
	/* `release`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_RELEASE = 0,
	/* `transferredToRange`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_TRANSFERRED_TO_RANGE = 1,
	/* `sentFromRange`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_SENT_FROM_RANGE = 2,
	/* `received`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_RECEIVED = 3,
	/* `accepted`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_ACCEPTED = 4,
	/* `queued`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_QUEUED = 5,
	/* `executing`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_EXECUTING = 6,
	/* `complete`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_COMPLETE = 7,
	/* `failed`. */
	XTCE_VERIFIER_ENUMERATION_TYPE_FAILED = 8,
};

/* An element of the XTCE type `ParameterInstanceRefType`. */
typedef struct xtce_parameter_instance_ref_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `instance` attribute. NULL if it isn't given. */
	int64_t* instance;
	/* The `useCalibratedValue` attribute. NULL if it isn't given. */
	bool* use_calibrated_value;
} xtce_parameter_instance_ref_type;

/* The kinds of a xtce_comparison_check_choice: which alternative it holds. */
enum {
	/* It holds a `ParameterInstanceRef` element. */
	XTCE_COMPARISON_CHECK_CHOICE_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `Value` element. */
	XTCE_COMPARISON_CHECK_CHOICE_VALUE = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ComparisonCheckType`. */
typedef struct xtce_comparison_check_choice {
	/* Which alternative it holds: a XTCE_COMPARISON_CHECK_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ParameterInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref;
	/* The `Value` element, if it is the one held; else NULL. */
	char* value;
} xtce_comparison_check_choice;

/* An element of the XTCE type `ComparisonCheckType`. */
typedef struct xtce_comparison_check_type {
	/* The `ParameterInstanceRef` element. */
	xtce_parameter_instance_ref_type parameter_instance_ref;
	/* The `ComparisonOperator` element. */
	xtce_comparison_operators_type comparison_operator;
	/* One of: `ParameterInstanceRef` or `Value`. */
	xtce_comparison_check_choice choice;
} xtce_comparison_check_type;

/* The kinds of a xtce_an_ded_conditions_choice: which alternative it holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_AN_DED_CONDITIONS_CHOICE_CONDITION = 0,
	/* It holds a `ORedConditions` element. */
	XTCE_AN_DED_CONDITIONS_CHOICE_O_RED_CONDITIONS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ANDedConditionsType`. */
typedef struct xtce_an_ded_conditions_choice {
	/* Which alternative it holds: a XTCE_AN_DED_CONDITIONS_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_comparison_check_type* condition;
	/* The `ORedConditions` element, if it is the one held; else NULL. */
	xtce_o_red_conditions_type* o_red_conditions;
} xtce_an_ded_conditions_choice;

/* An element of the XTCE type `ANDedConditionsType`. */
typedef struct xtce_an_ded_conditions_type {
	/* One of: `Condition` or `ORedConditions`. At least 2, `items_len`
	 * of them. */
	xtce_an_ded_conditions_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_an_ded_conditions_type;

/* The kinds of a xtce_o_red_conditions_choice: which alternative it holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_O_RED_CONDITIONS_CHOICE_CONDITION = 0,
	/* It holds a `ANDedConditions` element. */
	XTCE_O_RED_CONDITIONS_CHOICE_AN_DED_CONDITIONS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ORedConditionsType`. */
typedef struct xtce_o_red_conditions_choice {
	/* Which alternative it holds: a XTCE_O_RED_CONDITIONS_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_comparison_check_type* condition;
	/* The `ANDedConditions` element, if it is the one held; else NULL. */
	xtce_an_ded_conditions_type* an_ded_conditions;
} xtce_o_red_conditions_choice;

/* An element of the XTCE type `ORedConditionsType`. */
typedef struct xtce_o_red_conditions_type {
	/* One of: `Condition` or `ANDedConditions`. At least 2, `items_len`
	 * of them. */
	xtce_o_red_conditions_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_o_red_conditions_type;

/* An element of the XTCE type `AliasType`. */
typedef struct xtce_alias_type {
	/* The `nameSpace` attribute. */
	char* name_space;
	/* The `alias` attribute. */
	char* alias;
} xtce_alias_type;

/* An element of the XTCE type `AliasSetType`. */
typedef struct xtce_alias_set_type {
	/* The `Alias` element. At least 1, `alias_len` of them. */
	xtce_alias_type* alias;
	/* How many `alias` there are. */
	size_t alias_len;
} xtce_alias_set_type;

/* An element of the XTCE type `AncillaryDataType`. */
typedef struct xtce_ancillary_data_type {
	/* The `name` attribute. */
	char* name;
	/* The `mimeType` attribute. NULL if it isn't given. */
	char* mime_type;
	/* The `href` attribute. NULL if it isn't given. */
	char* href;
	/* The element's text. */
	char* value;
} xtce_ancillary_data_type;

/* An element of the XTCE type `AncillaryDataSetType`. */
typedef struct xtce_ancillary_data_set_type {
	/* The `AncillaryData` element. At least 1, `ancillary_data_len` of
	 * them. */
	xtce_ancillary_data_type* ancillary_data;
	/* How many `ancillary_data` there are. */
	size_t ancillary_data_len;
} xtce_ancillary_data_set_type;

/* An element of the XTCE type `AlgorithmTextType`. */
typedef struct xtce_algorithm_text_type {
	/* The `language` attribute. NULL if it isn't given. */
	char* language;
	/* The element's text. */
	char* value;
} xtce_algorithm_text_type;

/* An element of the XTCE type `ExternalAlgorithmType`. */
typedef struct xtce_external_algorithm_type {
	/* The `implementationName` attribute. */
	char* implementation_name;
	/* The `algorithmLocation` attribute. */
	char* algorithm_location;
} xtce_external_algorithm_type;

/* An element of the XTCE type `ExternalAlgorithmSetType`. */
typedef struct xtce_external_algorithm_set_type {
	/* The `ExternalAlgorithm` element. At least 1,
	 * `external_algorithm_len` of them. */
	xtce_external_algorithm_type* external_algorithm;
	/* How many `external_algorithm` there are. */
	size_t external_algorithm_len;
} xtce_external_algorithm_set_type;

/* An element of the XTCE type `InputParameterInstanceRefType`. */
typedef struct xtce_input_parameter_instance_ref_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `instance` attribute. NULL if it isn't given. */
	int64_t* instance;
	/* The `useCalibratedValue` attribute. NULL if it isn't given. */
	bool* use_calibrated_value;
	/* The `inputName` attribute. NULL if it isn't given. */
	char* input_name;
} xtce_input_parameter_instance_ref_type;

/* An element of the XTCE type `ConstantType`. */
typedef struct xtce_constant_type {
	/* The `constantName` attribute. */
	char* constant_name;
	/* The `value` attribute. */
	char* value;
} xtce_constant_type;

/* The kinds of a xtce_input_set_choice: which alternative it holds. */
enum {
	/* It holds a `InputParameterInstanceRef` element. */
	XTCE_INPUT_SET_CHOICE_INPUT_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `Constant` element. */
	XTCE_INPUT_SET_CHOICE_CONSTANT = 1,
};
/* An alternative of a `<choice>` in the XTCE type `InputSetType`. */
typedef struct xtce_input_set_choice {
	/* Which alternative it holds: a XTCE_INPUT_SET_CHOICE_ constant. */
	uint32_t kind;
	/* The `InputParameterInstanceRef` element, if it is the one held;
	 * else NULL. */
	xtce_input_parameter_instance_ref_type* input_parameter_instance_ref;
	/* The `Constant` element, if it is the one held; else NULL. */
	xtce_constant_type* constant;
} xtce_input_set_choice;

/* An element of the XTCE type `InputSetType`. */
typedef struct xtce_input_set_type {
	/* One of: `InputParameterInstanceRef` or `Constant`. At least 1,
	 * `items_len` of them. */
	xtce_input_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_input_set_type;

/* An element of the XTCE type `InputAlgorithmType`. */
typedef struct xtce_input_algorithm_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `AlgorithmText` element. NULL if there is none. */
	xtce_algorithm_text_type* algorithm_text;
	/* The `ExternalAlgorithmSet` element. NULL if there is none. */
	xtce_external_algorithm_set_type* external_algorithm_set;
	/* The `InputSet` element. NULL if there is none. */
	xtce_input_set_type* input_set;
} xtce_input_algorithm_type;

/* An element of the XTCE type `ChecksumType`. */
typedef struct xtce_checksum_type {
	/* The `bitsFromReference` attribute. NULL if it isn't given. */
	int64_t* bits_from_reference;
	/* The `reference` attribute. NULL if it isn't given. */
	xtce_reference_point_type* reference;
	/* The `name` attribute. */
	xtce_checksumname_type name;
	/* The `hashSizeInBits` attribute. NULL if it isn't given. */
	int64_t* hash_size_in_bits;
	/* The `parameterRef` attribute. NULL if it isn't given. */
	char* parameter_ref;
	/* The `InputAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* input_algorithm;
} xtce_checksum_type;

/* An element of the XTCE type `CRCType`. */
typedef struct xtce_crc_type {
	/* The `width` attribute. */
	int64_t width;
	/* The `reflectData` attribute. NULL if it isn't given. */
	bool* reflect_data;
	/* The `reflectRemainder` attribute. NULL if it isn't given. */
	bool* reflect_remainder;
	/* The `direction` attribute. NULL if it isn't given. */
	xtce_bit_order_type* direction;
	/* The `bitsFromReference` attribute. NULL if it isn't given. */
	int64_t* bits_from_reference;
	/* The `reference` attribute. NULL if it isn't given. */
	xtce_reference_point_type* reference;
	/* The `parameterRef` attribute. NULL if it isn't given. */
	char* parameter_ref;
	/* The `Polynomial` element. */
	char* polynomial;
	/* The `InitRemainder` element. NULL if there is none. */
	char* init_remainder;
	/* The `FinalXOR` element. NULL if there is none. */
	char* final_xor;
} xtce_crc_type;

/* An element of the XTCE type `XORType`. */
typedef struct xtce_xor_type {
	/* The `bitsFromReference` attribute. NULL if it isn't given. */
	int64_t* bits_from_reference;
	/* The `reference` attribute. NULL if it isn't given. */
	xtce_reference_point_type* reference;
	/* The `parameterRef` attribute. NULL if it isn't given. */
	char* parameter_ref;
} xtce_xor_type;

/* An element of the XTCE type `ParityType`. */
typedef struct xtce_parity_type {
	/* The `type` attribute. */
	xtce_parity_form_type type_;
	/* The `bitsFromReference` attribute. NULL if it isn't given. */
	int64_t* bits_from_reference;
	/* The `reference` attribute. NULL if it isn't given. */
	xtce_reference_point_type* reference;
	/* The `parameterRef` attribute. NULL if it isn't given. */
	char* parameter_ref;
} xtce_parity_type;

/* The kinds of a xtce_error_detect_correct_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Checksum` element. */
	XTCE_ERROR_DETECT_CORRECT_CHOICE_CHECKSUM = 0,
	/* It holds a `CRC` element. */
	XTCE_ERROR_DETECT_CORRECT_CHOICE_CRC = 1,
	/* It holds a `XOR` element. */
	XTCE_ERROR_DETECT_CORRECT_CHOICE_XOR = 2,
	/* It holds a `Parity` element. */
	XTCE_ERROR_DETECT_CORRECT_CHOICE_PARITY = 3,
};
/* An alternative of a `<choice>` in the XTCE type `ErrorDetectCorrectType`. */
typedef struct xtce_error_detect_correct_choice {
	/* Which alternative it holds: a XTCE_ERROR_DETECT_CORRECT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Checksum` element, if it is the one held; else NULL. */
	xtce_checksum_type* checksum;
	/* The `CRC` element, if it is the one held; else NULL. */
	xtce_crc_type* crc;
	/* The `XOR` element, if it is the one held; else NULL. */
	xtce_xor_type* xor_;
	/* The `Parity` element, if it is the one held; else NULL. */
	xtce_parity_type* parity;
} xtce_error_detect_correct_choice;

/* An element of the XTCE type `ErrorDetectCorrectType`. */
typedef struct xtce_error_detect_correct_type {
	/* One of: `Checksum`, `CRC`, `XOR` or `Parity`. At least 1,
	 * `items_len` of them. */
	xtce_error_detect_correct_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_error_detect_correct_type;

/* An element of the XTCE type `LinearAdjustmentType`. */
typedef struct xtce_linear_adjustment_type {
	/* The `slope` attribute. NULL if it isn't given. */
	double* slope;
	/* The `intercept` attribute. NULL if it isn't given. */
	double* intercept;
} xtce_linear_adjustment_type;

/* An element of the XTCE type `DynamicValueType`. */
typedef struct xtce_dynamic_value_type {
	/* The `ParameterInstanceRef` element. */
	xtce_parameter_instance_ref_type parameter_instance_ref;
	/* The `LinearAdjustment` element. NULL if there is none. */
	xtce_linear_adjustment_type* linear_adjustment;
} xtce_dynamic_value_type;

/* An element of the XTCE type `ComparisonType`. */
typedef struct xtce_comparison_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `instance` attribute. NULL if it isn't given. */
	int64_t* instance;
	/* The `useCalibratedValue` attribute. NULL if it isn't given. */
	bool* use_calibrated_value;
	/* The `comparisonOperator` attribute. NULL if it isn't given. */
	xtce_comparison_operators_type* comparison_operator;
	/* The `value` attribute. */
	char* value;
} xtce_comparison_type;

/* An element of the XTCE type `ComparisonListType`. */
typedef struct xtce_comparison_list_type {
	/* The `Comparison` element. At least 1, `comparison_len` of them. */
	xtce_comparison_type* comparison;
	/* How many `comparison` there are. */
	size_t comparison_len;
} xtce_comparison_list_type;

/* The kinds of a xtce_boolean_expression_choice: which alternative it holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_BOOLEAN_EXPRESSION_CHOICE_CONDITION = 0,
	/* It holds a `ANDedConditions` element. */
	XTCE_BOOLEAN_EXPRESSION_CHOICE_AN_DED_CONDITIONS = 1,
	/* It holds a `ORedConditions` element. */
	XTCE_BOOLEAN_EXPRESSION_CHOICE_O_RED_CONDITIONS = 2,
};
/* An alternative of a `<choice>` in the XTCE type `BooleanExpressionType`. */
typedef struct xtce_boolean_expression_choice {
	/* Which alternative it holds: a XTCE_BOOLEAN_EXPRESSION_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_comparison_check_type* condition;
	/* The `ANDedConditions` element, if it is the one held; else NULL. */
	xtce_an_ded_conditions_type* an_ded_conditions;
	/* The `ORedConditions` element, if it is the one held; else NULL. */
	xtce_o_red_conditions_type* o_red_conditions;
} xtce_boolean_expression_choice;

/* An element of the XTCE type `BooleanExpressionType`. */
typedef struct xtce_boolean_expression_type {
	/* One of: `Condition`, `ANDedConditions` or `ORedConditions`. */
	xtce_boolean_expression_choice choice;
} xtce_boolean_expression_type;

/* The kinds of a xtce_discrete_lookup_choice: which alternative it holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_DISCRETE_LOOKUP_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_DISCRETE_LOOKUP_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_DISCRETE_LOOKUP_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_DISCRETE_LOOKUP_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type `DiscreteLookupType`. */
typedef struct xtce_discrete_lookup_choice {
	/* Which alternative it holds: a XTCE_DISCRETE_LOOKUP_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
} xtce_discrete_lookup_choice;

/* An element of the XTCE type `DiscreteLookupType`. */
typedef struct xtce_discrete_lookup_type {
	/* The `value` attribute. */
	int64_t value;
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_discrete_lookup_choice choice;
} xtce_discrete_lookup_type;

/* An element of the XTCE type `DiscreteLookupListType`. */
typedef struct xtce_discrete_lookup_list_type {
	/* The `defaultValue` attribute. */
	int64_t default_value;
	/* The `DiscreteLookup` element. At least 1, `discrete_lookup_len` of
	 * them. */
	xtce_discrete_lookup_type* discrete_lookup;
	/* How many `discrete_lookup` there are. */
	size_t discrete_lookup_len;
} xtce_discrete_lookup_list_type;

/* The kinds of a xtce_integer_value_choice: which alternative it holds. */
enum {
	/* It holds a `FixedValue` element. */
	XTCE_INTEGER_VALUE_CHOICE_FIXED_VALUE = 0,
	/* It holds a `DynamicValue` element. */
	XTCE_INTEGER_VALUE_CHOICE_DYNAMIC_VALUE = 1,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_INTEGER_VALUE_CHOICE_DISCRETE_LOOKUP_LIST = 2,
};
/* An alternative of a `<choice>` in the XTCE type `IntegerValueType`. */
typedef struct xtce_integer_value_choice {
	/* Which alternative it holds: a XTCE_INTEGER_VALUE_CHOICE_ constant. */
	uint32_t kind;
	/* The `FixedValue` element, if it is the one held; else NULL. */
	int64_t* fixed_value;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_discrete_lookup_list_type* discrete_lookup_list;
} xtce_integer_value_choice;

/* An element of the XTCE type `IntegerValueType`. */
typedef struct xtce_integer_value_type {
	/* One of: `FixedValue`, `DynamicValue` or `DiscreteLookupList`. */
	xtce_integer_value_choice choice;
} xtce_integer_value_type;

/* An element of the XTCE type `BinaryDataEncodingType`. */
typedef struct xtce_binary_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* The `SizeInBits` element. */
	xtce_integer_value_type size_in_bits;
	/* The `FromBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* from_binary_transform_algorithm;
	/* The `ToBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* to_binary_transform_algorithm;
} xtce_binary_data_encoding_type;

/* An element of the XTCE type `SplinePointType`. */
typedef struct xtce_spline_point_type {
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `raw` attribute. */
	double raw;
	/* The `calibrated` attribute. */
	double calibrated;
} xtce_spline_point_type;

/* An element of the XTCE type `SplineCalibratorType`. */
typedef struct xtce_spline_calibrator_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `extrapolate` attribute. NULL if it isn't given. */
	bool* extrapolate;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `SplinePoint` element. At least 2, `spline_point_len` of them. */
	xtce_spline_point_type* spline_point;
	/* How many `spline_point` there are. */
	size_t spline_point_len;
} xtce_spline_calibrator_type;

/* An element of the XTCE type `TermType`. */
typedef struct xtce_term_type {
	/* The `coefficient` attribute. */
	double coefficient;
	/* The `exponent` attribute. */
	int64_t exponent;
} xtce_term_type;

/* An element of the XTCE type `PolynomialCalibratorType`. */
typedef struct xtce_polynomial_calibrator_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Term` element. At least 1, `term_len` of them. */
	xtce_term_type* term;
	/* How many `term` there are. */
	size_t term_len;
} xtce_polynomial_calibrator_type;

/* The kinds of a xtce_math_operation_calibrator_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ValueOperand` element. */
	XTCE_MATH_OPERATION_CALIBRATOR_CHOICE_VALUE_OPERAND = 0,
	/* It holds a `ThisParameterOperand` element. */
	XTCE_MATH_OPERATION_CALIBRATOR_CHOICE_THIS_PARAMETER_OPERAND = 1,
	/* It holds a `Operator` element. */
	XTCE_MATH_OPERATION_CALIBRATOR_CHOICE_OPERATOR = 2,
	/* It holds a `ParameterInstanceRefOperand` element. */
	XTCE_MATH_OPERATION_CALIBRATOR_CHOICE_PARAMETER_INSTANCE_REF_OPERAND =
		3,
};
/* An alternative of a `<choice>` in the XTCE type
 * `MathOperationCalibratorType`. */
typedef struct xtce_math_operation_calibrator_choice {
	/* Which alternative it holds: a
	 * XTCE_MATH_OPERATION_CALIBRATOR_CHOICE_ constant. */
	uint32_t kind;
	/* The `ValueOperand` element, if it is the one held; else NULL. */
	char* value_operand;
	/* The `ThisParameterOperand` element, if it is the one held; else
	 * NULL. */
	char* this_parameter_operand;
	/* The `Operator` element, if it is the one held; else NULL. */
	xtce_math_operators_type* operator_;
	/* The `ParameterInstanceRefOperand` element, if it is the one held;
	 * else NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref_operand;
} xtce_math_operation_calibrator_choice;

/* An element of the XTCE type `MathOperationCalibratorType`. */
typedef struct xtce_math_operation_calibrator_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ValueOperand`, `ThisParameterOperand`, `Operator` or
	 * `ParameterInstanceRefOperand`. At least 1, `items_len` of them. */
	xtce_math_operation_calibrator_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_math_operation_calibrator_type;

/* The kinds of a xtce_calibrator_choice: which alternative it holds. */
enum {
	/* It holds a `SplineCalibrator` element. */
	XTCE_CALIBRATOR_CHOICE_SPLINE_CALIBRATOR = 0,
	/* It holds a `PolynomialCalibrator` element. */
	XTCE_CALIBRATOR_CHOICE_POLYNOMIAL_CALIBRATOR = 1,
	/* It holds a `MathOperationCalibrator` element. */
	XTCE_CALIBRATOR_CHOICE_MATH_OPERATION_CALIBRATOR = 2,
};
/* An alternative of a `<choice>` in the XTCE type `CalibratorType`. */
typedef struct xtce_calibrator_choice {
	/* Which alternative it holds: a XTCE_CALIBRATOR_CHOICE_ constant. */
	uint32_t kind;
	/* The `SplineCalibrator` element, if it is the one held; else NULL. */
	xtce_spline_calibrator_type* spline_calibrator;
	/* The `PolynomialCalibrator` element, if it is the one held; else
	 * NULL. */
	xtce_polynomial_calibrator_type* polynomial_calibrator;
	/* The `MathOperationCalibrator` element, if it is the one held; else
	 * NULL. */
	xtce_math_operation_calibrator_type* math_operation_calibrator;
} xtce_calibrator_choice;

/* An element of the XTCE type `CalibratorType`. */
typedef struct xtce_calibrator_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `SplineCalibrator`, `PolynomialCalibrator` or
	 * `MathOperationCalibrator`. */
	xtce_calibrator_choice choice;
} xtce_calibrator_type;

/* The kinds of a xtce_context_match_choice: which alternative it holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_CONTEXT_MATCH_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_CONTEXT_MATCH_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_CONTEXT_MATCH_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_CONTEXT_MATCH_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type `ContextMatchType`. */
typedef struct xtce_context_match_choice {
	/* Which alternative it holds: a XTCE_CONTEXT_MATCH_CHOICE_ constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
} xtce_context_match_choice;

/* An element of the XTCE type `ContextMatchType`. */
typedef struct xtce_context_match_type {
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_context_match_choice choice;
} xtce_context_match_type;

/* An element of the XTCE type `ContextCalibratorType`. */
typedef struct xtce_context_calibrator_type {
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
	/* The `Calibrator` element. */
	xtce_calibrator_type calibrator;
} xtce_context_calibrator_type;

/* An element of the XTCE type `ContextCalibratorListType`. */
typedef struct xtce_context_calibrator_list_type {
	/* The `ContextCalibrator` element. At least 1,
	 * `context_calibrator_len` of them. */
	xtce_context_calibrator_type* context_calibrator;
	/* How many `context_calibrator` there are. */
	size_t context_calibrator_len;
} xtce_context_calibrator_list_type;

/* An element of the XTCE type `FloatDataEncodingType`. */
typedef struct xtce_float_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `encoding` attribute. NULL if it isn't given. */
	xtce_float_encoding_type* encoding;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	xtce_float_encoding_size_in_bits_type* size_in_bits;
	/* The `changeThreshold` attribute. NULL if it isn't given. */
	double* change_threshold;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* The `DefaultCalibrator` element. NULL if there is none. */
	xtce_calibrator_type* default_calibrator;
	/* The `ContextCalibratorList` element. NULL if there is none. */
	xtce_context_calibrator_list_type* context_calibrator_list;
} xtce_float_data_encoding_type;

/* An element of the XTCE type `IntegerDataEncodingType`. */
typedef struct xtce_integer_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `encoding` attribute. NULL if it isn't given. */
	xtce_integer_encoding_type* encoding;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	int64_t* size_in_bits;
	/* The `changeThreshold` attribute. NULL if it isn't given. */
	int64_t* change_threshold;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* The `DefaultCalibrator` element. NULL if there is none. */
	xtce_calibrator_type* default_calibrator;
	/* The `ContextCalibratorList` element. NULL if there is none. */
	xtce_context_calibrator_list_type* context_calibrator_list;
} xtce_integer_data_encoding_type;

/* An element of the XTCE type `SizeInBitsFixedType`. */
typedef struct xtce_size_in_bits_fixed_type {
	/* The `FixedValue` element. */
	int64_t fixed_value;
} xtce_size_in_bits_fixed_type;

/* An element of the XTCE type `LeadingSizeType`. */
typedef struct xtce_leading_size_type {
	/* The `sizeInBitsOfSizeTag` attribute. NULL if it isn't given. */
	int64_t* size_in_bits_of_size_tag;
} xtce_leading_size_type;

/* An element of the XTCE type `SizeInBitsType`. */
typedef struct xtce_size_in_bits_type {
	/* The `Fixed` element. */
	xtce_size_in_bits_fixed_type fixed;
	/* The `TerminationChar` element. NULL if there is none. */
	char* termination_char;
	/* The `LeadingSize` element. NULL if there is none. */
	xtce_leading_size_type* leading_size;
} xtce_size_in_bits_type;

/* The kinds of a xtce_variable_string_choice1: which alternative it holds. */
enum {
	/* It holds a `DynamicValue` element. */
	XTCE_VARIABLE_STRING_CHOICE1_DYNAMIC_VALUE = 0,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_VARIABLE_STRING_CHOICE1_DISCRETE_LOOKUP_LIST = 1,
};
/* An alternative of a `<choice>` in the XTCE type `VariableStringType`. */
typedef struct xtce_variable_string_choice1 {
	/* Which alternative it holds: a XTCE_VARIABLE_STRING_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_discrete_lookup_list_type* discrete_lookup_list;
} xtce_variable_string_choice1;

/* The kinds of a xtce_variable_string_choice2: which alternative it holds. */
enum {
	/* It holds a `LeadingSize` element. */
	XTCE_VARIABLE_STRING_CHOICE2_LEADING_SIZE = 0,
	/* It holds a `TerminationChar` element. */
	XTCE_VARIABLE_STRING_CHOICE2_TERMINATION_CHAR = 1,
};
/* An alternative of a `<choice>` in the XTCE type `VariableStringType`. */
typedef struct xtce_variable_string_choice2 {
	/* Which alternative it holds: a XTCE_VARIABLE_STRING_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `LeadingSize` element, if it is the one held; else NULL. */
	xtce_leading_size_type* leading_size;
	/* The `TerminationChar` element, if it is the one held; else NULL. */
	char* termination_char;
} xtce_variable_string_choice2;

/* An element of the XTCE type `VariableStringType`. */
typedef struct xtce_variable_string_type {
	/* The `maxSizeInBits` attribute. */
	int64_t max_size_in_bits;
	/* One of: `DynamicValue` or `DiscreteLookupList`. NULL if there is
	 * none. */
	xtce_variable_string_choice1* choice1;
	/* One of: `LeadingSize` or `TerminationChar`. */
	xtce_variable_string_choice2 choice2;
} xtce_variable_string_type;

/* The kinds of a xtce_string_data_encoding_choice: which alternative it
 * holds. */
enum {
	/* It holds a `SizeInBits` element. */
	XTCE_STRING_DATA_ENCODING_CHOICE_SIZE_IN_BITS = 0,
	/* It holds a `Variable` element. */
	XTCE_STRING_DATA_ENCODING_CHOICE_VARIABLE = 1,
};
/* An alternative of a `<choice>` in the XTCE type `StringDataEncodingType`. */
typedef struct xtce_string_data_encoding_choice {
	/* Which alternative it holds: a XTCE_STRING_DATA_ENCODING_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `SizeInBits` element, if it is the one held; else NULL. */
	xtce_size_in_bits_type* size_in_bits;
	/* The `Variable` element, if it is the one held; else NULL. */
	xtce_variable_string_type* variable;
} xtce_string_data_encoding_choice;

/* An element of the XTCE type `StringDataEncodingType`. */
typedef struct xtce_string_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `encoding` attribute. NULL if it isn't given. */
	xtce_string_encoding_type* encoding;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* One of: `SizeInBits` or `Variable`. */
	xtce_string_data_encoding_choice choice;
} xtce_string_data_encoding_type;

/* The kinds of a xtce_encoding_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_ENCODING_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_ENCODING_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_ENCODING_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_ENCODING_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `EncodingType`. */
typedef struct xtce_encoding_choice {
	/* Which alternative it holds: a XTCE_ENCODING_CHOICE_ constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_encoding_choice;

/* An element of the XTCE type `EncodingType`. */
typedef struct xtce_encoding_type {
	/* The `units` attribute. NULL if it isn't given. */
	xtce_time_units_type* units;
	/* The `scale` attribute. NULL if it isn't given. */
	double* scale;
	/* The `offset` attribute. NULL if it isn't given. */
	double* offset;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. */
	xtce_encoding_choice choice;
} xtce_encoding_type;

/* The kinds of a xtce_reference_time_choice: which alternative it holds. */
enum {
	/* It holds a `OffsetFrom` element. */
	XTCE_REFERENCE_TIME_CHOICE_OFFSET_FROM = 0,
	/* It holds a `Epoch` element. */
	XTCE_REFERENCE_TIME_CHOICE_EPOCH = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ReferenceTimeType`. */
typedef struct xtce_reference_time_choice {
	/* Which alternative it holds: a XTCE_REFERENCE_TIME_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `OffsetFrom` element, if it is the one held; else NULL. */
	xtce_parameter_instance_ref_type* offset_from;
	/* The `Epoch` element, if it is the one held; else NULL. */
	char* epoch;
} xtce_reference_time_choice;

/* An element of the XTCE type `ReferenceTimeType`. */
typedef struct xtce_reference_time_type {
	/* One of: `OffsetFrom` or `Epoch`. */
	xtce_reference_time_choice choice;
} xtce_reference_time_type;

/* An element of the XTCE type `AbsoluteTimeArgumentType`. */
typedef struct xtce_absolute_time_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Encoding` element. NULL if there is none. */
	xtce_encoding_type* encoding;
	/* The `ReferenceTime` element. NULL if there is none. */
	xtce_reference_time_type* reference_time;
} xtce_absolute_time_argument_type;

/* An element of the XTCE type `AbsoluteTimeParameterType`. */
typedef struct xtce_absolute_time_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Encoding` element. NULL if there is none. */
	xtce_encoding_type* encoding;
	/* The `ReferenceTime` element. NULL if there is none. */
	xtce_reference_time_type* reference_time;
} xtce_absolute_time_parameter_type;

/* An element of the XTCE type `ContainerRefType`. */
typedef struct xtce_container_ref_type {
	/* The `containerRef` attribute. */
	char* container_ref;
} xtce_container_ref_type;

/* An element of the XTCE type `ParameterRefType`. */
typedef struct xtce_parameter_ref_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
} xtce_parameter_ref_type;

/* An element of the XTCE type `ChangeValueType`. */
typedef struct xtce_change_value_type {
	/* The `value` attribute. */
	double value;
} xtce_change_value_type;

/* An element of the XTCE type `ParameterValueChangeType`. */
typedef struct xtce_parameter_value_change_type {
	/* The `ParameterRef` element. */
	xtce_parameter_ref_type parameter_ref;
	/* The `Change` element. */
	xtce_change_value_type change;
} xtce_parameter_value_change_type;

/* The kinds of a xtce_accepted_verifier_choice1: which alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `AcceptedVerifierType`. */
typedef struct xtce_accepted_verifier_choice1 {
	/* Which alternative it holds: a XTCE_ACCEPTED_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_accepted_verifier_choice1;

/* An element of the XTCE type `CheckWindowType`. */
typedef struct xtce_check_window_type {
	/* The `timeToStartChecking` attribute. NULL if it isn't given. */
	char* time_to_start_checking;
	/* The `timeToStopChecking` attribute. */
	char* time_to_stop_checking;
	/* The `timeWindowIsRelativeTo` attribute. NULL if it isn't given. */
	xtce_time_window_is_relative_to_type* time_window_is_relative_to;
} xtce_check_window_type;

/* An element of the XTCE type `CheckWindowAlgorithmsType`. */
typedef struct xtce_check_window_algorithms_type {
	/* The `StartCheck` element. */
	xtce_input_algorithm_type start_check;
	/* The `StopTime` element. */
	xtce_input_algorithm_type stop_time;
} xtce_check_window_algorithms_type;

/* The kinds of a xtce_accepted_verifier_choice2: which alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_ACCEPTED_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `AcceptedVerifierType`. */
typedef struct xtce_accepted_verifier_choice2 {
	/* Which alternative it holds: a XTCE_ACCEPTED_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_accepted_verifier_choice2;

/* An element of the XTCE type `ArgumentAssignmentType`. */
typedef struct xtce_argument_assignment_type {
	/* The `argumentName` attribute. */
	char* argument_name;
	/* The `argumentValue` attribute. */
	char* argument_value;
} xtce_argument_assignment_type;

/* An element of the XTCE type `ArgumentAssignmentListType`. */
typedef struct xtce_argument_assignment_list_type {
	/* The `ArgumentAssignment` element. At least 1,
	 * `argument_assignment_len` of them. */
	xtce_argument_assignment_type* argument_assignment;
	/* How many `argument_assignment` there are. */
	size_t argument_assignment_len;
} xtce_argument_assignment_list_type;

/* An element of the XTCE type `AcceptedVerifierType`. */
typedef struct xtce_accepted_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_accepted_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_accepted_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_accepted_verifier_type;

/* An element of the XTCE type `MemberType`. */
typedef struct xtce_member_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `typeRef` attribute. */
	char* type_ref;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_member_type;

/* An element of the XTCE type `MemberListType`. */
typedef struct xtce_member_list_type {
	/* The `Member` element. At least 1, `member_len` of them. */
	xtce_member_type* member;
	/* How many `member` there are. */
	size_t member_len;
} xtce_member_list_type;

/* An element of the XTCE type `AggregateArgumentType`. */
typedef struct xtce_aggregate_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `MemberList` element. */
	xtce_member_list_type member_list;
} xtce_aggregate_argument_type;

/* An element of the XTCE type `AggregateParameterType`. */
typedef struct xtce_aggregate_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `MemberList` element. */
	xtce_member_list_type member_list;
} xtce_aggregate_parameter_type;

/* The kinds of a xtce_match_criteria_choice: which alternative it holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_MATCH_CRITERIA_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_MATCH_CRITERIA_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_MATCH_CRITERIA_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_MATCH_CRITERIA_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type `MatchCriteriaType`. */
typedef struct xtce_match_criteria_choice {
	/* Which alternative it holds: a XTCE_MATCH_CRITERIA_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
} xtce_match_criteria_choice;

/* An element of the XTCE type `MatchCriteriaType`. */
typedef struct xtce_match_criteria_type {
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_match_criteria_choice choice;
} xtce_match_criteria_type;

/* An element of the XTCE type `AlarmConditionsType`. */
typedef struct xtce_alarm_conditions_type {
	/* The `WatchAlarm` element. NULL if there is none. */
	xtce_match_criteria_type* watch_alarm;
	/* The `WarningAlarm` element. NULL if there is none. */
	xtce_match_criteria_type* warning_alarm;
	/* The `DistressAlarm` element. NULL if there is none. */
	xtce_match_criteria_type* distress_alarm;
	/* The `CriticalAlarm` element. NULL if there is none. */
	xtce_match_criteria_type* critical_alarm;
	/* The `SevereAlarm` element. NULL if there is none. */
	xtce_match_criteria_type* severe_alarm;
} xtce_alarm_conditions_type;

/* An element of the XTCE type `MultiRangeType`. */
typedef struct xtce_multi_range_type {
	/* The `minInclusive` attribute. NULL if it isn't given. */
	double* min_inclusive;
	/* The `minExclusive` attribute. NULL if it isn't given. */
	double* min_exclusive;
	/* The `maxInclusive` attribute. NULL if it isn't given. */
	double* max_inclusive;
	/* The `maxExclusive` attribute. NULL if it isn't given. */
	double* max_exclusive;
	/* The `rangeForm` attribute. NULL if it isn't given. */
	xtce_range_form_type* range_form;
	/* The `level` attribute. NULL if it isn't given. */
	xtce_concern_levels_type* level;
} xtce_multi_range_type;

/* An element of the XTCE type `AlarmMultiRangesType`. */
typedef struct xtce_alarm_multi_ranges_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Range` element. At least 1, `range_len` of them. */
	xtce_multi_range_type* range;
	/* How many `range` there are. */
	size_t range_len;
} xtce_alarm_multi_ranges_type;

/* An element of the XTCE type `FloatRangeType`. */
typedef struct xtce_float_range_type {
	/* The `minInclusive` attribute. NULL if it isn't given. */
	double* min_inclusive;
	/* The `minExclusive` attribute. NULL if it isn't given. */
	double* min_exclusive;
	/* The `maxInclusive` attribute. NULL if it isn't given. */
	double* max_inclusive;
	/* The `maxExclusive` attribute. NULL if it isn't given. */
	double* max_exclusive;
} xtce_float_range_type;

/* An element of the XTCE type `AlarmRangesType`. */
typedef struct xtce_alarm_ranges_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `rangeForm` attribute. NULL if it isn't given. */
	xtce_range_form_type* range_form;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `WatchRange` element. NULL if there is none. */
	xtce_float_range_type* watch_range;
	/* The `WarningRange` element. NULL if there is none. */
	xtce_float_range_type* warning_range;
	/* The `DistressRange` element. NULL if there is none. */
	xtce_float_range_type* distress_range;
	/* The `CriticalRange` element. NULL if there is none. */
	xtce_float_range_type* critical_range;
	/* The `SevereRange` element. NULL if there is none. */
	xtce_float_range_type* severe_range;
} xtce_alarm_ranges_type;

/* An element of the XTCE type `CustomAlarmType`. */
typedef struct xtce_custom_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `InputAlgorithm` element. */
	xtce_input_algorithm_type input_algorithm;
} xtce_custom_alarm_type;

/* An element of the XTCE type `OutputParameterRefType`. */
typedef struct xtce_output_parameter_ref_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `outputName` attribute. NULL if it isn't given. */
	char* output_name;
} xtce_output_parameter_ref_type;

/* An element of the XTCE type `OutputSetType`. */
typedef struct xtce_output_set_type {
	/* The `OutputParameterRef` element. At least 1,
	 * `output_parameter_ref_len` of them. */
	xtce_output_parameter_ref_type* output_parameter_ref;
	/* How many `output_parameter_ref` there are. */
	size_t output_parameter_ref_len;
} xtce_output_set_type;

/* An element of the XTCE type `OnParameterUpdateTriggerType`. */
typedef struct xtce_on_parameter_update_trigger_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
} xtce_on_parameter_update_trigger_type;

/* An element of the XTCE type `OnContainerUpdateTriggerType`. */
typedef struct xtce_on_container_update_trigger_type {
	/* The `containerRef` attribute. */
	char* container_ref;
} xtce_on_container_update_trigger_type;

/* An element of the XTCE type `OnPeriodicRateTriggerType`. */
typedef struct xtce_on_periodic_rate_trigger_type {
	/* The `fireRateInSeconds` attribute. */
	double fire_rate_in_seconds;
} xtce_on_periodic_rate_trigger_type;

/* The kinds of a xtce_trigger_set_choice: which alternative it holds. */
enum {
	/* It holds a `OnParameterUpdateTrigger` element. */
	XTCE_TRIGGER_SET_CHOICE_ON_PARAMETER_UPDATE_TRIGGER = 0,
	/* It holds a `OnContainerUpdateTrigger` element. */
	XTCE_TRIGGER_SET_CHOICE_ON_CONTAINER_UPDATE_TRIGGER = 1,
	/* It holds a `OnPeriodicRateTrigger` element. */
	XTCE_TRIGGER_SET_CHOICE_ON_PERIODIC_RATE_TRIGGER = 2,
};
/* An alternative of a `<choice>` in the XTCE type `TriggerSetType`. */
typedef struct xtce_trigger_set_choice {
	/* Which alternative it holds: a XTCE_TRIGGER_SET_CHOICE_ constant. */
	uint32_t kind;
	/* The `OnParameterUpdateTrigger` element, if it is the one held;
	 * else NULL. */
	xtce_on_parameter_update_trigger_type* on_parameter_update_trigger;
	/* The `OnContainerUpdateTrigger` element, if it is the one held;
	 * else NULL. */
	xtce_on_container_update_trigger_type* on_container_update_trigger;
	/* The `OnPeriodicRateTrigger` element, if it is the one held; else
	 * NULL. */
	xtce_on_periodic_rate_trigger_type* on_periodic_rate_trigger;
} xtce_trigger_set_choice;

/* An element of the XTCE type `TriggerSetType`. */
typedef struct xtce_trigger_set_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `triggerRate` attribute. NULL if it isn't given. */
	int64_t* trigger_rate;
	/* One of: `OnParameterUpdateTrigger`, `OnContainerUpdateTrigger` or
	 * `OnPeriodicRateTrigger`. At least 1, `items_len` of them. */
	xtce_trigger_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_trigger_set_type;

/* An element of the XTCE type `InputOutputTriggerAlgorithmType`. */
typedef struct xtce_input_output_trigger_algorithm_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `thread` attribute. NULL if it isn't given. */
	bool* thread;
	/* The `triggerContainer` attribute. NULL if it isn't given. */
	char* trigger_container;
	/* The `priority` attribute. NULL if it isn't given. */
	int32_t* priority;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `AlgorithmText` element. NULL if there is none. */
	xtce_algorithm_text_type* algorithm_text;
	/* The `ExternalAlgorithmSet` element. NULL if there is none. */
	xtce_external_algorithm_set_type* external_algorithm_set;
	/* The `InputSet` element. NULL if there is none. */
	xtce_input_set_type* input_set;
	/* The `OutputSet` element. NULL if there is none. */
	xtce_output_set_type* output_set;
	/* The `TriggerSet` element. NULL if there is none. */
	xtce_trigger_set_type* trigger_set;
} xtce_input_output_trigger_algorithm_type;

/* The kinds of a xtce_triggered_math_operation_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ValueOperand` element. */
	XTCE_TRIGGERED_MATH_OPERATION_CHOICE_VALUE_OPERAND = 0,
	/* It holds a `ThisParameterOperand` element. */
	XTCE_TRIGGERED_MATH_OPERATION_CHOICE_THIS_PARAMETER_OPERAND = 1,
	/* It holds a `Operator` element. */
	XTCE_TRIGGERED_MATH_OPERATION_CHOICE_OPERATOR = 2,
	/* It holds a `ParameterInstanceRefOperand` element. */
	XTCE_TRIGGERED_MATH_OPERATION_CHOICE_PARAMETER_INSTANCE_REF_OPERAND = 3,
};
/* An alternative of a `<choice>` in the XTCE type
 * `TriggeredMathOperationType`. */
typedef struct xtce_triggered_math_operation_choice {
	/* Which alternative it holds: a
	 * XTCE_TRIGGERED_MATH_OPERATION_CHOICE_ constant. */
	uint32_t kind;
	/* The `ValueOperand` element, if it is the one held; else NULL. */
	char* value_operand;
	/* The `ThisParameterOperand` element, if it is the one held; else
	 * NULL. */
	char* this_parameter_operand;
	/* The `Operator` element, if it is the one held; else NULL. */
	xtce_math_operators_type* operator_;
	/* The `ParameterInstanceRefOperand` element, if it is the one held;
	 * else NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref_operand;
} xtce_triggered_math_operation_choice;

/* An element of the XTCE type `TriggeredMathOperationType`. */
typedef struct xtce_triggered_math_operation_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `outputParameterRef` attribute. */
	char* output_parameter_ref;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ValueOperand`, `ThisParameterOperand`, `Operator` or
	 * `ParameterInstanceRefOperand`. At least 1, `items_len` of them. */
	xtce_triggered_math_operation_choice* items;
	/* How many `items` there are. */
	size_t items_len;
	/* The `TriggerSet` element. */
	xtce_trigger_set_type trigger_set;
} xtce_triggered_math_operation_type;

/* An element of the XTCE type `MathAlgorithmType`. */
typedef struct xtce_math_algorithm_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `MathOperation` element. */
	xtce_triggered_math_operation_type math_operation;
} xtce_math_algorithm_type;

/* The kinds of a xtce_algorithm_set_choice: which alternative it holds. */
enum {
	/* It holds a `CustomAlgorithm` element. */
	XTCE_ALGORITHM_SET_CHOICE_CUSTOM_ALGORITHM = 0,
	/* It holds a `MathAlgorithm` element. */
	XTCE_ALGORITHM_SET_CHOICE_MATH_ALGORITHM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `AlgorithmSetType`. */
typedef struct xtce_algorithm_set_choice {
	/* Which alternative it holds: a XTCE_ALGORITHM_SET_CHOICE_ constant. */
	uint32_t kind;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_output_trigger_algorithm_type* custom_algorithm;
	/* The `MathAlgorithm` element, if it is the one held; else NULL. */
	xtce_math_algorithm_type* math_algorithm;
} xtce_algorithm_set_choice;

/* An element of the XTCE type `AlgorithmSetType`. */
typedef struct xtce_algorithm_set_type {
	/* One of: `CustomAlgorithm` or `MathAlgorithm`. At least 1,
	 * `items_len` of them. */
	xtce_algorithm_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_algorithm_set_type;

/* An element of the XTCE type `ArgumentInstanceRefType`. */
typedef struct xtce_argument_instance_ref_type {
	/* The `argumentRef` attribute. */
	char* argument_ref;
	/* The `useCalibratedValue` attribute. NULL if it isn't given. */
	bool* use_calibrated_value;
} xtce_argument_instance_ref_type;

/* The kinds of a xtce_argument_comparison_check_choice1: which alternative
 * it holds. */
enum {
	/* It holds a `ParameterInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE1_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `ArgumentInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE1_ARGUMENT_INSTANCE_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentComparisonCheckType`. */
typedef struct xtce_argument_comparison_check_choice1 {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE1_ constant. */
	uint32_t kind;
	/* The `ParameterInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref;
	/* The `ArgumentInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_argument_instance_ref_type* argument_instance_ref;
} xtce_argument_comparison_check_choice1;

/* The kinds of a xtce_argument_comparison_check_choice2: which alternative
 * it holds. */
enum {
	/* It holds a `ParameterInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE2_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `ArgumentInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE2_ARGUMENT_INSTANCE_REF = 1,
	/* It holds a `Value` element. */
	XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE2_VALUE = 2,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentComparisonCheckType`. */
typedef struct xtce_argument_comparison_check_choice2 {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_COMPARISON_CHECK_CHOICE2_ constant. */
	uint32_t kind;
	/* The `ParameterInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref;
	/* The `ArgumentInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_argument_instance_ref_type* argument_instance_ref;
	/* The `Value` element, if it is the one held; else NULL. */
	char* value;
} xtce_argument_comparison_check_choice2;

/* An element of the XTCE type `ArgumentComparisonCheckType`. */
typedef struct xtce_argument_comparison_check_type {
	/* One of: `ParameterInstanceRef` or `ArgumentInstanceRef`. */
	xtce_argument_comparison_check_choice1 choice1;
	/* The `ComparisonOperator` element. */
	xtce_comparison_operators_type comparison_operator;
	/* One of: `ParameterInstanceRef`, `ArgumentInstanceRef` or `Value`. */
	xtce_argument_comparison_check_choice2 choice2;
} xtce_argument_comparison_check_type;

/* The kinds of a xtce_argument_an_ded_conditions_choice: which alternative
 * it holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_ARGUMENT_AN_DED_CONDITIONS_CHOICE_CONDITION = 0,
	/* It holds a `ORedConditions` element. */
	XTCE_ARGUMENT_AN_DED_CONDITIONS_CHOICE_O_RED_CONDITIONS = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentANDedConditionsType`. */
typedef struct xtce_argument_an_ded_conditions_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_AN_DED_CONDITIONS_CHOICE_ constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_argument_comparison_check_type* condition;
	/* The `ORedConditions` element, if it is the one held; else NULL. */
	xtce_argument_o_red_conditions_type* o_red_conditions;
} xtce_argument_an_ded_conditions_choice;

/* An element of the XTCE type `ArgumentANDedConditionsType`. */
typedef struct xtce_argument_an_ded_conditions_type {
	/* One of: `Condition` or `ORedConditions`. At least 2, `items_len`
	 * of them. */
	xtce_argument_an_ded_conditions_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_argument_an_ded_conditions_type;

/* The kinds of a xtce_argument_o_red_conditions_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_ARGUMENT_O_RED_CONDITIONS_CHOICE_CONDITION = 0,
	/* It holds a `ANDedConditions` element. */
	XTCE_ARGUMENT_O_RED_CONDITIONS_CHOICE_AN_DED_CONDITIONS = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentORedConditionsType`. */
typedef struct xtce_argument_o_red_conditions_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_O_RED_CONDITIONS_CHOICE_ constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_argument_comparison_check_type* condition;
	/* The `ANDedConditions` element, if it is the one held; else NULL. */
	xtce_argument_an_ded_conditions_type* an_ded_conditions;
} xtce_argument_o_red_conditions_choice;

/* An element of the XTCE type `ArgumentORedConditionsType`. */
typedef struct xtce_argument_o_red_conditions_type {
	/* One of: `Condition` or `ANDedConditions`. At least 2, `items_len`
	 * of them. */
	xtce_argument_o_red_conditions_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_argument_o_red_conditions_type;

/* The kinds of a xtce_argument_dynamic_value_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ArgumentInstanceRef` element. */
	XTCE_ARGUMENT_DYNAMIC_VALUE_CHOICE_ARGUMENT_INSTANCE_REF = 0,
	/* It holds a `ParameterInstanceRef` element. */
	XTCE_ARGUMENT_DYNAMIC_VALUE_CHOICE_PARAMETER_INSTANCE_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentDynamicValueType`. */
typedef struct xtce_argument_dynamic_value_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_DYNAMIC_VALUE_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ArgumentInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_argument_instance_ref_type* argument_instance_ref;
	/* The `ParameterInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref;
} xtce_argument_dynamic_value_choice;

/* An element of the XTCE type `ArgumentDynamicValueType`. */
typedef struct xtce_argument_dynamic_value_type {
	/* One of: `ArgumentInstanceRef` or `ParameterInstanceRef`. */
	xtce_argument_dynamic_value_choice choice;
	/* The `LinearAdjustment` element. NULL if there is none. */
	xtce_linear_adjustment_type* linear_adjustment;
} xtce_argument_dynamic_value_type;

/* The kinds of a xtce_argument_comparison_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ParameterInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHOICE_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `ArgumentInstanceRef` element. */
	XTCE_ARGUMENT_COMPARISON_CHOICE_ARGUMENT_INSTANCE_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ArgumentComparisonType`. */
typedef struct xtce_argument_comparison_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_COMPARISON_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ParameterInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref;
	/* The `ArgumentInstanceRef` element, if it is the one held; else
	 * NULL. */
	xtce_argument_instance_ref_type* argument_instance_ref;
} xtce_argument_comparison_choice;

/* An element of the XTCE type `ArgumentComparisonType`. */
typedef struct xtce_argument_comparison_type {
	/* The `comparisonOperator` attribute. NULL if it isn't given. */
	xtce_comparison_operators_type* comparison_operator;
	/* The `value` attribute. */
	char* value;
	/* One of: `ParameterInstanceRef` or `ArgumentInstanceRef`. */
	xtce_argument_comparison_choice choice;
} xtce_argument_comparison_type;

/* An element of the XTCE type `ArgumentComparisonListType`. */
typedef struct xtce_argument_comparison_list_type {
	/* The `Comparison` element. At least 1, `comparison_len` of them. */
	xtce_argument_comparison_type* comparison;
	/* How many `comparison` there are. */
	size_t comparison_len;
} xtce_argument_comparison_list_type;

/* The kinds of a xtce_argument_boolean_expression_choice: which alternative
 * it holds. */
enum {
	/* It holds a `Condition` element. */
	XTCE_ARGUMENT_BOOLEAN_EXPRESSION_CHOICE_CONDITION = 0,
	/* It holds a `ANDedConditions` element. */
	XTCE_ARGUMENT_BOOLEAN_EXPRESSION_CHOICE_AN_DED_CONDITIONS = 1,
	/* It holds a `ORedConditions` element. */
	XTCE_ARGUMENT_BOOLEAN_EXPRESSION_CHOICE_O_RED_CONDITIONS = 2,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentBooleanExpressionType`. */
typedef struct xtce_argument_boolean_expression_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_BOOLEAN_EXPRESSION_CHOICE_ constant. */
	uint32_t kind;
	/* The `Condition` element, if it is the one held; else NULL. */
	xtce_argument_comparison_check_type* condition;
	/* The `ANDedConditions` element, if it is the one held; else NULL. */
	xtce_argument_an_ded_conditions_type* an_ded_conditions;
	/* The `ORedConditions` element, if it is the one held; else NULL. */
	xtce_argument_o_red_conditions_type* o_red_conditions;
} xtce_argument_boolean_expression_choice;

/* An element of the XTCE type `ArgumentBooleanExpressionType`. */
typedef struct xtce_argument_boolean_expression_type {
	/* One of: `Condition`, `ANDedConditions` or `ORedConditions`. */
	xtce_argument_boolean_expression_choice choice;
} xtce_argument_boolean_expression_type;

/* The kinds of a xtce_argument_input_set_choice: which alternative it holds. */
enum {
	/* It holds a `InputParameterInstanceRef` element. */
	XTCE_ARGUMENT_INPUT_SET_CHOICE_INPUT_PARAMETER_INSTANCE_REF = 0,
	/* It holds a `InputArgumentInstanceRef` element. */
	XTCE_ARGUMENT_INPUT_SET_CHOICE_INPUT_ARGUMENT_INSTANCE_REF = 1,
	/* It holds a `Constant` element. */
	XTCE_ARGUMENT_INPUT_SET_CHOICE_CONSTANT = 2,
};
/* An alternative of a `<choice>` in the XTCE type `ArgumentInputSetType`. */
typedef struct xtce_argument_input_set_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_INPUT_SET_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `InputParameterInstanceRef` element, if it is the one held;
	 * else NULL. */
	xtce_input_parameter_instance_ref_type* input_parameter_instance_ref;
	/* The `InputArgumentInstanceRef` element, if it is the one held;
	 * else NULL. */
	xtce_argument_instance_ref_type* input_argument_instance_ref;
	/* The `Constant` element, if it is the one held; else NULL. */
	xtce_constant_type* constant;
} xtce_argument_input_set_choice;

/* An element of the XTCE type `ArgumentInputSetType`. */
typedef struct xtce_argument_input_set_type {
	/* One of: `InputParameterInstanceRef`, `InputArgumentInstanceRef` or
	 * `Constant`. At least 1, `items_len` of them. */
	xtce_argument_input_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_argument_input_set_type;

/* An element of the XTCE type `ArgumentInputAlgorithmType`. */
typedef struct xtce_argument_input_algorithm_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `AlgorithmText` element. NULL if there is none. */
	xtce_algorithm_text_type* algorithm_text;
	/* The `ExternalAlgorithmSet` element. NULL if there is none. */
	xtce_external_algorithm_set_type* external_algorithm_set;
	/* The `InputSet` element. NULL if there is none. */
	xtce_argument_input_set_type* input_set;
} xtce_argument_input_algorithm_type;

/* The kinds of a xtce_argument_discrete_lookup_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_ARGUMENT_DISCRETE_LOOKUP_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_ARGUMENT_DISCRETE_LOOKUP_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_ARGUMENT_DISCRETE_LOOKUP_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_ARGUMENT_DISCRETE_LOOKUP_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentDiscreteLookupType`. */
typedef struct xtce_argument_discrete_lookup_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_DISCRETE_LOOKUP_CHOICE_ constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_argument_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_argument_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_argument_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_argument_input_algorithm_type* custom_algorithm;
} xtce_argument_discrete_lookup_choice;

/* An element of the XTCE type `ArgumentDiscreteLookupType`. */
typedef struct xtce_argument_discrete_lookup_type {
	/* The `value` attribute. */
	int64_t value;
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_argument_discrete_lookup_choice choice;
} xtce_argument_discrete_lookup_type;

/* An element of the XTCE type `ArgumentDiscreteLookupListType`. */
typedef struct xtce_argument_discrete_lookup_list_type {
	/* The `defaultValue` attribute. */
	int64_t default_value;
	/* The `DiscreteLookup` element. At least 1, `discrete_lookup_len` of
	 * them. */
	xtce_argument_discrete_lookup_type* discrete_lookup;
	/* How many `discrete_lookup` there are. */
	size_t discrete_lookup_len;
} xtce_argument_discrete_lookup_list_type;

/* The kinds of a xtce_argument_location_in_container_in_bits_choice: which
 * alternative it holds. */
enum {
	/* It holds a `FixedValue` element. */
	XTCE_ARGUMENT_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_FIXED_VALUE = 0,
	/* It holds a `DynamicValue` element. */
	XTCE_ARGUMENT_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_DYNAMIC_VALUE = 1,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_ARGUMENT_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_DISCRETE_LOOKUP_LIST
		= 2,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentLocationInContainerInBitsType`. */
typedef struct xtce_argument_location_in_container_in_bits_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_ constant. */
	uint32_t kind;
	/* The `FixedValue` element, if it is the one held; else NULL. */
	int64_t* fixed_value;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_argument_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_argument_discrete_lookup_list_type* discrete_lookup_list;
} xtce_argument_location_in_container_in_bits_choice;

/* An element of the XTCE type `ArgumentLocationInContainerInBitsType`. */
typedef struct xtce_argument_location_in_container_in_bits_type {
	/* The `referenceLocation` attribute. NULL if it isn't given. */
	xtce_reference_location_type* reference_location;
	/* One of: `FixedValue`, `DynamicValue` or `DiscreteLookupList`. */
	xtce_argument_location_in_container_in_bits_choice choice;
} xtce_argument_location_in_container_in_bits_type;

/* The kinds of a xtce_argument_integer_value_choice: which alternative it
 * holds. */
enum {
	/* It holds a `FixedValue` element. */
	XTCE_ARGUMENT_INTEGER_VALUE_CHOICE_FIXED_VALUE = 0,
	/* It holds a `DynamicValue` element. */
	XTCE_ARGUMENT_INTEGER_VALUE_CHOICE_DYNAMIC_VALUE = 1,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_ARGUMENT_INTEGER_VALUE_CHOICE_DISCRETE_LOOKUP_LIST = 2,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentIntegerValueType`. */
typedef struct xtce_argument_integer_value_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_INTEGER_VALUE_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `FixedValue` element, if it is the one held; else NULL. */
	int64_t* fixed_value;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_argument_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_argument_discrete_lookup_list_type* discrete_lookup_list;
} xtce_argument_integer_value_choice;

/* An element of the XTCE type `ArgumentIntegerValueType`. */
typedef struct xtce_argument_integer_value_type {
	/* One of: `FixedValue`, `DynamicValue` or `DiscreteLookupList`. */
	xtce_argument_integer_value_choice choice;
} xtce_argument_integer_value_type;

/* An element of the XTCE type `ArgumentRepeatType`. */
typedef struct xtce_argument_repeat_type {
	/* The `Count` element. */
	xtce_argument_integer_value_type count;
	/* The `Offset` element. NULL if there is none. */
	xtce_argument_integer_value_type* offset;
} xtce_argument_repeat_type;

/* The kinds of a xtce_argument_match_criteria_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_ARGUMENT_MATCH_CRITERIA_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_ARGUMENT_MATCH_CRITERIA_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_ARGUMENT_MATCH_CRITERIA_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_ARGUMENT_MATCH_CRITERIA_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentMatchCriteriaType`. */
typedef struct xtce_argument_match_criteria_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_MATCH_CRITERIA_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_argument_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_argument_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_argument_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_argument_input_algorithm_type* custom_algorithm;
} xtce_argument_match_criteria_choice;

/* An element of the XTCE type `ArgumentMatchCriteriaType`. */
typedef struct xtce_argument_match_criteria_type {
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_argument_match_criteria_choice choice;
} xtce_argument_match_criteria_type;

/* An element of the XTCE type `ArgumentArgumentRefEntryType`. */
typedef struct xtce_argument_argument_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `argumentRef` attribute. */
	char* argument_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_argument_ref_entry_type;

/* An element of the XTCE type `ArgumentDimensionType`. */
typedef struct xtce_argument_dimension_type {
	/* The `StartingIndex` element. */
	xtce_argument_integer_value_type starting_index;
	/* The `EndingIndex` element. */
	xtce_argument_integer_value_type ending_index;
} xtce_argument_dimension_type;

/* An element of the XTCE type `ArgumentDimensionListType`. */
typedef struct xtce_argument_dimension_list_type {
	/* The `Dimension` element. At least 1, `dimension_len` of them. */
	xtce_argument_dimension_type* dimension;
	/* How many `dimension` there are. */
	size_t dimension_len;
} xtce_argument_dimension_list_type;

/* An element of the XTCE type `ArgumentArrayArgumentRefEntryType`. */
typedef struct xtce_argument_array_argument_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `argumentRef` attribute. */
	char* argument_ref;
	/* The `lastEntryForThisArrayInstance` attribute. NULL if it isn't
	 * given. */
	bool* last_entry_for_this_array_instance;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DimensionList` element. NULL if there is none. */
	xtce_argument_dimension_list_type* dimension_list;
} xtce_argument_array_argument_ref_entry_type;

/* An element of the XTCE type `DimensionType`. */
typedef struct xtce_dimension_type {
	/* The `StartingIndex` element. */
	xtce_integer_value_type starting_index;
	/* The `EndingIndex` element. */
	xtce_integer_value_type ending_index;
} xtce_dimension_type;

/* An element of the XTCE type `DimensionListType`. */
typedef struct xtce_dimension_list_type {
	/* The `Dimension` element. At least 1, `dimension_len` of them. */
	xtce_dimension_type* dimension;
	/* How many `dimension` there are. */
	size_t dimension_len;
} xtce_dimension_list_type;

/* An element of the XTCE type `ArgumentArrayParameterRefEntryType`. */
typedef struct xtce_argument_array_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `lastEntryForThisArrayInstance` attribute. NULL if it isn't
	 * given. */
	bool* last_entry_for_this_array_instance;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DimensionList` element. NULL if there is none. */
	xtce_dimension_list_type* dimension_list;
} xtce_argument_array_parameter_ref_entry_type;

/* An element of the XTCE type `UnitType`. */
typedef struct xtce_unit_type {
	/* The `power` attribute. NULL if it isn't given. */
	double* power;
	/* The `factor` attribute. NULL if it isn't given. */
	char* factor;
	/* The `description` attribute. NULL if it isn't given. */
	char* description;
	/* The `form` attribute. NULL if it isn't given. */
	xtce_unit_form_type* form;
	/* The element's text. */
	char* value;
} xtce_unit_type;

/* An element of the XTCE type `UnitSetType`. */
typedef struct xtce_unit_set_type {
	/* The `Unit` element. Any number, `unit_len` of them. */
	xtce_unit_type* unit;
	/* How many `unit` there are. */
	size_t unit_len;
} xtce_unit_set_type;

/* An element of the XTCE type `ArgumentBinaryDataEncodingType`. */
typedef struct xtce_argument_binary_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* The `SizeInBits` element. */
	xtce_argument_integer_value_type size_in_bits;
	/* The `FromBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_argument_input_algorithm_type* from_binary_transform_algorithm;
	/* The `ToBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_argument_input_algorithm_type* to_binary_transform_algorithm;
} xtce_argument_binary_data_encoding_type;

/* The kinds of a xtce_argument_variable_string_choice1: which alternative it
 * holds. */
enum {
	/* It holds a `DynamicValue` element. */
	XTCE_ARGUMENT_VARIABLE_STRING_CHOICE1_DYNAMIC_VALUE = 0,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_ARGUMENT_VARIABLE_STRING_CHOICE1_DISCRETE_LOOKUP_LIST = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentVariableStringType`. */
typedef struct xtce_argument_variable_string_choice1 {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_VARIABLE_STRING_CHOICE1_ constant. */
	uint32_t kind;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_argument_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_argument_discrete_lookup_list_type* discrete_lookup_list;
} xtce_argument_variable_string_choice1;

/* The kinds of a xtce_argument_variable_string_choice2: which alternative it
 * holds. */
enum {
	/* It holds a `LeadingSize` element. */
	XTCE_ARGUMENT_VARIABLE_STRING_CHOICE2_LEADING_SIZE = 0,
	/* It holds a `TerminationChar` element. */
	XTCE_ARGUMENT_VARIABLE_STRING_CHOICE2_TERMINATION_CHAR = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentVariableStringType`. */
typedef struct xtce_argument_variable_string_choice2 {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_VARIABLE_STRING_CHOICE2_ constant. */
	uint32_t kind;
	/* The `LeadingSize` element, if it is the one held; else NULL. */
	xtce_leading_size_type* leading_size;
	/* The `TerminationChar` element, if it is the one held; else NULL. */
	char* termination_char;
} xtce_argument_variable_string_choice2;

/* An element of the XTCE type `ArgumentVariableStringType`. */
typedef struct xtce_argument_variable_string_type {
	/* The `maxSizeInBits` attribute. */
	int64_t max_size_in_bits;
	/* One of: `DynamicValue` or `DiscreteLookupList`. NULL if there is
	 * none. */
	xtce_argument_variable_string_choice1* choice1;
	/* One of: `LeadingSize` or `TerminationChar`. */
	xtce_argument_variable_string_choice2 choice2;
} xtce_argument_variable_string_type;

/* The kinds of a xtce_argument_string_data_encoding_choice: which
 * alternative it holds. */
enum {
	/* It holds a `SizeInBits` element. */
	XTCE_ARGUMENT_STRING_DATA_ENCODING_CHOICE_SIZE_IN_BITS = 0,
	/* It holds a `Variable` element. */
	XTCE_ARGUMENT_STRING_DATA_ENCODING_CHOICE_VARIABLE = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentStringDataEncodingType`. */
typedef struct xtce_argument_string_data_encoding_choice {
	/* Which alternative it holds: a
	 * XTCE_ARGUMENT_STRING_DATA_ENCODING_CHOICE_ constant. */
	uint32_t kind;
	/* The `SizeInBits` element, if it is the one held; else NULL. */
	xtce_size_in_bits_type* size_in_bits;
	/* The `Variable` element, if it is the one held; else NULL. */
	xtce_argument_variable_string_type* variable;
} xtce_argument_string_data_encoding_choice;

/* An element of the XTCE type `ArgumentStringDataEncodingType`. */
typedef struct xtce_argument_string_data_encoding_type {
	/* The `bitOrder` attribute. NULL if it isn't given. */
	xtce_bit_order_type* bit_order;
	/* The `byteOrder` attribute. NULL if it isn't given. */
	char* byte_order;
	/* The `encoding` attribute. NULL if it isn't given. */
	xtce_string_encoding_type* encoding;
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* One of: `SizeInBits` or `Variable`. */
	xtce_argument_string_data_encoding_choice choice;
} xtce_argument_string_data_encoding_type;

/* An element of the XTCE type `ArgumentContainerRefEntryType`. */
typedef struct xtce_argument_container_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `containerRef` attribute. */
	char* container_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_container_ref_entry_type;

/* An element of the XTCE type `ArgumentContainerSegmentRefEntryType`. */
typedef struct xtce_argument_container_segment_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `containerRef` attribute. */
	char* container_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_container_segment_ref_entry_type;

/* An element of the XTCE type `ValueEnumerationType`. */
typedef struct xtce_value_enumeration_type {
	/* The `value` attribute. */
	int64_t value;
	/* The `maxValue` attribute. NULL if it isn't given. */
	int64_t* max_value;
	/* The `label` attribute. */
	char* label;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
} xtce_value_enumeration_type;

/* An element of the XTCE type `EnumerationListType`. */
typedef struct xtce_enumeration_list_type {
	/* The `Enumeration` element. At least 1, `enumeration_len` of them. */
	xtce_value_enumeration_type* enumeration;
	/* How many `enumeration` there are. */
	size_t enumeration_len;
} xtce_enumeration_list_type;

/* An element of the XTCE type `ArgumentFixedValueEntryType`. */
typedef struct xtce_argument_fixed_value_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `binaryValue` attribute. */
	char* binary_value;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_fixed_value_entry_type;

/* An element of the XTCE type `NumberFormatType`. */
typedef struct xtce_number_format_type {
	/* The `numberBase` attribute. NULL if it isn't given. */
	xtce_radix_type* number_base;
	/* The `minimumFractionDigits` attribute. NULL if it isn't given. */
	int64_t* minimum_fraction_digits;
	/* The `maximumFractionDigits` attribute. NULL if it isn't given. */
	int64_t* maximum_fraction_digits;
	/* The `minimumIntegerDigits` attribute. NULL if it isn't given. */
	int64_t* minimum_integer_digits;
	/* The `maximumIntegerDigits` attribute. NULL if it isn't given. */
	int64_t* maximum_integer_digits;
	/* The `negativeSuffix` attribute. NULL if it isn't given. */
	char* negative_suffix;
	/* The `positiveSuffix` attribute. NULL if it isn't given. */
	char* positive_suffix;
	/* The `negativePrefix` attribute. NULL if it isn't given. */
	char* negative_prefix;
	/* The `positivePrefix` attribute. NULL if it isn't given. */
	char* positive_prefix;
	/* The `showThousandsGrouping` attribute. NULL if it isn't given. */
	bool* show_thousands_grouping;
	/* The `notation` attribute. NULL if it isn't given. */
	xtce_floating_point_notation_type* notation;
} xtce_number_format_type;

/* An element of the XTCE type `ToStringType`. */
typedef struct xtce_to_string_type {
	/* The `NumberFormat` element. */
	xtce_number_format_type number_format;
} xtce_to_string_type;

/* An element of the XTCE type `ArgumentIndirectParameterRefEntryType`. */
typedef struct xtce_argument_indirect_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `aliasNameSpace` attribute. NULL if it isn't given. */
	char* alias_name_space;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `ParameterInstance` element. */
	xtce_parameter_instance_ref_type parameter_instance;
} xtce_argument_indirect_parameter_ref_entry_type;

/* An element of the XTCE type `ArgumentType`. */
typedef struct xtce_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `argumentTypeRef` attribute. */
	char* argument_type_ref;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_type;

/* An element of the XTCE type `ArgumentListType`. */
typedef struct xtce_argument_list_type {
	/* The `Argument` element. At least 1, `argument_len` of them. */
	xtce_argument_type* argument;
	/* How many `argument` there are. */
	size_t argument_len;
} xtce_argument_list_type;

/* The kinds of a xtce_argument_math_operation_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ValueOperand` element. */
	XTCE_ARGUMENT_MATH_OPERATION_CHOICE_VALUE_OPERAND = 0,
	/* It holds a `ThisParameterOperand` element. */
	XTCE_ARGUMENT_MATH_OPERATION_CHOICE_THIS_PARAMETER_OPERAND = 1,
	/* It holds a `Operator` element. */
	XTCE_ARGUMENT_MATH_OPERATION_CHOICE_OPERATOR = 2,
	/* It holds a `ParameterInstanceRefOperand` element. */
	XTCE_ARGUMENT_MATH_OPERATION_CHOICE_PARAMETER_INSTANCE_REF_OPERAND = 3,
	/* It holds a `ArgumentInstanceRefOperand` element. */
	XTCE_ARGUMENT_MATH_OPERATION_CHOICE_ARGUMENT_INSTANCE_REF_OPERAND = 4,
};
/* An alternative of a `<choice>` in the XTCE type
 * `ArgumentMathOperationType`. */
typedef struct xtce_argument_math_operation_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_MATH_OPERATION_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ValueOperand` element, if it is the one held; else NULL. */
	char* value_operand;
	/* The `ThisParameterOperand` element, if it is the one held; else
	 * NULL. */
	char* this_parameter_operand;
	/* The `Operator` element, if it is the one held; else NULL. */
	xtce_math_operators_type* operator_;
	/* The `ParameterInstanceRefOperand` element, if it is the one held;
	 * else NULL. */
	xtce_parameter_instance_ref_type* parameter_instance_ref_operand;
	/* The `ArgumentInstanceRefOperand` element, if it is the one held;
	 * else NULL. */
	xtce_argument_instance_ref_type* argument_instance_ref_operand;
} xtce_argument_math_operation_choice;

/* An element of the XTCE type `ArgumentMathOperationType`. */
typedef struct xtce_argument_math_operation_type {
	/* One of: `ValueOperand`, `ThisParameterOperand`, `Operator`,
	 * `ParameterInstanceRefOperand` or `ArgumentInstanceRefOperand`. At
	 * least 1, `items_len` of them. */
	xtce_argument_math_operation_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_argument_math_operation_type;

/* An element of the XTCE type `ArgumentParameterRefEntryType`. */
typedef struct xtce_argument_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_parameter_ref_entry_type;

/* An element of the XTCE type `ArgumentParameterSegmentRefEntryType`. */
typedef struct xtce_argument_parameter_segment_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_parameter_segment_ref_entry_type;

/* An element of the XTCE type `ArgumentStreamSegmentEntryType`. */
typedef struct xtce_argument_stream_segment_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `streamRef` attribute. */
	char* stream_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_argument_location_in_container_in_bits_type*
		location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_argument_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_argument_match_criteria_type* include_condition;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_argument_stream_segment_entry_type;

/* An element of the XTCE type `IntegerRangeType`. */
typedef struct xtce_integer_range_type {
	/* The `minInclusive` attribute. NULL if it isn't given. */
	int64_t* min_inclusive;
	/* The `maxInclusive` attribute. NULL if it isn't given. */
	int64_t* max_inclusive;
} xtce_integer_range_type;

/* The kinds of a xtce_string_argument_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_STRING_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_STRING_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_STRING_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_STRING_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `StringArgumentType`. */
typedef struct xtce_string_argument_choice {
	/* Which alternative it holds: a XTCE_STRING_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_string_argument_choice;

/* An element of the XTCE type `StringArgumentType`. */
typedef struct xtce_string_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `restrictionPattern` attribute. NULL if it isn't given. */
	char* restriction_pattern;
	/* The `characterWidth` attribute. NULL if it isn't given. */
	xtce_character_width_type* character_width;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_string_argument_choice* choice;
	/* The `SizeRangeInCharacters` element. NULL if there is none. */
	xtce_integer_range_type* size_range_in_characters;
} xtce_string_argument_type;

/* The kinds of a xtce_enumerated_argument_choice: which alternative it
 * holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_ENUMERATED_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_ENUMERATED_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_ENUMERATED_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_ENUMERATED_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `EnumeratedArgumentType`. */
typedef struct xtce_enumerated_argument_choice {
	/* Which alternative it holds: a XTCE_ENUMERATED_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_enumerated_argument_choice;

/* An element of the XTCE type `EnumeratedArgumentType`. */
typedef struct xtce_enumerated_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_enumerated_argument_choice* choice;
	/* The `EnumerationList` element. */
	xtce_enumeration_list_type enumeration_list;
} xtce_enumerated_argument_type;

/* The kinds of a xtce_integer_argument_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_INTEGER_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_INTEGER_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_INTEGER_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_INTEGER_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `IntegerArgumentType`. */
typedef struct xtce_integer_argument_choice {
	/* Which alternative it holds: a XTCE_INTEGER_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_integer_argument_choice;

/* An element of the XTCE type `ValidIntegerRangeSetType`. */
typedef struct xtce_valid_integer_range_set_type {
	/* The `validRangeAppliesToCalibrated` attribute. NULL if it isn't
	 * given. */
	bool* valid_range_applies_to_calibrated;
	/* The `ValidRange` element. At least 1, `valid_range_len` of them. */
	xtce_integer_range_type* valid_range;
	/* How many `valid_range` there are. */
	size_t valid_range_len;
} xtce_valid_integer_range_set_type;

/* An element of the XTCE type `IntegerArgumentType`. */
typedef struct xtce_integer_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	int64_t* initial_value;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	int64_t* size_in_bits;
	/* The `signed` attribute. NULL if it isn't given. */
	bool* signed_;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_integer_argument_choice* choice;
	/* The `ToString` element. NULL if there is none. */
	xtce_to_string_type* to_string;
	/* The `ValidRangeSet` element. NULL if there is none. */
	xtce_valid_integer_range_set_type* valid_range_set;
} xtce_integer_argument_type;

/* The kinds of a xtce_binary_argument_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_BINARY_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_BINARY_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_BINARY_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_BINARY_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `BinaryArgumentType`. */
typedef struct xtce_binary_argument_choice {
	/* Which alternative it holds: a XTCE_BINARY_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_binary_argument_choice;

/* An element of the XTCE type `BinaryArgumentType`. */
typedef struct xtce_binary_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_binary_argument_choice* choice;
} xtce_binary_argument_type;

/* The kinds of a xtce_float_argument_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_FLOAT_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_FLOAT_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_FLOAT_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_FLOAT_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `FloatArgumentType`. */
typedef struct xtce_float_argument_choice {
	/* Which alternative it holds: a XTCE_FLOAT_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_float_argument_choice;

/* An element of the XTCE type `ValidFloatRangeSetType`. */
typedef struct xtce_valid_float_range_set_type {
	/* The `validRangeAppliesToCalibrated` attribute. NULL if it isn't
	 * given. */
	bool* valid_range_applies_to_calibrated;
	/* The `ValidRange` element. At least 1, `valid_range_len` of them. */
	xtce_float_range_type* valid_range;
	/* How many `valid_range` there are. */
	size_t valid_range_len;
} xtce_valid_float_range_set_type;

/* An element of the XTCE type `FloatArgumentType`. */
typedef struct xtce_float_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	double* initial_value;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	xtce_float_size_in_bits_type* size_in_bits;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_float_argument_choice* choice;
	/* The `ToString` element. NULL if there is none. */
	xtce_to_string_type* to_string;
	/* The `ValidRangeSet` element. NULL if there is none. */
	xtce_valid_float_range_set_type* valid_range_set;
} xtce_float_argument_type;

/* The kinds of a xtce_boolean_argument_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_BOOLEAN_ARGUMENT_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_BOOLEAN_ARGUMENT_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_BOOLEAN_ARGUMENT_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_BOOLEAN_ARGUMENT_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `BooleanArgumentType`. */
typedef struct xtce_boolean_argument_choice {
	/* Which alternative it holds: a XTCE_BOOLEAN_ARGUMENT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_argument_string_data_encoding_type* string_data_encoding;
} xtce_boolean_argument_choice;

/* An element of the XTCE type `BooleanArgumentType`. */
typedef struct xtce_boolean_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `oneStringValue` attribute. NULL if it isn't given. */
	char* one_string_value;
	/* The `zeroStringValue` attribute. NULL if it isn't given. */
	char* zero_string_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_boolean_argument_choice* choice;
} xtce_boolean_argument_type;

/* An element of the XTCE type `RelativeTimeArgumentType`. */
typedef struct xtce_relative_time_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Encoding` element. NULL if there is none. */
	xtce_encoding_type* encoding;
	/* The `ReferenceTime` element. NULL if there is none. */
	xtce_reference_time_type* reference_time;
} xtce_relative_time_argument_type;

/* An element of the XTCE type `ArrayArgumentType`. */
typedef struct xtce_array_argument_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `arrayTypeRef` attribute. */
	char* array_type_ref;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DimensionList` element. */
	xtce_argument_dimension_list_type dimension_list;
} xtce_array_argument_type;

/* The kinds of a xtce_argument_type_set_choice: which alternative it holds. */
enum {
	/* It holds a `StringArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_STRING_ARGUMENT_TYPE = 0,
	/* It holds a `EnumeratedArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_ENUMERATED_ARGUMENT_TYPE = 1,
	/* It holds a `IntegerArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_INTEGER_ARGUMENT_TYPE = 2,
	/* It holds a `BinaryArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_BINARY_ARGUMENT_TYPE = 3,
	/* It holds a `FloatArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_FLOAT_ARGUMENT_TYPE = 4,
	/* It holds a `BooleanArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_BOOLEAN_ARGUMENT_TYPE = 5,
	/* It holds a `RelativeTimeArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_RELATIVE_TIME_ARGUMENT_TYPE = 6,
	/* It holds a `AbsoluteTimeArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_ABSOLUTE_TIME_ARGUMENT_TYPE = 7,
	/* It holds a `ArrayArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_ARRAY_ARGUMENT_TYPE = 8,
	/* It holds a `AggregateArgumentType` element. */
	XTCE_ARGUMENT_TYPE_SET_CHOICE_AGGREGATE_ARGUMENT_TYPE = 9,
};
/* An alternative of a `<choice>` in the XTCE type `ArgumentTypeSetType`. */
typedef struct xtce_argument_type_set_choice {
	/* Which alternative it holds: a XTCE_ARGUMENT_TYPE_SET_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `StringArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_string_argument_type* string_argument_type;
	/* The `EnumeratedArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_enumerated_argument_type* enumerated_argument_type;
	/* The `IntegerArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_integer_argument_type* integer_argument_type;
	/* The `BinaryArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_binary_argument_type* binary_argument_type;
	/* The `FloatArgumentType` element, if it is the one held; else NULL. */
	xtce_float_argument_type* float_argument_type;
	/* The `BooleanArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_boolean_argument_type* boolean_argument_type;
	/* The `RelativeTimeArgumentType` element, if it is the one held;
	 * else NULL. */
	xtce_relative_time_argument_type* relative_time_argument_type;
	/* The `AbsoluteTimeArgumentType` element, if it is the one held;
	 * else NULL. */
	xtce_absolute_time_argument_type* absolute_time_argument_type;
	/* The `ArrayArgumentType` element, if it is the one held; else NULL. */
	xtce_array_argument_type* array_argument_type;
	/* The `AggregateArgumentType` element, if it is the one held; else
	 * NULL. */
	xtce_aggregate_argument_type* aggregate_argument_type;
} xtce_argument_type_set_choice;

/* An element of the XTCE type `ArgumentTypeSetType`. */
typedef struct xtce_argument_type_set_type {
	/* One of: `StringArgumentType`, `EnumeratedArgumentType`,
	 * `IntegerArgumentType`, `BinaryArgumentType`, `FloatArgumentType`,
	 * `BooleanArgumentType`, `RelativeTimeArgumentType`,
	 * `AbsoluteTimeArgumentType`, `ArrayArgumentType` or
	 * `AggregateArgumentType`. At least 1, `items_len` of them. */
	xtce_argument_type_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_argument_type_set_type;

/* The kinds of a xtce_location_in_container_in_bits_choice: which
 * alternative it holds. */
enum {
	/* It holds a `FixedValue` element. */
	XTCE_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_FIXED_VALUE = 0,
	/* It holds a `DynamicValue` element. */
	XTCE_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_DYNAMIC_VALUE = 1,
	/* It holds a `DiscreteLookupList` element. */
	XTCE_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_DISCRETE_LOOKUP_LIST = 2,
};
/* An alternative of a `<choice>` in the XTCE type
 * `LocationInContainerInBitsType`. */
typedef struct xtce_location_in_container_in_bits_choice {
	/* Which alternative it holds: a
	 * XTCE_LOCATION_IN_CONTAINER_IN_BITS_CHOICE_ constant. */
	uint32_t kind;
	/* The `FixedValue` element, if it is the one held; else NULL. */
	int64_t* fixed_value;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_dynamic_value_type* dynamic_value;
	/* The `DiscreteLookupList` element, if it is the one held; else
	 * NULL. */
	xtce_discrete_lookup_list_type* discrete_lookup_list;
} xtce_location_in_container_in_bits_choice;

/* An element of the XTCE type `LocationInContainerInBitsType`. */
typedef struct xtce_location_in_container_in_bits_type {
	/* The `referenceLocation` attribute. NULL if it isn't given. */
	xtce_reference_location_type* reference_location;
	/* One of: `FixedValue`, `DynamicValue` or `DiscreteLookupList`. */
	xtce_location_in_container_in_bits_choice choice;
} xtce_location_in_container_in_bits_type;

/* An element of the XTCE type `RepeatType`. */
typedef struct xtce_repeat_type {
	/* The `Count` element. */
	xtce_integer_value_type count;
	/* The `Offset` element. NULL if there is none. */
	xtce_integer_value_type* offset;
} xtce_repeat_type;

/* An element of the XTCE type `TimeAssociationType`. */
typedef struct xtce_time_association_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `instance` attribute. NULL if it isn't given. */
	int64_t* instance;
	/* The `useCalibratedValue` attribute. NULL if it isn't given. */
	bool* use_calibrated_value;
	/* The `interpolateTime` attribute. NULL if it isn't given. */
	bool* interpolate_time;
	/* The `offset` attribute. NULL if it isn't given. */
	double* offset;
	/* The `unit` attribute. NULL if it isn't given. */
	xtce_time_association_unit_type* unit;
} xtce_time_association_type;

/* An element of the XTCE type `ArrayParameterRefEntryType`. */
typedef struct xtce_array_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DimensionList` element. NULL if there is none. */
	xtce_dimension_list_type* dimension_list;
} xtce_array_parameter_ref_entry_type;

/* An element of the XTCE type `ArrayParameterType`. */
typedef struct xtce_array_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `arrayTypeRef` attribute. */
	char* array_type_ref;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DimensionList` element. */
	xtce_dimension_list_type dimension_list;
} xtce_array_parameter_type;

/* An element of the XTCE type `AuthorSetType`. */
typedef struct xtce_author_set_type {
	/* The `Author` element. Any number, `author_len` of them. */
	char** author;
	/* How many `author` there are. */
	size_t author_len;
} xtce_author_set_type;

/* An element of the XTCE type `AutoInvertType`. */
typedef struct xtce_auto_invert_type {
	/* The `badFramesToAutoInvert` attribute. NULL if it isn't given. */
	int64_t* bad_frames_to_auto_invert;
	/* The `InvertAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* invert_algorithm;
} xtce_auto_invert_type;

/* The kinds of a xtce_restriction_criteria_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_RESTRICTION_CRITERIA_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_RESTRICTION_CRITERIA_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_RESTRICTION_CRITERIA_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_RESTRICTION_CRITERIA_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type `RestrictionCriteriaType`. */
typedef struct xtce_restriction_criteria_choice {
	/* Which alternative it holds: a XTCE_RESTRICTION_CRITERIA_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
} xtce_restriction_criteria_choice;

/* An element of the XTCE type `RestrictionCriteriaType`. */
typedef struct xtce_restriction_criteria_type {
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_restriction_criteria_choice choice;
	/* The `NextContainer` element. NULL if there is none. */
	xtce_container_ref_type* next_container;
} xtce_restriction_criteria_type;

/* An element of the XTCE type `BaseContainerType`. */
typedef struct xtce_base_container_type {
	/* The `containerRef` attribute. */
	char* container_ref;
	/* The `RestrictionCriteria` element. NULL if there is none. */
	xtce_restriction_criteria_type* restriction_criteria;
} xtce_base_container_type;

/* An element of the XTCE type `BaseMetaCommandType`. */
typedef struct xtce_base_meta_command_type {
	/* The `metaCommandRef` attribute. */
	char* meta_command_ref;
	/* The `ArgumentAssignmentList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_assignment_list;
} xtce_base_meta_command_type;

/* The kinds of a xtce_binary_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_BINARY_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_BINARY_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `BinaryAlarmType`. */
typedef struct xtce_binary_alarm_choice {
	/* Which alternative it holds: a XTCE_BINARY_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_binary_alarm_choice;

/* An element of the XTCE type `BinaryAlarmType`. */
typedef struct xtce_binary_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_binary_alarm_choice* choice;
} xtce_binary_alarm_type;

/* The kinds of a xtce_binary_context_alarm_choice: which alternative it
 * holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_BINARY_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_BINARY_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `BinaryContextAlarmType`. */
typedef struct xtce_binary_context_alarm_choice {
	/* Which alternative it holds: a XTCE_BINARY_CONTEXT_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_binary_context_alarm_choice;

/* An element of the XTCE type `BinaryContextAlarmType`. */
typedef struct xtce_binary_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_binary_context_alarm_choice* choice;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_binary_context_alarm_type;

/* An element of the XTCE type `BinaryContextAlarmListType`. */
typedef struct xtce_binary_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_binary_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_binary_context_alarm_list_type;

/* The kinds of a xtce_binary_parameter_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_BINARY_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_BINARY_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_BINARY_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_BINARY_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `BinaryParameterType`. */
typedef struct xtce_binary_parameter_choice {
	/* Which alternative it holds: a XTCE_BINARY_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_binary_parameter_choice;

/* An element of the XTCE type `BinaryParameterType`. */
typedef struct xtce_binary_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_binary_parameter_choice* choice;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_binary_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_binary_context_alarm_list_type* context_alarm_list;
} xtce_binary_parameter_type;

/* An element of the XTCE type `MetaCommandStepType`. */
typedef struct xtce_meta_command_step_type {
	/* The `metaCommandRef` attribute. */
	char* meta_command_ref;
	/* The `ArgumentAssignmentList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_assignment_list;
} xtce_meta_command_step_type;

/* An element of the XTCE type `MetaCommandStepListType`. */
typedef struct xtce_meta_command_step_list_type {
	/* The `MetaCommandStep` element. At least 1, `meta_command_step_len`
	 * of them. */
	xtce_meta_command_step_type* meta_command_step;
	/* How many `meta_command_step` there are. */
	size_t meta_command_step_len;
} xtce_meta_command_step_list_type;

/* An element of the XTCE type `BlockMetaCommandType`. */
typedef struct xtce_block_meta_command_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `MetaCommandStepList` element. */
	xtce_meta_command_step_list_type meta_command_step_list;
} xtce_block_meta_command_type;

/* The kinds of a xtce_boolean_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_BOOLEAN_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_BOOLEAN_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `BooleanAlarmType`. */
typedef struct xtce_boolean_alarm_choice {
	/* Which alternative it holds: a XTCE_BOOLEAN_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_boolean_alarm_choice;

/* An element of the XTCE type `BooleanAlarmType`. */
typedef struct xtce_boolean_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_boolean_alarm_choice* choice;
} xtce_boolean_alarm_type;

/* The kinds of a xtce_boolean_context_alarm_choice: which alternative it
 * holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_BOOLEAN_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_BOOLEAN_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `BooleanContextAlarmType`. */
typedef struct xtce_boolean_context_alarm_choice {
	/* Which alternative it holds: a XTCE_BOOLEAN_CONTEXT_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_boolean_context_alarm_choice;

/* An element of the XTCE type `BooleanContextAlarmType`. */
typedef struct xtce_boolean_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_boolean_context_alarm_choice* choice;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_boolean_context_alarm_type;

/* An element of the XTCE type `BooleanContextAlarmListType`. */
typedef struct xtce_boolean_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_boolean_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_boolean_context_alarm_list_type;

/* The kinds of a xtce_boolean_parameter_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_BOOLEAN_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_BOOLEAN_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_BOOLEAN_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_BOOLEAN_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `BooleanParameterType`. */
typedef struct xtce_boolean_parameter_choice {
	/* Which alternative it holds: a XTCE_BOOLEAN_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_boolean_parameter_choice;

/* An element of the XTCE type `BooleanParameterType`. */
typedef struct xtce_boolean_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `oneStringValue` attribute. NULL if it isn't given. */
	char* one_string_value;
	/* The `zeroStringValue` attribute. NULL if it isn't given. */
	char* zero_string_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_boolean_parameter_choice* choice;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_boolean_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_boolean_context_alarm_list_type* context_alarm_list;
} xtce_boolean_parameter_type;

/* An element of the XTCE type `ChangeAlarmRangesType`. */
typedef struct xtce_change_alarm_ranges_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `rangeForm` attribute. NULL if it isn't given. */
	xtce_range_form_type* range_form;
	/* The `changeType` attribute. NULL if it isn't given. */
	xtce_change_span_type* change_type;
	/* The `changeBasis` attribute. NULL if it isn't given. */
	xtce_change_basis_type* change_basis;
	/* The `spanOfInterestInSamples` attribute. NULL if it isn't given. */
	int64_t* span_of_interest_in_samples;
	/* The `spanOfInterestInSeconds` attribute. NULL if it isn't given. */
	double* span_of_interest_in_seconds;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `WatchRange` element. NULL if there is none. */
	xtce_float_range_type* watch_range;
	/* The `WarningRange` element. NULL if there is none. */
	xtce_float_range_type* warning_range;
	/* The `DistressRange` element. NULL if there is none. */
	xtce_float_range_type* distress_range;
	/* The `CriticalRange` element. NULL if there is none. */
	xtce_float_range_type* critical_range;
	/* The `SevereRange` element. NULL if there is none. */
	xtce_float_range_type* severe_range;
} xtce_change_alarm_ranges_type;

/* The kinds of a xtce_command_container_entry_list_choice: which alternative
 * it holds. */
enum {
	/* It holds a `ParameterRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_PARAMETER_REF_ENTRY = 0,
	/* It holds a `ParameterSegmentRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_PARAMETER_SEGMENT_REF_ENTRY =
		1,
	/* It holds a `ContainerRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_CONTAINER_REF_ENTRY = 2,
	/* It holds a `ContainerSegmentRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_CONTAINER_SEGMENT_REF_ENTRY =
		3,
	/* It holds a `StreamSegmentEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_STREAM_SEGMENT_ENTRY = 4,
	/* It holds a `IndirectParameterRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_INDIRECT_PARAMETER_REF_ENTRY =
		5,
	/* It holds a `ArrayParameterRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_ARRAY_PARAMETER_REF_ENTRY = 6,
	/* It holds a `ArgumentRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_ARGUMENT_REF_ENTRY = 7,
	/* It holds a `ArrayArgumentRefEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_ARRAY_ARGUMENT_REF_ENTRY = 8,
	/* It holds a `FixedValueEntry` element. */
	XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_FIXED_VALUE_ENTRY = 9,
};
/* An alternative of a `<choice>` in the XTCE type
 * `CommandContainerEntryListType`. */
typedef struct xtce_command_container_entry_list_choice {
	/* Which alternative it holds: a
	 * XTCE_COMMAND_CONTAINER_ENTRY_LIST_CHOICE_ constant. */
	uint32_t kind;
	/* The `ParameterRefEntry` element, if it is the one held; else NULL. */
	xtce_argument_parameter_ref_entry_type* parameter_ref_entry;
	/* The `ParameterSegmentRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_argument_parameter_segment_ref_entry_type*
		parameter_segment_ref_entry;
	/* The `ContainerRefEntry` element, if it is the one held; else NULL. */
	xtce_argument_container_ref_entry_type* container_ref_entry;
	/* The `ContainerSegmentRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_argument_container_segment_ref_entry_type*
		container_segment_ref_entry;
	/* The `StreamSegmentEntry` element, if it is the one held; else
	 * NULL. */
	xtce_argument_stream_segment_entry_type* stream_segment_entry;
	/* The `IndirectParameterRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_argument_indirect_parameter_ref_entry_type*
		indirect_parameter_ref_entry;
	/* The `ArrayParameterRefEntry` element, if it is the one held; else
	 * NULL. */
	xtce_argument_array_parameter_ref_entry_type* array_parameter_ref_entry;
	/* The `ArgumentRefEntry` element, if it is the one held; else NULL. */
	xtce_argument_argument_ref_entry_type* argument_ref_entry;
	/* The `ArrayArgumentRefEntry` element, if it is the one held; else
	 * NULL. */
	xtce_argument_array_argument_ref_entry_type* array_argument_ref_entry;
	/* The `FixedValueEntry` element, if it is the one held; else NULL. */
	xtce_argument_fixed_value_entry_type* fixed_value_entry;
} xtce_command_container_entry_list_choice;

/* An element of the XTCE type `CommandContainerEntryListType`. */
typedef struct xtce_command_container_entry_list_type {
	/* One of: `ParameterRefEntry`, `ParameterSegmentRefEntry`,
	 * `ContainerRefEntry`, `ContainerSegmentRefEntry`,
	 * `StreamSegmentEntry`, `IndirectParameterRefEntry`,
	 * `ArrayParameterRefEntry`, `ArgumentRefEntry`,
	 * `ArrayArgumentRefEntry` or `FixedValueEntry`. Any number,
	 * `items_len` of them. */
	xtce_command_container_entry_list_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_command_container_entry_list_type;

/* An element of the XTCE type `RateInStreamType`. */
typedef struct xtce_rate_in_stream_type {
	/* The `basis` attribute. NULL if it isn't given. */
	xtce_basis_type* basis;
	/* The `minimumValue` attribute. NULL if it isn't given. */
	double* minimum_value;
	/* The `maximumValue` attribute. NULL if it isn't given. */
	double* maximum_value;
} xtce_rate_in_stream_type;

/* An element of the XTCE type `RateInStreamWithStreamNameType`. */
typedef struct xtce_rate_in_stream_with_stream_name_type {
	/* The `basis` attribute. NULL if it isn't given. */
	xtce_basis_type* basis;
	/* The `minimumValue` attribute. NULL if it isn't given. */
	double* minimum_value;
	/* The `maximumValue` attribute. NULL if it isn't given. */
	double* maximum_value;
	/* The `streamRef` attribute. */
	char* stream_ref;
} xtce_rate_in_stream_with_stream_name_type;

/* An element of the XTCE type `RateInStreamSetType`. */
typedef struct xtce_rate_in_stream_set_type {
	/* The `RateInStream` element. At least 1, `rate_in_stream_len` of
	 * them. */
	xtce_rate_in_stream_with_stream_name_type* rate_in_stream;
	/* How many `rate_in_stream` there are. */
	size_t rate_in_stream_len;
} xtce_rate_in_stream_set_type;

/* An element of the XTCE type `ContainerBinaryDataEncodingType`. */
typedef struct xtce_container_binary_data_encoding_type {
	/* The `ErrorDetectCorrect` element. NULL if there is none. */
	xtce_error_detect_correct_type* error_detect_correct;
	/* The `SizeInBits` element. NULL if there is none. */
	xtce_integer_value_type* size_in_bits;
	/* The `FromBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* from_binary_transform_algorithm;
	/* The `ToBinaryTransformAlgorithm` element. NULL if there is none. */
	xtce_input_algorithm_type* to_binary_transform_algorithm;
} xtce_container_binary_data_encoding_type;

/* An element of the XTCE type `ParameterRefEntryType`. */
typedef struct xtce_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_parameter_ref_entry_type;

/* An element of the XTCE type `ParameterSegmentRefEntryType`. */
typedef struct xtce_parameter_segment_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_parameter_segment_ref_entry_type;

/* An element of the XTCE type `ContainerRefEntryType`. */
typedef struct xtce_container_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `containerRef` attribute. */
	char* container_ref;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_container_ref_entry_type;

/* An element of the XTCE type `ContainerSegmentRefEntryType`. */
typedef struct xtce_container_segment_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `containerRef` attribute. */
	char* container_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_container_segment_ref_entry_type;

/* An element of the XTCE type `StreamSegmentEntryType`. */
typedef struct xtce_stream_segment_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `streamRef` attribute. */
	char* stream_ref;
	/* The `order` attribute. NULL if it isn't given. */
	int64_t* order;
	/* The `sizeInBits` attribute. */
	int64_t size_in_bits;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
} xtce_stream_segment_entry_type;

/* An element of the XTCE type `IndirectParameterRefEntryType`. */
typedef struct xtce_indirect_parameter_ref_entry_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `aliasNameSpace` attribute. NULL if it isn't given. */
	char* alias_name_space;
	/* The `LocationInContainerInBits` element. NULL if there is none. */
	xtce_location_in_container_in_bits_type* location_in_container_in_bits;
	/* The `RepeatEntry` element. NULL if there is none. */
	xtce_repeat_type* repeat_entry;
	/* The `IncludeCondition` element. NULL if there is none. */
	xtce_match_criteria_type* include_condition;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `ParameterInstance` element. */
	xtce_parameter_instance_ref_type parameter_instance;
} xtce_indirect_parameter_ref_entry_type;

/* The kinds of a xtce_entry_list_choice: which alternative it holds. */
enum {
	/* It holds a `ParameterRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_PARAMETER_REF_ENTRY = 0,
	/* It holds a `ParameterSegmentRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_PARAMETER_SEGMENT_REF_ENTRY = 1,
	/* It holds a `ContainerRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_CONTAINER_REF_ENTRY = 2,
	/* It holds a `ContainerSegmentRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_CONTAINER_SEGMENT_REF_ENTRY = 3,
	/* It holds a `StreamSegmentEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_STREAM_SEGMENT_ENTRY = 4,
	/* It holds a `IndirectParameterRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_INDIRECT_PARAMETER_REF_ENTRY = 5,
	/* It holds a `ArrayParameterRefEntry` element. */
	XTCE_ENTRY_LIST_CHOICE_ARRAY_PARAMETER_REF_ENTRY = 6,
};
/* An alternative of a `<choice>` in the XTCE type `EntryListType`. */
typedef struct xtce_entry_list_choice {
	/* Which alternative it holds: a XTCE_ENTRY_LIST_CHOICE_ constant. */
	uint32_t kind;
	/* The `ParameterRefEntry` element, if it is the one held; else NULL. */
	xtce_parameter_ref_entry_type* parameter_ref_entry;
	/* The `ParameterSegmentRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_parameter_segment_ref_entry_type* parameter_segment_ref_entry;
	/* The `ContainerRefEntry` element, if it is the one held; else NULL. */
	xtce_container_ref_entry_type* container_ref_entry;
	/* The `ContainerSegmentRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_container_segment_ref_entry_type* container_segment_ref_entry;
	/* The `StreamSegmentEntry` element, if it is the one held; else
	 * NULL. */
	xtce_stream_segment_entry_type* stream_segment_entry;
	/* The `IndirectParameterRefEntry` element, if it is the one held;
	 * else NULL. */
	xtce_indirect_parameter_ref_entry_type* indirect_parameter_ref_entry;
	/* The `ArrayParameterRefEntry` element, if it is the one held; else
	 * NULL. */
	xtce_array_parameter_ref_entry_type* array_parameter_ref_entry;
} xtce_entry_list_choice;

/* An element of the XTCE type `EntryListType`. */
typedef struct xtce_entry_list_type {
	/* One of: `ParameterRefEntry`, `ParameterSegmentRefEntry`,
	 * `ContainerRefEntry`, `ContainerSegmentRefEntry`,
	 * `StreamSegmentEntry`, `IndirectParameterRefEntry` or
	 * `ArrayParameterRefEntry`. Any number, `items_len` of them. */
	xtce_entry_list_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_entry_list_type;

/* An element of the XTCE type `SequenceContainerType`. */
typedef struct xtce_sequence_container_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `abstract` attribute. NULL if it isn't given. */
	bool* abstract_;
	/* The `idlePattern` attribute. NULL if it isn't given. */
	char* idle_pattern;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DefaultRateInStream` element. NULL if there is none. */
	xtce_rate_in_stream_type* default_rate_in_stream;
	/* The `RateInStreamSet` element. NULL if there is none. */
	xtce_rate_in_stream_set_type* rate_in_stream_set;
	/* The `BinaryEncoding` element. NULL if there is none. */
	xtce_container_binary_data_encoding_type* binary_encoding;
	/* The `EntryList` element. */
	xtce_entry_list_type entry_list;
	/* The `BaseContainer` element. NULL if there is none. */
	xtce_base_container_type* base_container;
} xtce_sequence_container_type;

/* An element of the XTCE type `CommandContainerSetType`. */
typedef struct xtce_command_container_set_type {
	/* The `CommandContainer` element. At least 1,
	 * `command_container_len` of them. */
	xtce_sequence_container_type* command_container;
	/* How many `command_container` there are. */
	size_t command_container_len;
} xtce_command_container_set_type;

/* An element of the XTCE type `CommandContainerType`. */
typedef struct xtce_command_container_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `DefaultRateInStream` element. NULL if there is none. */
	xtce_rate_in_stream_type* default_rate_in_stream;
	/* The `RateInStreamSet` element. NULL if there is none. */
	xtce_rate_in_stream_set_type* rate_in_stream_set;
	/* The `BinaryEncoding` element. NULL if there is none. */
	xtce_container_binary_data_encoding_type* binary_encoding;
	/* The `EntryList` element. */
	xtce_command_container_entry_list_type entry_list;
	/* The `BaseContainer` element. NULL if there is none. */
	xtce_base_container_type* base_container;
} xtce_command_container_type;

/* The kinds of a xtce_string_parameter_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_STRING_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_STRING_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_STRING_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_STRING_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `StringParameterType`. */
typedef struct xtce_string_parameter_choice {
	/* Which alternative it holds: a XTCE_STRING_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_string_parameter_choice;

/* The kinds of a xtce_string_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_STRING_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_STRING_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `StringAlarmType`. */
typedef struct xtce_string_alarm_choice {
	/* Which alternative it holds: a XTCE_STRING_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_string_alarm_choice;

/* An element of the XTCE type `StringAlarmLevelType`. */
typedef struct xtce_string_alarm_level_type {
	/* The `alarmLevel` attribute. */
	xtce_concern_levels_type alarm_level;
	/* The `matchPattern` attribute. */
	char* match_pattern;
} xtce_string_alarm_level_type;

/* An element of the XTCE type `StringAlarmListType`. */
typedef struct xtce_string_alarm_list_type {
	/* The `StringAlarm` element. At least 1, `string_alarm_len` of them. */
	xtce_string_alarm_level_type* string_alarm;
	/* How many `string_alarm` there are. */
	size_t string_alarm_len;
} xtce_string_alarm_list_type;

/* An element of the XTCE type `StringAlarmType`. */
typedef struct xtce_string_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `defaultAlarmLevel` attribute. NULL if it isn't given. */
	xtce_concern_levels_type* default_alarm_level;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_string_alarm_choice* choice;
	/* The `StringAlarmList` element. NULL if there is none. */
	xtce_string_alarm_list_type* string_alarm_list;
} xtce_string_alarm_type;

/* The kinds of a xtce_string_context_alarm_choice: which alternative it
 * holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_STRING_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_STRING_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `StringContextAlarmType`. */
typedef struct xtce_string_context_alarm_choice {
	/* Which alternative it holds: a XTCE_STRING_CONTEXT_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_string_context_alarm_choice;

/* An element of the XTCE type `StringContextAlarmType`. */
typedef struct xtce_string_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `defaultAlarmLevel` attribute. NULL if it isn't given. */
	xtce_concern_levels_type* default_alarm_level;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_string_context_alarm_choice* choice;
	/* The `StringAlarmList` element. NULL if there is none. */
	xtce_string_alarm_list_type* string_alarm_list;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_string_context_alarm_type;

/* An element of the XTCE type `StringContextAlarmListType`. */
typedef struct xtce_string_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_string_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_string_context_alarm_list_type;

/* An element of the XTCE type `StringParameterType`. */
typedef struct xtce_string_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `restrictionPattern` attribute. NULL if it isn't given. */
	char* restriction_pattern;
	/* The `characterWidth` attribute. NULL if it isn't given. */
	xtce_character_width_type* character_width;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_string_parameter_choice* choice;
	/* The `SizeRangeInCharacters` element. NULL if there is none. */
	xtce_integer_range_type* size_range_in_characters;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_string_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_string_context_alarm_list_type* context_alarm_list;
} xtce_string_parameter_type;

/* The kinds of a xtce_enumerated_parameter_choice: which alternative it
 * holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_ENUMERATED_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_ENUMERATED_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_ENUMERATED_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_ENUMERATED_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `EnumeratedParameterType`. */
typedef struct xtce_enumerated_parameter_choice {
	/* Which alternative it holds: a XTCE_ENUMERATED_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_enumerated_parameter_choice;

/* The kinds of a xtce_enumeration_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_ENUMERATION_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_ENUMERATION_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `EnumerationAlarmType`. */
typedef struct xtce_enumeration_alarm_choice {
	/* Which alternative it holds: a XTCE_ENUMERATION_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_enumeration_alarm_choice;

/* An element of the XTCE type `EnumerationAlarmLevelType`. */
typedef struct xtce_enumeration_alarm_level_type {
	/* The `alarmLevel` attribute. */
	xtce_concern_levels_type alarm_level;
	/* The `enumerationLabel` attribute. */
	char* enumeration_label;
} xtce_enumeration_alarm_level_type;

/* An element of the XTCE type `EnumerationAlarmListType`. */
typedef struct xtce_enumeration_alarm_list_type {
	/* The `EnumerationAlarm` element. At least 1,
	 * `enumeration_alarm_len` of them. */
	xtce_enumeration_alarm_level_type* enumeration_alarm;
	/* How many `enumeration_alarm` there are. */
	size_t enumeration_alarm_len;
} xtce_enumeration_alarm_list_type;

/* An element of the XTCE type `EnumerationAlarmType`. */
typedef struct xtce_enumeration_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `defaultAlarmLevel` attribute. NULL if it isn't given. */
	xtce_concern_levels_type* default_alarm_level;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_enumeration_alarm_choice* choice;
	/* The `EnumerationAlarmList` element. NULL if there is none. */
	xtce_enumeration_alarm_list_type* enumeration_alarm_list;
} xtce_enumeration_alarm_type;

/* The kinds of a xtce_enumeration_context_alarm_choice: which alternative it
 * holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_ENUMERATION_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_ENUMERATION_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `EnumerationContextAlarmType`. */
typedef struct xtce_enumeration_context_alarm_choice {
	/* Which alternative it holds: a
	 * XTCE_ENUMERATION_CONTEXT_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_enumeration_context_alarm_choice;

/* An element of the XTCE type `EnumerationContextAlarmType`. */
typedef struct xtce_enumeration_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `defaultAlarmLevel` attribute. NULL if it isn't given. */
	xtce_concern_levels_type* default_alarm_level;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_enumeration_context_alarm_choice* choice;
	/* The `EnumerationAlarmList` element. NULL if there is none. */
	xtce_enumeration_alarm_list_type* enumeration_alarm_list;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_enumeration_context_alarm_type;

/* An element of the XTCE type `EnumerationContextAlarmListType`. */
typedef struct xtce_enumeration_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_enumeration_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_enumeration_context_alarm_list_type;

/* An element of the XTCE type `EnumeratedParameterType`. */
typedef struct xtce_enumerated_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_enumerated_parameter_choice* choice;
	/* The `EnumerationList` element. */
	xtce_enumeration_list_type enumeration_list;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_enumeration_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_enumeration_context_alarm_list_type* context_alarm_list;
} xtce_enumerated_parameter_type;

/* The kinds of a xtce_integer_parameter_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_INTEGER_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_INTEGER_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_INTEGER_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_INTEGER_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `IntegerParameterType`. */
typedef struct xtce_integer_parameter_choice {
	/* Which alternative it holds: a XTCE_INTEGER_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_integer_parameter_choice;

/* An element of the XTCE type `IntegerDataValidRangeType`. */
typedef struct xtce_integer_data_valid_range_type {
	/* The `minInclusive` attribute. NULL if it isn't given. */
	int64_t* min_inclusive;
	/* The `maxInclusive` attribute. NULL if it isn't given. */
	int64_t* max_inclusive;
	/* The `validRangeAppliesToCalibrated` attribute. NULL if it isn't
	 * given. */
	bool* valid_range_applies_to_calibrated;
} xtce_integer_data_valid_range_type;

/* The kinds of a xtce_numeric_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_NUMERIC_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_NUMERIC_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `NumericAlarmType`. */
typedef struct xtce_numeric_alarm_choice {
	/* Which alternative it holds: a XTCE_NUMERIC_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_numeric_alarm_choice;

/* An element of the XTCE type `NumericAlarmType`. */
typedef struct xtce_numeric_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_numeric_alarm_choice* choice;
	/* The `StaticAlarmRanges` element. NULL if there is none. */
	xtce_alarm_ranges_type* static_alarm_ranges;
	/* The `ChangeAlarmRanges` element. NULL if there is none. */
	xtce_change_alarm_ranges_type* change_alarm_ranges;
	/* The `AlarmMultiRanges` element. NULL if there is none. */
	xtce_alarm_multi_ranges_type* alarm_multi_ranges;
} xtce_numeric_alarm_type;

/* The kinds of a xtce_numeric_context_alarm_choice: which alternative it
 * holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_NUMERIC_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_NUMERIC_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `NumericContextAlarmType`. */
typedef struct xtce_numeric_context_alarm_choice {
	/* Which alternative it holds: a XTCE_NUMERIC_CONTEXT_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_numeric_context_alarm_choice;

/* An element of the XTCE type `NumericContextAlarmType`. */
typedef struct xtce_numeric_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_numeric_context_alarm_choice* choice;
	/* The `StaticAlarmRanges` element. NULL if there is none. */
	xtce_alarm_ranges_type* static_alarm_ranges;
	/* The `ChangeAlarmRanges` element. NULL if there is none. */
	xtce_change_alarm_ranges_type* change_alarm_ranges;
	/* The `AlarmMultiRanges` element. NULL if there is none. */
	xtce_alarm_multi_ranges_type* alarm_multi_ranges;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_numeric_context_alarm_type;

/* An element of the XTCE type `NumericContextAlarmListType`. */
typedef struct xtce_numeric_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_numeric_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_numeric_context_alarm_list_type;

/* An element of the XTCE type `IntegerParameterType`. */
typedef struct xtce_integer_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	int64_t* initial_value;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	int64_t* size_in_bits;
	/* The `signed` attribute. NULL if it isn't given. */
	bool* signed_;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_integer_parameter_choice* choice;
	/* The `ToString` element. NULL if there is none. */
	xtce_to_string_type* to_string;
	/* The `ValidRange` element. NULL if there is none. */
	xtce_integer_data_valid_range_type* valid_range;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_numeric_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_numeric_context_alarm_list_type* context_alarm_list;
} xtce_integer_parameter_type;

/* The kinds of a xtce_float_parameter_choice: which alternative it holds. */
enum {
	/* It holds a `BinaryDataEncoding` element. */
	XTCE_FLOAT_PARAMETER_CHOICE_BINARY_DATA_ENCODING = 0,
	/* It holds a `FloatDataEncoding` element. */
	XTCE_FLOAT_PARAMETER_CHOICE_FLOAT_DATA_ENCODING = 1,
	/* It holds a `IntegerDataEncoding` element. */
	XTCE_FLOAT_PARAMETER_CHOICE_INTEGER_DATA_ENCODING = 2,
	/* It holds a `StringDataEncoding` element. */
	XTCE_FLOAT_PARAMETER_CHOICE_STRING_DATA_ENCODING = 3,
};
/* An alternative of a `<choice>` in the XTCE type `FloatParameterType`. */
typedef struct xtce_float_parameter_choice {
	/* Which alternative it holds: a XTCE_FLOAT_PARAMETER_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `BinaryDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_binary_data_encoding_type* binary_data_encoding;
	/* The `FloatDataEncoding` element, if it is the one held; else NULL. */
	xtce_float_data_encoding_type* float_data_encoding;
	/* The `IntegerDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_integer_data_encoding_type* integer_data_encoding;
	/* The `StringDataEncoding` element, if it is the one held; else
	 * NULL. */
	xtce_string_data_encoding_type* string_data_encoding;
} xtce_float_parameter_choice;

/* An element of the XTCE type `FloatDataValidRangeType`. */
typedef struct xtce_float_data_valid_range_type {
	/* The `minInclusive` attribute. NULL if it isn't given. */
	double* min_inclusive;
	/* The `minExclusive` attribute. NULL if it isn't given. */
	double* min_exclusive;
	/* The `maxInclusive` attribute. NULL if it isn't given. */
	double* max_inclusive;
	/* The `maxExclusive` attribute. NULL if it isn't given. */
	double* max_exclusive;
	/* The `validRangeAppliesToCalibrated` attribute. NULL if it isn't
	 * given. */
	bool* valid_range_applies_to_calibrated;
} xtce_float_data_valid_range_type;

/* An element of the XTCE type `FloatParameterType`. */
typedef struct xtce_float_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	double* initial_value;
	/* The `sizeInBits` attribute. NULL if it isn't given. */
	xtce_float_size_in_bits_type* size_in_bits;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `UnitSet` element. NULL if there is none. */
	xtce_unit_set_type* unit_set;
	/* One of: `BinaryDataEncoding`, `FloatDataEncoding`,
	 * `IntegerDataEncoding` or `StringDataEncoding`. NULL if there is
	 * none. */
	xtce_float_parameter_choice* choice;
	/* The `ToString` element. NULL if there is none. */
	xtce_to_string_type* to_string;
	/* The `ValidRange` element. NULL if there is none. */
	xtce_float_data_valid_range_type* valid_range;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_numeric_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_numeric_context_alarm_list_type* context_alarm_list;
} xtce_float_parameter_type;

/* The kinds of a xtce_time_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_TIME_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_TIME_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `TimeAlarmType`. */
typedef struct xtce_time_alarm_choice {
	/* Which alternative it holds: a XTCE_TIME_ALARM_CHOICE_ constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_time_alarm_choice;

/* An element of the XTCE type `TimeAlarmRangesType`. */
typedef struct xtce_time_alarm_ranges_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `rangeForm` attribute. NULL if it isn't given. */
	xtce_range_form_type* range_form;
	/* The `timeUnits` attribute. NULL if it isn't given. */
	xtce_time_units_type* time_units;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `WatchRange` element. NULL if there is none. */
	xtce_float_range_type* watch_range;
	/* The `WarningRange` element. NULL if there is none. */
	xtce_float_range_type* warning_range;
	/* The `DistressRange` element. NULL if there is none. */
	xtce_float_range_type* distress_range;
	/* The `CriticalRange` element. NULL if there is none. */
	xtce_float_range_type* critical_range;
	/* The `SevereRange` element. NULL if there is none. */
	xtce_float_range_type* severe_range;
} xtce_time_alarm_ranges_type;

/* An element of the XTCE type `TimeAlarmType`. */
typedef struct xtce_time_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_time_alarm_choice* choice;
	/* The `StaticAlarmRanges` element. NULL if there is none. */
	xtce_time_alarm_ranges_type* static_alarm_ranges;
	/* The `ChangePerSecondAlarmRanges` element. NULL if there is none. */
	xtce_time_alarm_ranges_type* change_per_second_alarm_ranges;
} xtce_time_alarm_type;

/* The kinds of a xtce_time_context_alarm_choice: which alternative it holds. */
enum {
	/* It holds a `AlarmConditions` element. */
	XTCE_TIME_CONTEXT_ALARM_CHOICE_ALARM_CONDITIONS = 0,
	/* It holds a `CustomAlarm` element. */
	XTCE_TIME_CONTEXT_ALARM_CHOICE_CUSTOM_ALARM = 1,
};
/* An alternative of a `<choice>` in the XTCE type `TimeContextAlarmType`. */
typedef struct xtce_time_context_alarm_choice {
	/* Which alternative it holds: a XTCE_TIME_CONTEXT_ALARM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `AlarmConditions` element, if it is the one held; else NULL. */
	xtce_alarm_conditions_type* alarm_conditions;
	/* The `CustomAlarm` element, if it is the one held; else NULL. */
	xtce_custom_alarm_type* custom_alarm;
} xtce_time_context_alarm_choice;

/* An element of the XTCE type `TimeContextAlarmType`. */
typedef struct xtce_time_context_alarm_type {
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `minViolations` attribute. NULL if it isn't given. */
	int64_t* min_violations;
	/* The `minConformance` attribute. NULL if it isn't given. */
	int64_t* min_conformance;
	/* The `disabled` attribute. NULL if it isn't given. */
	bool* disabled;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `AlarmConditions` or `CustomAlarm`. NULL if there is none. */
	xtce_time_context_alarm_choice* choice;
	/* The `StaticAlarmRanges` element. NULL if there is none. */
	xtce_time_alarm_ranges_type* static_alarm_ranges;
	/* The `ChangePerSecondAlarmRanges` element. NULL if there is none. */
	xtce_time_alarm_ranges_type* change_per_second_alarm_ranges;
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
} xtce_time_context_alarm_type;

/* An element of the XTCE type `TimeContextAlarmListType`. */
typedef struct xtce_time_context_alarm_list_type {
	/* The `ContextAlarm` element. At least 1, `context_alarm_len` of
	 * them. */
	xtce_time_context_alarm_type* context_alarm;
	/* How many `context_alarm` there are. */
	size_t context_alarm_len;
} xtce_time_context_alarm_list_type;

/* An element of the XTCE type `RelativeTimeParameterType`. */
typedef struct xtce_relative_time_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `baseType` attribute. NULL if it isn't given. */
	char* base_type;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Encoding` element. NULL if there is none. */
	xtce_encoding_type* encoding;
	/* The `ReferenceTime` element. NULL if there is none. */
	xtce_reference_time_type* reference_time;
	/* The `DefaultAlarm` element. NULL if there is none. */
	xtce_time_alarm_type* default_alarm;
	/* The `ContextAlarmList` element. NULL if there is none. */
	xtce_time_context_alarm_list_type* context_alarm_list;
} xtce_relative_time_parameter_type;

/* The kinds of a xtce_parameter_type_set_choice: which alternative it holds. */
enum {
	/* It holds a `StringParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_STRING_PARAMETER_TYPE = 0,
	/* It holds a `EnumeratedParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_ENUMERATED_PARAMETER_TYPE = 1,
	/* It holds a `IntegerParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_INTEGER_PARAMETER_TYPE = 2,
	/* It holds a `BinaryParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_BINARY_PARAMETER_TYPE = 3,
	/* It holds a `FloatParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_FLOAT_PARAMETER_TYPE = 4,
	/* It holds a `BooleanParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_BOOLEAN_PARAMETER_TYPE = 5,
	/* It holds a `RelativeTimeParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_RELATIVE_TIME_PARAMETER_TYPE = 6,
	/* It holds a `AbsoluteTimeParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_ABSOLUTE_TIME_PARAMETER_TYPE = 7,
	/* It holds a `ArrayParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_ARRAY_PARAMETER_TYPE = 8,
	/* It holds a `AggregateParameterType` element. */
	XTCE_PARAMETER_TYPE_SET_CHOICE_AGGREGATE_PARAMETER_TYPE = 9,
};
/* An alternative of a `<choice>` in the XTCE type `ParameterTypeSetType`. */
typedef struct xtce_parameter_type_set_choice {
	/* Which alternative it holds: a XTCE_PARAMETER_TYPE_SET_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `StringParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_string_parameter_type* string_parameter_type;
	/* The `EnumeratedParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_enumerated_parameter_type* enumerated_parameter_type;
	/* The `IntegerParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_integer_parameter_type* integer_parameter_type;
	/* The `BinaryParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_binary_parameter_type* binary_parameter_type;
	/* The `FloatParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_float_parameter_type* float_parameter_type;
	/* The `BooleanParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_boolean_parameter_type* boolean_parameter_type;
	/* The `RelativeTimeParameterType` element, if it is the one held;
	 * else NULL. */
	xtce_relative_time_parameter_type* relative_time_parameter_type;
	/* The `AbsoluteTimeParameterType` element, if it is the one held;
	 * else NULL. */
	xtce_absolute_time_parameter_type* absolute_time_parameter_type;
	/* The `ArrayParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_array_parameter_type* array_parameter_type;
	/* The `AggregateParameterType` element, if it is the one held; else
	 * NULL. */
	xtce_aggregate_parameter_type* aggregate_parameter_type;
} xtce_parameter_type_set_choice;

/* An element of the XTCE type `ParameterTypeSetType`. */
typedef struct xtce_parameter_type_set_type {
	/* One of: `StringParameterType`, `EnumeratedParameterType`,
	 * `IntegerParameterType`, `BinaryParameterType`,
	 * `FloatParameterType`, `BooleanParameterType`,
	 * `RelativeTimeParameterType`, `AbsoluteTimeParameterType`,
	 * `ArrayParameterType` or `AggregateParameterType`. At least 1,
	 * `items_len` of them. */
	xtce_parameter_type_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_parameter_type_set_type;

/* An element of the XTCE type `PhysicalAddressType`. */
typedef struct xtce_physical_address_type {
	/* The `sourceName` attribute. NULL if it isn't given. */
	char* source_name;
	/* The `sourceAddress` attribute. NULL if it isn't given. */
	char* source_address;
	/* The `SubAddress` element. NULL if there is none. */
	xtce_physical_address_type* sub_address;
} xtce_physical_address_type;

/* An element of the XTCE type `PhysicalAddressSetType`. */
typedef struct xtce_physical_address_set_type {
	/* The `PhysicalAddress` element. Any number, `physical_address_len`
	 * of them. */
	xtce_physical_address_type* physical_address;
	/* How many `physical_address` there are. */
	size_t physical_address_len;
} xtce_physical_address_set_type;

/* An element of the XTCE type `ParameterPropertiesType`. */
typedef struct xtce_parameter_properties_type {
	/* The `dataSource` attribute. NULL if it isn't given. */
	xtce_telemetry_data_source_type* data_source;
	/* The `readOnly` attribute. NULL if it isn't given. */
	bool* read_only;
	/* The `persistence` attribute. NULL if it isn't given. */
	bool* persistence;
	/* The `SystemName` element. NULL if there is none. */
	char* system_name;
	/* The `ValidityCondition` element. NULL if there is none. */
	xtce_match_criteria_type* validity_condition;
	/* The `PhysicalAddressSet` element. NULL if there is none. */
	xtce_physical_address_set_type* physical_address_set;
	/* The `TimeAssociation` element. NULL if there is none. */
	xtce_time_association_type* time_association;
} xtce_parameter_properties_type;

/* An element of the XTCE type `ParameterType`. */
typedef struct xtce_parameter_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `parameterTypeRef` attribute. */
	char* parameter_type_ref;
	/* The `initialValue` attribute. NULL if it isn't given. */
	char* initial_value;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `ParameterProperties` element. NULL if there is none. */
	xtce_parameter_properties_type* parameter_properties;
} xtce_parameter_type;

/* The kinds of a xtce_parameter_set_choice: which alternative it holds. */
enum {
	/* It holds a `Parameter` element. */
	XTCE_PARAMETER_SET_CHOICE_PARAMETER = 0,
	/* It holds a `ParameterRef` element. */
	XTCE_PARAMETER_SET_CHOICE_PARAMETER_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ParameterSetType`. */
typedef struct xtce_parameter_set_choice {
	/* Which alternative it holds: a XTCE_PARAMETER_SET_CHOICE_ constant. */
	uint32_t kind;
	/* The `Parameter` element, if it is the one held; else NULL. */
	xtce_parameter_type* parameter;
	/* The `ParameterRef` element, if it is the one held; else NULL. */
	xtce_parameter_ref_type* parameter_ref;
} xtce_parameter_set_choice;

/* An element of the XTCE type `ParameterSetType`. */
typedef struct xtce_parameter_set_type {
	/* One of: `Parameter` or `ParameterRef`. At least 1, `items_len` of
	 * them. */
	xtce_parameter_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_parameter_set_type;

/* The kinds of a xtce_transmission_constraint_choice: which alternative it
 * holds. */
enum {
	/* It holds a `Comparison` element. */
	XTCE_TRANSMISSION_CONSTRAINT_CHOICE_COMPARISON = 0,
	/* It holds a `ComparisonList` element. */
	XTCE_TRANSMISSION_CONSTRAINT_CHOICE_COMPARISON_LIST = 1,
	/* It holds a `BooleanExpression` element. */
	XTCE_TRANSMISSION_CONSTRAINT_CHOICE_BOOLEAN_EXPRESSION = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_TRANSMISSION_CONSTRAINT_CHOICE_CUSTOM_ALGORITHM = 3,
};
/* An alternative of a `<choice>` in the XTCE type
 * `TransmissionConstraintType`. */
typedef struct xtce_transmission_constraint_choice {
	/* Which alternative it holds: a XTCE_TRANSMISSION_CONSTRAINT_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
} xtce_transmission_constraint_choice;

/* An element of the XTCE type `TransmissionConstraintType`. */
typedef struct xtce_transmission_constraint_type {
	/* The `timeOut` attribute. NULL if it isn't given. */
	char* time_out;
	/* The `suspendable` attribute. NULL if it isn't given. */
	bool* suspendable;
	/* One of: `Comparison`, `ComparisonList`, `BooleanExpression` or
	 * `CustomAlgorithm`. */
	xtce_transmission_constraint_choice choice;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_transmission_constraint_type;

/* An element of the XTCE type `TransmissionConstraintListType`. */
typedef struct xtce_transmission_constraint_list_type {
	/* The `TransmissionConstraint` element. At least 1,
	 * `transmission_constraint_len` of them. */
	xtce_transmission_constraint_type* transmission_constraint;
	/* How many `transmission_constraint` there are. */
	size_t transmission_constraint_len;
} xtce_transmission_constraint_list_type;

/* An element of the XTCE type `SignificanceType`. */
typedef struct xtce_significance_type {
	/* The `spaceSystemAtRisk` attribute. NULL if it isn't given. */
	char* space_system_at_risk;
	/* The `reasonForWarning` attribute. NULL if it isn't given. */
	char* reason_for_warning;
	/* The `consequenceLevel` attribute. NULL if it isn't given. */
	xtce_consequence_level_type* consequence_level;
} xtce_significance_type;

/* An element of the XTCE type `ContextSignificanceType`. */
typedef struct xtce_context_significance_type {
	/* The `ContextMatch` element. */
	xtce_context_match_type context_match;
	/* The `Significance` element. */
	xtce_significance_type significance;
} xtce_context_significance_type;

/* An element of the XTCE type `ContextSignificanceListType`. */
typedef struct xtce_context_significance_list_type {
	/* The `ContextSignificance` element. At least 1,
	 * `context_significance_len` of them. */
	xtce_context_significance_type* context_significance;
	/* How many `context_significance` there are. */
	size_t context_significance_len;
} xtce_context_significance_list_type;

/* An element of the XTCE type `InterlockType`. */
typedef struct xtce_interlock_type {
	/* The `scopeToSpaceSystem` attribute. NULL if it isn't given. */
	char* scope_to_space_system;
	/* The `verificationToWaitFor` attribute. NULL if it isn't given. */
	xtce_verifier_enumeration_type* verification_to_wait_for;
	/* The `verificationProgressPercentage` attribute. NULL if it isn't
	 * given. */
	double* verification_progress_percentage;
	/* The `suspendable` attribute. NULL if it isn't given. */
	bool* suspendable;
} xtce_interlock_type;

/* The kinds of a xtce_transferred_to_range_verifier_choice1: which
 * alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type
 * `TransferredToRangeVerifierType`. */
typedef struct xtce_transferred_to_range_verifier_choice1 {
	/* Which alternative it holds: a
	 * XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE1_ constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_transferred_to_range_verifier_choice1;

/* The kinds of a xtce_transferred_to_range_verifier_choice2: which
 * alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `TransferredToRangeVerifierType`. */
typedef struct xtce_transferred_to_range_verifier_choice2 {
	/* Which alternative it holds: a
	 * XTCE_TRANSFERRED_TO_RANGE_VERIFIER_CHOICE2_ constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_transferred_to_range_verifier_choice2;

/* An element of the XTCE type `TransferredToRangeVerifierType`. */
typedef struct xtce_transferred_to_range_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_transferred_to_range_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_transferred_to_range_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_transferred_to_range_verifier_type;

/* The kinds of a xtce_sent_from_range_verifier_choice1: which alternative it
 * holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type
 * `SentFromRangeVerifierType`. */
typedef struct xtce_sent_from_range_verifier_choice1 {
	/* Which alternative it holds: a
	 * XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE1_ constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_sent_from_range_verifier_choice1;

/* The kinds of a xtce_sent_from_range_verifier_choice2: which alternative it
 * holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type
 * `SentFromRangeVerifierType`. */
typedef struct xtce_sent_from_range_verifier_choice2 {
	/* Which alternative it holds: a
	 * XTCE_SENT_FROM_RANGE_VERIFIER_CHOICE2_ constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_sent_from_range_verifier_choice2;

/* An element of the XTCE type `SentFromRangeVerifierType`. */
typedef struct xtce_sent_from_range_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_sent_from_range_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_sent_from_range_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_sent_from_range_verifier_type;

/* The kinds of a xtce_received_verifier_choice1: which alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `ReceivedVerifierType`. */
typedef struct xtce_received_verifier_choice1 {
	/* Which alternative it holds: a XTCE_RECEIVED_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_received_verifier_choice1;

/* The kinds of a xtce_received_verifier_choice2: which alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_RECEIVED_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ReceivedVerifierType`. */
typedef struct xtce_received_verifier_choice2 {
	/* Which alternative it holds: a XTCE_RECEIVED_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_received_verifier_choice2;

/* An element of the XTCE type `ReceivedVerifierType`. */
typedef struct xtce_received_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_received_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_received_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_received_verifier_type;

/* The kinds of a xtce_queued_verifier_choice1: which alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_QUEUED_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `QueuedVerifierType`. */
typedef struct xtce_queued_verifier_choice1 {
	/* Which alternative it holds: a XTCE_QUEUED_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_queued_verifier_choice1;

/* The kinds of a xtce_queued_verifier_choice2: which alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_QUEUED_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_QUEUED_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `QueuedVerifierType`. */
typedef struct xtce_queued_verifier_choice2 {
	/* Which alternative it holds: a XTCE_QUEUED_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_queued_verifier_choice2;

/* An element of the XTCE type `QueuedVerifierType`. */
typedef struct xtce_queued_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_queued_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_queued_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
} xtce_queued_verifier_type;

/* The kinds of a xtce_execution_verifier_choice1: which alternative it
 * holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `ExecutionVerifierType`. */
typedef struct xtce_execution_verifier_choice1 {
	/* Which alternative it holds: a XTCE_EXECUTION_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_execution_verifier_choice1;

/* The kinds of a xtce_execution_verifier_choice2: which alternative it
 * holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_EXECUTION_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ExecutionVerifierType`. */
typedef struct xtce_execution_verifier_choice2 {
	/* Which alternative it holds: a XTCE_EXECUTION_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_execution_verifier_choice2;

/* The kinds of a xtce_percent_complete_choice: which alternative it holds. */
enum {
	/* It holds a `FixedValue` element. */
	XTCE_PERCENT_COMPLETE_CHOICE_FIXED_VALUE = 0,
	/* It holds a `DynamicValue` element. */
	XTCE_PERCENT_COMPLETE_CHOICE_DYNAMIC_VALUE = 1,
};
/* An alternative of a `<choice>` in the XTCE type `PercentCompleteType`. */
typedef struct xtce_percent_complete_choice {
	/* Which alternative it holds: a XTCE_PERCENT_COMPLETE_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `FixedValue` element, if it is the one held; else NULL. */
	double* fixed_value;
	/* The `DynamicValue` element, if it is the one held; else NULL. */
	xtce_dynamic_value_type* dynamic_value;
} xtce_percent_complete_choice;

/* An element of the XTCE type `PercentCompleteType`. */
typedef struct xtce_percent_complete_type {
	/* One of: `FixedValue` or `DynamicValue`. */
	xtce_percent_complete_choice choice;
} xtce_percent_complete_type;

/* An element of the XTCE type `ExecutionVerifierType`. */
typedef struct xtce_execution_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_execution_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_execution_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
	/* The `PercentComplete` element. NULL if there is none. */
	xtce_percent_complete_type* percent_complete;
} xtce_execution_verifier_type;

/* The kinds of a xtce_complete_verifier_choice1: which alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `CompleteVerifierType`. */
typedef struct xtce_complete_verifier_choice1 {
	/* Which alternative it holds: a XTCE_COMPLETE_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_complete_verifier_choice1;

/* The kinds of a xtce_complete_verifier_choice2: which alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_COMPLETE_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `CompleteVerifierType`. */
typedef struct xtce_complete_verifier_choice2 {
	/* Which alternative it holds: a XTCE_COMPLETE_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_complete_verifier_choice2;

/* An element of the XTCE type `CompleteVerifierType`. */
typedef struct xtce_complete_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_complete_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_complete_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
	/* The `ReturnParmRef` element. NULL if there is none. */
	xtce_parameter_ref_type* return_parm_ref;
} xtce_complete_verifier_type;

/* The kinds of a xtce_failed_verifier_choice1: which alternative it holds. */
enum {
	/* It holds a `ComparisonList` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_COMPARISON_LIST = 0,
	/* It holds a `ContainerRef` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_CONTAINER_REF = 1,
	/* It holds a `ParameterValueChange` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_PARAMETER_VALUE_CHANGE = 2,
	/* It holds a `CustomAlgorithm` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_CUSTOM_ALGORITHM = 3,
	/* It holds a `BooleanExpression` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_BOOLEAN_EXPRESSION = 4,
	/* It holds a `Comparison` element. */
	XTCE_FAILED_VERIFIER_CHOICE1_COMPARISON = 5,
};
/* An alternative of a `<choice>` in the XTCE type `FailedVerifierType`. */
typedef struct xtce_failed_verifier_choice1 {
	/* Which alternative it holds: a XTCE_FAILED_VERIFIER_CHOICE1_
	 * constant. */
	uint32_t kind;
	/* The `ComparisonList` element, if it is the one held; else NULL. */
	xtce_comparison_list_type* comparison_list;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ParameterValueChange` element, if it is the one held; else
	 * NULL. */
	xtce_parameter_value_change_type* parameter_value_change;
	/* The `CustomAlgorithm` element, if it is the one held; else NULL. */
	xtce_input_algorithm_type* custom_algorithm;
	/* The `BooleanExpression` element, if it is the one held; else NULL. */
	xtce_boolean_expression_type* boolean_expression;
	/* The `Comparison` element, if it is the one held; else NULL. */
	xtce_comparison_type* comparison;
} xtce_failed_verifier_choice1;

/* The kinds of a xtce_failed_verifier_choice2: which alternative it holds. */
enum {
	/* It holds a `CheckWindow` element. */
	XTCE_FAILED_VERIFIER_CHOICE2_CHECK_WINDOW = 0,
	/* It holds a `CheckWindowAlgorithms` element. */
	XTCE_FAILED_VERIFIER_CHOICE2_CHECK_WINDOW_ALGORITHMS = 1,
};
/* An alternative of a `<choice>` in the XTCE type `FailedVerifierType`. */
typedef struct xtce_failed_verifier_choice2 {
	/* Which alternative it holds: a XTCE_FAILED_VERIFIER_CHOICE2_
	 * constant. */
	uint32_t kind;
	/* The `CheckWindow` element, if it is the one held; else NULL. */
	xtce_check_window_type* check_window;
	/* The `CheckWindowAlgorithms` element, if it is the one held; else
	 * NULL. */
	xtce_check_window_algorithms_type* check_window_algorithms;
} xtce_failed_verifier_choice2;

/* An element of the XTCE type `FailedVerifierType`. */
typedef struct xtce_failed_verifier_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ComparisonList`, `ContainerRef`, `ParameterValueChange`,
	 * `CustomAlgorithm`, `BooleanExpression` or `Comparison`. */
	xtce_failed_verifier_choice1 choice1;
	/* One of: `CheckWindow` or `CheckWindowAlgorithms`. */
	xtce_failed_verifier_choice2 choice2;
	/* The `ArgumentRestrictionList` element. NULL if there is none. */
	xtce_argument_assignment_list_type* argument_restriction_list;
	/* The `ReturnParmRef` element. NULL if there is none. */
	xtce_parameter_ref_type* return_parm_ref;
} xtce_failed_verifier_type;

/* An element of the XTCE type `VerifierSetType`. */
typedef struct xtce_verifier_set_type {
	/* The `TransferredToRangeVerifier` element. NULL if there is none. */
	xtce_transferred_to_range_verifier_type* transferred_to_range_verifier;
	/* The `SentFromRangeVerifier` element. NULL if there is none. */
	xtce_sent_from_range_verifier_type* sent_from_range_verifier;
	/* The `ReceivedVerifier` element. NULL if there is none. */
	xtce_received_verifier_type* received_verifier;
	/* The `AcceptedVerifier` element. NULL if there is none. */
	xtce_accepted_verifier_type* accepted_verifier;
	/* The `QueuedVerifier` element. NULL if there is none. */
	xtce_queued_verifier_type* queued_verifier;
	/* The `ExecutionVerifier` element. Any number,
	 * `execution_verifier_len` of them. */
	xtce_execution_verifier_type* execution_verifier;
	/* How many `execution_verifier` there are. */
	size_t execution_verifier_len;
	/* The `CompleteVerifier` element. Any number,
	 * `complete_verifier_len` of them. */
	xtce_complete_verifier_type* complete_verifier;
	/* How many `complete_verifier` there are. */
	size_t complete_verifier_len;
	/* The `FailedVerifier` element. NULL if there is none. */
	xtce_failed_verifier_type* failed_verifier;
} xtce_verifier_set_type;

/* The kinds of a xtce_parameter_to_set_choice: which alternative it holds. */
enum {
	/* It holds a `Derivation` element. */
	XTCE_PARAMETER_TO_SET_CHOICE_DERIVATION = 0,
	/* It holds a `NewValue` element. */
	XTCE_PARAMETER_TO_SET_CHOICE_NEW_VALUE = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ParameterToSetType`. */
typedef struct xtce_parameter_to_set_choice {
	/* Which alternative it holds: a XTCE_PARAMETER_TO_SET_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `Derivation` element, if it is the one held; else NULL. */
	xtce_argument_math_operation_type* derivation;
	/* The `NewValue` element, if it is the one held; else NULL. */
	char* new_value;
} xtce_parameter_to_set_choice;

/* An element of the XTCE type `ParameterToSetType`. */
typedef struct xtce_parameter_to_set_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `setOnVerification` attribute. NULL if it isn't given. */
	xtce_verifier_enumeration_type* set_on_verification;
	/* One of: `Derivation` or `NewValue`. */
	xtce_parameter_to_set_choice choice;
} xtce_parameter_to_set_type;

/* An element of the XTCE type `ParameterToSetListType`. */
typedef struct xtce_parameter_to_set_list_type {
	/* The `ParameterToSet` element. At least 1, `parameter_to_set_len`
	 * of them. */
	xtce_parameter_to_set_type* parameter_to_set;
	/* How many `parameter_to_set` there are. */
	size_t parameter_to_set_len;
} xtce_parameter_to_set_list_type;

/* An element of the XTCE type `ParameterToSuspendAlarmsOnType`. */
typedef struct xtce_parameter_to_suspend_alarms_on_type {
	/* The `parameterRef` attribute. */
	char* parameter_ref;
	/* The `suspenseTime` attribute. */
	char* suspense_time;
	/* The `verifierToTriggerOn` attribute. NULL if it isn't given. */
	xtce_verifier_enumeration_type* verifier_to_trigger_on;
} xtce_parameter_to_suspend_alarms_on_type;

/* An element of the XTCE type `ParametersToSuspendAlarmsOnSetType`. */
typedef struct xtce_parameters_to_suspend_alarms_on_set_type {
	/* The `ParameterToSuspendAlarmsOn` element. At least 1,
	 * `parameter_to_suspend_alarms_on_len` of them. */
	xtce_parameter_to_suspend_alarms_on_type*
		parameter_to_suspend_alarms_on;
	/* How many `parameter_to_suspend_alarms_on` there are. */
	size_t parameter_to_suspend_alarms_on_len;
} xtce_parameters_to_suspend_alarms_on_set_type;

/* An element of the XTCE type `MetaCommandType`. */
typedef struct xtce_meta_command_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `abstract` attribute. NULL if it isn't given. */
	bool* abstract_;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `BaseMetaCommand` element. NULL if there is none. */
	xtce_base_meta_command_type* base_meta_command;
	/* The `SystemName` element. NULL if there is none. */
	char* system_name;
	/* The `ArgumentList` element. NULL if there is none. */
	xtce_argument_list_type* argument_list;
	/* The `CommandContainer` element. NULL if there is none. */
	xtce_command_container_type* command_container;
	/* The `TransmissionConstraintList` element. NULL if there is none. */
	xtce_transmission_constraint_list_type* transmission_constraint_list;
	/* The `DefaultSignificance` element. NULL if there is none. */
	xtce_significance_type* default_significance;
	/* The `ContextSignificanceList` element. NULL if there is none. */
	xtce_context_significance_list_type* context_significance_list;
	/* The `Interlock` element. NULL if there is none. */
	xtce_interlock_type* interlock;
	/* The `VerifierSet` element. NULL if there is none. */
	xtce_verifier_set_type* verifier_set;
	/* The `ParameterToSetList` element. NULL if there is none. */
	xtce_parameter_to_set_list_type* parameter_to_set_list;
	/* The `ParametersToSuspendAlarmsOnSet` element. NULL if there is
	 * none. */
	xtce_parameters_to_suspend_alarms_on_set_type*
		parameters_to_suspend_alarms_on_set;
} xtce_meta_command_type;

/* The kinds of a xtce_meta_command_set_choice: which alternative it holds. */
enum {
	/* It holds a `MetaCommand` element. */
	XTCE_META_COMMAND_SET_CHOICE_META_COMMAND = 0,
	/* It holds a `MetaCommandRef` element. */
	XTCE_META_COMMAND_SET_CHOICE_META_COMMAND_REF = 1,
	/* It holds a `BlockMetaCommand` element. */
	XTCE_META_COMMAND_SET_CHOICE_BLOCK_META_COMMAND = 2,
};
/* An alternative of a `<choice>` in the XTCE type `MetaCommandSetType`. */
typedef struct xtce_meta_command_set_choice {
	/* Which alternative it holds: a XTCE_META_COMMAND_SET_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `MetaCommand` element, if it is the one held; else NULL. */
	xtce_meta_command_type* meta_command;
	/* The `MetaCommandRef` element, if it is the one held; else NULL. */
	char* meta_command_ref;
	/* The `BlockMetaCommand` element, if it is the one held; else NULL. */
	xtce_block_meta_command_type* block_meta_command;
} xtce_meta_command_set_choice;

/* An element of the XTCE type `MetaCommandSetType`. */
typedef struct xtce_meta_command_set_type {
	/* One of: `MetaCommand`, `MetaCommandRef` or `BlockMetaCommand`. At
	 * least 1, `items_len` of them. */
	xtce_meta_command_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_meta_command_set_type;

/* An element of the XTCE type `ServiceRefType`. */
typedef struct xtce_service_ref_type {
	/* The `serviceRef` attribute. */
	char* service_ref;
} xtce_service_ref_type;

/* The kinds of a xtce_fixed_frame_stream_choice: which alternative it holds. */
enum {
	/* It holds a `ContainerRef` element. */
	XTCE_FIXED_FRAME_STREAM_CHOICE_CONTAINER_REF = 0,
	/* It holds a `ServiceRef` element. */
	XTCE_FIXED_FRAME_STREAM_CHOICE_SERVICE_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type `FixedFrameStreamType`. */
typedef struct xtce_fixed_frame_stream_choice {
	/* Which alternative it holds: a XTCE_FIXED_FRAME_STREAM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ServiceRef` element, if it is the one held; else NULL. */
	xtce_service_ref_type* service_ref;
} xtce_fixed_frame_stream_choice;

/* An element of the XTCE type `StreamRefType`. */
typedef struct xtce_stream_ref_type {
	/* The `streamRef` attribute. */
	char* stream_ref;
} xtce_stream_ref_type;

/* An element of the XTCE type `SyncPatternType`. */
typedef struct xtce_sync_pattern_type {
	/* The `pattern` attribute. */
	char* pattern;
	/* The `bitLocationFromStartOfContainer` attribute. NULL if it isn't
	 * given. */
	int64_t* bit_location_from_start_of_container;
	/* The `mask` attribute. NULL if it isn't given. */
	char* mask;
	/* The `maskLengthInBits` attribute. NULL if it isn't given. */
	int64_t* mask_length_in_bits;
	/* The `patternLengthInBits` attribute. */
	int64_t pattern_length_in_bits;
} xtce_sync_pattern_type;

/* An element of the XTCE type `FixedFrameSyncStrategyType`. */
typedef struct xtce_fixed_frame_sync_strategy_type {
	/* The `verifyToLockGoodFrames` attribute. NULL if it isn't given. */
	int64_t* verify_to_lock_good_frames;
	/* The `checkToLockGoodFrames` attribute. NULL if it isn't given. */
	int64_t* check_to_lock_good_frames;
	/* The `maxBitErrorsInSyncPattern` attribute. NULL if it isn't given. */
	int64_t* max_bit_errors_in_sync_pattern;
	/* The `AutoInvert` element. NULL if there is none. */
	xtce_auto_invert_type* auto_invert;
	/* The `SyncPattern` element. */
	xtce_sync_pattern_type sync_pattern;
} xtce_fixed_frame_sync_strategy_type;

/* An element of the XTCE type `FixedFrameStreamType`. */
typedef struct xtce_fixed_frame_stream_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `bitRateInBPS` attribute. NULL if it isn't given. */
	double* bit_rate_in_bps;
	/* The `pcmType` attribute. NULL if it isn't given. */
	xtce_pcm_type* pcm_type;
	/* The `inverted` attribute. NULL if it isn't given. */
	bool* inverted;
	/* The `syncApertureInBits` attribute. NULL if it isn't given. */
	int64_t* sync_aperture_in_bits;
	/* The `frameLengthInBits` attribute. */
	int64_t frame_length_in_bits;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ContainerRef` or `ServiceRef`. */
	xtce_fixed_frame_stream_choice choice;
	/* The `StreamRef` element. NULL if there is none. */
	xtce_stream_ref_type* stream_ref;
	/* The `SyncStrategy` element. */
	xtce_fixed_frame_sync_strategy_type sync_strategy;
} xtce_fixed_frame_stream_type;

/* The kinds of a xtce_variable_frame_stream_choice: which alternative it
 * holds. */
enum {
	/* It holds a `ContainerRef` element. */
	XTCE_VARIABLE_FRAME_STREAM_CHOICE_CONTAINER_REF = 0,
	/* It holds a `ServiceRef` element. */
	XTCE_VARIABLE_FRAME_STREAM_CHOICE_SERVICE_REF = 1,
};
/* An alternative of a `<choice>` in the XTCE type `VariableFrameStreamType`. */
typedef struct xtce_variable_frame_stream_choice {
	/* Which alternative it holds: a XTCE_VARIABLE_FRAME_STREAM_CHOICE_
	 * constant. */
	uint32_t kind;
	/* The `ContainerRef` element, if it is the one held; else NULL. */
	xtce_container_ref_type* container_ref;
	/* The `ServiceRef` element, if it is the one held; else NULL. */
	xtce_service_ref_type* service_ref;
} xtce_variable_frame_stream_choice;

/* An element of the XTCE type `FlagType`. */
typedef struct xtce_flag_type {
	/* The `flagSizeInBits` attribute. NULL if it isn't given. */
	int64_t* flag_size_in_bits;
	/* The `flagBitType` attribute. NULL if it isn't given. */
	xtce_flag_bit_type* flag_bit_type;
} xtce_flag_type;

/* An element of the XTCE type `VariableFrameSyncStrategyType`. */
typedef struct xtce_variable_frame_sync_strategy_type {
	/* The `verifyToLockGoodFrames` attribute. NULL if it isn't given. */
	int64_t* verify_to_lock_good_frames;
	/* The `checkToLockGoodFrames` attribute. NULL if it isn't given. */
	int64_t* check_to_lock_good_frames;
	/* The `maxBitErrorsInSyncPattern` attribute. NULL if it isn't given. */
	int64_t* max_bit_errors_in_sync_pattern;
	/* The `AutoInvert` element. NULL if there is none. */
	xtce_auto_invert_type* auto_invert;
	/* The `Flag` element. */
	xtce_flag_type flag;
} xtce_variable_frame_sync_strategy_type;

/* An element of the XTCE type `VariableFrameStreamType`. */
typedef struct xtce_variable_frame_stream_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `bitRateInBPS` attribute. NULL if it isn't given. */
	double* bit_rate_in_bps;
	/* The `pcmType` attribute. NULL if it isn't given. */
	xtce_pcm_type* pcm_type;
	/* The `inverted` attribute. NULL if it isn't given. */
	bool* inverted;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `ContainerRef` or `ServiceRef`. */
	xtce_variable_frame_stream_choice choice;
	/* The `StreamRef` element. NULL if there is none. */
	xtce_stream_ref_type* stream_ref;
	/* The `SyncStrategy` element. */
	xtce_variable_frame_sync_strategy_type sync_strategy;
} xtce_variable_frame_stream_type;

/* An element of the XTCE type `InputOutputAlgorithmType`. */
typedef struct xtce_input_output_algorithm_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `thread` attribute. NULL if it isn't given. */
	bool* thread;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `AlgorithmText` element. NULL if there is none. */
	xtce_algorithm_text_type* algorithm_text;
	/* The `ExternalAlgorithmSet` element. NULL if there is none. */
	xtce_external_algorithm_set_type* external_algorithm_set;
	/* The `InputSet` element. NULL if there is none. */
	xtce_input_set_type* input_set;
	/* The `OutputSet` element. NULL if there is none. */
	xtce_output_set_type* output_set;
} xtce_input_output_algorithm_type;

/* An element of the XTCE type `CustomStreamType`. */
typedef struct xtce_custom_stream_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `bitRateInBPS` attribute. NULL if it isn't given. */
	double* bit_rate_in_bps;
	/* The `pcmType` attribute. NULL if it isn't given. */
	xtce_pcm_type* pcm_type;
	/* The `inverted` attribute. NULL if it isn't given. */
	bool* inverted;
	/* The `encodedStreamRef` attribute. */
	char* encoded_stream_ref;
	/* The `decodedStreamRef` attribute. */
	char* decoded_stream_ref;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `EncodingAlgorithm` element. */
	xtce_input_algorithm_type encoding_algorithm;
	/* The `DecodingAlgorithm` element. */
	xtce_input_output_algorithm_type decoding_algorithm;
} xtce_custom_stream_type;

/* The kinds of a xtce_stream_set_choice: which alternative it holds. */
enum {
	/* It holds a `FixedFrameStream` element. */
	XTCE_STREAM_SET_CHOICE_FIXED_FRAME_STREAM = 0,
	/* It holds a `VariableFrameStream` element. */
	XTCE_STREAM_SET_CHOICE_VARIABLE_FRAME_STREAM = 1,
	/* It holds a `CustomStream` element. */
	XTCE_STREAM_SET_CHOICE_CUSTOM_STREAM = 2,
};
/* An alternative of a `<choice>` in the XTCE type `StreamSetType`. */
typedef struct xtce_stream_set_choice {
	/* Which alternative it holds: a XTCE_STREAM_SET_CHOICE_ constant. */
	uint32_t kind;
	/* The `FixedFrameStream` element, if it is the one held; else NULL. */
	xtce_fixed_frame_stream_type* fixed_frame_stream;
	/* The `VariableFrameStream` element, if it is the one held; else
	 * NULL. */
	xtce_variable_frame_stream_type* variable_frame_stream;
	/* The `CustomStream` element, if it is the one held; else NULL. */
	xtce_custom_stream_type* custom_stream;
} xtce_stream_set_choice;

/* An element of the XTCE type `StreamSetType`. */
typedef struct xtce_stream_set_type {
	/* One of: `FixedFrameStream`, `VariableFrameStream` or
	 * `CustomStream`. At least 1, `items_len` of them. */
	xtce_stream_set_choice* items;
	/* How many `items` there are. */
	size_t items_len;
} xtce_stream_set_type;

/* An element of the XTCE type `CommandMetaDataType`. */
typedef struct xtce_command_meta_data_type {
	/* The `ParameterTypeSet` element. NULL if there is none. */
	xtce_parameter_type_set_type* parameter_type_set;
	/* The `ParameterSet` element. NULL if there is none. */
	xtce_parameter_set_type* parameter_set;
	/* The `ArgumentTypeSet` element. NULL if there is none. */
	xtce_argument_type_set_type* argument_type_set;
	/* The `MetaCommandSet` element. NULL if there is none. */
	xtce_meta_command_set_type* meta_command_set;
	/* The `CommandContainerSet` element. NULL if there is none. */
	xtce_command_container_set_type* command_container_set;
	/* The `StreamSet` element. NULL if there is none. */
	xtce_stream_set_type* stream_set;
	/* The `AlgorithmSet` element. NULL if there is none. */
	xtce_algorithm_set_type* algorithm_set;
} xtce_command_meta_data_type;

/* An element of the XTCE type `ContainerRefSetType`. */
typedef struct xtce_container_ref_set_type {
	/* The `ContainerRef` element. At least 1, `container_ref_len` of
	 * them. */
	xtce_container_ref_type* container_ref;
	/* How many `container_ref` there are. */
	size_t container_ref_len;
} xtce_container_ref_set_type;

/* An element of the XTCE type `ContainerSetType`. */
typedef struct xtce_container_set_type {
	/* The `SequenceContainer` element. At least 1,
	 * `sequence_container_len` of them. */
	xtce_sequence_container_type* sequence_container;
	/* How many `sequence_container` there are. */
	size_t sequence_container_len;
} xtce_container_set_type;

/* An element of the XTCE type `NoteSetType`. */
typedef struct xtce_note_set_type {
	/* The `Note` element. Any number, `note_len` of them. */
	char** note;
	/* How many `note` there are. */
	size_t note_len;
} xtce_note_set_type;

/* An element of the XTCE type `HistorySetType`. */
typedef struct xtce_history_set_type {
	/* The `History` element. Any number, `history_len` of them. */
	char** history;
	/* How many `history` there are. */
	size_t history_len;
} xtce_history_set_type;

/* An element of the XTCE type `HeaderType`. */
typedef struct xtce_header_type {
	/* The `version` attribute. NULL if it isn't given. */
	char* version;
	/* The `date` attribute. NULL if it isn't given. */
	char* date;
	/* The `classification` attribute. NULL if it isn't given. */
	char* classification;
	/* The `classificationInstructions` attribute. NULL if it isn't
	 * given. */
	char* classification_instructions;
	/* The `validationStatus` attribute. */
	xtce_validation_status_type validation_status;
	/* The `AuthorSet` element. NULL if there is none. */
	xtce_author_set_type* author_set;
	/* The `NoteSet` element. NULL if there is none. */
	xtce_note_set_type* note_set;
	/* The `HistorySet` element. NULL if there is none. */
	xtce_history_set_type* history_set;
} xtce_header_type;

/* An element of the XTCE type `MessageRefType`. */
typedef struct xtce_message_ref_type {
	/* The `messageRef` attribute. */
	char* message_ref;
} xtce_message_ref_type;

/* An element of the XTCE type `MessageRefSetType`. */
typedef struct xtce_message_ref_set_type {
	/* The `MessageRef` element. At least 1, `message_ref_len` of them. */
	xtce_message_ref_type* message_ref;
	/* How many `message_ref` there are. */
	size_t message_ref_len;
} xtce_message_ref_set_type;

/* An element of the XTCE type `MessageType`. */
typedef struct xtce_message_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `MatchCriteria` element. */
	xtce_match_criteria_type match_criteria;
	/* The `ContainerRef` element. */
	xtce_container_ref_type container_ref;
} xtce_message_type;

/* An element of the XTCE type `MessageSetType`. */
typedef struct xtce_message_set_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. NULL if it isn't given. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Message` element. At least 1, `message_len` of them. */
	xtce_message_type* message;
	/* How many `message` there are. */
	size_t message_len;
} xtce_message_set_type;

/* The kinds of a xtce_service_choice: which alternative it holds. */
enum {
	/* It holds a `MessageRefSet` element. */
	XTCE_SERVICE_CHOICE_MESSAGE_REF_SET = 0,
	/* It holds a `ContainerRefSet` element. */
	XTCE_SERVICE_CHOICE_CONTAINER_REF_SET = 1,
};
/* An alternative of a `<choice>` in the XTCE type `ServiceType`. */
typedef struct xtce_service_choice {
	/* Which alternative it holds: a XTCE_SERVICE_CHOICE_ constant. */
	uint32_t kind;
	/* The `MessageRefSet` element, if it is the one held; else NULL. */
	xtce_message_ref_set_type* message_ref_set;
	/* The `ContainerRefSet` element, if it is the one held; else NULL. */
	xtce_container_ref_set_type* container_ref_set;
} xtce_service_choice;

/* An element of the XTCE type `ServiceType`. */
typedef struct xtce_service_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* One of: `MessageRefSet` or `ContainerRefSet`. */
	xtce_service_choice choice;
} xtce_service_type;

/* An element of the XTCE type `ServiceSetType`. */
typedef struct xtce_service_set_type {
	/* The `Service` element. At least 1, `service_len` of them. */
	xtce_service_type* service;
	/* How many `service` there are. */
	size_t service_len;
} xtce_service_set_type;

/* An element of the XTCE type `TelemetryMetaDataType`. */
typedef struct xtce_telemetry_meta_data_type {
	/* The `ParameterTypeSet` element. NULL if there is none. */
	xtce_parameter_type_set_type* parameter_type_set;
	/* The `ParameterSet` element. NULL if there is none. */
	xtce_parameter_set_type* parameter_set;
	/* The `ContainerSet` element. NULL if there is none. */
	xtce_container_set_type* container_set;
	/* The `MessageSet` element. NULL if there is none. */
	xtce_message_set_type* message_set;
	/* The `StreamSet` element. NULL if there is none. */
	xtce_stream_set_type* stream_set;
	/* The `AlgorithmSet` element. NULL if there is none. */
	xtce_algorithm_set_type* algorithm_set;
} xtce_telemetry_meta_data_type;

/* An element of the XTCE type `SpaceSystemType`. */
typedef struct xtce_space_system_type {
	/* The `shortDescription` attribute. NULL if it isn't given. */
	char* short_description;
	/* The `name` attribute. */
	char* name;
	/* The `systemType` attribute. NULL if it isn't given. */
	xtce_system_type_type* system_type;
	/* The `assetType` attribute. NULL if it isn't given. */
	char* asset_type;
	/* The `operationalStatus` attribute. NULL if it isn't given. */
	char* operational_status;
	/* The `xml:base` attribute. NULL if it isn't given. */
	char* xml_base;
	/* The `LongDescription` element. NULL if there is none. */
	char* long_description;
	/* The `AliasSet` element. NULL if there is none. */
	xtce_alias_set_type* alias_set;
	/* The `AncillaryDataSet` element. NULL if there is none. */
	xtce_ancillary_data_set_type* ancillary_data_set;
	/* The `Header` element. NULL if there is none. */
	xtce_header_type* header;
	/* The `TelemetryMetaData` element. NULL if there is none. */
	xtce_telemetry_meta_data_type* telemetry_meta_data;
	/* The `CommandMetaData` element. NULL if there is none. */
	xtce_command_meta_data_type* command_meta_data;
	/* The `ServiceSet` element. NULL if there is none. */
	xtce_service_set_type* service_set;
	/* The `SpaceSystem` element. Any number, `space_system_len` of them. */
	xtce_space_system_type* space_system;
	/* How many `space_system` there are. */
	size_t space_system_len;
} xtce_space_system_type;

/* The callbacks that reading a document calls, one for each element type,
 * with each element's struct as it is made, children before their parents. A
 * NULL one isn't called. Each is given the context that reading was given
 * and the element, which it may read but not keep: the element belongs to
 * the tree being made. It returns 0 to go on reading, or a positive status,
 * which stops it. */
typedef struct xtce_observer {
	/* Sees each `ANDedConditionsType` element. */
	int (*an_ded_conditions_type)(void* ctx,
				      const xtce_an_ded_conditions_type* v);
	/* Sees each `AbsoluteTimeArgumentType` element. */
	int (*absolute_time_argument_type)(void* ctx,
		const xtce_absolute_time_argument_type* v);
	/* Sees each `AbsoluteTimeParameterType` element. */
	int (*absolute_time_parameter_type)(void* ctx,
		const xtce_absolute_time_parameter_type* v);
	/* Sees each `AcceptedVerifierType` element. */
	int (*accepted_verifier_type)(void* ctx,
				      const xtce_accepted_verifier_type* v);
	/* Sees each `AggregateArgumentType` element. */
	int (*aggregate_argument_type)(void* ctx,
				       const xtce_aggregate_argument_type* v);
	/* Sees each `AggregateParameterType` element. */
	int (*aggregate_parameter_type)(void* ctx,
					const xtce_aggregate_parameter_type* v);
	/* Sees each `AlarmConditionsType` element. */
	int (*alarm_conditions_type)(void* ctx,
				     const xtce_alarm_conditions_type* v);
	/* Sees each `AlarmMultiRangesType` element. */
	int (*alarm_multi_ranges_type)(void* ctx,
				       const xtce_alarm_multi_ranges_type* v);
	/* Sees each `AlarmRangesType` element. */
	int (*alarm_ranges_type)(void* ctx, const xtce_alarm_ranges_type* v);
	/* Sees each `AlgorithmSetType` element. */
	int (*algorithm_set_type)(void* ctx, const xtce_algorithm_set_type* v);
	/* Sees each `AlgorithmTextType` element. */
	int (*algorithm_text_type)(void* ctx,
				   const xtce_algorithm_text_type* v);
	/* Sees each `AliasSetType` element. */
	int (*alias_set_type)(void* ctx, const xtce_alias_set_type* v);
	/* Sees each `AliasType` element. */
	int (*alias_type)(void* ctx, const xtce_alias_type* v);
	/* Sees each `AncillaryDataSetType` element. */
	int (*ancillary_data_set_type)(void* ctx,
				       const xtce_ancillary_data_set_type* v);
	/* Sees each `AncillaryDataType` element. */
	int (*ancillary_data_type)(void* ctx,
				   const xtce_ancillary_data_type* v);
	/* Sees each `ArgumentANDedConditionsType` element. */
	int (*argument_an_ded_conditions_type)(void* ctx,
		const xtce_argument_an_ded_conditions_type* v);
	/* Sees each `ArgumentArgumentRefEntryType` element. */
	int (*argument_argument_ref_entry_type)(void* ctx,
		const xtce_argument_argument_ref_entry_type* v);
	/* Sees each `ArgumentArrayArgumentRefEntryType` element. */
	int (*argument_array_argument_ref_entry_type)(void* ctx,
		const xtce_argument_array_argument_ref_entry_type* v);
	/* Sees each `ArgumentArrayParameterRefEntryType` element. */
	int (*argument_array_parameter_ref_entry_type)(void* ctx,
		const xtce_argument_array_parameter_ref_entry_type* v);
	/* Sees each `ArgumentAssignmentListType` element. */
	int (*argument_assignment_list_type)(void* ctx,
		const xtce_argument_assignment_list_type* v);
	/* Sees each `ArgumentAssignmentType` element. */
	int (*argument_assignment_type)(void* ctx,
					const xtce_argument_assignment_type* v);
	/* Sees each `ArgumentBinaryDataEncodingType` element. */
	int (*argument_binary_data_encoding_type)(void* ctx,
		const xtce_argument_binary_data_encoding_type* v);
	/* Sees each `ArgumentBooleanExpressionType` element. */
	int (*argument_boolean_expression_type)(void* ctx,
		const xtce_argument_boolean_expression_type* v);
	/* Sees each `ArgumentComparisonCheckType` element. */
	int (*argument_comparison_check_type)(void* ctx,
		const xtce_argument_comparison_check_type* v);
	/* Sees each `ArgumentComparisonListType` element. */
	int (*argument_comparison_list_type)(void* ctx,
		const xtce_argument_comparison_list_type* v);
	/* Sees each `ArgumentComparisonType` element. */
	int (*argument_comparison_type)(void* ctx,
					const xtce_argument_comparison_type* v);
	/* Sees each `ArgumentContainerRefEntryType` element. */
	int (*argument_container_ref_entry_type)(void* ctx,
		const xtce_argument_container_ref_entry_type* v);
	/* Sees each `ArgumentContainerSegmentRefEntryType` element. */
	int (*argument_container_segment_ref_entry_type)(void* ctx,
		const xtce_argument_container_segment_ref_entry_type* v);
	/* Sees each `ArgumentDimensionListType` element. */
	int (*argument_dimension_list_type)(void* ctx,
		const xtce_argument_dimension_list_type* v);
	/* Sees each `ArgumentDimensionType` element. */
	int (*argument_dimension_type)(void* ctx,
				       const xtce_argument_dimension_type* v);
	/* Sees each `ArgumentDiscreteLookupListType` element. */
	int (*argument_discrete_lookup_list_type)(void* ctx,
		const xtce_argument_discrete_lookup_list_type* v);
	/* Sees each `ArgumentDiscreteLookupType` element. */
	int (*argument_discrete_lookup_type)(void* ctx,
		const xtce_argument_discrete_lookup_type* v);
	/* Sees each `ArgumentDynamicValueType` element. */
	int (*argument_dynamic_value_type)(void* ctx,
		const xtce_argument_dynamic_value_type* v);
	/* Sees each `ArgumentFixedValueEntryType` element. */
	int (*argument_fixed_value_entry_type)(void* ctx,
		const xtce_argument_fixed_value_entry_type* v);
	/* Sees each `ArgumentIndirectParameterRefEntryType` element. */
	int (*argument_indirect_parameter_ref_entry_type)(void* ctx,
		const xtce_argument_indirect_parameter_ref_entry_type* v);
	/* Sees each `ArgumentInputAlgorithmType` element. */
	int (*argument_input_algorithm_type)(void* ctx,
		const xtce_argument_input_algorithm_type* v);
	/* Sees each `ArgumentInputSetType` element. */
	int (*argument_input_set_type)(void* ctx,
				       const xtce_argument_input_set_type* v);
	/* Sees each `ArgumentInstanceRefType` element. */
	int (*argument_instance_ref_type)(void* ctx,
		const xtce_argument_instance_ref_type* v);
	/* Sees each `ArgumentIntegerValueType` element. */
	int (*argument_integer_value_type)(void* ctx,
		const xtce_argument_integer_value_type* v);
	/* Sees each `ArgumentListType` element. */
	int (*argument_list_type)(void* ctx, const xtce_argument_list_type* v);
	/* Sees each `ArgumentLocationInContainerInBitsType` element. */
	int (*argument_location_in_container_in_bits_type)(void* ctx,
		const xtce_argument_location_in_container_in_bits_type* v);
	/* Sees each `ArgumentMatchCriteriaType` element. */
	int (*argument_match_criteria_type)(void* ctx,
		const xtce_argument_match_criteria_type* v);
	/* Sees each `ArgumentMathOperationType` element. */
	int (*argument_math_operation_type)(void* ctx,
		const xtce_argument_math_operation_type* v);
	/* Sees each `ArgumentORedConditionsType` element. */
	int (*argument_o_red_conditions_type)(void* ctx,
		const xtce_argument_o_red_conditions_type* v);
	/* Sees each `ArgumentParameterRefEntryType` element. */
	int (*argument_parameter_ref_entry_type)(void* ctx,
		const xtce_argument_parameter_ref_entry_type* v);
	/* Sees each `ArgumentParameterSegmentRefEntryType` element. */
	int (*argument_parameter_segment_ref_entry_type)(void* ctx,
		const xtce_argument_parameter_segment_ref_entry_type* v);
	/* Sees each `ArgumentRepeatType` element. */
	int (*argument_repeat_type)(void* ctx,
				    const xtce_argument_repeat_type* v);
	/* Sees each `ArgumentStreamSegmentEntryType` element. */
	int (*argument_stream_segment_entry_type)(void* ctx,
		const xtce_argument_stream_segment_entry_type* v);
	/* Sees each `ArgumentStringDataEncodingType` element. */
	int (*argument_string_data_encoding_type)(void* ctx,
		const xtce_argument_string_data_encoding_type* v);
	/* Sees each `ArgumentType` element. */
	int (*argument_type)(void* ctx, const xtce_argument_type* v);
	/* Sees each `ArgumentTypeSetType` element. */
	int (*argument_type_set_type)(void* ctx,
				      const xtce_argument_type_set_type* v);
	/* Sees each `ArgumentVariableStringType` element. */
	int (*argument_variable_string_type)(void* ctx,
		const xtce_argument_variable_string_type* v);
	/* Sees each `ArrayArgumentType` element. */
	int (*array_argument_type)(void* ctx,
				   const xtce_array_argument_type* v);
	/* Sees each `ArrayParameterRefEntryType` element. */
	int (*array_parameter_ref_entry_type)(void* ctx,
		const xtce_array_parameter_ref_entry_type* v);
	/* Sees each `ArrayParameterType` element. */
	int (*array_parameter_type)(void* ctx,
				    const xtce_array_parameter_type* v);
	/* Sees each `AuthorSetType` element. */
	int (*author_set_type)(void* ctx, const xtce_author_set_type* v);
	/* Sees each `AutoInvertType` element. */
	int (*auto_invert_type)(void* ctx, const xtce_auto_invert_type* v);
	/* Sees each `BaseContainerType` element. */
	int (*base_container_type)(void* ctx,
				   const xtce_base_container_type* v);
	/* Sees each `BaseMetaCommandType` element. */
	int (*base_meta_command_type)(void* ctx,
				      const xtce_base_meta_command_type* v);
	/* Sees each `BinaryAlarmType` element. */
	int (*binary_alarm_type)(void* ctx, const xtce_binary_alarm_type* v);
	/* Sees each `BinaryArgumentType` element. */
	int (*binary_argument_type)(void* ctx,
				    const xtce_binary_argument_type* v);
	/* Sees each `BinaryContextAlarmListType` element. */
	int (*binary_context_alarm_list_type)(void* ctx,
		const xtce_binary_context_alarm_list_type* v);
	/* Sees each `BinaryContextAlarmType` element. */
	int (*binary_context_alarm_type)(void* ctx,
		const xtce_binary_context_alarm_type* v);
	/* Sees each `BinaryDataEncodingType` element. */
	int (*binary_data_encoding_type)(void* ctx,
		const xtce_binary_data_encoding_type* v);
	/* Sees each `BinaryParameterType` element. */
	int (*binary_parameter_type)(void* ctx,
				     const xtce_binary_parameter_type* v);
	/* Sees each `BlockMetaCommandType` element. */
	int (*block_meta_command_type)(void* ctx,
				       const xtce_block_meta_command_type* v);
	/* Sees each `BooleanAlarmType` element. */
	int (*boolean_alarm_type)(void* ctx, const xtce_boolean_alarm_type* v);
	/* Sees each `BooleanArgumentType` element. */
	int (*boolean_argument_type)(void* ctx,
				     const xtce_boolean_argument_type* v);
	/* Sees each `BooleanContextAlarmListType` element. */
	int (*boolean_context_alarm_list_type)(void* ctx,
		const xtce_boolean_context_alarm_list_type* v);
	/* Sees each `BooleanContextAlarmType` element. */
	int (*boolean_context_alarm_type)(void* ctx,
		const xtce_boolean_context_alarm_type* v);
	/* Sees each `BooleanExpressionType` element. */
	int (*boolean_expression_type)(void* ctx,
				       const xtce_boolean_expression_type* v);
	/* Sees each `BooleanParameterType` element. */
	int (*boolean_parameter_type)(void* ctx,
				      const xtce_boolean_parameter_type* v);
	/* Sees each `CRCType` element. */
	int (*crc_type)(void* ctx, const xtce_crc_type* v);
	/* Sees each `CalibratorType` element. */
	int (*calibrator_type)(void* ctx, const xtce_calibrator_type* v);
	/* Sees each `ChangeAlarmRangesType` element. */
	int (*change_alarm_ranges_type)(void* ctx,
					const xtce_change_alarm_ranges_type* v);
	/* Sees each `ChangeValueType` element. */
	int (*change_value_type)(void* ctx, const xtce_change_value_type* v);
	/* Sees each `CheckWindowAlgorithmsType` element. */
	int (*check_window_algorithms_type)(void* ctx,
		const xtce_check_window_algorithms_type* v);
	/* Sees each `CheckWindowType` element. */
	int (*check_window_type)(void* ctx, const xtce_check_window_type* v);
	/* Sees each `ChecksumType` element. */
	int (*checksum_type)(void* ctx, const xtce_checksum_type* v);
	/* Sees each `CommandContainerEntryListType` element. */
	int (*command_container_entry_list_type)(void* ctx,
		const xtce_command_container_entry_list_type* v);
	/* Sees each `CommandContainerSetType` element. */
	int (*command_container_set_type)(void* ctx,
		const xtce_command_container_set_type* v);
	/* Sees each `CommandContainerType` element. */
	int (*command_container_type)(void* ctx,
				      const xtce_command_container_type* v);
	/* Sees each `CommandMetaDataType` element. */
	int (*command_meta_data_type)(void* ctx,
				      const xtce_command_meta_data_type* v);
	/* Sees each `ComparisonCheckType` element. */
	int (*comparison_check_type)(void* ctx,
				     const xtce_comparison_check_type* v);
	/* Sees each `ComparisonListType` element. */
	int (*comparison_list_type)(void* ctx,
				    const xtce_comparison_list_type* v);
	/* Sees each `ComparisonType` element. */
	int (*comparison_type)(void* ctx, const xtce_comparison_type* v);
	/* Sees each `CompleteVerifierType` element. */
	int (*complete_verifier_type)(void* ctx,
				      const xtce_complete_verifier_type* v);
	/* Sees each `ConstantType` element. */
	int (*constant_type)(void* ctx, const xtce_constant_type* v);
	/* Sees each `ContainerBinaryDataEncodingType` element. */
	int (*container_binary_data_encoding_type)(void* ctx,
		const xtce_container_binary_data_encoding_type* v);
	/* Sees each `ContainerRefEntryType` element. */
	int (*container_ref_entry_type)(void* ctx,
					const xtce_container_ref_entry_type* v);
	/* Sees each `ContainerRefSetType` element. */
	int (*container_ref_set_type)(void* ctx,
				      const xtce_container_ref_set_type* v);
	/* Sees each `ContainerRefType` element. */
	int (*container_ref_type)(void* ctx, const xtce_container_ref_type* v);
	/* Sees each `ContainerSegmentRefEntryType` element. */
	int (*container_segment_ref_entry_type)(void* ctx,
		const xtce_container_segment_ref_entry_type* v);
	/* Sees each `ContainerSetType` element. */
	int (*container_set_type)(void* ctx, const xtce_container_set_type* v);
	/* Sees each `ContextCalibratorListType` element. */
	int (*context_calibrator_list_type)(void* ctx,
		const xtce_context_calibrator_list_type* v);
	/* Sees each `ContextCalibratorType` element. */
	int (*context_calibrator_type)(void* ctx,
				       const xtce_context_calibrator_type* v);
	/* Sees each `ContextMatchType` element. */
	int (*context_match_type)(void* ctx, const xtce_context_match_type* v);
	/* Sees each `ContextSignificanceListType` element. */
	int (*context_significance_list_type)(void* ctx,
		const xtce_context_significance_list_type* v);
	/* Sees each `ContextSignificanceType` element. */
	int (*context_significance_type)(void* ctx,
		const xtce_context_significance_type* v);
	/* Sees each `CustomAlarmType` element. */
	int (*custom_alarm_type)(void* ctx, const xtce_custom_alarm_type* v);
	/* Sees each `CustomStreamType` element. */
	int (*custom_stream_type)(void* ctx, const xtce_custom_stream_type* v);
	/* Sees each `DimensionListType` element. */
	int (*dimension_list_type)(void* ctx,
				   const xtce_dimension_list_type* v);
	/* Sees each `DimensionType` element. */
	int (*dimension_type)(void* ctx, const xtce_dimension_type* v);
	/* Sees each `DiscreteLookupListType` element. */
	int (*discrete_lookup_list_type)(void* ctx,
		const xtce_discrete_lookup_list_type* v);
	/* Sees each `DiscreteLookupType` element. */
	int (*discrete_lookup_type)(void* ctx,
				    const xtce_discrete_lookup_type* v);
	/* Sees each `DynamicValueType` element. */
	int (*dynamic_value_type)(void* ctx, const xtce_dynamic_value_type* v);
	/* Sees each `EncodingType` element. */
	int (*encoding_type)(void* ctx, const xtce_encoding_type* v);
	/* Sees each `EntryListType` element. */
	int (*entry_list_type)(void* ctx, const xtce_entry_list_type* v);
	/* Sees each `EnumeratedArgumentType` element. */
	int (*enumerated_argument_type)(void* ctx,
					const xtce_enumerated_argument_type* v);
	/* Sees each `EnumeratedParameterType` element. */
	int (*enumerated_parameter_type)(void* ctx,
		const xtce_enumerated_parameter_type* v);
	/* Sees each `EnumerationAlarmLevelType` element. */
	int (*enumeration_alarm_level_type)(void* ctx,
		const xtce_enumeration_alarm_level_type* v);
	/* Sees each `EnumerationAlarmListType` element. */
	int (*enumeration_alarm_list_type)(void* ctx,
		const xtce_enumeration_alarm_list_type* v);
	/* Sees each `EnumerationAlarmType` element. */
	int (*enumeration_alarm_type)(void* ctx,
				      const xtce_enumeration_alarm_type* v);
	/* Sees each `EnumerationContextAlarmListType` element. */
	int (*enumeration_context_alarm_list_type)(void* ctx,
		const xtce_enumeration_context_alarm_list_type* v);
	/* Sees each `EnumerationContextAlarmType` element. */
	int (*enumeration_context_alarm_type)(void* ctx,
		const xtce_enumeration_context_alarm_type* v);
	/* Sees each `EnumerationListType` element. */
	int (*enumeration_list_type)(void* ctx,
				     const xtce_enumeration_list_type* v);
	/* Sees each `ErrorDetectCorrectType` element. */
	int (*error_detect_correct_type)(void* ctx,
		const xtce_error_detect_correct_type* v);
	/* Sees each `ExecutionVerifierType` element. */
	int (*execution_verifier_type)(void* ctx,
				       const xtce_execution_verifier_type* v);
	/* Sees each `ExternalAlgorithmSetType` element. */
	int (*external_algorithm_set_type)(void* ctx,
		const xtce_external_algorithm_set_type* v);
	/* Sees each `ExternalAlgorithmType` element. */
	int (*external_algorithm_type)(void* ctx,
				       const xtce_external_algorithm_type* v);
	/* Sees each `FailedVerifierType` element. */
	int (*failed_verifier_type)(void* ctx,
				    const xtce_failed_verifier_type* v);
	/* Sees each `FixedFrameStreamType` element. */
	int (*fixed_frame_stream_type)(void* ctx,
				       const xtce_fixed_frame_stream_type* v);
	/* Sees each `FixedFrameSyncStrategyType` element. */
	int (*fixed_frame_sync_strategy_type)(void* ctx,
		const xtce_fixed_frame_sync_strategy_type* v);
	/* Sees each `FlagType` element. */
	int (*flag_type)(void* ctx, const xtce_flag_type* v);
	/* Sees each `FloatArgumentType` element. */
	int (*float_argument_type)(void* ctx,
				   const xtce_float_argument_type* v);
	/* Sees each `FloatDataEncodingType` element. */
	int (*float_data_encoding_type)(void* ctx,
					const xtce_float_data_encoding_type* v);
	/* Sees each `FloatDataValidRangeType` element. */
	int (*float_data_valid_range_type)(void* ctx,
		const xtce_float_data_valid_range_type* v);
	/* Sees each `FloatParameterType` element. */
	int (*float_parameter_type)(void* ctx,
				    const xtce_float_parameter_type* v);
	/* Sees each `FloatRangeType` element. */
	int (*float_range_type)(void* ctx, const xtce_float_range_type* v);
	/* Sees each `HeaderType` element. */
	int (*header_type)(void* ctx, const xtce_header_type* v);
	/* Sees each `HistorySetType` element. */
	int (*history_set_type)(void* ctx, const xtce_history_set_type* v);
	/* Sees each `IndirectParameterRefEntryType` element. */
	int (*indirect_parameter_ref_entry_type)(void* ctx,
		const xtce_indirect_parameter_ref_entry_type* v);
	/* Sees each `InputAlgorithmType` element. */
	int (*input_algorithm_type)(void* ctx,
				    const xtce_input_algorithm_type* v);
	/* Sees each `InputOutputAlgorithmType` element. */
	int (*input_output_algorithm_type)(void* ctx,
		const xtce_input_output_algorithm_type* v);
	/* Sees each `InputOutputTriggerAlgorithmType` element. */
	int (*input_output_trigger_algorithm_type)(void* ctx,
		const xtce_input_output_trigger_algorithm_type* v);
	/* Sees each `InputParameterInstanceRefType` element. */
	int (*input_parameter_instance_ref_type)(void* ctx,
		const xtce_input_parameter_instance_ref_type* v);
	/* Sees each `InputSetType` element. */
	int (*input_set_type)(void* ctx, const xtce_input_set_type* v);
	/* Sees each `IntegerArgumentType` element. */
	int (*integer_argument_type)(void* ctx,
				     const xtce_integer_argument_type* v);
	/* Sees each `IntegerDataEncodingType` element. */
	int (*integer_data_encoding_type)(void* ctx,
		const xtce_integer_data_encoding_type* v);
	/* Sees each `IntegerDataValidRangeType` element. */
	int (*integer_data_valid_range_type)(void* ctx,
		const xtce_integer_data_valid_range_type* v);
	/* Sees each `IntegerParameterType` element. */
	int (*integer_parameter_type)(void* ctx,
				      const xtce_integer_parameter_type* v);
	/* Sees each `IntegerRangeType` element. */
	int (*integer_range_type)(void* ctx, const xtce_integer_range_type* v);
	/* Sees each `IntegerValueType` element. */
	int (*integer_value_type)(void* ctx, const xtce_integer_value_type* v);
	/* Sees each `InterlockType` element. */
	int (*interlock_type)(void* ctx, const xtce_interlock_type* v);
	/* Sees each `LeadingSizeType` element. */
	int (*leading_size_type)(void* ctx, const xtce_leading_size_type* v);
	/* Sees each `LinearAdjustmentType` element. */
	int (*linear_adjustment_type)(void* ctx,
				      const xtce_linear_adjustment_type* v);
	/* Sees each `LocationInContainerInBitsType` element. */
	int (*location_in_container_in_bits_type)(void* ctx,
		const xtce_location_in_container_in_bits_type* v);
	/* Sees each `MatchCriteriaType` element. */
	int (*match_criteria_type)(void* ctx,
				   const xtce_match_criteria_type* v);
	/* Sees each `MathAlgorithmType` element. */
	int (*math_algorithm_type)(void* ctx,
				   const xtce_math_algorithm_type* v);
	/* Sees each `MathOperationCalibratorType` element. */
	int (*math_operation_calibrator_type)(void* ctx,
		const xtce_math_operation_calibrator_type* v);
	/* Sees each `MemberListType` element. */
	int (*member_list_type)(void* ctx, const xtce_member_list_type* v);
	/* Sees each `MemberType` element. */
	int (*member_type)(void* ctx, const xtce_member_type* v);
	/* Sees each `MessageRefSetType` element. */
	int (*message_ref_set_type)(void* ctx,
				    const xtce_message_ref_set_type* v);
	/* Sees each `MessageRefType` element. */
	int (*message_ref_type)(void* ctx, const xtce_message_ref_type* v);
	/* Sees each `MessageSetType` element. */
	int (*message_set_type)(void* ctx, const xtce_message_set_type* v);
	/* Sees each `MessageType` element. */
	int (*message_type)(void* ctx, const xtce_message_type* v);
	/* Sees each `MetaCommandSetType` element. */
	int (*meta_command_set_type)(void* ctx,
				     const xtce_meta_command_set_type* v);
	/* Sees each `MetaCommandStepListType` element. */
	int (*meta_command_step_list_type)(void* ctx,
		const xtce_meta_command_step_list_type* v);
	/* Sees each `MetaCommandStepType` element. */
	int (*meta_command_step_type)(void* ctx,
				      const xtce_meta_command_step_type* v);
	/* Sees each `MetaCommandType` element. */
	int (*meta_command_type)(void* ctx, const xtce_meta_command_type* v);
	/* Sees each `MultiRangeType` element. */
	int (*multi_range_type)(void* ctx, const xtce_multi_range_type* v);
	/* Sees each `NoteSetType` element. */
	int (*note_set_type)(void* ctx, const xtce_note_set_type* v);
	/* Sees each `NumberFormatType` element. */
	int (*number_format_type)(void* ctx, const xtce_number_format_type* v);
	/* Sees each `NumericAlarmType` element. */
	int (*numeric_alarm_type)(void* ctx, const xtce_numeric_alarm_type* v);
	/* Sees each `NumericContextAlarmListType` element. */
	int (*numeric_context_alarm_list_type)(void* ctx,
		const xtce_numeric_context_alarm_list_type* v);
	/* Sees each `NumericContextAlarmType` element. */
	int (*numeric_context_alarm_type)(void* ctx,
		const xtce_numeric_context_alarm_type* v);
	/* Sees each `ORedConditionsType` element. */
	int (*o_red_conditions_type)(void* ctx,
				     const xtce_o_red_conditions_type* v);
	/* Sees each `OnContainerUpdateTriggerType` element. */
	int (*on_container_update_trigger_type)(void* ctx,
		const xtce_on_container_update_trigger_type* v);
	/* Sees each `OnParameterUpdateTriggerType` element. */
	int (*on_parameter_update_trigger_type)(void* ctx,
		const xtce_on_parameter_update_trigger_type* v);
	/* Sees each `OnPeriodicRateTriggerType` element. */
	int (*on_periodic_rate_trigger_type)(void* ctx,
		const xtce_on_periodic_rate_trigger_type* v);
	/* Sees each `OutputParameterRefType` element. */
	int (*output_parameter_ref_type)(void* ctx,
		const xtce_output_parameter_ref_type* v);
	/* Sees each `OutputSetType` element. */
	int (*output_set_type)(void* ctx, const xtce_output_set_type* v);
	/* Sees each `ParameterInstanceRefType` element. */
	int (*parameter_instance_ref_type)(void* ctx,
		const xtce_parameter_instance_ref_type* v);
	/* Sees each `ParameterPropertiesType` element. */
	int (*parameter_properties_type)(void* ctx,
		const xtce_parameter_properties_type* v);
	/* Sees each `ParameterRefEntryType` element. */
	int (*parameter_ref_entry_type)(void* ctx,
					const xtce_parameter_ref_entry_type* v);
	/* Sees each `ParameterRefType` element. */
	int (*parameter_ref_type)(void* ctx, const xtce_parameter_ref_type* v);
	/* Sees each `ParameterSegmentRefEntryType` element. */
	int (*parameter_segment_ref_entry_type)(void* ctx,
		const xtce_parameter_segment_ref_entry_type* v);
	/* Sees each `ParameterSetType` element. */
	int (*parameter_set_type)(void* ctx, const xtce_parameter_set_type* v);
	/* Sees each `ParameterToSetListType` element. */
	int (*parameter_to_set_list_type)(void* ctx,
		const xtce_parameter_to_set_list_type* v);
	/* Sees each `ParameterToSetType` element. */
	int (*parameter_to_set_type)(void* ctx,
				     const xtce_parameter_to_set_type* v);
	/* Sees each `ParameterToSuspendAlarmsOnType` element. */
	int (*parameter_to_suspend_alarms_on_type)(void* ctx,
		const xtce_parameter_to_suspend_alarms_on_type* v);
	/* Sees each `ParameterType` element. */
	int (*parameter_type)(void* ctx, const xtce_parameter_type* v);
	/* Sees each `ParameterTypeSetType` element. */
	int (*parameter_type_set_type)(void* ctx,
				       const xtce_parameter_type_set_type* v);
	/* Sees each `ParameterValueChangeType` element. */
	int (*parameter_value_change_type)(void* ctx,
		const xtce_parameter_value_change_type* v);
	/* Sees each `ParametersToSuspendAlarmsOnSetType` element. */
	int (*parameters_to_suspend_alarms_on_set_type)(void* ctx,
		const xtce_parameters_to_suspend_alarms_on_set_type* v);
	/* Sees each `ParityType` element. */
	int (*parity_type)(void* ctx, const xtce_parity_type* v);
	/* Sees each `PercentCompleteType` element. */
	int (*percent_complete_type)(void* ctx,
				     const xtce_percent_complete_type* v);
	/* Sees each `PhysicalAddressSetType` element. */
	int (*physical_address_set_type)(void* ctx,
		const xtce_physical_address_set_type* v);
	/* Sees each `PhysicalAddressType` element. */
	int (*physical_address_type)(void* ctx,
				     const xtce_physical_address_type* v);
	/* Sees each `PolynomialCalibratorType` element. */
	int (*polynomial_calibrator_type)(void* ctx,
		const xtce_polynomial_calibrator_type* v);
	/* Sees each `QueuedVerifierType` element. */
	int (*queued_verifier_type)(void* ctx,
				    const xtce_queued_verifier_type* v);
	/* Sees each `RateInStreamSetType` element. */
	int (*rate_in_stream_set_type)(void* ctx,
				       const xtce_rate_in_stream_set_type* v);
	/* Sees each `RateInStreamType` element. */
	int (*rate_in_stream_type)(void* ctx,
				   const xtce_rate_in_stream_type* v);
	/* Sees each `RateInStreamWithStreamNameType` element. */
	int (*rate_in_stream_with_stream_name_type)(void* ctx,
		const xtce_rate_in_stream_with_stream_name_type* v);
	/* Sees each `ReceivedVerifierType` element. */
	int (*received_verifier_type)(void* ctx,
				      const xtce_received_verifier_type* v);
	/* Sees each `ReferenceTimeType` element. */
	int (*reference_time_type)(void* ctx,
				   const xtce_reference_time_type* v);
	/* Sees each `RelativeTimeArgumentType` element. */
	int (*relative_time_argument_type)(void* ctx,
		const xtce_relative_time_argument_type* v);
	/* Sees each `RelativeTimeParameterType` element. */
	int (*relative_time_parameter_type)(void* ctx,
		const xtce_relative_time_parameter_type* v);
	/* Sees each `RepeatType` element. */
	int (*repeat_type)(void* ctx, const xtce_repeat_type* v);
	/* Sees each `RestrictionCriteriaType` element. */
	int (*restriction_criteria_type)(void* ctx,
		const xtce_restriction_criteria_type* v);
	/* Sees each `SentFromRangeVerifierType` element. */
	int (*sent_from_range_verifier_type)(void* ctx,
		const xtce_sent_from_range_verifier_type* v);
	/* Sees each `SequenceContainerType` element. */
	int (*sequence_container_type)(void* ctx,
				       const xtce_sequence_container_type* v);
	/* Sees each `ServiceRefType` element. */
	int (*service_ref_type)(void* ctx, const xtce_service_ref_type* v);
	/* Sees each `ServiceSetType` element. */
	int (*service_set_type)(void* ctx, const xtce_service_set_type* v);
	/* Sees each `ServiceType` element. */
	int (*service_type)(void* ctx, const xtce_service_type* v);
	/* Sees each `SignificanceType` element. */
	int (*significance_type)(void* ctx, const xtce_significance_type* v);
	/* Sees each `SizeInBitsFixedType` element. */
	int (*size_in_bits_fixed_type)(void* ctx,
				       const xtce_size_in_bits_fixed_type* v);
	/* Sees each `SizeInBitsType` element. */
	int (*size_in_bits_type)(void* ctx, const xtce_size_in_bits_type* v);
	/* Sees each `SpaceSystemType` element. */
	int (*space_system_type)(void* ctx, const xtce_space_system_type* v);
	/* Sees each `SplineCalibratorType` element. */
	int (*spline_calibrator_type)(void* ctx,
				      const xtce_spline_calibrator_type* v);
	/* Sees each `SplinePointType` element. */
	int (*spline_point_type)(void* ctx, const xtce_spline_point_type* v);
	/* Sees each `StreamRefType` element. */
	int (*stream_ref_type)(void* ctx, const xtce_stream_ref_type* v);
	/* Sees each `StreamSegmentEntryType` element. */
	int (*stream_segment_entry_type)(void* ctx,
		const xtce_stream_segment_entry_type* v);
	/* Sees each `StreamSetType` element. */
	int (*stream_set_type)(void* ctx, const xtce_stream_set_type* v);
	/* Sees each `StringAlarmLevelType` element. */
	int (*string_alarm_level_type)(void* ctx,
				       const xtce_string_alarm_level_type* v);
	/* Sees each `StringAlarmListType` element. */
	int (*string_alarm_list_type)(void* ctx,
				      const xtce_string_alarm_list_type* v);
	/* Sees each `StringAlarmType` element. */
	int (*string_alarm_type)(void* ctx, const xtce_string_alarm_type* v);
	/* Sees each `StringArgumentType` element. */
	int (*string_argument_type)(void* ctx,
				    const xtce_string_argument_type* v);
	/* Sees each `StringContextAlarmListType` element. */
	int (*string_context_alarm_list_type)(void* ctx,
		const xtce_string_context_alarm_list_type* v);
	/* Sees each `StringContextAlarmType` element. */
	int (*string_context_alarm_type)(void* ctx,
		const xtce_string_context_alarm_type* v);
	/* Sees each `StringDataEncodingType` element. */
	int (*string_data_encoding_type)(void* ctx,
		const xtce_string_data_encoding_type* v);
	/* Sees each `StringParameterType` element. */
	int (*string_parameter_type)(void* ctx,
				     const xtce_string_parameter_type* v);
	/* Sees each `SyncPatternType` element. */
	int (*sync_pattern_type)(void* ctx, const xtce_sync_pattern_type* v);
	/* Sees each `TelemetryMetaDataType` element. */
	int (*telemetry_meta_data_type)(void* ctx,
					const xtce_telemetry_meta_data_type* v);
	/* Sees each `TermType` element. */
	int (*term_type)(void* ctx, const xtce_term_type* v);
	/* Sees each `TimeAlarmRangesType` element. */
	int (*time_alarm_ranges_type)(void* ctx,
				      const xtce_time_alarm_ranges_type* v);
	/* Sees each `TimeAlarmType` element. */
	int (*time_alarm_type)(void* ctx, const xtce_time_alarm_type* v);
	/* Sees each `TimeAssociationType` element. */
	int (*time_association_type)(void* ctx,
				     const xtce_time_association_type* v);
	/* Sees each `TimeContextAlarmListType` element. */
	int (*time_context_alarm_list_type)(void* ctx,
		const xtce_time_context_alarm_list_type* v);
	/* Sees each `TimeContextAlarmType` element. */
	int (*time_context_alarm_type)(void* ctx,
				       const xtce_time_context_alarm_type* v);
	/* Sees each `ToStringType` element. */
	int (*to_string_type)(void* ctx, const xtce_to_string_type* v);
	/* Sees each `TransferredToRangeVerifierType` element. */
	int (*transferred_to_range_verifier_type)(void* ctx,
		const xtce_transferred_to_range_verifier_type* v);
	/* Sees each `TransmissionConstraintListType` element. */
	int (*transmission_constraint_list_type)(void* ctx,
		const xtce_transmission_constraint_list_type* v);
	/* Sees each `TransmissionConstraintType` element. */
	int (*transmission_constraint_type)(void* ctx,
		const xtce_transmission_constraint_type* v);
	/* Sees each `TriggerSetType` element. */
	int (*trigger_set_type)(void* ctx, const xtce_trigger_set_type* v);
	/* Sees each `TriggeredMathOperationType` element. */
	int (*triggered_math_operation_type)(void* ctx,
		const xtce_triggered_math_operation_type* v);
	/* Sees each `UnitSetType` element. */
	int (*unit_set_type)(void* ctx, const xtce_unit_set_type* v);
	/* Sees each `UnitType` element. */
	int (*unit_type)(void* ctx, const xtce_unit_type* v);
	/* Sees each `ValidFloatRangeSetType` element. */
	int (*valid_float_range_set_type)(void* ctx,
		const xtce_valid_float_range_set_type* v);
	/* Sees each `ValidIntegerRangeSetType` element. */
	int (*valid_integer_range_set_type)(void* ctx,
		const xtce_valid_integer_range_set_type* v);
	/* Sees each `ValueEnumerationType` element. */
	int (*value_enumeration_type)(void* ctx,
				      const xtce_value_enumeration_type* v);
	/* Sees each `VariableFrameStreamType` element. */
	int (*variable_frame_stream_type)(void* ctx,
		const xtce_variable_frame_stream_type* v);
	/* Sees each `VariableFrameSyncStrategyType` element. */
	int (*variable_frame_sync_strategy_type)(void* ctx,
		const xtce_variable_frame_sync_strategy_type* v);
	/* Sees each `VariableStringType` element. */
	int (*variable_string_type)(void* ctx,
				    const xtce_variable_string_type* v);
	/* Sees each `VerifierSetType` element. */
	int (*verifier_set_type)(void* ctx, const xtce_verifier_set_type* v);
	/* Sees each `XORType` element. */
	int (*xor_type)(void* ctx, const xtce_xor_type* v);
} xtce_observer;
/* @generated-end: the XTCE tree */

/* --- reading and writing XTCE ------------------------------------------ */

/* An XTCE document is read in one of two ways, both by the Rust library
 * tcsxtce-parse, whose messages these are:
 *
 * - into a tree of the structs above (xtce_read, xtce_read_file): its root
 *   is the xtce_space_system_type of the document's root SpaceSystem;
 * - by typed callbacks, one for each element type, in an xtce_observer
 *   (xtce_observe, or xtce_read with an observer): each is called with
 *   the struct of each element of its type as the element is made,
 *   children before their parents, and may stop reading.
 *
 * A tree that the library makes is the library's, freed with
 * xtce_tree_free, which frees every struct and string it holds.  A
 * program may change it, but what it puts in it must be the library's
 * too: a string from xtce_string_new, or a part of another tree it
 * frees no longer.  A tree a program makes itself, in its own memory, may
 * be written as XML (xtce_write) and compared (xtce_tree_equal), but not
 * given to xtce_tree_free.
 *
 * Reading allocates memory: read at start-up, not in code that must not
 * allocate.
 *
 * Threads: any number of threads may read documents at once, each with
 * its own callbacks' context; a callback is called on the thread that
 * reads.  A tree is plain data, which any number of threads may read,
 * write as XML or compare at once, while none changes or frees it. */

/** Gives the version of the XTCE schema the structs were made from.
 *
 * @return  The version, such as "1.3", which the library owns. */
const char* xtce_schema_version(void);

/** Gives the XML namespace of the XTCE schema.
 *
 * @return  The namespace, which the library owns. */
const char* xtce_namespace(void);

/** Gives the name of a document's root element.
 *
 * @return  "SpaceSystem", which the library owns. */
const char* xtce_root_element(void);

/** Copies a string into memory of the library's, which a tree that
 * xtce_tree_free frees may hold.
 *
 * @param s  The string, NUL-terminated.
 * @return   The copy, which xtce_tree_free frees with the tree that holds
 *           it, or xtce_string_free frees. */
char* xtce_string_new(const char* s);

/** Frees a string that xtce_string_new made, or that a tree held.
 *
 * @param s  The string, or NULL. */
void xtce_string_free(char* s);

/** Reads an XTCE document into a tree, calling the callbacks of an
 * observer, if one is given, with each element as it is made; called as
 * (xml, len, obs, ctx, err).
 *
 * @param xml  The document, `len` bytes.
 * @param obs  The callbacks, or NULL.
 * @param ctx  What to pass to each callback.
 * @param err  Filled in on failure; may be NULL.
 * @return     The tree, to free with xtce_tree_free; NULL, after filling
 *             in *err, if the document couldn't be read or a callback
 *             stopped reading. */
xtce_space_system_type* xtce_read(xtce_bytes_ref xml,
				  const xtce_observer* obs, void* ctx,
				  xtce_parse_error* err);
#define xtce_read(xml, len, obs, ctx, err)                                \
	xtce_read(XTCE_REF0((const void*)(xml), (len)), (obs), (ctx),    \
		  (err))

/** Reads the XTCE document in a file into a tree, as xtce_read does.
 *
 * @param path  The file's name.
 * @param obs   The callbacks, or NULL.
 * @param ctx   What to pass to each callback.
 * @param err   Filled in on failure; may be NULL.
 * @return      The tree, to free with xtce_tree_free; NULL, after
 *              filling in *err, if the file or the document couldn't be
 *              read or a callback stopped reading. */
xtce_space_system_type* xtce_read_file(const char* path,
				       const xtce_observer* obs, void* ctx,
				       xtce_parse_error* err);

/** Reads an XTCE document by its callbacks alone, each element freed
 * once its parent has been seen; called as (xml, len, obs, ctx, err).
 *
 * @param xml  The document, `len` bytes.
 * @param obs  The callbacks.
 * @param ctx  What to pass to each callback.
 * @param err  Filled in on failure; may be NULL.
 * @return     XTCE_PARSE_OK; the status with which a callback stopped
 *             reading, after filling in *err; or XTCE_PARSE_FAILED, after
 *             filling in *err, if the document couldn't be read. */
int xtce_observe(xtce_bytes_ref xml, const xtce_observer* obs, void* ctx,
		 xtce_parse_error* err);
#define xtce_observe(xml, len, obs, ctx, err)                             \
	xtce_observe(XTCE_REF0((const void*)(xml), (len)), (obs), (ctx), \
		     (err))

/** Frees a tree that xtce_read or xtce_read_file made, and every struct
 * and string it holds.
 *
 * @param tree  The tree, or NULL. */
void xtce_tree_free(xtce_space_system_type* tree);

/* XML that the library wrote, which xtce_xml_free frees. */
typedef struct xtce_xml {
	/* The XML's first byte; it isn't NUL-terminated. */
	uint8_t* bytes;
	/* How many bytes there are. */
	size_t len;
} xtce_xml;

/** Writes a tree as an XTCE document.
 *
 * @param tree    The tree: one the library made, or the program's own.
 * @param indent  Whether to lay the XML out on indented lines.
 * @param err     Filled in on failure; may be NULL.
 * @return        The XML, to free with xtce_xml_free; NULL, after
 *                filling in *err, if the tree holds what it may not: a
 *                string that isn't UTF-8, a value that is no
 *                enumeration's, or a choice whose kind doesn't match its
 *                pointers. */
xtce_xml* xtce_write(const xtce_space_system_type* tree, bool indent,
		     xtce_parse_error* err);

/** Frees XML that xtce_write wrote.
 *
 * @param xml  The XML, or NULL. */
void xtce_xml_free(xtce_xml* xml);

/** Says whether two trees hold the same document.
 *
 * @param a    One tree.
 * @param b    The other.
 * @param err  Filled in on failure; may be NULL.
 * @return     1 if they do, 0 if not, or XTCE_PARSE_FAILED, after filling
 *             in *err, if either holds what it may not (see
 *             xtce_write). */
int xtce_tree_equal(const xtce_space_system_type* a,
		    const xtce_space_system_type* b, xtce_parse_error* err);


/* --- the run-time codec ------------------------------------------------ */

/* The run-time codec, which reads a mission's XTCE documents while a
 * program runs and packs and unpacks their packets with values held
 * dynamically: the Rust codec tcsxtce_parse::dynxtce, through
 * rust/tcsxtce-parse-c.  See docs/runtime-codec-design.rst.
 *
 * A function that can fail returns an xtce_dyn_result by value, as
 * Rust's Result is: its `status` is 0 (XTCE_DYN_STATUS_OK) for success,
 * or a negative XTCE_DYN_STATUS_ code, and its other members say which
 * error it was and what it carries; xtce_dyn_describe writes its
 * message.  Nothing is kept from one call to the next, so there is no
 * "last error" to ask for.  What a call makes, an object or a value,
 * goes back through its out-parameters; a function that cannot fail, such
 * as one that counts, writes text or says whether a type has a range,
 * returns its answer.  Text the codec gives is copied into a buffer the
 * caller gives, as snprintf does: the function returns the bytes the
 * whole text takes, without its NUL, and writes as much as fits, with a
 * NUL; the buffer may be NULL when its size is 0.  Names given to
 * callbacks are a pointer and a length, without a NUL.  A pointer to a
 * mission, store, scratch, monitor, deframer or storage, an array of
 * documents or datums, and an output a function writes, is never NULL
 * but where the function says it may be.
 *
 * A function the application supplies takes a void* context first; a
 * free function given with it, if not NULL, is called with the context
 * once the codec no longer needs it.
 *
 * Threads:
 * - An xtce_dyn_mission may be used from several threads at once, by
 *   every function that takes it const, once its functions are set:
 *   xtce_dyn_set_* need it alone, used by no other thread at the time,
 *   and no deframer made from it.
 * - An xtce_dyn_store, xtce_dyn_scratch, xtce_dyn_monitor,
 *   xtce_dyn_deframer or xtce_dyn_value_space may be passed to another
 *   thread, but is used by one thread at a time: give each thread its
 *   own, or lock it.
 * - Handles, datums and results are plain data, which any thread may
 *   copy; xtce_dyn_describe may be called from any thread, with a
 *   mission other threads are using.
 * - A function the application supplies, with its context, may be
 *   called from any thread that packs or unpacks with the mission, at
 *   the same time as from others; its free function from whichever
 *   thread frees the mission or what holds it last.
 * - xtce_dyn_emit gives bytes to the decoding algorithm running on the
 *   calling thread. */

/* It succeeded. */
#define XTCE_DYN_STATUS_OK 0
/* A document couldn't be read, or isn't XTCE the codec resolves. */
#define XTCE_DYN_STATUS_READ (-1)
/* A name wasn't found. */
#define XTCE_DYN_STATUS_LOOKUP (-2)
/* A packet didn't decode or encode. */
#define XTCE_DYN_STATUS_PACKET (-3)
/* A packet uses what the codec doesn't run yet. */
#define XTCE_DYN_STATUS_UNSUPPORTED (-4)
/* A value can't be given to a slot. */
#define XTCE_DYN_STATUS_SET (-5)
/* An argument is NULL, or a handle isn't the mission's. */
#define XTCE_DYN_STATUS_ARGUMENT (-6)
/* The codec failed inside; this is a bug. */
#define XTCE_DYN_STATUS_INTERNAL (-7)
/* A current value table refused the call, or its save couldn't be
 * restored. */
#define XTCE_DYN_STATUS_TABLE (-8)

/* The kind of value an xtce_dyn_datum holds: an XTCE_DYN_KIND_ constant. */
typedef int32_t xtce_dyn_kind;

/* An integer that an int64_t holds, in `i`. */
#define XTCE_DYN_KIND_INT 0
/* A wider integer, in `bytes`: two's complement, least significant byte
 * first. */
#define XTCE_DYN_KIND_BIG 1
/* A float, in `f`. */
#define XTCE_DYN_KIND_FLOAT 2
/* An enumeration's value, in `i`. */
#define XTCE_DYN_KIND_ENUM 3
/* A boolean, in `b`. */
#define XTCE_DYN_KIND_BOOL 4
/* A string of UTF-8, in `bytes`, without a NUL. */
#define XTCE_DYN_KIND_STR 5
/* Binary data, in `bytes`. */
#define XTCE_DYN_KIND_BINARY 6
/* A time in seconds, in `f`. */
#define XTCE_DYN_KIND_TIME 7

/* Whether a slot has a raw value, as xtce_dyn_store_get_raw says: an
 * XTCE_DYN_RAW_ constant. */
typedef int32_t xtce_dyn_raw_state;

/* Nothing has set the slot. */
#define XTCE_DYN_RAW_UNSET 0
/* The slot has a raw value, which was given. */
#define XTCE_DYN_RAW_VALUE 1
/* The slot holds an engineering value whose raw value only encoding works
 * out, a calibrated value's or a time's: it has none until a packet
 * holding it is unpacked into the store, or a raw value is set.  Not a
 * fault. */
#define XTCE_DYN_RAW_NOT_YET_ENCODED 2

/* What xtce_dyn_measure makes of a packet's first bytes: an
 * XTCE_DYN_MEASURED_ constant. */
typedef int32_t xtce_dyn_measured;

/* Too few bytes to tell: at least the count more are needed. */
#define XTCE_DYN_MEASURED_NEED 0
/* The packet is the count's bytes long. */
#define XTCE_DYN_MEASURED_LENGTH 1
/* The bytes can't start a packet of the container. */
#define XTCE_DYN_MEASURED_NOT 2

/* A mission, which its streams keep alive while they exist. */
typedef struct xtce_dyn_mission xtce_dyn_mission;
/* Why a mission couldn't be read: each issue and where it is, and the
 * whole message.  It is made only when reading fails, and freed with
 * xtce_dyn_read_error_free; any number of threads may read it at once. */
typedef struct xtce_dyn_read_error xtce_dyn_read_error;
/* The current value of every slot of a mission. */
typedef struct xtce_dyn_store xtce_dyn_store;
/* A packet decoded and not yet committed. */
typedef struct xtce_dyn_scratch xtce_dyn_scratch;
/* A current value table: the latest value of every slot of a mission,
 * with what recorded it and when.  Any number of threads may use it at
 * once. */
typedef struct xtce_dyn_cvt xtce_dyn_cvt;
/* The alarm state that change ranges and minimum violations count. */
typedef struct xtce_dyn_monitor xtce_dyn_monitor;
/* A stream's frame synchronizer, which keeps its mission alive. */
typedef struct xtce_dyn_deframer xtce_dyn_deframer;
/* Storage for encoding and decoding lone values of one type. */
typedef struct xtce_dyn_value_space xtce_dyn_value_space;
/* The inputs of a custom algorithm, as its function is given them: valid
 * only during the call, and read with the xtce_dyn_inputs_ and
 * xtce_dyn_input_ functions. */
typedef struct xtce_dyn_inputs xtce_dyn_inputs;

/* A SpaceSystem of a mission. */
typedef struct xtce_dyn_space {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list. */
	size_t index;
} xtce_dyn_space;

/* A container or meta-command of a mission. */
typedef struct xtce_dyn_node {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list. */
	size_t index;
} xtce_dyn_node;

/* One scalar value of a mission. */
typedef struct xtce_dyn_slot {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list. */
	size_t index;
} xtce_dyn_slot;

/* A type of a mission: one of the types its slots have. */
typedef struct xtce_dyn_type {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list. */
	size_t index;
} xtce_dyn_type;

/* The slots of a whole value: an aggregate's members, an array's
 * elements, or a scalar's one. */
typedef struct xtce_dyn_slots {
	/* The mission's number. */
	uint64_t mission;
	/* The first slot's place. */
	size_t first;
	/* How many. */
	size_t count;
} xtce_dyn_slots;

/* A value of a slot.  The bytes it gives back are the store's or the
 * storage's, valid until that next changes.  `bytes` is never NULL, but
 * empty for a value that has none: make a datum with the xtce_dyn_*_datum
 * functions, or take one the codec gave, rather than zeroing one. */
typedef struct xtce_dyn_datum {
	/* Which of the others holds the value: an XTCE_DYN_KIND_
	 * constant. */
	xtce_dyn_kind kind;
	/* An integer or enumeration's value. */
	int64_t i;
	/* A float or time. */
	double f;
	/* A boolean. */
	bool b;
	/* A wide integer's, string's or binary value's bytes. */
	const uint8_t* bytes;
	/* How many bytes. */
	size_t len;
} xtce_dyn_datum;

/* Datums the codec reads: `len` of them at `ptr`. */
typedef struct xtce_dyn_datums_ref {
	/* The first datum. */
	const xtce_dyn_datum* ptr;
	/* How many there are. */
	size_t len;
} xtce_dyn_datums_ref;

/* Datums the codec writes: `len` of them at `ptr`. */
typedef struct xtce_dyn_datums_mut {
	/* The first datum. */
	xtce_dyn_datum* ptr;
	/* How many there are. */
	size_t len;
} xtce_dyn_datums_mut;

/* What a call that can fail gives back, by value, as Rust's Result does:
 * success, or which error and the numbers it carries.  It is plain data
 * of a fixed size, which nothing needs to free and any thread may copy;
 * xtce_dyn_describe writes its message. */
typedef struct xtce_dyn_result {
	/* 0 (XTCE_DYN_STATUS_OK) for success, else a negative
	 * XTCE_DYN_STATUS_ code: the kind of failure. */
	int32_t status;
	/* Which error: an XTCE_DYN_ERROR_ code, 0 for success. */
	int32_t error;
	/* For XTCE_DYN_ERROR_PACKET and XTCE_DYN_ERROR_SET_ENCODE, what
	 * the runtime found: an XTCE_PK_ code, or XTCE_DYN_PACKET_UNSET;
	 * for XTCE_DYN_ERROR_RAW_INPUT, an XTCE_PK_ code saying why;
	 * for XTCE_DYN_ERROR_COPIES, an XTCE_DYN_COPIES_ code; for
	 * XTCE_DYN_ERROR_SET_RANGE, an XTCE_DYN_RANGE_ code; 0 for the
	 * others. */
	int32_t packet;
	/* The number the error carries, 0 if it carries none: the bytes a
	 * value needs (SET_SHORT), the scalars a type has (SET_COUNT), the
	 * document, from 0 (READ), the reason, as the mission numbers
	 * names (UNSUPPORTED), the place of a name in the codec's list
	 * (SET_KIND, NOT_FOUND, UNUSABLE), which xtce_dyn_describe names,
	 * the other slot named, as its xtce_dyn_slot's `index`
	 * (COPIES), the criterion, as the mission numbers names
	 * (REQUIRES), the input's name, numbered so (RAW_INPUT), the
	 * type's or encoding's sizeInBits (SET_RANGE), or why the field
	 * is left out, the include condition that can't be tested, or the
	 * canonical text of the value a constant parameter must have, as
	 * the mission numbers names (PACKET with XTCE_PK_EXCLUDED,
	 * XTCE_PK_UNDECODABLE or XTCE_PK_CHANGED, whose value found the
	 * scratch holds), the custom algorithm whose function failed, as
	 * the mission numbers names (PACKET with XTCE_PK_CRITERION_FAILED,
	 * XTCE_PK_ALARM_FAILED, XTCE_PK_ALARM_LEVEL or
	 * XTCE_PK_CHECKSUM_FAILED), the bits of data a CRC covers (PACKET
	 * with XTCE_PK_PART_WORD), or the place of the element assigned,
	 * counted from 0 (PACKET with XTCE_PK_SHORT_ARRAY); SIZE_MAX for
	 * none, and for the other PACKET errors. */
	size_t n;
	/* The number of the mission `at` is of, 0 for none. */
	uint64_t mission;
	/* The field or container the error is about, as the mission
	 * numbers them (PACKET), the node, as its xtce_dyn_node's
	 * `index` (UNSUPPORTED; SIZE_MAX for a value of a type), or the
	 * slot, as its xtce_dyn_slot's
	 * `index` (COPIES, COMPUTED, REQUIRES, RAW_INPUT, SET_HELD_TWICE,
	 * and SET_RANGE from xtce_dyn_store_set); SIZE_MAX for none. */
	size_t at;
	/* For XTCE_DYN_ERROR_REQUIRES, XTCE_DYN_ERROR_RAW_INPUT and
	 * XTCE_DYN_ERROR_SET_RANGE, what the value is: an XTCE_DYN_GOT_
	 * code; XTCE_DYN_GOT_NONE for the others. */
	int32_t got_kind;
	/* The value, for XTCE_DYN_GOT_INT and XTCE_DYN_GOT_BOOL (0 or 1);
	 * for XTCE_DYN_ERROR_PACKET with XTCE_PK_PART_WORD, the bits in
	 * each word the CRC takes its data in, with XTCE_PK_SHORT_ARRAY,
	 * the elements the array has, and with XTCE_PK_ALARM_LEVEL, the
	 * level the algorithm gave; 0 for the others. */

	int64_t got_i;
	/* The value, for XTCE_DYN_GOT_FLOAT; 0 for the others. */
	double got_f;
	/* For XTCE_DYN_ERROR_REQUIRES or XTCE_DYN_ERROR_RAW_INPUT about a
	 * value with no slot, `at` being SIZE_MAX: the node, as its
	 * xtce_dyn_node's `index`; SIZE_MAX for the others. */
	size_t node;
	/* For such a value, the number the codec gives the field holding
	 * it; 0 for the others. */
	int64_t field;
	/* For such a value, the copy holding it, of a field holding the
	 * copies of a repeated container; SIZE_MAX for the others. */
	size_t copy;
	/* For such a value, its place among the scalars of the field, or
	 * of the copy; 0 for the others. */
	size_t member;
	/* For a mission that couldn't be read, the document its first
	 * issue is in, by its place in the order given, from 0; SIZE_MAX
	 * for an issue in no one document, and for the other errors. */
	size_t document;
	/* The line of the document the first issue is on, from 1; 0 where
	 * it isn't on one. */
	size_t line;
	/* The column, from 1, counted in characters; 0 where the issue
	 * isn't on a line, or where only its line is known. */
	size_t column;
	/* For a mission that couldn't be read, the number of issues its
	 * xtce_dyn_read_error holds; 0 for the others. */
	size_t issues;
	/* Room for what a later version adds; 0. */
	uint64_t reserved[4];
} xtce_dyn_result;

/* What an xtce_dyn_result's value is: its `got_kind`. */
/* No value. */
#define XTCE_DYN_GOT_NONE 0
/* An integer or enumeration's value, in `got_i`. */
#define XTCE_DYN_GOT_INT 1
/* A float's or time's value, in `got_f`. */
#define XTCE_DYN_GOT_FLOAT 2
/* A boolean's value, in `got_i`. */
#define XTCE_DYN_GOT_BOOL 3
/* A string or binary value, which xtce_dyn_describe_in reads from the
 * store or scratch. */
#define XTCE_DYN_GOT_TEXT 4

/* Which error an xtce_dyn_result is: its `error`. */
/* Success. */
#define XTCE_DYN_ERROR_NONE 0
/* An argument that may not be NULL is. */
#define XTCE_DYN_ERROR_NULL 1
/* A handle isn't the mission's. */
#define XTCE_DYN_ERROR_FOREIGN 2
/* A path is NULL or not UTF-8. */
#define XTCE_DYN_ERROR_BAD_PATH 3
/* A name is NULL or not UTF-8. */
#define XTCE_DYN_ERROR_BAD_NAME 4
/* Text that must be UTF-8 isn't. */
#define XTCE_DYN_ERROR_NOT_UTF8 5
/* A --resolve-open value isn't known. */
#define XTCE_DYN_ERROR_RESOLVE 6
/* Document `n` can't be read, or isn't XTCE the codec resolves. */
#define XTCE_DYN_ERROR_READ 7
/* The mission uses what the codec doesn't support. */
#define XTCE_DYN_ERROR_MODEL_UNSUPPORTED 8
/* The documents define something in terms of itself. */
#define XTCE_DYN_ERROR_CYCLE 9
/* Nothing of the kind `n` names was found. */
#define XTCE_DYN_ERROR_NOT_FOUND 10
/* What was found, of the kind `n` names, can't be used so. */
#define XTCE_DYN_ERROR_UNUSABLE 11
/* No algorithm is at the place asked for. */
#define XTCE_DYN_ERROR_NO_ALGORITHM 12
/* The mission's streams must be freed before its algorithms are set. */
#define XTCE_DYN_ERROR_STREAMS_ALIVE 13
/* Storage made for another type. */
#define XTCE_DYN_ERROR_OTHER_TYPE 14
/* No scalar of the type is at the place asked for. */
#define XTCE_DYN_ERROR_NO_SCALAR 15
/* Room for another number of scalars than the type has. */
#define XTCE_DYN_ERROR_SCALARS 16
/* An integer too wide for any type. */
#define XTCE_DYN_ERROR_TOO_WIDE 17
/* A packet larger than the store has room for. */
#define XTCE_DYN_ERROR_NO_ROOM 18
/* A wide integer larger than the store has room for. */
#define XTCE_DYN_ERROR_NO_ROOM_WIDE 19
/* The codec panicked: a bug. */
#define XTCE_DYN_ERROR_PANIC 20
/* The value is of another kind than the slot's, which `n` names. */
#define XTCE_DYN_ERROR_SET_KIND 21
/* The value is out of range, or has characters its type doesn't allow. */
#define XTCE_DYN_ERROR_SET_OUT_OF_RANGE 22
/* A slot or store of another mission. */
#define XTCE_DYN_ERROR_SET_FOREIGN 23
/* A value of a type was given another number of scalars than its `n`. */
#define XTCE_DYN_ERROR_SET_COUNT 24
/* The value needs `n` bytes, more than were given. */
#define XTCE_DYN_ERROR_SET_SHORT 25
/* The runtime couldn't encode the value, for `packet`. */
#define XTCE_DYN_ERROR_SET_ENCODE 26
/* A packet didn't decode or encode, for `packet`, at field `at`. */
#define XTCE_DYN_ERROR_PACKET 27
/* Node `at` uses what the codec doesn't run yet, or a value would
 * allocate in a mission read without dynamic allocations; `n` numbers the
 * reason, which xtce_dyn_describe gives. */
#define XTCE_DYN_ERROR_UNSUPPORTED 28
/* A handle, scratch or store of another mission was given to packing or
 * unpacking. */
#define XTCE_DYN_ERROR_RUN_FOREIGN 29
/* The copies or elements of an entry with slots of its own were set so
 * that they can't be packed: `packet` is an XTCE_DYN_COPIES_ code, `at`
 * the slot it is about and `n` the other slot it names. */
#define XTCE_DYN_ERROR_COPIES 30
/* The program set a value the packet works out from another's size or
 * count, slot `at`, to something else. */
#define XTCE_DYN_ERROR_COMPUTED 31
/* A value doesn't meet criterion `n` that its container requires: the
 * value in slot `at`, or for one with no slot, `at` being SIZE_MAX, the
 * one `node`, `field`, `copy` and `member` give; `got_kind` and `got_i`
 * or `got_f` give its value. */
#define XTCE_DYN_ERROR_REQUIRES 32
/* A flag given to xtce_dyn_mission_read_opts isn't one it knows. */
#define XTCE_DYN_ERROR_FLAGS 33
/* The documents have an issue in them: a reference that names nothing, a
 * type that doesn't fit, a contradiction or a bad value. */
#define XTCE_DYN_ERROR_MODEL_INVALID 34
/* An error of a kind this interface doesn't know, or a verifier's stage, a
 * window's origin, a comparison's operator, a significance's level, a stage
 * of verification or an item of a derivation that it has no code for, from
 * a newer codec library than the interface was built for. */
#define XTCE_DYN_ERROR_UNKNOWN 35
/* The leap-seconds.list given to xtce_dyn_mission_read_leap isn't usable:
 * not in the published form, or its hash doesn't match. */
#define XTCE_DYN_ERROR_LEAP 36
/* A --match-implementation value given to xtce_dyn_mission_read_match
 * isn't known, or names a departure the --resolve-open value names too. */
#define XTCE_DYN_ERROR_MATCH 37
/* An xtce_dyn_input whose `depth` is more than XTCE_DYN_INPUT_DEPTH. */
#define XTCE_DYN_ERROR_INPUT_DEPTH 38
/* No verifier of the meta-command is at the place asked for. */
#define XTCE_DYN_ERROR_NO_VERIFIER 39
/* No significance of the meta-command is at the place asked for. */
#define XTCE_DYN_ERROR_NO_SIGNIFICANCE 40
/* No argument restriction of the verifier or transmission constraint is at
 * the place asked for. */
#define XTCE_DYN_ERROR_NO_RESTRICTION 41
/* No node of the condition is at the place asked for, or the significance
 * has no context, and so no condition. */
#define XTCE_DYN_ERROR_NO_CONDITION 42
/* An XTCE_DYN_TEXT_ code that isn't one of the texts of what was asked
 * about: a verifier, a significance, a condition's node, a transmission
 * constraint, an Interlock, a parameter to set, an item of its derivation,
 * an alarm suspension, a Unit, a SpaceSystem, an AncillaryData, an
 * algorithm, a container's check or an included container's argument
 * assignment. */
#define XTCE_DYN_ERROR_NO_TEXT 43
/* No transmission constraint of the meta-command is at the place asked
 * for. */
#define XTCE_DYN_ERROR_NO_CONSTRAINT 44
/* The meta-command has no Interlock, of its own or from a base. */
#define XTCE_DYN_ERROR_NO_INTERLOCK 45
/* No parameter to set of the meta-command is at the place asked for. */
#define XTCE_DYN_ERROR_NO_PARAMETER_TO_SET 46
/* No item of the parameter to set's derivation is at the place asked for,
 * or it is set to a NewValue, and so has no derivation. */
#define XTCE_DYN_ERROR_NO_POSTFIX 47
/* No alarm suspension of the meta-command is at the place asked for. */
#define XTCE_DYN_ERROR_NO_SUSPENSION 48
/* No step of the BlockMetaCommand is at the place asked for. */
#define XTCE_DYN_ERROR_NO_STEP 49
/* No argument value of the block's step is at the place asked for. */
#define XTCE_DYN_ERROR_NO_STEP_ARGUMENT 50
/* No input of the custom algorithm is at the place asked for: past its
 * last input, a condition's node that isn't an algorithm, a verifier's
 * window of times, or an XTCE_DYN_CHECK_ code that isn't known. */
#define XTCE_DYN_ERROR_NO_ALGORITHM_INPUT 51
/* No issue of the xtce_dyn_read_error is at the place asked for. */
#define XTCE_DYN_ERROR_NO_ISSUE 52
/* An integer is outside the values its slot holds: `packet`, an
 * XTCE_DYN_RANGE_ code, says what limits it, and `n` its sizeInBits.
 * `got_i` is the value, `got_kind` being XTCE_DYN_GOT_INT, or
 * XTCE_DYN_GOT_NONE for one an int64_t doesn't hold; from
 * xtce_dyn_store_set, `at` is the slot. */
#define XTCE_DYN_ERROR_SET_RANGE 53
/* A custom algorithm's input reads the engineering value of a value
 * set raw, and no engineering value of its type gives that raw value:
 * the value in slot `at`, or for one with no slot, `at` being
 * SIZE_MAX, the one `node`, `field`, `copy` and `member` give;
 * `got_kind` and `got_i` or `got_f` give the raw value, `n` the
 * input's name, as the mission numbers names, and `packet`, an
 * XTCE_PK_ code, why. */
#define XTCE_DYN_ERROR_RAW_INPUT 54
/* What was asked about has no duration of the kind asked for: a
 * verifier's window given by algorithms, or with no timeToStartChecking,
 * a transmission constraint with no timeOut, or an XTCE_DYN_CHECK_ code
 * that isn't known. */
#define XTCE_DYN_ERROR_NO_DURATION 55
/* The type has no ToString, and so no NumberFormat to show a value with,
 * or the value given isn't an integer or a float. */
#define XTCE_DYN_ERROR_NO_FORMAT 56
/* The value can't be shown as text as its type's NumberFormat asks:
 * `packet`, an XTCE_PK_ code, says why (XTCE_PK_UNFORMATTABLE,
 * XTCE_PK_OUT_OF_RANGE or XTCE_PK_NO_SPACE), and for
 * XTCE_PK_UNFORMATTABLE `n` numbers the reason, which xtce_dyn_describe
 * gives. */
#define XTCE_DYN_ERROR_FORMAT 57

/* A value a BlockMetaCommand's step gives can't be given to its
 * argument: `at` is the block, as its xtce_dyn_block's `index`, `n` the
 * step and `member` the value's place among those the step gives, each
 * from 0, as xtce_dyn_block_step_argument numbers them. */
#define XTCE_DYN_ERROR_BLOCK_STEP_VALUE 58

/* A value in slot `at` that criterion `n` of a telemetry container's
 * RestrictionCriteria fixes isn't set, which --resolve-open
 * restriction-encode:must-give and restriction-encode:reject refuse
 * (incomplete 7). */
#define XTCE_DYN_ERROR_NOT_GIVEN 59

/* The program set the field of an error check in slot `at`, which
 * --resolve-open check-encode:reject refuses (undefined 93). */
#define XTCE_DYN_ERROR_CHECK_GIVEN 60

/* An --allow-behaviour value given to xtce_dyn_mission_read_allow isn't a
 * kind of behaviour, or has an empty item or white space other than one
 * space after a comma. */
#define XTCE_DYN_ERROR_ALLOW 61
/* No Unit of the slot's type is at the place asked for. */
#define XTCE_DYN_ERROR_NO_UNIT 62
/* The top of a mission, which is no SpaceSystem of the documents, was
 * asked what a SpaceSystem says of itself. */
#define XTCE_DYN_ERROR_TOP 63
/* No AncillaryData of the item is at the place asked for. */
#define XTCE_DYN_ERROR_NO_ANCILLARY 64
/* The item asked for a parameter's ParameterProperties isn't a
 * parameter. */
#define XTCE_DYN_ERROR_NOT_PARAMETER 65
/* The item asked for an algorithm's information isn't an algorithm. */
#define XTCE_DYN_ERROR_NOT_ALGORITHM 66
/* The slot asked for an integer type's sizeInBits isn't of an integer
 * type. */
#define XTCE_DYN_ERROR_NOT_INTEGER 67
/* The slot asked for a string type's characterWidth isn't of a string
 * type. */
#define XTCE_DYN_ERROR_NOT_STRING 68
/* A kind of item that isn't one of the XTCE_DYN_ITEM_ codes. */
#define XTCE_DYN_ERROR_ITEM_KIND 69
/* No check of the container's ErrorDetectCorrect is at the place asked
 * for. */
#define XTCE_DYN_ERROR_NO_CHECK 70
/* No value that an ArgumentAssignment of the meta-command's included
 * containers assigns is at the place asked for. */
#define XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT 71
/* The packet committed holds more than one value of the parameter of
 * slot `at`, and under --resolve-open instance-zero:reject which of
 * them the store keeps is refused (contradictory 28); the store is left
 * as it was. */
#define XTCE_DYN_ERROR_SET_HELD_TWICE 72
/* The scratch holds no packet decoded whole, so there is nothing to
 * commit. */
#define XTCE_DYN_ERROR_CVT_NO_PACKET 73
/* A setter may not give a value of the origin `n`, an XTCE_DYN_ORIGIN_
 * code, to the slot `at`. */
#define XTCE_DYN_ERROR_CVT_ORIGIN 74
/* The slot `at` is of a parameter marked readOnly, which only its data
 * source may set. */
#define XTCE_DYN_ERROR_CVT_READ_ONLY 75
/* The packet of the node `node` holds the parameter of the slot `at` more
 * than once under --resolve-open instance-zero:reject, which refuses it
 * (`n` is 0), or one a condition reads from the table in an entry of its
 * own, whose recording is not yet supported (`n` is 1). */
#define XTCE_DYN_ERROR_CVT_HELD_TWICE 76
/* The table keeps fewer than `n` values of the slot `at` before its
 * latest. */
#define XTCE_DYN_ERROR_CVT_NOT_KEPT 77
/* The buffer given for a save is shorter than the `n` bytes it takes. */
#define XTCE_DYN_ERROR_CVT_TOO_SMALL 78
/* The save is of version `n` of the format; this library reads version
 * `got_i`. */
#define XTCE_DYN_ERROR_CVT_VERSION 79
/* The save is of a table of another mission: its digest isn't the
 * mission's.  The `why` of xtce_dyn_cvt_restored names both digests. */
#define XTCE_DYN_ERROR_CVT_DIGEST 80
/* The bytes aren't a save: at byte `n`, what `packet`, an XTCE_DYN_SAVE_
 * code, says. */
#define XTCE_DYN_ERROR_CVT_FORMAT 81
/* A thread panicked while it was writing to the table, which can't be
 * used again. */
#define XTCE_DYN_ERROR_CVT_POISONED 82
/* The buffer given for an entry's bytes is shorter than the `n` bytes its
 * value and raw value take. */
#define XTCE_DYN_ERROR_CVT_ENTRY_ROOM 83
/* The save is of a table of the mission read with other --resolve-open
 * readings: `n` is the place of the first point whose reading differs,
 * from 0, in the list of points --resolve-open takes, which is
 * alphabetical.  The `why` of xtce_dyn_cvt_restored names the point and
 * both readings. */
#define XTCE_DYN_ERROR_CVT_READINGS 84
/* Two rooms given to xtce_dyn_mission_read_table name the same parameter:
 * `n` is the second's place among them, from 0. */
#define XTCE_DYN_ERROR_ROOM_TWICE 85
/* A stream's InvertAlgorithm gave no answer, or one that is neither 0 nor
 * 1, which stopped the stream: `packet` is XTCE_PK_INVERT_FAILED or
 * XTCE_PK_INVERT_ANSWER, `at` which stream's (0 for the one pushed to, 1
 * for the one its input comes from, and so on), `n` the bit or level the
 * algorithm was given and `got_i` its answer, 0 for none; the push's
 * `why` names the stream and the algorithm. */
#define XTCE_DYN_ERROR_INVERT 86
/* A CustomStream's DecodingAlgorithm returned false: it can't decode the
 * bytes it was given, which stopped the stream: `packet` is
 * XTCE_PK_DECODE_FAILED and `at` which stream's (0 for the one pushed
 * to, 1 for the one its input comes from, and so on); the push's `why`
 * names the stream and the algorithm. */
#define XTCE_DYN_ERROR_DECODE 87
/* Under --resolve-open frames-given:reject, the bytes pushed to a stream
 * complete a frame whose sync pattern was found outside Lock, which
 * stopped the stream: `packet` is XTCE_PK_FRAME_OUTSIDE_LOCK, `at` which
 * stream's frame (0 for the one pushed to, 1 for the one its input comes
 * from, and so on) and `n` the bit of that stream the frame starts at;
 * the push's `why` names the stream and the state the pattern was found
 * in. */
#define XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK 88
/* Under --resolve-open frame-too-long:reject, the bytes pushed to a
 * stream complete a variable frame stream's frame longer than the
 * largest container it holds, which stopped the stream: `packet` is
 * XTCE_PK_FRAME_TOO_LONG, `at` which stream's frame (0 for the one pushed
 * to, 1 for the one its input comes from, and so on) and `n` the most
 * bits that stream's frame may have; the push's `why` names the
 * stream. */
#define XTCE_DYN_ERROR_FRAME_TOO_LONG 89

/* What is wrong in bytes given as a save, in the `packet` of a result of
 * XTCE_DYN_ERROR_CVT_FORMAT. */
/* They don't start with a save's mark. */
#define XTCE_DYN_SAVE_MARK 0
/* They end in the middle of an entry. */
#define XTCE_DYN_SAVE_SHORT 1
/* A slot's number the mission doesn't have. */
#define XTCE_DYN_SAVE_SLOT 2
/* A slot of a parameter whose persistence is false. */
#define XTCE_DYN_SAVE_NOT_PERSISTENT 3
/* A slot given a second time. */
#define XTCE_DYN_SAVE_TWICE 4
/* A byte saying what follows that the format doesn't define. */
#define XTCE_DYN_SAVE_TAG 5
/* A string's bytes that aren't UTF-8. */
#define XTCE_DYN_SAVE_TEXT 6
/* Bytes after the last entry the save counts. */
#define XTCE_DYN_SAVE_TRAILING 7
/* A --resolve-open point or reading this library doesn't have, or a point
 * given a second time: a save another tcs-xtce made. */
#define XTCE_DYN_SAVE_POINT 8

/* Whether a table's slot holds a value, and of which kind: an
 * xtce_dyn_table_entry's `state`. */
/* Nothing has given the slot a value, and it has no initialValue. */
#define XTCE_DYN_STATE_UNSET 0
/* The slot holds its initialValue, nothing having recorded a value. */
#define XTCE_DYN_STATE_INITIAL 1
/* A packet or a setter recorded the value. */
#define XTCE_DYN_STATE_RECORDED 2

/* What recorded a table's value: an xtce_dyn_table_entry's `origin`, and what
 * xtce_dyn_cvt_set is given. */
/* Nothing: the slot is unset or holds its initialValue. */
#define XTCE_DYN_ORIGIN_NONE 0
/* A packet, committed with xtce_dyn_cvt_commit, of the entry's `node`. */
#define XTCE_DYN_ORIGIN_PACKET 1
/* The program, speaking for the parameter's data source: the one origin
 * that may set a readOnly parameter. */
#define XTCE_DYN_ORIGIN_DATA_SOURCE 2
/* An operator's setting, made through the program. */
#define XTCE_DYN_ORIGIN_OPERATOR 3
/* A save of an earlier table, restored with xtce_dyn_cvt_restored. */
#define XTCE_DYN_ORIGIN_RESTORE 4

/* What a table's value's ValidityCondition gave: an xtce_dyn_table_entry's
 * `validity`. */
/* The parameter has no ValidityCondition, or it wasn't evaluated for the
 * value. */
#define XTCE_DYN_VALIDITY_UNJUDGED 0
/* The ValidityCondition held. */
#define XTCE_DYN_VALIDITY_VALID 1
/* The ValidityCondition didn't hold. */
#define XTCE_DYN_VALIDITY_INVALID 2

/* What limits an XTCE_DYN_ERROR_SET_RANGE value: a calibrated integer
 * type, or one held as text, with signed="false". */
#define XTCE_DYN_RANGE_UNSIGNED_TYPE 0
/* Such a type with signed="true". */
#define XTCE_DYN_RANGE_SIGNED_TYPE 1
/* An uncalibrated integer's unsigned IntegerDataEncoding. */
#define XTCE_DYN_RANGE_UNSIGNED 2
/* Its twosComplement IntegerDataEncoding. */
#define XTCE_DYN_RANGE_TWOS_COMPLEMENT 3
/* Its signMagnitude IntegerDataEncoding. */
#define XTCE_DYN_RANGE_SIGN_MAGNITUDE 4
/* Its onesComplement IntegerDataEncoding. */
#define XTCE_DYN_RANGE_ONES_COMPLEMENT 5
/* Its BCD IntegerDataEncoding. */
#define XTCE_DYN_RANGE_BCD 6
/* Its packedBCD IntegerDataEncoding. */
#define XTCE_DYN_RANGE_PACKED_BCD 7

/* A flag of xtce_dyn_mission_read_opts: values whose size has no largest
 * value may allocate while the mission runs.  Strings and binary values
 * with no largest size of their own start empty and grow; a value of a
 * type holding an array with no largest count may be decoded alone.
 * Without it, nothing allocates once the mission is read. */
#define XTCE_DYN_DYNAMIC_ALLOCATIONS 1u

/* The history depth xtce_dyn_mission_read_schema and the functions before
 * it read a mission with: the most values before the latest a condition
 * may read from a current value table by a negative `instance`. */
#define XTCE_DYN_HISTORY_DEPTH 1024u

/* The `packet` of XTCE_DYN_ERROR_COPIES: slot `at`, of a later copy, is
 * set, but slot `n`, of an earlier copy with nothing set, isn't. */
#define XTCE_DYN_COPIES_GAP 1
/* The `packet` of XTCE_DYN_ERROR_COPIES: slot `at` has no value, but slot
 * `n`, of the same copy, has one. */
#define XTCE_DYN_COPIES_PARTIAL 2
/* The `packet` of XTCE_DYN_ERROR_COPIES: slot `at`, a count or ending
 * index, is set, but not to what the copies set from slot `n` on give. */
#define XTCE_DYN_COPIES_COUNT 3

/* The `packet` of a field that has no value to pack: the store holds
 * none, and it has no include condition.  The packet runtime's XTCE_PK_
 * codes have none of their own for it, as its fields always hold one. */
#define XTCE_DYN_PACKET_UNSET 18

/** Writes the message of a call's result into a buffer, as snprintf does,
 * from the codes the result holds: as the Rust codec says it, naming the
 * field or node it is about if the mission is given.  A lookup's or a
 * document's message lacks the path and the reader's words, which the
 * result doesn't hold: the lookups' `why` gives the path and the places
 * tried, and the xtce_dyn_read_error of reading a mission the reader's
 * words.  It allocates nothing; called as (r, m, buf, len).
 *
 * @param r    The result.
 * @param m    The mission the call was given, or NULL.
 * @param buf  Where the message goes.
 * @return     The bytes the message takes, without its NUL. */
size_t xtce_dyn_describe(const xtce_dyn_result* r, const xtce_dyn_mission* m,
			 xtce_bytes_mut buf);
#define xtce_dyn_describe(r, m, buf, len) \
	xtce_dyn_describe((r), (m), XTCE_MUTN_(buf, len))

/** Writes the message of a call's result into a buffer, as
 * xtce_dyn_describe does, with a string or binary value it is about read
 * from the store the packing read or the scratch the unpacking filled.
 * Naming a value with no slot allocates; nothing else does.  Called as
 * (r, m, store, scratch, buf, len).
 *
 * @param r        The result.
 * @param m        The mission the call was given, or NULL.
 * @param store    The store packing read, or NULL.
 * @param scratch  The scratch unpacking filled, or NULL; the store is
 *                 used if both are given.
 * @param buf      Where the message goes.
 * @return         The bytes the message takes, without its NUL. */
size_t xtce_dyn_describe_in(const xtce_dyn_result* r,
			    const xtce_dyn_mission* m,
			    const xtce_dyn_store* store,
			    const xtce_dyn_scratch* scratch,
			    xtce_bytes_mut buf);
#define xtce_dyn_describe_in(r, m, store, scratch, buf, len) \
	xtce_dyn_describe_in((r), (m), (store), (scratch), \
			     XTCE_MUTN_(buf, len))

/* --- missions --- */

/* A document to read, with the name messages give it. */
typedef struct xtce_dyn_document {
	/* Its name, such as its file's path, as UTF-8, or NULL to name it
	 * "document N", N its place in the order given, from 1. */
	const char* name;
	/* Its text. */
	xtce_bytes_ref text;
} xtce_dyn_document;

/* The `n` bytes at `p`, which isn't NULL, as a document named `name`, or
 * NULL to number it. */
#define XTCE_DYN_DOC(name, p, n) \
	XTCE_LIT_(xtce_dyn_document, (name), XTCE_REF(p, n))

/* Documents to read: `len` of them at `ptr`, which is never NULL. */
typedef struct xtce_dyn_documents {
	/* The first document. */
	const xtce_dyn_document* ptr;
	/* How many documents there are. */
	size_t len;
} xtce_dyn_documents;

/* Where an issue of an xtce_dyn_read_error is, as
 * xtce_dyn_read_error_issue gives it. */
typedef struct xtce_dyn_issue {
	/* The document it is in, by its place in the order given, from 0;
	 * SIZE_MAX for an issue in no one document. */
	size_t document;
	/* The line it is on, from 1; 0 where it isn't on one. */
	size_t line;
	/* The column, from 1, counted in characters; 0 where it isn't on a
	 * line, or where only its line is known. */
	size_t column;
	/* Room for what a later version adds; 0. */
	uint64_t reserved[4];
} xtce_dyn_issue;

/** Reads and resolves a mission from documents in memory; called as
 * (docs, n, out, err), where `docs` is an array of `n`
 * xtce_dyn_document.  On failure the result holds the first issue's
 * document, line and column, and the number of issues; *err, if `err`
 * isn't NULL, every issue and the whole message.
 *
 * @param docs  The documents, with their names, in the order they build
 *              on one another.
 * @param out   Where the mission goes, to free with
 *              xtce_dyn_mission_free; NULL on failure.
 * @param err   Where why it couldn't be read goes on failure, to free
 *              with xtce_dyn_read_error_free, or NULL; NULL on success.
 * @return      Success, XTCE_DYN_STATUS_ARGUMENT for a name that isn't
 *              UTF-8, or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read(xtce_dyn_documents docs,
				      xtce_dyn_mission** out,
				      xtce_dyn_read_error** err);
#define xtce_dyn_mission_read(docs, n, out, err)                          \
	xtce_dyn_mission_read(                                            \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),      \
		(out), (err))

/** Reads and resolves a mission from documents in memory, resolving what
 * XTCE leaves open as --resolve-open does; called as (docs, n, resolve,
 * out, err).
 *
 * @param docs     The documents, with their names, in the order they
 *                 build on one another.
 * @param resolve  A --resolve-open value: a comma-separated list of
 *                 `issue:resolution`, or NULL for the defaults; an
 *                 empty value or item is refused.
 * @param out      Where the mission goes, to free with
 *                 xtce_dyn_mission_free; NULL on failure.
 * @param err      Where why it couldn't be read goes on failure, to free
 *                 with xtce_dyn_read_error_free, or NULL; NULL on
 *                 success.
 * @return         Success, XTCE_DYN_STATUS_ARGUMENT for a resolution that
 *                 isn't known, or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read_resolved(xtce_dyn_documents docs,
					       const char* resolve,
					       xtce_dyn_mission** out,
					       xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_resolved(docs, n, resolve, out, err)        \
	xtce_dyn_mission_read_resolved(                                   \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),      \
		(resolve), (out), (err))

/** Reads and resolves a mission from documents in memory, with the
 * designations its setup makes; called as (docs, n, resolve, flags, out,
 * err).
 *
 * @param docs     The documents, with their names, in the order they
 *                 build on one another.
 * @param resolve  A --resolve-open value: a comma-separated list of
 *                 `issue:resolution`, or NULL for the defaults; an
 *                 empty value or item is refused.
 * @param flags    XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param out      Where the mission goes, to free with
 *                 xtce_dyn_mission_free; NULL on failure.
 * @param err      Where why it couldn't be read goes on failure, to free
 *                 with xtce_dyn_read_error_free, or NULL; NULL on
 *                 success.
 * @return         Success, XTCE_DYN_STATUS_ARGUMENT for a resolution or
 *                 flag that isn't known, or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read_opts(xtce_dyn_documents docs,
					   const char* resolve,
					   uint32_t flags,
					   xtce_dyn_mission** out,
					   xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_opts(docs, n, resolve, flags, out, err)     \
	xtce_dyn_mission_read_opts(                                       \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),      \
		(resolve), (flags), (out), (err))

/** Reads and resolves a mission from documents in memory, with the
 * designations its setup makes and the leap seconds that a date and time
 * written for a time counted from the TAI, GPS or J2000 epochs is
 * converted with; called as (docs, n, resolve, flags, leap, out, err).
 *
 * @param docs     The documents, with their names, in the order they
 *                 build on one another.
 * @param resolve  A --resolve-open value: a comma-separated list of
 *                 `issue:resolution`, or NULL for the defaults; an
 *                 empty value or item is refused.
 * @param flags    XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param leap     The text of a leap-seconds.list, as the IERS, NIST and
 *                 IANA publish it, or NULL for the table built in.
 * @param out      Where the mission goes, to free with
 *                 xtce_dyn_mission_free; NULL on failure.
 * @param err      Where why it couldn't be read goes on failure, to free
 *                 with xtce_dyn_read_error_free, or NULL; NULL on
 *                 success.
 * @return         Success, XTCE_DYN_STATUS_ARGUMENT for a resolution or
 *                 flag that isn't known or a leap-seconds.list that isn't
 *                 usable (XTCE_DYN_ERROR_LEAP), or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read_leap(xtce_dyn_documents docs,
					   const char* resolve,
					   uint32_t flags,
					   const char* leap,
					   xtce_dyn_mission** out,
					   xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_leap(docs, n, resolve, flags, leap, out,    \
				   err)                                   \
	xtce_dyn_mission_read_leap(                                       \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),      \
		(resolve), (flags), (leap), (out), (err))

/** Reads and resolves a mission from documents in memory, as
 * xtce_dyn_mission_read_leap does, copying the departures from XTCE
 * another implementation makes that a --match-implementation value names;
 * called as (docs, n, resolve, matched, flags, leap, out, err).
 *
 * @param docs     The documents, with their names, in the order they
 *                 build on one another.
 * @param resolve  A --resolve-open value: a comma-separated list of
 *                 `issue:resolution`, or NULL for the defaults; an
 *                 empty value or item is refused.
 * @param matched  A --match-implementation value: a comma-separated list
 *                 of `departure:implementation`, or NULL for none.
 * @param flags    XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param leap     The text of a leap-seconds.list, as the IERS, NIST and
 *                 IANA publish it, or NULL for the table built in.
 * @param out      Where the mission goes, to free with
 *                 xtce_dyn_mission_free; NULL on failure.
 * @param err      Where why it couldn't be read goes on failure, to free
 *                 with xtce_dyn_read_error_free, or NULL; NULL on
 *                 success.
 * @return         Success, XTCE_DYN_STATUS_ARGUMENT for a resolution,
 *                 departure (XTCE_DYN_ERROR_MATCH) or flag that isn't
 *                 known, a name that isn't UTF-8 or a leap-seconds.list
 *                 that isn't usable, or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read_match(xtce_dyn_documents docs,
					    const char* resolve,
					    const char* matched,
					    uint32_t flags,
					    const char* leap,
					    xtce_dyn_mission** out,
					    xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_match(docs, n, resolve, matched, flags, leap, \
				    out, err)                               \
	xtce_dyn_mission_read_match(                                        \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),        \
		(resolve), (matched), (flags), (leap), (out), (err))

/** Reads and resolves a mission from documents in memory, as
 * xtce_dyn_mission_read_match does, with the kinds of behaviour an
 * --allow-behaviour value allows; called as (docs, n, resolve, matched,
 * allowed, flags, leap, out, err).
 *
 * @param docs     The documents, with their names, in the order they
 *                 build on one another.
 * @param resolve  A --resolve-open value: a comma-separated list of
 *                 `issue:resolution`, or NULL for the defaults; an
 *                 empty value or item is refused.
 * @param matched  A --match-implementation value: a comma-separated list
 *                 of `departure:implementation`, or NULL for none.
 * @param allowed  An --allow-behaviour value: a comma-separated list of
 *                 kinds of behaviour, or `all`, or NULL for none; an
 *                 empty value or item is refused.
 * @param flags    XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param leap     The text of a leap-seconds.list, as the IERS, NIST and
 *                 IANA publish it, or NULL for the table built in.
 * @param out      Where the mission goes, to free with
 *                 xtce_dyn_mission_free; NULL on failure.
 * @param err      Where why it couldn't be read goes on failure, to free
 *                 with xtce_dyn_read_error_free, or NULL; NULL on
 *                 success.
 * @return         Success, XTCE_DYN_STATUS_ARGUMENT for a resolution,
 *                 departure (XTCE_DYN_ERROR_MATCH), kind of behaviour
 *                 (XTCE_DYN_ERROR_ALLOW) or flag that isn't known, a name
 *                 that isn't UTF-8 or a leap-seconds.list that isn't
 *                 usable, or XTCE_DYN_STATUS_READ. */
xtce_dyn_result xtce_dyn_mission_read_allow(xtce_dyn_documents docs,
					    const char* resolve,
					    const char* matched,
					    const char* allowed,
					    uint32_t flags,
					    const char* leap,
					    xtce_dyn_mission** out,
					    xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_allow(docs, n, resolve, matched, allowed,     \
				    flags, leap, out, err)                  \
	xtce_dyn_mission_read_allow(                                        \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),        \
		(resolve), (matched), (allowed), (flags), (leap), (out),    \
		(err))

/** Reads and resolves a mission from documents in memory, as
 * xtce_dyn_mission_read_allow does, looking for OMG's XTCE schema, which
 * each document is checked against before it is read, first in a
 * directory of the caller's, as --schema-dir names one; called as (docs,
 * n, resolve, matched, allowed, flags, leap, schema_dir, out, err).
 *
 * @param docs        The documents, with their names, in the order they
 *                    build on one another.
 * @param resolve     A --resolve-open value: a comma-separated list of
 *                    `issue:resolution`, or NULL for the defaults; an
 *                    empty value or item is refused.
 * @param matched     A --match-implementation value: a comma-separated
 *                    list of `departure:implementation`, or NULL for
 *                    none.
 * @param allowed     An --allow-behaviour value: a comma-separated list
 *                    of kinds of behaviour, or `all`, or NULL for none;
 *                    an empty value or item is refused.
 * @param flags       XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param leap        The text of a leap-seconds.list, as the IERS, NIST
 *                    and IANA publish it, or NULL for the table built
 *                    in.
 * @param schema_dir  The directory to look for the schema in first, as
 *                    xtce-1.3.xsd, before the user's data directory and
 *                    a checkout's references/, or NULL to look only
 *                    there.
 * @param out         Where the mission goes, to free with
 *                    xtce_dyn_mission_free; NULL on failure.
 * @param err         Where why it couldn't be read goes on failure, to
 *                    free with xtce_dyn_read_error_free, or NULL; NULL on
 *                    success.
 * @return            Success, XTCE_DYN_STATUS_ARGUMENT for a resolution,
 *                    departure (XTCE_DYN_ERROR_MATCH), kind of behaviour
 *                    (XTCE_DYN_ERROR_ALLOW) or flag that isn't known, a
 *                    name or directory that isn't UTF-8 or a
 *                    leap-seconds.list that isn't usable, or
 *                    XTCE_DYN_STATUS_READ, which a document the schema
 *                    doesn't allow, or a schema that isn't on this
 *                    machine, gives. */
xtce_dyn_result xtce_dyn_mission_read_schema(xtce_dyn_documents docs,
					     const char* resolve,
					     const char* matched,
					     const char* allowed,
					     uint32_t flags,
					     const char* leap,
					     const char* schema_dir,
					     xtce_dyn_mission** out,
					     xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_schema(docs, n, resolve, matched, allowed,    \
				     flags, leap, schema_dir, out, err)     \
	xtce_dyn_mission_read_schema(                                       \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),        \
		(resolve), (matched), (allowed), (flags), (leap),           \
		(schema_dir), (out), (err))

/* The room, in bytes, a program states for a session variable's string or
 * binary value: a parameter whose type has no data encoding, which no
 * packet holds, and whose value nothing else bounds. */
typedef struct xtce_dyn_session_room {
	/* The parameter's path, such as "/S/Name", as UTF-8. */
	const char* path;
	/* The room, in bytes; a string's in bytes of UTF-8. */
	size_t bytes;
} xtce_dyn_session_room;

/* Rooms to give: `len` of them at `ptr`, or none where `ptr` is NULL. */
typedef struct xtce_dyn_session_rooms {
	/* The first room, or NULL for none. */
	const xtce_dyn_session_room* ptr;
	/* How many rooms there are. */
	size_t len;
} xtce_dyn_session_rooms;

/** Reads and resolves a mission from documents in memory, as
 * xtce_dyn_mission_read_schema does, with the room of each session
 * variable's string or binary value that nothing else bounds, and how
 * many values before the latest a current value table keeps; called as
 * (docs, n, resolve, matched, allowed, flags, leap, schema_dir, rooms,
 * n_rooms, history_depth, out, err), where `rooms` is an array of
 * `n_rooms` xtce_dyn_session_room, or NULL for none.
 *
 * @param docs           The documents, with their names, in the order
 *                       they build on one another.
 * @param resolve        A --resolve-open value, or NULL for the defaults.
 * @param matched        A --match-implementation value, or NULL for none.
 * @param allowed        An --allow-behaviour value, or NULL for none.
 * @param flags          XTCE_DYN_DYNAMIC_ALLOCATIONS, or 0 for none.
 * @param leap           The text of a leap-seconds.list, or NULL for the
 *                       table built in.
 * @param schema_dir     The directory to look for the schema in first,
 *                       or NULL, as xtce_dyn_mission_read_schema takes
 *                       it.
 * @param rooms          The room of each session variable's string or
 *                       binary value that its type doesn't bound, by its
 *                       parameter's path.  Such a value takes its room,
 *                       in order, from its type's SizeRangeInCharacters
 *                       maxInclusive under --resolve-open
 *                       size-range:characters, four bytes a character;
 *                       from the room given here; or, with
 *                       XTCE_DYN_DYNAMIC_ALLOCATIONS, from nothing,
 *                       starting empty and growing.  Without any, the
 *                       mission is refused, naming each such parameter;
 *                       a path that names no parameter, or one whose
 *                       value takes its room from elsewhere, is refused
 *                       too.
 * @param history_depth  The most values before the latest a condition may
 *                       read from a current value table by a negative
 *                       `instance`; XTCE_DYN_HISTORY_DEPTH is the default
 *                       the other read functions use.  A document that
 *                       reaches further is refused.
 * @param out            Where the mission goes, to free with
 *                       xtce_dyn_mission_free; NULL on failure.
 * @param err            Where why it couldn't be read goes on failure, to
 *                       free with xtce_dyn_read_error_free, or NULL; NULL
 *                       on success.
 * @return               As xtce_dyn_mission_read_schema's, and
 *                       XTCE_DYN_STATUS_ARGUMENT for a room's path that
 *                       isn't UTF-8 (XTCE_DYN_ERROR_NOT_UTF8) or that an
 *                       earlier room names (XTCE_DYN_ERROR_ROOM_TWICE). */
xtce_dyn_result xtce_dyn_mission_read_table(xtce_dyn_documents docs,
					    const char* resolve,
					    const char* matched,
					    const char* allowed,
					    uint32_t flags,
					    const char* leap,
					    const char* schema_dir,
					    xtce_dyn_session_rooms rooms,
					    uint32_t history_depth,
					    xtce_dyn_mission** out,
					    xtce_dyn_read_error** err);
#define xtce_dyn_mission_read_table(docs, n, resolve, matched, allowed,     \
				    flags, leap, schema_dir, rooms,         \
				    n_rooms, history_depth, out, err)       \
	xtce_dyn_mission_read_table(                                        \
		XTCE_LIT_(xtce_dyn_documents, (docs), (size_t)(n)),        \
		(resolve), (matched), (allowed), (flags), (leap),           \
		(schema_dir),                                               \
		XTCE_LIT_(xtce_dyn_session_rooms, (rooms),                  \
			  (size_t)(n_rooms)),                               \
		(history_depth), (out), (err))

/** Gives the number of issues a read error holds.
 *
 * @param e  The read error.
 * @return   The number, at least 1. */
size_t xtce_dyn_read_error_issues(const xtce_dyn_read_error* e);

/** Gives where an issue of a read error is; called as (e, index, out).
 *
 * @param e      The read error.
 * @param index  The issue's place, from 0; the result's place is issue
 *               0's.
 * @param out    Where its document, line and column go.
 * @return       Success, or XTCE_DYN_STATUS_ARGUMENT and
 *               XTCE_DYN_ERROR_NO_ISSUE past the last issue, when nothing
 *               is written. */
xtce_dyn_result xtce_dyn_read_error_issue(const xtce_dyn_read_error* e,
					  size_t index, xtce_dyn_issue* out);

/** Writes the name of the file an issue of a read error is in into a
 * buffer, as snprintf does: the document's name, or for a place in a file
 * an xi:include put in place, that file's; empty for an issue in no one
 * document.  Called as (e, index, buf, cap, len).
 *
 * @param e      The read error.
 * @param index  The issue's place, from 0.
 * @param buf    Where the name goes.
 * @param len    Where the bytes the whole name takes go, without its NUL,
 *               or NULL.
 * @return       Success, or XTCE_DYN_STATUS_ARGUMENT and
 *               XTCE_DYN_ERROR_NO_ISSUE past the last issue, when nothing
 *               is written. */
xtce_dyn_result xtce_dyn_read_error_name(const xtce_dyn_read_error* e,
					 size_t index, xtce_bytes_mut buf,
					 size_t* len);
#define xtce_dyn_read_error_name(e, index, buf, cap, len) \
	xtce_dyn_read_error_name((e), (index), XTCE_MUTN_(buf, cap), (len))

/** Writes what an issue of a read error says into a buffer, as snprintf
 * does, without where it is; called as (e, index, buf, cap, len).  A
 * setting that would relax a refusal is named as this library's
 * argument, such as the resolve argument "xinclude:xml".
 *
 * @param e      The read error.
 * @param index  The issue's place, from 0.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the whole text takes go, without its NUL,
 *               or NULL.
 * @return       Success, or XTCE_DYN_STATUS_ARGUMENT and
 *               XTCE_DYN_ERROR_NO_ISSUE past the last issue, when nothing
 *               is written. */
xtce_dyn_result xtce_dyn_read_error_message(const xtce_dyn_read_error* e,
					    size_t index, xtce_bytes_mut buf,
					    size_t* len);
#define xtce_dyn_read_error_message(e, index, buf, cap, len) \
	xtce_dyn_read_error_message((e), (index), XTCE_MUTN_(buf, cap), (len))

/** Writes the whole of what a read error says into a buffer, as snprintf
 * does: each issue, "NAME: LINE:COLUMN: MESSAGE" with as much of its
 * place as is known, under a heading where there are several, naming
 * settings as xtce_dyn_read_error_message does.  Called as (e, buf, cap,
 * len).
 *
 * @param e    The read error.
 * @param buf  Where the text goes.
 * @param len  Where the bytes the whole text takes go, without its NUL,
 *             or NULL.
 * @return     Success. */
xtce_dyn_result xtce_dyn_read_error_text(const xtce_dyn_read_error* e,
					 xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_read_error_text(e, buf, cap, len) \
	xtce_dyn_read_error_text((e), XTCE_MUTN_(buf, cap), (len))

/** Frees a read error.
 *
 * @param e  The read error, or NULL. */
void xtce_dyn_read_error_free(xtce_dyn_read_error* e);

/** Frees a mission; its streams keep what they need until they are
 * freed.
 *
 * @param m  The mission, or NULL. */
void xtce_dyn_mission_free(xtce_dyn_mission* m);

/** Gives a mission's digest, as xtce-digest computes it.
 *
 * @param m    The mission.
 * @param out  Where its XTCE_DIGEST_SIZE bytes go. */
void xtce_dyn_mission_digest(const xtce_dyn_mission* m, xtce_bytes_mut out);
#define xtce_dyn_mission_digest(m, out) \
	xtce_dyn_mission_digest((m), XTCE_MUT(out, XTCE_DIGEST_SIZE))

/** Gives the mission's top SpaceSystem.
 *
 * @param m  The mission.
 * @return   Its handle. */
xtce_dyn_space xtce_dyn_top(const xtce_dyn_mission* m);

/** Looks a SpaceSystem up from a base; called as (m, base, path, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_space_system(const xtce_dyn_mission* m,
				      xtce_dyn_space base, const char* path,
				      xtce_dyn_space* out, xtce_bytes_mut why,
				      size_t* why_len);
#define xtce_dyn_space_system(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_space_system((m), (base), (path), (out),                \
			      XTCE_MUTN_(why, why_cap), (why_len))

/** Looks a container up from a base; called as (m, base, path, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_container(const xtce_dyn_mission* m,
				   xtce_dyn_space base, const char* path,
				   xtce_dyn_node* out, xtce_bytes_mut why,
				   size_t* why_len);
#define xtce_dyn_container(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_container((m), (base), (path), (out),                \
			   XTCE_MUTN_(why, why_cap), (why_len))

/** Looks a meta-command up from a base; called as (m, base, path, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_meta_command(const xtce_dyn_mission* m,
				      xtce_dyn_space base, const char* path,
				      xtce_dyn_node* out, xtce_bytes_mut why,
				      size_t* why_len);
#define xtce_dyn_meta_command(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_meta_command((m), (base), (path), (out),                \
			      XTCE_MUTN_(why, why_cap), (why_len))

/** Looks a parameter's slot up from a base; called as (m, base, path, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path, to a scalar.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_parameter(const xtce_dyn_mission* m,
				   xtce_dyn_space base, const char* path,
				   xtce_dyn_slot* out, xtce_bytes_mut why,
				   size_t* why_len);
#define xtce_dyn_parameter(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_parameter((m), (base), (path), (out),                \
			   XTCE_MUTN_(why, why_cap), (why_len))

/** Looks the slots of a parameter's whole value up from a base; called as (m,
 * base, path, out, why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path.
 * @param out      Where the slots go.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_parameter_slots(const xtce_dyn_mission* m,
					 xtce_dyn_space base, const char* path,
					 xtce_dyn_slots* out,
					 xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_parameter_slots(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_parameter_slots((m), (base), (path), (out),                \
				 XTCE_MUTN_(why, why_cap), (why_len))

/** Looks an argument's slot of a meta-command up; called as (m, n, name, out,
 * why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param n        The meta-command.
 * @param name     The argument's name, to a scalar.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_argument(const xtce_dyn_mission* m, xtce_dyn_node n,
				  const char* name, xtce_dyn_slot* out,
				  xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_argument(m, n, name, out, why, why_cap, why_len)            \
	xtce_dyn_argument((m), (n), (name), (out), XTCE_MUTN_(why, why_cap), \
			  (why_len))

/** Looks the slots of an argument's whole value of a meta-command up; called as
 * (m, n, name, out, why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param n        The meta-command.
 * @param name     The argument's name.
 * @param out      Where the slots go.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_argument_slots(const xtce_dyn_mission* m,
					xtce_dyn_node n, const char* name,
					xtce_dyn_slots* out, xtce_bytes_mut why,
					size_t* why_len);
#define xtce_dyn_argument_slots(m, n, name, out, why, why_cap, why_len) \
	xtce_dyn_argument_slots((m), (n), (name), (out),                \
				XTCE_MUTN_(why, why_cap), (why_len))

/** Looks the slot of a fixed value or an argument of a container or
 * meta-command up by its name in the node; called as (m, n, name, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param name     The entry's name, to a scalar.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_entry(const xtce_dyn_mission* m, xtce_dyn_node n,
			       const char* name, xtce_dyn_slot* out,
			       xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_entry(m, n, name, out, why, why_cap, why_len)            \
	xtce_dyn_entry((m), (n), (name), (out), XTCE_MUTN_(why, why_cap), \
		       (why_len))

/** Looks the slots of an entry's whole value up by its name in the node; called
 * as (m, n, name, out, why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param name     The entry's name.
 * @param out      Where the slots go.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_entry_slots(const xtce_dyn_mission* m, xtce_dyn_node n,
				     const char* name, xtce_dyn_slots* out,
				     xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_entry_slots(m, n, name, out, why, why_cap, why_len) \
	xtce_dyn_entry_slots((m), (n), (name), (out),                \
			     XTCE_MUTN_(why, why_cap), (why_len))

/** Gives one slot of a run.
 *
 * @param s  The run.
 * @param i  The slot's place in it.
 * @return   The slot's handle, which is no slot of the mission if `i` is
 *           past the run's end. */
xtce_dyn_slot xtce_dyn_slots_get(xtce_dyn_slots s, size_t i);

/** Writes a SpaceSystem's path; called as (m, h, buf, len).
 *
 * @param m    The mission.
 * @param h    The SpaceSystem.
 * @param buf  Where the path goes.
 * @return     The bytes the path takes, without its NUL; 0 for a handle
 *             that isn't the mission's. */
size_t xtce_dyn_path_of_space(const xtce_dyn_mission* m, xtce_dyn_space h,
			      xtce_bytes_mut buf);
#define xtce_dyn_path_of_space(m, h, buf, len) \
	xtce_dyn_path_of_space((m), (h), XTCE_MUTN_(buf, len))

/** Writes a container's or meta-command's path; called as (m, h, buf,
 * len).
 *
 * @param m    The mission.
 * @param h    The node.
 * @param buf  Where the path goes.
 * @return     The bytes the path takes, without its NUL; 0 for a handle
 *             that isn't the mission's. */
size_t xtce_dyn_path_of_node(const xtce_dyn_mission* m, xtce_dyn_node h,
			     xtce_bytes_mut buf);
#define xtce_dyn_path_of_node(m, h, buf, len) \
	xtce_dyn_path_of_node((m), (h), XTCE_MUTN_(buf, len))

/** Writes a slot's path; called as (m, h, buf, len).
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param buf  Where the path goes.
 * @return     The bytes the path takes, without its NUL; 0 for a handle
 *             that isn't the mission's. */
size_t xtce_dyn_path_of_slot(const xtce_dyn_mission* m, xtce_dyn_slot h,
			     xtce_bytes_mut buf);
#define xtce_dyn_path_of_slot(m, h, buf, len) \
	xtce_dyn_path_of_slot((m), (h), XTCE_MUTN_(buf, len))

/** Writes the kind of a slot's type: int, float, enum, bool, string,
 * binary or time; called as (m, h, buf, len).
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param buf  Where the kind goes.
 * @return     The bytes the kind takes, without its NUL; 0 for a handle
 *             that isn't the mission's. */
size_t xtce_dyn_slot_kind(const xtce_dyn_mission* m, xtce_dyn_slot h,
			  xtce_bytes_mut buf);
#define xtce_dyn_slot_kind(m, h, buf, len) \
	xtce_dyn_slot_kind((m), (h), XTCE_MUTN_(buf, len))

/** Says whether a slot holds a time.
 *
 * @param m  The mission.
 * @param h  The slot.
 * @return   1 for an absolute time, 2 for a relative one, 0 for neither
 *           or a handle that isn't the mission's. */
int xtce_dyn_slot_time(const xtce_dyn_mission* m, xtce_dyn_slot h);

/** Gives a slot's type.
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param out  Where the type goes.
 * @return     Success, or XTCE_DYN_STATUS_LOOKUP for a handle that isn't
 *             the mission's. */
xtce_dyn_result xtce_dyn_slot_type(const xtce_dyn_mission* m, xtce_dyn_slot h,
				   xtce_dyn_type* out);

/** Writes a type's kind, as xtce_dyn_slot_kind does; called as (m, h,
 * buf, len).
 *
 * @param m    The mission.
 * @param h    The type.
 * @param buf  Where the kind goes.
 * @return     The bytes the kind takes, without its NUL; 0 for a handle
 *             that isn't the mission's. */
size_t xtce_dyn_type_kind(const xtce_dyn_mission* m, xtce_dyn_type h,
			  xtce_bytes_mut buf);
#define xtce_dyn_type_kind(m, h, buf, len) \
	xtce_dyn_type_kind((m), (h), XTCE_MUTN_(buf, len))

/** Says whether a type is a time, as xtce_dyn_slot_time does.
 *
 * @param m  The mission.
 * @param h  The type.
 * @return   1 for an absolute time, 2 for a relative one, 0 for neither
 *           or a handle that isn't the mission's. */
int xtce_dyn_type_time(const xtce_dyn_mission* m, xtce_dyn_type h);

/** Says whether a type is calibrated.
 *
 * @param m  The mission.
 * @param h  The type.
 * @return   Whether it is; false for a handle that isn't the mission's. */
bool xtce_dyn_type_calibrated(const xtce_dyn_mission* m, xtce_dyn_type h);

/** Gives the range of the values of an integer type, from its ValidRange
 * or its encoding.
 *
 * @param m    The mission.
 * @param h    The type.
 * @param min  Where the least goes, or NULL.
 * @param max  Where the greatest goes, or NULL.
 * @return     Whether the type has one. */
bool xtce_dyn_type_valid_range(const xtce_dyn_mission* m, xtce_dyn_type h,
			       int64_t* min, int64_t* max);

/** Shows a value of a type as text, as the type's ToString's
 * NumberFormat asks, NUL-terminated; it allocates nothing.  Called as
 * (m, h, value, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The type.
 * @param value  The value: an integer (XTCE_DYN_KIND_INT or
 *               XTCE_DYN_KIND_BIG) or a float (XTCE_DYN_KIND_FLOAT).
 * @param buf    Where the text goes, `cap` chars; an empty string where
 *               it fails, if there is room.
 * @param len    Filled in with the text's length, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_ERROR_NULL for a NULL value;
 *               XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *               mission's; XTCE_DYN_ERROR_NO_FORMAT for a type without a
 *               ToString or a value that isn't an integer or a float;
 *               XTCE_DYN_ERROR_FORMAT where the NumberFormat can't show
 *               the value or `buf` is too small. */
xtce_dyn_result xtce_dyn_type_format(const xtce_dyn_mission* m,
				     xtce_dyn_type h,
				     const xtce_dyn_datum* value,
				     xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_type_format(m, h, value, buf, cap, len) \
	xtce_dyn_type_format((m), (h), (value), XTCE_MUTN_(buf, cap), (len))

/** Gives how many labels an enumerated type has.
 *
 * @param m  The mission.
 * @param h  The type.
 * @return   The count; 0 for another type or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_type_label_count(const xtce_dyn_mission* m, xtce_dyn_type h);

/** Writes one label of an enumerated type, and gives its value; called as
 * (m, h, i, buf, len, value).
 *
 * @param m      The mission.
 * @param h      The type.
 * @param i      The label's place.
 * @param buf    Where the label goes.
 * @param value  Where its value goes, or NULL.
 * @return       The bytes the label takes, without its NUL; 0 if there is
 *               no such label. */
size_t xtce_dyn_type_label(const xtce_dyn_mission* m, xtce_dyn_type h,
			   size_t i, xtce_bytes_mut buf, int64_t* value);
#define xtce_dyn_type_label(m, h, i, buf, len, value) \
	xtce_dyn_type_label((m), (h), (i), XTCE_MUTN_(buf, len), (value))

/** Says whether a container is abstract: one that no packet is, but that
 * others extend.
 *
 * @param m  The mission.
 * @param h  The container or meta-command.
 * @return   Whether it is; false for a handle that isn't the mission's. */
bool xtce_dyn_is_abstract(const xtce_dyn_mission* m, xtce_dyn_node h);

/** Gives the most bytes a packet of a node takes.
 *
 * @param m  The mission.
 * @param h  The container or meta-command.
 * @return   The bytes, or 0 if there is no bound or the handle isn't the
 *           mission's. */
size_t xtce_dyn_max_bytes(const xtce_dyn_mission* m, xtce_dyn_node h);

/** Gives how many slots hold values of no bounded size.
 *
 * @param m  The mission.
 * @return   The count. */
size_t xtce_dyn_unbounded_count(const xtce_dyn_mission* m);

/** Gives one of the slots that hold values of no bounded size.
 *
 * @param m  The mission.
 * @param i  Its place in the list.
 * @return   The slot, which is no slot of the mission if `i` is past the
 *           end. */
xtce_dyn_slot xtce_dyn_unbounded(const xtce_dyn_mission* m, size_t i);

/** Writes what the mission uses that the codec doesn't run yet, a line
 * for each; called as (m, buf, len).
 *
 * @param m    The mission.
 * @param buf  Where the lines go.
 * @return     The bytes the lines take, without their NUL. */
size_t xtce_dyn_unsupported(const xtce_dyn_mission* m, xtce_bytes_mut buf);
#define xtce_dyn_unsupported(m, buf, len) \
	xtce_dyn_unsupported((m), XTCE_MUTN_(buf, len))

/* --- the application's algorithms --- */

/** Frees an application's context.
 *
 * @param ctx  The context. */
typedef void (*xtce_dyn_free_fn)(void* ctx);

/* The most steps an xtce_dyn_input takes into an input. */
#define XTCE_DYN_INPUT_DEPTH 16

/* Where a value is among a custom algorithm's inputs: an input, or an
 * element or member inside it. It holds no pointer, so it can be kept and
 * used for each call's inputs. */
typedef struct xtce_dyn_input {
	/* The input's place, from 0, in its InputSet's order. */
	size_t index;
	/* How many of `steps` are taken. */
	size_t depth;
	/* Each step: the place, from 0, of an array's element (in encoding
	 * order) or an aggregate's member (in its type's order). */
	size_t steps[XTCE_DYN_INPUT_DEPTH];
} xtce_dyn_input;

/** A custom algorithm's criterion.
 *
 * @param ctx     The context.
 * @param inputs  The inputs.
 * @param out     Receives whether they meet it.
 * @return        True, or false if it can't say, which is an error,
 *                XTCE_PK_CRITERION_FAILED, naming the algorithm. */
typedef bool (*xtce_dyn_criterion_fn)(void* ctx,
				      const xtce_dyn_inputs* inputs, bool* out);

/** A CustomAlgorithm of several outputs.
 *
 * @param ctx      The context.
 * @param inputs   The inputs.
 * @param outputs  Where the outputs go.
 * @param m        How many.
 * @return         Whether it could make them. */
typedef bool (*xtce_dyn_outputs_fn)(void* ctx, const xtce_dyn_inputs* inputs,
				    double* outputs, size_t m);

/** A CustomAlarm's algorithm.
 *
 * @param ctx     The context.
 * @param inputs  The inputs.
 * @param out     Receives their level, XTCE_PK_NORMAL to XTCE_PK_SEVERE.
 * @return        True, or false if it can't give one.  False is an
 *                error, XTCE_PK_ALARM_FAILED, and a level above
 *                XTCE_PK_SEVERE one too, XTCE_PK_ALARM_LEVEL, each
 *                naming the value and the algorithm. */
typedef bool (*xtce_dyn_alarm_fn)(void* ctx, const xtce_dyn_inputs* inputs,
				  uint8_t* out);

/** Gives how many inputs a custom algorithm has.
 *
 * @param inputs  The inputs its function was given.
 * @return        The number, absent ones included. */
size_t xtce_dyn_inputs_len(const xtce_dyn_inputs* inputs);

/** Gives the name of one of a custom algorithm's inputs: its inputName,
 * else the name of the parameter, argument or constant it is.
 *
 * @param inputs  The inputs its function was given.
 * @param index   The input's place, from 0.
 * @param out     Where the name goes, as UTF-8 that is not NUL-terminated,
 *                valid while the mission lives; empty if there is none.
 * @param has     Where whether there is such an input goes, or NULL.
 * @return        Success. */
xtce_dyn_result xtce_dyn_inputs_name(const xtce_dyn_inputs* inputs,
				     size_t index, xtce_bytes_ref* out,
				     bool* has);

/** Finds one of a custom algorithm's inputs by its name.
 *
 * @param inputs  The inputs its function was given.
 * @param name    The name, as xtce_dyn_inputs_name gives it.
 * @param out     Where the input's place goes; 0 if there is none.
 * @param has     Where whether there is such an input goes, or NULL.
 * @return        Success, or XTCE_DYN_STATUS_ARGUMENT with
 *                XTCE_DYN_ERROR_BAD_NAME for a NULL or non-UTF-8 name. */
xtce_dyn_result xtce_dyn_inputs_index(const xtce_dyn_inputs* inputs,
				      const char* name, size_t* out,
				      bool* has);

/** Makes the place of one of a custom algorithm's inputs, as a whole.
 *
 * @param index  The input's place, from 0.
 * @return       The place, with no steps into it. */
xtce_dyn_input xtce_dyn_input_at(size_t index);

/** Makes the place of an element or member inside a value among a custom
 * algorithm's inputs.
 *
 * @param at   The value's place.
 * @param k    The place, from 0, of an array's element (in encoding
 *             order) or an aggregate's member (in its type's order).
 * @param out  Where the new place goes; `at` itself on failure.
 * @return     Success, or XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_INPUT_DEPTH if `at` already takes
 *             XTCE_DYN_INPUT_DEPTH steps. */
xtce_dyn_result xtce_dyn_input_child(const xtce_dyn_input* at, size_t k,
				     xtce_dyn_input* out);

/** Gives how many elements an array, or members an aggregate, among a
 * custom algorithm's inputs has.
 *
 * @param inputs  The inputs its function was given.
 * @param at      The array's or aggregate's place.
 * @param out     Where the number goes; 0 for a single value or one that
 *                is absent.
 * @param has     Where whether the value is there goes, or NULL.
 * @return        Success, or XTCE_DYN_STATUS_ARGUMENT with
 *                XTCE_DYN_ERROR_INPUT_DEPTH for a place with too many
 *                steps. */
xtce_dyn_result xtce_dyn_input_len(const xtce_dyn_inputs* inputs,
				   const xtce_dyn_input* at, size_t* out,
				   bool* has);

/** Gives the name of a member of an aggregate among a custom algorithm's
 * inputs.
 *
 * @param inputs  The inputs its function was given.
 * @param at      The aggregate's place.
 * @param k       The member's place, from 0, in its type's order.
 * @param out     Where the name goes, as UTF-8 that is not NUL-terminated,
 *                valid while the mission lives; empty if there is none.
 * @param has     Where whether there is such a member goes, or NULL.
 * @return        Success, or XTCE_DYN_STATUS_ARGUMENT with
 *                XTCE_DYN_ERROR_INPUT_DEPTH for a place with too many
 *                steps. */
xtce_dyn_result xtce_dyn_input_member_name(const xtce_dyn_inputs* inputs,
					   const xtce_dyn_input* at, size_t k,
					   xtce_bytes_ref* out, bool* has);

/** Gives a single value among a custom algorithm's inputs: a number,
 * boolean, enumeration value, time, string or binary value; a Constant as
 * a string.
 *
 * @param inputs  The inputs its function was given.
 * @param at      The value's place.
 * @param wide    Where a wide integer's bytes go, little-endian; touched
 *                only for such an integer.
 * @param out     Where the value goes; its bytes are the inputs' or
 *                `wide`'s, valid during the call the inputs were given to.
 * @param has     Where whether the value is there goes, or NULL.
 * @return        Success; XTCE_DYN_STATUS_ARGUMENT with
 *                XTCE_DYN_ERROR_NO_SCALAR for an array or aggregate, whose
 *                elements and members xtce_dyn_input_child reaches, with
 *                XTCE_DYN_ERROR_INPUT_DEPTH for a place with too many
 *                steps, or with XTCE_DYN_ERROR_NO_ROOM_WIDE if a wide
 *                integer doesn't fit in `wide`.
 * Called as (inputs, at, wide, wide_cap, out, has). */
xtce_dyn_result xtce_dyn_input_get(const xtce_dyn_inputs* inputs,
				   const xtce_dyn_input* at,
				   xtce_bytes_mut wide, xtce_dyn_datum* out,
				   bool* has);
#define xtce_dyn_input_get(inputs, at, wide, wide_cap, out, has)     \
	xtce_dyn_input_get((inputs), (at), XTCE_MUTN_(wide, wide_cap), \
			   (out), (has))

/** A custom checksum.
 *
 * @param ctx    The context.
 * @param data   The packet.
 * @param len    Its bytes.
 * @param start  The first bit covered.
 * @param end    The bit after the last.
 * @param out    Receives the checksum.
 * @return       True, or false if it can't compute it, which fails the
 *               packet with XTCE_PK_CHECKSUM_FAILED, naming the field
 *               and the algorithm. */
typedef bool (*xtce_dyn_checksum_fn)(void* ctx, const uint8_t* data,
				     size_t len, size_t start, size_t end,
				     uint64_t* out);

/** Decodes binary data.
 *
 * @param ctx   The context.
 * @param data  The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param took  Where the bytes taken go.
 * @param made  Where the bytes made go, or the room needed if more than
 *              `cap`.
 * @return      Whether they decode. */
typedef bool (*xtce_dyn_binary_from_fn)(void* ctx, const uint8_t* data,
					size_t n, uint8_t* out, size_t cap,
					size_t* took, size_t* made);

/** Encodes binary data.
 *
 * @param ctx   The context.
 * @param data  The bytes.
 * @param n     How many.
 * @param out   Where the result goes.
 * @param cap   The room there.
 * @param made  Where the bytes made go, or the room needed if more than
 *              `cap`.
 * @return      Whether they encode. */
typedef bool (*xtce_dyn_binary_to_fn)(void* ctx, const uint8_t* data,
				      size_t n, uint8_t* out, size_t cap,
				      size_t* made);

/** Decodes a time of a custom encoding.
 *
 * @param ctx      The context.
 * @param data     The bytes.
 * @param n        How many.
 * @param took     Where the bytes taken go.
 * @param seconds  Where the time goes.
 * @return         Whether they decode. */
typedef bool (*xtce_dyn_time_from_fn)(void* ctx, const uint8_t* data,
				      size_t n, size_t* took,
				      double* seconds);

/** Encodes a time of a custom encoding.
 *
 * @param ctx      The context.
 * @param seconds  The time.
 * @param out      Where the bytes go.
 * @param cap      The room there.
 * @param made     Where the bytes made go, or the room needed if more
 *                 than `cap`.
 * @return         Whether the time encodes. */
typedef bool (*xtce_dyn_time_to_fn)(void* ctx, double seconds, uint8_t* out,
				    size_t cap, size_t* made);

/** A CustomStream's DecodingAlgorithm, which gives what it decodes to
 * xtce_dyn_emit, in pieces, before it returns.
 *
 * @param ctx   The context.
 * @param data  The bytes.
 * @param n     How many.
 * @return      True, or false if it can't decode them, which stops the
 *              stream with XTCE_DYN_ERROR_DECODE, naming the stream and
 *              the algorithm; what it gave xtce_dyn_emit first is still
 *              taken. */
typedef bool (*xtce_dyn_stream_decode_fn)(void* ctx, const uint8_t* data,
					  size_t n);

/** An InvertAlgorithm: given a decoded bit under --resolve-open
 * invert-target:decoded-bits, or a level of the line under levels.  False,
 * or an answer that is neither 0 nor 1, stops the stream with an error.
 *
 * @param ctx  The context.
 * @param bit  A bit, or a level.
 * @param out  Where the bit, or the level, it stands for goes, 0 or 1.
 * @return     Whether it could say. */
typedef bool (*xtce_dyn_bit_invert_fn)(void* ctx, uint8_t bit, uint8_t* out);

/** A custom checksum, as xtce_dyn_checksum_fn, whose algorithm has
 * inputs, given them after `ctx`.
 *
 * @param ctx     The context.
 * @param inputs  The inputs, valid during the call.
 * @param data    The packet.
 * @param len     Its bytes.
 * @param start   The first bit covered.
 * @param end     The bit after the last.
 * @param out     Receives the checksum.
 * @return        True, or false if it can't compute it, as
 *                xtce_dyn_checksum_fn. */
typedef bool (*xtce_dyn_checksum_in_fn)(void* ctx,
					const xtce_dyn_inputs* inputs,
					const uint8_t* data, size_t len,
					size_t start, size_t end,
					uint64_t* out);

/** A decoding of binary data, as xtce_dyn_binary_from_fn, whose algorithm has
 * inputs, given them after `ctx`.
 *
 * @param ctx     The context.
 * @param inputs  The inputs, valid during the call.
 * @param data    The bytes.
 * @param n       How many.
 * @param out     Where the result goes.
 * @param cap     The room there.
 * @param took    Where the bytes taken go.
 * @param made    Where the bytes made go, or the room needed if more than
 *                `cap`.
 * @return        Whether it could. */
typedef bool (*xtce_dyn_binary_from_in_fn)(void* ctx,
					   const xtce_dyn_inputs* inputs,
					   const uint8_t* data, size_t n,
					   uint8_t* out, size_t cap,
					   size_t* took, size_t* made);

/** An encoding of binary data, as xtce_dyn_binary_to_fn, whose algorithm has
 * inputs, given them after `ctx`.
 *
 * @param ctx     The context.
 * @param inputs  The inputs, valid during the call.
 * @param data    The bytes.
 * @param n       How many.
 * @param out     Where the result goes.
 * @param cap     The room there.
 * @param made    Where the bytes made go, or the room needed if more than
 *                `cap`.
 * @return        Whether it could. */
typedef bool (*xtce_dyn_binary_to_in_fn)(void* ctx,
					 const xtce_dyn_inputs* inputs,
					 const uint8_t* data, size_t n,
					 uint8_t* out, size_t cap,
					 size_t* made);

/** A decoding of a time of a custom encoding, as xtce_dyn_time_from_fn, whose
 * algorithm has inputs, given them after `ctx`.
 *
 * @param ctx      The context.
 * @param inputs   The inputs, valid during the call.
 * @param data     The bytes.
 * @param n        How many.
 * @param took     Where the bytes taken go.
 * @param seconds  Where the time goes.
 * @return         Whether it could. */
typedef bool (*xtce_dyn_time_from_in_fn)(void* ctx,
					 const xtce_dyn_inputs* inputs,
					 const uint8_t* data, size_t n,
					 size_t* took, double* seconds);

/** An encoding of a time of a custom encoding, as xtce_dyn_time_to_fn, whose
 * algorithm has inputs, given them after `ctx`.
 *
 * @param ctx      The context.
 * @param inputs   The inputs, valid during the call.
 * @param seconds  The time.
 * @param out      Where the result goes.
 * @param cap      The room there.
 * @param made     Where the bytes made go, or the room needed if more than
 *                 `cap`.
 * @return         Whether it could. */
typedef bool (*xtce_dyn_time_to_in_fn)(void* ctx, const xtce_dyn_inputs* inputs,
				       double seconds, uint8_t* out, size_t cap,
				       size_t* made);

/** A CustomStream's DecodingAlgorithm, as xtce_dyn_stream_decode_fn, whose
 * algorithm has inputs, given them after `ctx`.
 *
 * @param ctx     The context.
 * @param inputs  The inputs, valid during the call.
 * @param data    The bytes.
 * @param n       How many.
 * @return        True, or false if it can't decode them, as
 *                xtce_dyn_stream_decode_fn. */
typedef bool (*xtce_dyn_stream_decode_in_fn)(void* ctx,
					     const xtce_dyn_inputs* inputs,
					     const uint8_t* data, size_t n);

/** An InvertAlgorithm, as xtce_dyn_bit_invert_fn, whose algorithm has
 * inputs, given them after `ctx`.
 *
 * @param ctx     The context.
 * @param inputs  The inputs, valid during the call.
 * @param bit     A bit, or a level, as for xtce_dyn_bit_invert_fn.
 * @param out     Where the bit, or the level, it stands for goes, 0 or 1.
 * @return        Whether it could say. */
typedef bool (*xtce_dyn_bit_invert_in_fn)(void* ctx,
					  const xtce_dyn_inputs* inputs,
					  uint8_t bit, uint8_t* out);

/** Gives how many algorithms the mission's packets need functions for.
 *
 * @param m  The mission.
 * @return   The count. */
size_t xtce_dyn_algorithm_count(const xtce_dyn_mission* m);

/** Writes the name and the kind of function of one algorithm the mission's
 * packets need a function for; called as (m, i, name, name_cap, name_len, kind,
 * kind_cap, kind_len, set).
 *
 * @param m         The mission.
 * @param i         Its place in the list.
 * @param name      Where its name goes.
 * @param name_len  Where the bytes its name takes go, without its NUL, or NULL.
 * @param kind      Where its kind goes: criterion, outputs, alarm, checksum,
 *                  binary_from, binary_to, time_from, time_to, stream_decode or
 *                  bit_invert.
 * @param kind_len  Where the bytes its kind takes go, or NULL.
 * @param set       Where whether its function is set goes, or NULL.
 * @return          Success, or XTCE_DYN_STATUS_ARGUMENT past the end of the
 *                  list. */
xtce_dyn_result xtce_dyn_algorithm(const xtce_dyn_mission* m, size_t i,
				   xtce_bytes_mut name, size_t* name_len,
				   xtce_bytes_mut kind, size_t* kind_len,
				   bool* set);
#define xtce_dyn_algorithm(m, i, name, name_cap, name_len, kind, kind_cap,   \
			   kind_len, set)                                    \
	xtce_dyn_algorithm((m), (i), XTCE_MUTN_(name, name_cap), (name_len), \
			   XTCE_MUTN_(kind, kind_cap), (kind_len), (set))

/* A meta-command's verifiers, significances, transmission constraints,
 * Interlock, parameters to set and alarm suspensions, as data: tcs-xtce
 * resolves their names and checks their values, and evaluates none of
 * them, which is the commanding system's work.  Each one's numbers, and
 * each node's of a condition or item's of a derivation, go into a struct
 * the caller gives; each of its texts is written into the caller's
 * buffer, as snprintf does, by the matching _text function, which an
 * XTCE_DYN_TEXT_ code tells which to write.  A condition, a tree, is given
 * flattened in pre-order: node 0 is the root, and each node says how many
 * children it has, which are the nodes after it, each followed by its
 * own.  A derivation is given as its items, in postfix order.  Nothing
 * allocates.  Every call fails with XTCE_DYN_STATUS_ARGUMENT and
 * XTCE_DYN_ERROR_FOREIGN for a handle that isn't the mission's. */

/* A verifier's stage: an XTCE_DYN_STAGE_ constant, in the schema's order
 * of a VerifierSet's elements. */
typedef int32_t xtce_dyn_stage;

/* TransferredToRangeVerifier. */
#define XTCE_DYN_STAGE_TRANSFERRED_TO_RANGE 0
/* SentFromRangeVerifier. */
#define XTCE_DYN_STAGE_SENT_FROM_RANGE 1
/* ReceivedVerifier. */
#define XTCE_DYN_STAGE_RECEIVED 2
/* AcceptedVerifier. */
#define XTCE_DYN_STAGE_ACCEPTED 3
/* QueuedVerifier. */
#define XTCE_DYN_STAGE_QUEUED 4
/* ExecutionVerifier. */
#define XTCE_DYN_STAGE_EXECUTION 5
/* CompleteVerifier. */
#define XTCE_DYN_STAGE_COMPLETE 6
/* FailedVerifier. */
#define XTCE_DYN_STAGE_FAILED 7

/* How a verifier's window of checking is given: an XTCE_DYN_WINDOW_
 * constant. */
typedef int32_t xtce_dyn_window;

/* A CheckWindow: durations, from what `relative_to` says. */
#define XTCE_DYN_WINDOW_TIMES 0
/* CheckWindowAlgorithms: the algorithms that give when checking starts
 * and stops, their names and their inputs. */
#define XTCE_DYN_WINDOW_ALGORITHMS 1

/* Which end of a verifier's window: an XTCE_DYN_CHECK_ constant, in the
 * schema's order of CheckWindowAlgorithms' elements, which CheckWindow's
 * attributes follow too. */
typedef int32_t xtce_dyn_check;

/* StartCheck, which gives when checking starts, or a CheckWindow's
 * timeToStartChecking. */
#define XTCE_DYN_CHECK_START 0
/* StopTime, which gives when it stops, or a CheckWindow's
 * timeToStopChecking. */
#define XTCE_DYN_CHECK_STOP 1

/* What an input of a custom algorithm is, as its InputSet gives it: an
 * XTCE_DYN_ALGORITHM_INPUT_ constant, in the order the Rust codec's
 * AlgorithmInput gives them. */
typedef int32_t xtce_dyn_algorithm_input_kind;

/* An InputParameterInstanceRef: `parameter`, with the texts
 * XTCE_DYN_TEXT_PARAMETER and _PATH. */
#define XTCE_DYN_ALGORITHM_INPUT_PARAMETER 0
/* A Constant: its value, as written, is the text XTCE_DYN_TEXT_VALUE. */
#define XTCE_DYN_ALGORITHM_INPUT_CONSTANT 1

/* What a CheckWindow's times count from: an XTCE_DYN_RELATIVE_ constant,
 * in the schema's order of timeWindowIsRelativeTo's values. */
typedef int32_t xtce_dyn_relative;

/* Nothing: the window is given by algorithms. */
#define XTCE_DYN_RELATIVE_NONE 0
/* commandRelease. */
#define XTCE_DYN_RELATIVE_COMMAND_RELEASE 1
/* timeLastVerifierPassed. */
#define XTCE_DYN_RELATIVE_TIME_LAST_VERIFIER_PASSED 2

/* How an execution verifier gives how far a command has got: an
 * XTCE_DYN_PERCENT_ constant. */
typedef int32_t xtce_dyn_percent;

/* It gives none. */
#define XTCE_DYN_PERCENT_NONE 0
/* A fixed percentage, in `percent_fixed`. */
#define XTCE_DYN_PERCENT_FIXED 1
/* A parameter's value, `percent_parameter`, times `slope`, plus
 * `intercept`. */
#define XTCE_DYN_PERCENT_PARAMETER 2

/* What a node of a condition is: an XTCE_DYN_CONDITION_ constant, in the
 * order the Rust codec's Condition gives them. */
typedef int32_t xtce_dyn_condition_kind;

/* A parameter, `left`, compared by `op` with a value or another
 * parameter, as `operand` says. */
#define XTCE_DYN_CONDITION_COMPARE 0
/* Holds when all of its children do. */
#define XTCE_DYN_CONDITION_ALL 1
/* Holds when any of its children does. */
#define XTCE_DYN_CONDITION_ANY 2
/* A verifier's ContainerRef: the container's name is its text
 * XTCE_DYN_TEXT_NAME. */
#define XTCE_DYN_CONDITION_CONTAINER 3
/* A verifier's ParameterValueChange: the parameter, `left`, and the change
 * in its value that passes the verifier, `delta`. */
#define XTCE_DYN_CONDITION_CHANGE 4
/* A CustomAlgorithm, which the application evaluates: its name is its
 * text XTCE_DYN_TEXT_NAME, and its `inputs` are given by the matching
 * _condition_input function. */
#define XTCE_DYN_CONDITION_ALGORITHM 5

/* A comparison's operator: an XTCE_DYN_OP_ constant, in the schema's order
 * of ComparisonOperatorsType's values. */
typedef int32_t xtce_dyn_op;

/* None: the node isn't a comparison. */
#define XTCE_DYN_OP_NONE 0
/* ==. */
#define XTCE_DYN_OP_EQ 1
/* !=. */
#define XTCE_DYN_OP_NE 2
/* <. */
#define XTCE_DYN_OP_LT 3
/* <=. */
#define XTCE_DYN_OP_LE 4
/* >. */
#define XTCE_DYN_OP_GT 5
/* >=. */
#define XTCE_DYN_OP_GE 6

/* What a comparison compares its parameter with: an XTCE_DYN_OPERAND_
 * constant. */
typedef int32_t xtce_dyn_operand;

/* Nothing: the node isn't a comparison. */
#define XTCE_DYN_OPERAND_NONE 0
/* A value, as written: the text XTCE_DYN_TEXT_VALUE. */
#define XTCE_DYN_OPERAND_VALUE 1
/* Another parameter's value, `right`. */
#define XTCE_DYN_OPERAND_PARAMETER 2

/* A significance's consequenceLevel: an XTCE_DYN_LEVEL_ constant, in the
 * schema's order of its values.  No meaning is attached to it
 * (contradictory 63). */
typedef int32_t xtce_dyn_level;

/* normal, which is also the level when none is given. */
#define XTCE_DYN_LEVEL_NORMAL 0
/* vital. */
#define XTCE_DYN_LEVEL_VITAL 1
/* critical. */
#define XTCE_DYN_LEVEL_CRITICAL 2
/* forbidden. */
#define XTCE_DYN_LEVEL_FORBIDDEN 3
/* user1. */
#define XTCE_DYN_LEVEL_USER1 4
/* user2. */
#define XTCE_DYN_LEVEL_USER2 5

/* A stage of a command's verification, as an Interlock's
 * verificationToWaitFor, a parameter to set's setOnVerification and an
 * alarm suspension's verifierToTriggerOn name it: an
 * XTCE_DYN_VERIFICATION_ constant, in the schema's order of
 * VerifierEnumerationType's values.  The XTCE_DYN_STAGE_ codes, which name
 * a VerifierSet's elements, have no code for release. */
typedef int32_t xtce_dyn_verification;

/* release. */
#define XTCE_DYN_VERIFICATION_RELEASE 0
/* transferredToRange. */
#define XTCE_DYN_VERIFICATION_TRANSFERRED_TO_RANGE 1
/* sentFromRange. */
#define XTCE_DYN_VERIFICATION_SENT_FROM_RANGE 2
/* received. */
#define XTCE_DYN_VERIFICATION_RECEIVED 3
/* accepted. */
#define XTCE_DYN_VERIFICATION_ACCEPTED 4
/* queued. */
#define XTCE_DYN_VERIFICATION_QUEUED 5
/* executing. */
#define XTCE_DYN_VERIFICATION_EXECUTING 6
/* complete. */
#define XTCE_DYN_VERIFICATION_COMPLETE 7
/* failed. */
#define XTCE_DYN_VERIFICATION_FAILED 8

/* What gives a parameter to set its value: an XTCE_DYN_SET_ constant, in
 * the order the Rust codec's SetValue gives them. */
typedef int32_t xtce_dyn_set_kind;

/* A NewValue, as written: the text XTCE_DYN_TEXT_VALUE. */
#define XTCE_DYN_SET_VALUE 0
/* A Derivation: a postfix expression, whose items
 * xtce_dyn_parameter_to_set_postfix gives. */
#define XTCE_DYN_SET_DERIVATION 1

/* When a parameter to set whose setOnVerification is failed is made, as
 * --resolve-open set-on-failed (undefined 154) and
 * set-on-failed-unverified (undefined 155) read it: an
 * XTCE_DYN_FAILED_WHEN_ constant, in the order the Rust codec's FailedWhen
 * gives them; codes are only ever added after the last. */
typedef int32_t xtce_dyn_failed_when;

/* When the command's FailedVerifier passes
 * (set-on-failed:failed-verifier). */
#define XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER 0
/* Whenever the command's verification ends failed
 * (set-on-failed:any-failure).  Reserved: that reading isn't built yet,
 * and no parameter to set has this code. */
#define XTCE_DYN_FAILED_WHEN_ANY_FAILURE 1
/* Never, the command having no FailedVerifier
 * (set-on-failed-unverified:never). */
#define XTCE_DYN_FAILED_WHEN_NEVER 2
/* At the command's release, and not again if it then fails, the command
 * having no FailedVerifier (set-on-failed-unverified:assumed). */
#define XTCE_DYN_FAILED_WHEN_AT_RELEASE 3

/* What an item of a derivation is: an XTCE_DYN_POSTFIX_ constant, in the
 * schema's order of ArgumentMathOperationType's elements. */
typedef int32_t xtce_dyn_postfix_kind;

/* A ValueOperand, as written: the text XTCE_DYN_TEXT_VALUE. */
#define XTCE_DYN_POSTFIX_VALUE 0
/* A ThisParameterOperand: the value of the parameter being set. */
#define XTCE_DYN_POSTFIX_THIS 1
/* An Operator, as the schema names it: the text XTCE_DYN_TEXT_OPERATOR. */
#define XTCE_DYN_POSTFIX_OPERATOR 2
/* A ParameterInstanceRefOperand: `parameter`, with the texts
 * XTCE_DYN_TEXT_PARAMETER and _PATH. */
#define XTCE_DYN_POSTFIX_PARAMETER 3
/* An ArgumentInstanceRefOperand: the text XTCE_DYN_TEXT_ARGUMENT. */
#define XTCE_DYN_POSTFIX_ARGUMENT 4

/* Which text of a verifier, a significance, a condition's node, a
 * transmission constraint, an Interlock, a parameter to set, an item of its
 * derivation, an alarm suspension, a Unit, a SpaceSystem, an AncillaryData
 * or an algorithm to write: an XTCE_DYN_TEXT_
 * constant, a verifier's first, then a significance's, then a node's, each
 * in the order of its fields, then those the others add, in the same way;
 * codes are only ever added after the last.  A text the object may lack,
 * such as a verifier's name, is empty when it lacks it. */
typedef int32_t xtce_dyn_text;

/* A verifier's name; a container's or algorithm's node's name; an
 * algorithm's input's name; a container's Checksum's name. */
#define XTCE_DYN_TEXT_NAME 0
/* The qualified name of the meta-command that gives a verifier, a
 * significance, a transmission constraint, an Interlock, a parameter to
 * set, an alarm suspension or an included container's argument
 * assignment. */
#define XTCE_DYN_TEXT_BY 1
/* When a verifier's checking starts: a CheckWindow's timeToStartChecking,
 * as written (an xs:duration), or the name of its start's algorithm. */
#define XTCE_DYN_TEXT_START 2
/* When a verifier's checking stops: a CheckWindow's timeToStopChecking, or
 * the name of its stop's algorithm. */
#define XTCE_DYN_TEXT_STOP 3
/* The qualified name of the parameter of a complete or failed verifier's
 * ReturnParmRef. */
#define XTCE_DYN_TEXT_RETURNS_PARAMETER 4
/* The members and indexes after that parameter's name, as `.Member[2]`. */
#define XTCE_DYN_TEXT_RETURNS_PATH 5
/* The qualified name of the parameter an execution verifier's
 * PercentComplete reads. */
#define XTCE_DYN_TEXT_PERCENT_PARAMETER 6
/* The members and indexes after that parameter's name. */
#define XTCE_DYN_TEXT_PERCENT_PATH 7
/* A significance's reasonForWarning; empty when not given, which its
 * xtce_dyn_significance_info's has_reason tells from one given empty. */
#define XTCE_DYN_TEXT_REASON 8
/* The qualified name of the SpaceSystem a significance puts at risk. */
#define XTCE_DYN_TEXT_AT_RISK 9
/* The qualified name of the parameter a comparison compares, or whose
 * change a change's node checks. */
#define XTCE_DYN_TEXT_LEFT_PARAMETER 10
/* The members and indexes after that parameter's name. */
#define XTCE_DYN_TEXT_LEFT_PATH 11
/* The value a comparison compares it with, as written; a parameter to set's
 * NewValue, a derivation's ValueOperand, an algorithm's Constant input's
 * value, or an included container's argument assignment's argumentValue. */
#define XTCE_DYN_TEXT_VALUE 12
/* The qualified name of the parameter a comparison compares it with. */
#define XTCE_DYN_TEXT_RIGHT_PARAMETER 13
/* The members and indexes after that parameter's name. */
#define XTCE_DYN_TEXT_RIGHT_PATH 14
/* A transmission constraint's timeOut, as written (an xs:duration). */
#define XTCE_DYN_TEXT_TIME_OUT 15
/* The qualified name of the SpaceSystem whose next command an Interlock
 * holds back. */
#define XTCE_DYN_TEXT_SCOPE 16
/* The qualified name of the parameter a parameter to set sets, an item of
 * its derivation reads, an alarm suspension suspends the alarms of, or an
 * algorithm's input reads. */
#define XTCE_DYN_TEXT_PARAMETER 17
/* The members and indexes after that parameter's name. */
#define XTCE_DYN_TEXT_PATH 18
/* An operator of a derivation, as the schema names it, such as +. */
#define XTCE_DYN_TEXT_OPERATOR 19
/* The name of the argument an item of a derivation reads, or that an
 * included container's argument assignment assigns, through the
 * includes. */
#define XTCE_DYN_TEXT_ARGUMENT 20
/* An alarm suspension's suspenseTime, as written (an xs:duration). */
#define XTCE_DYN_TEXT_TIME 21
/* A Unit's text content, as written, such as m (xtce_dyn_unit_text). */
#define XTCE_DYN_TEXT_UNIT 22
/* A Unit's factor, as written, or 1, the schema's default, when not
 * given. */
#define XTCE_DYN_TEXT_FACTOR 23
/* A Unit's description; empty when not given, which its
 * xtce_dyn_unit_info's has_description tells from one given empty. */
#define XTCE_DYN_TEXT_DESCRIPTION 24
/* A SpaceSystem's Header's classification, NotClassified, the schema's
 * default, where the Header leaves it out; empty where the SpaceSystem has
 * no Header, which its xtce_dyn_space_system_info's has_classification
 * tells (xtce_dyn_space_system_text). */
#define XTCE_DYN_TEXT_CLASSIFICATION 25
/* A SpaceSystem's assetType, as written, or unknown, the schema's
 * default. */
#define XTCE_DYN_TEXT_ASSET_TYPE 26
/* An AncillaryData's name (xtce_dyn_ancillary_text). */
#define XTCE_DYN_TEXT_ANCILLARY_NAME 27
/* An AncillaryData's text content, as written. */
#define XTCE_DYN_TEXT_ANCILLARY_VALUE 28
/* An AncillaryData's mimeType, as written, or text/plain, the schemas'
 * default. */
#define XTCE_DYN_TEXT_MIME_TYPE 29
/* An AncillaryData's href; empty when not given, which its
 * xtce_dyn_ancillary_info's has_href tells from one given empty. */
#define XTCE_DYN_TEXT_HREF 30
/* An algorithm's AlgorithmText's language, as written, or pseudo, the
 * schemas' default; empty where it has no AlgorithmText
 * (xtce_dyn_algorithm_text). */
#define XTCE_DYN_TEXT_LANGUAGE 31
/* An algorithm's AlgorithmText's text content, as written; empty where it
 * has no AlgorithmText. */
#define XTCE_DYN_TEXT_ALGORITHM_TEXT 32

/* The numbers of a reference to a parameter that a condition, a
 * ReturnParmRef, a PercentComplete or a derivation reads, or that a
 * parameter to set or an alarm suspension names; its name and path are
 * texts. */
typedef struct xtce_dyn_param_ref {
	/* Which instance: 0 the latest, -1 the one before, and so on. */
	int64_t instance;
	/* Whether its calibrated value is read, rather than its raw
	 * value. */
	bool calibrated;
} xtce_dyn_param_ref;

/* One verifier of a meta-command: its numbers.  Its texts are written by
 * xtce_dyn_verifier_text, its argument restrictions by
 * xtce_dyn_verifier_argument, and the nodes of its condition by
 * xtce_dyn_verifier_condition. */
typedef struct xtce_dyn_verifier_info {
	/* Its stage: an XTCE_DYN_STAGE_ code. */
	xtce_dyn_stage stage;
	/* The number of nodes of its condition, 1 or more. */
	size_t conditions;
	/* How its window of checking is given: an XTCE_DYN_WINDOW_
	 * code. */
	xtce_dyn_window window;
	/* Whether a CheckWindow gives when checking starts: its
	 * timeToStartChecking, or PT0S where it has none under
	 * --resolve-open check-window-start:window-origin. */
	bool has_start;
	/* What a CheckWindow's times count from: an XTCE_DYN_RELATIVE_
	 * code, XTCE_DYN_RELATIVE_NONE for algorithms. */
	xtce_dyn_relative relative_to;
	/* The number of its argument restrictions: 0 when it applies for
	 * every value. */
	size_t arguments;
	/* Whether a complete or failed verifier gives a ReturnParmRef. */
	bool has_returns;
	/* That ReturnParmRef's numbers; zero when there is none. */
	xtce_dyn_param_ref returns;
	/* How an execution verifier gives how far the command has got: an
	 * XTCE_DYN_PERCENT_ code. */
	xtce_dyn_percent percent;
	/* A fixed percentage; 0 for the others. */
	double percent_fixed;
	/* The numbers of the parameter whose value gives the percentage;
	 * zero for the others. */
	xtce_dyn_param_ref percent_parameter;
	/* The parameter's slope, 1 when not given; 0 for the others. */
	double slope;
	/* The parameter's intercept, 0 when not given or for the
	 * others. */
	double intercept;
	/* The number of inputs of CheckWindowAlgorithms' StartCheck,
	 * given by xtce_dyn_verifier_window_input; 0 for a CheckWindow. */
	size_t start_inputs;
	/* The number of inputs of its StopTime; 0 for a CheckWindow. */
	size_t stop_inputs;
} xtce_dyn_verifier_info;

/* One significance of a meta-command: its numbers.  Its texts are written
 * by xtce_dyn_significance_text, and the nodes of its context's condition
 * by xtce_dyn_significance_condition. */
typedef struct xtce_dyn_significance_info {
	/* Its consequenceLevel: an XTCE_DYN_LEVEL_ code. */
	xtce_dyn_level level;
	/* Whether it holds in a context, rather than being a default. */
	bool has_context;
	/* Whether its reasonForWarning is given: the text
	 * XTCE_DYN_TEXT_REASON gives is empty both when it is given empty
	 * and when it isn't given, and this tells the two apart. */
	bool has_reason;
	/* The number of nodes of its context's condition; 0 for a
	 * default. */
	size_t conditions;
	/* Whether the commanding system must have it confirmed before it
	 * sends the command, as --resolve-open significance-confirm reads
	 * it: true under confirm-required, false under confirm-optional. */
	bool confirm_required;
} xtce_dyn_significance_info;

/* One node of a condition, as xtce_dyn_verifier_condition and
 * xtce_dyn_significance_condition give it: its numbers.  Its texts are
 * written by the matching _condition_text function. */
typedef struct xtce_dyn_condition_info {
	/* What it is: an XTCE_DYN_CONDITION_ code. */
	xtce_dyn_condition_kind kind;
	/* How many children it has, the nodes that follow it in
	 * pre-order: 0 for any but XTCE_DYN_CONDITION_ALL and _ANY. */
	size_t children;
	/* The numbers of the parameter a comparison compares, or whose
	 * change a change's node checks; zero for the others. */
	xtce_dyn_param_ref left;
	/* A comparison's operator: an XTCE_DYN_OP_ code, XTCE_DYN_OP_NONE
	 * for the others. */
	xtce_dyn_op op;
	/* What a comparison compares with: an XTCE_DYN_OPERAND_ code,
	 * XTCE_DYN_OPERAND_NONE for the others. */
	xtce_dyn_operand operand;
	/* The numbers of the parameter compared with, for
	 * XTCE_DYN_OPERAND_PARAMETER; zero for the others. */
	xtce_dyn_param_ref right;
	/* The change a change's node looks for; 0 for the others. */
	double delta;
	/* The number of inputs an algorithm's node gives its algorithm,
	 * given by the matching _condition_input function; 0 for the
	 * others. */
	size_t inputs;
} xtce_dyn_condition_info;

/* One input of a custom algorithm, as its InputSet gives it: its numbers.
 * Its texts are written by the matching _input_text function:
 * XTCE_DYN_TEXT_NAME, its name (its inputName, else the parameter's name,
 * or a Constant's constantName); XTCE_DYN_TEXT_PARAMETER and _PATH, the
 * parameter it reads; XTCE_DYN_TEXT_VALUE, a Constant's value. */
typedef struct xtce_dyn_algorithm_input_info {
	/* What it is: an XTCE_DYN_ALGORITHM_INPUT_ code. */
	xtce_dyn_algorithm_input_kind kind;
	/* The numbers of the parameter it reads; zero for a Constant. */
	xtce_dyn_param_ref parameter;
} xtce_dyn_algorithm_input_info;

/* One transmission constraint of a meta-command: its numbers.  Its texts
 * are written by xtce_dyn_constraint_text, its argument restrictions by
 * xtce_dyn_constraint_argument, and the nodes of its condition by
 * xtce_dyn_constraint_condition. */
typedef struct xtce_dyn_constraint_info {
	/* The number of nodes of its condition, 1 or more. */
	size_t conditions;
	/* The number of its argument restrictions: 0 when it applies
	 * whatever the arguments. */
	size_t arguments;
	/* Whether it gives a timeOut, the text XTCE_DYN_TEXT_TIME_OUT. */
	bool has_time_out;
	/* Whether it may be suspended. */
	bool suspendable;
	/* Whether the command is held until the condition is true
	 * (--resolve-open constraint-sense:send-when-true), rather than
	 * while it is true (constraint-sense:block-when-true). */
	bool send_when_true;
} xtce_dyn_constraint_info;

/* A meta-command's Interlock: its numbers.  Its texts are written by
 * xtce_dyn_interlock_text. */
typedef struct xtce_dyn_interlock_info {
	/* Its verificationToWaitFor: an XTCE_DYN_VERIFICATION_ code,
	 * XTCE_DYN_VERIFICATION_COMPLETE when not given. */
	xtce_dyn_verification wait_for;
	/* Whether it gives a verificationProgressPercentage. */
	bool has_percent;
	/* That percentage; 0 when not given. */
	double percent;
	/* Whether it may be suspended. */
	bool suspendable;
} xtce_dyn_interlock_info;

/* One parameter to set of a meta-command: its numbers.  Its texts are
 * written by xtce_dyn_parameter_to_set_text, and the items of its
 * derivation by xtce_dyn_parameter_to_set_postfix. */
typedef struct xtce_dyn_parameter_to_set_info {
	/* The numbers of the parameter it sets. */
	xtce_dyn_param_ref parameter;
	/* What gives the value: an XTCE_DYN_SET_ code. */
	xtce_dyn_set_kind value;
	/* The number of items of its derivation, in postfix order; 0 for a
	 * NewValue. */
	size_t postfix;
	/* Its setOnVerification: an XTCE_DYN_VERIFICATION_ code,
	 * XTCE_DYN_VERIFICATION_COMPLETE when not given. */
	xtce_dyn_verification set_on;
	/* Whether failed_when applies: true only for a setOnVerification
	 * of XTCE_DYN_VERIFICATION_FAILED. */
	bool has_failed_when;
	/* When it is made, for a setOnVerification of failed: an
	 * XTCE_DYN_FAILED_WHEN_ code; 0 when has_failed_when is false. */
	xtce_dyn_failed_when failed_when;
	/* Whether the program is to check the parameter's alarm when it sets
	 * the value, as --resolve-open command-alarm-check:on-set reads XTCE
	 * (undefined 153). */
	bool check_alarm;
} xtce_dyn_parameter_to_set_info;

/* One item of a parameter to set's derivation: its numbers.  Its texts are
 * written by xtce_dyn_parameter_to_set_postfix_text. */
typedef struct xtce_dyn_postfix_info {
	/* What it is: an XTCE_DYN_POSTFIX_ code. */
	xtce_dyn_postfix_kind kind;
	/* The numbers of the parameter a ParameterInstanceRefOperand reads;
	 * zero for the others. */
	xtce_dyn_param_ref parameter;
} xtce_dyn_postfix_info;

/* One alarm suspension of a meta-command: its numbers.  Its texts are
 * written by xtce_dyn_alarm_suspension_text. */
typedef struct xtce_dyn_suspension_info {
	/* The numbers of the parameter whose alarms it suspends. */
	xtce_dyn_param_ref parameter;
	/* Its verifierToTriggerOn: an XTCE_DYN_VERIFICATION_ code,
	 * XTCE_DYN_VERIFICATION_RELEASE when not given. */
	xtce_dyn_verification trigger_on;
} xtce_dyn_suspension_info;

/* A length of time an XTCE document gives as an xs:duration: a
 * CheckWindow's times, a transmission constraint's timeOut or an alarm
 * suspension's suspenseTime, read into its parts exactly.  Its text, as
 * written, is the owner's text: XTCE_DYN_TEXT_START, _STOP, _TIME_OUT or
 * _TIME. */
typedef struct xtce_dyn_duration {
	/* Whether it is negative: written with a leading -. */
	bool negative;
	/* Its years, 0 when not given. */
	uint64_t years;
	/* Its months, 0 when not given. */
	uint64_t months;
	/* Its days, 0 when not given. */
	uint64_t days;
	/* Its hours, 0 when not given. */
	uint64_t hours;
	/* Its minutes, 0 when not given. */
	uint64_t minutes;
	/* Its whole seconds, 0 when not given. */
	uint64_t seconds;
	/* The fraction of its seconds, in nanoseconds, below
	 * 1,000,000,000. */
	uint32_t nanoseconds;
	/* Whether its length is fixed: it has no years, months or days,
	 * whose length XTCE leaves to the system (incomplete 4). */
	bool fixed;
	/* Its length's whole seconds, where fixed; 0 otherwise.  Negative
	 * for a negative duration. */
	int64_t fixed_seconds;
	/* Its length's nanoseconds past those, where fixed, with the sign
	 * of fixed_seconds, as protobuf's Duration has them; 0
	 * otherwise. */
	int32_t fixed_nanoseconds;
} xtce_dyn_duration;

/** Gives how many verifiers a meta-command has: its bases' combined with
 * its own as --resolve-open verifier-inheritance reads them.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_verifier_count(const xtce_dyn_mission* m, xtce_dyn_node h);

/** Gives the numbers of one of a meta-command's verifiers, which are in
 * the schema's order of stages.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The verifier's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_VERIFIER past the last verifier;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             stage this interface doesn't know. */
xtce_dyn_result xtce_dyn_verifier(const xtce_dyn_mission* m,
				  xtce_dyn_node h, size_t i,
				  xtce_dyn_verifier_info* out);

/** Writes one of the texts of one of a meta-command's verifiers; called
 * as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _BY, _START, _STOP,
 *               _RETURNS_PARAMETER, _RETURNS_PATH, _PERCENT_PARAMETER or
 *               _PERCENT_PATH.
 * @param buf    Where the text goes, empty if the verifier lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_VERIFIER, or XTCE_DYN_ERROR_NO_TEXT for
 *               a `which` that isn't a verifier's. */
xtce_dyn_result xtce_dyn_verifier_text(const xtce_dyn_mission* m,
				       xtce_dyn_node h, size_t i,
				       xtce_dyn_text which,
				       xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_verifier_text(m, h, i, which, buf, cap, len)        \
	xtce_dyn_verifier_text((m), (h), (i), (which),               \
			       XTCE_MUTN_(buf, cap), (len))

/** Writes one of a verifier's argument restrictions: an argument, and the
 * value, as written, for which the verifier applies; called as (m, h, i,
 * j, name, name_cap, name_len, value, value_cap, value_len).
 *
 * @param m          The mission.
 * @param h          The meta-command.
 * @param i          The verifier's place.
 * @param j          The restriction's place.
 * @param name       Where the argument's name goes.
 * @param name_len   Where the bytes the name takes go, without its NUL,
 *                   or NULL.
 * @param value      Where the value goes.
 * @param value_len  Where the bytes the value takes go, or NULL.
 * @return           Success; XTCE_DYN_STATUS_ARGUMENT with
 *                   XTCE_DYN_ERROR_NO_VERIFIER, or
 *                   XTCE_DYN_ERROR_NO_RESTRICTION past the last
 *                   restriction. */
xtce_dyn_result xtce_dyn_verifier_argument(const xtce_dyn_mission* m,
					   xtce_dyn_node h, size_t i,
					   size_t j, xtce_bytes_mut name,
					   size_t* name_len,
					   xtce_bytes_mut value,
					   size_t* value_len);
#define xtce_dyn_verifier_argument(m, h, i, j, name, name_cap, name_len,  \
				   value, value_cap, value_len)            \
	xtce_dyn_verifier_argument((m), (h), (i), (j),                    \
				   XTCE_MUTN_(name, name_cap), (name_len), \
				   XTCE_MUTN_(value, value_cap),           \
				   (value_len))

/** Gives the numbers of a node of a verifier's condition.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The verifier's place.
 * @param k    The node's place in pre-order: 0 for the root, below the
 *             verifier's `conditions`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_VERIFIER, or XTCE_DYN_ERROR_NO_CONDITION
 *             past the last node; XTCE_DYN_STATUS_INTERNAL with
 *             XTCE_DYN_ERROR_UNKNOWN for an operator this interface
 *             doesn't know. */
xtce_dyn_result xtce_dyn_verifier_condition(const xtce_dyn_mission* m,
					    xtce_dyn_node h, size_t i,
					    size_t k,
					    xtce_dyn_condition_info* out);

/** Writes one of the texts of a node of a verifier's condition; called as
 * (m, h, i, k, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param k      The node's place in pre-order.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _LEFT_PARAMETER,
 *               _LEFT_PATH, _VALUE, _RIGHT_PARAMETER or _RIGHT_PATH.
 * @param buf    Where the text goes, empty if the node lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_VERIFIER, XTCE_DYN_ERROR_NO_CONDITION,
 *               or XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               node's. */
xtce_dyn_result xtce_dyn_verifier_condition_text(const xtce_dyn_mission* m,
						 xtce_dyn_node h, size_t i,
						 size_t k, xtce_dyn_text which,
						 xtce_bytes_mut buf,
						 size_t* len);
#define xtce_dyn_verifier_condition_text(m, h, i, k, which, buf, cap, len) \
	xtce_dyn_verifier_condition_text((m), (h), (i), (k), (which),      \
					 XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of one of the inputs of an algorithm's node of a
 * verifier's condition.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The verifier's place.
 * @param k    The node's place in pre-order.
 * @param j    The input's place, below the node's `inputs`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_VERIFIER, XTCE_DYN_ERROR_NO_CONDITION, or
 *             XTCE_DYN_ERROR_NO_ALGORITHM_INPUT past the node's last
 *             input. */
xtce_dyn_result xtce_dyn_verifier_condition_input(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_algorithm_input_info* out);

/** Writes one of the texts of one of the inputs of an algorithm's node of
 * a verifier's condition; called as (m, h, i, k, j, which, buf,
 * cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param k      The node's place in pre-order.
 * @param j      The input's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _PARAMETER, _PATH or
 *               _VALUE.
 * @param buf    Where the text goes, empty if the input lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_VERIFIER, XTCE_DYN_ERROR_NO_CONDITION,
 *               XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               input's. */
xtce_dyn_result xtce_dyn_verifier_condition_input_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_verifier_condition_input_text(m, h, i, k, j, which, buf, \
	cap, len)                                                    \
	xtce_dyn_verifier_condition_input_text((m), (h), (i), (k), (j),   \
		(which), XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of one of the inputs of one of a verifier's
 * CheckWindowAlgorithms.
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param check  Which algorithm: an XTCE_DYN_CHECK_ code.
 * @param j      The input's place, below the verifier's `start_inputs`
 *               or `stop_inputs`.
 * @param out    Where its numbers go, or NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_VERIFIER, or
 *               XTCE_DYN_ERROR_NO_ALGORITHM_INPUT past the last input,
 *               for a CheckWindow, or for a `check` that isn't known. */
xtce_dyn_result xtce_dyn_verifier_window_input(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i,
	xtce_dyn_check check, size_t j, xtce_dyn_algorithm_input_info* out);

/** Writes one of the texts of one of the inputs of one of a verifier's
 * CheckWindowAlgorithms; called as (m, h, i, check, j, which, buf, cap,
 * len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param check  Which algorithm: an XTCE_DYN_CHECK_ code.
 * @param j      The input's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _PARAMETER, _PATH or
 *               _VALUE.
 * @param buf    Where the text goes, empty if the input lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_VERIFIER,
 *               XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               input's. */
xtce_dyn_result xtce_dyn_verifier_window_input_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i,
	xtce_dyn_check check, size_t j, xtce_dyn_text which,
	xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_verifier_window_input_text(m, h, i, check, j, which, buf, \
	cap, len)                                                         \
	xtce_dyn_verifier_window_input_text((m), (h), (i), (check), (j),   \
		(which), XTCE_MUTN_(buf, cap), (len))

/** Gives how many significances a meta-command has in force, as the
 * Element Description's Table 4-20 gives them: its DefaultSignificance,
 * else its nearest base's, then each ContextSignificance, its own and then
 * each base's in turn.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_significance_count(const xtce_dyn_mission* m,
				   xtce_dyn_node h);

/** Gives the numbers of one of a meta-command's significances.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The significance's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_SIGNIFICANCE past the last significance;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             level this interface doesn't know. */
xtce_dyn_result xtce_dyn_significance(const xtce_dyn_mission* m,
				      xtce_dyn_node h, size_t i,
				      xtce_dyn_significance_info* out);

/** Writes one of the texts of one of a meta-command's significances;
 * called as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The significance's place.
 * @param which  Which text: XTCE_DYN_TEXT_BY, _REASON or _AT_RISK.
 * @param buf    Where the text goes, empty if the significance lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_SIGNIFICANCE, or XTCE_DYN_ERROR_NO_TEXT
 *               for a `which` that isn't a significance's. */
xtce_dyn_result xtce_dyn_significance_text(const xtce_dyn_mission* m,
					   xtce_dyn_node h, size_t i,
					   xtce_dyn_text which,
					   xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_significance_text(m, h, i, which, buf, cap, len)    \
	xtce_dyn_significance_text((m), (h), (i), (which),           \
				   XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of a node of the condition of a significance's
 * context.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The significance's place.
 * @param k    The node's place in pre-order: 0 for the root, below the
 *             significance's `conditions`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_SIGNIFICANCE, or
 *             XTCE_DYN_ERROR_NO_CONDITION past the last node or for a
 *             significance with no context; XTCE_DYN_STATUS_INTERNAL
 *             with XTCE_DYN_ERROR_UNKNOWN for an operator this interface
 *             doesn't know. */
xtce_dyn_result xtce_dyn_significance_condition(const xtce_dyn_mission* m,
						xtce_dyn_node h, size_t i,
						size_t k,
						xtce_dyn_condition_info* out);

/** Writes one of the texts of a node of the condition of a significance's
 * context; called as (m, h, i, k, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The significance's place.
 * @param k      The node's place in pre-order.
 * @param which  Which text, as xtce_dyn_verifier_condition_text takes.
 * @param buf    Where the text goes, empty if the node lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_SIGNIFICANCE,
 *               XTCE_DYN_ERROR_NO_CONDITION, or XTCE_DYN_ERROR_NO_TEXT for
 *               a `which` that isn't a node's. */
xtce_dyn_result xtce_dyn_significance_condition_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_significance_condition_text(m, h, i, k, which, buf, cap, \
					     len)                         \
	xtce_dyn_significance_condition_text((m), (h), (i), (k), (which), \
					     XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of one of the inputs of an algorithm's node of a
 * significance's condition's context.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The significance's place.
 * @param k    The node's place in pre-order.
 * @param j    The input's place, below the node's `inputs`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_SIGNIFICANCE, XTCE_DYN_ERROR_NO_CONDITION, or
 *             XTCE_DYN_ERROR_NO_ALGORITHM_INPUT past the node's last
 *             input. */
xtce_dyn_result xtce_dyn_significance_condition_input(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_algorithm_input_info* out);

/** Writes one of the texts of one of the inputs of an algorithm's node of
 * a significance's condition's context; called as (m, h, i, k, j, which, buf,
 * cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The significance's place.
 * @param k      The node's place in pre-order.
 * @param j      The input's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _PARAMETER, _PATH or
 *               _VALUE.
 * @param buf    Where the text goes, empty if the input lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_SIGNIFICANCE, XTCE_DYN_ERROR_NO_CONDITION,
 *               XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               input's. */
xtce_dyn_result xtce_dyn_significance_condition_input_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_significance_condition_input_text(m, h, i, k, j, which, buf, \
	cap, len)                                                    \
	xtce_dyn_significance_condition_input_text((m), (h), (i), (k), (j),   \
		(which), XTCE_MUTN_(buf, cap), (len))

/** Gives which of a meta-command's significances holds when no context's
 * does, as the Green Book reads inheritance: its own DefaultSignificance,
 * else its nearest base's (incomplete 27).
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    Where its place among xtce_dyn_significance's goes, or
 *             NULL; untouched when there is none.
 * @param has  Where whether there is one goes, or NULL.
 * @return     Success, whether or not there is one. */
xtce_dyn_result xtce_dyn_default_significance(const xtce_dyn_mission* m,
					      xtce_dyn_node h, size_t* i,
					      bool* has);

/** Gives how many significances a meta-command has when no context's
 * holds: 0 or 1, the one xtce_dyn_default_significance gives, its own
 * DefaultSignificance, else its nearest base's, as the Element
 * Description's Table 4-20 settles inheritance (incomplete 27). It stays
 * for programs written when --resolve-open
 * significance-inheritance:additive could give more than one.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_default_significance_count(const xtce_dyn_mission* m,
					   xtce_dyn_node h);

/** Gives one of the significances a meta-command has when no context's
 * holds, as xtce_dyn_default_significance_count counts them, by its place
 * among xtce_dyn_significance's.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @param k  Which of them, from 0.
 * @param i  Where its place among xtce_dyn_significance's goes, or NULL.
 * @return   Success; XTCE_DYN_STATUS_ARGUMENT with XTCE_DYN_ERROR_FOREIGN
 *           for a handle that isn't the mission's, or with
 *           XTCE_DYN_ERROR_NO_SIGNIFICANCE past the last of them. */
xtce_dyn_result xtce_dyn_default_significance_at(const xtce_dyn_mission* m,
						 xtce_dyn_node h, size_t k,
						 size_t* i);

/** Gives how many transmission constraints a meta-command has, its own
 * and its bases', in the order --resolve-open sending-inheritance reads
 * (contradictory 90).
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_constraint_count(const xtce_dyn_mission* m, xtce_dyn_node h);

/** Gives the numbers of one of a meta-command's transmission constraints.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The constraint's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_CONSTRAINT past the last constraint. */
xtce_dyn_result xtce_dyn_constraint(const xtce_dyn_mission* m,
				    xtce_dyn_node h, size_t i,
				    xtce_dyn_constraint_info* out);

/** Writes one of the texts of one of a meta-command's transmission
 * constraints; called as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The constraint's place.
 * @param which  Which text: XTCE_DYN_TEXT_BY or _TIME_OUT.
 * @param buf    Where the text goes, empty if the constraint lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_CONSTRAINT, or XTCE_DYN_ERROR_NO_TEXT
 *               for a `which` that isn't a constraint's. */
xtce_dyn_result xtce_dyn_constraint_text(const xtce_dyn_mission* m,
					 xtce_dyn_node h, size_t i,
					 xtce_dyn_text which,
					 xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_constraint_text(m, h, i, which, buf, cap, len)      \
	xtce_dyn_constraint_text((m), (h), (i), (which),             \
				 XTCE_MUTN_(buf, cap), (len))

/** Writes one of a transmission constraint's argument restrictions: an
 * argument, and the value, as written, for which the constraint applies;
 * called as (m, h, i, j, name, name_cap, name_len, value, value_cap,
 * value_len).
 *
 * @param m          The mission.
 * @param h          The meta-command.
 * @param i          The constraint's place.
 * @param j          The restriction's place.
 * @param name       Where the argument's name goes.
 * @param name_len   Where the bytes the name takes go, without its NUL,
 *                   or NULL.
 * @param value      Where the value goes.
 * @param value_len  Where the bytes the value takes go, or NULL.
 * @return           Success; XTCE_DYN_STATUS_ARGUMENT with
 *                   XTCE_DYN_ERROR_NO_CONSTRAINT, or
 *                   XTCE_DYN_ERROR_NO_RESTRICTION past the last
 *                   restriction. */
xtce_dyn_result xtce_dyn_constraint_argument(const xtce_dyn_mission* m,
					     xtce_dyn_node h, size_t i,
					     size_t j, xtce_bytes_mut name,
					     size_t* name_len,
					     xtce_bytes_mut value,
					     size_t* value_len);
#define xtce_dyn_constraint_argument(m, h, i, j, name, name_cap,           \
				     name_len, value, value_cap,           \
				     value_len)                            \
	xtce_dyn_constraint_argument((m), (h), (i), (j),                   \
				     XTCE_MUTN_(name, name_cap), (name_len), \
				     XTCE_MUTN_(value, value_cap),           \
				     (value_len))

/** Gives the numbers of a node of a transmission constraint's condition.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The constraint's place.
 * @param k    The node's place in pre-order: 0 for the root, below the
 *             constraint's `conditions`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_CONSTRAINT, or XTCE_DYN_ERROR_NO_CONDITION
 *             past the last node; XTCE_DYN_STATUS_INTERNAL with
 *             XTCE_DYN_ERROR_UNKNOWN for an operator this interface
 *             doesn't know. */
xtce_dyn_result xtce_dyn_constraint_condition(const xtce_dyn_mission* m,
					      xtce_dyn_node h, size_t i,
					      size_t k,
					      xtce_dyn_condition_info* out);

/** Writes one of the texts of a node of a transmission constraint's
 * condition; called as (m, h, i, k, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The constraint's place.
 * @param k      The node's place in pre-order.
 * @param which  Which text, as xtce_dyn_verifier_condition_text takes.
 * @param buf    Where the text goes, empty if the node lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_CONSTRAINT, XTCE_DYN_ERROR_NO_CONDITION,
 *               or XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               node's. */
xtce_dyn_result xtce_dyn_constraint_condition_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_constraint_condition_text(m, h, i, k, which, buf, cap, \
					   len)                         \
	xtce_dyn_constraint_condition_text((m), (h), (i), (k), (which), \
					   XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of one of the inputs of an algorithm's node of a
 * transmission constraint's condition.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The constraint's place.
 * @param k    The node's place in pre-order.
 * @param j    The input's place, below the node's `inputs`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_CONSTRAINT, XTCE_DYN_ERROR_NO_CONDITION, or
 *             XTCE_DYN_ERROR_NO_ALGORITHM_INPUT past the node's last
 *             input. */
xtce_dyn_result xtce_dyn_constraint_condition_input(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_algorithm_input_info* out);

/** Writes one of the texts of one of the inputs of an algorithm's node of
 * a transmission constraint's condition; called as (m, h, i, k, j, which, buf,
 * cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The constraint's place.
 * @param k      The node's place in pre-order.
 * @param j      The input's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, _PARAMETER, _PATH or
 *               _VALUE.
 * @param buf    Where the text goes, empty if the input lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_CONSTRAINT, XTCE_DYN_ERROR_NO_CONDITION,
 *               XTCE_DYN_ERROR_NO_ALGORITHM_INPUT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               input's. */
xtce_dyn_result xtce_dyn_constraint_condition_input_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	size_t j, xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_constraint_condition_input_text(m, h, i, k, j, which, buf, \
	cap, len)                                                    \
	xtce_dyn_constraint_condition_input_text((m), (h), (i), (k), (j),   \
		(which), XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of a meta-command's Interlock: its own, or its
 * nearest base's (undefined 57).
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param out  Where its numbers go, or NULL; untouched when there is
 *             none.
 * @param has  Where whether there is one goes, or NULL.
 * @return     Success, whether or not there is one;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             stage this interface doesn't know. */
xtce_dyn_result xtce_dyn_interlock(const xtce_dyn_mission* m,
				   xtce_dyn_node h,
				   xtce_dyn_interlock_info* out, bool* has);

/** Writes one of the texts of a meta-command's Interlock; called as (m, h,
 * which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param which  Which text: XTCE_DYN_TEXT_BY or _SCOPE.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_INTERLOCK for a meta-command with none,
 *               or XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               Interlock's. */
xtce_dyn_result xtce_dyn_interlock_text(const xtce_dyn_mission* m,
					xtce_dyn_node h, xtce_dyn_text which,
					xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_interlock_text(m, h, which, buf, cap, len)          \
	xtce_dyn_interlock_text((m), (h), (which), XTCE_MUTN_(buf, cap), \
				(len))

/** Gives how many parameters to set a meta-command has: its bases'
 * combined with its own as --resolve-open parameter-to-set-inheritance
 * reads them.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_parameter_to_set_count(const xtce_dyn_mission* m,
				       xtce_dyn_node h);

/** Gives the numbers of one of a meta-command's parameters to set.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The parameter to set's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_PARAMETER_TO_SET past the last one;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             stage, or a time a parameter to set at failed is made,
 *             this interface doesn't know. */
xtce_dyn_result xtce_dyn_parameter_to_set(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i,
	xtce_dyn_parameter_to_set_info* out);

/** Writes one of the texts of one of a meta-command's parameters to set;
 * called as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The parameter to set's place.
 * @param which  Which text: XTCE_DYN_TEXT_BY, _PARAMETER, _PATH or
 *               _VALUE, the NewValue.
 * @param buf    Where the text goes, empty if the parameter to set lacks
 *               it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_PARAMETER_TO_SET, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               parameter to set's. */
xtce_dyn_result xtce_dyn_parameter_to_set_text(const xtce_dyn_mission* m,
					       xtce_dyn_node h, size_t i,
					       xtce_dyn_text which,
					       xtce_bytes_mut buf,
					       size_t* len);
#define xtce_dyn_parameter_to_set_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_parameter_to_set_text((m), (h), (i), (which),        \
				       XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of an item of a parameter to set's derivation.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The parameter to set's place.
 * @param k    The item's place, in postfix order: below the parameter to
 *             set's `postfix`.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_PARAMETER_TO_SET, or
 *             XTCE_DYN_ERROR_NO_POSTFIX past the last item or for a
 *             NewValue. */
xtce_dyn_result xtce_dyn_parameter_to_set_postfix(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	xtce_dyn_postfix_info* out);

/** Writes one of the texts of an item of a parameter to set's derivation;
 * called as (m, h, i, k, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The parameter to set's place.
 * @param k      The item's place, in postfix order.
 * @param which  Which text: XTCE_DYN_TEXT_VALUE, _OPERATOR, _PARAMETER,
 *               _PATH or _ARGUMENT.
 * @param buf    Where the text goes, empty if the item lacks it.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_PARAMETER_TO_SET,
 *               XTCE_DYN_ERROR_NO_POSTFIX, or XTCE_DYN_ERROR_NO_TEXT for a
 *               `which` that isn't an item's. */
xtce_dyn_result xtce_dyn_parameter_to_set_postfix_text(
	const xtce_dyn_mission* m, xtce_dyn_node h, size_t i, size_t k,
	xtce_dyn_text which, xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_parameter_to_set_postfix_text(m, h, i, k, which, buf,    \
					       cap, len)                  \
	xtce_dyn_parameter_to_set_postfix_text((m), (h), (i), (k), (which), \
					       XTCE_MUTN_(buf, cap), (len))

/** Gives how many alarm suspensions a meta-command has: its own first,
 * each replacing a base's for the same parameter.
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container or a handle that isn't the
 *           mission's. */
size_t xtce_dyn_alarm_suspension_count(const xtce_dyn_mission* m,
				       xtce_dyn_node h);

/** Gives the numbers of one of a meta-command's alarm suspensions.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The suspension's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_NO_SUSPENSION past the last suspension;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             stage this interface doesn't know. */
xtce_dyn_result xtce_dyn_alarm_suspension(const xtce_dyn_mission* m,
					  xtce_dyn_node h, size_t i,
					  xtce_dyn_suspension_info* out);

/** Writes one of the texts of one of a meta-command's alarm suspensions;
 * called as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The suspension's place.
 * @param which  Which text: XTCE_DYN_TEXT_BY, _PARAMETER, _PATH or _TIME.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_NO_SUSPENSION, or XTCE_DYN_ERROR_NO_TEXT
 *               for a `which` that isn't a suspension's. */
xtce_dyn_result xtce_dyn_alarm_suspension_text(const xtce_dyn_mission* m,
					       xtce_dyn_node h, size_t i,
					       xtce_dyn_text which,
					       xtce_bytes_mut buf,
					       size_t* len);
#define xtce_dyn_alarm_suspension_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_alarm_suspension_text((m), (h), (i), (which),        \
				       XTCE_MUTN_(buf, cap), (len))

/** Gives the numbers of one end of the CheckWindow of one of a
 * meta-command's verifiers: when checking starts or stops.
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The verifier's place.
 * @param check  Which end: XTCE_DYN_CHECK_START or _STOP.
 * @param out    Where its numbers go, or NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_VERIFIER, or
 *               XTCE_DYN_ERROR_NO_DURATION for a window given by
 *               algorithms or a `check` that isn't known. A CheckWindow
 *               with no timeToStartChecking starts at PT0S, under
 *               --resolve-open check-window-start:window-origin. */
xtce_dyn_result xtce_dyn_verifier_duration(const xtce_dyn_mission* m,
					   xtce_dyn_node h, size_t i,
					   xtce_dyn_check check,
					   xtce_dyn_duration* out);

/** Gives the numbers of the timeOut of one of a meta-command's
 * transmission constraints.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The constraint's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_CONSTRAINT, or
 *             XTCE_DYN_ERROR_NO_DURATION for a constraint with no
 *             timeOut. */
xtce_dyn_result xtce_dyn_constraint_time_out(const xtce_dyn_mission* m,
					     xtce_dyn_node h, size_t i,
					     xtce_dyn_duration* out);

/** Gives the numbers of the suspenseTime of one of a meta-command's alarm
 * suspensions.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The suspension's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN or XTCE_DYN_ERROR_NO_SUSPENSION. */
xtce_dyn_result xtce_dyn_alarm_suspension_time(const xtce_dyn_mission* m,
					       xtce_dyn_node h, size_t i,
					       xtce_dyn_duration* out);

/* What a mission's documents say about an item beyond how it is laid
 * out, as data: the Units of a slot's type; what a SpaceSystem says of
 * itself; the AncillaryData of a named item, which xtce_dyn_find_item looks
 * up; a parameter's ParameterProperties; an algorithm's thread and
 * AlgorithmText; an integer type's own sizeInBits; and a string type's
 * characterWidth.  Each kind of property
 * has functions of its own: a _count function giving how many there are,
 * a function filling a struct the caller gives with an item's numbers,
 * and a _text function writing one of its texts, which an XTCE_DYN_TEXT_
 * code names, into the caller's buffer.  A further kind of property gets
 * functions of its own, and its texts' and errors' codes after the last;
 * no struct, function or code already given changes, so a program built
 * with this header goes on working with a newer library.  Nothing
 * allocates but xtce_dyn_find_item, a lookup made while setting up: each call
 * reads what the mission resolved when it was read, and may be made from
 * several threads at once, as any call that only reads a mission may. */

/* Which value of a parameter or argument a Unit applies to: an
 * XTCE_DYN_UNIT_FORM_ constant, in the schema's order of UnitFormType's
 * values. */
typedef int32_t xtce_dyn_unit_form;

/* calibrated: the engineering value; the schema's default. */
#define XTCE_DYN_UNIT_FORM_CALIBRATED 0
/* uncalibrated: the raw value as a number, before calibration. */
#define XTCE_DYN_UNIT_FORM_UNCALIBRATED 1
/* raw: the raw value as it is encoded. */
#define XTCE_DYN_UNIT_FORM_RAW 2

/* One Unit of a slot's type's UnitSet: its numbers, with the schema's
 * defaults for the attributes not given.  Its texts are written by
 * xtce_dyn_unit_text. */
typedef struct xtce_dyn_unit_info {
	/* Its power, the unit's exponent: 1 when not given. */
	double power;
	/* Its form: an XTCE_DYN_UNIT_FORM_ code,
	 * XTCE_DYN_UNIT_FORM_CALIBRATED when not given. */
	xtce_dyn_unit_form form;
	/* Whether it gives a description, which XTCE_DYN_TEXT_DESCRIPTION
	 * writes. */
	bool has_description;
} xtce_dyn_unit_info;

/** Gives how many Units the UnitSet of a slot's type has: for a parameter
 * or argument its type's, for a member or element its own type's, as
 * inherited from a base type, as --resolve-open base-type-merge reads it
 * (contradictory 9).
 *
 * @param m  The mission.
 * @param h  The slot.
 * @return   The count; 0 for a type with no UnitSet, a time, or a handle
 *           that isn't the mission's. */
size_t xtce_dyn_unit_count(const xtce_dyn_mission* m, xtce_dyn_slot h);

/** Gives the numbers of one of the Units of a slot's type, in document
 * order.
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param i    The Unit's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NO_UNIT past the last
 *             Unit; XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN
 *             for a form this interface doesn't know. */
xtce_dyn_result xtce_dyn_unit(const xtce_dyn_mission* m, xtce_dyn_slot h,
			      size_t i, xtce_dyn_unit_info* out);

/** Writes one of the texts of one of the Units of a slot's type; called
 * as (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The slot.
 * @param i      The Unit's place.
 * @param which  Which text: XTCE_DYN_TEXT_UNIT, _FACTOR or _DESCRIPTION.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_UNIT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               Unit's. */
xtce_dyn_result xtce_dyn_unit_text(const xtce_dyn_mission* m, xtce_dyn_slot h,
				   size_t i, xtce_dyn_text which,
				   xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_unit_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_unit_text((m), (h), (i), (which), XTCE_MUTN_(buf, cap), (len))

/* What kind of SpaceSystem one is: an XTCE_DYN_SYSTEM_TYPE_ constant, in
 * the XTCE 1.3 schema's order of SystemTypeType's values. */
typedef int32_t xtce_dyn_system_type;

/* asset: a whole asset, such as a spacecraft. */
#define XTCE_DYN_SYSTEM_TYPE_ASSET 0
/* assetGroup: a group of assets. */
#define XTCE_DYN_SYSTEM_TYPE_ASSET_GROUP 1
/* assetComponent: a part of an asset. */
#define XTCE_DYN_SYSTEM_TYPE_ASSET_COMPONENT 2
/* unknown: not said; the schema's default. */
#define XTCE_DYN_SYSTEM_TYPE_UNKNOWN 3

/* What a SpaceSystem says of itself: its numbers, with the XTCE 1.3
 * schema's defaults for the attributes not given.  Its texts are written
 * by xtce_dyn_space_system_text. */
typedef struct xtce_dyn_space_system_info {
	/* Its systemType: an XTCE_DYN_SYSTEM_TYPE_ code,
	 * XTCE_DYN_SYSTEM_TYPE_UNKNOWN when not given. */
	xtce_dyn_system_type system_type;
	/* Whether it has a Header, to which a classification, given or the
	 * default, belongs: XTCE_DYN_TEXT_CLASSIFICATION writes it. */
	bool has_classification;
} xtce_dyn_space_system_info;

/** Gives the numbers of what a SpaceSystem says of itself.
 *
 * @param m    The mission.
 * @param h    The SpaceSystem.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_TOP for the top, which is
 *             no SpaceSystem of the documents; XTCE_DYN_STATUS_INTERNAL
 *             with XTCE_DYN_ERROR_UNKNOWN for a systemType this
 *             interface doesn't know. */
xtce_dyn_result
xtce_dyn_space_system_details(const xtce_dyn_mission* m, xtce_dyn_space h,
			      xtce_dyn_space_system_info* out);

/** Writes one of the texts of what a SpaceSystem says of itself; called
 * as (m, h, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The SpaceSystem.
 * @param which  Which text: XTCE_DYN_TEXT_CLASSIFICATION or
 *               XTCE_DYN_TEXT_ASSET_TYPE.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_TOP, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               SpaceSystem's. */
xtce_dyn_result xtce_dyn_space_system_text(const xtce_dyn_mission* m,
					   xtce_dyn_space h,
					   xtce_dyn_text which,
					   xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_space_system_text(m, h, which, buf, cap, len) \
	xtce_dyn_space_system_text((m), (h), (which),          \
				   XTCE_MUTN_(buf, cap), (len))

/* A kind of named item: an XTCE_DYN_ITEM_ constant, in alphabetical order
 * of their names; a new kind is added after the last. */
typedef int32_t xtce_dyn_item_kind;

/* An algorithm of an AlgorithmSet. */
#define XTCE_DYN_ITEM_ALGORITHM 0
/* An argument of a meta-command's own ArgumentList, its path the
 * meta-command's followed by the argument's name. */
#define XTCE_DYN_ITEM_ARGUMENT 1
/* An argument type. */
#define XTCE_DYN_ITEM_ARGUMENT_TYPE 2
/* A BlockMetaCommand. */
#define XTCE_DYN_ITEM_BLOCK_META_COMMAND 3
/* A container of a CommandContainerSet. */
#define XTCE_DYN_ITEM_COMMAND_CONTAINER 4
/* A SequenceContainer of a ContainerSet. */
#define XTCE_DYN_ITEM_CONTAINER 5
/* A member of an aggregate type, its path the type's followed by the
 * member's name. */
#define XTCE_DYN_ITEM_MEMBER 6
/* A Message of a MessageSet. */
#define XTCE_DYN_ITEM_MESSAGE 7
/* A meta-command. */
#define XTCE_DYN_ITEM_META_COMMAND 8
/* A parameter. */
#define XTCE_DYN_ITEM_PARAMETER 9
/* A parameter type. */
#define XTCE_DYN_ITEM_PARAMETER_TYPE 10
/* A service of a ServiceSet. */
#define XTCE_DYN_ITEM_SERVICE 11
/* A SpaceSystem. */
#define XTCE_DYN_ITEM_SPACE_SYSTEM 12
/* A stream of a StreamSet. */
#define XTCE_DYN_ITEM_STREAM 13

/* A named item of a mission, as xtce_dyn_find_item looks one up. */
typedef struct xtce_dyn_item {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list of items. */
	size_t index;
} xtce_dyn_item;

/** Looks a named item up from a base, as the other lookups do: by its
 * absolute path, or one relative to the base; called as (m, base, kind,
 * path, out, why, why_cap, why_len).  It may allocate, as every lookup
 * may: look items up while setting up.
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param kind     What kind of item it is: an XTCE_DYN_ITEM_ code.
 * @param path     The path, NUL-terminated.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, naming the
 *                 path and the places tried.
 * @param why_len  Where the bytes the message takes go, or NULL.
 * @return         Success; XTCE_DYN_STATUS_LOOKUP; or
 *                 XTCE_DYN_STATUS_ARGUMENT with XTCE_DYN_ERROR_ITEM_KIND
 *                 for a kind that isn't one. */
xtce_dyn_result xtce_dyn_find_item(const xtce_dyn_mission* m,
				   xtce_dyn_space base,
				   xtce_dyn_item_kind kind, const char* path,
				   xtce_dyn_item* out, xtce_bytes_mut why,
				   size_t* why_len);
#define xtce_dyn_find_item(m, base, kind, path, out, why, why_cap,   \
			   why_len)                                    \
	xtce_dyn_find_item((m), (base), (kind), (path), (out),         \
			   XTCE_MUTN_(why, why_cap), (why_len))

/* One AncillaryData of an item: its numbers.  Its texts are written by
 * xtce_dyn_ancillary_text. */
typedef struct xtce_dyn_ancillary_info {
	/* Whether it gives an href, which XTCE_DYN_TEXT_HREF writes. */
	bool has_href;
} xtce_dyn_ancillary_info;

/** Gives how many AncillaryData an item's AncillaryDataSet has; a type's
 * as inherited from its base type, as --resolve-open base-type-merge reads
 * it (contradictory 9); a container's, command container's or
 * meta-command's its own and then each base's, nearest first (incomplete
 * 33).
 *
 * @param m  The mission.
 * @param h  The item.
 * @return   The count; 0 for an item with no AncillaryDataSet, or a
 *           handle that isn't the mission's. */
size_t xtce_dyn_ancillary_count(const xtce_dyn_mission* m, xtce_dyn_item h);

/** Gives the numbers of one of an item's AncillaryData, in document
 * order.
 *
 * @param m    The mission.
 * @param h    The item.
 * @param i    The AncillaryData's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NO_ANCILLARY past the
 *             last. */
xtce_dyn_result xtce_dyn_ancillary(const xtce_dyn_mission* m,
				   xtce_dyn_item h, size_t i,
				   xtce_dyn_ancillary_info* out);

/** Writes one of the texts of one of an item's AncillaryData; called as
 * (m, h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The item.
 * @param i      The AncillaryData's place.
 * @param which  Which text: XTCE_DYN_TEXT_ANCILLARY_NAME,
 *               _ANCILLARY_VALUE, _MIME_TYPE or _HREF.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_ANCILLARY, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               AncillaryData's. */
xtce_dyn_result xtce_dyn_ancillary_text(const xtce_dyn_mission* m,
					xtce_dyn_item h, size_t i,
					xtce_dyn_text which,
					xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_ancillary_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_ancillary_text((m), (h), (i), (which),        \
				XTCE_MUTN_(buf, cap), (len))

/* Where a parameter's value comes from: an XTCE_DYN_DATA_SOURCE_
 * constant, in the schemas' order of TelemetryDataSourceType's values. */
typedef int32_t xtce_dyn_data_source;

/* telemetered. */
#define XTCE_DYN_DATA_SOURCE_TELEMETERED 0
/* derived. */
#define XTCE_DYN_DATA_SOURCE_DERIVED 1
/* constant. */
#define XTCE_DYN_DATA_SOURCE_CONSTANT 2
/* local. */
#define XTCE_DYN_DATA_SOURCE_LOCAL 3
/* ground. */
#define XTCE_DYN_DATA_SOURCE_GROUND 4

/* A parameter's ParameterProperties, with the schemas' defaults for the
 * attributes not given. */
typedef struct xtce_dyn_parameter_properties_info {
	/* Whether the parameter gives ParameterProperties; the other
	 * members are false and 0 where it doesn't, the defaults belonging
	 * to the element. */
	bool present;
	/* Whether they give a dataSource, which has no default. */
	bool has_data_source;
	/* Its dataSource, an XTCE_DYN_DATA_SOURCE_ code, where given. */
	xtce_dyn_data_source data_source;
	/* Its readOnly: false when not given. */
	bool read_only;
	/* Its persistence: true when not given. */
	bool persistence;
} xtce_dyn_parameter_properties_info;

/** Gives a parameter's ParameterProperties, with the schemas' defaults
 * for the attributes not given: readOnly false, persistence true.
 *
 * @param m    The mission.
 * @param h    The parameter, as xtce_dyn_find_item gives it.
 * @param out  Where they go, or NULL; present false where the parameter
 *             gives none.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NOT_PARAMETER for an item
 *             that isn't a parameter; XTCE_DYN_STATUS_INTERNAL with
 *             XTCE_DYN_ERROR_UNKNOWN for a dataSource this interface
 *             doesn't know. */
xtce_dyn_result
xtce_dyn_parameter_properties(const xtce_dyn_mission* m, xtce_dyn_item h,
			      xtce_dyn_parameter_properties_info* out);

/* What an algorithm of an AlgorithmSet says of itself: its numbers.  Its
 * AlgorithmText is written by xtce_dyn_algorithm_text. */
typedef struct xtce_dyn_algorithm_info {
	/* Whether its kind has a thread attribute: false for a
	 * MathAlgorithm. */
	bool has_thread;
	/* Its thread: false when not given. */
	bool thread;
	/* Whether it gives an AlgorithmText. */
	bool has_text;
} xtce_dyn_algorithm_info;

/** Gives the numbers of what an algorithm of an AlgorithmSet says of
 * itself, with the schemas' defaults: thread false.
 *
 * @param m    The mission.
 * @param h    The algorithm, as xtce_dyn_find_item gives it.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NOT_ALGORITHM for an item
 *             that isn't an algorithm. */
xtce_dyn_result xtce_dyn_algorithm_details(const xtce_dyn_mission* m,
					   xtce_dyn_item h,
					   xtce_dyn_algorithm_info* out);

/** Writes one of the texts of an algorithm's AlgorithmText; called as (m,
 * h, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The algorithm.
 * @param which  Which text: XTCE_DYN_TEXT_LANGUAGE or
 *               XTCE_DYN_TEXT_ALGORITHM_TEXT.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success, an empty text where the algorithm has no
 *               AlgorithmText; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NOT_ALGORITHM, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't an
 *               algorithm's. */
xtce_dyn_result xtce_dyn_algorithm_text(const xtce_dyn_mission* m,
					xtce_dyn_item h, xtce_dyn_text which,
					xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_algorithm_text(m, h, which, buf, cap, len) \
	xtce_dyn_algorithm_text((m), (h), (which), XTCE_MUTN_(buf, cap), (len))

/** Gives the own sizeInBits of the integer type of a slot -- for a
 * parameter or argument its type's, for a member or element its own
 * type's -- as inherited from its base type, 32, the schemas' default,
 * where it is not given.  It is the type's size, kept apart from its
 * encoding's.
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param out  Where the size goes, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NOT_INTEGER for a slot
 *             whose type isn't an integer type. */
xtce_dyn_result xtce_dyn_integer_size(const xtce_dyn_mission* m,
				      xtce_dyn_slot h, int64_t* out);

/* What a query of a string type's characterWidth reports: an
 * XTCE_DYN_CHARACTER_WIDTH_ constant. */
typedef int32_t xtce_dyn_character_width_kind;

/* The width in bits the type gives, or inherits: 8, 16 or 32. */
#define XTCE_DYN_CHARACTER_WIDTH_BITS 0
/* The type, and every type it inherits from, gives no width, so it holds
 * every character of Unicode, as the Green Book says (660.1-G-2,
 * 4.3.2.4.2.5; incomplete 32). */
#define XTCE_DYN_CHARACTER_WIDTH_UNICODE 1

/* A string type's characterWidth, as a query reports it. */
typedef struct xtce_dyn_character_width_info {
	/* What is reported: an XTCE_DYN_CHARACTER_WIDTH_ code. */
	xtce_dyn_character_width_kind kind;
	/* The width in bits, for XTCE_DYN_CHARACTER_WIDTH_BITS; 0
	 * otherwise. */
	uint32_t bits;
} xtce_dyn_character_width_info;

/** Gives the characterWidth of the string type of a slot, as inherited
 * from its base type: XTCE_DYN_CHARACTER_WIDTH_UNICODE where the type
 * gives none, as the Green Book says such a type holds every character
 * of Unicode (660.1-G-2, 4.3.2.4.2.5; incomplete 32).
 *
 * @param m    The mission.
 * @param h    The slot.
 * @param out  Where the width goes, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NOT_STRING for a slot
 *             whose type isn't a string type; XTCE_DYN_STATUS_INTERNAL with
 *             XTCE_DYN_ERROR_UNKNOWN for a width this interface doesn't
 *             know. */
xtce_dyn_result xtce_dyn_character_width(const xtce_dyn_mission* m,
					 xtce_dyn_slot h,
					 xtce_dyn_character_width_info* out);

/* What a mission's documents say of its containers and meta-commands
 * beyond how their packets are laid out: a container's checks, and the
 * values its included containers' ArgumentAssignments assign, each with a
 * _count function, a function giving one's numbers and a _text function
 * writing its texts.  Nothing allocates. */

/* The kind of a container's check: an XTCE_DYN_EDC_ constant, in the
 * schema's order of ErrorDetectCorrectType's elements. */
typedef int32_t xtce_dyn_edc_algorithm;

/* A Checksum, whose name XTCE_DYN_TEXT_NAME writes. */
#define XTCE_DYN_EDC_CHECKSUM 0
/* A CRC. */
#define XTCE_DYN_EDC_CRC 1
/* An XOR. */
#define XTCE_DYN_EDC_XOR 2
/* A Parity. */
#define XTCE_DYN_EDC_PARITY 3

/* Where the bits a check covers are counted from: an XTCE_DYN_REFERENCE_
 * constant, in the schema's order of ReferencePointType's values. */
typedef int32_t xtce_dyn_reference;

/* start, the schema's default. */
#define XTCE_DYN_REFERENCE_START 0
/* end. */
#define XTCE_DYN_REFERENCE_END 1

/* Who sets the value an ArgumentAssignment of an included container
 * assigns: an XTCE_DYN_SET_BY_ constant. */
typedef int32_t xtce_dyn_set_by;

/* The application: a field it sets, which encoding checks against the
 * value assigned. */
#define XTCE_DYN_SET_BY_APPLICATION 0
/* The codec: encoding writes the value assigned and decoding checks it,
 * and it has no slot. */
#define XTCE_DYN_SET_BY_CODEC 1

/* One check of a container's BinaryEncoding, as the document writes it
 * with the schema's defaults filled in: its numbers.  A Checksum's name is
 * written by xtce_dyn_container_check_text. */
typedef struct xtce_dyn_container_check_info {
	/* Its kind: an XTCE_DYN_EDC_ code. */
	xtce_dyn_edc_algorithm algorithm;
	/* Its reference: an XTCE_DYN_REFERENCE_ code,
	 * XTCE_DYN_REFERENCE_START when not given. */
	xtce_dyn_reference reference;
	/* Whether it has reflectData and reflectRemainder: true for a CRC
	 * alone. */
	bool has_reflect;
	/* A CRC's reflectData: false when not given, or for another kind. */
	bool reflect_data;
	/* A CRC's reflectRemainder: false when not given, or for another
	 * kind. */
	bool reflect_remainder;
	/* Whether parameter is a slot: false where the check has no
	 * parameterRef, or its parameter has no single slot. */
	bool has_parameter;
	/* The slot of the parameter its parameterRef names, where
	 * has_parameter is true. */
	xtce_dyn_slot parameter;
} xtce_dyn_container_check_info;

/** Gives how many checks a container's BinaryEncoding gives in its
 * ErrorDetectCorrect: those of the container itself, or of a
 * meta-command's CommandContainer, as written, whether or not they are
 * computed and verified (under --resolve-open check-location:ignore one
 * with no parameterRef is neither; undefined 104).
 *
 * @param m  The mission.
 * @param h  The container or meta-command.
 * @return   The count; 0 for a container that gives none, a Message, or
 *           a handle that isn't the mission's. */
size_t xtce_dyn_container_check_count(const xtce_dyn_mission* m,
				      xtce_dyn_node h);

/** Gives the numbers of one of a container's checks, in document order,
 * with the schema's defaults filled in.
 *
 * @param m    The mission.
 * @param h    The container or meta-command.
 * @param i    The check's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NO_CHECK past the last;
 *             XTCE_DYN_STATUS_INTERNAL with XTCE_DYN_ERROR_UNKNOWN for a
 *             kind of check this interface doesn't know. */
xtce_dyn_result
xtce_dyn_container_check(const xtce_dyn_mission* m, xtce_dyn_node h,
			 size_t i, xtce_dyn_container_check_info* out);

/** Writes one of the texts of one of a container's checks; called as (m,
 * h, i, which, buf, cap, len).
 *
 * @param m      The mission.
 * @param h      The container or meta-command.
 * @param i      The check's place.
 * @param which  Which text: XTCE_DYN_TEXT_NAME, a Checksum's name as the
 *               schema spells it, such as sum8; empty for another kind
 *               of check.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_CHECK, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't a
 *               check's. */
xtce_dyn_result xtce_dyn_container_check_text(const xtce_dyn_mission* m,
					      xtce_dyn_node h, size_t i,
					      xtce_dyn_text which,
					      xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_container_check_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_container_check_text((m), (h), (i), (which),        \
				      XTCE_MUTN_(buf, cap), (len))

/* The value an ArgumentAssignment of a container a meta-command includes
 * assigns in one copy of the container: its numbers.  Its texts are
 * written by xtce_dyn_included_assignment_text. */
typedef struct xtce_dyn_included_assignment_info {
	/* Who sets it: an XTCE_DYN_SET_BY_ code. */
	xtce_dyn_set_by set_by;
	/* Whether slot is a slot: true for XTCE_DYN_SET_BY_APPLICATION,
	 * unless the argument has no single slot. */
	bool has_slot;
	/* The slot the application sets, where has_slot is true. */
	xtce_dyn_slot slot;
} xtce_dyn_included_assignment_info;

/** Gives how many values the ArgumentAssignments of the containers a
 * meta-command includes assign: one for each copy of each argument
 * assigned, as --resolve-open included-assignment reads them (undefined
 * 39).
 *
 * @param m  The mission.
 * @param h  The meta-command.
 * @return   The count; 0 for a container, a meta-command that includes no
 *           container whose meta-command assigns any, or a handle that
 *           isn't the mission's. */
size_t xtce_dyn_included_assignment_count(const xtce_dyn_mission* m,
					  xtce_dyn_node h);

/** Gives the numbers of one of the values a meta-command's included
 * containers' ArgumentAssignments assign, in the order of its entries:
 * under included-assignment:checked, one in a conditional or repeated
 * copy is set by the application, which encoding checks; under fixed,
 * and in a plain copy under checked, the codec writes it.
 *
 * @param m    The mission.
 * @param h    The meta-command.
 * @param i    The value's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT
 *             past the last; XTCE_DYN_STATUS_INTERNAL with
 *             XTCE_DYN_ERROR_UNKNOWN for a setter this interface doesn't
 *             know. */
xtce_dyn_result
xtce_dyn_included_assignment(const xtce_dyn_mission* m, xtce_dyn_node h,
			     size_t i, xtce_dyn_included_assignment_info* out);

/** Writes one of the texts of one of the values a meta-command's included
 * containers' ArgumentAssignments assign; called as (m, h, i, which, buf,
 * cap, len).
 *
 * @param m      The mission.
 * @param h      The meta-command.
 * @param i      The value's place.
 * @param which  Which text: XTCE_DYN_TEXT_ARGUMENT, the argument's name
 *               through the includes, such as LimitsContainer[1].Kind;
 *               _BY, the qualified name of the meta-command whose
 *               assignment it is; or _VALUE, the argumentValue as
 *               written.
 * @param buf    Where the text goes.
 * @param len    Where the bytes the text takes go, without its NUL, or
 *               NULL.
 * @return       Success; XTCE_DYN_STATUS_ARGUMENT with
 *               XTCE_DYN_ERROR_FOREIGN,
 *               XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT, or
 *               XTCE_DYN_ERROR_NO_TEXT for a `which` that isn't one of
 *               its texts. */
xtce_dyn_result
xtce_dyn_included_assignment_text(const xtce_dyn_mission* m, xtce_dyn_node h,
				  size_t i, xtce_dyn_text which,
				  xtce_bytes_mut buf, size_t* len);
#define xtce_dyn_included_assignment_text(m, h, i, which, buf, cap, len) \
	xtce_dyn_included_assignment_text((m), (h), (i), (which),        \
					  XTCE_MUTN_(buf, cap), (len))

/* A mission's BlockMetaCommands, as data: each is looked up by path, as a
 * meta-command is, and gives its steps by index, in the order they are
 * sent, each with the meta-command it sends and the argument values it
 * gives.  xtce_dyn_pack_block packs a block's packets, as --resolve-open
 * block-packets reads a block; sending them is the application's.
 * Nothing but xtce_dyn_pack_block allocates. */

/* A BlockMetaCommand of a mission. */
typedef struct xtce_dyn_block {
	/* The mission's number. */
	uint64_t mission;
	/* Its place in the mission's list of blocks. */
	size_t index;
} xtce_dyn_block;

/* One step of a BlockMetaCommand: its numbers.  The argument values it
 * gives are written by xtce_dyn_block_step_argument. */
typedef struct xtce_dyn_block_step_info {
	/* The meta-command it sends; a MetaCommandRef it names is followed
	 * to the meta-command it imports. */
	xtce_dyn_node command;
	/* The number of argument values the step gives of its own; the
	 * meta-command's ArgumentAssignments and initial values give the
	 * others. */
	size_t arguments;
} xtce_dyn_block_step_info;

/** Looks a BlockMetaCommand up from a base, as xtce_dyn_meta_command looks
 * a meta-command up; called as (m, base, path, out, why, why_cap,
 * why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The path.
 * @param out      Where the handle goes.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_block_meta_command(const xtce_dyn_mission* m,
					    xtce_dyn_space base,
					    const char* path,
					    xtce_dyn_block* out,
					    xtce_bytes_mut why,
					    size_t* why_len);
#define xtce_dyn_block_meta_command(m, base, path, out, why, why_cap,   \
				    why_len)                            \
	xtce_dyn_block_meta_command((m), (base), (path), (out),         \
				    XTCE_MUTN_(why, why_cap), (why_len))

/** Writes a BlockMetaCommand's path, such as /Sat/Sub/Seq; called as (m,
 * h, buf, cap, len).
 *
 * @param m    The mission.
 * @param h    The block.
 * @param buf  Where the path goes.
 * @param len  Where the bytes the path takes go, without its NUL, or
 *             NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's. */
xtce_dyn_result xtce_dyn_block_path(const xtce_dyn_mission* m,
				    xtce_dyn_block h, xtce_bytes_mut buf,
				    size_t* len);
#define xtce_dyn_block_path(m, h, buf, cap, len) \
	xtce_dyn_block_path((m), (h), XTCE_MUTN_(buf, cap), (len))

/** Gives how many steps a BlockMetaCommand has.
 *
 * @param m  The mission.
 * @param h  The block.
 * @return   The count; 0 for a handle that isn't the mission's. */
size_t xtce_dyn_block_step_count(const xtce_dyn_mission* m,
				 xtce_dyn_block h);

/** Gives the numbers of one of a BlockMetaCommand's steps, which are in
 * the order they are sent.
 *
 * @param m    The mission.
 * @param h    The block.
 * @param i    The step's place.
 * @param out  Where its numbers go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT with
 *             XTCE_DYN_ERROR_FOREIGN for a handle that isn't the
 *             mission's, or with XTCE_DYN_ERROR_NO_STEP past the last
 *             step. */
xtce_dyn_result xtce_dyn_block_step(const xtce_dyn_mission* m,
				    xtce_dyn_block h, size_t i,
				    xtce_dyn_block_step_info* out);

/** Writes one of the argument values a BlockMetaCommand's step gives: an
 * argument, and its value, as written; called as (m, h, i, j, name,
 * name_cap, name_len, value, value_cap, value_len).
 *
 * @param m          The mission.
 * @param h          The block.
 * @param i          The step's place.
 * @param j          The value's place.
 * @param name       Where the argument's name goes.
 * @param name_len   Where the bytes the name takes go, without its NUL,
 *                   or NULL.
 * @param value      Where the value goes.
 * @param value_len  Where the bytes the value takes go, or NULL.
 * @return           Success; XTCE_DYN_STATUS_ARGUMENT with
 *                   XTCE_DYN_ERROR_FOREIGN, XTCE_DYN_ERROR_NO_STEP, or
 *                   XTCE_DYN_ERROR_NO_STEP_ARGUMENT past the step's last
 *                   value. */
xtce_dyn_result xtce_dyn_block_step_argument(const xtce_dyn_mission* m,
					     xtce_dyn_block h, size_t i,
					     size_t j, xtce_bytes_mut name,
					     size_t* name_len,
					     xtce_bytes_mut value,
					     size_t* value_len);
#define xtce_dyn_block_step_argument(m, h, i, j, name, name_cap,           \
				     name_len, value, value_cap,           \
				     value_len)                            \
	xtce_dyn_block_step_argument((m), (h), (i), (j),                   \
				     XTCE_MUTN_(name, name_cap), (name_len), \
				     XTCE_MUTN_(value, value_cap),           \
				     (value_len))

/** Called with each packet of a block.
 *
 * @param ctx     The context.
 * @param packet  The packet's bytes, which last only for the call.
 * @param len     How many there are. */
typedef void (*xtce_dyn_packet_fn)(void* ctx, const uint8_t* packet,
				   size_t len);

/** Packs a BlockMetaCommand's packets, as --resolve-open block-packets
 * reads a block (ambiguous 110): under per-step, one for each step, in
 * order; under joined, one holding each step's packet after the one
 * before.  A block of more than one step is refused when the mission is
 * read under reject.  Each step is packed with the values it gives, read
 * from their text, and the others its meta-command gives.  Every step is
 * packed before `f` is called, so `f` is called with none if a step can't
 * be packed.  Packing a block allocates; it is for tools, not for
 * programs that mustn't allocate.
 *
 * @param m     The mission.
 * @param h     The block.
 * @param f     Called with each packet, in the order it is to be sent.
 * @param ctx   What `f` is given first.
 * @param step  Where the step that couldn't be packed goes, from 0, or
 *              NULL; SIZE_MAX on success, and for a failure of no step.
 * @return      Success; XTCE_DYN_STATUS_SET with
 *              XTCE_DYN_ERROR_BLOCK_STEP_VALUE for a value a step gives
 *              that can't be given to its argument; what xtce_dyn_pack
 *              gives for a step's meta-command that can't be packed; or
 *              XTCE_DYN_STATUS_ARGUMENT with XTCE_DYN_ERROR_FOREIGN for a
 *              handle that isn't the mission's. */
xtce_dyn_result xtce_dyn_pack_block(const xtce_dyn_mission* m,
				    xtce_dyn_block h, xtce_dyn_packet_fn f,
				    void* ctx, size_t* step);

/* Each xtce_dyn_set_ function sets the function of an algorithm of the
 * mission, which no other thread and no stream may be using.  It takes
 * the mission, the algorithm's name, the function, the context the
 * function is given first, and what frees the context once the mission
 * no longer needs it, or NULL, then, as the lookups do, where the whole
 * message goes on failure, naming the algorithm, its room, and where the
 * bytes it takes go, or NULL; it returns success, XTCE_DYN_STATUS_LOOKUP
 * if the mission has no such algorithm, or XTCE_DYN_STATUS_ARGUMENT.
 * The function replaces any set before, for every scratch and store of
 * the mission: xtce_dyn_alarms, xtce_dyn_monitor_alarms,
 * xtce_dyn_validity, xtce_dyn_derived and xtce_dyn_set_alarms call the
 * function in force when they are called, even for a packet unpacked,
 * or values set, before it was set.
 * Each is called as (m, name, f, ctx, free, why, why_cap, why_len). */

/** Sets the function of a custom algorithm's criterion.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_criterion(xtce_dyn_mission* m, const char* name,
				       xtce_dyn_criterion_fn f, void* ctx,
				       xtce_dyn_free_fn free,
				       xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_criterion(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_criterion((m), (name), (f), (ctx), (free),              \
			       XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a CustomAlgorithm of several outputs.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_outputs(xtce_dyn_mission* m, const char* name,
				     xtce_dyn_outputs_fn f, void* ctx,
				     xtce_dyn_free_fn free,
				     xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_outputs(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_outputs((m), (name), (f), (ctx), (free),              \
			     XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of an alarm's algorithm.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_alarm(xtce_dyn_mission* m, const char* name,
				   xtce_dyn_alarm_fn f, void* ctx,
				   xtce_dyn_free_fn free,
				   xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_alarm(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_alarm((m), (name), (f), (ctx), (free),              \
			   XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a custom checksum.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_checksum(xtce_dyn_mission* m, const char* name,
				      xtce_dyn_checksum_fn f, void* ctx,
				      xtce_dyn_free_fn free,
				      xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_checksum(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_checksum((m), (name), (f), (ctx), (free),              \
			      XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a binary data's FromBinaryTransformAlgorithm.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_binary_from(xtce_dyn_mission* m, const char* name,
					 xtce_dyn_binary_from_fn f, void* ctx,
					 xtce_dyn_free_fn free,
					 xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_binary_from(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_binary_from((m), (name), (f), (ctx), (free),              \
				 XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a binary data's ToBinaryTransformAlgorithm.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_binary_to(xtce_dyn_mission* m, const char* name,
				       xtce_dyn_binary_to_fn f, void* ctx,
				       xtce_dyn_free_fn free,
				       xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_binary_to(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_binary_to((m), (name), (f), (ctx), (free),              \
			       XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function that decodes a time of a custom encoding.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_time_from(xtce_dyn_mission* m, const char* name,
				       xtce_dyn_time_from_fn f, void* ctx,
				       xtce_dyn_free_fn free,
				       xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_time_from(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_time_from((m), (name), (f), (ctx), (free),              \
			       XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function that encodes a time of a custom encoding.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_time_to(xtce_dyn_mission* m, const char* name,
				     xtce_dyn_time_to_fn f, void* ctx,
				     xtce_dyn_free_fn free,
				     xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_time_to(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_time_to((m), (name), (f), (ctx), (free),              \
			     XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a CustomStream's DecodingAlgorithm.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_stream_decode(xtce_dyn_mission* m,
					   const char* name,
					   xtce_dyn_stream_decode_fn f,
					   void* ctx, xtce_dyn_free_fn free,
					   xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_stream_decode(m, name, f, ctx, free, why,      \
				   why_cap, why_len)                \
	xtce_dyn_set_stream_decode((m), (name), (f), (ctx), (free), \
				   XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a stream's InvertAlgorithm.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_bit_invert(xtce_dyn_mission* m, const char* name,
					xtce_dyn_bit_invert_fn f, void* ctx,
					xtce_dyn_free_fn free,
					xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_bit_invert(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_bit_invert((m), (name), (f), (ctx), (free),              \
				XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a custom checksum whose InputSet has inputs, which the
 * function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_checksum_in(xtce_dyn_mission* m, const char* name,
					 xtce_dyn_checksum_in_fn f, void* ctx,
					 xtce_dyn_free_fn free,
					 xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_checksum_in(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_checksum_in((m), (name), (f), (ctx), (free),              \
				 XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a binary data's FromBinaryTransformAlgorithm whose
 * InputSet has inputs, which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_binary_from_in(xtce_dyn_mission* m,
					    const char* name,
					    xtce_dyn_binary_from_in_fn f,
					    void* ctx, xtce_dyn_free_fn free,
					    xtce_bytes_mut why,
					    size_t* why_len);
#define xtce_dyn_set_binary_from_in(m, name, f, ctx, free, why,      \
				    why_cap, why_len)                \
	xtce_dyn_set_binary_from_in((m), (name), (f), (ctx), (free), \
				    XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a binary data's ToBinaryTransformAlgorithm whose
 * InputSet has inputs, which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_binary_to_in(xtce_dyn_mission* m, const char* name,
					  xtce_dyn_binary_to_in_fn f, void* ctx,
					  xtce_dyn_free_fn free,
					  xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_binary_to_in(m, name, f, ctx, free, why,      \
				  why_cap, why_len)                \
	xtce_dyn_set_binary_to_in((m), (name), (f), (ctx), (free), \
				  XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function that decodes a time of a custom encoding whose
 * InputSet has inputs, which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_time_from_in(xtce_dyn_mission* m, const char* name,
					  xtce_dyn_time_from_in_fn f, void* ctx,
					  xtce_dyn_free_fn free,
					  xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_time_from_in(m, name, f, ctx, free, why,      \
				  why_cap, why_len)                \
	xtce_dyn_set_time_from_in((m), (name), (f), (ctx), (free), \
				  XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function that encodes a time of a custom encoding whose
 * InputSet has inputs, which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_time_to_in(xtce_dyn_mission* m, const char* name,
					xtce_dyn_time_to_in_fn f, void* ctx,
					xtce_dyn_free_fn free,
					xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_time_to_in(m, name, f, ctx, free, why, why_cap, why_len) \
	xtce_dyn_set_time_to_in((m), (name), (f), (ctx), (free),              \
				XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a CustomStream's DecodingAlgorithm whose InputSet has
 * inputs, which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_stream_decode_in(xtce_dyn_mission* m,
					      const char* name,
					      xtce_dyn_stream_decode_in_fn f,
					      void* ctx, xtce_dyn_free_fn free,
					      xtce_bytes_mut why,
					      size_t* why_len);
#define xtce_dyn_set_stream_decode_in(m, name, f, ctx, free, why,      \
				      why_cap, why_len)                \
	xtce_dyn_set_stream_decode_in((m), (name), (f), (ctx), (free), \
				      XTCE_MUTN_(why, why_cap), (why_len))

/** Sets the function of a stream's InvertAlgorithm whose InputSet has inputs,
 * which the function is given.
 *
 * @param m        The mission.
 * @param name     The algorithm's name.
 * @param f        The function.
 * @param ctx      What `f` is given first.
 * @param free     What frees `ctx`, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the algorithm.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_set_bit_invert_in(xtce_dyn_mission* m,
					   const char* name,
					   xtce_dyn_bit_invert_in_fn f,
					   void* ctx, xtce_dyn_free_fn free,
					   xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_set_bit_invert_in(m, name, f, ctx, free, why,      \
				   why_cap, why_len)                \
	xtce_dyn_set_bit_invert_in((m), (name), (f), (ctx), (free), \
				   XTCE_MUTN_(why, why_cap), (why_len))

/** Gives bytes a CustomStream's DecodingAlgorithm decodes: called by the
 * function given to xtce_dyn_set_stream_decode, before it returns and on
 * the thread it was called on, with each piece in order; called as
 * (data, n).
 *
 * @param data  The piece.
 * @return      Whether a decoding algorithm is running on the thread to
 *              take it; it is dropped if not. */
bool xtce_dyn_emit(xtce_bytes_ref data);
#define xtce_dyn_emit(data, n) xtce_dyn_emit(XTCE_REF0(data, n))

/* --- stores and scratches --- */

/** Makes a store of a mission's values, with no value set, and with all
 * the room packing the mission's packets and getting its values need, so
 * that neither allocates.
 *
 * @param m    The mission.
 * @param out  Where the store goes, to free with xtce_dyn_store_free;
 *             NULL on failure.
 * @return     Success, or XTCE_DYN_STATUS_INTERNAL. */
xtce_dyn_result xtce_dyn_store_new(const xtce_dyn_mission* m,
				   xtce_dyn_store** out);

/** Frees a store.
 *
 * @param s  The store, or NULL. */
void xtce_dyn_store_free(xtce_dyn_store* s);

/** Makes a scratch, which unpacking decodes a packet into.
 *
 * @param m    The mission.
 * @param out  Where the scratch goes, to free with xtce_dyn_scratch_free;
 *             NULL on failure.
 * @return     Success, or XTCE_DYN_STATUS_INTERNAL. */
xtce_dyn_result xtce_dyn_scratch_new(const xtce_dyn_mission* m,
				     xtce_dyn_scratch** out);

/** Frees a scratch.
 *
 * @param s  The scratch, or NULL. */
void xtce_dyn_scratch_free(xtce_dyn_scratch* s);

/** Unpacks a packet of a container or meta-command, or of the one of
 * those derived from it that it is, into a scratch; called as (m, n,
 * data, len, scratch, out).
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param data     The packet.
 * @param scratch  Where its values go.
 * @param out      Where the node it turned out to be goes, or NULL.
 * @return         Success, XTCE_DYN_STATUS_PACKET,
 *                 XTCE_DYN_STATUS_UNSUPPORTED or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_unpack(const xtce_dyn_mission* m, xtce_dyn_node n,
				xtce_bytes_ref data, xtce_dyn_scratch* scratch,
				xtce_dyn_node* out);
#define xtce_dyn_unpack(m, n, data, len, scratch, out) \
	xtce_dyn_unpack((m), (n), XTCE_REF0(data, len), (scratch), (out))

/** Recognises and unpacks a packet from a container or meta-command,
 * abstract or not, into a scratch: the first of those derived from it
 * whose criteria match, or the node itself where none does (under
 * --resolve-open non-abstract-base:base, no further down than one that
 * isn't abstract); called as (m, n, data, len, scratch, out).
 *
 * @param m        The mission.
 * @param n        The container or meta-command to start from.
 * @param data     The packet.
 * @param scratch  Where its values go.
 * @param out      Where the node it turned out to be goes, or NULL.
 * @return         Success, XTCE_DYN_STATUS_PACKET,
 *                 XTCE_DYN_STATUS_UNSUPPORTED or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_classify(const xtce_dyn_mission* m,
				  xtce_dyn_node n, xtce_bytes_ref data,
				  xtce_dyn_scratch* scratch,
				  xtce_dyn_node* out);
#define xtce_dyn_classify(m, n, data, len, scratch, out) \
	xtce_dyn_classify((m), (n), XTCE_REF0(data, len), (scratch), (out))

/** Gives how many containers a packet of a container also is, under
 * --resolve-open non-abstract-base:both (ambiguous 24).
 *
 * @param m  The mission.
 * @param n  The container.
 * @return   The count: 0 under the other readings, or for another
 *           mission's node. */
size_t xtce_dyn_also_count(const xtce_dyn_mission* m, xtce_dyn_node n);

/** Gives one of the containers a packet of a container also is, under
 * --resolve-open non-abstract-base:both: the bases it derives from that
 * aren't abstract, nearest first.
 *
 * @param m  The mission.
 * @param n  The container.
 * @param i  Its place in the list.
 * @return   The container, which is no node of the mission if i is past
 *           the end. */
xtce_dyn_node xtce_dyn_also(const xtce_dyn_mission* m, xtce_dyn_node n,
			    size_t i);

/** Measures a packet of a container from its first bytes; called as (m,
 * n, data, len, scratch, what, count).
 *
 * @param m        The mission.
 * @param n        The container.
 * @param data     The bytes so far.
 * @param scratch  Working space.
 * @param what     Where what was found goes: an XTCE_DYN_MEASURED_
 *                 constant.
 * @param count    Where its count goes.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_measure(const xtce_dyn_mission* m, xtce_dyn_node n,
				 xtce_bytes_ref data, xtce_dyn_scratch* scratch,
				 xtce_dyn_measured* what, size_t* count);
#define xtce_dyn_measure(m, n, data, len, scratch, what, count)          \
	xtce_dyn_measure((m), (n), XTCE_REF0(data, len), (scratch),      \
			 (what), (count))

/** Commits a scratch's values to a store.
 *
 * @param s        The store.
 * @param scratch  The scratch, unpacked into.
 * @return         Success; XTCE_DYN_STATUS_ARGUMENT for a scratch of
 *                 another mission; or XTCE_DYN_STATUS_SET with
 *                 XTCE_DYN_ERROR_SET_HELD_TWICE, the store left as it
 *                 was, where the packet holds more than one value of a
 *                 parameter under --resolve-open instance-zero:reject. */
xtce_dyn_result xtce_dyn_commit(xtce_dyn_store* s,
				const xtce_dyn_scratch* scratch);

/** Packs a packet of a container or meta-command from a store's values.
 *
 * @param m    The mission.
 * @param n    The container or meta-command.
 * @param s    The store.
 * @param out  Where the packet's bytes go: the store's, valid until it is
 *             next packed with or freed.
 * @return     Success, XTCE_DYN_STATUS_PACKET, XTCE_DYN_STATUS_UNSUPPORTED,
 *             XTCE_DYN_STATUS_ARGUMENT, or XTCE_DYN_STATUS_INTERNAL if the
 *             packet may take more bytes than the store has room for,
 *             which its mission's largest packet never does. */
xtce_dyn_result xtce_dyn_pack(const xtce_dyn_mission* m, xtce_dyn_node n,
			      xtce_dyn_store* s, xtce_bytes_ref* out);

/** Gives a slot's engineering value.
 *
 * @param m    The mission.
 * @param s    The store.
 * @param h    The slot.
 * @param out  Where the value goes; its bytes are the store's, valid
 *             until it next changes.
 * @param has  Where whether the slot has a value goes, or NULL.
 * @return     Success, or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_store_get(const xtce_dyn_mission* m,
				   xtce_dyn_store* s, xtce_dyn_slot h,
				   xtce_dyn_datum* out, bool* has);

/** Gives a slot's raw value, as Rust's Store::get_raw does: what its
 * encoding holds, before calibration, such as a boolean's integer, 0 or
 * 1, or its text, and an enumeration's integer, or for a time held in an
 * integer or float encoding the count it holds, an integer or a float.
 * A calibrated value or a time set with xtce_dyn_store_set(), or holding
 * its initialValue, has none until a packet holding it is unpacked into
 * the store or a raw value is set: *state is XTCE_DYN_RAW_NOT_YET_ENCODED,
 * which is not a fault.
 *
 * @param m      The mission.
 * @param s      The store.
 * @param h      The slot.
 * @param out    Where the value goes; its bytes are the store's, valid
 *               until it next changes.
 * @param state  Where whether the slot has a raw value goes, an
 *               XTCE_DYN_RAW_ constant, or NULL.
 * @return       Success, or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_store_get_raw(const xtce_dyn_mission* m,
				       xtce_dyn_store* s, xtce_dyn_slot h,
				       xtce_dyn_datum* out,
				       xtce_dyn_raw_state* state);

/** Gives the value a slot of a node must hold: the constant an argument
 * assignment or an == restriction criterion gives it, whether packing
 * writes that value or checks it.
 *
 * @param m     The mission.
 * @param node  The container or meta-command.
 * @param h     The slot.
 * @param out   Where the value goes; its bytes are the mission's, valid
 *              while it lives.
 * @param has   Where whether something fixes the slot goes, or NULL.
 * @return      Success, or XTCE_DYN_STATUS_ARGUMENT for a handle that
 *              isn't the mission's. */
xtce_dyn_result xtce_dyn_required(const xtce_dyn_mission* m,
				  xtce_dyn_node node, xtce_dyn_slot h,
				  xtce_dyn_datum* out, bool* has);

/** Sets a slot's engineering value.
 *
 * @param m  The mission.
 * @param s  The store.
 * @param h  The slot.
 * @param d  The value.
 * @return   Success, XTCE_DYN_STATUS_SET if the value can't be the
 *           slot's, or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_store_set(const xtce_dyn_mission* m,
				   xtce_dyn_store* s, xtce_dyn_slot h,
				   const xtce_dyn_datum* d);

/** Sets a slot's raw value, which packing writes as it is, not
 * calibrated; the slot has no engineering value until one is set or
 * unpacked. The value is checked against its encoding and, unless
 * xtce_dyn_store_skip_raw_range_check() turned that off, against the
 * type's valid ranges: now, those that apply to the raw value (under
 * --resolve-open valid-range-domain:raw, or for a type with no
 * calibrator); when the packet is packed, those that apply to the
 * calibrated value, through the calibrator.
 *
 * @param m  The mission.
 * @param s  The store.
 * @param h  The slot.
 * @param d  The value.
 * @return   Success, XTCE_DYN_STATUS_SET if the value can't be the
 *           slot's, such as one outside the valid ranges, or
 *           XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_store_set_raw(const xtce_dyn_mission* m,
				       xtce_dyn_store* s, xtce_dyn_slot h,
				       const xtce_dyn_datum* d);

/** Says whether a store checks a raw value set with
 * xtce_dyn_store_set_raw() against its type's valid ranges, when it is
 * set and when it is packed. The check is made by default; skipping it
 * is the only way to send a raw value outside them. The check against
 * the value's encoding is made all the same.
 *
 * @param s     The store.
 * @param skip  True to skip the check, false to make it again. */
void xtce_dyn_store_skip_raw_range_check(xtce_dyn_store* s, bool skip);

/** Says whether a store skips the check of raw values against their
 * valid ranges (see xtce_dyn_store_skip_raw_range_check()).
 *
 * @param s  The store.
 * @return   True if it skips the check. */
bool xtce_dyn_store_skips_raw_range_check(const xtce_dyn_store* s);

/** Clears a slot's value.
 *
 * @param m  The mission.
 * @param s  The store.
 * @param h  The slot; one that isn't the mission's does nothing. */
void xtce_dyn_store_clear(const xtce_dyn_mission* m, xtce_dyn_store* s,
			  xtce_dyn_slot h);

/** Makes a datum of an integer.
 *
 * @param i  The integer.
 * @return   The datum. */
xtce_dyn_datum xtce_dyn_int_datum(int64_t i);

/** Makes a datum of an enumeration's value.
 *
 * @param i  The value.
 * @return   The datum. */
xtce_dyn_datum xtce_dyn_enum_datum(int64_t i);

/** Makes a datum of a float.
 *
 * @param f  The float.
 * @return   The datum. */
xtce_dyn_datum xtce_dyn_float_datum(double f);

/** Makes a datum of a time.
 *
 * @param f  The time in seconds.
 * @return   The datum. */
xtce_dyn_datum xtce_dyn_time_datum(double f);

/** Makes a datum of a boolean.
 *
 * @param b  The boolean.
 * @return   The datum. */
xtce_dyn_datum xtce_dyn_bool_datum(bool b);

/** Makes a datum of bytes: a string, binary data or a wide integer;
 * called as (kind, bytes, n).
 *
 * @param kind   XTCE_DYN_KIND_STR, XTCE_DYN_KIND_BINARY or
 *               XTCE_DYN_KIND_BIG.
 * @param bytes  The bytes, which the datum borrows.
 * @return       The datum. */
xtce_dyn_datum xtce_dyn_bytes_datum(xtce_dyn_kind kind, xtce_bytes_ref bytes);
#define xtce_dyn_bytes_datum(kind, bytes, n) \
	xtce_dyn_bytes_datum((kind), XTCE_REF0(bytes, n))

/* --- current value tables --- */

/* One slot's entry, copied out of a table: its value, raw value and
 * record.  Its bytes are in the buffer the caller gave. */
typedef struct xtce_dyn_table_entry {
	/* Whether the slot holds a value, and of which kind: an
	 * XTCE_DYN_STATE_ code. */
	int32_t state;
	/* The engineering (calibrated) value; an integer 0 while the state
	 * is XTCE_DYN_STATE_UNSET. */
	xtce_dyn_datum value;
	/* Whether the slot has a raw value: an XTCE_DYN_RAW_ code. */
	xtce_dyn_raw_state raw_state;
	/* The raw value, where raw_state is XTCE_DYN_RAW_VALUE; an integer 0
	 * otherwise. */
	xtce_dyn_datum raw;
	/* What recorded the value: an XTCE_DYN_ORIGIN_ code. */
	int32_t origin;
	/* For XTCE_DYN_ORIGIN_PACKET, the packet's container or
	 * meta-command; no node of any mission (mission 0) otherwise. */
	xtce_dyn_node node;
	/* The time the value was recorded with, in the nanoseconds from an
	 * epoch the program chose that it gave; 0 unless the state is
	 * XTCE_DYN_STATE_RECORDED. */
	int64_t time;
	/* What the value's ValidityCondition gave: an XTCE_DYN_VALIDITY_
	 * code. */
	int32_t validity;
	/* How many values the slot has recorded: 0 while it is unset or
	 * holds its initialValue, one more with each value recorded. */
	uint64_t sequence;
	/* The bytes the value and the raw value take in the buffer,
	 * together: more than the buffer holds where the call failed with
	 * XTCE_DYN_ERROR_CVT_ENTRY_ROOM. */
	size_t need;
} xtce_dyn_table_entry;

/* Each function takes the table's lock for the call alone: an entry is
 * copied out, a string's, binary value's or wide integer's bytes into a
 * buffer the caller gives, so nothing the caller holds borrows from the
 * table.  Two entries read by two calls may therefore be of two states of
 * the table; a reader that must know compares their sequences. */

/** Makes a current value table for a mission, with an entry for every
 * slot, each holding its initialValue where it has one, and every ring of
 * earlier values the mission's references read, so that nothing the table
 * does afterwards allocates.
 *
 * @param m    The mission.
 * @param out  Where the table goes, to free with xtce_dyn_cvt_free; NULL
 *             on failure.
 * @return     Success, XTCE_DYN_STATUS_TABLE, or
 *             XTCE_DYN_STATUS_INTERNAL. */
xtce_dyn_result xtce_dyn_cvt_new(const xtce_dyn_mission* m,
				 xtce_dyn_cvt** out);

/** Frees a current value table.
 *
 * @param t  The table, or NULL. */
void xtce_dyn_cvt_free(xtce_dyn_cvt* t);

/** Copies a slot's entry out of a table: its value, raw value and record,
 * as one state of the table; called as (t, h, out, buf, cap).
 *
 * @param t    The table.
 * @param h    The slot.
 * @param out  Where the entry goes; an unset slot's on failure.
 * @param buf  Where a string's, binary value's or wide integer's bytes go,
 *             the value's first, then the raw value's; the entry's datums
 *             point into it.
 * @return     Success; XTCE_DYN_STATUS_ARGUMENT for a slot of another
 *             mission, or with XTCE_DYN_ERROR_CVT_ENTRY_ROOM for a buffer
 *             too small for the bytes, whose count the result's `n` and
 *             the entry's `need` give, the rest of the entry given all the
 *             same; XTCE_DYN_STATUS_TABLE for a poisoned table. */
xtce_dyn_result xtce_dyn_cvt_entry(const xtce_dyn_cvt* t, xtce_dyn_slot h,
				   xtce_dyn_table_entry* out,
				   xtce_bytes_mut buf);
#define xtce_dyn_cvt_entry(t, h, out, buf, cap) \
	xtce_dyn_cvt_entry((t), (h), (out), XTCE_MUTN_(buf, cap))

/** Copies a value recorded before a slot's latest out of a table, from the
 * slot's ring of earlier values: what a negative instance reads; called
 * as (t, h, back, out, buf, cap).
 *
 * @param t     The table.
 * @param h     The slot.
 * @param back  How many values before the latest: 1 for the one before
 *              it.
 * @param out   Where the entry goes: an unset one while fewer values than
 *              that have come, and on failure.
 * @param buf   Where its bytes go, as xtce_dyn_cvt_entry puts them.
 * @return      As xtce_dyn_cvt_entry's; XTCE_DYN_STATUS_TABLE with
 *              XTCE_DYN_ERROR_CVT_NOT_KEPT for more values back than the
 *              table keeps of the slot, or 0. */
xtce_dyn_result xtce_dyn_cvt_earlier(const xtce_dyn_cvt* t, xtce_dyn_slot h,
				     uint32_t back, xtce_dyn_table_entry* out,
				     xtce_bytes_mut buf);
#define xtce_dyn_cvt_earlier(t, h, back, out, buf, cap) \
	xtce_dyn_cvt_earlier((t), (h), (back), (out), XTCE_MUTN_(buf, cap))

/** Records the values of the packet last unpacked into a scratch in a
 * table, all at once: each slot the packet set gets the packet's value,
 * origin XTCE_DYN_ORIGIN_PACKET, the time given, and one more in its
 * sequence.
 *
 * @param t        The table.
 * @param scratch  What unpacking gave.
 * @param time     The time to record the values with, in nanoseconds from
 *                 an epoch the program chooses.
 * @return         Success; XTCE_DYN_STATUS_ARGUMENT for a scratch of
 *                 another mission; XTCE_DYN_STATUS_TABLE for a scratch
 *                 with no packet decoded whole, a packet holding a
 *                 parameter conditions read from the table more than
 *                 once, or a poisoned table.  The table is unchanged after
 *                 a failure. */
xtce_dyn_result xtce_dyn_cvt_commit(const xtce_dyn_cvt* t,
				    const xtce_dyn_scratch* scratch,
				    int64_t time);

/** Records a value the program gives for a slot in a table: the value, the
 * origin and time given, and one more in its sequence.  Its raw value is as
 * xtce_dyn_store_set leaves it: the value itself where its type has no
 * calibrator, and none until something encodes it for a calibrated value
 * or a time.
 *
 * @param t       The table.
 * @param h       The slot.
 * @param d       The value.
 * @param time    The time to record it with.
 * @param origin  What gives it: XTCE_DYN_ORIGIN_DATA_SOURCE or
 *                XTCE_DYN_ORIGIN_OPERATOR.
 * @return        Success; XTCE_DYN_STATUS_ARGUMENT for a slot of another
 *                mission or a NULL value; XTCE_DYN_STATUS_SET for a value
 *                the slot can't hold; XTCE_DYN_STATUS_TABLE for another
 *                origin, a readOnly parameter set other than as its data
 *                source, or a poisoned table.  The table is unchanged
 *                after a failure. */
xtce_dyn_result xtce_dyn_cvt_set(const xtce_dyn_cvt* t, xtce_dyn_slot h,
				 const xtce_dyn_datum* d, int64_t time,
				 int32_t origin);

/** Gives the most bytes a save of a table takes, fixed when it is made.
 *
 * @param t  The table.
 * @return   The bytes. */
size_t xtce_dyn_cvt_save_size(const xtce_dyn_cvt* t);

/** Saves a table's persistent values into a buffer, as one state of the
 * table, for xtce_dyn_cvt_restored to read back: every entry of a
 * parameter whose persistence isn't false, with its record, and the
 * mission's digest; called as (t, buf, cap, len).
 *
 * @param t    The table.
 * @param buf  Where the save goes: xtce_dyn_cvt_save_size bytes are always
 *             enough.
 * @param len  Where the bytes the save took go, or NULL.
 * @return     Success; XTCE_DYN_STATUS_TABLE for a buffer too small, with
 *             the bytes needed in the result's `n`, or a poisoned
 *             table. */
xtce_dyn_result xtce_dyn_cvt_save(const xtce_dyn_cvt* t, xtce_bytes_mut buf,
				  size_t* len);
#define xtce_dyn_cvt_save(t, buf, cap, len) \
	xtce_dyn_cvt_save((t), XTCE_MUTN_(buf, cap), (len))

/** Makes a current value table from a save of one, as xtce_dyn_cvt_save
 * wrote it: each saved entry with its value, raw value and record, of
 * origin XTCE_DYN_ORIGIN_RESTORE; every other entry as xtce_dyn_cvt_new
 * makes it; called as (m, bytes, n, out, why, why_cap, why_len).
 *
 * @param m        The mission, whose documents and --resolve-open
 *                 readings must be those the save was made with.
 * @param bytes    The save.
 * @param out      Where the table goes, to free with xtce_dyn_cvt_free;
 *                 NULL on failure.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming both digests of a save of another
 *                 mission, or the point and both readings of one made
 *                 under other readings.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success; XTCE_DYN_STATUS_TABLE for bytes that aren't a
 *                 save, a save of another version of the format, of
 *                 another mission, or of the mission read with other
 *                 --resolve-open readings; XTCE_DYN_STATUS_SET for a
 *                 saved value its slot refuses. */
xtce_dyn_result xtce_dyn_cvt_restored(const xtce_dyn_mission* m,
				      xtce_bytes_ref bytes, xtce_dyn_cvt** out,
				      xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_cvt_restored(m, bytes, n, out, why, why_cap, why_len) \
	xtce_dyn_cvt_restored((m), XTCE_REF0(bytes, n), (out),        \
			      XTCE_MUTN_(why, why_cap), (why_len))

/** Unpacks a packet as xtce_dyn_unpack does, reading each value a
 * condition of it reads that the packet doesn't hold from a current value
 * table, under the table's read lock for the call; called as (m, n, data,
 * len, t, scratch, out).
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param data     The packet.
 * @param t        The table.
 * @param scratch  Where its values go.
 * @param out      Where the node it turned out to be goes, or NULL.
 * @return         As xtce_dyn_unpack's; XTCE_DYN_STATUS_TABLE for a
 *                 poisoned table. */
xtce_dyn_result xtce_dyn_unpack_with(const xtce_dyn_mission* m,
				     xtce_dyn_node n, xtce_bytes_ref data,
				     const xtce_dyn_cvt* t,
				     xtce_dyn_scratch* scratch,
				     xtce_dyn_node* out);
#define xtce_dyn_unpack_with(m, n, data, len, t, scratch, out)            \
	xtce_dyn_unpack_with((m), (n), XTCE_REF0(data, len), (t), (scratch), \
			     (out))

/** Recognises and unpacks a packet as xtce_dyn_classify does, reading each
 * value a condition of it reads that the packet doesn't hold from a
 * current value table, under the table's read lock for the call; called
 * as (m, n, data, len, t, scratch, out).
 *
 * @param m        The mission.
 * @param n        The container or meta-command to start from.
 * @param data     The packet.
 * @param t        The table.
 * @param scratch  Where its values go.
 * @param out      Where the node it turned out to be goes, or NULL.
 * @return         As xtce_dyn_classify's; XTCE_DYN_STATUS_TABLE for a
 *                 poisoned table. */
xtce_dyn_result xtce_dyn_classify_with(const xtce_dyn_mission* m,
				       xtce_dyn_node n, xtce_bytes_ref data,
				       const xtce_dyn_cvt* t,
				       xtce_dyn_scratch* scratch,
				       xtce_dyn_node* out);
#define xtce_dyn_classify_with(m, n, data, len, t, scratch, out)       \
	xtce_dyn_classify_with((m), (n), XTCE_REF0(data, len), (t),    \
			       (scratch), (out))

/** Measures a packet as xtce_dyn_measure does, reading each value a
 * condition of it reads that the packet doesn't hold from a current value
 * table, under the table's read lock for the call; called as (m, n, data,
 * len, t, scratch, what, count).
 *
 * @param m        The mission.
 * @param n        The container.
 * @param data     The bytes so far.
 * @param t        The table.
 * @param scratch  Working space.
 * @param what     Where what was found goes: an XTCE_DYN_MEASURED_
 *                 constant.
 * @param count    Where its count goes.
 * @return         Success, or a failure's result. */
xtce_dyn_result xtce_dyn_measure_with(const xtce_dyn_mission* m,
				      xtce_dyn_node n, xtce_bytes_ref data,
				      const xtce_dyn_cvt* t,
				      xtce_dyn_scratch* scratch,
				      xtce_dyn_measured* what, size_t* count);
#define xtce_dyn_measure_with(m, n, data, len, t, scratch, what, count)  \
	xtce_dyn_measure_with((m), (n), XTCE_REF0(data, len), (t),       \
			      (scratch), (what), (count))

/** Packs a packet as xtce_dyn_pack does, reading each value a condition of
 * it reads that the packet doesn't carry, such as a command container
 * entry's IncludeCondition on a parameter, from a current value table,
 * under the table's read lock for the call.
 *
 * @param m    The mission.
 * @param n    The container or meta-command.
 * @param s    The store of the packet's values.
 * @param t    The table.
 * @param out  Where the packet's bytes go: the store's, valid until it is
 *             next packed with or freed.
 * @return     As xtce_dyn_pack's; XTCE_DYN_STATUS_TABLE for a poisoned
 *             table. */
xtce_dyn_result xtce_dyn_pack_with(const xtce_dyn_mission* m,
				   xtce_dyn_node n, xtce_dyn_store* s,
				   const xtce_dyn_cvt* t, xtce_bytes_ref* out);

/* --- alarms and algorithms' outputs --- */

/** Called with each alarm's level.
 *
 * @param ctx      The context.
 * @param pattern  The value's name from XTCE names, `[]` where each index
 *                 goes, such as "Grid[][]" or "Recs[].Temp", without a
 *                 NUL.
 * @param len      Its bytes.
 * @param index    Its indices, as XTCE numbers them (each dimension from
 *                 its StartingIndex), one for each `[]`.
 * @param rank     How many there are, at most XTCE_PK_MAX_RANK.
 * @param level    Its xtce_pk_level, or -1 if it has no value. */
typedef void (*xtce_dyn_level_fn)(void* ctx, const char* pattern,
				  size_t len, const unsigned* index,
				  size_t rank, int level);

/* The value of an algorithm's output, as xtce_dyn_derived gives it: what
 * xtce_pk_output holds but the output's name, with an enumeration's label
 * given by its bytes. */
typedef struct xtce_dyn_output {
	/* Whether it has a value. */
	bool present;
	/* The double, if `present`: a float's value.  Under --resolve-open
	 * algorithm-output:typed an integer, enumeration or boolean has the
	 * value of `integer` here too. */
	double value;
	/* What it is: XTCE_PK_OUTPUT_FLOAT, XTCE_PK_OUTPUT_INT,
	 * XTCE_PK_OUTPUT_ENUM or XTCE_PK_OUTPUT_BOOL. */
	int form;
	/* An integer's value, an enumeration's value, or a boolean's 1 or 0,
	 * if `present`. */
	xtce_i128 integer;
	/* An enumeration's label, `label_len` bytes without a NUL, if
	 * `present`; NULL otherwise. */
	const char* label;
	/* The bytes of `label`. */
	size_t label_len;
	/* 0; or, when the double isn't a value of the parameter's type,
	 * XTCE_PK_OUT_OF_RANGE for an integer, or XTCE_PK_INVALID_VALUE for
	 * an enumeration no label of which lists it; XTCE_PK_CALIBRATION
	 * when the calibrator it goes through under --resolve-open
	 * algorithm-output-value:raw gives no value; or XTCE_PK_UNDEFINED
	 * when an operation computing it is undefined. */
	int error;
} xtce_dyn_output;

/** Called with each output of an algorithm.
 *
 * @param ctx   The context.
 * @param name  Its output parameter's XTCE name, as the document gives
 *              it (not generated code's identifier), without a NUL.
 * @param len   Its bytes.
 * @param o     Its value, which lasts only for the call. */
typedef void (*xtce_dyn_output_fn)(void* ctx, const char* name, size_t len,
				   const xtce_dyn_output* o);

/** Called with each field's validity.
 *
 * @param ctx    The context.
 * @param name   The field's XTCE name, as the document gives it (not
 *               generated code's identifier), without a NUL.
 * @param len    Its bytes.
 * @param valid  1 if its ValidityCondition holds, 0 if it doesn't, or -1
 *               when the field or a value the condition reads is absent. */
typedef void (*xtce_dyn_valid_fn)(void* ctx, const char* name, size_t len,
				  int valid);

/** Gives the alarm level of each value with an alarm of the packet last
 * unpacked into a scratch: one for each such value in no array, -1 when it
 * is absent, and one for each element decoded of an array, none when the
 * array is absent; a value whose parameter's ValidityCondition doesn't
 * hold has none (-1).
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each.
 * @param ctx      What `f` is given first.
 * @return         Success, or a failure's result: a packet error of kind
 *                 AlarmFailed or AlarmLevel, naming the value and the custom
 *                 alarm algorithm, when its function gives no level or one
 *                 above 5, severe, or of kind CriterionFailed, naming the
 *                 algorithm, when the function of a custom algorithm in an
 *                 alarm's context or condition, or in a ValidityCondition
 *                 the alarm reads, can't say whether it holds. `f` is still
 *                 called for every value: that one with no level (-1), and
 *                 the others with their levels. When more than one value
 *                 fails, the result names the first. */
xtce_dyn_result xtce_dyn_alarms(const xtce_dyn_mission* m,
				const xtce_dyn_scratch* scratch,
				xtce_dyn_level_fn f, void* ctx);

/** Gives the alarm level of each value the program has set in a store for
 * a container or meta-command whose type is a parameter type a
 * CommandMetaData defines, as --resolve-open command-alarm-check:on-set
 * checks it when it is set (undefined 153), and as xtce_dyn_alarms gives
 * a decoded packet's: -1 for a value not set.
 *
 * @param m    The mission.
 * @param n    The container or meta-command.
 * @param s    The values set.
 * @param f    Called with each.
 * @param ctx  What `f` is given first.
 * @return     Success; XTCE_DYN_STATUS_UNSUPPORTED under any other
 *             reading of command-alarm-check, with a reason naming the
 *             reading in force and on-set; or another failure's
 *             result. */
xtce_dyn_result xtce_dyn_set_alarms(const xtce_dyn_mission* m,
				    xtce_dyn_node n, const xtce_dyn_store* s,
				    xtce_dyn_level_fn f, void* ctx);

/** Gives whether the ValidityCondition of each field of the packet last
 * unpacked into a scratch holds, for each field whose parameter has one.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each.
 * @param ctx      What `f` is given first.
 * @return         Success, or a failure's result: a packet error of kind
 *                 CriterionFailed, naming the algorithm, when the function
 *                 of a custom algorithm in a field's ValidityCondition, or
 *                 in the condition of a field it withholds, can't say
 *                 whether it holds: that field is given -1, and the others
 *                 are still evaluated and given, the result naming the
 *                 first. */
xtce_dyn_result xtce_dyn_validity(const xtce_dyn_mission* m,
				  const xtce_dyn_scratch* scratch,
				  xtce_dyn_valid_fn f, void* ctx);

/** Makes a monitor, the alarm state that change ranges and minimum
 * violations count from one packet to the next.
 *
 * @param m    The mission.
 * @param out  Where the monitor goes, to free with xtce_dyn_monitor_free;
 *             NULL on failure.
 * @return     Success, or XTCE_DYN_STATUS_INTERNAL. */
xtce_dyn_result xtce_dyn_monitor_new(const xtce_dyn_mission* m,
				     xtce_dyn_monitor** out);

/** Frees a monitor.
 *
 * @param mon  The monitor, or NULL. */
void xtce_dyn_monitor_free(xtce_dyn_monitor* mon);

/** Gives the alarm level of each value with an alarm of the packet last
 * unpacked into a scratch as xtce_dyn_alarms does, counting change ranges
 * and minimum violations in a monitor, which keeps each member's and
 * element's own; a sample whose ValidityCondition doesn't hold is neither
 * counted nor recorded, nor is an element not decoded.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param mon      The monitor.
 * @param t        The packet's time, in seconds.
 * @param f        Called with each.
 * @param ctx      What `f` is given first.
 * @return         Success, or a failure's result: a packet error of kind
 *                 PercentOfZero, naming the value, when a change range's
 *                 change is a percentage of a sample of 0, which can't be
 *                 judged under the resolve argument
 *                 "percent-change-baseline-zero:error". `f` is still
 *                 called for every value: that one with no level (-1),
 *                 its sample recorded but not counted, and the others
 *                 with their levels. A custom algorithm that fails, as
 *                 xtce_dyn_alarms says, is such an error too. When more
 *                 than one value can't be judged, the result names the
 *                 first. */
xtce_dyn_result xtce_dyn_monitor_alarms(const xtce_dyn_mission* m,
					const xtce_dyn_scratch* scratch,
					xtce_dyn_monitor* mon, double t,
					xtce_dyn_level_fn f, void* ctx);

/** Gives each output of the MathAlgorithms and CustomAlgorithms of the
 * packet last unpacked into a scratch: a CustomAlgorithm's from the
 * function xtce_dyn_set_outputs set, none if none is set.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each.
 * @param ctx      What `f` is given first.
 * @return         Success, or a failure's result: a packet error of kind
 *                 CriterionFailed, naming the algorithm, when, under the
 *                 resolve argument "validity-effect:withhold", the function
 *                 of a custom algorithm in the ValidityCondition of a value
 *                 an algorithm reads can't say whether it holds: that output
 *                 is given as absent, and the others are still given, the
 *                 result naming the first. */
xtce_dyn_result xtce_dyn_derived(const xtce_dyn_mission* m,
				 const xtce_dyn_scratch* scratch,
				 xtce_dyn_output_fn f, void* ctx);

/* --- streams --- */

/** Gives how many streams the mission has.
 *
 * @param m  The mission.
 * @return   The count. */
size_t xtce_dyn_stream_count(const xtce_dyn_mission* m);

/** Writes one stream's qualified name; called as (m, i, buf, len).
 *
 * @param m    The mission.
 * @param i    Its place in the list.
 * @param buf  Where the name goes.
 * @return     The bytes the name takes, without its NUL; 0 past the
 *             end. */
size_t xtce_dyn_stream_name(const xtce_dyn_mission* m, size_t i,
			    xtce_bytes_mut buf);
#define xtce_dyn_stream_name(m, i, buf, len) \
	xtce_dyn_stream_name((m), (i), XTCE_MUTN_(buf, len))

/** Makes a stream's frame synchronizer, which keeps the mission alive until it
 * is freed; the functions of the stream's algorithms must be set first; called
 * as (m, path, out, why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param path     The stream's qualified name.
 * @param out      Where the stream goes, to free with xtce_dyn_deframer_free;
 *                 NULL on failure.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, XTCE_DYN_STATUS_LOOKUP or
 *                 XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_stream(const xtce_dyn_mission* m, const char* path,
				xtce_dyn_deframer** out, xtce_bytes_mut why,
				size_t* why_len);
#define xtce_dyn_stream(m, path, out, why, why_cap, why_len)          \
	xtce_dyn_stream((m), (path), (out), XTCE_MUTN_(why, why_cap), \
			(why_len))

/** Frees a stream's frame synchronizer.
 *
 * @param d  The stream, or NULL. */
void xtce_dyn_deframer_free(xtce_dyn_deframer* d);

/** Called with each frame a stream completes.
 *
 * @param ctx    The context.
 * @param frame  The frame.
 * @param len    Its bytes. */
typedef void (*xtce_dyn_frame_fn)(void* ctx, const uint8_t* frame,
				  size_t len);

/** Takes a stream's next bytes, calling a function with each frame they
 * complete, without allocating; called as (d, data, len, f, ctx, why,
 * why_cap, why_len).
 *
 * @param d        The stream.
 * @param data     The bytes, in the order they arrive.
 * @param f        Called with each frame.
 * @param ctx      What `f` is given first.
 * @param why      Where the whole message goes on failure, as snprintf
 *                 writes it, naming the stream and its InvertAlgorithm
 *                 or DecodingAlgorithm, or the state.
 * @param why_len  Where the bytes the whole message takes go, without its
 *                 NUL, or NULL.
 * @return         Success, or XTCE_DYN_STATUS_PACKET with
 *                 XTCE_DYN_ERROR_INVERT when the InvertAlgorithm of the
 *                 stream, or of one its input comes from, gives no
 *                 answer, or one that is neither 0 nor 1, or with
 *                 XTCE_DYN_ERROR_DECODE when the DecodingAlgorithm of such
 *                 a CustomStream returns false, or with
 *                 XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK when, under
 *                 --resolve-open frames-given:reject, the bytes complete
 *                 a frame of one of them whose pattern was found outside
 *                 Lock, or with XTCE_DYN_ERROR_FRAME_TOO_LONG when, under
 *                 --resolve-open frame-too-long:reject, they complete a
 *                 frame of one of them longer than the largest container
 *                 it holds; any of these stops it: the rest of the bytes
 *                 are not taken. */
xtce_dyn_result xtce_dyn_deframer_push(xtce_dyn_deframer* d,
				       xtce_bytes_ref data,
				       xtce_dyn_frame_fn f, void* ctx,
				       xtce_bytes_mut why, size_t* why_len);
#define xtce_dyn_deframer_push(d, data, len, f, ctx, why, why_cap,   \
			       why_len)                              \
	xtce_dyn_deframer_push((d), XTCE_REF0(data, len), (f), (ctx), \
			       XTCE_MUT0((why), (why_cap)), (why_len))

/** Gives where the synchronizer of a stream, or of one its input comes
 * from, stands: its state, how far Verify or Check has got, whether
 * AutoInvert has inverted the stream, and how many times it has entered
 * each state.  It allocates nothing.
 *
 * @param d      The stream.
 * @param depth  Which stream: 0 for this one, 1 for the one its input
 *               comes from, 2 for that one's, and so on.
 * @param out    Where the status goes; left alone when there is none.
 * @return       Whether there is a status: false where there is no stream
 *               that deep, or it has no sync states (a VariableFrameStream
 *               or a CustomStream). */
bool xtce_dyn_deframer_status(const xtce_dyn_deframer* d, size_t depth,
			      xtce_pk_sync_status* out);

/** Gives the container each frame of a stream is; called as (m, path, out, is,
 * why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param path     The stream's qualified name.
 * @param out      Where the container goes, or NULL.
 * @param is       Where whether its frames are a container's goes, rather than
 *                 a CustomStream's, or NULL.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, XTCE_DYN_STATUS_LOOKUP or
 *                 XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_stream_container(const xtce_dyn_mission* m,
					  const char* path, xtce_dyn_node* out,
					  bool* is, xtce_bytes_mut why,
					  size_t* why_len);
#define xtce_dyn_stream_container(m, path, out, is, why, why_cap, why_len) \
	xtce_dyn_stream_container((m), (path), (out), (is),                \
				  XTCE_MUTN_(why, why_cap), (why_len))

/* --- lone values --- */

/** Looks a parameter type up from a base; called as (m, base, path, out, why,
 * why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The type's path.
 * @param out      Where the type goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_parameter_type(const xtce_dyn_mission* m,
					xtce_dyn_space base, const char* path,
					xtce_dyn_type* out, xtce_bytes_mut why,
					size_t* why_len);
#define xtce_dyn_parameter_type(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_parameter_type((m), (base), (path), (out),                \
				XTCE_MUTN_(why, why_cap), (why_len))

/** Looks an argument type up from a base, as xtce_dyn_parameter_type looks a
 * parameter type up; called as (m, base, path, out, why, why_cap, why_len).
 *
 * @param m        The mission.
 * @param base     The SpaceSystem the path is relative to.
 * @param path     The type's path.
 * @param out      Where the type goes.
 * @param why      Where the whole message goes on failure, as snprintf writes
 *                 it, naming the path and the places tried.
 * @param why_len  Where the bytes the whole message takes go, without its NUL,
 *                 or NULL.
 * @return         Success, or XTCE_DYN_STATUS_LOOKUP. */
xtce_dyn_result xtce_dyn_argument_type(const xtce_dyn_mission* m,
				       xtce_dyn_space base, const char* path,
				       xtce_dyn_type* out, xtce_bytes_mut why,
				       size_t* why_len);
#define xtce_dyn_argument_type(m, base, path, out, why, why_cap, why_len) \
	xtce_dyn_argument_type((m), (base), (path), (out),                \
			       XTCE_MUTN_(why, why_cap), (why_len))

/** Gives how many scalars a value of a type has.
 *
 * @param m  The mission.
 * @param h  The type.
 * @param n  Where the count goes.
 * @return   Whether the count is fixed and `n` isn't NULL. */
bool xtce_dyn_value_count(const xtce_dyn_mission* m, xtce_dyn_type h,
			  size_t* n);

/** Gives one scalar of a value of a type: its path within the value, and
 * its type; called as (m, h, i, ty_out, buf, len, path_len).
 *
 * @param m         The mission.
 * @param h         The type.
 * @param i         The scalar's place.
 * @param ty_out    Where its type goes, or NULL.
 * @param buf       Where its path goes.
 * @param path_len  Where the bytes its path takes go, or NULL.
 * @return          Success, or XTCE_DYN_STATUS_ARGUMENT if there is no
 *                  such scalar. */
xtce_dyn_result xtce_dyn_value_type(const xtce_dyn_mission* m,
				    xtce_dyn_type h, size_t i,
				    xtce_dyn_type* ty_out, xtce_bytes_mut buf,
				    size_t* path_len);
#define xtce_dyn_value_type(m, h, i, ty_out, buf, len, path_len)         \
	xtce_dyn_value_type((m), (h), (i), (ty_out), XTCE_MUTN_(buf, len), \
			    (path_len))

/** Gives the most bytes a value of a type takes.
 *
 * @param m  The mission.
 * @param h  The type.
 * @param n  Where the bytes go.
 * @return   Whether there is a bound and `n` isn't NULL. */
bool xtce_dyn_max_encoded_bytes(const xtce_dyn_mission* m, xtce_dyn_type h,
				size_t* n);

/** Makes storage for encoding and decoding values of a type.
 *
 * @param m    The mission.
 * @param h    The type.
 * @param out  Where the storage goes, to free with
 *             xtce_dyn_value_space_free; NULL on failure.
 * @return     Success, or XTCE_DYN_STATUS_ARGUMENT for a handle that isn't
 *             the mission's. */
xtce_dyn_result xtce_dyn_value_space_new(const xtce_dyn_mission* m,
					 xtce_dyn_type h,
					 xtce_dyn_value_space** out);

/** Frees storage for values.
 *
 * @param s  The storage, or NULL. */
void xtce_dyn_value_space_free(xtce_dyn_value_space* s);

/** Encodes a value of a type from its scalars; called as (m, h, s,
 * values, count, out, len, written).
 *
 * @param m        The mission.
 * @param h        The type.
 * @param s        Storage made for the type.
 * @param values   The scalars, in the order xtce_dyn_value_type lists
 *                 them.
 * @param out      Where the bytes go.
 * @param written  Where the bytes written go.
 * @return         Success, XTCE_DYN_STATUS_SET if the scalars don't
 *                 encode or don't fit, or XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_encode(const xtce_dyn_mission* m, xtce_dyn_type h,
				xtce_dyn_value_space* s,
				xtce_dyn_datums_ref values, xtce_bytes_mut out,
				size_t* written);
#define xtce_dyn_encode(m, h, s, values, count, out, len, written)        \
	xtce_dyn_encode((m), (h), (s),                                    \
			XTCE_LIT_(xtce_dyn_datums_ref, (values),          \
				  (size_t)(count)),                       \
			XTCE_MUTN_(out, len), (written))

/** Decodes a value of a type into its scalars; called as (m, h, s, data,
 * len, out, count, used).
 *
 * @param m     The mission.
 * @param h     The type.
 * @param s     Storage made for the type; the strings, binary values and
 *              wide integers decoded are its, valid until it is next
 *              used.
 * @param data  The bytes, the value first.
 * @param out   Where the scalars go, as many as the type has, in the
 *              order xtce_dyn_value_type lists them; what they held isn't
 *              read.
 * @param used  Where the bytes the value took go.
 * @return      Success, XTCE_DYN_STATUS_PACKET if the bytes don't decode or
 *              `out` has room for another number of scalars, or
 *              XTCE_DYN_STATUS_ARGUMENT. */
xtce_dyn_result xtce_dyn_decode(const xtce_dyn_mission* m, xtce_dyn_type h,
				xtce_dyn_value_space* s, xtce_bytes_ref data,
				xtce_dyn_datums_mut out, size_t* used);
#define xtce_dyn_decode(m, h, s, data, len, out, count, used)             \
	xtce_dyn_decode((m), (h), (s), XTCE_REF0(data, len),              \
			XTCE_LIT_(xtce_dyn_datums_mut, (out),             \
				  (size_t)(count)),                       \
			(used))

#ifdef __cplusplus
} /* extern "C" */

/* --- C++ (libtcsxtce-parse) -------------------------------------------- */

/* C++23 classes and functions, in namespace tcsxtce, over libtcsxtce-
 * parse's C functions above; there is no second library, and nothing
 * here is linked unless it is used.  They hold the C objects in classes
 * that free them, and give what a call that can fail makes as a
 * std::expected of it or of a tcsxtce::Error, which wraps the C call's
 * xtce_dyn_result or xtce_parse_error.  A C++ compiler older than C++23
 * sees the C declarations alone.
 *
 * Each class that owns a C object has static factories -- make(), or
 * Tree's read() and read_file() -- which give the object or why it
 * couldn't be made; it is movable and not copyable, and frees its object
 * when it goes.  Nothing here allocates but what the C calls do, the
 * strings that path_of(), kind() and Error::message() give, the
 * message of a document that couldn't be read or written, and the XML
 * and digests that write() and digest() give: reading and writing XTCE
 * are for setting up.  The calls a program makes once set up -- unpack,
 * measure, commit, pack, get, set, encode, decode, push -- allocate
 * nothing, and neither does Error::describe().
 *
 * Threads: as the C declarations above say.  A Mission may be used
 * from several threads at once through its const members once its
 * algorithms are set (set_* need it alone, and no Deframer made from it);
 * a Store, Scratch, Monitor, Deframer or ValueSpace may be moved to
 * another thread, but is used by one thread at a time; a Tree is
 * as xtce_read's tree; an Error is plain data that any thread may
 * copy. */

#if __cplusplus >= 202302L

#include <array>
#include <cstddef>
#include <cstdint>
#include <expected>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>
#include <vector>

namespace tcsxtce {

class Mission;

/** Gives text the codec writes, as snprintf does, as a string.
 *
 * @param f  Writes the text into the buffer it is given, and gives the
 *           bytes the text takes.
 * @return   The text. */
template <class F>
std::string text(F f) {
	std::string s(f(static_cast<char*>(nullptr), std::size_t{0}), '\0');
	f(s.data(), s.size() + 1);
	return s;
}

/* One thing reading a mission found wrong, and where it is, as an
 * xtce_dyn_read_error holds it. */
struct Issue {
	/* The document it is in, by its place in the order given, from 0;
	 * SIZE_MAX for an issue in no one document. */
	std::size_t document = SIZE_MAX;
	/* The name of the file it is in: the document's own, or that of a
	 * file an xi:include put in place; empty with no document. */
	std::string name;
	/* The line it is on, from 1; 0 where it isn't on one. */
	std::size_t line = 0;
	/* The column, from 1, counted in characters; 0 where it isn't on a
	 * line, or where only its line is known. */
	std::size_t column = 0;
	/* What is wrong, without where. */
	std::string message;
};

/* Why a call failed: the C call's xtce_dyn_result, and, for a lookup
 * or a document that couldn't be read or written, the whole message the
 * call gave, which the result's codes can't hold: the path and the
 * places tried, or what the reader said, with the line and column it
 * is on; and, for a mission that couldn't be read, each issue and where
 * it is.  A call that gives only an xtce_parse_error -- reading or
 * writing a tree, or a digest -- fails with XTCE_DYN_STATUS_READ and
 * XTCE_DYN_ERROR_READ, as reading a mission does. */
class Error {
public:
	/** Wraps a result.
	 *
	 * @param r       The C call's result.
	 * @param detail  The whole message the call gave, if it gave
	 *                one. */
	explicit Error(const xtce_dyn_result& r, std::string detail = {})
		: r_(r), detail_(std::move(detail)) {}

	/** Wraps a failure to read or write XTCE.
	 *
	 * @param e  The failure, as the library filled it in.
	 * @param r  The C call's result, if it gave one besides. */
	explicit Error(const xtce_parse_error& e,
		       const xtce_dyn_result& r = read_failure())
		: r_(r), detail_(e.message), line_(e.line),
		  column_(e.column) {}

	/** Wraps a failure to read a mission.
	 *
	 * @param r  The C call's result.
	 * @param e  Why, as the call gave it, or nullptr. */
	Error(const xtce_dyn_result& r, const xtce_dyn_read_error* e)
		: r_(r), line_(r.line), column_(r.column) {
		if (e == nullptr) return;
		detail_ = text([&](char* b, std::size_t n) {
			std::size_t len = 0;
			xtce_dyn_read_error_text(e, b, n, &len);
			return len;
		});
		std::size_t count = xtce_dyn_read_error_issues(e);
		for (std::size_t i = 0; i < count; i++) {
			xtce_dyn_issue at{};
			xtce_dyn_read_error_issue(e, i, &at);
			Issue issue;
			issue.document = at.document;
			issue.line = at.line;
			issue.column = at.column;
			issue.name = text([&](char* b, std::size_t n) {
				std::size_t len = 0;
				xtce_dyn_read_error_name(e, i, b, n, &len);
				return len;
			});
			issue.message = text([&](char* b, std::size_t n) {
				std::size_t len = 0;
				xtce_dyn_read_error_message(e, i, b, n, &len);
				return len;
			});
			issues_.push_back(std::move(issue));
		}
	}

	/** Gives the C call's result.
	 *
	 * @return  The result. */
	const xtce_dyn_result& result() const noexcept { return r_; }

	/** Gives the kind of failure.
	 *
	 * @return  An XTCE_DYN_STATUS_ code. */
	int status() const noexcept { return r_.status; }

	/** Gives which error it is.
	 *
	 * @return  An XTCE_DYN_ERROR_ code. */
	int error() const noexcept { return r_.error; }

	/** Gives the document a mission's first issue is in.
	 *
	 * @return  Its place in the order given, from 0, or SIZE_MAX for
	 *          an issue in no one document and the other failures. */
	std::size_t document() const noexcept { return r_.document; }

	/** Gives the name of the file a mission's first issue is in.
	 *
	 * @return  The name, or empty when there is none. */
	std::string_view name() const noexcept {
		if (issues_.empty()) return {};
		return issues_.front().name;
	}

	/** Gives each issue of a mission that couldn't be read, and where
	 * it is.
	 *
	 * @return  The issues, in the order found; none for the other
	 *          failures. */
	const std::vector<Issue>& issues() const noexcept { return issues_; }

	/** Gives the line of the document the failure is on.
	 *
	 * @return  The 1-based line, or 0 when not tied to one. */
	std::size_t line() const noexcept { return line_; }

	/** Gives the column of the document the failure is on.
	 *
	 * @return  The 1-based column, or 0 when not tied to one or when
	 *          only the line is known. */
	std::size_t column() const noexcept { return column_; }

	/** Writes the message the result's codes hold into a buffer, as
	 * snprintf does, without allocating: without the path of a
	 * lookup or the reader's words, which message() gives.
	 *
	 * @param buf  Where it goes; may be nullptr when `len` is 0.
	 * @param len  The room there.
	 * @param m    The mission the call was given, to name the field
	 *             or node the error is about, or nullptr.
	 * @return     The bytes the message takes, without its NUL. */
	std::size_t describe(char* buf, std::size_t len,
			     const Mission* m = nullptr) const noexcept;

	/** Gives the whole message: the one the call gave, or else the
	 * one the result's codes hold.
	 *
	 * @param m  The mission the call was given, or nullptr.
	 * @return   The message. */
	std::string message(const Mission* m = nullptr) const {
		if (!detail_.empty()) return detail_;
		return text([&](char* b, std::size_t n) {
			return describe(b, n, m);
		});
	}

private:
	/** Gives the result of a call that gives only an
	 * xtce_parse_error.
	 *
	 * @return  XTCE_DYN_STATUS_READ and XTCE_DYN_ERROR_READ, about
	 *          nothing. */
	static xtce_dyn_result read_failure() noexcept {
		xtce_dyn_result r{};
		r.status = XTCE_DYN_STATUS_READ;
		r.error = XTCE_DYN_ERROR_READ;
		r.at = SIZE_MAX;
		r.document = SIZE_MAX;
		return r;
	}

	/* The C call's result. */
	xtce_dyn_result r_;
	/* The whole message the call gave, or nothing. */
	std::string detail_;
	/* The 1-based line of the document, or 0. */
	std::size_t line_ = 0;
	/* The 1-based column of the document, or 0. */
	std::size_t column_ = 0;
	/* Each issue of a mission that couldn't be read, or none. */
	std::vector<Issue> issues_;
};

/* What a call that can fail gives: a value, or why there is none. */
template <class T>
using Result = std::expected<T, Error>;

/** Gives a C call's result as a Result.
 *
 * @param r  The result.
 * @return   Nothing, or the error. */
inline Result<void> check(const xtce_dyn_result& r) {
	if (r.status == XTCE_DYN_STATUS_OK) return {};
	return std::unexpected(Error(r));
}

/** Gives a C call's result, and the value it made, as a Result.
 *
 * @param r  The result.
 * @param v  The value the call made.
 * @return   The value, or the error. */
template <class T>
Result<T> check(const xtce_dyn_result& r, T&& v) {
	if (r.status == XTCE_DYN_STATUS_OK) return std::forward<T>(v);
	return std::unexpected(Error(r));
}


/** Runs a C call that gives a value and, on failure, the whole message,
 * as a Result: the message goes into room on the stack, so that success
 * allocates nothing, and only a failure whose message is longer is asked
 * again.
 *
 * @param f  Makes the call, given where the value goes, the buffer, its
 *           room, and where the bytes the message takes go.
 * @return   The value, or the error with the whole message. */
template <class T, class F>
Result<T> look(F f) {
	T v{};
	char why[256];
	std::size_t len = 0;
	xtce_dyn_result r = f(&v, why, sizeof why, &len);
	if (r.status == XTCE_DYN_STATUS_OK) return v;
	std::string s(why, len < sizeof why ? len : sizeof why - 1);
	if (len >= sizeof why) {
		s.assign(len, '\0');
		f(&v, s.data(), len + 1, &len);
	}
	return std::unexpected(Error(r, std::move(s)));
}

/* Documents as the library's slices, which point somewhere even when
 * there are none. */
class Docs {
public:
	/** Makes the slices of some documents.
	 *
	 * @param docs  The documents, which must outlive this. */
	explicit Docs(std::span<const std::string_view> docs) {
		for (std::string_view d : docs)
			refs_.push_back(XTCE_REF0(d.data(), d.size()));
	}

	/** Gives the first slice, for the C functions.
	 *
	 * @return  It, or an empty slice's when there are none. */
	const xtce_bytes_ref* data() const noexcept {
		return refs_.empty() ? &none_ : refs_.data();
	}

	/** Gives how many documents there are.
	 *
	 * @return  The count. */
	std::size_t size() const noexcept { return refs_.size(); }

private:
	/* The documents' slices. */
	std::vector<xtce_bytes_ref> refs_;
	/* What data() gives when there are none. */
	xtce_bytes_ref none_ = XTCE_REF("", 0);
};

/** Runs a C call that sets an algorithm's function and, on failure,
 * gives the whole message, as a Result.  The call is made once only, as
 * a setter that fails has already freed its context: the message goes
 * into room on the stack, and one longer than that is cut short.
 *
 * @param f  Makes the call, given the buffer, its room, and where the
 *           bytes the message takes go.
 * @return   Nothing, or the error with the whole message. */
template <class F>
Result<void> said(F f) {
	char why[1024];
	std::size_t len = 0;
	xtce_dyn_result r = f(why, sizeof why, &len);
	if (r.status == XTCE_DYN_STATUS_OK) return {};
	std::size_t n = len < sizeof why ? len : sizeof why - 1;
	return std::unexpected(Error(r, std::string(why, n)));
}

/* An object the C library made, which this frees when it goes: the base
 * of the classes that own one.  Movable, not copyable. */
template <class T, void (*Free)(T*)>
class Owned {
public:
	Owned(const Owned&) = delete;
	Owned& operator=(const Owned&) = delete;

	/** Takes another's object.
	 *
	 * @param o  The other, left holding nothing. */
	Owned(Owned&& o) noexcept : p_(std::exchange(o.p_, nullptr)) {}

	/** Frees the object held, and takes another's.
	 *
	 * @param o  The other, left holding nothing.
	 * @return   This. */
	Owned& operator=(Owned&& o) noexcept {
		if (this != &o) {
			Free(p_);
			p_ = std::exchange(o.p_, nullptr);
		}
		return *this;
	}

	/** Frees the object. */
	~Owned() { Free(p_); }

	/** Gives the C object, for the C functions.
	 *
	 * @return  It; nullptr once moved from. */
	T* get() const noexcept { return p_; }

protected:
	/** Holds an object.
	 *
	 * @param p  The object, which this frees. */
	explicit Owned(T* p) noexcept : p_(p) {}

private:
	/* The object, or nullptr. */
	T* p_;
};

/* --- reading and writing XTCE, and digests ---------------------------- */

/* A tree that the library made, which frees it when it goes. */
class Tree : public Owned<xtce_space_system_type, xtce_tree_free> {
public:
	/** Reads an XTCE document into a tree.
	 *
	 * @param xml  The document.
	 * @param obs  The callbacks to call with each element, or nullptr.
	 * @param ctx  What to pass to each callback.
	 * @return     The tree, or why the document couldn't be read or
	 *             a callback stopped reading. */
	static Result<Tree> read(std::string_view xml,
				 const xtce_observer* obs = nullptr,
				 void* ctx = nullptr) {
		xtce_parse_error err{};
		xtce_space_system_type* t =
			::xtce_read(xml.data(), xml.size(), obs, ctx, &err);
		if (t == nullptr) return std::unexpected(Error(err));
		return Tree(t);
	}

	/** Reads the XTCE document in a file into a tree.
	 *
	 * @param path  The file's name.
	 * @param obs   The callbacks to call with each element, or nullptr.
	 * @param ctx   What to pass to each callback.
	 * @return      The tree, or why the file or the document couldn't
	 *              be read or a callback stopped reading. */
	static Result<Tree> read_file(const std::string& path,
				      const xtce_observer* obs = nullptr,
				      void* ctx = nullptr) {
		xtce_parse_error err{};
		xtce_space_system_type* t =
			::xtce_read_file(path.c_str(), obs, ctx, &err);
		if (t == nullptr) return std::unexpected(Error(err));
		return Tree(t);
	}

	/** Gives the root SpaceSystem.
	 *
	 * @return  It. */
	xtce_space_system_type& operator*() const noexcept {
		return *get();
	}

	/** Gives the root SpaceSystem's members.
	 *
	 * @return  It. */
	xtce_space_system_type* operator->() const noexcept {
		return get();
	}

private:
	/** Holds a tree.
	 *
	 * @param t  The tree, which this frees. */
	explicit Tree(xtce_space_system_type* t) noexcept : Owned(t) {}
};

/** Writes a tree as an XTCE document.
 *
 * @param t       The tree: one the library made, or the program's own.
 * @param indent  Whether to lay the XML out on indented lines.
 * @return        The XML, or why the tree holds what it may not (see
 *                xtce_write). */
inline Result<std::string> write(const xtce_space_system_type& t,
				 bool indent = true) {
	xtce_parse_error err{};
	xtce_xml* x = ::xtce_write(&t, indent, &err);
	if (x == nullptr) return std::unexpected(Error(err));
	std::string out(reinterpret_cast<const char*>(x->bytes), x->len);
	::xtce_xml_free(x);
	return out;
}

/** Runs one of the C digest functions.
 *
 * @param f  Makes the call, given where the hex goes and the failure.
 * @return   The digest as lowercase hex, or why it couldn't be computed. */
template <class F>
Result<std::string> hex_digest(F f) {
	char hex[XTCE_DIGEST_HEX_SIZE];
	xtce_parse_error err{};
	if (f(hex, &err) != XTCE_PARSE_OK)
		return std::unexpected(Error(err));
	return std::string(hex);
}

/** Computes the digest of an XTCE document.
 *
 * @param text  The document.
 * @return      The digest as lowercase hex, or why the document couldn't
 *              be read. */
inline Result<std::string> digest(std::string_view text) {
	return hex_digest([&](char* hex, xtce_parse_error* err) {
		return ::xtce_digest(text.data(), text.size(), hex, err);
	});
}

/** Computes the digest of the XTCE document in a file.
 *
 * @param path  The file's name.
 * @return      The digest as lowercase hex, or why the file or document
 *              couldn't be read. */
inline Result<std::string> digest_file(const std::string& path) {
	return hex_digest([&](char* hex, xtce_parse_error* err) {
		return ::xtce_digest_file(path.c_str(), hex, err);
	});
}

/** Computes the digest of a set of XTCE documents.
 *
 * @param texts  The documents, in any order.
 * @return       The digest as lowercase hex, or why a document couldn't
 *               be read. */
inline Result<std::string> digest_set(
	std::span<const std::string_view> texts) {
	Docs d(texts);
	return hex_digest([&](char* hex, xtce_parse_error* err) {
		return ::xtce_digest_set(d.data(), d.size(), hex, err);
	});
}

/** Computes the digest of the set of XTCE documents in some files.
 *
 * @param paths  The files' names, in any order.
 * @return       The digest as lowercase hex, or why a file or document
 *               couldn't be read. */
inline Result<std::string> digest_files(
	std::span<const std::string> paths) {
	std::vector<const char*> names;
	for (const std::string& p : paths) names.push_back(p.c_str());
	/* The library's slices point somewhere, even when empty. */
	const char* none = "";
	return hex_digest([&](char* hex, xtce_parse_error* err) {
		return ::xtce_digest_files(names.empty() ? &none
							 : names.data(),
					   names.size(), hex, err);
	});
}

/* --- the run-time codec ------------------------------------------------ */

/* Whether values whose size has no largest value may allocate while a
 * mission runs: the XTCE_DYN_DYNAMIC_ALLOCATIONS flag. */
enum class DynamicAllocations : bool {
	/* No: nothing allocates once the mission is read. */
	Off = false,
	/* Yes: such values grow as they need. */
	On = true,
};

/* A mission: its XTCE documents read and resolved, which its streams
 * keep alive while they exist. */
class Mission : public Owned<xtce_dyn_mission, xtce_dyn_mission_free> {
public:
	/** Reads and resolves a mission from documents in memory.
	 *
	 * @param docs     The documents, in the order they build on one
	 *                 another.
	 * @param resolve  A --resolve-open value, or nullptr for the
	 *                 defaults.
	 * @param dynamic  Whether values whose size has no largest value
	 *                 may allocate while it runs.
	 * @param matched  A --match-implementation value, or nullptr for
	 *                 none.
	 * @param names    The name messages give each document, such as
	 *                 its file's path, one for each in the same order;
	 *                 none, or a nullptr, to name it "document N".
	 * @param allowed  An --allow-behaviour value, or nullptr for none.
	 * @param schemas  The directory to look for OMG's XTCE schema in
	 *                 first, as --schema-dir names one, or nullptr to
	 *                 look only in the user's data directory and a
	 *                 checkout's references/.
	 * @param rooms    The room, in bytes, of each session variable's
	 *                 string or binary value that its type doesn't
	 *                 bound, by its parameter's path, as
	 *                 xtce_dyn_mission_read_table takes them.
	 * @param depth    The most values before the latest a condition may
	 *                 read from a current value table.
	 * @return         The mission, or why it couldn't be read, with
	 *                 each issue and where it is. */
	static Result<Mission>
	make(std::span<const std::string_view> docs,
	     const char* resolve = nullptr,
	     DynamicAllocations dynamic = DynamicAllocations::Off,
	     const char* matched = nullptr,
	     std::span<const char* const> names = {},
	     const char* allowed = nullptr,
	     const char* schemas = nullptr,
	     std::span<const xtce_dyn_session_room> rooms = {},
	     std::uint32_t depth = XTCE_DYN_HISTORY_DEPTH) {
		std::vector<xtce_dyn_document> d;
		for (std::size_t i = 0; i < docs.size(); i++)
			d.push_back(XTCE_DYN_DOC(
				i < names.size() ? names[i] : nullptr,
				docs[i].empty() ? "" : docs[i].data(),
				docs[i].size()));
		/* The library's slices point somewhere, even when empty. */
		xtce_dyn_document none = XTCE_DYN_DOC(nullptr, "", 0);
		xtce_dyn_mission* m = nullptr;
		xtce_dyn_read_error* e = nullptr;
		std::uint32_t flags =
			dynamic == DynamicAllocations::On
				? XTCE_DYN_DYNAMIC_ALLOCATIONS
				: 0;
		xtce_dyn_result r = xtce_dyn_mission_read_table(
			d.empty() ? &none : d.data(), d.size(), resolve,
			matched, allowed, flags, nullptr, schemas,
			rooms.empty() ? nullptr : rooms.data(), rooms.size(),
			depth, &m, &e);
		if (r.status != XTCE_DYN_STATUS_OK) {
			Error err(r, e);
			xtce_dyn_read_error_free(e);
			return std::unexpected(std::move(err));
		}
		return Mission(m);
	}

	/** Gives the mission's top SpaceSystem.
	 *
	 * @return  Its handle. */
	xtce_dyn_space top() const noexcept { return xtce_dyn_top(get()); }

	/** Gives the mission's digest, as xtce-digest computes it.
	 *
	 * @return  Its XTCE_DIGEST_SIZE bytes. */
	std::array<std::uint8_t, XTCE_DIGEST_SIZE> digest() const noexcept {
		std::array<std::uint8_t, XTCE_DIGEST_SIZE> d{};
		xtce_dyn_mission_digest(get(), d.data());
		return d;
	}

	/** Looks a SpaceSystem up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path.
	 * @return      Its handle, or why there is none. */
	Result<xtce_dyn_space> space_system(xtce_dyn_space base,
					    const char* path) const {
		return look<xtce_dyn_space>(
			[&](xtce_dyn_space* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_space_system(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks a container up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path.
	 * @return      Its handle, or why there is none. */
	Result<xtce_dyn_node> container(xtce_dyn_space base,
					const char* path) const {
		return look<xtce_dyn_node>(
			[&](xtce_dyn_node* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_container(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks a meta-command up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path.
	 * @return      Its handle, or why there is none. */
	Result<xtce_dyn_node> meta_command(xtce_dyn_space base,
					   const char* path) const {
		return look<xtce_dyn_node>(
			[&](xtce_dyn_node* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_meta_command(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks a parameter's slot up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path, to a scalar.
	 * @return      Its slot, or why there is none. */
	Result<xtce_dyn_slot> parameter(xtce_dyn_space base,
					const char* path) const {
		return look<xtce_dyn_slot>(
			[&](xtce_dyn_slot* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_parameter(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks the slots of a parameter's whole value up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path.
	 * @return      Its slots, or why there are none. */
	Result<xtce_dyn_slots> parameter_slots(xtce_dyn_space base,
					       const char* path) const {
		return look<xtce_dyn_slots>(
			[&](xtce_dyn_slots* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_parameter_slots(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks an argument's slot of a meta-command up.
	 *
	 * @param n     The meta-command.
	 * @param name  The argument's name, to a scalar.
	 * @return      Its slot, or why there is none. */
	Result<xtce_dyn_slot> argument(xtce_dyn_node n,
				       const char* name) const {
		return look<xtce_dyn_slot>(
			[&](xtce_dyn_slot* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_argument(
					get(), n, name, o, w, room, l);
			});
	}

	/** Looks the slots of an argument's whole value up.
	 *
	 * @param n     The meta-command.
	 * @param name  The argument's name.
	 * @return      Its slots, or why there are none. */
	Result<xtce_dyn_slots> argument_slots(xtce_dyn_node n,
					      const char* name) const {
		return look<xtce_dyn_slots>(
			[&](xtce_dyn_slots* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_argument_slots(
					get(), n, name, o, w, room, l);
			});
	}

	/** Looks the slot of an entry of a node up by its name.
	 *
	 * @param n     The container or meta-command.
	 * @param name  The entry's name, to a scalar.
	 * @return      Its slot, or why there is none. */
	Result<xtce_dyn_slot> entry(xtce_dyn_node n, const char* name) const {
		return look<xtce_dyn_slot>(
			[&](xtce_dyn_slot* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_entry(
					get(), n, name, o, w, room, l);
			});
	}

	/** Looks the slots of an entry's whole value up by its name.
	 *
	 * @param n     The container or meta-command.
	 * @param name  The entry's name.
	 * @return      Its slots, or why there are none. */
	Result<xtce_dyn_slots> entry_slots(xtce_dyn_node n,
					   const char* name) const {
		return look<xtce_dyn_slots>(
			[&](xtce_dyn_slots* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_entry_slots(
					get(), n, name, o, w, room, l);
			});
	}

	/** Looks a parameter type up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The type's path.
	 * @return      The type, or why there is none. */
	Result<xtce_dyn_type> parameter_type(xtce_dyn_space base,
					     const char* path) const {
		return look<xtce_dyn_type>(
			[&](xtce_dyn_type* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_parameter_type(
					get(), base, path, o, w, room, l);
			});
	}

	/** Looks an argument type up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The type's path.
	 * @return      The type, or why there is none. */
	Result<xtce_dyn_type> argument_type(xtce_dyn_space base,
					    const char* path) const {
		return look<xtce_dyn_type>(
			[&](xtce_dyn_type* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_argument_type(
					get(), base, path, o, w, room, l);
			});
	}

	/** Gives a slot's type.
	 *
	 * @param s  The slot.
	 * @return   Its type, or why there is none. */
	Result<xtce_dyn_type> slot_type(xtce_dyn_slot s) const {
		xtce_dyn_type h{};
		return check(xtce_dyn_slot_type(get(), s, &h), std::move(h));
	}

	/* One Unit of a slot's type's UnitSet, with the schema's defaults
	 * for the attributes not given. */
	struct Unit {
		/* Its text content, as written, such as "m". */
		std::string text;
		/* Its power, the unit's exponent: 1 when not given. */
		double power;
		/* Its factor, as written: "1" when not given. */
		std::string factor;
		/* Its form: an XTCE_DYN_UNIT_FORM_ code,
		 * XTCE_DYN_UNIT_FORM_CALIBRATED when not given. */
		xtce_dyn_unit_form form;
		/* Its description, if it gives one. */
		std::optional<std::string> description;
	};

	/** Gives the Units of a slot's type's UnitSet, in document order:
	 * for a parameter or argument its type's, for a member or element
	 * its own type's, as inherited from a base type, as --resolve-open
	 * base-type-merge reads it (contradictory 9).  Unlike the C calls
	 * beneath it, it allocates the strings and the vector it gives.
	 *
	 * @param s  The slot.
	 * @return   The Units, none for a type with no UnitSet or a time,
	 *           or why they can't be given. */
	Result<std::vector<Unit>> units(xtce_dyn_slot s) const {
		return all<Unit>(xtce_dyn_unit_count(get(), s),
				 [&](std::size_t i) { return unit_at(s, i); });
	}

	/** Gives one of the Units of a slot's type.
	 *
	 * @param s  The slot.
	 * @param i  The Unit's place.
	 * @return   The Unit, or why it can't be given. */
	Result<Unit> unit_at(xtce_dyn_slot s, std::size_t i) const {
		xtce_dyn_unit_info v{};
		xtce_dyn_result r = xtce_dyn_unit(get(), s, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<3>(
			{ XTCE_DYN_TEXT_UNIT, XTCE_DYN_TEXT_FACTOR,
			  XTCE_DYN_TEXT_DESCRIPTION },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_unit_text(get(), s, i, w, b, n,
							  l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [text, factor, description] = *t;
		std::optional<std::string> d;
		if (v.has_description) d = std::move(description);
		return Unit{std::move(text), v.power, std::move(factor),
			    v.form, std::move(d)};
	}

	/* What a SpaceSystem says of itself, with the XTCE 1.3 schema's
	 * defaults for the attributes not given. */
	struct SpaceSystemInfo {
		/* Its Header's classification, "NotClassified" where the
		 * Header leaves it out; none where it has no Header. */
		std::optional<std::string> classification;
		/* Its systemType: an XTCE_DYN_SYSTEM_TYPE_ code,
		 * XTCE_DYN_SYSTEM_TYPE_UNKNOWN when not given. */
		xtce_dyn_system_type system_type;
		/* Its assetType, as written: "unknown" when not given. */
		std::string asset_type;
	};

	/** Gives what a SpaceSystem says of itself.  Unlike the C calls
	 * beneath it, it allocates the strings it gives.
	 *
	 * @param h  The SpaceSystem.
	 * @return   The information, or why it can't be given, such as
	 *           XTCE_DYN_ERROR_TOP for the top. */
	Result<SpaceSystemInfo> space_system_info(xtce_dyn_space h) const {
		xtce_dyn_space_system_info v{};
		xtce_dyn_result r = xtce_dyn_space_system_details(get(), h, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<2>(
			{ XTCE_DYN_TEXT_CLASSIFICATION,
			  XTCE_DYN_TEXT_ASSET_TYPE },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_space_system_text(get(), h, w,
								  b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [classification, asset_type] = *t;
		std::optional<std::string> c;
		if (v.has_classification) c = std::move(classification);
		return SpaceSystemInfo{std::move(c), v.system_type,
				       std::move(asset_type)};
	}

	/** Looks a named item up from a base: by its absolute path, or one
	 * relative to the base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param kind  What kind of item it is: an XTCE_DYN_ITEM_ code.
	 * @param path  The path.
	 * @return      Its handle, or why there is none. */
	Result<xtce_dyn_item> item(xtce_dyn_space base,
				   xtce_dyn_item_kind kind,
				   const char* path) const {
		return look<xtce_dyn_item>(
			[&](xtce_dyn_item* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_find_item(get(), base, kind,
							  path, o, w, room,
							  l);
			});
	}

	/* One AncillaryData of an item, with the schemas' default
	 * mimeType where it leaves it out. */
	struct AncillaryData {
		/* Its name. */
		std::string name;
		/* Its text content, as written. */
		std::string value;
		/* Its mimeType, as written: "text/plain" when not given. */
		std::string mime_type;
		/* Its href, if it gives one. */
		std::optional<std::string> href;
	};

	/** Gives the AncillaryData of an item's AncillaryDataSet, in
	 * document order; a type's as inherited from its base type, as
	 * --resolve-open base-type-merge reads it (contradictory 9); a
	 * container's, command container's or meta-command's its own and
	 * then each base's, nearest first (incomplete 33).  Unlike the C
	 * calls beneath it, it allocates the strings and the vector it
	 * gives.
	 *
	 * @param h  The item.
	 * @return   The AncillaryData, none for an item with no
	 *           AncillaryDataSet, or why they can't be given. */
	Result<std::vector<AncillaryData>>
	ancillary_data(xtce_dyn_item h) const {
		return all<AncillaryData>(
			xtce_dyn_ancillary_count(get(), h),
			[&](std::size_t i) { return ancillary_at(h, i); });
	}

	/** Gives one of an item's AncillaryData.
	 *
	 * @param h  The item.
	 * @param i  The AncillaryData's place.
	 * @return   The AncillaryData, or why it can't be given. */
	Result<AncillaryData> ancillary_at(xtce_dyn_item h,
					   std::size_t i) const {
		xtce_dyn_ancillary_info v{};
		xtce_dyn_result r = xtce_dyn_ancillary(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<4>(
			{ XTCE_DYN_TEXT_ANCILLARY_NAME,
			  XTCE_DYN_TEXT_ANCILLARY_VALUE,
			  XTCE_DYN_TEXT_MIME_TYPE, XTCE_DYN_TEXT_HREF },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_ancillary_text(get(), h, i, w,
							       b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [name, value, mime_type, href] = *t;
		std::optional<std::string> ref;
		if (v.has_href) ref = std::move(href);
		return AncillaryData{std::move(name), std::move(value),
				     std::move(mime_type), std::move(ref)};
	}

	/** Gives a parameter's ParameterProperties, with the schemas'
	 * defaults for the attributes not given.
	 *
	 * @param h  The parameter, as item() gives it.
	 * @return   Them, with `present` false where the parameter gives
	 *           none, or why they can't be given, such as
	 *           XTCE_DYN_ERROR_NOT_PARAMETER. */
	Result<xtce_dyn_parameter_properties_info>
	parameter_properties(xtce_dyn_item h) const {
		xtce_dyn_parameter_properties_info v{};
		return check(xtce_dyn_parameter_properties(get(), h, &v),
			     std::move(v));
	}

	/* An algorithm's AlgorithmText, with the schemas' default
	 * language where it leaves it out. */
	struct AlgorithmText {
		/* Its language, as written: "pseudo" when not given. */
		std::string language;
		/* Its text content, as written. */
		std::string text;
	};

	/* What an algorithm of an AlgorithmSet says of itself. */
	struct AlgorithmInfo {
		/* Its thread, false when not given; none for a
		 * MathAlgorithm, which has no such attribute. */
		std::optional<bool> thread;
		/* Its AlgorithmText, if it gives one. */
		std::optional<AlgorithmText> text;
	};

	/** Gives what an algorithm of an AlgorithmSet says of itself.
	 * Unlike the C calls beneath it, it allocates the strings it
	 * gives.
	 *
	 * @param h  The algorithm, as item() gives it.
	 * @return   The information, or why it can't be given, such as
	 *           XTCE_DYN_ERROR_NOT_ALGORITHM. */
	Result<AlgorithmInfo> algorithm_info(xtce_dyn_item h) const {
		xtce_dyn_algorithm_info v{};
		xtce_dyn_result r = xtce_dyn_algorithm_details(get(), h, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<2>(
			{ XTCE_DYN_TEXT_LANGUAGE,
			  XTCE_DYN_TEXT_ALGORITHM_TEXT },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_algorithm_text(get(), h, w, b,
							       n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [language, text] = *t;
		AlgorithmInfo a;
		if (v.has_thread) a.thread = v.thread;
		if (v.has_text)
			a.text = AlgorithmText{std::move(language),
					       std::move(text)};
		return a;
	}

	/** Gives the own sizeInBits of a slot's integer type, as inherited
	 * from its base type, 32 where not given; not its encoding's.
	 *
	 * @param s  The slot.
	 * @return   The size, or why it can't be given, such as
	 *           XTCE_DYN_ERROR_NOT_INTEGER. */
	Result<std::int64_t> integer_size(xtce_dyn_slot s) const {
		std::int64_t v = 0;
		return check(xtce_dyn_integer_size(get(), s, &v), std::move(v));
	}

	/** Gives the characterWidth of a slot's string type, all of
	 * Unicode where the type gives none.
	 *
	 * @param s  The slot.
	 * @return   The width, or why it can't be given, such as
	 *           XTCE_DYN_ERROR_NOT_STRING. */
	Result<xtce_dyn_character_width_info>
	character_width(xtce_dyn_slot s) const {
		xtce_dyn_character_width_info v{};
		return check(xtce_dyn_character_width(get(), s, &v),
			     std::move(v));
	}

	/** Gives a SpaceSystem's path.
	 *
	 * @param h  The SpaceSystem.
	 * @return   Its path; empty for a handle that isn't the mission's. */
	std::string path_of(xtce_dyn_space h) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_path_of_space(get(), h, b, n);
		});
	}

	/** Gives a container's or meta-command's path.
	 *
	 * @param h  The node.
	 * @return   Its path; empty for a handle that isn't the mission's. */
	std::string path_of(xtce_dyn_node h) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_path_of_node(get(), h, b, n);
		});
	}

	/** Gives a slot's path.
	 *
	 * @param h  The slot.
	 * @return   Its path; empty for a handle that isn't the mission's. */
	std::string path_of(xtce_dyn_slot h) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_path_of_slot(get(), h, b, n);
		});
	}

	/** Gives the kind of a slot's type: int, float, enum, bool,
	 * string, binary or time.
	 *
	 * @param h  The slot.
	 * @return   The kind; empty for a handle that isn't the mission's. */
	std::string kind(xtce_dyn_slot h) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_slot_kind(get(), h, b, n);
		});
	}

	/** Gives a type's kind, as kind() of a slot does.
	 *
	 * @param h  The type.
	 * @return   The kind; empty for a handle that isn't the mission's. */
	std::string kind(xtce_dyn_type h) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_type_kind(get(), h, b, n);
		});
	}

	/** Says whether a type is calibrated.
	 *
	 * @param h  The type.
	 * @return   Whether it is. */
	bool calibrated(xtce_dyn_type h) const noexcept {
		return xtce_dyn_type_calibrated(get(), h);
	}

	/** Shows a value of a type as text, as the type's ToString's
	 * NumberFormat asks.
	 *
	 * @param h  The type.
	 * @param v  The value: an integer or a float.
	 * @return   The text, or the error xtce_dyn_type_format gives. */
	Result<std::string> format(xtce_dyn_type h,
				   const xtce_dyn_datum& v) const {
		// Room for most values; more where the format asks for many
		// digits, up to 16 MiB.
		std::string s(64, '\0');
		for (;;) {
			std::size_t n = 0;
			xtce_dyn_result r = xtce_dyn_type_format(
				get(), h, &v, s.data(), s.size(), &n);
			if (r.error == XTCE_DYN_ERROR_FORMAT &&
			    r.packet == XTCE_PK_NO_SPACE &&
			    s.size() < (std::size_t{1} << 24)) {
				s.resize(s.size() * 4);
				continue;
			}
			s.resize(n);
			return check(r, std::move(s));
		}
	}

	/** Gives how many labels an enumerated type has.
	 *
	 * @param h  The type.
	 * @return   The count; 0 for another type. */
	std::size_t label_count(xtce_dyn_type h) const noexcept {
		return xtce_dyn_type_label_count(get(), h);
	}

	/* One label of an enumerated type. */
	struct Label {
		/* The label. */
		std::string label;
		/* Its value. */
		std::int64_t value;
	};

	/** Gives one label of an enumerated type.
	 *
	 * @param h  The type.
	 * @param i  The label's place.
	 * @return   The label, or nothing if there is no such label. */
	std::optional<Label> label(xtce_dyn_type h, std::size_t i) const {
		if (i >= label_count(h)) return std::nullopt;
		Label l{{}, 0};
		l.label = text([&](char* b, std::size_t n) {
			return xtce_dyn_type_label(get(), h, i, b, n,
						   &l.value);
		});
		return l;
	}

	/** Says whether a container is abstract.
	 *
	 * @param h  The container or meta-command.
	 * @return   Whether it is. */
	bool is_abstract(xtce_dyn_node h) const noexcept {
		return xtce_dyn_is_abstract(get(), h);
	}

	/** Gives the most bytes a packet of a node takes.
	 *
	 * @param h  The container or meta-command.
	 * @return   The bytes, or 0 if there is no bound. */
	std::size_t max_bytes(xtce_dyn_node h) const noexcept {
		return xtce_dyn_max_bytes(get(), h);
	}

	/** Gives the value a slot of a node must hold: the constant an
	 * argument assignment or an == restriction criterion gives it.
	 *
	 * @param node  The container or meta-command.
	 * @param h     The slot.
	 * @return      The value, nothing if nothing fixes the slot, or
	 *              why it can't be given. */
	Result<std::optional<xtce_dyn_datum>> required(xtce_dyn_node node,
						       xtce_dyn_slot h) const {
		xtce_dyn_datum d = xtce_dyn_int_datum(0);
		bool has = false;
		xtce_dyn_result r =
			xtce_dyn_required(get(), node, h, &d, &has);
		std::optional<xtce_dyn_datum> o;
		if (has) o = d;
		return check(r, std::move(o));
	}

	/** Gives how many scalars a value of a type has.
	 *
	 * @param h  The type.
	 * @return   The count, or nothing if it isn't fixed. */
	std::optional<std::size_t> value_count(xtce_dyn_type h) const {
		std::size_t n = 0;
		if (!xtce_dyn_value_count(get(), h, &n)) return std::nullopt;
		return n;
	}

	/** Gives the most bytes a value of a type takes.
	 *
	 * @param h  The type.
	 * @return   The bytes, or nothing if there is no bound. */
	std::optional<std::size_t> max_encoded_bytes(xtce_dyn_type h) const {
		std::size_t n = 0;
		if (!xtce_dyn_max_encoded_bytes(get(), h, &n))
			return std::nullopt;
		return n;
	}

	/* One scalar of a value of a type. */
	struct Scalar {
		/* Its path within the value. */
		std::string path;
		/* Its type. */
		xtce_dyn_type type;
	};

	/** Gives one scalar of a value of a type.
	 *
	 * @param h  The type.
	 * @param i  The scalar's place.
	 * @return   The scalar, or why there is none. */
	Result<Scalar> value_type(xtce_dyn_type h, std::size_t i) const {
		Scalar s{{}, {}};
		std::size_t len = 0;
		xtce_dyn_result r = xtce_dyn_value_type(get(), h, i, &s.type,
							nullptr, 0, &len);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		s.path.resize(len);
		r = xtce_dyn_value_type(get(), h, i, nullptr, s.path.data(),
					len + 1, nullptr);
		return check(r, std::move(s));
	}

	/** Gives how many algorithms the mission's packets need functions
	 * for.
	 *
	 * @return  The count. */
	std::size_t algorithm_count() const noexcept {
		return xtce_dyn_algorithm_count(get());
	}

	/* One algorithm the mission's packets need a function for. */
	struct Algorithm {
		/* Its name. */
		std::string name;
		/* The kind of function it needs, such as criterion. */
		std::string kind;
		/* Whether its function is set. */
		bool set;
	};

	/** Gives one algorithm the mission's packets need a function for.
	 *
	 * @param i  Its place in the list.
	 * @return   The algorithm, or why there is none. */
	Result<Algorithm> algorithm(std::size_t i) const {
		Algorithm a{{}, {}, false};
		std::size_t nl = 0, kl = 0;
		// Measured first, as snprintf does, then written.
		xtce_dyn_result r = xtce_dyn_algorithm(
			get(), i, nullptr, 0, &nl, nullptr, 0, &kl, nullptr);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		a.name.resize(nl);
		a.kind.resize(kl);
		r = xtce_dyn_algorithm(get(), i, a.name.data(), nl + 1,
				       nullptr, a.kind.data(), kl + 1,
				       nullptr, &a.set);
		return check(r, std::move(a));
	}

	/* A reference to a parameter that a condition, a ReturnParmRef or
	 * a PercentComplete reads, as the document names it. */
	struct ParamRef {
		/* The parameter's qualified name. */
		std::string parameter;
		/* The members and indexes after its name, as `.Member[2]`,
		 * or empty for the whole value. */
		std::string path;
		/* Which instance: 0 the latest, -1 the one before, and so
		 * on. */
		std::int64_t instance;
		/* Whether its calibrated value is read, rather than its raw
		 * value. */
		bool calibrated;
	};

	/* One input of a custom algorithm, as its InputSet gives it. */
	struct AlgorithmInput {
		/* What it is: an XTCE_DYN_ALGORITHM_INPUT_ code. */
		xtce_dyn_algorithm_input_kind kind;
		/* Its name: its inputName, else the parameter's name, or a
		 * Constant's constantName. */
		std::string name;
		/* The parameter an InputParameterInstanceRef reads. */
		ParamRef parameter;
		/* A Constant's value, as written. */
		std::string value;
	};

	/* A condition that a verifier or a context significance gives, as
	 * data: a node and its children. */
	struct Condition {
		/* What it is: an XTCE_DYN_CONDITION_ code. */
		xtce_dyn_condition_kind kind;
		/* Its conditions, for XTCE_DYN_CONDITION_ALL and _ANY. */
		std::vector<Condition> children;
		/* The parameter a comparison compares, or whose change a
		 * change's node checks. */
		ParamRef left;
		/* A comparison's operator: an XTCE_DYN_OP_ code. */
		xtce_dyn_op op;
		/* What a comparison compares with: an XTCE_DYN_OPERAND_
		 * code. */
		xtce_dyn_operand operand;
		/* The value compared with, as written, for
		 * XTCE_DYN_OPERAND_VALUE. */
		std::string value;
		/* The parameter compared with, for
		 * XTCE_DYN_OPERAND_PARAMETER. */
		ParamRef right;
		/* The change a change's node looks for. */
		double delta;
		/* A container's or an algorithm's qualified name. */
		std::string name;
		/* What an algorithm's InputSet gives it, in order. */
		std::vector<AlgorithmInput> inputs;
	};

	/* One verifier of a meta-command, as data. */
	struct Verifier {
		/* Its stage: an XTCE_DYN_STAGE_ code. */
		xtce_dyn_stage stage;
		/* Its name, or empty. */
		std::string name;
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* What passes it. */
		Condition condition;
		/* How its window of checking is given: an XTCE_DYN_WINDOW_
		 * code. */
		xtce_dyn_window window;
		/* When checking starts: a duration as written (PT0S where
		 * none is, under --resolve-open
		 * check-window-start:window-origin), or the start's
		 * algorithm's name. */
		std::optional<std::string> start;
		/* When checking stops: a duration, or the stop's
		 * algorithm's name. */
		std::string stop;
		/* What a CheckWindow's times count from: an
		 * XTCE_DYN_RELATIVE_ code. */
		xtce_dyn_relative relative_to;
		/* Its argument restrictions: each argument and its value,
		 * as written; none for every value. */
		std::vector<std::pair<std::string, std::string>> arguments;
		/* A complete or failed verifier's ReturnParmRef. */
		std::optional<ParamRef> returns;
		/* How an execution verifier gives how far the command has
		 * got: an XTCE_DYN_PERCENT_ code. */
		xtce_dyn_percent percent;
		/* A fixed percentage, for XTCE_DYN_PERCENT_FIXED. */
		double percent_fixed;
		/* The parameter whose value gives the percentage, for
		 * XTCE_DYN_PERCENT_PARAMETER. */
		ParamRef percent_parameter;
		/* That parameter's slope. */
		double slope;
		/* That parameter's intercept. */
		double intercept;
		/* What CheckWindowAlgorithms' StartCheck is given, in
		 * order. */
		std::vector<AlgorithmInput> start_inputs;
		/* What its StopTime is given, in order. */
		std::vector<AlgorithmInput> stop_inputs;
		/* A CheckWindow's timeToStartChecking, read into its parts;
		 * nothing if not given or for a window of algorithms. */
		std::optional<xtce_dyn_duration> start_duration;
		/* A CheckWindow's timeToStopChecking, read into its parts;
		 * nothing for a window of algorithms. */
		std::optional<xtce_dyn_duration> stop_duration;
	};

	/* One significance of a meta-command, as data. */
	struct Significance {
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* The context in which it holds, or nothing for a
		 * default. */
		std::optional<Condition> context;
		/* Its reasonForWarning, as written: nothing when not given
		 * (the schemas give it no default), an empty string when
		 * given empty. */
		std::optional<std::string> reason;
		/* Its consequenceLevel: an XTCE_DYN_LEVEL_ code. */
		xtce_dyn_level level;
		/* The qualified name of the SpaceSystem at risk. */
		std::string at_risk;
		/* Whether sending the command waits for someone to
		 * confirm it, as --resolve-open significance-confirm reads
		 * it. */
		bool confirm_required;
	};

	/* One of a meta-command's transmission constraints, as data: a
	 * condition that must hold before the command may be sent. */
	struct Constraint {
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* The condition. */
		Condition condition;
		/* Its argument restrictions: each argument and its value,
		 * as written; none when it applies whatever the
		 * arguments. */
		std::vector<std::pair<std::string, std::string>> arguments;
		/* Its timeOut, a duration as written, if given. */
		std::optional<std::string> time_out;
		/* Whether it may be suspended. */
		bool suspendable;
		/* Its timeOut, read into its parts, if given. */
		std::optional<xtce_dyn_duration> time_out_duration;
		/* Whether the command is held until the condition is true
		 * (--resolve-open constraint-sense:send-when-true), rather
		 * than while it is true (constraint-sense:block-when-true). */
		bool send_when_true;
	};

	/* A meta-command's Interlock, as data: it holds back the next
	 * command until this one reaches a stage of verification. */
	struct Interlock {
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* The qualified name of the SpaceSystem whose next command
		 * it holds back. */
		std::string scope;
		/* Its verificationToWaitFor: an XTCE_DYN_VERIFICATION_
		 * code. */
		xtce_dyn_verification wait_for;
		/* Its verificationProgressPercentage, if given. */
		std::optional<double> percent;
		/* Whether it may be suspended. */
		bool suspendable;
	};

	/* One item of a parameter to set's derivation, as data. */
	struct Postfix {
		/* What it is: an XTCE_DYN_POSTFIX_ code. */
		xtce_dyn_postfix_kind kind;
		/* A ValueOperand, as written; empty for the others. */
		std::string value;
		/* An Operator, as the schema names it; empty for the
		 * others. */
		std::string op;
		/* The parameter a ParameterInstanceRefOperand reads. */
		ParamRef parameter;
		/* The argument an ArgumentInstanceRefOperand reads; empty
		 * for the others. */
		std::string argument;
	};

	/* One of a meta-command's parameters to set, as data. */
	struct ParameterToSet {
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* The parameter. */
		ParamRef parameter;
		/* What gives its value: an XTCE_DYN_SET_ code. */
		xtce_dyn_set_kind kind;
		/* The NewValue, as written, for XTCE_DYN_SET_VALUE. */
		std::string value;
		/* The derivation's items, in postfix order, for
		 * XTCE_DYN_SET_DERIVATION. */
		std::vector<Postfix> derivation;
		/* Its setOnVerification: an XTCE_DYN_VERIFICATION_ code. */
		xtce_dyn_verification set_on;
		/* When it is made, for a setOnVerification of failed: an
		 * XTCE_DYN_FAILED_WHEN_ code, as --resolve-open
		 * set-on-failed and set-on-failed-unverified read it; none
		 * for any other setOnVerification. */
		std::optional<xtce_dyn_failed_when> failed_when;
		/* Whether the program is to check the parameter's alarm when
		 * it sets the value, as --resolve-open
		 * command-alarm-check:on-set reads XTCE (undefined 153). */
		bool check_alarm;
	};

	/* One of a meta-command's parameters whose alarms it suspends, as
	 * data. */
	struct AlarmSuspension {
		/* The qualified name of the meta-command that gives it. */
		std::string by;
		/* The parameter. */
		ParamRef parameter;
		/* Its suspenseTime, a duration as written. */
		std::string time;
		/* Its verifierToTriggerOn: an XTCE_DYN_VERIFICATION_
		 * code. */
		xtce_dyn_verification trigger_on;
		/* Its suspenseTime, read into its parts. */
		xtce_dyn_duration time_duration;
	};

	/* One step of a BlockMetaCommand, as data. */
	struct BlockStep {
		/* The meta-command it sends. */
		xtce_dyn_node command;
		/* The argument values it gives of its own: each argument
		 * and its value, as written. */
		std::vector<std::pair<std::string, std::string>> arguments;
	};

	/** Gives a meta-command's verifiers, as data: its bases' combined
	 * with its own as --resolve-open verifier-inheritance reads them,
	 * in the schema's order of stages.
	 *
	 * @param h  The meta-command.
	 * @return   The verifiers, none for a container, or why they can't
	 *           be given. */
	Result<std::vector<Verifier>> verifiers(xtce_dyn_node h) const {
		return all<Verifier>(
			xtce_dyn_verifier_count(get(), h),
			[&](std::size_t i) { return verifier_at(h, i); });
	}

	/** Gives a meta-command's significances in force, as data, as the
	 * Element Description's Table 4-20 gives them: its
	 * DefaultSignificance, else its nearest base's, then each
	 * ContextSignificance, its own and then each base's in turn.
	 *
	 * @param h  The meta-command.
	 * @return   The significances, none for a container, or why they
	 *           can't be given. */
	Result<std::vector<Significance>> significance(xtce_dyn_node h) const {
		return all<Significance>(
			xtce_dyn_significance_count(get(), h),
			[&](std::size_t i) { return significance_at(h, i); });
	}

	/** Gives the significance a meta-command has when no context's
	 * holds, as the Green Book reads inheritance: its own
	 * DefaultSignificance, else its nearest base's.
	 *
	 * @param h  The meta-command.
	 * @return   The significance, nothing if there is none, or why it
	 *           can't be given. */
	Result<std::optional<Significance>>
	default_significance(xtce_dyn_node h) const {
		std::size_t i = 0;
		bool has = false;
		xtce_dyn_result r =
			xtce_dyn_default_significance(get(), h, &i, &has);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		if (!has) return std::optional<Significance>();
		auto s = significance_at(h, i);
		if (!s) return std::unexpected(s.error());
		return std::optional<Significance>(std::move(*s));
	}

	/** Gives the significances a meta-command has when no context's
	 * holds: at most one, the one default_significance gives, as the
	 * Element Description's Table 4-20 settles inheritance (incomplete
	 * 27). It stays for programs written when --resolve-open
	 * significance-inheritance:additive could give more than one.
	 *
	 * @param h  The meta-command.
	 * @return   The significances, none for a container, or why they
	 *           can't be given. */
	Result<std::vector<Significance>>
	default_significances(xtce_dyn_node h) const {
		return all<Significance>(
			xtce_dyn_default_significance_count(get(), h),
			[&](std::size_t k) -> Result<Significance> {
				std::size_t i = 0;
				xtce_dyn_result r =
					xtce_dyn_default_significance_at(
						get(), h, k, &i);
				if (r.status != XTCE_DYN_STATUS_OK)
					return std::unexpected(Error(r));
				return significance_at(h, i);
			});
	}

	/** Gives a meta-command's transmission constraints, as data: its
	 * own and its bases', in the order --resolve-open
	 * sending-inheritance reads (contradictory 90).
	 *
	 * @param h  The meta-command.
	 * @return   The constraints, none for a container, or why they
	 *           can't be given. */
	Result<std::vector<Constraint>> constraints(xtce_dyn_node h) const {
		return all<Constraint>(
			xtce_dyn_constraint_count(get(), h),
			[&](std::size_t i) { return constraint_at(h, i); });
	}

	/** Gives a meta-command's Interlock, as data: its own, or its
	 * nearest base's.
	 *
	 * @param h  The meta-command.
	 * @return   The Interlock, nothing if there is none, or why it
	 *           can't be given. */
	Result<std::optional<Interlock>> interlock(xtce_dyn_node h) const {
		xtce_dyn_interlock_info v{};
		bool has = false;
		xtce_dyn_result r = xtce_dyn_interlock(get(), h, &v, &has);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		if (!has) return std::optional<Interlock>();
		auto t = texts<2>(
			{ XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_SCOPE },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_interlock_text(get(), h, w, b,
							       n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [by, scope] = *t;
		Interlock out{std::move(by), std::move(scope), v.wait_for,
			      std::nullopt, v.suspendable};
		if (v.has_percent) out.percent = v.percent;
		return std::optional<Interlock>(std::move(out));
	}

	/** Gives a meta-command's parameters to set, as data: its bases'
	 * combined with its own as --resolve-open
	 * parameter-to-set-inheritance reads them.
	 *
	 * @param h  The meta-command.
	 * @return   The parameters to set, none for a container, or why
	 *           they can't be given. */
	Result<std::vector<ParameterToSet>>
	parameters_to_set(xtce_dyn_node h) const {
		return all<ParameterToSet>(
			xtce_dyn_parameter_to_set_count(get(), h),
			[&](std::size_t i) {
				return parameter_to_set_at(h, i);
			});
	}

	/** Gives the parameters whose alarms a meta-command suspends, as
	 * data: its own first, each replacing a base's for the same
	 * parameter.
	 *
	 * @param h  The meta-command.
	 * @return   The suspensions, none for a container, or why they
	 *           can't be given. */
	Result<std::vector<AlarmSuspension>>
	alarm_suspensions(xtce_dyn_node h) const {
		return all<AlarmSuspension>(
			xtce_dyn_alarm_suspension_count(get(), h),
			[&](std::size_t i) {
				return alarm_suspension_at(h, i);
			});
	}

	/* One check of a container's BinaryEncoding, as the document writes
	 * it with the schema's defaults filled in. */
	struct ContainerCheck {
		/* Its kind: an XTCE_DYN_EDC_ code. */
		xtce_dyn_edc_algorithm algorithm;
		/* A Checksum's name as the schema spells it, such as "sum8";
		 * empty for another kind. */
		std::string checksum;
		/* Its reference: an XTCE_DYN_REFERENCE_ code. */
		xtce_dyn_reference reference;
		/* A CRC's reflectData, false when not given; none for
		 * another kind. */
		std::optional<bool> reflect_data;
		/* A CRC's reflectRemainder, false when not given; none for
		 * another kind. */
		std::optional<bool> reflect_remainder;
		/* The slot of the parameter its parameterRef names; none
		 * where it names none, or the parameter has no single
		 * slot. */
		std::optional<xtce_dyn_slot> parameter;
	};

	/** Gives the checks a container's BinaryEncoding gives in its
	 * ErrorDetectCorrect, in document order: those of the container
	 * itself, or of a meta-command's CommandContainer, as written,
	 * whether or not they are computed and verified (under
	 * --resolve-open check-location:ignore one with no parameterRef is
	 * neither; undefined 104).  Unlike the C calls beneath it, it
	 * allocates the strings and the vector it gives.
	 *
	 * @param h  The container or meta-command.
	 * @return   The checks, none for a container that gives none, or
	 *           why they can't be given. */
	Result<std::vector<ContainerCheck>>
	container_checks(xtce_dyn_node h) const {
		return all<ContainerCheck>(
			xtce_dyn_container_check_count(get(), h),
			[&](std::size_t i) {
				return container_check_at(h, i);
			});
	}

	/** Gives one of a container's checks.
	 *
	 * @param h  The container or meta-command.
	 * @param i  The check's place.
	 * @return   The check, or why it can't be given. */
	Result<ContainerCheck> container_check_at(xtce_dyn_node h,
						  std::size_t i) const {
		xtce_dyn_container_check_info v{};
		xtce_dyn_result r = xtce_dyn_container_check(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<1>(
			{ XTCE_DYN_TEXT_NAME },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_container_check_text(
					get(), h, i, w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		ContainerCheck out{v.algorithm, std::move((*t)[0]),
				   v.reference, std::nullopt, std::nullopt,
				   std::nullopt};
		if (v.has_reflect) {
			out.reflect_data = v.reflect_data;
			out.reflect_remainder = v.reflect_remainder;
		}
		if (v.has_parameter) out.parameter = v.parameter;
		return out;
	}

	/* The value an ArgumentAssignment of a container a meta-command
	 * includes assigns in one copy of the container. */
	struct IncludedAssignment {
		/* The argument's name through the includes, as error messages
		 * name it, such as "LimitsContainer[1].Kind". */
		std::string argument;
		/* The qualified name of the meta-command whose assignment it
		 * is. */
		std::string by;
		/* The argumentValue, as written. */
		std::string value;
		/* Who sets it: an XTCE_DYN_SET_BY_ code. */
		xtce_dyn_set_by set_by;
		/* The slot the application sets; none for
		 * XTCE_DYN_SET_BY_CODEC, or where the argument has no single
		 * slot. */
		std::optional<xtce_dyn_slot> slot;
	};

	/** Gives the values the ArgumentAssignments of the containers a
	 * meta-command includes assign, one for each copy of each argument
	 * assigned, in the order of its entries, as --resolve-open
	 * included-assignment reads them (undefined 39): under checked, one
	 * in a conditional or repeated copy is set by the application,
	 * which encoding checks; under fixed, and in a plain copy under
	 * checked, the codec writes it.  Unlike the C calls beneath it, it
	 * allocates the strings and the vector it gives.
	 *
	 * @param h  The meta-command.
	 * @return   The values, none for a container, or why they can't be
	 *           given. */
	Result<std::vector<IncludedAssignment>>
	included_assignments(xtce_dyn_node h) const {
		return all<IncludedAssignment>(
			xtce_dyn_included_assignment_count(get(), h),
			[&](std::size_t i) {
				return included_assignment_at(h, i);
			});
	}

	/** Gives one of the values a meta-command's included containers'
	 * ArgumentAssignments assign.
	 *
	 * @param h  The meta-command.
	 * @param i  The value's place.
	 * @return   The value, or why it can't be given. */
	Result<IncludedAssignment>
	included_assignment_at(xtce_dyn_node h, std::size_t i) const {
		xtce_dyn_included_assignment_info v{};
		xtce_dyn_result r =
			xtce_dyn_included_assignment(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<3>(
			{ XTCE_DYN_TEXT_ARGUMENT, XTCE_DYN_TEXT_BY,
			  XTCE_DYN_TEXT_VALUE },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_included_assignment_text(
					get(), h, i, w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [argument, by, value] = *t;
		IncludedAssignment out{std::move(argument), std::move(by),
				       std::move(value), v.set_by,
				       std::nullopt};
		if (v.has_slot) out.slot = v.slot;
		return out;
	}

	/** Looks a BlockMetaCommand up from a base.
	 *
	 * @param base  The SpaceSystem the path is relative to.
	 * @param path  The path.
	 * @return      Its handle, or why there is none. */
	Result<xtce_dyn_block> block(xtce_dyn_space base,
				     const char* path) const {
		return look<xtce_dyn_block>(
			[&](xtce_dyn_block* o, char* w, std::size_t room,
			    std::size_t* l) {
				return xtce_dyn_block_meta_command(
					get(), base, path, o, w, room, l);
			});
	}

	/** Gives a BlockMetaCommand's path.
	 *
	 * @param h  The block.
	 * @return   Its path, or why it can't be given. */
	Result<std::string> block_path(xtce_dyn_block h) const {
		std::size_t len = 0;
		xtce_dyn_result r = xtce_dyn_block_path(get(), h, nullptr, 0,
							&len);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		std::string out(len, '\0');
		r = xtce_dyn_block_path(get(), h, out.data(), len + 1,
					nullptr);
		return check(r, std::move(out));
	}

	/** Gives a BlockMetaCommand's steps, as data, in the order they
	 * are sent.
	 *
	 * @param h  The block.
	 * @return   The steps, or why they can't be given. */
	Result<std::vector<BlockStep>> block_steps(xtce_dyn_block h) const {
		return all<BlockStep>(
			xtce_dyn_block_step_count(get(), h),
			[&](std::size_t i) { return block_step_at(h, i); });
	}

	/** Sets the function of a custom algorithm's criterion.
	 *
	 * @param name  The algorithm's qualified name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx` once the mission no longer needs
	 *              it, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_criterion(const char* name, xtce_dyn_criterion_fn f,
				   void* ctx = nullptr,
				   xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_criterion(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a CustomAlgorithm of several outputs.
	 *
	 * @param name  The algorithm's qualified name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_outputs(const char* name, xtce_dyn_outputs_fn f,
				 void* ctx = nullptr,
				 xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_outputs(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of an alarm's algorithm.
	 *
	 * @param name  The algorithm's qualified name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_alarm(const char* name, xtce_dyn_alarm_fn f,
			       void* ctx = nullptr,
			       xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_alarm(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a custom checksum.
	 *
	 * @param name  The algorithm's qualified name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_checksum(const char* name, xtce_dyn_checksum_fn f,
				  void* ctx = nullptr,
				  xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_checksum(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a FromBinaryTransformAlgorithm.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_binary_from(const char* name,
				     xtce_dyn_binary_from_fn f,
				     void* ctx = nullptr,
				     xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_binary_from(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a ToBinaryTransformAlgorithm.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_binary_to(const char* name, xtce_dyn_binary_to_fn f,
				   void* ctx = nullptr,
				   xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_binary_to(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function that decodes a time of a custom encoding.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_time_from(const char* name, xtce_dyn_time_from_fn f,
				   void* ctx = nullptr,
				   xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_time_from(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function that encodes a time of a custom encoding.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_time_to(const char* name, xtce_dyn_time_to_fn f,
				 void* ctx = nullptr,
				 xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_time_to(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a CustomStream's DecodingAlgorithm, which
	 * gives what it decodes to xtce_dyn_emit.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_stream_decode(const char* name,
				       xtce_dyn_stream_decode_fn f,
				       void* ctx = nullptr,
				       xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_stream_decode(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a stream's InvertAlgorithm.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_bit_invert(const char* name,
				    xtce_dyn_bit_invert_fn f,
				    void* ctx = nullptr,
				    xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_bit_invert(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a custom checksum whose InputSet has
	 * inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_checksum(const char* name, xtce_dyn_checksum_in_fn f,
			void* ctx = nullptr, xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_checksum_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a binary data's FromBinaryTransformAlgorithm
	 * whose InputSet has inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_binary_from(const char* name,
			xtce_dyn_binary_from_in_fn f, void* ctx = nullptr,
			xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_binary_from_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a binary data's ToBinaryTransformAlgorithm
	 * whose InputSet has inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_binary_to(const char* name, xtce_dyn_binary_to_in_fn f,
			void* ctx = nullptr, xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_binary_to_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function that decodes a time of a custom encoding whose
	 * InputSet has inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_time_from(const char* name, xtce_dyn_time_from_in_fn f,
			void* ctx = nullptr, xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_time_from_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function that encodes a time of a custom encoding whose
	 * InputSet has inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_time_to(const char* name, xtce_dyn_time_to_in_fn f,
			void* ctx = nullptr, xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_time_to_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Sets the function of a CustomStream's DecodingAlgorithm whose
	 * InputSet has inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_stream_decode(const char* name,
			xtce_dyn_stream_decode_in_fn f, void* ctx = nullptr,
			xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_stream_decode_in(get(), name, f,
				ctx, free, w, c, l);
		});
	}

	/** Sets the function of a stream's InvertAlgorithm whose InputSet has
	 * inputs, which the function is given.
	 *
	 * @param name  The algorithm's name.
	 * @param f     The function.
	 * @param ctx   What `f` is given first.
	 * @param free  What frees `ctx`, or nullptr.
	 * @return      Nothing, or why it couldn't be set. */
	Result<void> set_bit_invert(const char* name,
			xtce_dyn_bit_invert_in_fn f, void* ctx = nullptr,
			xtce_dyn_free_fn free = nullptr) {
		return said([&](char* w, std::size_t c, std::size_t* l) {
			return xtce_dyn_set_bit_invert_in(get(), name, f, ctx,
				free, w, c, l);
		});
	}

	/** Gives how many streams the mission has.
	 *
	 * @return  The count. */
	std::size_t stream_count() const noexcept {
		return xtce_dyn_stream_count(get());
	}

	/** Gives one stream's qualified name.
	 *
	 * @param i  Its place in the list.
	 * @return   The name; empty past the end. */
	std::string stream_name(std::size_t i) const {
		return text([&](char* b, std::size_t n) {
			return xtce_dyn_stream_name(get(), i, b, n);
		});
	}

	/** Gives the container each frame of a stream is.
	 *
	 * @param path  The stream's qualified name.
	 * @return      The container, nothing for a CustomStream, or why
	 *              there is no such stream. */
	Result<std::optional<xtce_dyn_node>> stream_container(
		const char* path) const {
		return look<std::optional<xtce_dyn_node>>(
			[&](std::optional<xtce_dyn_node>* o, char* w,
			    std::size_t room, std::size_t* l) {
				xtce_dyn_node c{};
				bool is = false;
				xtce_dyn_result r = xtce_dyn_stream_container(
					get(), path, &c, &is, w, room, l);
				if (is) *o = c;
				return r;
			});
	}

	/** Writes why a call given this mission failed, as Error::describe
	 * does, naming the field or node it is about.
	 *
	 * @param e  The error.
	 * @return   The message. */
	std::string message(const Error& e) const { return e.message(this); }

private:
	/** Holds a mission.
	 *
	 * @param m  The mission, which this frees. */
	explicit Mission(xtce_dyn_mission* m) noexcept : Owned(m) {}

	/** Gives texts the codec writes, each measured, then written.
	 *
	 * @param which  The XTCE_DYN_TEXT_ codes of the texts.
	 * @param f      Writes the text it is given the code of into the
	 *               buffer it is given, of the room it is given, and
	 *               gives the bytes the text takes where it is told.
	 * @return       The texts, in the order of their codes, or why one
	 *               can't be given. */
	template <std::size_t N, class F>
	static Result<std::array<std::string, N>>
	texts(const std::array<xtce_dyn_text, N>& which, F f) {
		std::array<std::string, N> out;
		for (std::size_t j = 0; j < N; j++) {
			std::size_t len = 0;
			xtce_dyn_result r = f(which[j], nullptr, 0, &len);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
			out[j].resize(len);
			r = f(which[j], out[j].data(), len + 1, nullptr);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
		}
		return out;
	}

	/** Gives the inputs of a custom algorithm.
	 *
	 * @param n     How many there are.
	 * @param info  Gives an input's numbers: called as (j, out).
	 * @param text  Writes an input's text: called as (j, which, buf,
	 *              room, len).
	 * @return      The inputs, in order, or why one can't be given. */
	template <class I, class T>
	static Result<std::vector<AlgorithmInput>>
	algorithm_inputs(std::size_t n, const I& info, const T& text) {
		std::vector<AlgorithmInput> out;
		for (std::size_t j = 0; j < n; j++) {
			xtce_dyn_algorithm_input_info a{};
			xtce_dyn_result r = info(j, &a);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
			auto t = texts<4>(
				{ XTCE_DYN_TEXT_NAME, XTCE_DYN_TEXT_PARAMETER,
				  XTCE_DYN_TEXT_PATH, XTCE_DYN_TEXT_VALUE },
				[&](xtce_dyn_text w, char* b, std::size_t room,
				    std::size_t* l) {
					return text(j, w, b, room, l);
				});
			if (!t) return std::unexpected(t.error());
			auto& [name, p, path, value] = *t;
			out.push_back(AlgorithmInput{
				a.kind,
				std::move(name),
				{std::move(p), std::move(path),
				 a.parameter.instance, a.parameter.calibrated},
				std::move(value),
			});
		}
		return out;
	}

	/** Rebuilds a condition from its nodes in pre-order.
	 *
	 * @param k       The place of its root, moved past its last node.
	 * @param info    Gives a node's numbers: called as (k, out).
	 * @param text    Writes a node's text: called as (k, which, buf,
	 *                room, len).
	 * @param input   Gives the numbers of an algorithm's node's input:
	 *                called as (k, j, out).
	 * @param itext   Writes an algorithm's node's input's text: called
	 *                as (k, j, which, buf, room, len).
	 * @return        The condition, or why it can't be given. */
	template <class I, class T, class II, class IT>
	static Result<Condition> condition(std::size_t& k, const I& info,
					   const T& text, const II& input,
					   const IT& itext) {
		xtce_dyn_condition_info c{};
		xtce_dyn_result r = info(k, &c);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		std::size_t at = k++;
		auto t = texts<6>(
			{ XTCE_DYN_TEXT_LEFT_PARAMETER, XTCE_DYN_TEXT_LEFT_PATH,
			  XTCE_DYN_TEXT_VALUE, XTCE_DYN_TEXT_RIGHT_PARAMETER,
			  XTCE_DYN_TEXT_RIGHT_PATH, XTCE_DYN_TEXT_NAME },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) { return text(at, w, b, n, l); });
		if (!t) return std::unexpected(t.error());
		auto& [lp, lpath, value, rp, rpath, name] = *t;
		Condition out{
			c.kind,
			{},
			{std::move(lp), std::move(lpath), c.left.instance,
			 c.left.calibrated},
			c.op,
			c.operand,
			std::move(value),
			{std::move(rp), std::move(rpath), c.right.instance,
			 c.right.calibrated},
			c.delta,
			std::move(name),
			{},
		};
		auto in = algorithm_inputs(
			c.inputs,
			[&](std::size_t j, xtce_dyn_algorithm_input_info* o) {
				return input(at, j, o);
			},
			[&](std::size_t j, xtce_dyn_text w, char* b,
			    std::size_t room, std::size_t* l) {
				return itext(at, j, w, b, room, l);
			});
		if (!in) return std::unexpected(in.error());
		out.inputs = std::move(*in);
		for (std::size_t j = 0; j < c.children; j++) {
			auto child = condition(k, info, text, input, itext);
			if (!child) return std::unexpected(child.error());
			out.children.push_back(std::move(*child));
		}
		return out;
	}

	/** Gives one of a meta-command's verifiers.
	 *
	 * @param h  The meta-command.
	 * @param i  The verifier's place.
	 * @return   The verifier, or why it can't be given. */
	Result<Verifier> verifier_at(xtce_dyn_node h, std::size_t i) const {
		xtce_dyn_verifier_info v{};
		xtce_dyn_result r = xtce_dyn_verifier(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<8>(
			{ XTCE_DYN_TEXT_NAME, XTCE_DYN_TEXT_BY,
			  XTCE_DYN_TEXT_START, XTCE_DYN_TEXT_STOP,
			  XTCE_DYN_TEXT_RETURNS_PARAMETER,
			  XTCE_DYN_TEXT_RETURNS_PATH,
			  XTCE_DYN_TEXT_PERCENT_PARAMETER,
			  XTCE_DYN_TEXT_PERCENT_PATH },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_verifier_text(get(), h, i, w, b,
							      n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [name, by, start, stop, rp, rpath, pp, ppath] = *t;
		std::size_t k = 0;
		auto c = condition(
			k,
			[&](std::size_t at, xtce_dyn_condition_info* o) {
				return xtce_dyn_verifier_condition(get(), h, i,
								   at, o);
			},
			[&](std::size_t at, xtce_dyn_text w, char* b,
			    std::size_t n, std::size_t* l) {
				return xtce_dyn_verifier_condition_text(
					get(), h, i, at, w, b, n, l);
			},
			[&](std::size_t at, std::size_t j,
			    xtce_dyn_algorithm_input_info* o) {
				return xtce_dyn_verifier_condition_input(
					get(), h, i, at, j, o);
			},
			[&](std::size_t at, std::size_t j, xtce_dyn_text w,
			    char* b, std::size_t n, std::size_t* l) {
				return xtce_dyn_verifier_condition_input_text(
					get(), h, i, at, j, w, b, n, l);
			});
		if (!c) return std::unexpected(c.error());
		Verifier out{
			v.stage,
			std::move(name),
			std::move(by),
			std::move(*c),
			v.window,
			std::nullopt,
			std::move(stop),
			v.relative_to,
			{},
			std::nullopt,
			v.percent,
			v.percent_fixed,
			{std::move(pp), std::move(ppath),
			 v.percent_parameter.instance,
			 v.percent_parameter.calibrated},
			v.slope,
			v.intercept,
			{},
			{},
			std::nullopt,
			std::nullopt,
		};
		if (v.window == XTCE_DYN_WINDOW_ALGORITHMS || v.has_start)
			out.start = std::move(start);
		if (v.window == XTCE_DYN_WINDOW_TIMES) {
			for (xtce_dyn_check check :
			     { XTCE_DYN_CHECK_START, XTCE_DYN_CHECK_STOP }) {
				if (check == XTCE_DYN_CHECK_START &&
				    !v.has_start)
					continue;
				xtce_dyn_duration d{};
				r = xtce_dyn_verifier_duration(get(), h, i,
							       check, &d);
				if (r.status != XTCE_DYN_STATUS_OK)
					return std::unexpected(Error(r));
				(check == XTCE_DYN_CHECK_STOP
					 ? out.stop_duration
					 : out.start_duration) = d;
			}
		}
		for (xtce_dyn_check check :
		     { XTCE_DYN_CHECK_START, XTCE_DYN_CHECK_STOP }) {
			bool stop = check == XTCE_DYN_CHECK_STOP;
			auto in = algorithm_inputs(
				stop ? v.stop_inputs : v.start_inputs,
				[&](std::size_t j,
				    xtce_dyn_algorithm_input_info* o) {
					return xtce_dyn_verifier_window_input(
						get(), h, i, check, j, o);
				},
				[&](std::size_t j, xtce_dyn_text w, char* b,
				    std::size_t n, std::size_t* l) {
					return
					xtce_dyn_verifier_window_input_text(
						get(), h, i, check, j, w, b, n,
						l);
				});
			if (!in) return std::unexpected(in.error());
			(stop ? out.stop_inputs : out.start_inputs) =
				std::move(*in);
		}
		if (v.has_returns)
			out.returns = ParamRef{std::move(rp), std::move(rpath),
					       v.returns.instance,
					       v.returns.calibrated};
		auto a = restrictions(
			v.arguments,
			[&](std::size_t j, char* n, std::size_t nc,
			    std::size_t* nl, char* w, std::size_t wc,
			    std::size_t* wl) {
				return xtce_dyn_verifier_argument(
					get(), h, i, j, n, nc, nl, w, wc, wl);
			});
		if (!a) return std::unexpected(a.error());
		out.arguments = std::move(*a);
		return out;
	}

	/** Gives one of a meta-command's significances.
	 *
	 * @param h  The meta-command.
	 * @param i  The significance's place.
	 * @return   The significance, or why it can't be given. */
	Result<Significance> significance_at(xtce_dyn_node h,
					     std::size_t i) const {
		xtce_dyn_significance_info v{};
		xtce_dyn_result r = xtce_dyn_significance(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<3>(
			{ XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_REASON,
			  XTCE_DYN_TEXT_AT_RISK },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_significance_text(get(), h, i,
								  w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [by, reason, at_risk] = *t;
		std::optional<std::string> why;
		if (v.has_reason) why = std::move(reason);
		Significance out{std::move(by), std::nullopt, std::move(why),
				 v.level, std::move(at_risk),
				 v.confirm_required};
		if (!v.has_context) return out;
		auto info = [&](std::size_t at, xtce_dyn_condition_info* o) {
			return xtce_dyn_significance_condition(get(), h, i, at,
							       o);
		};
		auto text = [&](std::size_t at, xtce_dyn_text w, char* b,
				std::size_t n, std::size_t* l) {
			return xtce_dyn_significance_condition_text(
				get(), h, i, at, w, b, n, l);
		};
		auto input = [&](std::size_t at, std::size_t j,
				 xtce_dyn_algorithm_input_info* o) {
			return xtce_dyn_significance_condition_input(
				get(), h, i, at, j, o);
		};
		auto itext = [&](std::size_t at, std::size_t j,
				 xtce_dyn_text w, char* b, std::size_t n,
				 std::size_t* l) {
			return xtce_dyn_significance_condition_input_text(
				get(), h, i, at, j, w, b, n, l);
		};
		std::size_t k = 0;
		auto c = condition(k, info, text, input, itext);
		if (!c) return std::unexpected(c.error());
		out.context = std::move(*c);
		return out;
	}

	/** Gives each of the items a meta-command gives as data.
	 *
	 * @param n   How many there are.
	 * @param at  Gives the item at the place it is given.
	 * @return    The items, in order, or why one can't be given. */
	template <class T, class F>
	static Result<std::vector<T>> all(std::size_t n, const F& at) {
		std::vector<T> out;
		for (std::size_t i = 0; i < n; i++) {
			auto v = at(i);
			if (!v) return std::unexpected(v.error());
			out.push_back(std::move(*v));
		}
		return out;
	}

	/** Gives the argument restrictions of a verifier or a transmission
	 * constraint, or the argument values a block's step gives.
	 *
	 * @param n  How many there are.
	 * @param f  Writes the pair at the place it is given: called
	 *           as (j, name, name_cap, name_len, value, value_cap,
	 *           value_len).
	 * @return   Each argument and its value, as written, or why one
	 *           can't be given. */
	template <class F>
	static Result<std::vector<std::pair<std::string, std::string>>>
	restrictions(std::size_t n, const F& f) {
		std::vector<std::pair<std::string, std::string>> out;
		for (std::size_t j = 0; j < n; j++) {
			std::size_t nl = 0, vl = 0;
			xtce_dyn_result r =
				f(j, nullptr, 0, &nl, nullptr, 0, &vl);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
			std::string an(nl, '\0'), av(vl, '\0');
			r = f(j, an.data(), nl + 1, nullptr, av.data(), vl + 1,
			      nullptr);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
			out.emplace_back(std::move(an), std::move(av));
		}
		return out;
	}

	/** Gives one of a meta-command's transmission constraints.
	 *
	 * @param h  The meta-command.
	 * @param i  The constraint's place.
	 * @return   The constraint, or why it can't be given. */
	Result<Constraint> constraint_at(xtce_dyn_node h, std::size_t i) const {
		xtce_dyn_constraint_info v{};
		xtce_dyn_result r = xtce_dyn_constraint(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<2>(
			{ XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_TIME_OUT },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_constraint_text(get(), h, i, w,
								b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [by, time_out] = *t;
		std::size_t k = 0;
		auto c = condition(
			k,
			[&](std::size_t at, xtce_dyn_condition_info* o) {
				return xtce_dyn_constraint_condition(get(), h,
								     i, at, o);
			},
			[&](std::size_t at, xtce_dyn_text w, char* b,
			    std::size_t n, std::size_t* l) {
				return xtce_dyn_constraint_condition_text(
					get(), h, i, at, w, b, n, l);
			},
			[&](std::size_t at, std::size_t j,
			    xtce_dyn_algorithm_input_info* o) {
				return xtce_dyn_constraint_condition_input(
					get(), h, i, at, j, o);
			},
			[&](std::size_t at, std::size_t j, xtce_dyn_text w,
			    char* b, std::size_t n, std::size_t* l) {
				return xtce_dyn_constraint_condition_input_text(
					get(), h, i, at, j, w, b, n, l);
			});
		if (!c) return std::unexpected(c.error());
		auto a = restrictions(
			v.arguments,
			[&](std::size_t j, char* n, std::size_t nc,
			    std::size_t* nl, char* w, std::size_t wc,
			    std::size_t* wl) {
				return xtce_dyn_constraint_argument(
					get(), h, i, j, n, nc, nl, w, wc, wl);
			});
		if (!a) return std::unexpected(a.error());
		Constraint out{std::move(by), std::move(*c), std::move(*a),
			       std::nullopt, v.suspendable, std::nullopt,
			       v.send_when_true};
		if (v.has_time_out) {
			out.time_out = std::move(time_out);
			xtce_dyn_duration d{};
			r = xtce_dyn_constraint_time_out(get(), h, i, &d);
			if (r.status != XTCE_DYN_STATUS_OK)
				return std::unexpected(Error(r));
			out.time_out_duration = d;
		}
		return out;
	}

	/** Gives an item of a parameter to set's derivation.
	 *
	 * @param h  The meta-command.
	 * @param i  The parameter to set's place.
	 * @param k  The item's place, in postfix order.
	 * @return   The item, or why it can't be given. */
	Result<Postfix> postfix_at(xtce_dyn_node h, std::size_t i,
				   std::size_t k) const {
		xtce_dyn_postfix_info v{};
		xtce_dyn_result r =
			xtce_dyn_parameter_to_set_postfix(get(), h, i, k, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<5>(
			{ XTCE_DYN_TEXT_VALUE, XTCE_DYN_TEXT_OPERATOR,
			  XTCE_DYN_TEXT_PARAMETER, XTCE_DYN_TEXT_PATH,
			  XTCE_DYN_TEXT_ARGUMENT },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_parameter_to_set_postfix_text(
					get(), h, i, k, w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [value, op, parameter, path, argument] = *t;
		return Postfix{v.kind,
			       std::move(value),
			       std::move(op),
			       {std::move(parameter), std::move(path),
				v.parameter.instance, v.parameter.calibrated},
			       std::move(argument)};
	}

	/** Gives one of a meta-command's parameters to set.
	 *
	 * @param h  The meta-command.
	 * @param i  The parameter to set's place.
	 * @return   The parameter to set, or why it can't be given. */
	Result<ParameterToSet> parameter_to_set_at(xtce_dyn_node h,
						   std::size_t i) const {
		xtce_dyn_parameter_to_set_info v{};
		xtce_dyn_result r =
			xtce_dyn_parameter_to_set(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<4>(
			{ XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_PARAMETER,
			  XTCE_DYN_TEXT_PATH, XTCE_DYN_TEXT_VALUE },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_parameter_to_set_text(
					get(), h, i, w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [by, parameter, path, value] = *t;
		auto d = all<Postfix>(v.postfix, [&](std::size_t k) {
			return postfix_at(h, i, k);
		});
		if (!d) return std::unexpected(d.error());
		std::optional<xtce_dyn_failed_when> when;
		if (v.has_failed_when) when = v.failed_when;
		return ParameterToSet{std::move(by),
				      {std::move(parameter), std::move(path),
				       v.parameter.instance,
				       v.parameter.calibrated},
				      v.value,
				      std::move(value),
				      std::move(*d),
				      v.set_on,
				      when,
				      v.check_alarm};
	}

	/** Gives one of a BlockMetaCommand's steps.
	 *
	 * @param h  The block.
	 * @param i  The step's place.
	 * @return   The step, or why it can't be given. */
	Result<BlockStep> block_step_at(xtce_dyn_block h,
					std::size_t i) const {
		xtce_dyn_block_step_info v{};
		xtce_dyn_result r = xtce_dyn_block_step(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto a = restrictions(
			v.arguments,
			[&](std::size_t j, char* n, std::size_t nc,
			    std::size_t* nl, char* w, std::size_t wc,
			    std::size_t* wl) {
				return xtce_dyn_block_step_argument(
					get(), h, i, j, n, nc, nl, w, wc, wl);
			});
		if (!a) return std::unexpected(a.error());
		return BlockStep{v.command, std::move(*a)};
	}

	/** Gives one of a meta-command's alarm suspensions.
	 *
	 * @param h  The meta-command.
	 * @param i  The suspension's place.
	 * @return   The suspension, or why it can't be given. */
	Result<AlarmSuspension> alarm_suspension_at(xtce_dyn_node h,
						    std::size_t i) const {
		xtce_dyn_suspension_info v{};
		xtce_dyn_result r =
			xtce_dyn_alarm_suspension(get(), h, i, &v);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		auto t = texts<4>(
			{ XTCE_DYN_TEXT_BY, XTCE_DYN_TEXT_PARAMETER,
			  XTCE_DYN_TEXT_PATH, XTCE_DYN_TEXT_TIME },
			[&](xtce_dyn_text w, char* b, std::size_t n,
			    std::size_t* l) {
				return xtce_dyn_alarm_suspension_text(
					get(), h, i, w, b, n, l);
			});
		if (!t) return std::unexpected(t.error());
		auto& [by, parameter, path, time] = *t;
		xtce_dyn_duration d{};
		r = xtce_dyn_alarm_suspension_time(get(), h, i, &d);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return AlarmSuspension{std::move(by),
				       {std::move(parameter), std::move(path),
					v.parameter.instance,
					v.parameter.calibrated},
				       std::move(time),
				       v.trigger_on,
				       d};
	}
};

inline std::size_t Error::describe(char* buf, std::size_t len,
				   const Mission* m) const noexcept {
	return xtce_dyn_describe(&r_, m == nullptr ? nullptr : m->get(), buf,
				 len);
}

/* A packet decoded and not yet committed. */
class Scratch : public Owned<xtce_dyn_scratch, xtce_dyn_scratch_free> {
public:
	/** Makes a scratch, which unpacking decodes a packet into.
	 *
	 * @param m  The mission.
	 * @return   The scratch, or why it couldn't be made. */
	static Result<Scratch> make(const Mission& m) {
		xtce_dyn_scratch* s = nullptr;
		xtce_dyn_result r = xtce_dyn_scratch_new(m.get(), &s);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return Scratch(s);
	}

private:
	/** Holds a scratch.
	 *
	 * @param s  The scratch, which this frees. */
	explicit Scratch(xtce_dyn_scratch* s) noexcept : Owned(s) {}
};

/* A slot's raw value, as Store::get_raw() gives it. */
struct RawValue {
	/* Whether the slot has a raw value: an XTCE_DYN_RAW_ constant. */
	xtce_dyn_raw_state state;
	/* The raw value, where state is XTCE_DYN_RAW_VALUE; else an integer
	 * 0. */
	xtce_dyn_datum value;
};

/* The current value of every slot of a mission. */
class Store : public Owned<xtce_dyn_store, xtce_dyn_store_free> {
public:
	/** Makes a store of a mission's values, with no value set, with the
	 * room packing and getting values need, so that neither allocates.
	 *
	 * @param m  The mission.
	 * @return   The store, or why it couldn't be made. */
	static Result<Store> make(const Mission& m) {
		xtce_dyn_store* s = nullptr;
		xtce_dyn_result r = xtce_dyn_store_new(m.get(), &s);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return Store(s);
	}

	/** Commits a scratch's values.
	 *
	 * @param s  The scratch, unpacked into.
	 * @return   Nothing, or why they couldn't be. */
	Result<void> commit(const Scratch& s) {
		return check(xtce_dyn_commit(get(), s.get()));
	}

	/** Gives a slot's engineering value.
	 *
	 * @param m  The mission.
	 * @param h  The slot.
	 * @return   The value, whose bytes are the store's until it next
	 *           changes; nothing if it has none; or why it can't be
	 *           given. */
	Result<std::optional<xtce_dyn_datum>> get(const Mission& m,
						  xtce_dyn_slot h) {
		xtce_dyn_datum d = xtce_dyn_int_datum(0);
		bool has = false;
		xtce_dyn_result r =
			xtce_dyn_store_get(m.get(), get(), h, &d, &has);
		std::optional<xtce_dyn_datum> o;
		if (has) o = d;
		return check(r, std::move(o));
	}

	/** Gives a slot's raw value, as xtce_dyn_store_get_raw() does.
	 *
	 * @param m  The mission.
	 * @param h  The slot.
	 * @return   The value and whether the slot has one, or why it can't
	 *           be given. */
	Result<RawValue> get_raw(const Mission& m, xtce_dyn_slot h) {
		RawValue v{XTCE_DYN_RAW_UNSET, xtce_dyn_int_datum(0)};
		xtce_dyn_result r = xtce_dyn_store_get_raw(m.get(), get(), h,
							   &v.value, &v.state);
		return check(r, std::move(v));
	}

	/** Sets a slot's engineering value.
	 *
	 * @param m  The mission.
	 * @param h  The slot.
	 * @param d  The value.
	 * @return   Nothing, or why it can't be the slot's. */
	Result<void> set(const Mission& m, xtce_dyn_slot h,
			 const xtce_dyn_datum& d) {
		return check(xtce_dyn_store_set(m.get(), get(), h, &d));
	}

	/** Sets a slot's raw value, checked as xtce_dyn_store_set_raw()
	 * says: against its encoding, and against its type's valid ranges
	 * unless skip_raw_range_check() turned that off.
	 *
	 * @param m  The mission.
	 * @param h  The slot.
	 * @param d  The value.
	 * @return   Nothing, or why it can't be the slot's. */
	Result<void> set_raw(const Mission& m, xtce_dyn_slot h,
			     const xtce_dyn_datum& d) {
		return check(xtce_dyn_store_set_raw(m.get(), get(), h, &d));
	}

	/** Says whether raw values are checked against their valid ranges,
	 * as xtce_dyn_store_skip_raw_range_check() does.
	 *
	 * @param skip  True to skip the check, false to make it again. */
	void skip_raw_range_check(bool skip) {
		xtce_dyn_store_skip_raw_range_check(get(), skip);
	}

	/** Says whether raw values' check against their valid ranges is
	 * skipped.
	 *
	 * @return  True if it is. */
	bool skips_raw_range_check() const {
		return xtce_dyn_store_skips_raw_range_check(get());
	}

	/** Clears a slot's value.
	 *
	 * @param m  The mission.
	 * @param h  The slot. */
	void clear(const Mission& m, xtce_dyn_slot h) {
		xtce_dyn_store_clear(m.get(), get(), h);
	}

	using Owned::get;

private:
	/** Holds a store.
	 *
	 * @param s  The store, which this frees. */
	explicit Store(xtce_dyn_store* s) noexcept : Owned(s) {}

};

/* The alarm state that change ranges and minimum violations count. */
class Monitor : public Owned<xtce_dyn_monitor, xtce_dyn_monitor_free> {
public:
	/** Makes a monitor.
	 *
	 * @param m  The mission.
	 * @return   The monitor, or why it couldn't be made. */
	static Result<Monitor> make(const Mission& m) {
		xtce_dyn_monitor* p = nullptr;
		xtce_dyn_result r = xtce_dyn_monitor_new(m.get(), &p);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return Monitor(p);
	}

private:
	/** Holds a monitor.
	 *
	 * @param p  The monitor, which this frees. */
	explicit Monitor(xtce_dyn_monitor* p) noexcept : Owned(p) {}
};

/* A stream's frame synchronizer, which keeps its mission alive. */
class Deframer : public Owned<xtce_dyn_deframer, xtce_dyn_deframer_free> {
public:
	/** Makes a stream's frame synchronizer; the functions of the
	 * stream's algorithms must be set first.
	 *
	 * @param m     The mission.
	 * @param path  The stream's qualified name.
	 * @return      The stream, or why it couldn't be made. */
	static Result<Deframer> make(const Mission& m, const char* path) {
		auto d = look<xtce_dyn_deframer*>(
			[&](xtce_dyn_deframer** o, char* w,
			    std::size_t room, std::size_t* l) {
				return xtce_dyn_stream(m.get(), path, o, w,
						       room, l);
			});
		if (!d) return std::unexpected(std::move(d.error()));
		return Deframer(*d);
	}

	/** Takes the stream's next bytes, calling a function with each
	 * frame they complete, without allocating unless it fails.
	 *
	 * @param data  The bytes, in the order they arrive.
	 * @param f     Called with each frame, a std::span of its bytes.
	 * @return      Nothing, or the error, XTCE_DYN_ERROR_INVERT with the
	 *              message naming the stream and its InvertAlgorithm,
	 *              when the InvertAlgorithm of the stream, or of one its
	 *              input comes from, gives no answer, or one that is
	 *              neither 0 nor 1, XTCE_DYN_ERROR_DECODE, the message
	 *              naming the stream and its DecodingAlgorithm, when the
	 *              DecodingAlgorithm of such a CustomStream returns false,
	 *              or XTCE_DYN_ERROR_FRAME_OUTSIDE_LOCK with the message
	 *              naming the stream and the state, when under
	 *              --resolve-open frames-given:reject the bytes complete a
	 *              frame found outside Lock, or
	 *              XTCE_DYN_ERROR_FRAME_TOO_LONG with the message naming
	 *              the stream, when under --resolve-open
	 *              frame-too-long:reject they complete a frame longer
	 *              than the largest container it holds; any of these
	 *              stops it. */
	template <class F>
	Result<void> push(std::span<const std::uint8_t> data, F&& f) {
		using Fn = std::remove_reference_t<F>;
		return said([&](char* w, std::size_t room, std::size_t* l) {
			return xtce_dyn_deframer_push(
				get(), data.data(), data.size(),
				[](void* ctx, const std::uint8_t* fr,
				   std::size_t n) {
					(*static_cast<Fn*>(ctx))(
						std::span<const std::uint8_t>(
							fr, n));
				},
				const_cast<void*>(
					static_cast<const void*>(&f)),
				w, room, l);
		});
	}

	/** Gives where the synchronizer of the stream, or of one its input
	 * comes from, stands, without allocating.
	 *
	 * @param depth  Which stream: 0 for this one, 1 for the one its
	 *               input comes from, 2 for that one's, and so on.
	 * @return       The status, or none where there is no stream that
	 *               deep or it has no sync states. */
	std::optional<xtce_pk_sync_status> status(std::size_t depth = 0) const {
		xtce_pk_sync_status s{};
		if (!xtce_dyn_deframer_status(get(), depth, &s))
			return std::nullopt;
		return s;
	}

private:
	/** Holds a stream.
	 *
	 * @param d  The stream, which this frees. */
	explicit Deframer(xtce_dyn_deframer* d) noexcept : Owned(d) {}
};

/* Storage for encoding and decoding lone values of one type. */
class ValueSpace
	: public Owned<xtce_dyn_value_space, xtce_dyn_value_space_free> {
public:
	/** Makes storage for encoding and decoding values of a type.
	 *
	 * @param m  The mission.
	 * @param h  The type.
	 * @return   The storage, or why it couldn't be made. */
	static Result<ValueSpace> make(const Mission& m, xtce_dyn_type h) {
		xtce_dyn_value_space* s = nullptr;
		xtce_dyn_result r = xtce_dyn_value_space_new(m.get(), h, &s);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return ValueSpace(s);
	}

private:
	/** Holds storage.
	 *
	 * @param s  The storage, which this frees. */
	explicit ValueSpace(xtce_dyn_value_space* s) noexcept : Owned(s) {}
};

/* What measure() makes of a packet's first bytes. */
struct Measured {
	/* An XTCE_DYN_MEASURED_ constant. */
	xtce_dyn_measured what;
	/* The bytes more needed (NEED) or the packet's length (LENGTH). */
	std::size_t count;
};

/** Unpacks a packet of a container or meta-command into a scratch.
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param data     The packet.
 * @param scratch  Where its values go.
 * @return         The node it turned out to be, or why it didn't unpack. */
inline Result<xtce_dyn_node> unpack(const Mission& m, xtce_dyn_node n,
				    std::span<const std::uint8_t> data,
				    Scratch& scratch) {
	xtce_dyn_node got{};
	return check(xtce_dyn_unpack(m.get(), n, data.data(), data.size(),
				     scratch.get(), &got),
		     std::move(got));
}

/** Recognises and unpacks a packet from a container or meta-command,
 * abstract or not, into a scratch.
 *
 * @param m        The mission.
 * @param n        The container or meta-command to start from.
 * @param data     The packet.
 * @param scratch  Where its values go.
 * @return         The node it turned out to be, or why it didn't unpack. */
inline Result<xtce_dyn_node> classify(const Mission& m, xtce_dyn_node n,
				      std::span<const std::uint8_t> data,
				      Scratch& scratch) {
	xtce_dyn_node got{};
	return check(xtce_dyn_classify(m.get(), n, data.data(), data.size(),
				       scratch.get(), &got),
		     std::move(got));
}

/** Measures a packet of a container from its first bytes.
 *
 * @param m        The mission.
 * @param n        The container.
 * @param data     The bytes so far.
 * @param scratch  Working space.
 * @return         What they make, or why they couldn't be measured. */
inline Result<Measured> measure(const Mission& m, xtce_dyn_node n,
				std::span<const std::uint8_t> data,
				Scratch& scratch) {
	Measured got{XTCE_DYN_MEASURED_NOT, 0};
	return check(xtce_dyn_measure(m.get(), n, data.data(), data.size(),
				      scratch.get(), &got.what, &got.count),
		     std::move(got));
}

/** Packs a packet of a container or meta-command from a store's values.
 *
 * @param m  The mission.
 * @param n  The container or meta-command.
 * @param s  The store.
 * @return   The packet's bytes, the store's until it is next packed with,
 *           or why it didn't pack. */
inline Result<std::span<const std::uint8_t>> pack(const Mission& m,
						  xtce_dyn_node n, Store& s) {
	xtce_bytes_ref out;
	xtce_dyn_result r = xtce_dyn_pack(m.get(), n, s.get(), &out);
	return check(r, std::span<const std::uint8_t>(out.ptr, out.len));
}

/* A current value table: the latest value of every slot of a mission, with
 * what recorded it and when, over xtce_dyn_cvt.  Each call takes the
 * table's lock for the call alone, so any number of threads may use one
 * table at once. */
class Cvt : public Owned<xtce_dyn_cvt, xtce_dyn_cvt_free> {
public:
	/** Makes a table for a mission, with all the room it will need.
	 *
	 * @param m  The mission.
	 * @return   The table, or why it couldn't be made. */
	static Result<Cvt> make(const Mission& m) {
		xtce_dyn_cvt* t = nullptr;
		xtce_dyn_result r = xtce_dyn_cvt_new(m.get(), &t);
		if (r.status != XTCE_DYN_STATUS_OK)
			return std::unexpected(Error(r));
		return Cvt(t);
	}

	/** Makes a table from a save of one, as save() wrote it.
	 *
	 * @param m      The mission, whose documents and --resolve-open
	 *               readings must be those the save was made with.
	 * @param bytes  The save.
	 * @return       The table, or why it couldn't be made, with the whole
	 *               message, which names both digests of a save of
	 *               another mission, or the point and both readings of
	 *               one made under other readings. */
	static Result<Cvt> restored(const Mission& m,
				    std::span<const std::uint8_t> bytes) {
		auto t = look<xtce_dyn_cvt*>([&](xtce_dyn_cvt** out, char* b,
						 std::size_t n,
						 std::size_t* len) {
			return xtce_dyn_cvt_restored(m.get(), bytes.data(),
						     bytes.size(), out, b, n,
						     len);
		});
		if (!t) return std::unexpected(std::move(t.error()));
		return Cvt(*t);
	}

	/** Copies a slot's entry out, as one state of the table.
	 *
	 * @param h    The slot.
	 * @param buf  Where a string's, binary value's or wide integer's
	 *             bytes go; the entry's datums point into it.
	 * @return     The entry, or why it can't be given. */
	Result<xtce_dyn_table_entry> entry(xtce_dyn_slot h,
					   std::span<std::uint8_t> buf = {})
		const {
		xtce_dyn_table_entry e{};
		xtce_dyn_result r = xtce_dyn_cvt_entry(get(), h, &e, buf.data(),
						       buf.size());
		return check(r, std::move(e));
	}

	/** Copies a value recorded before a slot's latest out, from the
	 * slot's ring of earlier values.
	 *
	 * @param h     The slot.
	 * @param back  How many values before the latest: 1 for the one
	 *              before it.
	 * @param buf   Where its bytes go, as entry() puts them.
	 * @return      The entry, unset while fewer values than that have
	 *              come, or why it can't be given. */
	Result<xtce_dyn_table_entry> earlier(xtce_dyn_slot h,
					     std::uint32_t back,
					     std::span<std::uint8_t> buf = {})
		const {
		xtce_dyn_table_entry e{};
		xtce_dyn_result r = xtce_dyn_cvt_earlier(get(), h, back, &e,
							 buf.data(),
							 buf.size());
		return check(r, std::move(e));
	}

	/** Records the values of the packet last unpacked into a scratch.
	 *
	 * @param s     The scratch.
	 * @param time  The time to record them with, in nanoseconds from an
	 *              epoch the program chooses.
	 * @return      Nothing, or why they couldn't be. */
	Result<void> commit(const Scratch& s, std::int64_t time) const {
		return check(xtce_dyn_cvt_commit(get(), s.get(), time));
	}

	/** Records a value the program gives for a slot.
	 *
	 * @param h       The slot.
	 * @param d       The value.
	 * @param time    The time to record it with.
	 * @param origin  XTCE_DYN_ORIGIN_DATA_SOURCE or
	 *                XTCE_DYN_ORIGIN_OPERATOR.
	 * @return        Nothing, or why it couldn't be. */
	Result<void> set(xtce_dyn_slot h, const xtce_dyn_datum& d,
			 std::int64_t time, std::int32_t origin) const {
		return check(xtce_dyn_cvt_set(get(), h, &d, time, origin));
	}

	/** Gives the most bytes a save of the table takes.
	 *
	 * @return  The bytes. */
	std::size_t save_size() const noexcept {
		return xtce_dyn_cvt_save_size(get());
	}

	/** Saves the table's persistent values into a buffer.
	 *
	 * @param buf  Where the save goes: save_size() bytes are always
	 *             enough.
	 * @return     The bytes the save took, or why it couldn't be made. */
	Result<std::size_t> save(std::span<std::uint8_t> buf) const {
		std::size_t len = 0;
		xtce_dyn_result r =
			xtce_dyn_cvt_save(get(), buf.data(), buf.size(), &len);
		return check(r, std::move(len));
	}

private:
	/** Holds a table.
	 *
	 * @param t  The table, which this frees. */
	explicit Cvt(xtce_dyn_cvt* t) noexcept : Owned(t) {}
};

/** Unpacks a packet as unpack() does, reading each value a condition of it
 * reads that the packet doesn't hold from a current value table.
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param data     The packet.
 * @param t        The table.
 * @param scratch  Where its values go.
 * @return         The node it turned out to be, or why it didn't unpack. */
inline Result<xtce_dyn_node> unpack_with(const Mission& m, xtce_dyn_node n,
					 std::span<const std::uint8_t> data,
					 const Cvt& t, Scratch& scratch) {
	xtce_dyn_node got{};
	return check(xtce_dyn_unpack_with(m.get(), n, data.data(),
					  data.size(), t.get(), scratch.get(),
					  &got),
		     std::move(got));
}

/** Recognises and unpacks a packet as classify() does, reading each value
 * a condition of it reads that the packet doesn't hold from a current
 * value table.
 *
 * @param m        The mission.
 * @param n        The container or meta-command to start from.
 * @param data     The packet.
 * @param t        The table.
 * @param scratch  Where its values go.
 * @return         The node it turned out to be, or why it didn't unpack. */
inline Result<xtce_dyn_node> classify_with(const Mission& m, xtce_dyn_node n,
					   std::span<const std::uint8_t> data,
					   const Cvt& t, Scratch& scratch) {
	xtce_dyn_node got{};
	return check(xtce_dyn_classify_with(m.get(), n, data.data(),
					    data.size(), t.get(),
					    scratch.get(), &got),
		     std::move(got));
}

/** Measures a packet as measure() does, reading each value a condition of
 * it reads that the packet doesn't hold from a current value table.
 *
 * @param m        The mission.
 * @param n        The container.
 * @param data     The bytes so far.
 * @param t        The table.
 * @param scratch  Working space.
 * @return         What they make, or why they couldn't be measured. */
inline Result<Measured> measure_with(const Mission& m, xtce_dyn_node n,
				     std::span<const std::uint8_t> data,
				     const Cvt& t, Scratch& scratch) {
	Measured got{XTCE_DYN_MEASURED_NOT, 0};
	return check(xtce_dyn_measure_with(m.get(), n, data.data(),
					   data.size(), t.get(),
					   scratch.get(), &got.what,
					   &got.count),
		     std::move(got));
}

/** Packs a packet as pack() does, reading each value a condition of it
 * reads that the packet doesn't carry from a current value table.
 *
 * @param m  The mission.
 * @param n  The container or meta-command.
 * @param s  The store.
 * @param t  The table.
 * @return   The packet's bytes, the store's until it is next packed with,
 *           or why it didn't pack. */
inline Result<std::span<const std::uint8_t>>
pack_with(const Mission& m, xtce_dyn_node n, Store& s, const Cvt& t) {
	xtce_bytes_ref out;
	xtce_dyn_result r =
		xtce_dyn_pack_with(m.get(), n, s.get(), t.get(), &out);
	return check(r, std::span<const std::uint8_t>(out.ptr, out.len));
}

/* Why pack_block couldn't pack a block. */
struct BlockError {
	/* The step that couldn't be packed, from 0, or SIZE_MAX for a
	 * failure of no step. */
	std::size_t step;
	/* Why not. */
	Error error;
};

/* A block's packets, each its bytes. */
using Packets = std::vector<std::vector<std::uint8_t>>;

/** Packs a BlockMetaCommand's packets, as xtce_dyn_pack_block does: one
 * for each step, or one joining them, as --resolve-open block-packets
 * says.
 *
 * @param m  The mission.
 * @param h  The block.
 * @return   Its packets, in the order they are to be sent, or the step
 *           that couldn't be packed and why. */
inline std::expected<Packets, BlockError> pack_block(const Mission& m,
						     xtce_dyn_block h) {
	Packets out;
	std::size_t step = SIZE_MAX;
	xtce_dyn_result r = xtce_dyn_pack_block(
		m.get(), h,
		[](void* ctx, const std::uint8_t* p, std::size_t len) {
			static_cast<Packets*>(ctx)->emplace_back(p, p + len);
		},
		&out, &step);
	if (r.status != XTCE_DYN_STATUS_OK)
		return std::unexpected(BlockError{step, Error(r)});
	return out;
}

/** Gives the alarm level of each value with an alarm of the packet last
 * unpacked into a scratch, as xtce_dyn_alarms does.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each value's name from XTCE names, `[]`
 *                 where each index goes (a std::string_view); its indices,
 *                 one for each `[]` (a std::span<const unsigned>); and its
 *                 level, an xtce_pk_level or -1 if it has no value.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> alarms(const Mission& m, const Scratch& scratch, F&& f) {
	using Fn = std::remove_reference_t<F>;
	return check(xtce_dyn_alarms(
		m.get(), scratch.get(),
		[](void* ctx, const char* pattern, std::size_t len,
		   const unsigned* index, std::size_t rank, int level) {
			(*static_cast<Fn*>(ctx))(
				std::string_view(pattern, len),
				std::span<const unsigned>(index, rank),
				level);
		},
		const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives the alarm level of each value the program has set in a store for
 * a container or meta-command, as xtce_dyn_set_alarms does.
 *
 * @param m      The mission.
 * @param node   The container or meta-command.
 * @param store  The values set.
 * @param f      Called as alarms calls it.
 * @return       Nothing, or why they couldn't be given. */
template <class F>
Result<void> set_alarms(const Mission& m, xtce_dyn_node node,
			const Store& store, F&& f) {
	using Fn = std::remove_reference_t<F>;
	return check(xtce_dyn_set_alarms(
		m.get(), node, store.get(),
		[](void* ctx, const char* pattern, std::size_t len,
		   const unsigned* index, std::size_t rank, int level) {
			(*static_cast<Fn*>(ctx))(
				std::string_view(pattern, len),
				std::span<const unsigned>(index, rank),
				level);
		},
		const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives the alarm level of each value with an alarm of the packet last
 * unpacked into a scratch as xtce_dyn_alarms does, counting change ranges
 * and minimum violations in a monitor, which keeps each member's and
 * element's own; a sample whose ValidityCondition doesn't hold is neither
 * counted nor recorded, nor is an element not decoded.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param mon      The monitor.
 * @param t        The packet's time, in seconds.
 * @param f        Called as alarms calls it.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> monitor_alarms(const Mission& m, const Scratch& scratch,
			    Monitor& mon, double t, F&& f) {
	using Fn = std::remove_reference_t<F>;
	return check(xtce_dyn_monitor_alarms(
		m.get(), scratch.get(), mon.get(), t,
		[](void* ctx, const char* pattern, std::size_t len,
		   const unsigned* index, std::size_t rank, int level) {
			(*static_cast<Fn*>(ctx))(
				std::string_view(pattern, len),
				std::span<const unsigned>(index, rank),
				level);
		},
		const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives whether the ValidityCondition of each field of the packet last
 * unpacked into a scratch holds, for each field whose parameter has one.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each field's XTCE name and validity, nothing
 *                 when the field or a value the condition reads is
 *                 absent.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> validity(const Mission& m, const Scratch& scratch, F&& f) {
	using Fn = std::remove_reference_t<F>;
	return check(xtce_dyn_validity(
		m.get(), scratch.get(),
		[](void* ctx, const char* name, std::size_t len, int valid) {
			std::optional<bool> v;
			if (valid >= 0) v = valid != 0;
			(*static_cast<Fn*>(ctx))(std::string_view(name, len),
						 v);
		},
		const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives each output of the MathAlgorithms and CustomAlgorithms of the
 * packet last unpacked into a scratch.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each output parameter's XTCE name and
 *                 value, which lasts only for the call.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> derived(const Mission& m, const Scratch& scratch, F&& f) {
	using Fn = std::remove_reference_t<F>;
	return check(xtce_dyn_derived(
		m.get(), scratch.get(),
		[](void* ctx, const char* name, std::size_t len,
		   const xtce_dyn_output* o) {
			(*static_cast<Fn*>(ctx))(std::string_view(name, len),
						 *o);
		},
		const_cast<void*>(static_cast<const void*>(&f))));
}

/** Encodes a value of a type from its scalars.
 *
 * @param m       The mission.
 * @param h       The type.
 * @param s       Storage made for the type.
 * @param values  The scalars, in the order value_type() lists them.
 * @param out     Where the bytes go.
 * @return        The bytes written, or why the value didn't encode. */
inline Result<std::size_t> encode(const Mission& m, xtce_dyn_type h,
				  ValueSpace& s,
				  std::span<const xtce_dyn_datum> values,
				  std::span<std::uint8_t> out) {
	std::size_t n = 0;
	return check(xtce_dyn_encode(m.get(), h, s.get(), values.data(),
				     values.size(), out.data(), out.size(),
				     &n),
		     std::move(n));
}

/** Decodes a value of a type into its scalars.
 *
 * @param m     The mission.
 * @param h     The type.
 * @param s     Storage made for the type, whose the bytes the scalars give
 *              are until it is next used.
 * @param data  The bytes, the value first.
 * @param out   Where the scalars go, as many as the type has.
 * @return      The bytes the value took, or why it didn't decode. */
inline Result<std::size_t> decode(const Mission& m, xtce_dyn_type h,
				  ValueSpace& s,
				  std::span<const std::uint8_t> data,
				  std::span<xtce_dyn_datum> out) {
	std::size_t n = 0;
	return check(xtce_dyn_decode(m.get(), h, s.get(), data.data(),
				     data.size(), out.data(), out.size(), &n),
		     std::move(n));
}

}  // namespace tcsxtce

#endif /* C++23 */
#endif /* __cplusplus */

#endif /* TCSXTCE_H */
