// Tests the current value table from C++23, through tcsxtce.h's
// tcsxtce::Cvt, on tests/mission/cvt.xtce: each call that can fail gives
// a std::expected, whose error describes itself naming the mission's
// parameters; decoding and encoding read the table; a save makes the
// table again; and a save of another mission is refused naming both
// digests.  cvt_test.c tests each field of the C interface.
//
// Usage: cvt_wrapper_test MISSION_DIR

#include <array>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>

#include "tcsxtce.h"

namespace {

/** The --resolve-open readings the mission is read with, as cvt.xtce
 * says. */
constexpr const char* READINGS =
	"no-value-yet-decode:false,string-fixed-padding:keep-padding";

/** The checks that failed. */
int failures;

/** Records a check, printing it to standard error if it failed.
 *
 * @param ok    Whether it held.
 * @param what  The checked expression's text.
 * @param line  The line of this file the check is on. */
void check(bool ok, const char* what, int line) {
	if (!ok) {
		std::cerr << "cvt_test.cpp:" << line
			  << ": check failed: " << what << '\n';
		failures++;
	}
}
#define CHECK(x) check(static_cast<bool>(x), #x, __LINE__)

/** Reads a whole file.
 *
 * @param path  Its path.
 * @return      Its text. */
std::string slurp(const std::string& path) {
	std::ifstream f(path, std::ios::binary);
	std::ostringstream s;
	s << f.rdbuf();
	return s.str();
}

/** Gives a parameter's slot.
 *
 * @param m     The mission.
 * @param name  Its name in SpaceSystem Cvt.
 * @return      Its slot. */
xtce_dyn_slot slot(const tcsxtce::Mission& m, const std::string& name) {
	auto h = m.parameter(m.top(), ("/Cvt/" + name).c_str());
	CHECK(h.has_value());
	return h ? *h : xtce_dyn_slot{};
}

/** Gives a container.
 *
 * @param m     The mission.
 * @param name  Its name in SpaceSystem Cvt.
 * @return      The container. */
xtce_dyn_node container(const tcsxtce::Mission& m, const std::string& name) {
	auto n = m.container(m.top(), ("/Cvt/" + name).c_str());
	CHECK(n.has_value());
	return n ? *n : xtce_dyn_node{};
}

/** Unpacks a packet of A, reading the table, and commits it.
 *
 * @param m     The mission.
 * @param t     The table.
 * @param q     Q's value.
 * @param n     N's value.
 * @param time  The time to commit it with. */
void commit_a(const tcsxtce::Mission& m, const tcsxtce::Cvt& t,
	      std::uint8_t q, std::uint8_t n, std::int64_t time) {
	std::array<std::uint8_t, 6> a{q, n, 'a', 'b', 'c', 'd'};
	auto s = tcsxtce::Scratch::make(m);
	CHECK(s.has_value());
	if (!s) return;
	CHECK(tcsxtce::unpack_with(m, container(m, "A"), a, t, *s));
	CHECK(t.commit(*s, time));
}

/** Entries, sets and the refusal of a readOnly parameter.
 *
 * @param m  The mission. */
void entries_and_sets(const tcsxtce::Mission& m) {
	auto t = tcsxtce::Cvt::make(m);
	CHECK(t.has_value());
	if (!t) return;
	auto s = t->entry(slot(m, "S"));
	CHECK(s && s->state == XTCE_DYN_STATE_INITIAL && s->value.i == 5);
	commit_a(m, *t, 7, 1, 100);
	std::array<std::uint8_t, 8> buf{};
	auto e = t->entry(slot(m, "T"), buf);
	CHECK(e && e->value.len == 4);
	CHECK(e && std::memcmp(e->value.bytes, "abcd", 4) == 0);
	auto small = t->entry(slot(m, "T"), std::span(buf).first(2));
	CHECK(!small);
	CHECK(!small && small.error().result().error
		== XTCE_DYN_ERROR_CVT_ENTRY_ROOM);
	auto three = xtce_dyn_int_datum(3);
	auto r = t->set(slot(m, "R"), three, 1, XTCE_DYN_ORIGIN_OPERATOR);
	CHECK(!r);
	CHECK(!r && r.error().message(&m).starts_with("/Cvt/R: "));
	CHECK(t->set(slot(m, "R"), three, 1, XTCE_DYN_ORIGIN_DATA_SOURCE));
	auto got = t->entry(slot(m, "R"));
	CHECK(got && got->value.i == 3
	      && got->origin == XTCE_DYN_ORIGIN_DATA_SOURCE);
}

/** Decoding, encoding and earlier values read the table.
 *
 * @param m  The mission. */
void reading_the_table(const tcsxtce::Mission& m) {
	auto t = tcsxtce::Cvt::make(m);
	auto scratch = tcsxtce::Scratch::make(m);
	auto store = tcsxtce::Store::make(m);
	CHECK(t && scratch && store);
	if (!t || !scratch || !store) return;
	const std::array<std::uint8_t, 1> alone{9};
	const std::array<std::uint8_t, 2> both{9, 4};
	auto b = container(m, "B");
	CHECK(tcsxtce::unpack_with(m, b, alone, *t, *scratch));
	commit_a(m, *t, 1, 1, 10);
	CHECK(!tcsxtce::unpack_with(m, b, alone, *t, *scratch));
	CHECK(tcsxtce::classify_with(m, b, both, *t, *scratch));
	auto measured = tcsxtce::measure_with(m, b, alone, *t, *scratch);
	CHECK(measured && measured->what == XTCE_DYN_MEASURED_NEED);
	CHECK(store->set(m, slot(m, "X"), xtce_dyn_int_datum(9)));
	CHECK(store->set(m, slot(m, "Y"), xtce_dyn_int_datum(4)));
	auto bytes = tcsxtce::pack_with(m, b, *store, *t);
	CHECK(bytes && bytes->size() == 2);
	commit_a(m, *t, 1, 2, 20);
	auto before = t->earlier(slot(m, "N"), 1);
	CHECK(before && before->value.i == 1 && before->time == 10);
	auto far = t->earlier(slot(m, "N"), 2);
	CHECK(!far && far.error().message(&m).starts_with("/Cvt/N: "));
}

/** A save makes the table again; another mission's is refused naming both
 * digests.
 *
 * @param m      The mission.
 * @param other  The mission with one more parameter. */
void saves(const tcsxtce::Mission& m, const tcsxtce::Mission& other) {
	auto t = tcsxtce::Cvt::make(m);
	CHECK(t.has_value());
	if (!t) return;
	commit_a(m, *t, 7, 1, 100);
	std::vector<std::uint8_t> buf(t->save_size());
	auto len = t->save(buf);
	CHECK(len && *len <= buf.size());
	if (!len) return;
	buf.resize(*len);
	auto back = tcsxtce::Cvt::restored(m, buf);
	CHECK(back.has_value());
	using Entry = tcsxtce::Result<xtce_dyn_table_entry>;
	auto q = back ? back->entry(slot(m, "Q"))
		      : Entry(xtce_dyn_table_entry{});
	CHECK(q && q->value.i == 7 && q->origin == XTCE_DYN_ORIGIN_RESTORE);
	auto wrong = tcsxtce::Cvt::restored(other, buf);
	CHECK(!wrong);
	if (wrong) return;
	std::string why = wrong.error().message();
	CHECK(why.find("its digest is ") != std::string::npos);
	CHECK(why.find(" and the mission's is ") != std::string::npos);
	std::array<std::uint8_t, 4> tiny{};
	auto refused = t->save(tiny);
	CHECK(!refused && refused.error().result().error
		== XTCE_DYN_ERROR_CVT_TOO_SMALL);
}

/** The rooms and the history depth reach the library: a room for a path
 * that names no parameter is refused, and so is an earlier instance past
 * the depth (cvt.xtce reads the value of N one before the latest).
 *
 * @param docs  The mission's documents. */
void read_options(std::span<const std::string_view> docs) {
	using tcsxtce::DynamicAllocations;
	std::array<xtce_dyn_session_room, 1> rooms{
		xtce_dyn_session_room{"/Cvt/Nope", 4}};
	auto roomed = tcsxtce::Mission::make(
		docs, READINGS, DynamicAllocations::Off, nullptr, {}, nullptr,
		nullptr, rooms);
	CHECK(!roomed && roomed.error().message().find(
		"the rooms argument names /Cvt/Nope") != std::string::npos);
	auto shallow = tcsxtce::Mission::make(
		docs, READINGS, DynamicAllocations::Off, nullptr, {}, nullptr,
		nullptr, {}, 0);
	CHECK(!shallow && shallow.error().message().find("history_depth")
		!= std::string::npos);
	auto deep = tcsxtce::Mission::make(
		docs, READINGS, DynamicAllocations::Off, nullptr, {}, nullptr,
		nullptr, {}, 1);
	CHECK(deep.has_value());
}

}  // namespace

/** Runs every test.
 *
 * @param argc  The number of arguments.
 * @param argv  The program's name and the mission's directory.
 * @return      0 if every check held, 1 otherwise. */
int main(int argc, char** argv) {
	if (argc != 2) {
		std::cerr << "usage: cvt_wrapper_test MISSION_DIR\n";
		return 2;
	}
	std::string text = slurp(std::string(argv[1]) + "/cvt.xtce");
	std::array<std::string_view, 1> docs{text};
	auto m = tcsxtce::Mission::make(docs, READINGS);
	if (!m) {
		std::cerr << "cvt.xtce: " << m.error().message() << '\n';
		return 1;
	}
	// The same mission with one more parameter, whose digest differs.
	std::string more = text;
	more.replace(more.find("<Parameter name=\"Y\""), 0,
		     "<Parameter name=\"Z\" parameterTypeRef=\"U8\"/>");
	std::array<std::string_view, 1> other_docs{more};
	auto other =
		tcsxtce::Mission::make(other_docs, READINGS);
	if (!other) {
		std::cerr << "cvt.xtce with Z: " << other.error().message()
			  << '\n';
		return 1;
	}
	entries_and_sets(*m);
	reading_the_table(*m);
	saves(*m, *other);
	read_options(docs);
	if (failures != 0) {
		std::cerr << "cvt_wrapper_test: " << failures
			  << " checks failed\n";
		return 1;
	}
	std::cout << "cvt_wrapper_test: all checks passed\n";
	return 0;
}
