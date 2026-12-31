// Under base-type-merge:table-rules, a derived type's data encoding
// that differs from its base type's, apart from its calibrators and
// transform algorithms, or that it gives where its base type has none
// (contradictory 9): refused, or ignored, its base type's used, as
// tcs-xtce 0 read one that differs; tcs-xtce 0 refused one where its
// base type has none, which the pin still does.
was("derived-encoding", &["reject", "keep-base"], &["keep-base"])
