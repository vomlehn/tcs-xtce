// An unqualified SpaceSystem reference that only the name of a
// SpaceSystem the search looks in itself matches, or a relative
// path's first step that only the name of the SpaceSystem it is
// written in matches (undefined 86): refused as unsupported where the
// readings differ, or that SpaceSystem, counted as a node of the tree
// searched. tcs-xtce 0 left the reference unresolved, an issue in the
// document, and the path to path-scope, which the pin tcsxtce-0 still
// gives.
issue("self-name", &["reject", "includes-self"])
