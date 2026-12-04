/* tcsxtce.hpp: the run-time codec for C++23, over the C interface that
 * tcsxtce.h declares and libtcsxtce-parse defines; there is no second
 * library.  It holds the C objects in classes that free them, and gives
 * what a call that can fail makes as a std::expected of it or of a
 * tcsxtce::Error, which wraps the C call's xtce_dyn_result.
 *
 * Each class that owns a C object has a static factory, make(), which
 * gives the object or why it couldn't be made; it is movable and not
 * copyable, and frees its object when it goes.  Nothing here allocates
 * but what the C calls do, the strings that path_of(), kind() and
 * Error::message() give, and Mission::make()'s copy of the reader's
 * message on failure; the calls a program makes once set up -- unpack,
 * measure, commit, pack, get, set, encode, decode, push -- allocate
 * nothing, and neither does Error::describe().
 *
 * Threads: as tcsxtce.h says of the C objects.  A Mission may be used
 * from several threads at once through its const members once its
 * algorithms are set (set_* need it alone, and no Deframer made from it);
 * a Store, Scratch, Monitor, Deframer or ValueSpace may be moved to
 * another thread, but is used by one thread at a time; an Error is plain
 * data that any thread may copy. */

#ifndef TCSXTCE_HPP
#define TCSXTCE_HPP

#include <array>
#include <cstddef>
#include <cstdint>
#include <expected>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>
#include <vector>

#include "tcsxtce.h"

namespace tcsxtce {

class Mission;

/* Why a call failed: the C call's xtce_dyn_result, and, for a lookup
 * or a mission that couldn't be read, the whole message the call gave,
 * which the result's codes can't hold: the path and the places tried,
 * or what the reader said. */
class Error {
public:
        /** Wraps a result.
         *
         * @param r       The C call's result.
         * @param detail  The whole message the call gave, if it gave
         *                one. */
        explicit Error(const xtce_dyn_result& r, std::string detail = {})
                : r_(r), detail_(std::move(detail)) {}

        /** Gives the C call's result.
         *
         * @return  The result. */
        const xtce_dyn_result& result() const noexcept { return r_; }

        /** Gives the kind of failure.
         *
         * @return  An XTCE_DYN_STATUS_ code. */
        int status() const noexcept { return r_.status; }

        /** Gives which error it is.
         *
         * @return  An XTCE_DYN_ERROR_ code. */
        int error() const noexcept { return r_.error; }

        /** Writes the message the result's codes hold into a buffer, as
         * snprintf does, without allocating: without the path of a
         * lookup or the reader's words, which message() gives.
         *
         * @param buf  Where it goes; may be nullptr when `len` is 0.
         * @param len  The room there.
         * @param m    The mission the call was given, to name the field
         *             or node the error is about, or nullptr.
         * @return     The bytes the message takes, without its NUL. */
        std::size_t describe(char* buf, std::size_t len,
                             const Mission* m = nullptr) const noexcept;

        /** Gives the whole message: the one the call gave, or else the
         * one the result's codes hold.
         *
         * @param m  The mission the call was given, or nullptr.
         * @return   The message. */
        std::string message(const Mission* m = nullptr) const {
                if (!detail_.empty()) return detail_;
                std::string s(describe(nullptr, 0, m), '\0');
                describe(s.data(), s.size() + 1, m);
                return s;
        }

private:
        /* The C call's result. */
        xtce_dyn_result r_;
        /* The whole message the call gave, or nothing. */
        std::string detail_;
};

/* What a call that can fail gives: a value, or why there is none. */
template <class T>
using Result = std::expected<T, Error>;

/** Gives a C call's result as a Result.
 *
 * @param r  The result.
 * @return   Nothing, or the error. */
inline Result<void> check(const xtce_dyn_result& r) {
        if (r.status == XTCE_DYN_STATUS_OK) return {};
        return std::unexpected(Error(r));
}

/** Gives a C call's result, and the value it made, as a Result.
 *
 * @param r  The result.
 * @param v  The value the call made.
 * @return   The value, or the error. */
template <class T>
Result<T> check(const xtce_dyn_result& r, T&& v) {
        if (r.status == XTCE_DYN_STATUS_OK) return std::forward<T>(v);
        return std::unexpected(Error(r));
}

/** Gives text the codec writes, as snprintf does, as a string.
 *
 * @param f  Writes the text into the buffer it is given, and gives the
 *           bytes the text takes.
 * @return   The text. */
template <class F>
std::string text(F f) {
        std::string s(f(static_cast<char*>(nullptr), std::size_t{0}), '\0');
        f(s.data(), s.size() + 1);
        return s;
}

/** Runs a C call that gives a value and, on failure, the whole message,
 * as a Result: the message goes into room on the stack, so that success
 * allocates nothing, and only a failure whose message is longer is asked
 * again.
 *
 * @param f  Makes the call, given where the value goes, the buffer, its
 *           room, and where the bytes the message takes go.
 * @return   The value, or the error with the whole message. */
template <class T, class F>
Result<T> look(F f) {
        T v{};
        char why[256];
        std::size_t len = 0;
        xtce_dyn_result r = f(&v, why, sizeof why, &len);
        if (r.status == XTCE_DYN_STATUS_OK) return v;
        std::string s(why, len < sizeof why ? len : sizeof why - 1);
        if (len >= sizeof why) {
                s.assign(len, '\0');
                f(&v, s.data(), len + 1, &len);
        }
        return std::unexpected(Error(r, std::move(s)));
}

/** Runs a C call that sets an algorithm's function and, on failure,
 * gives the whole message, as a Result.  The call is made once only, as
 * a setter that fails has already freed its context: the message goes
 * into room on the stack, and one longer than that is cut short.
 *
 * @param f  Makes the call, given the buffer, its room, and where the
 *           bytes the message takes go.
 * @return   Nothing, or the error with the whole message. */
template <class F>
Result<void> said(F f) {
        char why[1024];
        std::size_t len = 0;
        xtce_dyn_result r = f(why, sizeof why, &len);
        if (r.status == XTCE_DYN_STATUS_OK) return {};
        std::size_t n = len < sizeof why ? len : sizeof why - 1;
        return std::unexpected(Error(r, std::string(why, n)));
}

/* An object the C library made, which this frees when it goes: the base
 * of the classes that own one.  Movable, not copyable. */
template <class T, void (*Free)(T*)>
class Owned {
public:
        Owned(const Owned&) = delete;
        Owned& operator=(const Owned&) = delete;

        /** Takes another's object.
         *
         * @param o  The other, left holding nothing. */
        Owned(Owned&& o) noexcept : p_(std::exchange(o.p_, nullptr)) {}

        /** Frees the object held, and takes another's.
         *
         * @param o  The other, left holding nothing.
         * @return   This. */
        Owned& operator=(Owned&& o) noexcept {
                if (this != &o) {
                        Free(p_);
                        p_ = std::exchange(o.p_, nullptr);
                }
                return *this;
        }

        /** Frees the object. */
        ~Owned() { Free(p_); }

        /** Gives the C object, for the C functions.
         *
         * @return  It; nullptr once moved from. */
        T* get() const noexcept { return p_; }

protected:
        /** Holds an object.
         *
         * @param p  The object, which this frees. */
        explicit Owned(T* p) noexcept : p_(p) {}

private:
        /* The object, or nullptr. */
        T* p_;
};

/* A mission: its XTCE documents read and resolved, which its streams
 * keep alive while they exist. */
class Mission : public Owned<xtce_dyn_mission, xtce_dyn_mission_free> {
public:
        /** Reads and resolves a mission from documents in memory.
         *
         * @param docs     The documents, in the order they build on one
         *                 another.
         * @param resolve  A --resolve-open value, or nullptr for the
         *                 defaults.
         * @return         The mission, or why it couldn't be read. */
        static Result<Mission> make(std::span<const std::string_view> docs,
                                    const char* resolve = nullptr) {
                std::vector<xtce_bytes_ref> refs;
                for (std::string_view d : docs)
                        refs.push_back(XTCE_REF0(d.data(), d.size()));
                /* The library's slices point somewhere, even when empty. */
                xtce_bytes_ref none = XTCE_REF("", 0);
                const xtce_bytes_ref* p = refs.empty() ? &none : refs.data();
                xtce_dyn_mission* m = nullptr;
                xtce_parse_error why{};
                xtce_dyn_result r =
                        resolve == nullptr
                                ? xtce_dyn_mission_read(p, refs.size(), &m,
                                                        &why)
                                : xtce_dyn_mission_read_resolved(
                                          p, refs.size(), resolve, &m, &why);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r, why.message));
                return Mission(m);
        }

        /** Gives the mission's top SpaceSystem.
         *
         * @return  Its handle. */
        xtce_dyn_space top() const noexcept { return xtce_dyn_top(get()); }

        /** Gives the mission's digest, as xtce-digest computes it.
         *
         * @return  Its 16 bytes. */
        std::array<std::uint8_t, 16> digest() const noexcept {
                std::array<std::uint8_t, 16> d{};
                xtce_dyn_mission_digest(get(), d.data());
                return d;
        }

        /** Looks a SpaceSystem up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The path.
         * @return      Its handle, or why there is none. */
        Result<xtce_dyn_space> space_system(xtce_dyn_space base,
                                            const char* path) const {
                return look<xtce_dyn_space>(
                        [&](xtce_dyn_space* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_space_system(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Looks a container up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The path.
         * @return      Its handle, or why there is none. */
        Result<xtce_dyn_node> container(xtce_dyn_space base,
                                        const char* path) const {
                return look<xtce_dyn_node>(
                        [&](xtce_dyn_node* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_container(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Looks a meta-command up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The path.
         * @return      Its handle, or why there is none. */
        Result<xtce_dyn_node> meta_command(xtce_dyn_space base,
                                           const char* path) const {
                return look<xtce_dyn_node>(
                        [&](xtce_dyn_node* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_meta_command(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Looks a parameter's slot up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The path, to a scalar.
         * @return      Its slot, or why there is none. */
        Result<xtce_dyn_slot> parameter(xtce_dyn_space base,
                                        const char* path) const {
                return look<xtce_dyn_slot>(
                        [&](xtce_dyn_slot* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_parameter(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Looks the slots of a parameter's whole value up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The path.
         * @return      Its slots, or why there are none. */
        Result<xtce_dyn_slots> parameter_slots(xtce_dyn_space base,
                                               const char* path) const {
                return look<xtce_dyn_slots>(
                        [&](xtce_dyn_slots* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_parameter_slots(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Looks an argument's slot of a meta-command up.
         *
         * @param n     The meta-command.
         * @param name  The argument's name, to a scalar.
         * @return      Its slot, or why there is none. */
        Result<xtce_dyn_slot> argument(xtce_dyn_node n,
                                       const char* name) const {
                return look<xtce_dyn_slot>(
                        [&](xtce_dyn_slot* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_argument(
                                        get(), n, name, o, w, room, l);
                        });
        }

        /** Looks the slots of an argument's whole value up.
         *
         * @param n     The meta-command.
         * @param name  The argument's name.
         * @return      Its slots, or why there are none. */
        Result<xtce_dyn_slots> argument_slots(xtce_dyn_node n,
                                              const char* name) const {
                return look<xtce_dyn_slots>(
                        [&](xtce_dyn_slots* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_argument_slots(
                                        get(), n, name, o, w, room, l);
                        });
        }

        /** Looks the slot of an entry of a node up by its name.
         *
         * @param n     The container or meta-command.
         * @param name  The entry's name, to a scalar.
         * @return      Its slot, or why there is none. */
        Result<xtce_dyn_slot> entry(xtce_dyn_node n, const char* name) const {
                return look<xtce_dyn_slot>(
                        [&](xtce_dyn_slot* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_entry(
                                        get(), n, name, o, w, room, l);
                        });
        }

        /** Looks the slots of an entry's whole value up by its name.
         *
         * @param n     The container or meta-command.
         * @param name  The entry's name.
         * @return      Its slots, or why there are none. */
        Result<xtce_dyn_slots> entry_slots(xtce_dyn_node n,
                                           const char* name) const {
                return look<xtce_dyn_slots>(
                        [&](xtce_dyn_slots* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_entry_slots(
                                        get(), n, name, o, w, room, l);
                        });
        }

        /** Looks a parameter type up from a base.
         *
         * @param base  The SpaceSystem the path is relative to.
         * @param path  The type's path.
         * @return      The type, or why there is none. */
        Result<xtce_dyn_type> parameter_type(xtce_dyn_space base,
                                             const char* path) const {
                return look<xtce_dyn_type>(
                        [&](xtce_dyn_type* o, char* w, std::size_t room,
                            std::size_t* l) {
                                return xtce_dyn_parameter_type(
                                        get(), base, path, o, w, room, l);
                        });
        }

        /** Gives a slot's type.
         *
         * @param s  The slot.
         * @return   Its type, or why there is none. */
        Result<xtce_dyn_type> slot_type(xtce_dyn_slot s) const {
                xtce_dyn_type h{};
                return check(xtce_dyn_slot_type(get(), s, &h), std::move(h));
        }

        /** Gives a SpaceSystem's path.
         *
         * @param h  The SpaceSystem.
         * @return   Its path; empty for a handle that isn't the mission's. */
        std::string path_of(xtce_dyn_space h) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_path_of_space(get(), h, b, n);
                });
        }

        /** Gives a container's or meta-command's path.
         *
         * @param h  The node.
         * @return   Its path; empty for a handle that isn't the mission's. */
        std::string path_of(xtce_dyn_node h) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_path_of_node(get(), h, b, n);
                });
        }

        /** Gives a slot's path.
         *
         * @param h  The slot.
         * @return   Its path; empty for a handle that isn't the mission's. */
        std::string path_of(xtce_dyn_slot h) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_path_of_slot(get(), h, b, n);
                });
        }

        /** Gives the kind of a slot's type: int, float, enum, bool,
         * string, binary or time.
         *
         * @param h  The slot.
         * @return   The kind; empty for a handle that isn't the mission's. */
        std::string kind(xtce_dyn_slot h) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_slot_kind(get(), h, b, n);
                });
        }

        /** Gives a type's kind, as kind() of a slot does.
         *
         * @param h  The type.
         * @return   The kind; empty for a handle that isn't the mission's. */
        std::string kind(xtce_dyn_type h) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_type_kind(get(), h, b, n);
                });
        }

        /** Says whether a type is calibrated.
         *
         * @param h  The type.
         * @return   Whether it is. */
        bool calibrated(xtce_dyn_type h) const noexcept {
                return xtce_dyn_type_calibrated(get(), h);
        }

        /** Gives how many labels an enumerated type has.
         *
         * @param h  The type.
         * @return   The count; 0 for another type. */
        std::size_t label_count(xtce_dyn_type h) const noexcept {
                return xtce_dyn_type_label_count(get(), h);
        }

        /* One label of an enumerated type. */
        struct Label {
                /* The label. */
                std::string label;
                /* Its value. */
                std::int64_t value;
        };

        /** Gives one label of an enumerated type.
         *
         * @param h  The type.
         * @param i  The label's place.
         * @return   The label, or nothing if there is no such label. */
        std::optional<Label> label(xtce_dyn_type h, std::size_t i) const {
                if (i >= label_count(h)) return std::nullopt;
                Label l{{}, 0};
                l.label = text([&](char* b, std::size_t n) {
                        return xtce_dyn_type_label(get(), h, i, b, n,
                                                   &l.value);
                });
                return l;
        }

        /** Says whether a container is abstract.
         *
         * @param h  The container or meta-command.
         * @return   Whether it is. */
        bool is_abstract(xtce_dyn_node h) const noexcept {
                return xtce_dyn_is_abstract(get(), h);
        }

        /** Gives the most bytes a packet of a node takes.
         *
         * @param h  The container or meta-command.
         * @return   The bytes, or 0 if there is no bound. */
        std::size_t max_bytes(xtce_dyn_node h) const noexcept {
                return xtce_dyn_max_bytes(get(), h);
        }

        /** Gives how many scalars a value of a type has.
         *
         * @param h  The type.
         * @return   The count, or nothing if it isn't fixed. */
        std::optional<std::size_t> value_count(xtce_dyn_type h) const {
                std::size_t n = 0;
                if (!xtce_dyn_value_count(get(), h, &n)) return std::nullopt;
                return n;
        }

        /** Gives the most bytes a value of a type takes.
         *
         * @param h  The type.
         * @return   The bytes, or nothing if there is no bound. */
        std::optional<std::size_t> max_encoded_bytes(xtce_dyn_type h) const {
                std::size_t n = 0;
                if (!xtce_dyn_max_encoded_bytes(get(), h, &n))
                        return std::nullopt;
                return n;
        }

        /* One scalar of a value of a type. */
        struct Scalar {
                /* Its path within the value. */
                std::string path;
                /* Its type. */
                xtce_dyn_type type;
        };

        /** Gives one scalar of a value of a type.
         *
         * @param h  The type.
         * @param i  The scalar's place.
         * @return   The scalar, or why there is none. */
        Result<Scalar> value_type(xtce_dyn_type h, std::size_t i) const {
                Scalar s{{}, {}};
                std::size_t len = 0;
                xtce_dyn_result r = xtce_dyn_value_type(get(), h, i, &s.type,
                                                        nullptr, 0, &len);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                s.path.resize(len);
                r = xtce_dyn_value_type(get(), h, i, nullptr, s.path.data(),
                                        len + 1, nullptr);
                return check(r, std::move(s));
        }

        /** Gives how many algorithms the mission's packets need functions
         * for.
         *
         * @return  The count. */
        std::size_t algorithm_count() const noexcept {
                return xtce_dyn_algorithm_count(get());
        }

        /* One algorithm the mission's packets need a function for. */
        struct Algorithm {
                /* Its name. */
                std::string name;
                /* The kind of function it needs, such as criterion. */
                std::string kind;
                /* Whether its function is set. */
                bool set;
        };

        /** Gives one algorithm the mission's packets need a function for.
         *
         * @param i  Its place in the list.
         * @return   The algorithm, or why there is none. */
        Result<Algorithm> algorithm(std::size_t i) const {
                Algorithm a{{}, {}, false};
                std::size_t nl = 0, kl = 0;
                // Measured first, as snprintf does, then written.
                xtce_dyn_result r = xtce_dyn_algorithm(
                        get(), i, nullptr, 0, &nl, nullptr, 0, &kl, nullptr);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                a.name.resize(nl);
                a.kind.resize(kl);
                r = xtce_dyn_algorithm(get(), i, a.name.data(), nl + 1,
                                       nullptr, a.kind.data(), kl + 1,
                                       nullptr, &a.set);
                return check(r, std::move(a));
        }

        /** Sets the function of a boolean MathAlgorithm of a criterion.
         *
         * @param name  The algorithm's qualified name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx` once the mission no longer needs
         *              it, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_criterion(const char* name, xtce_dyn_criterion_fn f,
                                   void* ctx = nullptr,
                                   xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_criterion(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a MathAlgorithm of several outputs.
         *
         * @param name  The algorithm's qualified name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_outputs(const char* name, xtce_dyn_outputs_fn f,
                                 void* ctx = nullptr,
                                 xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_outputs(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of an alarm's algorithm.
         *
         * @param name  The algorithm's qualified name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_alarm(const char* name, xtce_dyn_alarm_fn f,
                               void* ctx = nullptr,
                               xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_alarm(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a custom checksum.
         *
         * @param name  The algorithm's qualified name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_checksum(const char* name, xtce_dyn_checksum_fn f,
                                  void* ctx = nullptr,
                                  xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_checksum(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a FromBinaryTransformAlgorithm.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_binary_from(const char* name,
                                     xtce_dyn_binary_from_fn f,
                                     void* ctx = nullptr,
                                     xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_binary_from(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a ToBinaryTransformAlgorithm.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_binary_to(const char* name, xtce_dyn_binary_to_fn f,
                                   void* ctx = nullptr,
                                   xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_binary_to(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function that decodes a time of a custom encoding.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_time_from(const char* name, xtce_dyn_time_from_fn f,
                                   void* ctx = nullptr,
                                   xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_time_from(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function that encodes a time of a custom encoding.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_time_to(const char* name, xtce_dyn_time_to_fn f,
                                 void* ctx = nullptr,
                                 xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_time_to(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a CustomStream's DecodingAlgorithm, which
         * gives what it decodes to xtce_dyn_emit.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_stream_decode(const char* name,
                                       xtce_dyn_stream_decode_fn f,
                                       void* ctx = nullptr,
                                       xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_stream_decode(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Sets the function of a stream's InvertAlgorithm.
         *
         * @param name  The algorithm's name.
         * @param f     The function.
         * @param ctx   What `f` is given first.
         * @param free  What frees `ctx`, or nullptr.
         * @return      Nothing, or why it couldn't be set. */
        Result<void> set_bit_invert(const char* name,
                                    xtce_dyn_bit_invert_fn f,
                                    void* ctx = nullptr,
                                    xtce_dyn_free_fn free = nullptr) {
                return said([&](char* w, std::size_t c, std::size_t* l) {
                        return xtce_dyn_set_bit_invert(get(), name, f, ctx,
                                free, w, c, l);
                });
        }

        /** Gives how many streams the mission has.
         *
         * @return  The count. */
        std::size_t stream_count() const noexcept {
                return xtce_dyn_stream_count(get());
        }

        /** Gives one stream's qualified name.
         *
         * @param i  Its place in the list.
         * @return   The name; empty past the end. */
        std::string stream_name(std::size_t i) const {
                return text([&](char* b, std::size_t n) {
                        return xtce_dyn_stream_name(get(), i, b, n);
                });
        }

        /** Gives the container each frame of a stream is.
         *
         * @param path  The stream's qualified name.
         * @return      The container, nothing for a CustomStream, or why
         *              there is no such stream. */
        Result<std::optional<xtce_dyn_node>> stream_container(
                const char* path) const {
                return look<std::optional<xtce_dyn_node>>(
                        [&](std::optional<xtce_dyn_node>* o, char* w,
                            std::size_t room, std::size_t* l) {
                                xtce_dyn_node c{};
                                bool is = false;
                                xtce_dyn_result r = xtce_dyn_stream_container(
                                        get(), path, &c, &is, w, room, l);
                                if (is) *o = c;
                                return r;
                        });
        }

        /** Writes why a call given this mission failed, as Error::describe
         * does, naming the field or node it is about.
         *
         * @param e  The error.
         * @return   The message. */
        std::string message(const Error& e) const { return e.message(this); }

private:
        /** Holds a mission.
         *
         * @param m  The mission, which this frees. */
        explicit Mission(xtce_dyn_mission* m) noexcept : Owned(m) {}

};

inline std::size_t Error::describe(char* buf, std::size_t len,
                                   const Mission* m) const noexcept {
        return xtce_dyn_describe(&r_, m == nullptr ? nullptr : m->get(), buf,
                                 len);
}

/* A packet decoded and not yet committed. */
class Scratch : public Owned<xtce_dyn_scratch, xtce_dyn_scratch_free> {
public:
        /** Makes a scratch, which unpacking decodes a packet into.
         *
         * @param m  The mission.
         * @return   The scratch, or why it couldn't be made. */
        static Result<Scratch> make(const Mission& m) {
                xtce_dyn_scratch* s = nullptr;
                xtce_dyn_result r = xtce_dyn_scratch_new(m.get(), &s);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                return Scratch(s);
        }

private:
        /** Holds a scratch.
         *
         * @param s  The scratch, which this frees. */
        explicit Scratch(xtce_dyn_scratch* s) noexcept : Owned(s) {}
};

/* The current value of every slot of a mission. */
class Store : public Owned<xtce_dyn_store, xtce_dyn_store_free> {
public:
        /** Makes a store of a mission's values, with no value set, with the
         * room packing and getting values need, so that neither allocates.
         *
         * @param m  The mission.
         * @return   The store, or why it couldn't be made. */
        static Result<Store> make(const Mission& m) {
                xtce_dyn_store* s = nullptr;
                xtce_dyn_result r = xtce_dyn_store_new(m.get(), &s);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                return Store(s);
        }

        /** Commits a scratch's values.
         *
         * @param s  The scratch, unpacked into.
         * @return   Nothing, or why they couldn't be. */
        Result<void> commit(const Scratch& s) {
                return check(xtce_dyn_commit(get(), s.get()));
        }

        /** Gives a slot's engineering value.
         *
         * @param m  The mission.
         * @param h  The slot.
         * @return   The value, whose bytes are the store's until it next
         *           changes; nothing if it has none; or why it can't be
         *           given. */
        Result<std::optional<xtce_dyn_datum>> get(const Mission& m,
                                                  xtce_dyn_slot h) {
                return value(m, h, false);
        }

        /** Gives a slot's raw value, as get() gives its engineering one.
         *
         * @param m  The mission.
         * @param h  The slot.
         * @return   The value, nothing, or why it can't be given. */
        Result<std::optional<xtce_dyn_datum>> get_raw(const Mission& m,
                                                      xtce_dyn_slot h) {
                return value(m, h, true);
        }

        /** Sets a slot's engineering value.
         *
         * @param m  The mission.
         * @param h  The slot.
         * @param d  The value.
         * @return   Nothing, or why it can't be the slot's. */
        Result<void> set(const Mission& m, xtce_dyn_slot h,
                         const xtce_dyn_datum& d) {
                return check(xtce_dyn_store_set(m.get(), get(), h, &d));
        }

        /** Sets a slot's raw value.
         *
         * @param m  The mission.
         * @param h  The slot.
         * @param d  The value.
         * @return   Nothing, or why it can't be the slot's. */
        Result<void> set_raw(const Mission& m, xtce_dyn_slot h,
                             const xtce_dyn_datum& d) {
                return check(xtce_dyn_store_set_raw(m.get(), get(), h, &d));
        }

        /** Clears a slot's value.
         *
         * @param m  The mission.
         * @param h  The slot. */
        void clear(const Mission& m, xtce_dyn_slot h) {
                xtce_dyn_store_clear(m.get(), get(), h);
        }

        using Owned::get;

private:
        /** Holds a store.
         *
         * @param s  The store, which this frees. */
        explicit Store(xtce_dyn_store* s) noexcept : Owned(s) {}

        /** Gives a slot's value.
         *
         * @param m    The mission.
         * @param h    The slot.
         * @param raw  Whether to give its raw value.
         * @return     The value, nothing, or why it can't be given. */
        Result<std::optional<xtce_dyn_datum>> value(const Mission& m,
                                                    xtce_dyn_slot h,
                                                    bool raw) {
                xtce_dyn_datum d = xtce_dyn_int_datum(0);
                bool has = false;
                xtce_dyn_result r =
                        raw ? xtce_dyn_store_get_raw(m.get(), get(), h, &d,
                                                     &has)
                            : xtce_dyn_store_get(m.get(), get(), h, &d, &has);
                std::optional<xtce_dyn_datum> o;
                if (has) o = d;
                return check(r, std::move(o));
        }
};

/* The alarm state that change ranges and minimum violations count. */
class Monitor : public Owned<xtce_dyn_monitor, xtce_dyn_monitor_free> {
public:
        /** Makes a monitor.
         *
         * @param m  The mission.
         * @return   The monitor, or why it couldn't be made. */
        static Result<Monitor> make(const Mission& m) {
                xtce_dyn_monitor* p = nullptr;
                xtce_dyn_result r = xtce_dyn_monitor_new(m.get(), &p);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                return Monitor(p);
        }

private:
        /** Holds a monitor.
         *
         * @param p  The monitor, which this frees. */
        explicit Monitor(xtce_dyn_monitor* p) noexcept : Owned(p) {}
};

/* A stream's frame synchronizer, which keeps its mission alive. */
class Deframer : public Owned<xtce_dyn_deframer, xtce_dyn_deframer_free> {
public:
        /** Makes a stream's frame synchronizer; the functions of the
         * stream's algorithms must be set first.
         *
         * @param m     The mission.
         * @param path  The stream's qualified name.
         * @return      The stream, or why it couldn't be made. */
        static Result<Deframer> make(const Mission& m, const char* path) {
                auto d = look<xtce_dyn_deframer*>(
                        [&](xtce_dyn_deframer** o, char* w,
                            std::size_t room, std::size_t* l) {
                                return xtce_dyn_stream(m.get(), path, o, w,
                                                       room, l);
                        });
                if (!d) return std::unexpected(std::move(d.error()));
                return Deframer(*d);
        }

        /** Takes the stream's next bytes, calling a function with each
         * frame they complete, without allocating.
         *
         * @param data  The bytes, in the order they arrive.
         * @param f     Called with each frame, a std::span of its bytes. */
        template <class F>
        void push(std::span<const std::uint8_t> data, F&& f) {
                using Fn = std::remove_reference_t<F>;
                xtce_dyn_deframer_push(
                        get(), data.data(), data.size(),
                        [](void* ctx, const std::uint8_t* fr, std::size_t n) {
                                (*static_cast<Fn*>(ctx))(
                                        std::span<const std::uint8_t>(fr, n));
                        },
                        const_cast<void*>(static_cast<const void*>(&f)));
        }

private:
        /** Holds a stream.
         *
         * @param d  The stream, which this frees. */
        explicit Deframer(xtce_dyn_deframer* d) noexcept : Owned(d) {}
};

/* Storage for encoding and decoding lone values of one type. */
class ValueSpace
        : public Owned<xtce_dyn_value_space, xtce_dyn_value_space_free> {
public:
        /** Makes storage for encoding and decoding values of a type.
         *
         * @param m  The mission.
         * @param h  The type.
         * @return   The storage, or why it couldn't be made. */
        static Result<ValueSpace> make(const Mission& m, xtce_dyn_type h) {
                xtce_dyn_value_space* s = nullptr;
                xtce_dyn_result r = xtce_dyn_value_space_new(m.get(), h, &s);
                if (r.status != XTCE_DYN_STATUS_OK)
                        return std::unexpected(Error(r));
                return ValueSpace(s);
        }

private:
        /** Holds storage.
         *
         * @param s  The storage, which this frees. */
        explicit ValueSpace(xtce_dyn_value_space* s) noexcept : Owned(s) {}
};

/* What measure() makes of a packet's first bytes. */
struct Measured {
        /* An XTCE_DYN_MEASURED_ constant. */
        xtce_dyn_measured what;
        /* The bytes more needed (NEED) or the packet's length (LENGTH). */
        std::size_t count;
};

/** Unpacks a packet of a container or meta-command into a scratch.
 *
 * @param m        The mission.
 * @param n        The container or meta-command.
 * @param data     The packet.
 * @param scratch  Where its values go.
 * @return         The node it turned out to be, or why it didn't unpack. */
inline Result<xtce_dyn_node> unpack(const Mission& m, xtce_dyn_node n,
                                    std::span<const std::uint8_t> data,
                                    Scratch& scratch) {
        xtce_dyn_node got{};
        return check(xtce_dyn_unpack(m.get(), n, data.data(), data.size(),
                                     scratch.get(), &got),
                     std::move(got));
}

/** Measures a packet of a container from its first bytes.
 *
 * @param m        The mission.
 * @param n        The container.
 * @param data     The bytes so far.
 * @param scratch  Working space.
 * @return         What they make, or why they couldn't be measured. */
inline Result<Measured> measure(const Mission& m, xtce_dyn_node n,
                                std::span<const std::uint8_t> data,
                                Scratch& scratch) {
        Measured got{XTCE_DYN_MEASURED_NOT, 0};
        return check(xtce_dyn_measure(m.get(), n, data.data(), data.size(),
                                      scratch.get(), &got.what, &got.count),
                     std::move(got));
}

/** Packs a packet of a container or meta-command from a store's values.
 *
 * @param m  The mission.
 * @param n  The container or meta-command.
 * @param s  The store.
 * @return   The packet's bytes, the store's until it is next packed with,
 *           or why it didn't pack. */
inline Result<std::span<const std::uint8_t>> pack(const Mission& m,
                                                  xtce_dyn_node n, Store& s) {
        xtce_bytes_ref out;
        xtce_dyn_result r = xtce_dyn_pack(m.get(), n, s.get(), &out);
        return check(r, std::span<const std::uint8_t>(out.ptr, out.len));
}

/** Gives the alarm level of each field of the packet last unpacked into a
 * scratch.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each field's name and level, an
 *                 xtce_pk_level or -1 if it has no value.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> alarms(const Mission& m, const Scratch& scratch, F&& f) {
        using Fn = std::remove_reference_t<F>;
        return check(xtce_dyn_alarms(
                m.get(), scratch.get(),
                [](void* ctx, const char* name, std::size_t len, int level) {
                        (*static_cast<Fn*>(ctx))(std::string_view(name, len),
                                                 level);
                },
                const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives the alarm level of each field of the packet last unpacked into a
 * scratch, counting change ranges and minimum violations in a monitor.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param mon      The monitor.
 * @param t        The packet's time, in seconds.
 * @param f        Called with each field's name and level.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> monitor_alarms(const Mission& m, const Scratch& scratch,
                            Monitor& mon, double t, F&& f) {
        using Fn = std::remove_reference_t<F>;
        return check(xtce_dyn_monitor_alarms(
                m.get(), scratch.get(), mon.get(), t,
                [](void* ctx, const char* name, std::size_t len, int level) {
                        (*static_cast<Fn*>(ctx))(std::string_view(name, len),
                                                 level);
                },
                const_cast<void*>(static_cast<const void*>(&f))));
}

/** Gives each output of the MathAlgorithms of the packet last unpacked
 * into a scratch.
 *
 * @param m        The mission.
 * @param scratch  The scratch.
 * @param f        Called with each output's name and value, nothing if
 *                 it has none.
 * @return         Nothing, or why they couldn't be given. */
template <class F>
Result<void> derived(const Mission& m, const Scratch& scratch, F&& f) {
        using Fn = std::remove_reference_t<F>;
        return check(xtce_dyn_derived(
                m.get(), scratch.get(),
                [](void* ctx, const char* name, std::size_t len, bool present,
                   double value) {
                        std::optional<double> v;
                        if (present) v = value;
                        (*static_cast<Fn*>(ctx))(std::string_view(name, len),
                                                 v);
                },
                const_cast<void*>(static_cast<const void*>(&f))));
}

/** Encodes a value of a type from its scalars.
 *
 * @param m       The mission.
 * @param h       The type.
 * @param s       Storage made for the type.
 * @param values  The scalars, in the order value_type() lists them.
 * @param out     Where the bytes go.
 * @return        The bytes written, or why the value didn't encode. */
inline Result<std::size_t> encode(const Mission& m, xtce_dyn_type h,
                                  ValueSpace& s,
                                  std::span<const xtce_dyn_datum> values,
                                  std::span<std::uint8_t> out) {
        std::size_t n = 0;
        return check(xtce_dyn_encode(m.get(), h, s.get(), values.data(),
                                     values.size(), out.data(), out.size(),
                                     &n),
                     std::move(n));
}

/** Decodes a value of a type into its scalars.
 *
 * @param m     The mission.
 * @param h     The type.
 * @param s     Storage made for the type, whose the bytes the scalars give
 *              are until it is next used.
 * @param data  The bytes, the value first.
 * @param out   Where the scalars go, as many as the type has.
 * @return      The bytes the value took, or why it didn't decode. */
inline Result<std::size_t> decode(const Mission& m, xtce_dyn_type h,
                                  ValueSpace& s,
                                  std::span<const std::uint8_t> data,
                                  std::span<xtce_dyn_datum> out) {
        std::size_t n = 0;
        return check(xtce_dyn_decode(m.get(), h, s.get(), data.data(),
                                     data.size(), out.data(), out.size(), &n),
                     std::move(n));
}

}  // namespace tcsxtce

#endif /* TCSXTCE_HPP */
