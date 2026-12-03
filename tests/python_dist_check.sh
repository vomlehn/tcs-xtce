#!/bin/sh
# Checks the Python distributions that `make python-dist` builds.
#
#   1. tcsxtce-parse's wheel and sdist hold
#      python/tcsxtce_parse/generated.py, which is not in git, its sdist
#      the generated Rust its extension module is built from, and its
#      wheel the module and py.typed; tcsxtce's wheel holds the packet
#      runtime, its extension module and its py.typed, and its sdist the
#      Rust the module is built from, and tcsxtce-parse's wheel holds none
#      of them, nor the parser, which is Rust alone, nor the binding's
#      generator; each wheel holds both licence files, as files.
#   2. Installed in a fresh virtual environment, with nothing from the
#      repository on the path, tcsxtce-parse is a library and installs no
#      commands, nor can it be run as a module; it reads the demo mission
#      through the tcsxtce-parse crate, its extension module, into a tree
#      and with typed callbacks, and writes it back unchanged; the Python
#      the parser, the tcs-xtce command, generates for the demo mission
#      decodes a packet with the installed runtime; tcsccsds encodes and
#      decodes a time.
#   3. The installed digest module gives the demo mission the digest the
#      repository's own copy does.
#
# Nothing is downloaded: the wheels are installed from dist/ alone.
#
# Usage: tests/python_dist_check.sh DIST_DIR TCS_XTCE
#   where TCS_XTCE is the parser, rust/target/release/tcs-xtce
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
dist=$(cd "$1" && pwd)
tcs_xtce=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
wheel=$(ls "$dist"/tcsxtce_parse-*.whl)
sdist=$(ls "$dist"/tcsxtce_parse-*.tar.gz)
rt_wheel=$(ls "$dist"/tcsxtce-*.whl)
rt_sdist=$(ls "$dist"/tcsxtce-*.tar.gz)
ccsds_wheel=$(ls "$dist"/tcsccsds-*.whl)
demo=$top/tests/mission/demo.xtce
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Says what is wrong with the package, and stops.
fail() {
    echo "python_dist_check: $*" >&2
    exit 1
}

# Prints the size of the licence file a wheel holds, 0 if none.
#   $1  the wheel
#   $2  the licence file's name
licence_size() {
    python3 - "$1" "$2" <<'PY'
import sys
import zipfile

held = [i for i in zipfile.ZipFile(sys.argv[1]).infolist()
        if i.filename.endswith("/licenses/" + sys.argv[2])]
print(held[0].file_size if held else 0)
PY
}

python3 -m zipfile -l "$wheel" > "$work/wheel.txt"
grep -q 'tcsxtce_parse/generated.py' "$work/wheel.txt" ||
    fail "the wheel has no tcsxtce_parse/generated.py: run make generate" \
        "first"
grep -q 'tcsxtce_parse/py.typed' "$work/wheel.txt" ||
    fail "the wheel has no tcsxtce_parse/py.typed"
if grep -q '^tcsxtce/' "$work/wheel.txt"; then
    fail "tcsxtce-parse's wheel holds tcsxtce, which is a distribution of" \
        "its own"
fi
if grep -q 'tcs_xtce/\|__main__\.py' "$work/wheel.txt"; then
    fail "tcsxtce-parse's wheel holds a Python parser or generator; the" \
        "parser and the generator are Rust alone"
fi
tar tzf "$sdist" | grep -q 'python/tcsxtce_parse/generated.py$' ||
    fail "the sdist has no python/tcsxtce_parse/generated.py"
tar tzf "$sdist" | grep -q 'rust/tcsxtce-parse-python/src/generated.rs$' ||
    fail "the sdist has no rust/tcsxtce-parse-python/src/generated.rs"
grep -q 'tcsxtce_parse/_native\.abi3\.so' "$work/wheel.txt" ||
    fail "the wheel has no tcsxtce_parse/_native.abi3.so, its extension" \
        "module"
python3 -m zipfile -l "$rt_wheel" > "$work/rt-wheel.txt"
grep -q 'tcsxtce/packet.py' "$work/rt-wheel.txt" ||
    fail "tcsxtce's wheel has no tcsxtce/packet.py, the packet runtime"
grep -q 'tcsxtce/py.typed' "$work/rt-wheel.txt" ||
    fail "tcsxtce's wheel has no tcsxtce/py.typed"
grep -q 'tcsxtce/_native\.abi3\.so' "$work/rt-wheel.txt" ||
    fail "tcsxtce's wheel has no tcsxtce/_native.abi3.so, its extension" \
        "module"
if grep -q 'tcsxtce_parse/' "$work/rt-wheel.txt"; then
    fail "tcsxtce's wheel holds tcsxtce_parse, which is tcsxtce-parse's"
fi
tar tzf "$rt_sdist" | grep -q 'rust/tcsxtce-python/src/lib\.rs$' ||
    fail "tcsxtce's sdist has no rust/tcsxtce-python/src/lib.rs"
tar tzf "$rt_sdist" | grep -q 'rust/tcsxtce/src/packet\.rs$' ||
    fail "tcsxtce's sdist has no rust/tcsxtce/src/packet.rs, the runtime"
# A link that setuptools copied as a link would be a few bytes, naming a
# file the wheel does not have.
for w in "$wheel" "$rt_wheel" "$ccsds_wheel"; do
    for licence in LICENSE-APACHE LICENSE-MIT; do
        [ "$(licence_size "$w" "$licence")" -gt 100 ] ||
            fail "$(basename "$w") has no $licence, or only a link to it"
    done
done

python3 -m venv "$work/venv"
# tcsxtce-parse brings tcsxtce, which it depends on, from dist/.
"$work/venv/bin/pip" install -q --no-index --find-links "$dist" \
    "$wheel" "$ccsds_wheel"

# From outside the repository, so that only what was installed is found.
cd "$work"
bin=$work/venv/bin
# A library: only modules, nothing on PATH.
for cmd in tcs-xtce xtce-digest; do
    [ ! -e "$bin/$cmd" ] ||
        fail "the wheels install a $cmd command; they are libraries"
done
"$bin/python" - "$demo" <<'EOF'
import sys

from tcsxtce_parse import Document
from tcsxtce_parse.handler import parse_file


class Names:
    def __init__(self):
        self.names = []

    def space_system_type(self, s):
        self.names.append(s.name)


doc = Document.from_file(sys.argv[1])
assert doc.root.name == "Demo", doc.root.name
assert Document.from_bytes(doc.to_bytes()).root == doc.root
names = Names()
assert parse_file(sys.argv[1], names) == doc.root
assert names.names[-1] == "Demo", names.names
EOF
if "$bin/python" -m tcsxtce_parse > /dev/null 2>&1; then
    fail "tcsxtce_parse runs as a module; the parser is the tcs-xtce command"
fi
"$tcs_xtce" "$demo" demo.py --lang python 2> /dev/null
"$bin/python" - <<'EOF'
import demo

packet = demo.CCSDSPacketKind.decode(
    bytes.fromhex("0864c02a001201a04e2805dc040302013fc00000fffe8050fc"))
assert type(packet).__name__ == "Housekeeping", packet
assert packet.seq_count == 42, packet
EOF
"$bin/python" - <<'EOF'
from tcsccsds.time import Cds, CdsTime, Epoch, SubMs, decode_cds_exact

layout = Cds(True, SubMs.PICO, Epoch.AGENCY)
t = CdsTime(0x123456, 86399999, 999999999)
assert decode_cds_exact(layout.encode_exact(t)) == (12, t)
EOF

digest='import sys; from tcsxtce_parse.digest import digest_file
print(digest_file(sys.argv[1]))'
installed=$("$bin/python" -c "$digest" "$demo")
ours=$(cd "$top/python" && python3 -c "$digest" "$demo")
[ "$installed" = "$ours" ] ||
    fail "the digest is $installed installed and $ours in the repository"

echo "python_dist_check: $(basename "$wheel"), $(basename "$rt_wheel")" \
    "and $(basename "$ccsds_wheel") install, generate, decode and keep" \
    "time"
