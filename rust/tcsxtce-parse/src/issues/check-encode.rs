// Who fills in an error check's field when a packet is encoded
// (undefined 93): refused where the program gives it, in the run-time
// codec, computed, as tcs-xtce 0 did, or written as the program gives
// it. Decoding verifies the check under every reading.
was(
    "check-encode",
    &["reject", "compute", "caller-value"],
    &["compute"],
)
