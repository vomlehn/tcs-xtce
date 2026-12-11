/* What the C and C++ versions of the echo examples share; echo.h says what
 * it is.  Built as C and as C++. */
#include "echo.h"

#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The XML declaration that starts the echo: the library doesn't keep the
 * input's. */
#define DECLARATION "<?xml version=\"1.0\" encoding=\"UTF-8\"?>"

/* The indentation of one level of nesting. */
#define INDENT "  "

/* The number of elements of an array. */
#define COUNT(a) (sizeof(a) / sizeof((a)[0]))

/* The XML lexical forms of the values of the enumerations the walks write,
 * in the order of their C constants.  The C library gives no function for
 * them, as Rust's as_str and Python's enumerations' values do. */
static const char* const SYSTEM_TYPES[] = {"asset", "assetGroup",
                                           "assetComponent", "unknown"};
static const char* const VALIDATION_STATUSES[] = {
        "Unknown",   "Working",  "Draft",    "Test",
        "Validated", "Released", "Withdrawn"};
static const char* const UNIT_FORMS[] = {"calibrated", "uncalibrated",
                                         "raw"};
static const char* const BIT_ORDERS[] = {"leastSignificantBitFirst",
                                         "mostSignificantBitFirst"};
static const char* const INTEGER_ENCODINGS[] = {
        "unsigned",       "signMagnitude", "twosComplement",
        "onesComplement", "BCD",           "packedBCD"};
static const char* const FLOAT_ENCODINGS[] = {
        "IEEE754_1985", "IEEE754", "MILSTD_1750A", "DEC", "IBM", "TI"};
static const char* const FLOAT_ENCODING_SIZES[] = {"16", "32", "40", "48",
                                                   "64", "80", "128"};
static const char* const FLOAT_SIZES[] = {"32", "64", "128"};
static const char* const DATA_SOURCES[] = {"telemetered", "derived",
                                           "constant", "local", "ground"};

/** Appends bytes to a text, exiting if memory runs out.
 *
 * @param t  The text.
 * @param s  The bytes.
 * @param n  How many there are. */
static void put(echo_text* t, const char* s, size_t n) {
        if (t->len + n + 1 > t->cap) {
                size_t cap = t->cap ? t->cap : 64;
                while (t->len + n + 1 > cap) cap *= 2;
                char* grown = (char*)realloc(t->s, cap);
                if (!grown) {
                        fputs("echo: out of memory\n", stderr);
                        exit(1);
                }
                t->s = grown;
                t->cap = cap;
        }
        memcpy(t->s + t->len, s, n);
        t->len += n;
        t->s[t->len] = '\0';
}

/** Appends a NUL-terminated string to a text.
 *
 * @param t  The text.
 * @param s  The string. */
static void puts_(echo_text* t, const char* s) { put(t, s, strlen(s)); }

void echo_text_free(echo_text* t) {
        free(t->s);
        t->s = NULL;
        t->len = t->cap = 0;
}

void echo_piece_free(echo_piece* p) {
        echo_text_free(&p->attrs);
        echo_text_free(&p->text);
        echo_text_free(&p->children);
        p->has_text = false;
}

/** Appends text, escaping what XML needs escaped.
 *
 * @param t     The text appended to.
 * @param s     The text to append, unescaped, NUL-terminated.
 * @param attr  Whether it is an attribute's value, in double quotes,
 *              which escapes '"' too. */
static void escape(echo_text* t, const char* s, bool attr) {
        for (; *s; s++) {
                if (*s == '&')
                        puts_(t, "&amp;");
                else if (*s == '<')
                        puts_(t, "&lt;");
                else if (*s == '>')
                        puts_(t, "&gt;");
                else if (*s == '"' && attr)
                        puts_(t, "&quot;");
                else
                        put(t, s, 1);
        }
}

/** Adds an attribute whose value is a string, if it was given.
 *
 * @param p     The piece.
 * @param name  The attribute's name.
 * @param v     Its value, or NULL. */
static void attr_str(echo_piece* p, const char* name, const char* v) {
        if (!v) return;
        puts_(&p->attrs, " ");
        puts_(&p->attrs, name);
        puts_(&p->attrs, "=\"");
        escape(&p->attrs, v, true);
        puts_(&p->attrs, "\"");
}

/** Adds an attribute whose value is an integer, if it was given.
 *
 * @param p     The piece.
 * @param name  The attribute's name.
 * @param v     Its value, or NULL. */
static void attr_int(echo_piece* p, const char* name, const int64_t* v) {
        char buf[32];
        if (!v) return;
        snprintf(buf, sizeof buf, "%" PRId64, *v);
        attr_str(p, name, buf);
}

/** Adds an attribute whose value is a boolean, if it was given.
 *
 * @param p     The piece.
 * @param name  The attribute's name.
 * @param v     Its value, or NULL. */
static void attr_bool(echo_piece* p, const char* name, const bool* v) {
        if (v) attr_str(p, name, *v ? "true" : "false");
}

/** Adds an attribute whose value is a double, if it was given, in the
 * form the library writes it in.
 *
 * @param p     The piece.
 * @param name  The attribute's name.
 * @param v     Its value, or NULL. */
static void attr_double(echo_piece* p, const char* name, const double* v) {
        uint8_t buf[32];
        xtce_pk_text t;
        if (!v) return;
        t.buf = buf;
        t.cap = sizeof buf;
        t.len = 0;
        buf[0] = 0;
        xtce_pk_text_double(&t, *v);
        attr_str(p, name, (const char*)buf);
}

/** Adds an attribute whose value is of an enumeration, if it was given.
 *
 * @param p      The piece.
 * @param name   The attribute's name.
 * @param v      Its value, or NULL.
 * @param forms  The lexical form of each of the enumeration's values.
 * @param n      How many there are. */
static void attr_enum(echo_piece* p, const char* name, const int32_t* v,
                      const char* const* forms, size_t n) {
        if (v) attr_str(p, name, *v >= 0 && (size_t)*v < n ? forms[*v] : "?");
}

/** Sets an element's text.
 *
 * @param p  The piece.
 * @param s  The text, unescaped. */
static void set_text(echo_piece* p, const char* s) {
        escape(&p->text, s, false);
        p->has_text = true;
}

/** Writes an element, as at the top level: its children indented one
 * level, with no newline after its end tag.
 *
 * @param p     The element's piece.
 * @param name  Its name.
 * @param out   The text it is appended to. */
static void write_piece(const echo_piece* p, const char* name,
                        echo_text* out) {
        puts_(out, "<");
        puts_(out, name);
        if (p->attrs.s) puts_(out, p->attrs.s);
        if (p->has_text) {
                puts_(out, ">");
                if (p->text.s) puts_(out, p->text.s);
        } else if (!p->children.s) {
                puts_(out, "/>");
                return;
        } else {
                puts_(out, ">");
                puts_(out, p->children.s);
                puts_(out, "\n");
        }
        puts_(out, "</");
        puts_(out, name);
        puts_(out, ">");
}

/** Adds a child element, freeing its piece.
 *
 * @param p      The parent's piece.
 * @param name   The child's element name.
 * @param child  The child's piece. */
static void add_child(echo_piece* p, const char* name, echo_piece* child) {
        echo_text t = {NULL, 0, 0};
        write_piece(child, name, &t);
        const char* line = t.s;
        while (line) {
                const char* nl = strchr(line, '\n');
                size_t n = nl ? (size_t)(nl - line) : strlen(line);
                puts_(&p->children, "\n" INDENT);
                put(&p->children, line, n);
                line = nl ? nl + 1 : NULL;
        }
        echo_text_free(&t);
        echo_piece_free(child);
}

/** Echoes a child element and adds it.
 *
 * @param p     The parent's piece.
 * @param c     Where the child's echo comes from.
 * @param name  The child's element name.
 * @param v     The child.
 * @param walk  The walk for the child's type.
 * @return      0, or -1 after writing why into c->error. */
static int child(echo_piece* p, echo_children* c, const char* name,
                 const void* v, echo_walk walk) {
        echo_piece k;
        memset(&k, 0, sizeof k);
        if (c->child(c, v, walk, &k)) {
                echo_piece_free(&k);
                return -1;
        }
        add_child(p, name, &k);
        return 0;
}

/** Adds a child element that holds only text, if it was given.
 *
 * @param p     The piece.
 * @param name  The child's element name.
 * @param s     Its text, or NULL. */
static void text_child(echo_piece* p, const char* name, const char* s) {
        echo_piece k;
        if (!s) return;
        memset(&k, 0, sizeof k);
        set_text(&k, s);
        add_child(p, name, &k);
}

/** Fails for an element the examples don't echo.
 *
 * @param c     Where the message goes.
 * @param name  The element's name.
 * @return      -1. */
static int unsupported(echo_children* c, const char* name) {
        snprintf(c->error, sizeof c->error,
                 "the echo examples don't echo <%s>; add it to echo.c", name);
        return -1;
}

int echo_space_system(const void* v, echo_children* c, echo_piece* out) {
        const xtce_space_system_type* e = (const xtce_space_system_type*)v;
        out->walk = echo_space_system;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_enum(out, "type", e->system_type, SYSTEM_TYPES,
                  COUNT(SYSTEM_TYPES));
        attr_str(out, "assetType", e->asset_type);
        attr_str(out, "operationalStatus", e->operational_status);
        attr_str(out, "xml:base", e->xml_base);
        text_child(out, "LongDescription", e->long_description);
        if (e->header &&
            child(out, c, "Header", e->header, echo_header))
                return -1;
        if (e->telemetry_meta_data &&
            child(out, c, "TelemetryMetaData", e->telemetry_meta_data,
                  echo_telemetry))
                return -1;
        for (size_t i = 0; i < e->space_system_len; i++)
                if (child(out, c, "SpaceSystem", &e->space_system[i],
                          echo_space_system))
                        return -1;
        return 0;
}

int echo_header(const void* v, echo_children* c, echo_piece* out) {
        const xtce_header_type* e = (const xtce_header_type*)v;
        (void)c;
        out->walk = echo_header;
        attr_str(out, "version", e->version);
        attr_str(out, "date", e->date);
        attr_str(out, "classification", e->classification);
        attr_str(out, "classificationInstructions",
                 e->classification_instructions);
        attr_enum(out, "validationStatus", &e->validation_status,
                  VALIDATION_STATUSES, COUNT(VALIDATION_STATUSES));
        return 0;
}

int echo_telemetry(const void* v, echo_children* c, echo_piece* out) {
        const xtce_telemetry_meta_data_type* e =
                (const xtce_telemetry_meta_data_type*)v;
        out->walk = echo_telemetry;
        if (e->parameter_type_set &&
            child(out, c, "ParameterTypeSet", e->parameter_type_set,
                  echo_parameter_types))
                return -1;
        if (e->parameter_set &&
            child(out, c, "ParameterSet", e->parameter_set, echo_parameters))
                return -1;
        if (e->container_set &&
            child(out, c, "ContainerSet", e->container_set, echo_containers))
                return -1;
        return 0;
}

int echo_parameter_types(const void* v, echo_children* c, echo_piece* out) {
        const xtce_parameter_type_set_type* e =
                (const xtce_parameter_type_set_type*)v;
        out->walk = echo_parameter_types;
        for (size_t i = 0; i < e->items_len; i++) {
                const xtce_parameter_type_set_choice* t = &e->items[i];
                int r;
                if (t->integer_parameter_type)
                        r = child(out, c, "IntegerParameterType",
                                  t->integer_parameter_type,
                                  echo_integer_type);
                else if (t->float_parameter_type)
                        r = child(out, c, "FloatParameterType",
                                  t->float_parameter_type, echo_float_type);
                else if (t->enumerated_parameter_type)
                        r = child(out, c, "EnumeratedParameterType",
                                  t->enumerated_parameter_type,
                                  echo_enumerated_type);
                else
                        r = unsupported(c, "ParameterTypeSet's child");
                if (r) return -1;
        }
        return 0;
}

int echo_units(const void* v, echo_children* c, echo_piece* out) {
        const xtce_unit_set_type* e = (const xtce_unit_set_type*)v;
        out->walk = echo_units;
        for (size_t i = 0; i < e->unit_len; i++)
                if (child(out, c, "Unit", &e->unit[i], echo_unit)) return -1;
        return 0;
}

int echo_unit(const void* v, echo_children* c, echo_piece* out) {
        const xtce_unit_type* e = (const xtce_unit_type*)v;
        (void)c;
        out->walk = echo_unit;
        attr_double(out, "power", e->power);
        attr_str(out, "factor", e->factor);
        attr_str(out, "description", e->description);
        attr_enum(out, "form", e->form, UNIT_FORMS, COUNT(UNIT_FORMS));
        set_text(out, e->value);
        return 0;
}

/** Adds the data encoding a parameter type gives, the choice of the
 * integer, float and enumerated parameter types, whose C structs are
 * alike but distinct.
 *
 * @param p        The parameter type's piece.
 * @param c        Where the encoding's echo comes from.
 * @param integer  Its IntegerDataEncoding, or NULL.
 * @param fl       Its FloatDataEncoding, or NULL.
 * @param other    Whether it has an encoding of another kind.
 * @return         0, or -1 after writing why into c->error. */
static int encoding(echo_piece* p, echo_children* c,
                    const xtce_integer_data_encoding_type* integer,
                    const xtce_float_data_encoding_type* fl, bool other) {
        if (integer)
                return child(p, c, "IntegerDataEncoding", integer,
                             echo_integer_encoding);
        if (fl)
                return child(p, c, "FloatDataEncoding", fl,
                             echo_float_encoding);
        if (other)
                return unsupported(
                        c, "BinaryDataEncoding or StringDataEncoding");
        return 0;
}

/* The integer, float and enumerated parameter types' choices of encoding
 * have the same members: the arguments `encoding` takes from one, which
 * may be NULL. */
#define ENCODING(p, c, ch)                                               \
        encoding((p), (c), (ch) ? (ch)->integer_data_encoding : NULL,    \
                 (ch) ? (ch)->float_data_encoding : NULL,                \
                 (ch) && !(ch)->integer_data_encoding &&                 \
                         !(ch)->float_data_encoding)

int echo_integer_type(const void* v, echo_children* c, echo_piece* out) {
        const xtce_integer_parameter_type* e =
                (const xtce_integer_parameter_type*)v;
        out->walk = echo_integer_type;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_str(out, "baseType", e->base_type);
        attr_int(out, "initialValue", e->initial_value);
        attr_int(out, "sizeInBits", e->size_in_bits);
        attr_bool(out, "signed", e->signed_);
        text_child(out, "LongDescription", e->long_description);
        if (e->unit_set && child(out, c, "UnitSet", e->unit_set, echo_units))
                return -1;
        return ENCODING(out, c, e->choice);
}

int echo_float_type(const void* v, echo_children* c, echo_piece* out) {
        const xtce_float_parameter_type* e =
                (const xtce_float_parameter_type*)v;
        out->walk = echo_float_type;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_str(out, "baseType", e->base_type);
        attr_double(out, "initialValue", e->initial_value);
        attr_enum(out, "sizeInBits", e->size_in_bits, FLOAT_SIZES,
                  COUNT(FLOAT_SIZES));
        text_child(out, "LongDescription", e->long_description);
        if (e->unit_set && child(out, c, "UnitSet", e->unit_set, echo_units))
                return -1;
        return ENCODING(out, c, e->choice);
}

int echo_enumerated_type(const void* v, echo_children* c, echo_piece* out) {
        const xtce_enumerated_parameter_type* e =
                (const xtce_enumerated_parameter_type*)v;
        out->walk = echo_enumerated_type;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_str(out, "baseType", e->base_type);
        attr_str(out, "initialValue", e->initial_value);
        text_child(out, "LongDescription", e->long_description);
        if (e->unit_set && child(out, c, "UnitSet", e->unit_set, echo_units))
                return -1;
        if (ENCODING(out, c, e->choice)) return -1;
        return child(out, c, "EnumerationList", &e->enumeration_list,
                     echo_enumerations);
}

int echo_integer_encoding(const void* v, echo_children* c, echo_piece* out) {
        const xtce_integer_data_encoding_type* e =
                (const xtce_integer_data_encoding_type*)v;
        (void)c;
        out->walk = echo_integer_encoding;
        attr_enum(out, "bitOrder", e->bit_order, BIT_ORDERS,
                  COUNT(BIT_ORDERS));
        attr_str(out, "byteOrder", e->byte_order);
        attr_enum(out, "encoding", e->encoding, INTEGER_ENCODINGS,
                  COUNT(INTEGER_ENCODINGS));
        attr_int(out, "sizeInBits", e->size_in_bits);
        attr_int(out, "changeThreshold", e->change_threshold);
        return 0;
}

int echo_float_encoding(const void* v, echo_children* c, echo_piece* out) {
        const xtce_float_data_encoding_type* e =
                (const xtce_float_data_encoding_type*)v;
        (void)c;
        out->walk = echo_float_encoding;
        attr_enum(out, "bitOrder", e->bit_order, BIT_ORDERS,
                  COUNT(BIT_ORDERS));
        attr_str(out, "byteOrder", e->byte_order);
        attr_enum(out, "encoding", e->encoding, FLOAT_ENCODINGS,
                  COUNT(FLOAT_ENCODINGS));
        attr_enum(out, "sizeInBits", e->size_in_bits, FLOAT_ENCODING_SIZES,
                  COUNT(FLOAT_ENCODING_SIZES));
        attr_double(out, "changeThreshold", e->change_threshold);
        return 0;
}

int echo_enumerations(const void* v, echo_children* c, echo_piece* out) {
        const xtce_enumeration_list_type* e =
                (const xtce_enumeration_list_type*)v;
        out->walk = echo_enumerations;
        for (size_t i = 0; i < e->enumeration_len; i++)
                if (child(out, c, "Enumeration", &e->enumeration[i],
                          echo_enumeration))
                        return -1;
        return 0;
}

int echo_enumeration(const void* v, echo_children* c, echo_piece* out) {
        const xtce_value_enumeration_type* e =
                (const xtce_value_enumeration_type*)v;
        (void)c;
        out->walk = echo_enumeration;
        attr_int(out, "value", &e->value);
        attr_int(out, "maxValue", e->max_value);
        attr_str(out, "label", e->label);
        attr_str(out, "shortDescription", e->short_description);
        return 0;
}

int echo_parameters(const void* v, echo_children* c, echo_piece* out) {
        const xtce_parameter_set_type* e = (const xtce_parameter_set_type*)v;
        out->walk = echo_parameters;
        for (size_t i = 0; i < e->items_len; i++) {
                const xtce_parameter_type* p = e->items[i].parameter;
                if (!p) return unsupported(c, "ParameterRef");
                if (child(out, c, "Parameter", p, echo_parameter)) return -1;
        }
        return 0;
}

int echo_parameter(const void* v, echo_children* c, echo_piece* out) {
        const xtce_parameter_type* e = (const xtce_parameter_type*)v;
        out->walk = echo_parameter;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_str(out, "parameterTypeRef", e->parameter_type_ref);
        attr_str(out, "initialValue", e->initial_value);
        text_child(out, "LongDescription", e->long_description);
        if (e->parameter_properties &&
            child(out, c, "ParameterProperties", e->parameter_properties,
                  echo_properties))
                return -1;
        return 0;
}

int echo_properties(const void* v, echo_children* c, echo_piece* out) {
        const xtce_parameter_properties_type* e =
                (const xtce_parameter_properties_type*)v;
        (void)c;
        out->walk = echo_properties;
        attr_enum(out, "dataSource", e->data_source, DATA_SOURCES,
                  COUNT(DATA_SOURCES));
        attr_bool(out, "readOnly", e->read_only);
        attr_bool(out, "persistence", e->persistence);
        return 0;
}

int echo_containers(const void* v, echo_children* c, echo_piece* out) {
        const xtce_container_set_type* e = (const xtce_container_set_type*)v;
        out->walk = echo_containers;
        for (size_t i = 0; i < e->sequence_container_len; i++)
                if (child(out, c, "SequenceContainer",
                          &e->sequence_container[i], echo_container))
                        return -1;
        return 0;
}

int echo_container(const void* v, echo_children* c, echo_piece* out) {
        const xtce_sequence_container_type* e =
                (const xtce_sequence_container_type*)v;
        out->walk = echo_container;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "name", e->name);
        attr_bool(out, "abstract", e->abstract_);
        attr_str(out, "idlePattern", e->idle_pattern);
        text_child(out, "LongDescription", e->long_description);
        return child(out, c, "EntryList", &e->entry_list, echo_entries);
}

int echo_entries(const void* v, echo_children* c, echo_piece* out) {
        const xtce_entry_list_type* e = (const xtce_entry_list_type*)v;
        out->walk = echo_entries;
        for (size_t i = 0; i < e->items_len; i++) {
                const xtce_parameter_ref_entry_type* r =
                        e->items[i].parameter_ref_entry;
                if (!r) return unsupported(c, "EntryList's child");
                if (child(out, c, "ParameterRefEntry", r, echo_entry))
                        return -1;
        }
        return 0;
}

int echo_entry(const void* v, echo_children* c, echo_piece* out) {
        const xtce_parameter_ref_entry_type* e =
                (const xtce_parameter_ref_entry_type*)v;
        (void)c;
        out->walk = echo_entry;
        attr_str(out, "shortDescription", e->short_description);
        attr_str(out, "parameterRef", e->parameter_ref);
        return 0;
}

void echo_read_error(const xtce_parse_error* err, char* error) {
        snprintf(error, ECHO_ERROR_SIZE, "line %zu: %s", err->line,
                 err->message);
}

void echo_document(echo_piece* root, echo_text* out) {
        echo_piece p = *root;
        memset(&p.attrs, 0, sizeof p.attrs);
        puts_(&p.attrs, " xmlns=\"");
        puts_(&p.attrs, xtce_namespace());
        puts_(&p.attrs, "\"");
        if (root->attrs.s) puts_(&p.attrs, root->attrs.s);
        echo_text_free(&root->attrs);
        puts_(out, DECLARATION "\n");
        write_piece(&p, "SpaceSystem", out);
        puts_(out, "\n");
        echo_piece_free(&p);
        memset(root, 0, sizeof *root);
}

/** Takes the comments out of a document, and each line that held only a
 * comment: they are what the library doesn't keep.
 *
 * @param s    The document, NUL-terminated.
 * @param out  An empty text, filled in with the document without its
 *             comments. */
static void without_comments(const char* s, echo_text* out) {
        const char* start;
        while ((start = strstr(s, "<!--")) != NULL) {
                const char* end = strstr(start, "-->");
                const char* after = end ? end + 3 : start + strlen(start);
                const char* line = start;
                while (line > s && line[-1] != '\n') line--;
                bool blank = true;
                for (const char* q = line; q < start; q++)
                        if (*q != ' ' && *q != '\t') blank = false;
                if (blank && *after == '\n') {
                        put(out, s, (size_t)(line - s));
                        s = after + 1;
                } else {
                        put(out, s, (size_t)(start - s));
                        s = after;
                }
        }
        puts_(out, s);
}

/** Prints a line in a message, in double quotes with newlines, quotes and
 * backslashes escaped, as the Rust version shows it.
 *
 * @param line  The line's first byte, or NULL past the end.
 * @param n     Its length, with its newline. */
static void show(const char* line, size_t n) {
        if (!line) {
                fputs("(nothing)", stderr);
                return;
        }
        fputc('"', stderr);
        for (size_t i = 0; i < n; i++) {
                if (line[i] == '\n')
                        fputs("\\n", stderr);
                else if (line[i] == '"' || line[i] == '\\')
                        fprintf(stderr, "\\%c", line[i]);
                else
                        fputc(line[i], stderr);
        }
        fputc('"', stderr);
}

/** Gives the length of the line that starts at `s`, with its newline.
 *
 * @param s    The line's first byte.
 * @param end  The end of the text.
 * @return     The length; 0 at the end. */
static size_t line_len(const char* s, const char* end) {
        const char* nl = (const char*)memchr(s, '\n', (size_t)(end - s));
        return nl ? (size_t)(nl - s) + 1 : (size_t)(end - s);
}

/** Compares the echo with the input line by line, and says where they
 * first differ, if they do.
 *
 * @param program  The example's name.
 * @param path     The input's file name.
 * @param a        The input, without its comments.
 * @param b        The echo.
 * @return         0 if they are the same, 1 if not. */
static int compare(const char* program, const char* path, const echo_text* a,
                   const echo_text* b) {
        const char *x = a->s ? a->s : "", *y = b->s ? b->s : "";
        const char *xe = x + a->len, *ye = y + b->len;
        if (a->len == b->len && memcmp(x, y, a->len) == 0) {
                fprintf(stderr, "%s: the echo matches %s, its comments aside\n",
                        program, path);
                return 0;
        }
        for (size_t n = 1;; n++) {
                size_t lx = line_len(x, xe), ly = line_len(y, ye);
                if (lx != ly || memcmp(x, y, lx) != 0) {
                        fprintf(stderr,
                                "%s: the echo differs from %s at line %zu "
                                "(counting without comments):\n  input: ",
                                program, path, n);
                        show(lx ? x : NULL, lx);
                        fputs("\n  echo:  ", stderr);
                        show(ly ? y : NULL, ly);
                        fputs("\n", stderr);
                        return 1;
                }
                x += lx;
                y += ly;
        }
}

/** Reads a whole file.
 *
 * @param path  The file's name.
 * @param out   An empty text, filled in with the file's bytes.
 * @return      0, or -1 if the file can't be read. */
static int read_file(const char* path, echo_text* out) {
        char buf[4096];
        size_t n;
        FILE* f = fopen(path, "rb");
        if (!f) return -1;
        while ((n = fread(buf, 1, sizeof buf, f)) > 0) put(out, buf, n);
        int bad = ferror(f);
        fclose(f);
        return bad ? -1 : 0;
}

int echo_main(int argc, char** argv, const char* program, echo_fn echo) {
        echo_text input = {NULL, 0, 0}, output = {NULL, 0, 0};
        echo_text expected = {NULL, 0, 0};
        char error[ECHO_ERROR_SIZE];
        if (argc != 2) {
                fprintf(stderr, "usage: %s FILE.xtce\n", program);
                return 1;
        }
        if (read_file(argv[1], &input)) {
                fprintf(stderr, "%s: %s: can't read it\n", program, argv[1]);
                return 1;
        }
        error[0] = '\0';
        if (echo(input.s ? input.s : "", input.len, &output, error)) {
                fprintf(stderr, "%s: %s: %s\n", program, argv[1], error);
                echo_text_free(&input);
                echo_text_free(&output);
                return 1;
        }
        if (output.s) fwrite(output.s, 1, output.len, stdout);
        without_comments(input.s ? input.s : "", &expected);
        int status = compare(program, argv[1], &expected, &output);
        echo_text_free(&input);
        echo_text_free(&output);
        echo_text_free(&expected);
        return status;
}
