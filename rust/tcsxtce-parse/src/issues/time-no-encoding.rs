// A time type without an Encoding (contradictory 12): refused as
// unsupported where a packet lays it out, as tcs-xtce 0 did, or, as
// the schema's annotation says, an issue in the document wherever it
// is.
issue("time-no-encoding", &["reject", "invalid"])
