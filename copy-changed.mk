# copy_changed, which the Makefiles that copy what cargo builds share.
#
# Copies a file cargo built, $(1), to $(2), leaving $(2) as it was, its
# time included, when its bytes are the same, so that what depends on $(2)
# is remade only when it changed.  The rule that copies it is $(2)'s own,
# with a prerequisite that is always out of date, so that cargo, which
# decides what to rebuild, is asked every time and make reads $(2)'s time
# again once the rule has run.
copy_changed = cp $(1) $(2).tmp; cmp -s $(2).tmp $(2) 2>/dev/null && \
	rm $(2).tmp || mv $(2).tmp $(2)
