#!/bin/sh
# Checks that the xtce_bn_ functions of cpp/include/tcsxtce.h, which
# libtcsxtce defines, compute as the bnum crate does: a C program calling
# them, built as C and as C++, runs random cases of every operation on every
# size from tests/bnum_cases.py, and must print what
# rust/examples/bnum_tool.rs, which uses bnum, prints.
#
# usage: tests/bnum_check.sh RUST_TOOL C_TOOL C_AS_CXX_TOOL [COUNT]
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
count=${4:-1500}
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

cd "$top"
python3 tests/bnum_cases.py 1 "$count" >"$out/c.in"

status=0
compare() { # set want got name
    if ! cmp -s "$out/$2" "$out/$3"; then
        echo "MISMATCH: $4 differs from bnum" >&2
        paste -d'|' "$out/$1.in" "$out/$2" "$out/$3" |
            awk -F'|' '$2 != $3' | head -10 >&2
        status=1
    fi
}
"$1" <"$out/c.in" >"$out/c.rust"
"$2" <"$out/c.in" >"$out/c.c"
"$3" <"$out/c.in" >"$out/c.c-as-cxx"
compare c c.rust c.c "tcsxtce.h built as C"
compare c c.rust c.c-as-cxx "tcsxtce.h built as C++"

[ $status -eq 0 ] &&
    echo "bnum_check: $(wc -l <"$out/c.in") cases of the C functions," \
        "built as C and as C++, identical to bnum"
exit $status
