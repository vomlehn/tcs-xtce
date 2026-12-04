# Builds the page of this Python distribution's PyPI description,
# README-pypi.md, as HTML, committed beside its source and reachable from
# the project's top page; the top-level Makefile builds and tests the
# distribution itself.

.PHONY: html
html: README-pypi.html

README-pypi.html: README-pypi.md
	pandoc --standalone --metadata pagetitle="tcsxtce on PyPI" \
		README-pypi.md -o README-pypi.html

# Where make doc writes the documentation: the top-level make doc's.
DOC_DIR ?= $(abspath ../docs/api)
PYTHON  ?= python3

# pydoc's page of every module of tcsxtce and tcsxtce_parse, as HTML, into
# $(DOC_DIR)/python: their extension modules too, which the top-level make
# python builds.
.PHONY: doc
doc:
	PYTHONPATH=$(CURDIR) $(PYTHON) pydoc-pages.py $(DOC_DIR)/python \
		tcsxtce tcsxtce_parse
