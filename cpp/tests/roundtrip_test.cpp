// Tests libtcsxtce-parse's XTCE tree from C++: every sample reads, writes
// and reads again to the same tree; errors give where they are; a tree
// built in the program's own memory writes; and typed callbacks, given as
// lambdas, see each element.
#include <cstring>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>

#include <tcsxtce.h>

namespace {

/* How many checks have failed. */
int failures = 0;

#define CHECK(cond)                                                 \
        do {                                                        \
                if (!(cond)) {                                      \
                        std::cerr << __FILE__ << ":" << __LINE__    \
                                  << ": check failed: " #cond "\n"; \
                        ++failures;                                 \
                }                                                   \
        } while (0)

/** Reads a whole file.
 *
 * @param path  The file's name.
 * @return      Its contents. */
std::string slurp(const char* path) {
        std::ifstream in(path, std::ios::binary);
        std::ostringstream s;
        s << in.rdbuf();
        return s.str();
}

/** Says whether two trees hold the same document.
 *
 * @param a  One tree.
 * @param b  The other.
 * @return   Whether they do. */
bool same(const xtce_space_system_type& a, const xtce_space_system_type& b) {
        xtce_parse_error err;
        return xtce_tree_equal(&a, &b, &err) == 1;
}

/** Checks that a sample reads, and that writing it, reading that and
 * writing it again gives the same tree and the same XML.
 *
 * @param path  The sample's file name. */
void round_trip(const char* path) {
        try {
                xtce::tree t = xtce::read(slurp(path));
                std::string first = xtce::write(*t);
                xtce::tree again = xtce::read(first);
                CHECK(same(*again, *t));
                CHECK(xtce::write(*again) == first);
        } catch (const xtce::parse_error& e) {
                std::cerr << path << ": " << e.what() << "\n";
                ++failures;
        }
}

/** Checks that reading errors give the line they are on and name what is
 * wrong. */
void errors_have_positions() {
        try {
                xtce::read("<SpaceSystem name='a'>\n<Bogus/></SpaceSystem>");
                CHECK(false);
        } catch (const xtce::parse_error& e) {
                CHECK(e.line() == 2);
                CHECK(std::string(e.what()).find("Bogus") !=
                      std::string::npos);
        }
        try {
                xtce::read("<SpaceSystem/>");
                CHECK(false);
        } catch (const xtce::parse_error& e) {
                CHECK(std::string(e.what()).find("name") != std::string::npos);
        }
        try {
                xtce::read("<SpaceSystem name='a' name='b'/>");
                CHECK(false);
        } catch (const xtce::parse_error& e) {
                CHECK(std::string(e.what()) ==
                      "duplicate attribute \"name\" on <SpaceSystem>");
        }
}

/** Checks that a tree built in the program's own memory writes, and
 * reads back to the same tree. */
void builds_documents() {
        xtce_space_system_type ss;
        std::memset(&ss, 0, sizeof ss);
        char name[] = "Built";
        ss.name = name;
        std::string out = xtce::write(ss);
        CHECK(same(*xtce::read(out), ss));
}

/* What the callbacks of observes() saw. */
struct Seen {
        /* The names of the SpaceSystems seen, in order. */
        std::string systems;
        /* How many Parameter elements were seen. */
        int parameters = 0;
};

/** Checks that typed callbacks, given as lambdas, see each element of
 * their types, children before parents, and can stop reading. */
void observes() {
        const char* xml =
                "<SpaceSystem name='Top'>\n"
                " <TelemetryMetaData><ParameterSet>\n"
                "  <Parameter name='a' parameterTypeRef='t'/>\n"
                "  <Parameter name='b' parameterTypeRef='t'/>\n"
                " </ParameterSet></TelemetryMetaData>\n"
                " <SpaceSystem name='Inner'/>\n"
                "</SpaceSystem>";
        xtce_observer obs{};
        obs.space_system_type = [](void* ctx,
                                   const xtce_space_system_type* v) -> int {
                static_cast<Seen*>(ctx)->systems += std::string(v->name) + ";";
                return 0;
        };
        obs.parameter_type = [](void* ctx, const xtce_parameter_type*) -> int {
                ++static_cast<Seen*>(ctx)->parameters;
                return 0;
        };
        Seen seen;
        xtce::tree t = xtce::read(xml, &obs, &seen);
        CHECK(seen.systems == "Inner;Top;");
        CHECK(seen.parameters == 2);

        obs.parameter_type = [](void*, const xtce_parameter_type* v) -> int {
                return std::strcmp(v->name, "b") == 0 ? 7 : 0;
        };
        xtce_parse_error err;
        CHECK(xtce_observe(xml, std::strlen(xml), &obs, &seen, &err) == 7);
        CHECK(std::string(err.message).find("7") != std::string::npos);
        try {
                xtce::read(xml, &obs, &seen);
                CHECK(false);
        } catch (const xtce::parse_error&) {
        }
}

}  // namespace

/** Runs the tests on the samples named.
 *
 * @param argc  The number of arguments.
 * @param argv  The arguments: the samples' file names.
 * @return      0 if every check passes, 1 if any fails, 2 for a bad
 *              command line. */
int main(int argc, char** argv) {
        if (argc < 2) {
                std::cerr << "usage: roundtrip_test SAMPLE...\n";
                return 2;
        }
        for (int i = 1; i < argc; ++i) round_trip(argv[i]);
        errors_have_positions();
        builds_documents();
        observes();
        if (failures) {
                std::cerr << failures << " failure(s)\n";
                return 1;
        }
        std::cout << "roundtrip_test: " << (argc - 1) << " samples ok\n";
        return 0;
}
