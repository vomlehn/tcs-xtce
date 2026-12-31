// A CommandContainer of a meta-command without a BaseMetaCommand that
// extends another meta-command's CommandContainer (undefined 73):
// refused, or its arguments taken as the extending meta-command's.
issue("foreign-command-container", &["reject", "own-arguments"])
