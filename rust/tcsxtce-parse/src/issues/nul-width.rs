// What a NUL is when string-fixed-padding:strip-nul ends a UTF-16 or
// UTF-32 string at one (ambiguous 108): refused, or a whole zero
// character aligned to the code units, as tcs-xtce 0's fixed-string:zero
// took it.
was(
    "nul-width",
    &["reject", "whole-character"],
    &["whole-character"],
)
