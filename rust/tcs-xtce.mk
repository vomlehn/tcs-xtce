# The parser, tcs-xtce, as the Makefiles that run it build it: the top one
# and each example's. Include it after setting TOP to the top of the
# repository (. at the top) and CARGO.
#
# TCS_XTCE is the program; a rule that runs it lists it as a prerequisite,
# so that the code it generates is made again when the parser changes.
# cargo decides whether it needs building; the program is touched after,
# since cargo leaves a program alone when nothing it is built from
# changed, though make sees a newer source.
#
# The rule isn't the including Makefile's default goal: the goal there was
# before the include is kept, and if there was none, make takes the next
# rule's target, as though this file weren't there.

# release_dir gives where cargo puts a workspace's release build, given
# the workspace's directory: its own target, or CARGO_TARGET_DIR, which
# every workspace then shares, where that is set, as portable-packages
# sets it for its container's build. A path into a build is always made
# with it, so that what is run, copied or installed is what the build at
# hand made, never an older one left in target by a build elsewhere.
release_dir = $(or $(CARGO_TARGET_DIR),$(1)/target)/release

TCS_XTCE     := $(call release_dir,$(TOP)/rust)/tcs-xtce
TCS_XTCE_SRC := $(wildcard $(TOP)/rust/Cargo.toml \
                           $(TOP)/rust/src/*.rs $(TOP)/rust/src/*/*.rs \
                           $(TOP)/rust/tcsxtce-parse/src/*.rs \
                           $(TOP)/rust/tcsxtce-parse/src/*/*.rs \
                           $(TOP)/rust/tcs-xtce-format/src/*.rs \
                           $(TOP)/rust/tcsxtce/src/*.rs \
                           $(TOP)/rust/tcsxtce/src/*/*.rs)

TCS_XTCE_GOAL := $(.DEFAULT_GOAL)

$(TCS_XTCE): $(TCS_XTCE_SRC)
	cd $(TOP)/rust && $(CARGO) build --release --bin tcs-xtce
	@touch $@

.DEFAULT_GOAL := $(TCS_XTCE_GOAL)
