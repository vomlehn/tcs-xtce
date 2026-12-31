// A criterion or IncludeCondition on a value the packet decodes after
// it (contradictory 79): refused; or, for a derived container's
// criteria on its own entries (contradictory 17) only, those entries
// decoded first and the criteria tested then; or, for a command
// argument's IncludeCondition on an argument whose entry comes later
// only, the value the program gives tested when the command is built,
// and decoding such a command refused. A telemetry IncludeCondition,
// an IndirectParameterRefEntry and a lookup's criteria are refused
// under all three.
issue(
    "forward-condition",
    &["reject", "decode-then-test", "given-value"],
)
