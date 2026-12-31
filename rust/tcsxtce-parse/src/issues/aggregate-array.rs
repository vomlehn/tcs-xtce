// An aggregate's member of an array type, which the schema allows
// and MemberType's documentation says is "not supported"
// (contradictory 77): refused, as tcs-xtce 0 did, or laid out packed,
// as any member, which --match-implementation aggregate-array:yamcs
// gives too.
issue("aggregate-array", &["reject", "allow"])
