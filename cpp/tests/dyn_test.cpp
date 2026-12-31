// Tests the run-time codec from C++23, through tcsxtce.h's C++, on the demo
// mission: the demo's custom algorithms supplied as lambdas, one keeping a
// count through its context, every vector unpacking and packing again to
// the bytes the generated codecs give, failures given as std::expected
// errors that describe themselves, objects freed by RAII, and a stream
// giving frames to a lambda after its mission is freed.
//
// Usage: dyn_test_cxx MISSION_DIR

#include <algorithm>
#include <array>
#include <cmath>
#include <cctype>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <optional>
#include <span>
#include <sstream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "tcsxtce.h"

namespace {

/** The checks that failed. */
int failures;

/** Records a check.
 *
 * @param ok    Whether it held.
 * @param what  What it checked. */
void check(bool ok, const std::string& what) {
	if (!ok) {
		std::cerr << "FAIL: " << what << '\n';
		failures++;
	}
}

/** Records a check that a call succeeded, with its message if not.
 *
 * @param r     What the call gave.
 * @param what  What it checked.
 * @param m     The mission it was given, to name what the error is
 *              about, or nullptr.
 * @return      Whether it succeeded. */
template <class T>
bool expect(const tcsxtce::Result<T>& r, const std::string& what,
	    const tcsxtce::Mission* m = nullptr) {
	if (r) return true;
	std::cerr << "FAIL: " << what << ": " << r.error().message(m)
		  << '\n';
	failures++;
	return false;
}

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

/** Reads the --resolve-open readings a mission is read with, as the
 * Makefile reads them: from a file of one reading a line, or from every
 * *.txt file of a directory, in the order of their names (the demo's,
 * one file an issue); lines starting with # and empty lines left out,
 * the rest joined with commas.
 *
 * @param dir   The directory of the demo mission's files.
 * @param name  The file or directory there, such as demo-resolve-open.
 * @return      The readings. */
std::string readings_of(const std::string& dir, const std::string& name) {
	std::filesystem::path path = std::filesystem::path(dir) / name;
	std::vector<std::filesystem::path> files;
	if (std::filesystem::is_directory(path)) {
		for (const auto& e : std::filesystem::directory_iterator(path))
			if (e.path().extension() == ".txt")
				files.push_back(e.path());
		std::sort(files.begin(), files.end());
	} else {
		files.push_back(path);
	}
	std::string line, out;
	for (const auto& f : files) {
		std::istringstream in(slurp(f.string()));
		while (std::getline(in, line)) {
			if (line.empty() || line[0] == '#') continue;
			if (!out.empty()) out += ',';
			out += line;
		}
	}
	return out;
}

/** Reads hexadecimal.
 *
 * @param h  The digits.
 * @return   The bytes. */
std::vector<std::uint8_t> unhex(const std::string& h) {
	std::vector<std::uint8_t> b;
	for (std::size_t i = 0; i + 1 < h.size(); i += 2)
		b.push_back(
			std::uint8_t(std::stoi(h.substr(i, 2), nullptr, 16)));
	return b;
}

/** Gives seconds as whole milliseconds.
 *
 * @param s   The seconds.
 * @param ms  Where the milliseconds go.
 * @return    Whether they lie in 0 to 2^32 - 1. */
bool to_ms(double s, std::uint32_t& ms) {
	double v = std::floor(s * 1000.0 + 0.5);
	if (!(v >= 0.0 && v < 4294967296.0)) return false;
	ms = std::uint32_t(v);
	return true;
}

/** Gives an input as a number, as the demo's algorithms take them.
 *
 * @param in  The inputs.
 * @param i   The input's place.
 * @return    The number: a Constant's text read as one, a boolean as 0 or
 *            1, and NaN for an absent input or one that is no number. */
double number(const xtce_dyn_inputs* in, std::size_t i) {
	xtce_dyn_input at = xtce_dyn_input_at(i);
	xtce_dyn_datum d;
	std::uint8_t wide[16];
	bool has = false;
	if (xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has).status !=
		    XTCE_DYN_STATUS_OK ||
	    !has)
		return NAN;
	switch (d.kind) {
	case XTCE_DYN_KIND_INT:
	case XTCE_DYN_KIND_ENUM:
		return double(d.i);
	case XTCE_DYN_KIND_FLOAT:
	case XTCE_DYN_KIND_TIME:
		return d.f;
	case XTCE_DYN_KIND_BOOL:
		return d.b ? 1.0 : 0.0;
	case XTCE_DYN_KIND_STR: {
		// Not std::stod: an exception must not leave a function the
		// codec calls.
		std::string t(reinterpret_cast<const char*>(d.bytes), d.len);
		char* end = nullptr;
		double x = std::strtod(t.c_str(), &end);
		// All of the text must be the number: 10O is no number.
		return !t.empty() && *end == 0 &&
				       !std::isspace((unsigned char)t[0])
			       ? x
			       : NAN;
	}
	default:
		return NAN;
	}
}

/** Adds up the integers at a place among the inputs and every place
 * inside it: an array's elements and an aggregate's members.
 *
 * @param in   The inputs.
 * @param at   The place.
 * @param sum  Where the sum is added to.
 * @return     Whether every value there is an integer. */
bool add_ints(const xtce_dyn_inputs* in, const xtce_dyn_input& at,
	      double& sum) {
	xtce_dyn_datum d;
	std::uint8_t wide[16];
	std::size_t n = 0;
	bool has = false;
	xtce_dyn_result r =
		xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has);
	if (r.status == XTCE_DYN_STATUS_OK) {
		if (!has || d.kind != XTCE_DYN_KIND_INT) return false;
		sum += double(d.i);
		return true;
	}
	if (r.error != XTCE_DYN_ERROR_NO_SCALAR ||
	    xtce_dyn_input_len(in, &at, &n, &has).status !=
		    XTCE_DYN_STATUS_OK)
		return false;
	for (std::size_t k = 0; k < n; k++) {
		xtce_dyn_input child;
		if (xtce_dyn_input_child(&at, k, &child).status !=
			    XTCE_DYN_STATUS_OK ||
		    !add_ints(in, child, sum))
			return false;
	}
	return true;
}

/** Gives one of the inputs, by name.
 *
 * @param in    The inputs.
 * @param name  The input's name.
 * @param d     Where its value goes.
 * @return      Whether it is there and has a value. */
bool named(const xtce_dyn_inputs* in, const char* name,
	   xtce_dyn_datum& d) {
	std::uint8_t wide[16];
	std::size_t i = 0;
	bool has = false;
	if (xtce_dyn_inputs_index(in, name, &i, &has).status !=
		    XTCE_DYN_STATUS_OK ||
	    !has)
		return false;
	xtce_dyn_input at = xtce_dyn_input_at(i);
	return xtce_dyn_input_get(in, &at, wide, sizeof wide, &d, &has)
			       .status == XTCE_DYN_STATUS_OK &&
	       has;
}

/** The demo's Total: the sum of its inputs, b as 1000 when it is absent,
 * the answer as the length of its text and the code as its bytes' sum.
 *
 * @param in   The inputs: a, b, items, probe, answer, code and two.
 * @param out  Where the sum goes.
 * @return     Whether every input is as Total expects. */
bool total(const xtce_dyn_inputs* in, double* out) {
	double sum = 0.0;
	xtce_dyn_datum d;
	for (const char* name : {"a", "items", "probe"}) {
		std::size_t i = 0;
		bool has = false;
		if (xtce_dyn_inputs_index(in, name, &i, &has).status !=
			    XTCE_DYN_STATUS_OK ||
		    !has || !add_ints(in, xtce_dyn_input_at(i), sum))
			return false;
	}
	sum += named(in, "b", d) ? double(d.i) : 1000.0;
	if (!named(in, "answer", d) || d.kind != XTCE_DYN_KIND_STR)
		return false;
	sum += double(d.len);
	if (!named(in, "code", d) || d.kind != XTCE_DYN_KIND_BINARY)
		return false;
	for (std::size_t k = 0; k < d.len; k++) sum += d.bytes[k];
	std::size_t two = 0;
	bool has = false;
	xtce_dyn_inputs_index(in, "two", &two, &has);
	sum += number(in, two);
	*out = sum;
	return !std::isnan(sum);
}

/** XORs each byte with a key, giving the codec what it decodes: what
 * each XOR stream decoder of the demo does.
 *
 * @param k  The key.
 * @param b  The bytes.
 * @param n  How many. */
void xor_emit(std::uint8_t k, const std::uint8_t* b, std::size_t n) {
	std::vector<std::uint8_t> out(b, b + n);
	for (auto& x : out) x ^= k;
	xtce_dyn_emit(out.data(), out.size());
}

/** XORs every byte with a key, as much as fits: what each XOR transform
 * of the assigned demo does.
 *
 * @param k    The key.
 * @param b    The bytes.
 * @param n    How many.
 * @param o    Where the bytes it makes go.
 * @param cap  The room there. */
void xor_into(std::uint8_t k, const std::uint8_t* b, std::size_t n,
	std::uint8_t* o, std::size_t cap) {
	for (std::size_t i = 0; i < n && i < cap; i++)
		o[i] = std::uint8_t(b[i] ^ k);
}

/** Supplies the demo mission's custom algorithms, as lambdas.
 *
 * @param m      The mission.
 * @param calls  Counts the calls of Unmask, given to it as its context. */
void set_algorithms(tcsxtce::Mission& m, int& calls) {
	auto none = m.set_criterion(
		"/Demo/Nothing",
		[](void*, const xtce_dyn_inputs*, bool* out) {
			*out = true;
			return true;
		});
	check(!none && none.error().message().find("/Demo/Nothing") !=
				std::string::npos,
	      "an algorithm the mission lacks, named in its message");
	expect(m.set_criterion(
		      "IsEven",
		      [](void*, const xtce_dyn_inputs* in, bool* out) {
			      *out = std::fmod(number(in, 0), 2.0) == 0.0;
			      return true;
		      },
		      nullptr, nullptr),
	      "IsEven", &m);
	expect(m.set_outputs(
		      "MinMax",
		      [](void*, const xtce_dyn_inputs* in, double* o,
			 std::size_t) {
			      std::size_t n = xtce_dyn_inputs_len(in);
			      o[0] = HUGE_VAL;
			      o[1] = -HUGE_VAL;
			      for (std::size_t i = 0; i < n; i++) {
				      o[0] = std::min(o[0], number(in, i));
				      o[1] = std::max(o[1], number(in, i));
			      }
			      return true;
		      },
		      nullptr, nullptr),
	      "MinMax", &m);
	expect(m.set_outputs(
		      "Total",
		      [](void*, const xtce_dyn_inputs* in, double* o,
			 std::size_t) { return total(in, o); },
		      nullptr, nullptr),
	      "Total", &m);
	expect(m.set_alarm(
		      "Bands",
		      [](void*, const xtce_dyn_inputs* in,
			 std::uint8_t* out) {
			      *out = std::uint8_t(number(in, 0) / 50.0);
			      return true;
		      },
		      nullptr, nullptr),
	      "Bands", &m);
	expect(m.set_checksum(
		      "Twice",
		      [](void*, const std::uint8_t* d, std::size_t,
			 std::size_t s, std::size_t e, std::uint64_t* out) {
			      std::uint64_t t = 0;
			      for (std::size_t i = s / 8; i < e / 8; i++)
				      t += d[i];
			      *out = 2 * t;
			      return true;
		      },
		      nullptr, nullptr),
	      "Twice", &m);
	expect(m.set_binary_to(
		      "Expand",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* made) {
			      *made = 2 * n;
			      if (2 * n <= cap)
				      for (std::size_t i = 0; i < n; i++)
					      o[2 * i] = o[2 * i + 1] = b[i];
			      return true;
		      },
		      nullptr, nullptr),
	      "Expand", &m);
	expect(m.set_binary_from(
		      "Shrink",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* took,
			 std::size_t* made) {
			      if (n % 2 != 0) return false;
			      for (std::size_t i = 0; i < n; i += 2)
				      if (b[i] != b[i + 1]) return false;
			      *took = n;
			      *made = n / 2;
			      if (n / 2 <= cap)
				      for (std::size_t i = 0; i < n / 2; i++)
					      o[i] = b[2 * i];
			      return true;
		      },
		      nullptr, nullptr),
	      "Shrink", &m);
	expect(m.set_binary_to(
		      "Mask",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* made) {
			      for (std::size_t i = 0; i < n && i < cap; i++)
				      o[i] = b[i] ^ 0x5A;
			      *made = n;
			      return true;
		      },
		      nullptr, nullptr),
	      "Mask", &m);
	expect(m.set_binary_from(
		      "Unmask",
		      [](void* ctx, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* took,
			 std::size_t* made) {
			      (*static_cast<int*>(ctx))++;
			      for (std::size_t i = 0; i < n && i < cap; i++)
				      o[i] = b[i] ^ 0x5A;
			      *took = n;
			      *made = n;
			      return true;
		      },
		      &calls, nullptr),
	      "Unmask", &m);
	expect(m.set_binary_to(
		      "Stuff",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* made) {
			      if (n > 255) return false;
			      *made = n + 1;
			      if (n + 1 <= cap) {
				      o[0] = std::uint8_t(n);
				      std::memcpy(o + 1, b, n);
			      }
			      return true;
		      },
		      nullptr, nullptr),
	      "Stuff", &m);
	expect(m.set_binary_from(
		      "Unstuff",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::uint8_t* o, std::size_t cap, std::size_t* took,
			 std::size_t* made) {
			      if (n == 0 || n <= b[0]) return false;
			      std::size_t k = b[0];
			      *took = k + 1;
			      *made = k;
			      if (k <= cap) std::memcpy(o, b + 1, k);
			      return true;
		      },
		      nullptr, nullptr),
	      "Unstuff", &m);
	expect(m.set_time_from(
		      "MsFrom",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::size_t* took, double* s) {
			      if (n < 4) return false;
			      *took = 4;
			      *s = double(std::uint32_t(b[0]) << 24 |
					  std::uint32_t(b[1]) << 16 |
					  std::uint32_t(b[2]) << 8 | b[3]) /
				   1000.0;
			      return true;
		      },
		      nullptr, nullptr),
	      "MsFrom", &m);
	expect(m.set_time_to(
		      "MsTo",
		      [](void*, double s, std::uint8_t* o, std::size_t cap,
			 std::size_t* made) {
			      std::uint32_t v;
			      if (!to_ms(s, v)) return false;
			      *made = 4;
			      if (cap >= 4)
				      for (int i = 0; i < 4; i++)
					      o[i] = std::uint8_t(
						      v >> (24 - 8 * i));
			      return true;
		      },
		      nullptr, nullptr),
	      "MsTo", &m);
	expect(m.set_time_from(
		      "VarFrom",
		      [](void*, const std::uint8_t* b, std::size_t n,
			 std::size_t* took, double* s) {
			      std::uint64_t v = 0;
			      for (std::size_t i = 0; i < n && i < 5; i++) {
				      v |= std::uint64_t(b[i] & 0x7F)
					   << (7 * i);
				      if ((b[i] & 0x80) == 0) {
					      *took = i + 1;
					      *s = double(v) / 1000.0;
					      return true;
				      }
			      }
			      return false;
		      },
		      nullptr, nullptr),
	      "VarFrom", &m);
	expect(m.set_time_to(
		      "VarTo",
		      [](void*, double s, std::uint8_t* o, std::size_t cap,
			 std::size_t* made) {
			      std::uint32_t v;
			      std::uint8_t buf[5];
			      std::size_t n = 0;
			      if (!to_ms(s, v)) return false;
			      for (; v >= 0x80; v >>= 7)
				      buf[n++] =
					      std::uint8_t((v & 0x7F) | 0x80);
			      buf[n++] = std::uint8_t(v);
			      *made = n;
			      if (n <= cap) std::memcpy(o, buf, n);
			      return true;
		      },
		      nullptr, nullptr),
	      "VarTo", &m);
	expect(m.set_stream_decode(
		      "Descramble",
		      [](void*, const std::uint8_t* b, std::size_t n) {
			      xor_emit(0x55, b, n);
			      return true;
		      },
		      nullptr, nullptr),
	      "Descramble", &m);
	expect(m.set_bit_invert(
		      "Invert",
		      [](void*, std::uint8_t b, std::uint8_t* out) {
			      *out = std::uint8_t(b ^ 1);
			      return true;
		      },
		      nullptr, nullptr),
	      "Invert", &m);
	// Unveil and Turn have Constants: the mask and ones.
	expect(m.set_stream_decode(
		      "Unveil",
		      [](void*, const xtce_dyn_inputs* in,
			 const std::uint8_t* b, std::size_t n) {
			      xor_emit(std::uint8_t(number(in, 0)), b, n);
			      return true;
		      },
		      nullptr, nullptr),
	      "Unveil", &m);
	expect(m.set_bit_invert(
		      "Turn",
		      [](void*, const xtce_dyn_inputs* in, std::uint8_t b,
			 std::uint8_t* out) {
			      auto ones = std::uint8_t(number(in, 0));
			      *out = std::uint8_t(b ^ ones);
			      return true;
		      },
		      nullptr, nullptr),
	      "Turn", &m);
}

/** Checks that stream algorithms with Constants are given them: Veiled's
 * bytes, XORed with Unveil's mask 0x0F, are C3 A5 96 5A 01 02 03 04.
 *
 * @param m  The demo mission, its algorithms set. */
void run_constants(const tcsxtce::Mission& m) {
	static const std::uint8_t veiled[] = {0xcc, 0xaa, 0x99, 0x55,
					      0x0e, 0x0d, 0x0c, 0x0b};
	static const std::vector<std::uint8_t> clear = {
		0xc3, 0xa5, 0x96, 0x5a, 0x01, 0x02, 0x03, 0x04};
	auto d = tcsxtce::Deframer::make(m, "/Demo/Veiled");
	if (!expect(d, "Veiled", &m)) return;
	std::vector<std::uint8_t> got;
	expect(d->push(veiled,
		       [&](std::span<const std::uint8_t> f) {
			       got.insert(got.end(), f.begin(), f.end());
		       }),
	       "Veiled's push", &m);
	check(got == clear, "Veiled's bytes unveiled with the mask");
}

/** Checks that an InvertAlgorithm that can't answer stops its stream:
 * the push gives the error, naming the stream and the algorithm, and
 * then sets the demo's own Turn back.
 *
 * @param m  The demo mission, its algorithms set and no stream made. */
void run_invert_failure(tcsxtce::Mission& m) {
	static const std::uint8_t unveiled[] = {
		0x33, 0x55, 0x66, 0xaa, 0x24, 0xba, 0xa8, 0xcf,
		0x33, 0x55, 0x66, 0xaa, 0xe0, 0xf0, 0x5f, 0x3f,
		0x33, 0x55, 0x66, 0xaa, 0xac, 0x13, 0x36, 0x0f,
		0x33, 0x55, 0x66, 0xaa, 0x43, 0x25, 0x50, 0x71,
		0x33, 0x55, 0x66, 0xaa, 0xb8, 0xe5, 0x6b, 0xc5,
		0x33, 0x55, 0x66, 0xaa, 0xd9, 0x02, 0x64, 0x96};
	auto fails = [](void*, const xtce_dyn_inputs*, std::uint8_t,
			std::uint8_t*) { return false; };
	expect(m.set_bit_invert("Turn", +fails, nullptr, nullptr),
	       "Turn failing", &m);
	{
		auto d = tcsxtce::Deframer::make(m, "/Demo/Unveiled");
		if (!expect(d, "Unveiled", &m)) return;
		auto r = d->push(unveiled,
				 [](std::span<const std::uint8_t>) {});
		check(!r && r.error().error() == XTCE_DYN_ERROR_INVERT
		      && r.error().result().packet == XTCE_PK_INVERT_FAILED
		      && r.error().message().find("/Demo/Unveiled")
				 != std::string::npos
		      && r.error().message().find("InvertAlgorithm Turn")
				 != std::string::npos,
		      "Turn's failure stops Unveiled");
	}
	expect(m.set_bit_invert(
		      "Turn",
		      [](void*, const xtce_dyn_inputs* in, std::uint8_t b,
			 std::uint8_t* out) {
			      auto ones = std::uint8_t(number(in, 0));
			      *out = std::uint8_t(b ^ ones);
			      return true;
		      },
		      nullptr, nullptr),
	       "Turn", &m);
}

/** Checks that a raw value outside its type's ValidRange, 0 to 100, is
 * refused by default; taken and packed as it is once the store skips the
 * check, and refused when packed once it is made again; and that a raw
 * value its 8-bit encoding doesn't hold is refused either way. */
void run_raw_range() {
	std::array<std::string_view, 1> docs{
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><TelemetryMetaData><ParameterTypeSet>"
		"<IntegerParameterType name=\"I\" signed=\"true\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"<ValidRange minInclusive=\"0\" maxInclusive=\"100\"/>"
		"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"X\" parameterTypeRef=\"I\"/>"
		"</ParameterSet><ContainerSet><SequenceContainer name=\"P\">"
		"<EntryList><ParameterRefEntry parameterRef=\"X\"/>"
		"</EntryList></SequenceContainer></ContainerSet>"
		"</TelemetryMetaData></SpaceSystem>"};
	auto m = tcsxtce::Mission::make(docs, "valid-range:runtime-error");
	if (!expect(m, "a ranged type")) return;
	auto x = m->parameter(m->top(), "/Sat/X");
	auto p = m->container(m->top(), "/Sat/P");
	auto store = tcsxtce::Store::make(*m);
	if (!expect(x, "/Sat/X", &*m) || !expect(p, "/Sat/P", &*m) ||
	    !expect(store, "a store"))
		return;
	check(!store->skips_raw_range_check(), "the check is made by default");
	auto out_of = store->set_raw(*m, *x, xtce_dyn_int_datum(101));
	check(!out_of && out_of.error().error() ==
				 XTCE_DYN_ERROR_SET_OUT_OF_RANGE,
	      "raw 101 is outside the range");
	expect(store->set_raw(*m, *x, xtce_dyn_int_datum(100)), "raw 100",
	       &*m);
	store->skip_raw_range_check(true);
	check(store->skips_raw_range_check(), "the check skipped");
	expect(store->set_raw(*m, *x, xtce_dyn_int_datum(127)), "raw 127",
	       &*m);
	auto out = tcsxtce::pack(*m, *p, *store);
	check(out && out->size() == 1 && (*out)[0] == 127,
	      "raw 127 packed as it is");
	store->skip_raw_range_check(false);
	auto refused = tcsxtce::pack(*m, *p, *store);
	check(!refused && refused.error().error() == XTCE_DYN_ERROR_PACKET &&
		      refused.error().result().packet == XTCE_PK_OUT_OF_RANGE,
	      "raw 127 refused when packed with the check made");
	for (bool skip : {false, true}) {
		store->skip_raw_range_check(skip);
		auto big = store->set_raw(*m, *x, xtce_dyn_int_datum(256));
		check(!big && big.error().error() == XTCE_DYN_ERROR_SET_RANGE,
		      "raw 256 is more than the encoding holds");
	}
}

/** Checks set_alarms and a ParameterToSet's check_alarm under
 * --resolve-open command-alarm-check:on-set (undefined 153): Lvl, of a
 * CommandMetaData's parameter type with a warning outside 0 to 10, is
 * set by Cmd's ParameterToSet and packed by Cmd, so its alarm is checked
 * when it is set: set to 11, it is at warning. */
void run_command_alarm_check() {
	std::array<std::string_view, 1> docs{
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Sat\"><CommandMetaData><ParameterTypeSet>\n"
		"<IntegerParameterType name=\"Level\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/><DefaultAlarm>"
		"<StaticAlarmRanges rangeForm=\"outside\">"
		"<WarningRange minInclusive=\"0\" maxInclusive=\"10\"/>"
		"</StaticAlarmRanges></DefaultAlarm></IntegerParameterType>\n"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"Lvl\" parameterTypeRef=\"Level\"/>"
		"</ParameterSet><ArgumentTypeSet>"
		"<IntegerArgumentType name=\"A8\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerArgumentType>"
		"</ArgumentTypeSet><MetaCommandSet>\n"
		"<MetaCommand name=\"Cmd\"><ArgumentList>"
		"<Argument name=\"Op\" argumentTypeRef=\"A8\""
		" initialValue=\"0\"/>"
		"</ArgumentList>"
		"<CommandContainer name=\"CmdC\"><EntryList>"
		"<ArgumentRefEntry argumentRef=\"Op\"/>"
		"<ParameterRefEntry parameterRef=\"Lvl\"/>"
		"</EntryList></CommandContainer><ParameterToSetList>"
		"<ParameterToSet parameterRef=\"Lvl\"><NewValue>5</NewValue>"
		"</ParameterToSet></ParameterToSetList></MetaCommand>\n"
		"</MetaCommandSet></CommandMetaData></SpaceSystem>\n"};
	auto m = tcsxtce::Mission::make(docs, "command-alarm-check:on-set");
	if (!expect(m, "the command-alarm-check mission")) return;
	auto top = m->top();
	auto cmd = m->meta_command(top, "/Sat/Cmd");
	if (!expect(cmd, "Cmd", &*m)) return;
	auto op = m->argument(*cmd, "Op");
	auto lvl = m->parameter(top, "/Sat/Lvl");
	auto store = tcsxtce::Store::make(*m);
	if (!expect(op, "Op", &*m) || !expect(lvl, "Lvl", &*m) ||
	    !expect(store, "a store", &*m))
		return;
	auto s = m->parameters_to_set(*cmd);
	check(s && s->size() == 1 && (*s)[0].check_alarm,
	      "on-set checks Lvl's alarm when it is set");
	expect(store->set(*m, *op, xtce_dyn_int_datum(1)), "set Op", &*m);
	expect(store->set(*m, *lvl, xtce_dyn_int_datum(11)), "set Lvl", &*m);
	int level = 99;
	expect(tcsxtce::set_alarms(*m, *cmd, *store,
				   [&](std::string_view name,
				       std::span<const unsigned>, int l) {
					   if (name == "Lvl") level = l;
				   }),
	       "the alarms of values set", &*m);
	check(level == XTCE_PK_WARNING, "Lvl set to 11 is at warning");
}

/** Checks Mission::format, which shows a value as its type's
 * NumberFormat asks (incomplete 11): Volts, a float with no fraction
 * digits, read with --resolve-open number-format-rounding:half-even, so
 * 2.5 is 2; Wide, an integer with 100 digits at least, more than format
 * first makes room for; and Plain, with no ToString. */
void run_format() {
	std::array<std::string_view, 1> docs{
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"Nf\"><TelemetryMetaData><ParameterTypeSet>\n"
		"<FloatParameterType name=\"Volts\" sizeInBits=\"64\">"
		"<FloatDataEncoding sizeInBits=\"64\"/><ToString>"
		"<NumberFormat maximumFractionDigits=\"0\"/></ToString>"
		"</FloatParameterType>\n"
		"<IntegerParameterType name=\"Wide\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"16\"/><ToString>"
		"<NumberFormat minimumIntegerDigits=\"100\"/></ToString>"
		"</IntegerParameterType>\n"
		"<IntegerParameterType name=\"Plain\" signed=\"false\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"V\" parameterTypeRef=\"Volts\"/>"
		"<Parameter name=\"W\" parameterTypeRef=\"Wide\"/>"
		"<Parameter name=\"P\" parameterTypeRef=\"Plain\"/>"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>\n"};
	auto m = tcsxtce::Mission::make(docs,
					"number-format-rounding:half-even");
	if (!expect(m, "the NumberFormat mission")) return;
	auto top = m->top();
	auto volts = m->parameter_type(top, "/Nf/Volts");
	auto wide = m->parameter_type(top, "/Nf/Wide");
	auto plain = m->parameter_type(top, "/Nf/Plain");
	if (!expect(volts, "Volts", &*m) || !expect(wide, "Wide", &*m) ||
	    !expect(plain, "Plain", &*m))
		return;
	xtce_dyn_datum v{};
	v.kind = XTCE_DYN_KIND_FLOAT;
	v.f = 2.5;
	auto two = m->format(*volts, v);
	check(two && *two == "2", "2.5 is shown as 2");
	v.kind = XTCE_DYN_KIND_INT;
	v.i = 7;
	auto seven = m->format(*wide, v);
	check(seven && *seven == std::string(99, '0') + "7",
	      "7 is shown with 100 digits");
	auto none = m->format(*plain, v);
	check(!none && none.error().error() == XTCE_DYN_ERROR_NO_FORMAT,
	      "Plain has no format");
}

/** Checks Mission::units, which gives the Units of a slot's type: Plain's
 * one with the schema's defaults (power 1, factor "1", form calibrated,
 * no description); Given's with all its attributes kept; Accel's two in
 * order, an empty description told from none; Derived's inherited from
 * its base type; and None's, none. */
void run_units() {
	std::array<std::string_view, 1> docs{
		"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
		" name=\"U\"><TelemetryMetaData><ParameterTypeSet>\n"
		"<IntegerParameterType name=\"Plain\">"
		"<UnitSet><Unit>m</Unit></UnitSet>"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"<FloatParameterType name=\"Given\"><UnitSet>"
		"<Unit power=\"-2\" factor=\"1E3\" description=\"per area\""
		" form=\"raw\">m</Unit></UnitSet>"
		"<FloatDataEncoding sizeInBits=\"32\"/></FloatParameterType>\n"
		"<FloatParameterType name=\"Accel\"><UnitSet>"
		"<Unit>m</Unit><Unit form=\"uncalibrated\" description=\"\">"
		"s</Unit></UnitSet>"
		"<FloatDataEncoding sizeInBits=\"32\"/></FloatParameterType>\n"
		"<IntegerParameterType name=\"Derived\" baseType=\"Plain\"/>\n"
		"<IntegerParameterType name=\"None\">"
		"<IntegerDataEncoding sizeInBits=\"8\"/>"
		"</IntegerParameterType>\n"
		"</ParameterTypeSet><ParameterSet>"
		"<Parameter name=\"PlainP\" parameterTypeRef=\"Plain\"/>"
		"<Parameter name=\"GivenP\" parameterTypeRef=\"Given\"/>"
		"<Parameter name=\"AccelP\" parameterTypeRef=\"Accel\"/>"
		"<Parameter name=\"DerivedP\" parameterTypeRef=\"Derived\"/>"
		"<Parameter name=\"NoneP\" parameterTypeRef=\"None\"/>"
		"</ParameterSet></TelemetryMetaData></SpaceSystem>\n"};
	auto m = tcsxtce::Mission::make(docs);
	if (!expect(m, "the units mission")) return;
	auto top = m->top();
	auto plain = m->parameter(top, "/U/PlainP");
	auto given = m->parameter(top, "/U/GivenP");
	auto accel = m->parameter(top, "/U/AccelP");
	auto derived = m->parameter(top, "/U/DerivedP");
	auto none = m->parameter(top, "/U/NoneP");
	if (!expect(plain, "PlainP", &*m) || !expect(given, "GivenP", &*m) ||
	    !expect(accel, "AccelP", &*m) ||
	    !expect(derived, "DerivedP", &*m) || !expect(none, "NoneP", &*m))
		return;
	auto p = m->units(*plain);
	check(p && p->size() == 1 && (*p)[0].text == "m"
		      && (*p)[0].power == 1.0 && (*p)[0].factor == "1"
		      && (*p)[0].form == XTCE_DYN_UNIT_FORM_CALIBRATED
		      && !(*p)[0].description,
	      "Plain's Unit has the schema's defaults");
	auto g = m->units(*given);
	check(g && g->size() == 1 && (*g)[0].power == -2.0
		      && (*g)[0].factor == "1E3"
		      && (*g)[0].form == XTCE_DYN_UNIT_FORM_RAW
		      && (*g)[0].description == "per area",
	      "Given's Unit keeps its attributes");
	auto a = m->units(*accel);
	check(a && a->size() == 2 && (*a)[0].text == "m"
		      && (*a)[1].text == "s"
		      && (*a)[1].form == XTCE_DYN_UNIT_FORM_UNCALIBRATED
		      && (*a)[1].description == "",
	      "Accel's Units keep their order");
	auto d = m->units(*derived);
	check(d && d->size() == 1 && (*d)[0].text == "m",
	      "Derived inherits its base type's Unit");
	auto n = m->units(*none);
	check(n && n->empty(), "None has no Units");
	auto past = m->unit_at(*plain, 1);
	check(!past && past.error().error() == XTCE_DYN_ERROR_NO_UNIT,
	      "a place past the last Unit is refused");
}

/* A mission with an item of each kind the metadata covers, for
 * run_metadata. */
const char* const metadata_doc =
	"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\""
	" name=\"M\" systemType=\"assetComponent\">"
	"<AncillaryDataSet><AncillaryData name=\"owner\" href=\"h\">ops"
	"</AncillaryData></AncillaryDataSet>"
	"<Header validationStatus=\"Working\" classification=\"Open\"/>"
	"<TelemetryMetaData><ParameterTypeSet>\n"
	"<IntegerParameterType name=\"Plain\">"
	"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>\n"
	"<StringParameterType name=\"Wide\" characterWidth=\"32\">"
	"<StringDataEncoding encoding=\"UTF-32BE\"><Variable"
	" maxSizeInBits=\"64\"><TerminationChar>00000000</TerminationChar>"
	"</Variable></StringDataEncoding></StringParameterType>\n"
	"<StringParameterType name=\"Open\">"
	"<StringDataEncoding encoding=\"UTF-8\"><Variable"
	" maxSizeInBits=\"64\"><TerminationChar>00</TerminationChar>"
	"</Variable></StringDataEncoding></StringParameterType>\n"
	"</ParameterTypeSet>\n<ParameterSet>"
	"<Parameter name=\"PlainP\" parameterTypeRef=\"Plain\">"
	"<ParameterProperties persistence=\"false\"/></Parameter>"
	"<Parameter name=\"WideP\" parameterTypeRef=\"Wide\"/>"
	"<Parameter name=\"OpenP\" parameterTypeRef=\"Open\"/>"
	"</ParameterSet>\n<ContainerSet><SequenceContainer name=\"P\">"
	"<EntryList><ParameterRefEntry parameterRef=\"PlainP\"/>"
	"<ParameterRefEntry parameterRef=\"WideP\"/>"
	"<ParameterRefEntry parameterRef=\"OpenP\"/>"
	"</EntryList></SequenceContainer>\n"
	"<SequenceContainer name=\"D\"><AncillaryDataSet>"
	"<AncillaryData name=\"k\">own</AncillaryData></AncillaryDataSet>"
	"<EntryList/><BaseContainer containerRef=\"B\"/></SequenceContainer>"
	"<SequenceContainer name=\"B\" abstract=\"true\">"
	"<AncillaryDataSet><AncillaryData name=\"k\">base</AncillaryData>"
	"</AncillaryDataSet><EntryList/></SequenceContainer>"
	"</ContainerSet>\n"
	"<AlgorithmSet><CustomAlgorithm name=\"A\" thread=\"true\">"
	"<AlgorithmText>z</AlgorithmText></CustomAlgorithm>"
	"</AlgorithmSet></TelemetryMetaData>\n"
	"<CommandMetaData><MetaCommandSet>"
	"<MetaCommand name=\"BaseC\" abstract=\"true\">"
	"<AncillaryDataSet><AncillaryData name=\"k\">base"
	"</AncillaryData></AncillaryDataSet></MetaCommand>"
	"<MetaCommand name=\"C\"><AncillaryDataSet>"
	"<AncillaryData name=\"k\">own</AncillaryData></AncillaryDataSet>"
	"<BaseMetaCommand metaCommandRef=\"BaseC\"/></MetaCommand>"
	"</MetaCommandSet></CommandMetaData></SpaceSystem>\n";

/** Checks the C++ metadata calls: Mission::space_system_info (M's
 * systemType and classification kept, the default assetType),
 * ancillary_data (an href kept, the default mimeType), parameter_properties,
 * algorithm_info (the default language), integer_size,
 * character_width (all of Unicode where the type gives none), and the
 * AncillaryData a derived container and meta-command inherit. */
void run_metadata() {
	{
		std::array<std::string_view, 1> docs{metadata_doc};
		auto m = tcsxtce::Mission::make(docs, "all:tcsxtce-0");
		if (!expect(m, "the metadata mission")) return;
		auto top = m->top();
		auto open = m->parameter(top, "/M/OpenP");
		auto wide = m->parameter(top, "/M/WideP");
		auto plain = m->parameter(top, "/M/PlainP");
		if (!expect(open, "OpenP", &*m)
		    || !expect(wide, "WideP", &*m)
		    || !expect(plain, "PlainP", &*m))
			return;
		auto w = m->character_width(*wide);
		check(w && w->kind == XTCE_DYN_CHARACTER_WIDTH_BITS
			      && w->bits == 32,
		      "a given width is given");
		auto o = m->character_width(*open);
		check(o && o->kind == XTCE_DYN_CHARACTER_WIDTH_UNICODE,
		      "an absent width is all of Unicode");
		auto size = m->integer_size(*plain);
		check(size && *size == 32, "an integer type's size defaults");
		check(!m->integer_size(*wide), "a string has no integer size");

		auto ss = m->space_system(top, "/M");
		if (!expect(ss, "/M", &*m)) return;
		auto info = m->space_system_info(*ss);
		check(info
			      && info->system_type
					 == XTCE_DYN_SYSTEM_TYPE_ASSET_COMPONENT
			      && info->classification == "Open"
			      && info->asset_type == "unknown",
		      "M's information, with the default assetType");
		auto top_info = m->space_system_info(top);
		check(!top_info
			      && top_info.error().error() == XTCE_DYN_ERROR_TOP,
		      "the top says nothing of itself");

		auto item = m->item(top, XTCE_DYN_ITEM_SPACE_SYSTEM, "/M");
		if (!expect(item, "the item /M", &*m)) return;
		auto a = m->ancillary_data(*item);
		check(a && a->size() == 1 && (*a)[0].name == "owner"
			      && (*a)[0].value == "ops"
			      && (*a)[0].mime_type == "text/plain"
			      && (*a)[0].href == "h",
		      "M's AncillaryData, with the default mimeType");

		auto p = m->item(top, XTCE_DYN_ITEM_PARAMETER, "/M/PlainP");
		if (!expect(p, "the item PlainP", &*m)) return;
		auto props = m->parameter_properties(*p);
		check(props && props->present && !props->read_only
			      && !props->persistence && !props->has_data_source,
		      "PlainP's ParameterProperties");

		auto alg = m->item(top, XTCE_DYN_ITEM_ALGORITHM, "/M/A");
		if (!expect(alg, "the item A", &*m)) return;
		auto ai = m->algorithm_info(*alg);
		check(ai && ai->thread == true && ai->text
			      && ai->text->language == "pseudo"
			      && ai->text->text == "z",
		      "A's thread kept, its language the default");
		check(!m->algorithm_info(*p), "a parameter is no algorithm");

		for (auto [kind, path] :
		     {std::pair{XTCE_DYN_ITEM_CONTAINER, "/M/D"},
		      std::pair{XTCE_DYN_ITEM_META_COMMAND, "/M/C"}}) {
			auto d = m->item(top, kind, path);
			if (!expect(d, path, &*m)) return;
			auto da = m->ancillary_data(*d);
			check(da && da->size() == 2 && (*da)[0].value == "own"
				      && (*da)[1].value == "base",
			      "its own AncillaryData, then its base's");
		}
	}
}

/** Checks that transforms and a checksum are given their inputs, in the
 * assigned demo mission read with tests/mission/demo-assigned.options:
 * Keyed's KeyK 0x10 is the key, KeyB 01 02 is 11 12 on the wire, KeyT 6 s
 * is 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the sum of 10
 * 11 12 13 15, 5B, plus the key and the bias 3: 6E.
 *
 * @param dir  The directory of the demo missions' files. */
void run_given(const std::string& dir) {
	std::string resolve, matched;
	std::istringstream opts(slurp(dir + "/demo-assigned.options"));
	for (std::string line; std::getline(opts, line);) {
		auto sp = line.find(' ');
		std::string flag = line.substr(0, sp);
		std::string* to = flag == "--resolve-open" ? &resolve
				  : flag == "--match-implementation" ? &matched
				  : nullptr;
		check(to && sp != std::string::npos, line);
		if (!to || sp == std::string::npos) continue;
		if (!to->empty()) *to += ",";
		*to += line.substr(sp + 1);
	}
	std::string doc = slurp(dir + "/demo-assigned.xtce");
	std::array<std::string_view, 1> docs{doc};
	auto m = tcsxtce::Mission::make(docs, resolve.c_str(),
					tcsxtce::DynamicAllocations::Off,
					matched.c_str());
	if (!expect(m, "demo-assigned")) return;
	auto unkey = [](void*, const xtce_dyn_inputs* in,
			const std::uint8_t* b, std::size_t n,
			std::uint8_t* o, std::size_t cap, std::size_t* took,
			std::size_t* made) {
		*took = *made = n;
		xor_into(std::uint8_t(number(in, 0)), b, n, o, cap);
		return true;
	};
	auto key = [](void*, const xtce_dyn_inputs* in,
		      const std::uint8_t* b, std::size_t n, std::uint8_t* o,
		      std::size_t cap, std::size_t* made) {
		*made = n;
		xor_into(std::uint8_t(number(in, 0)), b, n, o, cap);
		return true;
	};
	expect(m->set_binary_from("Unkey", unkey), "Unkey", &*m);
	expect(m->set_binary_to("Key", key), "Key", &*m);
	expect(m->set_binary_from("Unseal", unkey), "Unseal", &*m);
	expect(m->set_binary_to("Seal", key), "Seal", &*m);
	expect(m->set_time_from(
		       "Unclock",
		       [](void*, const xtce_dyn_inputs* in,
			  const std::uint8_t* b, std::size_t n,
			  std::size_t* took, double* s) {
			       if (n < 1) return false;
			       *took = 1;
			       *s = std::uint8_t(b[0] - number(in, 0)) *
				    number(in, 1);
			       return true;
		       }),
	       "Unclock", &*m);
	expect(m->set_time_to(
		       "Clock",
		       [](void*, const xtce_dyn_inputs* in, double s,
			  std::uint8_t* o, std::size_t cap, std::size_t* made) {
			       *made = 1;
			       if (cap >= 1)
				       o[0] = std::uint8_t(
					       unsigned(s / number(in, 1)) +
					       unsigned(number(in, 0)));
			       return true;
		       }),
	       "Clock", &*m);
	expect(m->set_checksum(
		       "KeySum",
		       [](void*, const xtce_dyn_inputs* in,
			  const std::uint8_t* d, std::size_t len,
			  std::size_t start, std::size_t end,
			  std::uint64_t* out) {
			       auto sum = std::uint64_t(number(in, 0) +
							number(in, 1));
			       for (auto i = start / 8; i < end / 8 && i < len;
				    i++)
				       sum += d[i];
			       *out = sum;
			       return true;
		       }),
	       "KeySum", &*m);
	auto keyed = m->container(m->top(), "/Asg/Keyed");
	auto store = tcsxtce::Store::make(*m);
	if (!expect(keyed, "Keyed", &*m) || !expect(store, "a store")) return;
	static const std::uint8_t blob[] = {1, 2};
	const std::pair<const char*, xtce_dyn_datum> values[] = {
		{"/Asg/KeyK", xtce_dyn_int_datum(0x10)},
		{"/Asg/KeyB", xtce_dyn_bytes_datum(XTCE_DYN_KIND_BINARY, blob,
						   sizeof blob)},
		{"/Asg/KeyT", xtce_dyn_time_datum(6.0)},
		{"/Asg/KeyC", xtce_dyn_int_datum(5)},
	};
	for (const auto& [name, d] : values) {
		auto slot = m->parameter(m->top(), name);
		if (expect(slot, name, &*m))
			expect(store->set(*m, *slot, d), name, &*m);
	}
	static const std::vector<std::uint8_t> want = {0x10, 0x11, 0x12,
						       0x13, 0x15, 0x6e};
	auto out = tcsxtce::pack(*m, *keyed, *store);
	check(out && std::vector<std::uint8_t>(out->begin(), out->end()) ==
			     want,
	      "Keyed packed with its inputs");
	auto scratch = tcsxtce::Scratch::make(*m);
	if (!expect(scratch, "a scratch")) return;
	expect(tcsxtce::unpack(*m, *keyed, want, *scratch), "unpack Keyed",
	       &*m);
	std::vector<std::uint8_t> bad = want;
	bad[5] = 0x6f;
	check(!tcsxtce::unpack(*m, *keyed, bad, *scratch), "KeyS 6F");
}

/** Runs every vector: unpacks it, and packs it again to the bytes the
 * generated codecs give.
 *
 * @param m    The mission.
 * @param dir  The directory of the demo mission's files.
 * @return     How many vectors gave what they should. */
int run_vectors(const tcsxtce::Mission& m, const std::string& dir) {
	xtce_dyn_space top = m.top();
	auto tm = m.container(top, "/Demo/CCSDSPacket");
	auto tc = m.meta_command(top, "/Demo/CCSDSCommand");
	auto hk = m.container(top, "/Demo/Housekeeping");
	auto scratch = tcsxtce::Scratch::make(m);
	if (!expect(tm, "the telemetry root", &m) ||
	    !expect(tc, "the command root", &m) ||
	    !expect(hk, "Housekeeping", &m) || !expect(scratch, "a scratch"))
		return 0;
	std::istringstream vs(slurp(dir + "/vectors.txt"));
	std::istringstream es(slurp(dir + "/vectors.expected"));
	std::string v, e;
	int matched = 0;

	while (std::getline(vs, v) && std::getline(es, e)) {
		std::istringstream w(v.substr(0, v.find('#')));
		std::string kind, h;
		if (!(w >> kind >> h)) continue;
		xtce_dyn_node root = kind == "tm"   ? *tm
				     : kind == "tc" ? *tc
						    : *hk;
		auto data = unhex(h);
		auto bar = e.find(" | ");
		std::string again =
			bar == std::string::npos ? "" : e.substr(bar + 3);
		again = again.substr(0, again.find(' '));
		bool err = e.rfind("error:", 0) == 0;
		auto got = tcsxtce::unpack(m, root, data, *scratch);
		if (!got) {
			check(err, v + ": " + m.message(got.error()));
			matched += err;
			continue;
		}
		// A store of its own, so that nothing an earlier packet
		// set is packed.
		auto store = tcsxtce::Store::make(m);
		if (!expect(store, "a store") ||
		    !expect(store->commit(*scratch), "commit", &m))
			continue;
		auto out = tcsxtce::pack(m, *got, *store);
		bool ok = out ? std::ranges::equal(*out, unhex(again))
			      : again.rfind("error:", 0) == 0;
		check(ok, v);
		matched += ok;
	}
	return matched;
}

/** Checks lookups, types, values in a store and the errors that calls
 * give.
 *
 * @param m  The mission. */
void run_interface(const tcsxtce::Mission& m) {
	xtce_dyn_space top = m.top();
	auto none = m.parameter(top, "/Demo/NoSuch");
	// The result's codes say what wasn't found; the whole message
	// names the path too.
	char said[64];
	check(!none && none.error().status() == XTCE_DYN_STATUS_LOOKUP &&
		      none.error().error() == XTCE_DYN_ERROR_NOT_FOUND &&
		      none.error().describe(said, sizeof said, &m) > 0 &&
		      std::string(said) == "no such parameter" &&
		      none.error().message().find("/Demo/NoSuch") !=
			      std::string::npos,
	      "a missing parameter: " +
		      (none ? std::string() : none.error().message()));
	// A message longer than the room look() first gives is asked for
	// again, whole.
	std::string longer = "/Demo/" + std::string(300, 'x');
	auto far = m.parameter(top, longer.c_str());
	check(!far && far.error().message().find(longer) != std::string::npos,
	      "a long lookup message is whole");
	auto seq = m.parameter(top, "/Demo/SeqCount");
	auto mode_slot = m.parameter(top, "/Demo/Mode");
	if (!expect(seq, "SeqCount", &m) || !expect(mode_slot, "Mode", &m))
		return;
	check(m.path_of(*seq) == "/Demo/SeqCount", "a slot's path");
	check(m.kind(*seq) == "int", "a slot's kind");
	auto mode = m.slot_type(*mode_slot);
	if (!expect(mode, "Mode's type", &m)) return;
	check(m.kind(*mode) == "enum", "a type's kind");
	bool safe = false;
	for (std::size_t i = 0; i < m.label_count(*mode); i++) {
		auto l = m.label(*mode, i);
		safe = safe || (l && l->label == "Safe" && l->value == 0);
	}
	check(safe, "Mode's label Safe is 0");
	check(!m.label(*mode, m.label_count(*mode)), "past the last label");
	check(!m.calibrated(*mode), "Mode isn't calibrated");
	auto seq_type = m.slot_type(*seq);
	check(seq_type && seq_type->index != mode->index,
	      "two types, two handles");

	// A store's values, and the errors setting one gives.
	auto store = tcsxtce::Store::make(m);
	auto scratch = tcsxtce::Scratch::make(m);
	auto root = m.container(top, "/Demo/CCSDSPacket");
	if (!expect(store, "a store") || !expect(scratch, "a scratch") ||
	    !expect(root, "root", &m))
		return;
	auto d = store->get(m, *seq);
	check(d && !*d, "nothing yet");
	auto data = unhex("0864c02a001201a04e2805dc040302013fc00000fffe8050fc");
	auto head = tcsxtce::measure(
		m, *root, std::span(data).first(6), *scratch);
	// PacketLength is an ordinary field, so it doesn't say how many
	// more bytes there are; decoding runs out of them.
	check(head && head->what == XTCE_DYN_MEASURED_NEED &&
		      head->count > 0,
	      "measure a header");
	auto got = tcsxtce::unpack(m, *root, data, *scratch);
	if (!expect(got, "unpack", &m) ||
	    !expect(store->commit(*scratch), "commit", &m))
		return;
	check(m.path_of(*got) == "/Demo/Housekeeping", "Housekeeping");
	d = store->get(m, *seq);
	check(d && *d && (*d)->kind == XTCE_DYN_KIND_INT && (*d)->i == 42,
	      "SeqCount is 42");
	auto raw = store->get_raw(m, *seq);
	check(raw && raw->state == XTCE_DYN_RAW_VALUE &&
		      raw->value.kind == XTCE_DYN_KIND_INT &&
		      raw->value.i == 42,
	      "SeqCount's raw value is 42");
	{
		// Temperature is calibrated: one set has no raw value until a
		// packet holding it is unpacked.
		auto temp = m.parameter(top, "/Demo/Temperature");
		if (!expect(temp, "Temperature", &m)) return;
		expect(store->set(m, *temp, xtce_dyn_float_datum(0.0)),
		       "Temperature 0", &m);
		raw = store->get_raw(m, *temp);
		check(raw && raw->state == XTCE_DYN_RAW_NOT_YET_ENCODED,
		      "a calibrated value set has no raw value yet");
	}
	auto bad = store->set(m, *mode_slot, xtce_dyn_enum_datum(99));
	check(!bad && bad.error().status() == XTCE_DYN_STATUS_SET &&
		      m.message(bad.error()) ==
			      "the value is out of range, has a number of "
			      "characters its type doesn't allow, or doesn't "
			      "match its type's restrictionPattern",
	      "Mode 99 is refused");
	expect(store->set(m, *seq, xtce_dyn_int_datum(7)), "SeqCount 7",
	       &m);
	auto out = tcsxtce::pack(m, *got, *store);
	if (!expect(out, "pack", &m)) return;
	std::vector<std::uint8_t> packed(out->begin(), out->end());
	check(tcsxtce::unpack(m, *root, packed, *scratch) &&
		      store->commit(*scratch) &&
		      (d = store->get(m, *seq)) && *d && (*d)->i == 7,
	      "SeqCount 7 packed");
	auto cut = tcsxtce::unpack(m, *root,
				   std::span(data).first(data.size() - 1),
				   *scratch);
	check(!cut && cut.error().error() == XTCE_DYN_ERROR_PACKET &&
		      cut.error().result().packet == XTCE_PK_TRUNCATED &&
		      m.message(cut.error()).find("packet too short") !=
			      std::string::npos,
	      "a packet cut short");
	{
		// Error::describe writes into a buffer, allocating nothing,
		// cutting the message short to fit.
		char buf[8];
		std::size_t n = none.error().describe(buf, sizeof buf, &m);
		check(n == std::strlen("no such parameter") &&
			      std::string(buf) == "no such",
		      "a message cut short");
	}
	expect(tcsxtce::unpack(m, *root, data, *scratch), "unpack", &m);
	int count = 0;
	expect(tcsxtce::alarms(m, *scratch,
			       [&](std::string_view, std::span<const unsigned>,
				   int) { count++; }),
	       "alarms", &m);
	check(count == 0, "Housekeeping has no alarms of its own");
	{
		// Alarmed with AlOpt 5: AlTemp's ValidityCondition, AlOpt
		// over 6, doesn't hold, so its alarm has no level.
		auto alarmed = unhex(
			"09fec02a0010007fc000000a4f4b000001000000050000");
		expect(tcsxtce::unpack(m, *root, alarmed, *scratch),
		       "unpack Alarmed", &m);
		std::optional<bool> valid = true;
		int level = 99;
		expect(tcsxtce::validity(m, *scratch,
					 [&](std::string_view n,
					     std::optional<bool> v) {
						 if (n == "AlTemp") valid = v;
					 }),
		       "validity", &m);
		int second = 99;
		expect(tcsxtce::alarms(
			       m, *scratch,
			       [&](std::string_view n,
				   std::span<const unsigned> ix, int l) {
				       if (n == "AlTemp") level = l;
				       if (n == "AlSamples[]" &&
					   ix.size() == 1 && ix[0] == 1)
					       second = l;
			       }),
		       "alarms", &m);
		check(valid == false, "AlTemp isn't valid");
		check(level == -1, "AlTemp has no alarm level");
		check(second == XTCE_PK_NORMAL, "AlSamples[1] is normal");
		expect(tcsxtce::unpack(m, *root, data, *scratch), "unpack",
		       &m);
	}
	{
		// Hooked: HkA 100, HkC 3, so MinMax, of them and the Constant
		// ten, gives 3 and 100.
		auto hooked = unhex("0a1cc02a0003640307dc");
		expect(tcsxtce::unpack(m, *root, hooked, *scratch),
		       "unpack Hooked", &m);
		std::optional<double> lo, hi;
		int count = 0;
		expect(tcsxtce::derived(m, *scratch,
					[&](std::string_view n,
					    const xtce_dyn_output& o) {
						count++;
						std::optional<double> v;
						if (o.present) v = o.value;
						if (n == "HkMin") lo = v;
						if (n == "HkMax") hi = v;
					}),
		       "derived", &m);
		check(count == 2 && lo == 3.0 && hi == 100.0,
		      "Hooked's MinMax gives 3 and 100");
		expect(tcsxtce::unpack(m, *root, data, *scratch), "unpack",
		       &m);
	}
	{
		// Typed, whose Total walks an array and an aggregate:
		// 1+5+6+6+3+294+2.
		auto typed = unhex("0ab3c02a000d0105010203123079657300616263");
		expect(tcsxtce::unpack(m, *root, typed, *scratch),
		       "unpack Typed", &m);
		std::optional<double> got;
		auto keep = [&](std::string_view n, const xtce_dyn_output& o) {
			if (n == "TyTotal" && o.present)
				got = o.value;
		};
		expect(tcsxtce::derived(m, *scratch, keep), "derived", &m);
		check(got == 317.0, "Typed's Total gives 317");
		expect(tcsxtce::unpack(m, *root, data, *scratch), "unpack",
		       &m);
	}
	auto mon = tcsxtce::Monitor::make(m);
	check(mon && tcsxtce::monitor_alarms(
			     m, *scratch, *mon, 0.0,
			     [&](std::string_view, std::span<const unsigned>,
				 int) { count++; }),
	      "monitored alarms");

	// Lone values.
	auto probes = m.parameter_type(top, "/Demo/ProbesType");
	if (!expect(probes, "ProbesType", &m)) return;
	check(m.value_count(*probes) == 6, "6 scalars");
	check(m.max_encoded_bytes(*probes) == 3, "3 bytes");
	auto scalar = m.value_type(*probes, 4);
	check(scalar && scalar->path == "[1].Gain0",
	      "the scalars' paths");
	check(!m.value_type(*probes, 6), "past the last scalar");
	auto space = tcsxtce::ValueSpace::make(m, *probes);
	if (!expect(space, "storage", &m)) return;
	std::array<xtce_dyn_datum, 6> vals;
	for (int i = 0; i < 6; i++) vals[i] = xtce_dyn_int_datum(i + 1);
	std::array<std::uint8_t, 8> bytes{};
	auto n = tcsxtce::encode(m, *probes, *space, vals, bytes);
	check(n && *n == 3 && bytes[0] == 0x12 && bytes[2] == 0x56,
	      "the probes encode");
	std::array<xtce_dyn_datum, 6> back;
	auto used = tcsxtce::decode(m, *probes, *space,
				    std::span(bytes).first(3), back);
	check(used && *used == 3 && back[5].i == 6, "the probes decode");
	auto shy = tcsxtce::encode(m, *probes, *space, vals,
				   std::span(bytes).first(2));
	check(!shy && shy.error().error() == XTCE_DYN_ERROR_SET_SHORT &&
		      m.message(shy.error()) == "the value needs 3 bytes",
	      "too little room");
}

/** Says whether two handles are of the same node.
 *
 * @param a  One.
 * @param b  The other.
 * @return   Whether they are. */
bool same_node(xtce_dyn_node a, xtce_dyn_node b) {
	return a.mission == b.mission && a.index == b.index;
}

/** Checks what the C++ interface gives of commanding.xtce's
 * BlockMetaCommand Sat/Sub/Seq, which sends Cmd, Ping by the name
 * Sat/Sub's MetaCommandRef gives it, and Cmd again.
 *
 * @param m    The mission.
 * @param cmd  Sat/Sub/Cmd. */
void check_blocks(const tcsxtce::Mission& m, xtce_dyn_node cmd) {
	auto ping = m.meta_command(m.top(), "/Sat/Ping");
	auto by_ref = m.meta_command(m.top(), "/Sat/Sub/Ping");
	if (!expect(ping, "Ping", &m) ||
	    !expect(by_ref, "Ping by the name a MetaCommandRef gives it", &m))
		return;
	check(same_node(*ping, *by_ref), "a MetaCommandRef names Ping");
	auto seq = m.block(m.top(), "/Sat/Sub/Seq");
	if (!expect(seq, "the block", &m)) return;
	auto path = m.block_path(*seq);
	check(path && *path == "/Sat/Sub/Seq", "the block's path");
	auto steps = m.block_steps(*seq);
	if (!expect(steps, "the block's steps", &m)) return;
	using Values = std::vector<std::pair<std::string, std::string>>;
	check(steps->size() == 3 && same_node((*steps)[0].command, cmd) &&
		      same_node((*steps)[1].command, *ping) &&
		      same_node((*steps)[2].command, cmd) &&
		      (*steps)[0].arguments == Values{{"Op", "5"}} &&
		      (*steps)[1].arguments.empty() &&
		      (*steps)[2].arguments == Values{{"Op", "6"}},
	      "Cmd with Op 5, Ping, Cmd with Op 6");
	auto packed = tcsxtce::pack_block(m, *seq);
	check(packed && *packed == tcsxtce::Packets{{5}, {0}, {6}},
	      "a packet for each step: Op 5, Ping, Op 6");
	xtce_dyn_block other{0, 0};
	auto refused = tcsxtce::pack_block(m, other);
	check(!refused && refused.error().step == SIZE_MAX &&
		      refused.error().error.error() == XTCE_DYN_ERROR_FOREIGN,
	      "packing a block handle of no mission");
	auto foreign = m.block_steps(other);
	auto none = m.block(m.top(), "/Sat/Sub/Cmd");
	check(!m.block_path(other) && foreign && foreign->empty() && !none,
	      "a block handle of no mission, and a meta-command isn't a "
	      "block");
}

/** Checks what the C++ interface gives of commanding.xtce's transmission
 * constraints, Interlock, parameters to set and alarm suspensions: those
 * of Sat/Sub/Cmd, and that a container has none.
 *
 * @param m    The mission.
 * @param cmd  Sat/Sub/Cmd.
 * @param ack  The container Sat/Ack. */
void check_sending(const tcsxtce::Mission& m, xtce_dyn_node cmd,
		   xtce_dyn_node ack) {
	auto c = m.constraints(cmd);
	if (!expect(c, "the constraints", &m)) return;
	check(c->size() == 2, "two constraints");
	if (c->size() == 2) {
		const auto& own = (*c)[0];
		check(own.by == "/Sat/Sub/Cmd" && own.time_out == "PT3S" &&
			      own.time_out_duration &&
			      own.time_out_duration->fixed_seconds == 3 &&
			      own.suspendable &&
			      own.condition.kind == XTCE_DYN_CONDITION_ALL &&
			      own.condition.children.size() == 2 &&
			      own.condition.children[1].value == "2" &&
			      own.arguments.size() == 1 &&
			      own.arguments[0].first == "Op" &&
			      own.arguments[0].second == "7",
		      "its own constraint");
		const auto& base = (*c)[1];
		check(base.by == "/Sat/Base" && !base.time_out &&
			      !base.time_out_duration &&
			      !base.suspendable && base.arguments.empty() &&
			      base.condition.kind ==
				      XTCE_DYN_CONDITION_COMPARE &&
			      base.condition.left.parameter == "/Sat/On",
		      "the base's constraint");
	}
	auto il = m.interlock(cmd);
	check(il && *il && (*il)->scope == "/Sat" &&
		      (*il)->wait_for == XTCE_DYN_VERIFICATION_EXECUTING &&
		      (*il)->percent == 75.0 && (*il)->suspendable,
	      "the Interlock");
	auto s = m.parameters_to_set(cmd);
	if (!expect(s, "the parameters to set", &m)) return;
	check(s->size() == 2, "two parameters to set");
	if (s->size() == 2) {
		const auto& mode = (*s)[0];
		check(mode.parameter.parameter == "/Sat/Mode" &&
			      mode.kind == XTCE_DYN_SET_VALUE &&
			      mode.value == "On" && mode.derivation.empty() &&
			      mode.set_on == XTCE_DYN_VERIFICATION_ACCEPTED &&
			      !mode.failed_when && !mode.check_alarm,
		      "Mode set to On");
		const auto& d = (*s)[1].derivation;
		check((*s)[1].kind == XTCE_DYN_SET_DERIVATION &&
			      d.size() == 7 &&
			      d[0].kind == XTCE_DYN_POSTFIX_THIS &&
			      d[1].parameter.parameter == "/Sat/F" &&
			      d[1].parameter.instance == -1 &&
			      d[2].op == "+" && d[3].argument == "Op" &&
			      d[5].kind == XTCE_DYN_POSTFIX_VALUE &&
			      d[5].value == "2",
		      "T set by a derivation");
	}
	auto a = m.alarm_suspensions(cmd);
	if (!expect(a, "the alarm suspensions", &m)) return;
	check(a->size() == 2 && (*a)[0].parameter.parameter == "/Sat/T" &&
		      (*a)[0].time == "PT10S" &&
		      (*a)[0].time_duration.fixed_seconds == 10 &&
		      (*a)[0].trigger_on == XTCE_DYN_VERIFICATION_EXECUTING &&
		      (*a)[1].trigger_on == XTCE_DYN_VERIFICATION_RELEASE,
	      "the alarm suspensions");
	auto nc = m.constraints(ack);
	auto ni = m.interlock(ack);
	auto ns = m.parameters_to_set(ack);
	auto na = m.alarm_suspensions(ack);
	check(nc && nc->empty() && ni && !*ni && ns && ns->empty() && na &&
		      na->empty(),
	      "a container has no constraints, Interlock, parameters to set "
	      "or alarm suspensions");
}

/** Checks that the C++ interface gives when a parameter to set at failed
 * is made, as --resolve-open set-on-failed (undefined 154) and
 * set-on-failed-unverified (undefined 155) read it, on set-on-failed.xtce:
 * Checked, which has a FailedVerifier, and Unchecked, which hasn't, each
 * set T at failed and F at complete, which has none.
 *
 * @param dir  The directory of the demo mission's files. */
void run_set_on_failed(const std::string& dir) {
	std::string doc = slurp(dir + "/set-on-failed.xtce");
	std::array<std::string_view, 1> docs{doc};
	check(!tcsxtce::Mission::make(docs),
	      "set-on-failed:reject refuses a parameter to set at failed");
	const struct {
		const char* resolve;
		const char* name;
		xtce_dyn_failed_when when;
	} cases[] = {
		{"set-on-failed:failed-verifier,set-on-failed-unverified:never",
		 "/Sat/Checked", XTCE_DYN_FAILED_WHEN_FAILED_VERIFIER},
		{"set-on-failed:failed-verifier,set-on-failed-unverified:never",
		 "/Sat/Unchecked", XTCE_DYN_FAILED_WHEN_NEVER},
		{"set-on-failed:failed-verifier,"
		 "set-on-failed-unverified:assumed",
		 "/Sat/Unchecked", XTCE_DYN_FAILED_WHEN_AT_RELEASE},
	};
	for (const auto& c : cases) {
		auto m = tcsxtce::Mission::make(docs, c.resolve);
		if (!expect(m, c.resolve)) continue;
		auto cmd = m->meta_command(m->top(), c.name);
		if (!expect(cmd, c.name, &*m)) continue;
		auto s = m->parameters_to_set(*cmd);
		if (!expect(s, "the parameters to set", &*m)) continue;
		check(s->size() == 2 && (*s)[0].failed_when == c.when &&
			      !(*s)[1].failed_when,
		      std::string(c.name) + " under " + c.resolve);
	}
}

/** Checks what the C++ interface gives of commanding.xtce's meta-command
 * Sat/Sub/Cmd: its verifiers, each condition rebuilt as a tree, its
 * significances, and the rest check_sending checks; and that a container
 * has none.
 *
 * @param dir  The directory of the demo mission's files. */
void run_commanding(const std::string& dir) {
	std::string doc = slurp(dir + "/commanding.xtce");
	std::array<std::string_view, 1> docs{doc};
	std::string readings = readings_of(dir, "commanding-resolve-open.txt");
	auto m = tcsxtce::Mission::make(docs, readings.c_str());
	if (!expect(m, "read commanding.xtce")) return;
	auto cmd = m->meta_command(m->top(), "/Sat/Sub/Cmd");
	if (!expect(cmd, "the meta-command", &*m)) return;
	auto v = m->verifiers(*cmd);
	if (!expect(v, "the verifiers", &*m)) return;
	check(v->size() == 5, "five verifiers");
	if (v->size() != 5) return;
	const auto& accepted = (*v)[0];
	check(accepted.stage == XTCE_DYN_STAGE_ACCEPTED &&
		      accepted.by == "/Sat/Sub/Cmd" && accepted.name.empty() &&
		      accepted.start == "PT1S" && accepted.stop == "PT5S" &&
		      accepted.start_duration &&
		      accepted.start_duration->fixed_seconds == 1 &&
		      accepted.stop_duration &&
		      accepted.stop_duration->fixed_seconds == 5 &&
		      accepted.relative_to ==
			      XTCE_DYN_RELATIVE_TIME_LAST_VERIFIER_PASSED &&
		      accepted.condition.kind ==
			      XTCE_DYN_CONDITION_CONTAINER &&
		      accepted.condition.name == "/Sat/Ack",
	      "the accepted verifier");
	const auto& going = (*v)[1];
	check(going.name == "Going" && going.start == "PT0S" &&
		      going.start_duration &&
		      going.start_duration->fixed_seconds == 0 &&
		      going.stop_duration &&
		      going.stop_duration->minutes == 1 &&
		      going.condition.kind == XTCE_DYN_CONDITION_CHANGE &&
		      going.condition.left.parameter == "/Sat/F" &&
		      going.condition.delta == 2.5 &&
		      going.percent == XTCE_DYN_PERCENT_PARAMETER &&
		      going.percent_parameter.parameter == "/Sat/T" &&
		      going.slope == 0.5 && going.intercept == 0.0,
	      "an execution verifier with a percentage from a parameter");
	const auto& half = (*v)[2];
	check(half.percent == XTCE_DYN_PERCENT_FIXED &&
		      half.percent_fixed == 50.0 &&
		      half.condition.kind == XTCE_DYN_CONDITION_ALGORITHM &&
		      half.condition.name == "Halfway",
	      "a fixed percentage and an algorithm");
	const auto& in = half.condition.inputs;
	check(in.size() == 2 &&
		      in[0].kind == XTCE_DYN_ALGORITHM_INPUT_PARAMETER &&
		      in[0].name == "t" &&
		      in[0].parameter.parameter == "/Sat/T" &&
		      in[0].parameter.instance == -1 &&
		      in[1].kind == XTCE_DYN_ALGORITHM_INPUT_CONSTANT &&
		      in[1].name == "k" && in[1].value == "2",
	      "Halfway's inputs: the earlier T, and the constant k");
	const auto& done = (*v)[3];
	const auto& any = done.condition;
	bool tree = any.kind == XTCE_DYN_CONDITION_ANY &&
		    any.children.size() == 2 &&
		    any.children[1].kind == XTCE_DYN_CONDITION_ALL &&
		    any.children[1].children.size() == 2;
	check(tree, "an OR of a comparison and an AND, rebuilt");
	if (tree) {
		const auto& mode = any.children[0];
		const auto& lt = any.children[1].children[0];
		check(mode.op == XTCE_DYN_OP_EQ &&
			      mode.operand == XTCE_DYN_OPERAND_VALUE &&
			      mode.left.parameter == "/Sat/Mode" &&
			      mode.value == "On",
		      "Mode == On");
		check(lt.op == XTCE_DYN_OP_LT &&
			      lt.operand == XTCE_DYN_OPERAND_PARAMETER &&
			      lt.left.instance == -1 && !lt.left.calibrated &&
			      lt.right.parameter == "/Sat/F",
		      "the raw T before < F");
	}
	check(done.stage == XTCE_DYN_STAGE_COMPLETE &&
		      done.window == XTCE_DYN_WINDOW_ALGORITHMS &&
		      done.start == "StartAt" && done.stop == "StopAt" &&
		      !done.start_duration && !done.stop_duration &&
		      done.arguments.size() == 1 &&
		      done.arguments[0].first == "Op" &&
		      done.arguments[0].second == "3" && done.returns &&
		      done.returns->parameter == "/Sat/T",
	      "the complete verifier");
	check(done.start_inputs.size() == 1 &&
		      done.start_inputs[0].parameter.parameter == "/Sat/F" &&
		      !done.start_inputs[0].parameter.calibrated &&
		      done.start_inputs[0].name == "F" &&
		      done.stop_inputs.empty(),
	      "the StartCheck's raw F, and a StopTime of no inputs");
	check((*v)[4].returns && (*v)[4].returns->parameter == "/Sat/F",
	      "a failed verifier's ReturnParmRef");
	check((*v)[4].stage == XTCE_DYN_STAGE_FAILED &&
		      (*v)[4].condition.children.size() == 1 &&
		      (*v)[4].condition.children[0].value == "9",
	      "a ComparisonList");
	auto s = m->significance(*cmd);
	if (!expect(s, "the significances", &*m)) return;
	// Base's default, which Cmd's own overrides, isn't in force, and so
	// isn't given.
	check(s->size() == 2 && (*s)[0].reason == "own" &&
		      (*s)[0].level == XTCE_DYN_LEVEL_NORMAL &&
		      (*s)[0].at_risk == "/Sat/Sub" && !(*s)[0].context &&
		      (*s)[1].level == XTCE_DYN_LEVEL_CRITICAL &&
		      !(*s)[1].reason &&
		      (*s)[1].context && (*s)[1].context->value == "4" &&
		      !(*s)[0].confirm_required && !(*s)[1].confirm_required,
	      "the significances in force, the default first");
	auto d = m->default_significance(*cmd);
	check(d && *d && (*d)->reason == "own", "its own default");
	// The nearest alone, as the Element Description says (incomplete 27).
	auto ds = m->default_significances(*cmd);
	check(ds && ds->size() == 1 && (*ds)[0].reason == "own",
	      "the nearest default significance alone");
	// Ping's reasonForWarning is given empty, which is told from the
	// context significance's, which isn't given.
	auto ping = m->meta_command(m->top(), "/Sat/Ping");
	if (!expect(ping, "Ping", &*m)) return;
	auto pd = m->default_significance(*ping);
	check(pd && *pd && (*pd)->reason && (*pd)->reason->empty(),
	      "a reasonForWarning given empty is given");
	auto ack = m->container(m->top(), "/Sat/Ack");
	if (!expect(ack, "the container", &*m)) return;
	auto none = m->default_significance(*ack);
	auto nv = m->verifiers(*ack);
	check(none && !*none && nv && nv->empty(),
	      "a container has no verifiers or default significance");
	check_sending(*m, *cmd, *ack);
	check_blocks(*m, *cmd);
	xtce_dyn_node other{0, 0};
	auto foreign = m->default_significance(other);
	check(!foreign &&
		      foreign.error().error() == XTCE_DYN_ERROR_FOREIGN,
	      "a handle of no mission");
}

/* Containers whose checks name no field: Crc's CRC, its attributes left
 * out, and Par's Parity, counted from the end; and Placed, whose sum8
 * Checksum names its field. */
static const char checks_doc[] =
	"<SpaceSystem name=\"Demo\" "
	"xmlns=\"http://www.omg.org/spec/XTCE/20250214\"><TelemetryMetaData>"
	"<ParameterTypeSet>"
	"<IntegerParameterType name=\"U32\" signed=\"false\" sizeInBits=\"32\">"
	"<IntegerDataEncoding sizeInBits=\"32\"/></IntegerParameterType>"
	"<IntegerParameterType name=\"U8\" signed=\"false\" sizeInBits=\"8\">"
	"<IntegerDataEncoding sizeInBits=\"8\"/></IntegerParameterType>"
	"</ParameterTypeSet><ParameterSet>"
	"<Parameter name=\"d\" parameterTypeRef=\"U32\"/>"
	"<Parameter name=\"s\" parameterTypeRef=\"U8\"/>"
	"</ParameterSet><ContainerSet>"
	"<SequenceContainer name=\"Crc\"><BinaryEncoding><ErrorDetectCorrect>"
	"<CRC width=\"8\"><Polynomial>07</Polynomial></CRC>"
	"</ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/></EntryList>"
	"</SequenceContainer>"
	"<SequenceContainer name=\"Par\"><BinaryEncoding><ErrorDetectCorrect>"
	"<Parity type=\"Even\" reference=\"end\"/>"
	"</ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/></EntryList>"
	"</SequenceContainer>"
	"<SequenceContainer name=\"Placed\"><BinaryEncoding>"
	"<ErrorDetectCorrect><Checksum name=\"sum8\" parameterRef=\"s\"/>"
	"</ErrorDetectCorrect></BinaryEncoding>"
	"<EntryList><ParameterRefEntry parameterRef=\"d\"/>"
	"<ParameterRefEntry parameterRef=\"s\"/></EntryList>"
	"</SequenceContainer>"
	"</ContainerSet></TelemetryMetaData></SpaceSystem>\n";

/** Checks Mission::container_checks: under check-location:ignore Crc's
 * and Par's checks, which name no field, are given as written with the
 * schema's defaults filled in, and Placed's gives its field and name;
 * under check-location:reject the document is refused. */
void run_container_checks() {
	std::array<std::string_view, 1> docs{checks_doc};
	const char* rest = ",checksum-sum:octets,check-span:to-field";
	auto refused = tcsxtce::Mission::make(
		docs, (std::string("check-location:reject") + rest).c_str());
	check(!refused, "an unplaced check is refused under reject");
	auto m = tcsxtce::Mission::make(
		docs, (std::string("check-location:ignore") + rest).c_str());
	if (!expect(m, "the checks")) return;
	auto top = m->top();
	auto crc = m->container(top, "/Demo/Crc");
	auto par = m->container(top, "/Demo/Par");
	auto placed = m->container(top, "/Demo/Placed");
	if (!expect(crc, "Crc", &*m) || !expect(par, "Par", &*m)
	    || !expect(placed, "Placed", &*m))
		return;
	auto c = m->container_checks(*crc);
	check(c && c->size() == 1 && (*c)[0].algorithm == XTCE_DYN_EDC_CRC
		      && (*c)[0].checksum.empty()
		      && (*c)[0].reference == XTCE_DYN_REFERENCE_START
		      && (*c)[0].reflect_data == false
		      && (*c)[0].reflect_remainder == false
		      && !(*c)[0].parameter,
	      "Crc's CRC, with the defaults and no field");
	auto p = m->container_checks(*par);
	check(p && p->size() == 1
		      && (*p)[0].algorithm == XTCE_DYN_EDC_PARITY
		      && (*p)[0].reference == XTCE_DYN_REFERENCE_END
		      && !(*p)[0].reflect_data && !(*p)[0].reflect_remainder,
	      "Par's Parity, from the end, with no reflection");
	auto s = m->entry(*placed, "s");
	auto q = m->container_checks(*placed);
	check(s && q && q->size() == 1
		      && (*q)[0].algorithm == XTCE_DYN_EDC_CHECKSUM
		      && (*q)[0].checksum == "sum8" && (*q)[0].parameter
		      && (*q)[0].parameter->index == s->index,
	      "Placed's sum8, in s");
	auto past = m->container_check_at(*placed, 1);
	check(!past && past.error().error() == XTCE_DYN_ERROR_NO_CHECK,
	      "past the last check");
}

/** Checks Mission::included_assignments on the demo mission: SetLimits
 * holds Limits' container plainly, whose LimitKind the codec writes under
 * every reading, then where Both holds, whose LimitKind the application
 * sets under included-assignment:checked and the codec writes under
 * fixed.
 *
 * @param doc       The demo mission.
 * @param readings  Its --resolve-open readings, which say checked. */
void run_included_assignments(const std::string& doc,
			      const std::string& readings) {
	std::array<std::string_view, 1> docs{doc};
	for (bool fixed : {false, true}) {
		std::string r = readings + ",included-assignment:"
				+ (fixed ? "fixed" : "checked");
		auto m = tcsxtce::Mission::make(docs, r.c_str());
		if (!expect(m, r)) continue;
		auto sl = m->meta_command(m->top(), "/Demo/SetLimits");
		if (!expect(sl, "SetLimits", &*m)) continue;
		auto a = m->included_assignments(*sl);
		check(a && a->size() == 2, "SetLimits has two");
		if (!a || a->size() != 2) continue;
		const auto& plain = (*a)[0];
		check(plain.argument == "LimitsContainer[0].LimitKind"
			      && plain.by == "/Demo/Limits"
			      && plain.value == "7"
			      && plain.set_by == XTCE_DYN_SET_BY_CODEC
			      && !plain.slot,
		      "the plain copy's is the codec's");
		const auto& cond = (*a)[1];
		auto slot = m->entry(*sl, "LimitsContainer[1].LimitKind");
		xtce_dyn_set_by want = fixed ? XTCE_DYN_SET_BY_CODEC
					     : XTCE_DYN_SET_BY_APPLICATION;
		bool same = fixed
			    || (slot && cond.slot
				&& cond.slot->index == slot->index);
		check(cond.argument == "LimitsContainer[1].LimitKind"
			      && cond.set_by == want
			      && cond.slot.has_value() == !fixed && same,
		      fixed ? "under fixed the codec writes it"
			    : "under checked the application sets it");
		auto past = m->included_assignment_at(*sl, 2);
		int none = XTCE_DYN_ERROR_NO_INCLUDED_ASSIGNMENT;
		check(!past && past.error().error() == none,
		      "past the last included assignment");
	}
}

}  // namespace

/** Runs the tests.
 *
 * @param argc  The arguments' count.
 * @param argv  The arguments: the demo mission's directory.
 * @return      0 if every check held, 1 if not. */
int main(int argc, char** argv) {
	if (argc != 2) {
		std::cerr << "usage: dyn_test_cxx MISSION_DIR\n";
		return 2;
	}
	std::string dir = argv[1];
	std::string doc = slurp(dir + "/demo.xtce");
	std::string readings = readings_of(dir, "demo-resolve-open");
	int calls = 0;
	std::optional<tcsxtce::Deframer> dl;
	{
		std::array<std::string_view, 1> docs{doc};
		auto unknown = tcsxtce::Mission::make(docs, "overlap:maybe");
		check(!unknown &&
			      unknown.error().error() ==
				      XTCE_DYN_ERROR_RESOLVE &&
			      unknown.error().message().find(
				      "no resolution") != std::string::npos,
		      "an unknown resolution");
		for (const char* good : {"alarms", "alarms,verifiers",
					 "alarms, verifiers", "all"}) {
			auto ok = tcsxtce::Mission::make(
				docs, readings.c_str(),
				tcsxtce::DynamicAllocations::Off, nullptr, {},
				good);
			check(ok.has_value(), good);
		}
		struct Refused {
			const char* value;
			const char* says;
		};
		for (const Refused& r : {
			     Refused{"", "a value is empty"},
			     Refused{"alarm",
				     "'alarm' is not a kind of behaviour"},
			     Refused{"alarms ,verifiers",
				     "item 1, column 7: a space comes before "
				     "the comma"},
			     Refused{"alarms,  verifiers",
				     "item 2, column 9: a space starts the "
				     "item"},
			     Refused{"alarms,\tverifiers",
				     "item 2, column 8: a tab starts the "
				     "item"}}) {
			auto refused = tcsxtce::Mission::make(
				docs, nullptr,
				tcsxtce::DynamicAllocations::Off, nullptr, {},
				r.value);
			check(!refused &&
				      refused.error().error() ==
					      XTCE_DYN_ERROR_ALLOW &&
				      refused.error().message().find(
					      r.says) != std::string::npos,
			      r.value);
		}
		std::array<std::string_view, 1> junk{"<not-xtce/>"};
		auto bad = tcsxtce::Mission::make(junk);
		check(!bad && bad.error().error() == XTCE_DYN_ERROR_READ,
		      "a document that isn't XTCE");
		check(!bad && bad.error().document() == 0 &&
			      bad.error().name() == "document 1",
		      "a document that isn't XTCE is numbered");
		// Two issues, each at its container: lines 3 and 6.
		std::array<std::string_view, 1> two{
			"<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/"
			"20250214\" name=\"Sat\">\n"
			"<TelemetryMetaData><ContainerSet>\n"
			"  <SequenceContainer name=\"P\"><EntryList>\n"
			"  <ParameterRefEntry parameterRef=\"Nope\"/>"
			"</EntryList>\n"
			"  </SequenceContainer>\n"
			"  <SequenceContainer name=\"Q\"><EntryList>\n"
			"  <ParameterRefEntry parameterRef=\"Gone\"/>"
			"</EntryList>\n"
			"  </SequenceContainer>\n"
			"</ContainerSet></TelemetryMetaData></SpaceSystem>\n"};
		std::array<const char*, 1> names{"sat.xtce"};
		auto issues = tcsxtce::Mission::make(
			two, nullptr, tcsxtce::DynamicAllocations::Off, nullptr,
			names);
		check(!issues &&
			      issues.error().error() ==
				      XTCE_DYN_ERROR_MODEL_INVALID &&
			      issues.error().document() == 0 &&
			      issues.error().name() == "sat.xtce" &&
			      issues.error().line() == 3 &&
			      issues.error().column() == 3,
		      "an issue says where it is");
		check(!issues && issues.error().issues().size() == 2 &&
			      issues.error().issues()[1].line == 6 &&
			      issues.error().issues()[1].name == "sat.xtce" &&
			      issues.error().issues()[1].message.find(
				      "'Gone'") != std::string::npos &&
			      issues.error().message().find(
				      "sat.xtce: 6:3: ") != std::string::npos,
		      "each issue says where it is");
		auto dynamic = tcsxtce::Mission::make(
			docs, readings.c_str(),
			tcsxtce::DynamicAllocations::On);
		check(dynamic.has_value(), "a dynamic mission");
		auto m = tcsxtce::Mission::make(docs, readings.c_str());
		if (!expect(m, "read")) return 1;
		// Moved, the mission is the new owner's; freed once.
		tcsxtce::Mission mission = std::move(*m);
		xtce_dyn_space top = mission.top();
		auto setting = mission.argument_type(top, "/Demo/SettingType");
		check(setting && mission.kind(*setting) == "binary",
		      "the argument type SettingType, binary");
		check(!mission.argument_type(top, "/Demo/ProbesType"),
		      "a parameter type isn't an argument type");
		set_algorithms(mission, calls);
		int matched = run_vectors(mission, dir);
		std::cout << "dyn_test_cxx: " << matched
			  << " vectors unpack and pack as expected\n";
		check(matched > 290, "the vectors");
		check(calls > 0, "Unmask, a lambda with state, is called");
		for (std::size_t i = 0; i < mission.algorithm_count(); i++) {
			auto a = mission.algorithm(i);
			check(a && a->set, (a ? a->name : "?") + " is set");
		}
		check(!mission.algorithm(mission.algorithm_count()),
		      "past the last algorithm");
		run_interface(mission);
		run_commanding(dir);
		run_set_on_failed(dir);
		run_constants(mission);
		run_invert_failure(mission);
		run_raw_range();
		run_format();
		run_command_alarm_check();
		run_units();
		run_metadata();
		run_container_checks();
		run_included_assignments(doc, readings);
		run_given(dir);
		auto d = tcsxtce::Deframer::make(mission, "/Demo/Downlink");
		if (expect(d, "Downlink", &mission)) dl = std::move(*d);
	}
	// The stream keeps its mission alive.
	static const std::uint8_t frame[] = {
		0x1a, 0xcf, 0xfc, 0x1d, 0x01, 0x11, 0x11, 0x11,
		0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
	};
	int frames = 0;
	// Search finds the first frame's sync, Verify the next two's, the
	// third locking the stream (verifyToLockGoodFrames is 2), and the
	// fourth's sync gives the third.
	if (dl)
		for (int i = 0; i < 4; i++)
			dl->push(frame, [&](std::span<const std::uint8_t>) {
				frames++;
			});
	check(frames > 0, "frames from Downlink");
	if (dl) {
		auto st = dl->status();
		check(st && st->state == XTCE_PK_LOCK
			      && st->entered[XTCE_PK_LOCK] == 1,
		      "Downlink's synchronizer locked once");
		check(!dl->status(1), "no synchronizer status past Downlink's");
	}
	if (failures != 0) {
		std::cerr << "dyn_test_cxx: " << failures
			  << " checks failed\n";
		return 1;
	}
	std::cout << "dyn_test_cxx: all checks hold\n";
	return 0;
}
