// A base meta-command's argument whose initialValue, its own or its
// type's, differs from the value a derived meta-command's
// ArgumentAssignment gives it (undefined 37): refused, or the
// assignment fixing the value, the initialValue only a starting value.
// tcs-xtce 0's generated code read it as assignment-wins, but its
// run-time codec refused to pack such a command until the program set
// the assigned value, which the pin tcsxtce-0 still does.
was(
    "assignment-initial",
    &["reject", "assignment-wins"],
    &["assignment-wins"],
)
