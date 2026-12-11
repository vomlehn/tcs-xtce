/* echo-callbacks: echoes an XTCE document from the callbacks the reader
 * calls for each element, then checks that the echo matches the document.
 *
 * xtce_observe reads the document bottom-up, calling the observer's
 * callback for each element once it has called those of the element's
 * children.  Each callback here echoes its element.  Its children's
 * echoes, made by their callbacks before it, are the last ones made and
 * not yet taken, so the callback first walks the element once only to
 * count its children, then takes that many echoes, in order, for the walk
 * that echoes it.  When the root's callback has run, its echo is the
 * whole document's.  ../../echo-common/c/echo.c, which echo-tree shares,
 * says what each element type's echo holds.  The same file is built as C
 * and as C++; the Rust, C, C++ and Python versions write the same echo.
 *
 * usage: echo-callbacks FILE.xtce
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <tcsxtce.h>

#include "echo.h"

/* The echoes the callbacks have made and their parents' callbacks have not
 * yet taken, in the order they were made: the callbacks' context.  One
 * read uses it, on the thread that reads. */
struct made {
        /* Each echo. */
        echo_piece* pieces;
        /* How many there are. */
        size_t n;
        /* How many `pieces` has room for. */
        size_t cap;
        /* Why a callback stopped reading, NUL-terminated. */
        char error[ECHO_ERROR_SIZE];
};

/* Children that only count the children a walk asks for. */
struct count {
        /* The children, first, so that a pointer to it is one to this. */
        echo_children c;
        /* How many children the walk has asked for. */
        size_t n;
};

/* Children whose echoes their callbacks made: taken in order. */
struct take {
        /* The children, first, so that a pointer to it is one to this. */
        echo_children c;
        /* The echoes of the element's children, in document order. */
        echo_piece* pieces;
        /* How many of them have been taken. */
        size_t next;
};

/** Counts a child, leaving its piece empty.
 *
 * @param c     A struct count's children.
 * @param v     The child.
 * @param walk  The walk for the child's type.
 * @param out   An empty piece, left empty.
 * @return      0. */
static int count_child(echo_children* c, const void* v, echo_walk walk,
                       echo_piece* out) {
        (void)v;
        (void)walk;
        (void)out;
        ((struct count*)c)->n++;
        return 0;
}

/** Takes the next child's echo, checking that it is of the type the walk
 * expects.
 *
 * @param c     A struct take's children.
 * @param v     The child.
 * @param walk  The walk for the child's type.
 * @param out   An empty piece, given the echo.
 * @return      0, or -1 after writing why into c->error. */
static int take_child(echo_children* c, const void* v, echo_walk walk,
                      echo_piece* out) {
        struct take* t = (struct take*)c;
        echo_piece* p = &t->pieces[t->next++];
        (void)v;
        if (p->walk != walk) {
                snprintf(c->error, sizeof c->error,
                         "a callback's echo is of another type than its "
                         "parent's walk wants");
                return -1;
        }
        *out = *p;
        memset(p, 0, sizeof *p);
        return 0;
}

/** Echoes an element in its callback, taking its children's echoes and
 * keeping its own for its parent's callback.
 *
 * @param m     The echoes not yet taken.
 * @param v     The element.
 * @param walk  The walk for the element's type.
 * @return      0, or 1, which stops reading, after writing why into
 *              m->error. */
static int seen(struct made* m, const void* v, echo_walk walk) {
        struct count k;
        struct take t;
        echo_piece p;
        memset(&k, 0, sizeof k);
        memset(&p, 0, sizeof p);
        k.c.child = count_child;
        walk(v, &k.c, &p);
        echo_piece_free(&p);
        if (k.n > m->n) {
                snprintf(m->error, sizeof m->error,
                         "an element has more children than the callbacks "
                         "echoed");
                return 1;
        }
        memset(&t, 0, sizeof t);
        t.c.child = take_child;
        t.pieces = m->pieces + (m->n - k.n);
        int r = walk(v, &t.c, &p);
        for (size_t i = 0; i < k.n; i++) echo_piece_free(&t.pieces[i]);
        m->n -= k.n;
        if (r) {
                snprintf(m->error, sizeof m->error, "%s", t.c.error);
                echo_piece_free(&p);
                return 1;
        }
        if (m->n == m->cap) {
                size_t cap = m->cap ? 2 * m->cap : 16;
                echo_piece* grown = (echo_piece*)realloc(
                        m->pieces, cap * sizeof *grown);
                if (!grown) {
                        fputs("echo-callbacks: out of memory\n", stderr);
                        exit(1);
                }
                m->pieces = grown;
                m->cap = cap;
        }
        m->pieces[m->n++] = p;
        return 0;
}

/* Defines the callback for an element type: `name`, the observer's member
 * for it; `type`, its C struct; `walk`, the walk that echoes it. */
#define CALLBACK(name, type, walk)                                 \
        static int on_##name(void* ctx, const type* v) {           \
                return seen((struct made*)ctx, v, walk);           \
        }

CALLBACK(space_system_type, xtce_space_system_type, echo_space_system)
CALLBACK(header_type, xtce_header_type, echo_header)
CALLBACK(telemetry_meta_data_type, xtce_telemetry_meta_data_type,
         echo_telemetry)
CALLBACK(parameter_type_set_type, xtce_parameter_type_set_type,
         echo_parameter_types)
CALLBACK(integer_parameter_type, xtce_integer_parameter_type,
         echo_integer_type)
CALLBACK(float_parameter_type, xtce_float_parameter_type, echo_float_type)
CALLBACK(enumerated_parameter_type, xtce_enumerated_parameter_type,
         echo_enumerated_type)
CALLBACK(unit_set_type, xtce_unit_set_type, echo_units)
CALLBACK(unit_type, xtce_unit_type, echo_unit)
CALLBACK(integer_data_encoding_type, xtce_integer_data_encoding_type,
         echo_integer_encoding)
CALLBACK(float_data_encoding_type, xtce_float_data_encoding_type,
         echo_float_encoding)
CALLBACK(enumeration_list_type, xtce_enumeration_list_type,
         echo_enumerations)
CALLBACK(value_enumeration_type, xtce_value_enumeration_type,
         echo_enumeration)
CALLBACK(parameter_set_type, xtce_parameter_set_type, echo_parameters)
CALLBACK(parameter_type, xtce_parameter_type, echo_parameter)
CALLBACK(parameter_properties_type, xtce_parameter_properties_type,
         echo_properties)
CALLBACK(container_set_type, xtce_container_set_type, echo_containers)
CALLBACK(sequence_container_type, xtce_sequence_container_type,
         echo_container)
CALLBACK(entry_list_type, xtce_entry_list_type, echo_entries)
CALLBACK(parameter_ref_entry_type, xtce_parameter_ref_entry_type,
         echo_entry)

/** Echoes a document from the reader's callbacks.
 *
 * @param input  The document's text.
 * @param len    Its length in bytes.
 * @param out    An empty text, filled in with the echo.
 * @param error  Where to write why it failed, ECHO_ERROR_SIZE bytes.
 * @return       0, or -1 after writing why into `error`. */
static int echo_callbacks(const char* input, size_t len, echo_text* out,
                          char* error) {
        /* The callbacks, one for each element type the sample holds; the
         * reader calls nothing for the others, whose elements the echo
         * would then lack, and the comparison would find. */
        xtce_observer obs;
        xtce_parse_error err;
        struct made m;
        memset(&obs, 0, sizeof obs);
        memset(&m, 0, sizeof m);
        obs.space_system_type = on_space_system_type;
        obs.header_type = on_header_type;
        obs.telemetry_meta_data_type = on_telemetry_meta_data_type;
        obs.parameter_type_set_type = on_parameter_type_set_type;
        obs.integer_parameter_type = on_integer_parameter_type;
        obs.float_parameter_type = on_float_parameter_type;
        obs.enumerated_parameter_type = on_enumerated_parameter_type;
        obs.unit_set_type = on_unit_set_type;
        obs.unit_type = on_unit_type;
        obs.integer_data_encoding_type = on_integer_data_encoding_type;
        obs.float_data_encoding_type = on_float_data_encoding_type;
        obs.enumeration_list_type = on_enumeration_list_type;
        obs.value_enumeration_type = on_value_enumeration_type;
        obs.parameter_set_type = on_parameter_set_type;
        obs.parameter_type = on_parameter_type;
        obs.parameter_properties_type = on_parameter_properties_type;
        obs.container_set_type = on_container_set_type;
        obs.sequence_container_type = on_sequence_container_type;
        obs.entry_list_type = on_entry_list_type;
        obs.parameter_ref_entry_type = on_parameter_ref_entry_type;
        int status = xtce_observe(input, len, &obs, &m, &err);
        int r = 0;
        if (status > 0) {
                snprintf(error, ECHO_ERROR_SIZE, "%s", m.error);
                r = -1;
        } else if (status != XTCE_PARSE_OK) {
                echo_read_error(&err, error);
                r = -1;
        } else if (m.n != 1 || m.pieces[0].walk != echo_space_system) {
                snprintf(error, ECHO_ERROR_SIZE,
                         "the callbacks' echoes don't make one document");
                r = -1;
        } else {
                echo_document(&m.pieces[0], out);
        }
        for (size_t i = 0; i < m.n; i++) echo_piece_free(&m.pieces[i]);
        free(m.pieces);
        return r;
}

int main(int argc, char** argv) {
        return echo_main(argc, argv, "echo-callbacks", echo_callbacks);
}
