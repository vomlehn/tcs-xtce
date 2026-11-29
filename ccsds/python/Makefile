# Builds the page of this Python distribution's PyPI description,
# README-pypi.md, as HTML, committed beside its source and reachable from
# the project's top page; the top-level Makefile builds and tests the
# distribution itself.

.PHONY: html
html: README-pypi.html

README-pypi.html: README-pypi.md
	pandoc --standalone --metadata pagetitle="tcsccsds on PyPI" \
		README-pypi.md -o README-pypi.html
