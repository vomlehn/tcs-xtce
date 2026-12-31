// A reference of ExpandedNameReferenceWithPathType with an index or
// a member after a name of one character, such as a[1] (contradictory
// 89): refused, as the type's pattern does, or taken, as its
// annotation and tcs-xtce 0 do.
was("path-short-name", &["reject", "any-name"], &["any-name"])
