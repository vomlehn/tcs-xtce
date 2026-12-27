#!/bin/sh
# Checks that git merges CHANGELOG.md with the union driver that
# .gitattributes names for it: two branches that each add a different line
# at the same spot under Unreleased merge with no conflict, and both lines
# survive. Without the driver the merge conflicts, and a merge queue leaves
# one of the two branches out of its train.
#
# The merge is made in a temporary repository holding this checkout's
# .gitattributes, with the user's and the system's git configuration left
# out so that no merge setting of theirs decides the result.
#
# usage: tests/changelog-union-check.sh
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM

g() {
	git -C "$tmp" -c user.name=check -c user.email=check@example.invalid \
		-c init.defaultBranch=main "$@"
}

g init -q
cp "$top/.gitattributes" "$tmp/.gitattributes"
printf '%s\n' '# Changelog' '' '## [Unreleased]' '' '### Added' '' \
	'- Old entry.' '' '## [0.1.0] - 2026-01-01' '' '- First.' \
	>"$tmp/CHANGELOG.md"
g add .gitattributes CHANGELOG.md
g commit -q -m base

# Each branch adds its own line in the same place, after the heading.
add() {
	g checkout -q -b "$1" main
	sed -i "s/^### Added\$/### Added\n\n- $2/" "$tmp/CHANGELOG.md"
	g commit -q -a -m "$1"
}
add one 'Entry from branch one.'
add two 'Entry from branch two.'

g checkout -q one
if ! g merge -q --no-edit two >"$tmp/merge.out" 2>&1; then
	cat "$tmp/merge.out" >&2
	echo "changelog-union-check: merging two branches that each add a" \
		"line under Unreleased in CHANGELOG.md conflicted; expected" \
		"the union driver to keep both. Check that .gitattributes" \
		"has the line 'CHANGELOG.md merge=union'." >&2
	exit 1
fi
for line in '- Entry from branch one.' '- Entry from branch two.' \
	'- Old entry.'; do
	if ! grep -qxF -- "$line" "$tmp/CHANGELOG.md"; then
		echo "changelog-union-check: after the merge, CHANGELOG.md" \
			"lacks the line '$line'; expected the union driver to" \
			"keep both branches' lines. It holds:" >&2
		cat "$tmp/CHANGELOG.md" >&2
		exit 1
	fi
done
if grep -q '^[<=>]\{7\}' "$tmp/CHANGELOG.md"; then
	echo "changelog-union-check: the merged CHANGELOG.md holds conflict" \
		"markers; expected none from the union driver." >&2
	exit 1
fi
echo "changelog-union-check: both lines kept, no conflict"
