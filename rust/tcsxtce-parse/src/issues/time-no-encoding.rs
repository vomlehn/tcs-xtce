// A time type without an Encoding that a packet lays out (contradictory
// 12): refused as unsupported, as tcs-xtce 0 did, the only reading, as
// nothing gives its bits. One no packet lays out is taken, as a local
// value: the schema's annotation that it must have one is documentation,
// which can't make a document invalid.
issue("time-no-encoding", &["reject"])
