/* Tests reading XTCE by typed callbacks, from C; built as C++ too.  Each
 * callback is given the context and each element of its type as it is
 * made, children before their parents, and can stop reading. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <tcsxtce.h>

#define CHECK(cond)                                                            \
        do {                                                                   \
                if (!(cond)) {                                                 \
                        fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, \
                                __LINE__, #cond);                              \
                        exit(1);                                               \
                }                                                              \
        } while (0)

/* A document with elements of several types, nested. */
static const char xml[] =
        "<SpaceSystem name='Top'>\n"
        " <TelemetryMetaData>\n"
        "  <ParameterTypeSet>\n"
        "   <IntegerParameterType name='t' sizeInBits='8'/>\n"
        "  </ParameterTypeSet>\n"
        "  <ParameterSet>\n"
        "   <Parameter name='a' parameterTypeRef='t'/>\n"
        "   <Parameter name='b' parameterTypeRef='t'/>\n"
        "  </ParameterSet>\n"
        " </TelemetryMetaData>\n"
        " <SpaceSystem name='Inner'/>\n"
        "</SpaceSystem>";

/* What the callbacks saw. */
typedef struct seen {
        /* The elements seen, by a letter each, in order. */
        char order[64];
        /* How many letters order holds. */
        size_t n;
        /* The name of the Parameter at which to stop, or NULL. */
        const char* stop_at;
} seen;

/** Records an element seen.
 *
 * @param s  What the callbacks saw.
 * @param c  The element's letter. */
static void saw(seen* s, char c) {
        if (s->n + 1 < sizeof s->order) {
                s->order[s->n++] = c;
                s->order[s->n] = 0;
        }
}

/** Sees a SpaceSystem.
 *
 * @param ctx  What the callbacks saw.
 * @param v    The SpaceSystem.
 * @return     0, to go on. */
static int on_space_system(void* ctx, const xtce_space_system_type* v) {
        saw((seen*)ctx, v->name[0]);
        return 0;
}

/** Sees a Parameter, stopping at the one named by stop_at.
 *
 * @param ctx  What the callbacks saw.
 * @param v    The Parameter.
 * @return     0 to go on, or 5 to stop. */
static int on_parameter(void* ctx, const xtce_parameter_type* v) {
        seen* s = (seen*)ctx;
        saw(s, v->name[0]);
        return s->stop_at && strcmp(v->name, s->stop_at) == 0 ? 5 : 0;
}

/** Sees an IntegerParameterType.
 *
 * @param ctx  What the callbacks saw.
 * @param v    The type.
 * @return     0, to go on. */
static int on_integer_type(void* ctx, const xtce_integer_parameter_type* v) {
        CHECK(v->size_in_bits != NULL && *v->size_in_bits == 8);
        saw((seen*)ctx, 'i');
        return 0;
}

/** Sees a ParameterSet, which holds the Parameters seen before it.
 *
 * @param ctx  What the callbacks saw.
 * @param v    The set.
 * @return     0, to go on. */
static int on_parameter_set(void* ctx, const xtce_parameter_set_type* v) {
        CHECK(v->items_len == 2);
        CHECK(v->items[1].kind == XTCE_PARAMETER_SET_CHOICE_PARAMETER);
        CHECK(strcmp(v->items[1].parameter->name, "b") == 0);
        saw((seen*)ctx, 's');
        return 0;
}

/** Runs the checks, exiting with status 1 at the first that fails.
 *
 * @return  0 when every check passes. */
int main(void) {
        xtce_observer obs;
        xtce_parse_error err;
        xtce_space_system_type* t;
        seen s;

        memset(&obs, 0, sizeof obs);
        obs.space_system_type = on_space_system;
        obs.parameter_type = on_parameter;
        obs.integer_parameter_type = on_integer_type;
        obs.parameter_set_type = on_parameter_set;

        /* Reading by callbacks alone. */
        memset(&s, 0, sizeof s);
        CHECK(xtce_observe(xml, sizeof xml - 1, &obs, &s, &err) ==
              XTCE_PARSE_OK);
        CHECK(strcmp(s.order, "iabsIT") == 0);

        /* Reading into a tree, with the callbacks. */
        memset(&s, 0, sizeof s);
        t = xtce_read(xml, sizeof xml - 1, &obs, &s, &err);
        CHECK(t != NULL);
        CHECK(strcmp(s.order, "iabsIT") == 0);
        CHECK(t->space_system_len == 1);
        xtce_tree_free(t);

        /* A callback that returns a status stops reading. */
        memset(&s, 0, sizeof s);
        s.stop_at = "a";
        CHECK(xtce_observe(xml, sizeof xml - 1, &obs, &s, &err) == 5);
        CHECK(strcmp(s.order, "ia") == 0);
        CHECK(strstr(err.message, "status 5") != NULL);
        memset(&s, 0, sizeof s);
        s.stop_at = "b";
        CHECK(xtce_read(xml, sizeof xml - 1, &obs, &s, &err) == NULL);
        CHECK(strcmp(s.order, "iab") == 0);

        /* A document that can't be read fails, after the callbacks of what
         * came before the error. */
        memset(&s, 0, sizeof s);
        CHECK(xtce_observe("<SpaceSystem name='x'><Bogus/></SpaceSystem>",
                           44, &obs, &s, &err) == XTCE_PARSE_FAILED);
        CHECK(strstr(err.message, "Bogus") != NULL);

        /* With no callbacks set, nothing is called. */
        memset(&obs, 0, sizeof obs);
        CHECK(xtce_observe(xml, sizeof xml - 1, &obs, NULL, &err) ==
              XTCE_PARSE_OK);
        puts("observe_test: ok");
        return 0;
}
