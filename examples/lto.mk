# An example's C program built twice more, with clang: once as the example
# builds it with $(CC), and once with cross-language link-time
# optimization, which optimizes the program and the Rust runtime it links
# as one, so that the runtime's small functions are inlined into the
# generated code as they were when they were C in a header.
#
#   make lto    build and run both, check that they print what the Rust
#               program does, and write the three programs' sizes to
#               build/size.txt, which the top-level `make size-report`
#               collects; without clang, say so and do nothing
#
# An example's Makefile includes this after setting PROG, the name of its
# C program (housekeeping_c); C_DEPS, what that program's source includes;
# RT_LIB, the runtime library it links; and RT_LIBS, that library and the
# others it needs. Its run target writes what the Rust program prints to
# LTO_REF, build/rust.txt unless it says otherwise, given LTO_ARGS, none
# unless it says otherwise. C_EXTRA names other C sources the program is
# built from, and C_INCLUDES the -I options they need, none unless it says
# otherwise.

CLANG      ?= clang
HAVE_CLANG := $(shell command -v $(CLANG) 2>/dev/null)
# rustc's own lld, built with rustc's LLVM, links: LLVM reads the bitcode
# of its own version and older ones, so this links rustc's bitcode with
# that of a clang no newer than rustc, where the system's linker can't.
# clang finds it as ld.lld in gcc-ld, as rustc does.
RUST_HOST  := $(shell rustc -vV | sed -n 's/^host: //p')
RUST_BIN   := $(shell rustc --print sysroot)/lib/rustlib/$(RUST_HOST)/bin
GCC_LD     := $(RUST_BIN)/gcc-ld
# The runtime library as LLVM bitcode, which cpp/Makefile builds.
LTO_LIB    := $(dir $(RT_LIB))lto/$(notdir $(RT_LIB))
# clang is given rustc's name for the target, which LLVM checks when it
# links the two.
CLANG_C    := $(CLANG) --target=$(RUST_HOST) -std=c11 -O2 -Wall -Wextra \
              -I$(TOP)/cpp/include -Ic $(C_INCLUDES)
LTO_REF    ?= $(BUILD)/rust.txt
LTO_ARGS   ?=
C_EXTRA    ?=
C_INCLUDES ?=

$(BUILD)/$(PROG)_clang: c/main.c $(C_EXTRA) $(C_DEPS) $(RT_LIB)
	@mkdir -p $(@D)
	$(CLANG_C) $< $(C_EXTRA) $(RT_LIBS) -o $@

$(BUILD)/$(PROG)_lto: c/main.c $(C_EXTRA) $(C_DEPS) $(LTO_LIB)
	@mkdir -p $(@D)
	$(CLANG_C) -flto=thin -fuse-ld=lld -B$(GCC_LD) $< $(C_EXTRA) \
		$(patsubst $(RT_LIB),$(LTO_LIB),$(RT_LIBS)) -o $@

# Built, when missing, by cpp/Makefile; `make size-report` at the top
# rebuilds it first.
$(LTO_LIB):
	$(MAKE) -C $(TOP)/cpp lto-libs

.PHONY: lto
ifeq ($(HAVE_CLANG),)
lto:
	@echo "$(notdir $(CURDIR)): $(CLANG) is not installed, so there is" \
	      "no link-time optimized build: make install-tools installs it"
else
lto: run $(BUILD)/$(PROG)_clang $(BUILD)/$(PROG)_lto
	$(BUILD)/$(PROG)_clang $(LTO_ARGS) >$(BUILD)/clang.out
	$(BUILD)/$(PROG)_lto $(LTO_ARGS) >$(BUILD)/lto.out
	cmp $(LTO_REF) $(BUILD)/clang.out
	cmp $(LTO_REF) $(BUILD)/lto.out
	size $(BUILD)/$(PROG) $(BUILD)/$(PROG)_clang $(BUILD)/$(PROG)_lto \
		>$(BUILD)/size.txt
	@echo "$(notdir $(CURDIR)): clang and link-time optimized output" \
	      "identical"
endif
