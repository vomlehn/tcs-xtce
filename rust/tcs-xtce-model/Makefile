# Builds this crate's page, README.md (its page on crates.io), as HTML: the
# page the project's site gives for this directory, committed beside its
# source and reachable from the top page. Cargo builds and tests the crate.

.PHONY: html
html: index.html

index.html: README.md
	pandoc --standalone --metadata pagetitle=tcs-xtce-model README.md \
		-o index.html
