/* Exercises libtcsxtce-parse's C interface to the XTCE tree: read,
 * inspect, change, write, compare, and the errors of each; and the hash
 * under the digest. */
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

/** Says whether XML holds some text.
 *
 * @param x     The XML.
 * @param text  The text, NUL-terminated.
 * @return      1 if it does, else 0. */
static int holds(const xtce_xml* x, const char* text) {
	size_t n = strlen(text), i;
	for (i = 0; i + n <= x->len; ++i) {
		if (memcmp(x->bytes + i, text, n) == 0) return 1;
	}
	return 0;
}

/** Checks reading a document, changing it and writing it again. */
static void read_change_write(void) {
	static const char xml[] =
		"<?xml version=\"1.0\"?>\n"
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\" "
		"name=\"Sat\" systemType=\"assetGroup\">\n"
		"  <TelemetryMetaData/>\n"
		"  <SpaceSystem name=\"Child1\"/>\n"
		"  <SpaceSystem name=\"Child2\"/>\n"
		"</SpaceSystem>\n";
	xtce_parse_error err;
	xtce_space_system_type* t;
	xtce_space_system_type* again;
	xtce_xml* x;

	t = xtce_read(xml, sizeof xml - 1, NULL, NULL, &err);
	CHECK(t != NULL);
	CHECK(strcmp(t->name, "Sat") == 0);
	CHECK(t->short_description == NULL);
	CHECK(t->system_type != NULL);
	CHECK(*t->system_type == XTCE_SYSTEM_TYPE_TYPE_ASSET_GROUP);
	CHECK(t->telemetry_meta_data != NULL);
	CHECK(t->command_meta_data == NULL);
	CHECK(t->space_system_len == 2);
	CHECK(strcmp(t->space_system[1].name, "Child2") == 0);

	/* A string the tree holds is replaced by one of the library's: a
	 * name the XTCE schema allows, without spaces, that XML escapes. */
	xtce_string_free(t->name);
	t->name = xtce_string_new("Renamed&<escaped>");
	x = xtce_write(t, true, &err);
	CHECK(x != NULL);
	CHECK(holds(x, "name=\"Renamed&amp;&lt;escaped&gt;\""));
	CHECK(holds(x, "systemType=\"assetGroup\""));

	/* What it wrote reads back as the same tree. */
	again = xtce_read(x->bytes, x->len, NULL, NULL, &err);
	CHECK(again != NULL);
	CHECK(xtce_tree_equal(t, again, &err) == 1);
	xtce_string_free(again->space_system[0].name);
	again->space_system[0].name = xtce_string_new("Other");
	CHECK(xtce_tree_equal(t, again, &err) == 0);

	xtce_xml_free(x);
	xtce_tree_free(again);
	xtce_tree_free(t);
	xtce_tree_free(NULL);
	xtce_xml_free(NULL);
}

/** Checks that a tree made in the program's own memory is written. */
static void own_tree(void) {
	static char name[] = "Built";
	static char child_name[] = "Child";
	xtce_system_type_type kind = XTCE_SYSTEM_TYPE_TYPE_ASSET;
	xtce_space_system_type child;
	xtce_space_system_type t;
	xtce_parse_error err;
	xtce_xml* x;

	memset(&child, 0, sizeof child);
	child.name = child_name;
	memset(&t, 0, sizeof t);
	t.name = name;
	t.system_type = &kind;
	t.space_system = &child;
	t.space_system_len = 1;
	x = xtce_write(&t, false, &err);
	CHECK(x != NULL);
	CHECK(holds(x, "name=\"Built\" systemType=\"asset\""));
	CHECK(holds(x, "<SpaceSystem name=\"Child\"/>"));
	xtce_xml_free(x);

	/* A value that is no enumeration's can't be written. */
	kind = 1000;
	CHECK(xtce_write(&t, false, &err) == NULL);
	CHECK(strstr(err.message, "1000") != NULL);
	CHECK(xtce_tree_equal(&t, &t, &err) == XTCE_PARSE_FAILED);
}

/** Checks the errors of reading. */
static void errors(void) {
	static const char bogus[] =
		"<SpaceSystem name='x'>\n<Bogus/></SpaceSystem>";
	xtce_parse_error err;

	memset(&err, 0, sizeof err);
	CHECK(xtce_read(bogus, sizeof bogus - 1, NULL, NULL, &err) == NULL);
	CHECK(strstr(err.message, "Bogus") != NULL);
	CHECK(err.line == 2);
	CHECK(xtce_read(bogus, sizeof bogus - 1, NULL, NULL, NULL) == NULL);
	CHECK(xtce_read(NULL, 0, NULL, NULL, &err) == NULL);
	CHECK(xtce_read_file("/nonexistent.xtce", NULL, NULL, &err) == NULL);
	CHECK(strstr(err.message, "/nonexistent.xtce") != NULL);
}

/** Checks that a name reference holding white space is refused, through
 * the Rust parser, at the attribute holding it. */
static void reference_with_space(void) {
	static const char doc[] =
		"<SpaceSystem xmlns='http://www.omg.org/spec/XTCE/20250214'"
		" name='S'>\n<TelemetryMetaData><ParameterSet>\n"
		"<Parameter name='P' parameterTypeRef=' T'/>\n"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>";
	xtce_parse_error err;

	memset(&err, 0, sizeof err);
	CHECK(xtce_read(doc, sizeof doc - 1, NULL, NULL, &err) == NULL);
	CHECK(strstr(err.message, "attribute parameterTypeRef on <Parameter>: "
			"the reference ' T' holds white space") != NULL);
	CHECK(err.line == 3);
	CHECK(err.column == 21);
}

/** Checks the hash under the digest against FIPS 180-4's SHA-256 example
 * of one block, "abc", and the digest's sizes. */
static void sha256(void) {
	uint8_t h[XTCE_DIGEST_SIZE];
	char hex[XTCE_DIGEST_HEX_SIZE];
	CHECK(XTCE_DIGEST_SIZE == 32);
	CHECK(XTCE_DIGEST_HEX_SIZE == 65);
	xtce_sha256("abc", 3, h);
	xtce_digest_hex(h, hex);
	CHECK(strcmp(hex, "ba7816bf8f01cfea414140de5dae2223"
		      "b00361a396177a9cb410ff61f20015ad") == 0);
}

/** Runs the checks, exiting with status 1 at the first that fails.
 *
 * @return  0 when every check passes. */
int main(void) {
	CHECK(strcmp(xtce_schema_version(), "1.3") == 0);
	CHECK(strcmp(xtce_root_element(), "SpaceSystem") == 0);
	CHECK(strstr(xtce_namespace(), "XTCE") != NULL);
	read_change_write();
	own_tree();
	errors();
	reference_with_space();
	sha256();
	puts("c_api_test: ok");
	return 0;
}
