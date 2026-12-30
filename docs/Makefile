# The documents as HTML.
#
#   make            convert every document here to HTML
#   make html       the same
#   make clean      remove the HTML
#
# The HTML is committed beside its source, and GitHub Pages serves it at
# https://vomlehn.github.io/tcs-xtce/docs/, which the README's See also links.
# The pre-commit hook (tcs-helpers' githooks/pre-commit) remakes it and adds
# it to a commit that changes a document, and ``make html-check`` in the top
# directory fails where it is stale.
#
# manual.rst is the short page that says what each manual covers;
# tcs-xtce.rst is the code generator's manual and tcs-xtcee.rst the
# editor's; xtce-issues.rst lists the issues in XTCE's documents, and
# xtce-implementation-issues.rst those of other tools that read XTCE,
# and xtce-extensions.rst the extensions those tools make to XTCE;
# xtce-version-differences.rst lists where XTCE's versions differ.
# getting-started.rst walks a new user through installing tcs-xtce and a
# first program, and troubleshooting.rst lists what goes wrong most often.
# design.rst says the same of the design documents, tcs-xtce-design.rst
# and tcs-xtcee-design.rst, and the designs of parts not yet built, such
# as cvt-design.rst.

RST2HTML ?= rst2html
PYTHON ?= python3

# Each issue's files, which xtce-issues.rst and tcs-xtce.rst include (see
# issue_includes.py), and the lists of them that program makes.  A new issue
# is new files here and no edit to either document.
ISSUE_FILES := $(wildcard issues/*/*.rst issues/*/*.txt) \
	issues/table-header.rst issues/resolve-open-header.rst

# Makes the lists the two documents include, when an issue's file is newer
# than they are.  The stamp says when they were last made.
issues/.indexes: $(ISSUE_FILES) issue_includes.py
	$(PYTHON) -I issue_includes.py
	touch $@

.PHONY: all
all: html

.PHONY: html
html: index.html manual.html tcs-xtce.html tcs-xtcee.html design.html \
	tcs-xtce-design.html tcs-xtcee-design.html runtime-codec-design.html \
	rust-migration-design.html cvt-design.html processor-design.html \
	xtce-issues.html xtce-implementation-issues.html xtce-extensions.html \
	xtce-version-differences.html getting-started.html \
	troubleshooting.html

# The page the site gives at docs/: what each document here is, made from
# README.rst, which GitHub shows when the directory is browsed.
index.html: README.rst
	$(RST2HTML) --halt=warning $< $@

# --halt=warning turns docutils warnings into errors, so a malformed document
# fails the build instead of producing a damaged page.
manual.html: manual.rst
	$(RST2HTML) --halt=warning $< $@

# The manual includes each issue's reading, and each --resolve-open name's
# rows, from files under issues/ (see issue_includes.py), so it is behind
# those files too. --strip-comments keeps the comments that say so out of
# the page.
tcs-xtce.html: tcs-xtce.rst $(ISSUE_FILES) issues/.indexes
	$(RST2HTML) --halt=warning --strip-comments $< $@

# Where XTCE's documents are undefined, ambiguous or contradictory, which
# the manual's open points link to.
xtce-issues.html: xtce-issues.rst $(ISSUE_FILES) issues/.indexes
	$(RST2HTML) --halt=warning --strip-comments $< $@

# Where other tools that read XTCE depart from its documents, which the
# manual links to beside the issues in XTCE's documents.
xtce-implementation-issues.html: xtce-implementation-issues.rst
	$(RST2HTML) --halt=warning $< $@

# The extensions other tools that read XTCE make to it, which the issues
# with those tools link to.
xtce-extensions.html: xtce-extensions.rst
	$(RST2HTML) --halt=warning $< $@

# Where XTCE 1.1, 1.2 and 1.3 mean different things, which reading older
# versions is built from.
xtce-version-differences.html: xtce-version-differences.rst
	$(RST2HTML) --halt=warning $< $@

# The step-by-step start for a new user, which the README and the manual
# point to first.
getting-started.html: getting-started.rst
	$(RST2HTML) --halt=warning $< $@

# What goes wrong most often, by the message the user sees.
troubleshooting.html: troubleshooting.rst
	$(RST2HTML) --halt=warning $< $@

# The editor's manual shows screenshots, which make screenshots in the top
# directory makes, and a diagram.  The page links to them rather than
# holding them, so depending on them only keeps it no older than they are.
TCS_XTCEE_FIGURES := $(wildcard shots/tcs-xtcee-*.png) tcs-xtcee-change.svg

tcs-xtcee.html: tcs-xtcee.rst $(TCS_XTCEE_FIGURES)
	$(RST2HTML) --halt=warning $< $@

design.html: design.rst
	$(RST2HTML) --halt=warning $< $@

tcs-xtce-design.html: tcs-xtce-design.rst
	$(RST2HTML) --halt=warning $< $@

tcs-xtcee-design.html: tcs-xtcee-design.rst
	$(RST2HTML) --halt=warning $< $@

runtime-codec-design.html: runtime-codec-design.rst
	$(RST2HTML) --halt=warning $< $@

rust-migration-design.html: rust-migration-design.rst
	$(RST2HTML) --halt=warning $< $@

processor-design.html: processor-design.rst
	$(RST2HTML) --halt=warning $< $@

cvt-design.html: cvt-design.rst
	$(RST2HTML) --halt=warning $< $@

.PHONY: clean
clean:
	rm -f manual.html tcs-xtce.html tcs-xtcee.html design.html \
		tcs-xtce-design.html tcs-xtcee-design.html \
		runtime-codec-design.html rust-migration-design.html \
		cvt-design.html processor-design.html \
		xtce-issues.html xtce-implementation-issues.html
