// A Unit whose text has XML white space at either end, which XTCE
// leaves unsaid whether the unit includes (the user, 2026-12-24,
// Q396): refused, its text kept as written, or trimmed at both ends.
issue("unit-text-space", &["reject", "as-written", "trim"])
