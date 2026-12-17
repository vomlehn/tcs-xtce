#!/bin/sh
# Checks that cpp/Makefile relinks a C program when the library it links
# changes, and only then.  It builds cpp's int128_test into a directory of
# its own, through a stand-in for cargo that runs cargo and then adds to
# its copy of libtcsxtce a small member defining a variable whose name
# RELINK_MARK gives: the same mark gives the same library, another mark a
# changed one.  The program must not be relinked when the library is
# unchanged, and must be relinked when it has changed.
#
# usage: tests/cpp-relink-check.sh
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
real_cargo=$(command -v "${CARGO:-cargo}")
cc=${CC:-cc}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
out=$tmp/out
build=$tmp/build
program=$build/int128_test
stamp=$tmp/stamp
mkdir -p "$out"

# The stand-in for cargo, run by cpp/Makefile from rust/.  cpp/Makefile
# reads the libraries from its CARGO_OUT, which is set to $out below.
cat >"$tmp/cargo" <<EOF
#!/bin/sh
set -eu
"$real_cargo" "\$@" --quiet
from=\${CARGO_TARGET_DIR:-\$PWD/target}/c
cp "\$from/libtcsxtce_c.a" "\$from/libtcsxtce_c.so" "$out/"
printf 'int tcs_relink_mark_%s;\n' "\$RELINK_MARK" >"$tmp/mark.c"
"$cc" -c "$tmp/mark.c" -o "$tmp/mark.o"
ar rcD "$out/libtcsxtce_c.a" "$tmp/mark.o"
EOF
chmod +x "$tmp/cargo"

# build MARK
#   Builds the program with the library RELINK_MARK=MARK gives.
build() {
    RELINK_MARK=$1 make -s -C "$top/cpp" CARGO="$tmp/cargo" \
        CARGO_OUT="$out" BUILD="$build" "$program" >/dev/null
}

# relinked
#   Says whether the program was written after the stamp was.
relinked() {
    [ -n "$(find "$program" -newer "$stamp")" ]
}

build 1
touch "$stamp"
build 1
if relinked; then
    echo "cpp-relink-check: make relinked $program though libtcsxtce" \
        "hadn't changed; cpp/Makefile's library rule must leave the" \
        "library's time as it was when cargo built the same library" >&2
    exit 1
fi
build 2
if ! relinked; then
    echo "cpp-relink-check: make didn't relink $program after libtcsxtce" \
        "changed; in cpp/Makefile the library file must be the target of" \
        "the rule that runs cargo, so that make reads its time again" >&2
    exit 1
fi
echo "cpp-relink-check: a C program is relinked when its library changes," \
    "and only then"
