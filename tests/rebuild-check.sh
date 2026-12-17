#!/bin/sh
# Checks that the Makefiles remake what is built from a library or module
# cargo builds when that changes, and only then: cpp/Makefile relinks a C
# program when libtcsxtce changes, and the top Makefile copies
# tcsxtce_parse's Python module again when cargo builds a changed one,
# whatever source changed, one under rust/tcsxtce/src/flat too, which no
# list of sources in the Makefile gave.
#
# Each is built into a directory of its own through a stand-in for cargo,
# which gives the same library or module for the same RELINK_MARK and a
# changed one for another mark, as cargo does when a source changes.
# What is built from it must not be remade when it is unchanged, and must
# be remade when it has changed.
#
# usage: tests/rebuild-check.sh
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
real_cargo=$(command -v "${CARGO:-cargo}")
cc=${CC:-cc}
tmp=$(mktemp -d)
# The module's name in cargo's output directory, which the stand-in writes
# there and which is taken away at the end.
module=rebuild-check-$$.so
module_dir=${CARGO_TARGET_DIR:-$top/rust/tcsxtce-parse-python/target}/release
trap 'rm -rf "$tmp"; rm -f "$module_dir/$module"' EXIT
out=$tmp/out
stamp=$tmp/stamp
mkdir -p "$out" "$module_dir"

# The stand-in for cargo. Run by cpp/Makefile from rust/, it runs cargo,
# then adds to its copy of libtcsxtce, in $out, which is cpp/Makefile's
# CARGO_OUT below, a member defining a variable that RELINK_MARK names.
# Run by the top Makefile for tcsxtce_parse's module, it writes a module
# that RELINK_MARK gives, under the name the Makefile is given; anything
# else the Makefile builds is left to cargo.
cat >"$tmp/cargo" <<EOF
#!/bin/sh
set -eu
case \$PWD in
*/rust/tcsxtce-parse-python)
    printf 'module %s\n' "\$RELINK_MARK" >"$module_dir/$module"
    exit 0
    ;;
*/rust)
    "$real_cargo" "\$@" --quiet
    ;;
*)
    exec "$real_cargo" "\$@"
    ;;
esac
from=\${CARGO_TARGET_DIR:-\$PWD/target}/c
cp "\$from/libtcsxtce_c.a" "\$from/libtcsxtce_c.so" "$out/"
printf 'int tcs_relink_mark_%s;\n' "\$RELINK_MARK" >"$tmp/mark.c"
"$cc" -c "$tmp/mark.c" -o "$tmp/mark.o"
ar rcD "$out/libtcsxtce_c.a" "$tmp/mark.o"
EOF
chmod +x "$tmp/cargo"

# build_c MARK
#   Builds cpp's int128_test with the library RELINK_MARK=MARK gives.
build_c() {
    RELINK_MARK=$1 make -s -C "$top/cpp" CARGO="$tmp/cargo" \
        CARGO_OUT="$out" BUILD="$tmp/build" "$tmp/build/int128_test" \
        >/dev/null
}

# build_module MARK
#   Builds tcsxtce_parse's module, as $tmp/module.so, with the module
#   RELINK_MARK=MARK gives.
build_module() {
    RELINK_MARK=$1 make -s -C "$top" CARGO="$tmp/cargo" \
        NATIVE="$tmp/module.so" NATIVE_LIB="$module" "$tmp/module.so" \
        >/dev/null
}

# check WHAT BUILD FILE
#   Builds FILE with the function BUILD twice with one mark, then once
#   with another, and fails, saying why, unless FILE is remade the third
#   time only. WHAT names what cargo builds, and the Makefile.
check() {
    $2 1
    touch "$stamp"
    $2 1
    if [ -n "$(find "$3" -newer "$stamp")" ]; then
        echo "rebuild-check: make remade $3 though $1 hadn't changed;" \
            "the rule must leave it as it was when cargo built the same" \
            "one again" >&2
        exit 1
    fi
    $2 2
    if [ -z "$(find "$3" -newer "$stamp")" ]; then
        echo "rebuild-check: make didn't remake $3 after $1 changed; it" \
            "must be the target of the rule that runs cargo, which must" \
            "run every time (FORCE), so that make reads its time again" >&2
        exit 1
    fi
}

check "libtcsxtce (cpp/Makefile)" build_c "$tmp/build/int128_test"
check "tcsxtce_parse's module (the top Makefile)" build_module \
    "$tmp/module.so"
echo "rebuild-check: a C program is relinked, and a Python module copied," \
    "when what cargo builds changes, and only then"
