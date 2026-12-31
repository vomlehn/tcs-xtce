// An initialValue on a member of an XTCE 1.2 argument's aggregate type,
// where 1.2 says a member's initialValue gives parameters' initial
// values (undefined 181; the user, 2026-12-22, Q214): refused, or the
// argument's initial value, as for a parameter, as XTCE 1.3 says.
issue("member-initial-argument-12", &["reject", "applied"])
