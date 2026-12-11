/* What the C and C++ versions of the echo examples, echo-callbacks and
 * echo-tree, share: the XML text an echoed element is written as, the walk
 * over each element type the sample holds, and the check that the echo
 * matches the input.  It is the C form of ../echo.rs, which says what the
 * echo reproduces and what it writes in one fixed way; every language's
 * echo of a document is the same, byte for byte.  echo.c is built as C
 * and as C++, as each example's main.c is.
 *
 * The walk for an element type writes the element's attributes and text,
 * and asks an echo_children for each child element's echo: echo-tree's
 * walks the child in turn, and echo-callbacks's takes what the child's
 * callback made.
 *
 * Threads: nothing here is shared; a walk uses only the pieces and the
 * echo_children it is given, so threads may walk at once with their own. */
#ifndef ECHO_H
#define ECHO_H

#include <stdbool.h>
#include <stddef.h>
#include <tcsxtce.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The size of an echo_children's error message, with its NUL: room for
 * the library's message, and where it is. */
#define ECHO_ERROR_SIZE (XTCE_PARSE_MESSAGE_SIZE + 64)

/* A string that grows as text is appended; the program exits if memory
 * runs out. */
typedef struct echo_text {
        /* The text, NUL-terminated, or NULL while it is empty. */
        char* s;
        /* Its length, without the NUL. */
        size_t len;
        /* The size of the memory `s` points to. */
        size_t cap;
} echo_text;

typedef struct echo_children echo_children;
typedef struct echo_piece echo_piece;

/* A walk: echoes an element of one type.  It returns 0, or -1 after
 * writing why into the echo_children's error. */
typedef int (*echo_walk)(const void* v, echo_children* c, echo_piece* out);

/* An element echoed, all but its name, which its parent gives when it
 * writes the element. */
struct echo_piece {
        /* The walk that made it, which echo-callbacks checks a piece
         * against when the parent's walk takes it. */
        echo_walk walk;
        /* The start tag's attributes, each written as ` name="value"`. */
        echo_text attrs;
        /* The element's text, escaped. */
        echo_text text;
        /* Whether the element has text. */
        bool has_text;
        /* Each child element, written whole, each of its lines after a
         * newline and one level of indentation. */
        echo_text children;
};

/* Where a walk gets the echo of each child element from.  A program's
 * own children put this first in a struct of their own. */
struct echo_children {
        /* Gives the echo of a child element: `v`, the child; `walk`, the
         * walk for its type; `out`, an empty piece it fills in.  It
         * returns 0, or -1 after writing why into `error`. */
        int (*child)(echo_children* c, const void* v, echo_walk walk,
                     echo_piece* out);
        /* Why a walk failed, NUL-terminated. */
        char error[ECHO_ERROR_SIZE];
};

/** Frees what a piece holds, leaving it empty.
 *
 * @param p  The piece. */
void echo_piece_free(echo_piece* p);

/** Frees what a text holds, leaving it empty.
 *
 * @param t  The text. */
void echo_text_free(echo_text* t);

/** Echoes a SpaceSystem element.
 *
 * @param v    The element, an xtce_space_system_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_space_system(const void* v, echo_children* c, echo_piece* out);

/* The walks for the other element types the sample holds. */

/** Echoes a Header element.
 *
 * @param v    The element, an xtce_header_type.
 * @param c    Where its children's echoes come from: it has none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_header(const void* v, echo_children* c, echo_piece* out);

/** Echoes a TelemetryMetaData element.
 *
 * @param v    The element, an xtce_telemetry_meta_data_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_telemetry(const void* v, echo_children* c, echo_piece* out);

/** Echoes a ParameterTypeSet element.
 *
 * @param v    The element, an xtce_parameter_type_set_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_parameter_types(const void* v, echo_children* c, echo_piece* out);

/** Echoes an IntegerParameterType element.
 *
 * @param v    The element, an xtce_integer_parameter_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_integer_type(const void* v, echo_children* c, echo_piece* out);

/** Echoes a FloatParameterType element.
 *
 * @param v    The element, an xtce_float_parameter_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_float_type(const void* v, echo_children* c, echo_piece* out);

/** Echoes an EnumeratedParameterType element.
 *
 * @param v    The element, an xtce_enumerated_parameter_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_enumerated_type(const void* v, echo_children* c, echo_piece* out);

/** Echoes a UnitSet element.
 *
 * @param v    The element, an xtce_unit_set_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_units(const void* v, echo_children* c, echo_piece* out);

/** Echoes a Unit element.
 *
 * @param v    The element, an xtce_unit_type.
 * @param c    Where its children's echoes come from: it has none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_unit(const void* v, echo_children* c, echo_piece* out);

/** Echoes an IntegerDataEncoding element.
 *
 * @param v    The element, an xtce_integer_data_encoding_type.
 * @param c    Where its children's echoes come from: the examples echo
 *             none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_integer_encoding(const void* v, echo_children* c, echo_piece* out);

/** Echoes a FloatDataEncoding element.
 *
 * @param v    The element, an xtce_float_data_encoding_type.
 * @param c    Where its children's echoes come from: the examples echo
 *             none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_float_encoding(const void* v, echo_children* c, echo_piece* out);

/** Echoes an EnumerationList element.
 *
 * @param v    The element, an xtce_enumeration_list_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_enumerations(const void* v, echo_children* c, echo_piece* out);

/** Echoes an Enumeration element.
 *
 * @param v    The element, an xtce_value_enumeration_type.
 * @param c    Where its children's echoes come from: it has none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_enumeration(const void* v, echo_children* c, echo_piece* out);

/** Echoes a ParameterSet element.
 *
 * @param v    The element, an xtce_parameter_set_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_parameters(const void* v, echo_children* c, echo_piece* out);

/** Echoes a Parameter element.
 *
 * @param v    The element, an xtce_parameter_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_parameter(const void* v, echo_children* c, echo_piece* out);

/** Echoes a ParameterProperties element.
 *
 * @param v    The element, an xtce_parameter_properties_type.
 * @param c    Where its children's echoes come from: the examples echo
 *             none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_properties(const void* v, echo_children* c, echo_piece* out);

/** Echoes a ContainerSet element.
 *
 * @param v    The element, an xtce_container_set_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_containers(const void* v, echo_children* c, echo_piece* out);

/** Echoes a SequenceContainer element.
 *
 * @param v    The element, an xtce_sequence_container_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_container(const void* v, echo_children* c, echo_piece* out);

/** Echoes an EntryList element.
 *
 * @param v    The element, an xtce_entry_list_type.
 * @param c    Where its children's echoes come from.
 * @param out  An empty piece, filled in with the element's.
 * @return     0, or -1 after writing why into c->error. */
int echo_entries(const void* v, echo_children* c, echo_piece* out);

/** Echoes a ParameterRefEntry element.
 *
 * @param v    The element, an xtce_parameter_ref_entry_type.
 * @param c    Where its children's echoes come from: the examples echo
 *             none.
 * @param out  An empty piece, filled in with the element's.
 * @return     0. */
int echo_entry(const void* v, echo_children* c, echo_piece* out);


/** Writes the whole document: the XML declaration, then the root
 * element, with the XTCE namespace declared on it.
 *
 * @param root  The root SpaceSystem element's piece, which is freed.
 * @param out   An empty text, filled in with the document, which ends in
 *              a newline. */
void echo_document(echo_piece* root, echo_text* out);

/** Writes why the library couldn't read a document, as the message of an
 * echo that failed.
 *
 * @param err    What the library said.
 * @param error  Where the message goes, ECHO_ERROR_SIZE bytes. */
void echo_read_error(const xtce_parse_error* err, char* error);

/* An echo: reads the document `input`, `len` bytes, and writes its echo
 * into `out`, an empty text.  It returns 0, or -1 after writing why into
 * `error`, ECHO_ERROR_SIZE bytes. */
typedef int (*echo_fn)(const char* input, size_t len, echo_text* out,
                       char* error);

/** Runs an echo example: reads the document named on the command line,
 * echoes it, writes the echo to standard output, and compares it with the
 * input, saying on standard error whether they match.
 *
 * @param argc     The number of command-line arguments.
 * @param argv     The arguments.
 * @param program  The example's name, for its messages.
 * @param echo     Echoes a document's text.
 * @return         0 if the echo matches the input; 1, after a message, if
 *                 it doesn't, or the input can't be read or echoed. */
int echo_main(int argc, char** argv, const char* program, echo_fn echo);

#ifdef __cplusplus
}
#endif

#endif /* ECHO_H */
