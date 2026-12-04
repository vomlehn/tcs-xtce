// Tests the run-time codec's C interface from C++ on the demo mission: the
// demo's custom algorithms supplied as lambdas, one keeping a count through
// its context, every vector unpacking and packing again to the bytes the
// generated codecs give, failures reported, objects freed by RAII, and a
// stream giving frames to a lambda after its mission is freed.
//
// Usage: dyn_test_cxx MISSION_DIR

#include <algorithm>
#include <array>
#include <cmath>
#include <cstring>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

#include "tcsxtce.h"

namespace {

/** Frees what the codec made, for std::unique_ptr. */
struct Free {
        /** Frees a mission.
         *
         * @param m  The mission. */
        void operator()(xtce_dyn_mission* m) const { xtce_dyn_mission_free(m); }
        /** Frees a store.
         *
         * @param s  The store. */
        void operator()(xtce_dyn_store* s) const { xtce_dyn_store_free(s); }
        /** Frees a scratch.
         *
         * @param s  The scratch. */
        void operator()(xtce_dyn_scratch* s) const { xtce_dyn_scratch_free(s); }
        /** Frees a stream.
         *
         * @param d  The stream. */
        void operator()(xtce_dyn_deframer* d) const {
                xtce_dyn_deframer_free(d);
        }
        /** Frees storage for values.
         *
         * @param s  The storage. */
        void operator()(xtce_dyn_value_space* s) const {
                xtce_dyn_value_space_free(s);
        }
};

/** A mission, freed when it goes. */
using Mission = std::unique_ptr<xtce_dyn_mission, Free>;
/** A store, freed when it goes. */
using Store = std::unique_ptr<xtce_dyn_store, Free>;
/** A scratch, freed when it goes. */
using Scratch = std::unique_ptr<xtce_dyn_scratch, Free>;
/** A stream, freed when it goes. */
using Deframer = std::unique_ptr<xtce_dyn_deframer, Free>;
/** Storage for values, freed when it goes. */
using Values = std::unique_ptr<xtce_dyn_value_space, Free>;

/** The checks that failed. */
int failures;

/** Records a check.
 *
 * @param ok    Whether it held.
 * @param what  What it checked. */
void check(bool ok, const std::string& what) {
        if (!ok) {
                char msg[256];
                xtce_dyn_last_error(msg, sizeof msg);
                std::cerr << "FAIL: " << what << ": " << msg << '\n';
                failures++;
        }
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

/** Writes a text the codec gives into a string.
 *
 * @param f  Copies the text into the buffer it is given, as snprintf
 *           does, and gives its length.
 * @return   The text. */
template <class F>
std::string text(F f) {
        std::string s(f(nullptr, 0), '\0');
        f(s.data(), s.size() + 1);
        return s;
}

/** Supplies the demo mission's custom algorithms, as lambdas.
 *
 * @param m      The mission.
 * @param calls  Counts the calls of Unmask, given to it as its context. */
void set_algorithms(xtce_dyn_mission* m, int& calls) {
        check(xtce_dyn_set_criterion(
                      m, "/Demo/IsEven",
                      [](void*, const double* v, std::size_t) {
                              return std::fmod(v[0], 2.0) == 0.0;
                      },
                      nullptr, nullptr) == 0,
              "IsEven");
        check(xtce_dyn_set_outputs(
                      m, "/Demo/MinMax",
                      [](void*, const double* v, std::size_t n, double* o,
                         std::size_t) {
                              o[0] = *std::min_element(v, v + n);
                              o[1] = *std::max_element(v, v + n);
                              return true;
                      },
                      nullptr, nullptr) == 0,
              "MinMax");
        check(xtce_dyn_set_alarm(
                      m, "/Demo/Bands",
                      [](void*, const double* v, std::size_t) {
                              return std::uint8_t(v[0] / 50.0);
                      },
                      nullptr, nullptr) == 0,
              "Bands");
        check(xtce_dyn_set_checksum(
                      m, "/Demo/Twice",
                      [](void*, const std::uint8_t* d, std::size_t,
                         std::size_t s, std::size_t e) {
                              std::uint64_t t = 0;
                              for (std::size_t i = s / 8; i < e / 8; i++)
                                      t += d[i];
                              return 2 * t;
                      },
                      nullptr, nullptr) == 0,
              "Twice");
        check(xtce_dyn_set_binary_to(
                      m, "Expand",
                      [](void*, const std::uint8_t* b, std::size_t n,
                         std::uint8_t* o, std::size_t cap, std::size_t* made) {
                              *made = 2 * n;
                              if (2 * n <= cap)
                                      for (std::size_t i = 0; i < n; i++)
                                              o[2 * i] = o[2 * i + 1] = b[i];
                              return true;
                      },
                      nullptr, nullptr) == 0,
              "Expand");
        check(xtce_dyn_set_binary_from(
                      m, "Shrink",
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
                      nullptr, nullptr) == 0,
              "Shrink");
        check(xtce_dyn_set_binary_to(
                      m, "Mask",
                      [](void*, const std::uint8_t* b, std::size_t n,
                         std::uint8_t* o, std::size_t cap, std::size_t* made) {
                              for (std::size_t i = 0; i < n && i < cap; i++)
                                      o[i] = b[i] ^ 0x5A;
                              *made = n;
                              return true;
                      },
                      nullptr, nullptr) == 0,
              "Mask");
        check(xtce_dyn_set_binary_from(
                      m, "Unmask",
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
                      &calls, nullptr) == 0,
              "Unmask");
        check(xtce_dyn_set_binary_to(
                      m, "Stuff",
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
                      nullptr, nullptr) == 0,
              "Stuff");
        check(xtce_dyn_set_binary_from(
                      m, "Unstuff",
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
                      nullptr, nullptr) == 0,
              "Unstuff");
        check(xtce_dyn_set_time_from(
                      m, "MsFrom",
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
                      nullptr, nullptr) == 0,
              "MsFrom");
        check(xtce_dyn_set_time_to(
                      m, "MsTo",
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
                      nullptr, nullptr) == 0,
              "MsTo");
        check(xtce_dyn_set_time_from(
                      m, "VarFrom",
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
                      nullptr, nullptr) == 0,
              "VarFrom");
        check(xtce_dyn_set_time_to(
                      m, "VarTo",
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
                      nullptr, nullptr) == 0,
              "VarTo");
        check(xtce_dyn_set_stream_decode(
                      m, "Descramble",
                      [](void*, const std::uint8_t* b, std::size_t n) {
                              std::vector<std::uint8_t> out(b, b + n);
                              for (auto& x : out) x ^= 0x55;
                              xtce_dyn_emit(out.data(), out.size());
                      },
                      nullptr, nullptr) == 0,
              "Descramble");
        check(xtce_dyn_set_bit_invert(
                      m, "Invert",
                      [](void*, std::uint8_t b) { return std::uint8_t(b ^ 1); },
                      nullptr, nullptr) == 0,
              "Invert");
}

/** Runs every vector: unpacks it, and packs it again to the bytes the
 * generated codecs give.
 *
 * @param m    The mission.
 * @param dir  The directory of the demo mission's files.
 * @return     How many vectors gave what they should. */
int run_vectors(const xtce_dyn_mission* m, const std::string& dir) {
        xtce_dyn_space top = xtce_dyn_top(m);
        xtce_dyn_node roots[3];
        check(xtce_dyn_container(m, top, "/Demo/CCSDSPacket", &roots[0]) == 0,
              "the telemetry root");
        check(xtce_dyn_meta_command(m, top, "/Demo/CCSDSCommand", &roots[1]) ==
                      0,
              "the command root");
        check(xtce_dyn_container(m, top, "/Demo/Housekeeping", &roots[2]) == 0,
              "Housekeeping");
        std::istringstream vs(slurp(dir + "/vectors.txt"));
        std::istringstream es(slurp(dir + "/vectors.expected"));
        std::string v, e;
        Scratch scratch(xtce_dyn_scratch_new(m));
        int matched = 0;

        while (std::getline(vs, v) && std::getline(es, e)) {
                std::istringstream w(v.substr(0, v.find('#')));
                std::string kind, h;
                if (!(w >> kind >> h)) continue;
                auto root = kind == "tm"   ? roots[0]
                            : kind == "tc" ? roots[1]
                                           : roots[2];
                auto data = unhex(h);
                auto bar = e.find(" | ");
                std::string again =
                        bar == std::string::npos ? "" : e.substr(bar + 3);
                again = again.substr(0, again.find(' '));
                xtce_dyn_node got;
                bool err = e.rfind("error:", 0) == 0;
                if (xtce_dyn_unpack(m, root, data.data(), data.size(),
                                    scratch.get(), &got) != 0) {
                        check(err, v);
                        matched += err;
                        continue;
                }
                Store store(xtce_dyn_store_new(m));
                check(xtce_dyn_commit(store.get(), scratch.get()) == 0,
                      "commit");
                xtce_bytes_ref out;
                bool ok;
                if (xtce_dyn_pack(m, got, store.get(), &out) == 0)
                        ok = std::vector<std::uint8_t>(out.ptr,
                                                       out.ptr + out.len) ==
                             unhex(again);
                else
                        ok = again.rfind("error:", 0) == 0;
                check(ok, v);
                matched += ok;
        }
        return matched;
}

/** Checks lookups, types and lone values.
 *
 * @param m  The mission. */
void run_interface(const xtce_dyn_mission* m) {
        xtce_dyn_space top = xtce_dyn_top(m);
        xtce_dyn_slot seq, mode_slot;
        check(xtce_dyn_parameter(m, top, "/Demo/NoSuch", &seq) ==
                      XTCE_DYN_STATUS_LOOKUP,
              "a missing parameter");
        check(xtce_dyn_parameter(m, top, "/Demo/SeqCount", &seq) == 0,
              "SeqCount");
        check(text([&](char* b, std::size_t n) {
                      return xtce_dyn_path_of_slot(m, seq, b, n);
              }) == "/Demo/SeqCount",
              "a slot's path");
        check(text([&](char* b, std::size_t n) {
                      return xtce_dyn_slot_kind(m, seq, b, n);
              }) == "int",
              "a slot's kind");
        xtce_dyn_type mode, seq_type;
        check(xtce_dyn_parameter(m, top, "/Demo/Mode", &mode_slot) == 0 &&
                      xtce_dyn_slot_type(m, mode_slot, &mode) == 0,
              "Mode's type");
        check(text([&](char* b, std::size_t n) {
                      return xtce_dyn_type_kind(m, mode, b, n);
              }) == "enum",
              "a type's kind");
        bool safe = false;
        for (std::size_t i = 0; i < xtce_dyn_type_label_count(m, mode); i++) {
                std::int64_t value = -1;
                std::string label = text([&](char* b, std::size_t n) {
                        return xtce_dyn_type_label(m, mode, i, b, n, &value);
                });
                safe = safe || (label == "Safe" && value == 0);
        }
        check(safe, "Mode's label Safe is 0");
        check(!xtce_dyn_type_calibrated(m, mode), "Mode isn't calibrated");
        check(xtce_dyn_slot_type(m, seq, &seq_type) == 0 &&
                      seq_type.index != mode.index,
              "two types, two handles");

        xtce_dyn_type probes;
        std::size_t n = 0;
        check(xtce_dyn_parameter_type(m, top, "/Demo/ProbesType", &probes) ==
                      0,
              "ProbesType");
        check(xtce_dyn_value_count(m, probes, &n) && n == 6, "6 scalars");
        check(xtce_dyn_max_encoded_bytes(m, probes, &n) && n == 3, "3 bytes");
        std::string path = text([&](char* b, std::size_t len) {
                return std::size_t(xtce_dyn_value_type(m, probes, 4, nullptr,
                                                       b, len, &n) == 0
                                           ? n
                                           : 0);
        });
        check(path == "[1].Gains[0]", "the scalars' paths");
        Values space(xtce_dyn_value_space_new(m, probes));
        std::array<xtce_dyn_datum, 6> vals;
        for (int i = 0; i < 6; i++) vals[i] = xtce_dyn_int_datum(i + 1);
        std::array<std::uint8_t, 8> out{};
        check(xtce_dyn_encode(m, probes, space.get(), vals.data(), vals.size(),
                              out.data(), out.size(), &n) == 0 &&
                      n == 3 && out[0] == 0x12 && out[2] == 0x56,
              "the probes encode");
        std::array<xtce_dyn_datum, 6> got;
        std::size_t used = 0;
        check(xtce_dyn_decode(m, probes, space.get(), out.data(), n,
                              got.data(), got.size(), &used) == 0 &&
                      used == 3 && got[5].i == 6,
              "the probes decode");
        check(xtce_dyn_encode(m, probes, space.get(), vals.data(), vals.size(),
                              out.data(), 2, &n) == XTCE_DYN_STATUS_SET,
              "too little room");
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
        int calls = 0;
        Deframer dl;
        {
                xtce_bytes_ref docs[] = {XTCE_REF(doc.data(), doc.size())};
                xtce_dyn_mission* raw = nullptr;
                check(xtce_dyn_mission_read(docs, 1, &raw) == 0, "read");
                Mission m(raw);
                if (!m) return 1;
                set_algorithms(m.get(), calls);
                int matched = run_vectors(m.get(), dir);
                std::cout << "dyn_test_cxx: " << matched
                          << " vectors unpack and pack as expected\n";
                check(matched > 290, "the vectors");
                check(calls > 0, "Unmask, a lambda with state, is called");
                for (std::size_t i = 0; i < xtce_dyn_algorithm_count(m.get());
                     i++) {
                        char name[128], kind[32];
                        check(xtce_dyn_algorithm(m.get(), i, name,
                                                 sizeof name, kind,
                                                 sizeof kind) == 1,
                              std::string(name) + " is set");
                }
                run_interface(m.get());
                xtce_dyn_deframer* d = nullptr;
                check(xtce_dyn_stream(m.get(), "/Demo/Downlink", &d) == 0,
                      "Downlink");
                dl.reset(d);
        }
        // The stream keeps its mission alive.
        static const std::uint8_t frame[] = {
                0x1a, 0xcf, 0xfc, 0x1d, 0x01, 0x11, 0x11, 0x11,
                0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        };
        int frames = 0;
        for (int i = 0; i < 3; i++)
                xtce_dyn_deframer_push(
                        dl.get(), frame, sizeof frame,
                        [](void* ctx, const std::uint8_t*, std::size_t) {
                                (*static_cast<int*>(ctx))++;
                        },
                        &frames);
        check(frames > 0, "frames from Downlink");
        if (failures != 0) {
                std::cerr << "dyn_test_cxx: " << failures
                          << " checks failed\n";
                return 1;
        }
        std::cout << "dyn_test_cxx: all checks hold\n";
        return 0;
}
