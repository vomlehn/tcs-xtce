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
        auto t = tcsxtce::Tree::read(slurp(path));
        auto first = t.and_then([](const tcsxtce::Tree& t) {
                return tcsxtce::write(*t);
        });
        auto again = first.and_then([](const std::string& xml) {
                return tcsxtce::Tree::read(xml);
        });
        if (!again) {
                std::cerr << path << ": " << again.error().message() << "\n";
                ++failures;
                return;
        }
        CHECK(same(**again, **t));
        CHECK(tcsxtce::write(**again) == *first);
}

/** Checks that reading errors give the line they are on and name what is
 * wrong. */
void errors_have_positions() {
        auto bogus = tcsxtce::Tree::read(
                "<SpaceSystem name='a'>\n<Bogus/></SpaceSystem>");
        CHECK(!bogus);
        if (!bogus) {
                CHECK(bogus.error().line() == 2);
                CHECK(bogus.error().status() == XTCE_DYN_STATUS_READ);
                CHECK(bogus.error().message().find("Bogus") !=
                      std::string::npos);
        }
        auto unnamed = tcsxtce::Tree::read("<SpaceSystem/>");
        CHECK(!unnamed);
        if (!unnamed)
                CHECK(unnamed.error().message().find("name") !=
                      std::string::npos);
        auto twice = tcsxtce::Tree::read("<SpaceSystem name='a' name='b'/>");
        CHECK(!twice);
        if (!twice)
                CHECK(twice.error().message() ==
                      "duplicate attribute \"name\" on <SpaceSystem>");
}

/** Checks that a tree built in the program's own memory writes, and
 * reads back to the same tree. */
void builds_documents() {
        xtce_space_system_type ss;
        std::memset(&ss, 0, sizeof ss);
        char name[] = "Built";
        ss.name = name;
        auto out = tcsxtce::write(ss);
        CHECK(out.has_value());
        auto back = out.and_then([](const std::string& xml) {
                return tcsxtce::Tree::read(xml);
        });
        CHECK(back && same(**back, ss));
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
        CHECK(tcsxtce::Tree::read(xml, &obs, &seen).has_value());
        CHECK(seen.systems == "Inner;Top;");
        CHECK(seen.parameters == 2);

        obs.parameter_type = [](void*, const xtce_parameter_type* v) -> int {
                return std::strcmp(v->name, "b") == 0 ? 7 : 0;
        };
        xtce_parse_error err;
        CHECK(xtce_observe(xml, std::strlen(xml), &obs, &seen, &err) == 7);
        CHECK(std::string(err.message).find("7") != std::string::npos);
        CHECK(!tcsxtce::Tree::read(xml, &obs, &seen));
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
