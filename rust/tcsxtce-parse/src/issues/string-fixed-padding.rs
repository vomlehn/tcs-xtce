// A fixed-size string with neither a TerminationChar nor a LeadingSize
// (contradictory 73): refused; its whole field, zero bytes too, the
// encoding of a value that doesn't fill it refused; or ended at its
// first NUL character, a zero code unit of its character set, a
// shorter value written followed by one and zeros. tcs-xtce 0 decoded
// the whole field but wrote a shorter value followed by zeros;
// tcsxtce-0 gives keep-padding, which decodes as it did.
was(
    "string-fixed-padding",
    &["reject", "keep-padding", "strip-nul"],
    &["keep-padding"],
)
